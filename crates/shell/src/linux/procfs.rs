//! Reading `/proc`, from Stellarator's own process: which processes belong to a command.

use std::fs;

/// The fields of `/proc/<pid>/stat` the sandbox uses.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Stat {
    /// `R`, `S`, `Z` (zombie), `X` (dead), ...
    pub(crate) state: u8,
    pub(crate) pgrp: i32,
    pub(crate) session: i32,
}

/// `/proc/<pid>/stat` of a process or thread, or `None` when it is gone.
pub(crate) fn stat(pid: i32) -> Option<Stat> {
    let text = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    // "pid (comm) state ppid pgrp session ...": the name can hold spaces and parentheses, so the
    // fields start after the last ")".
    let rest = &text[text.rfind(')')? + 1..];
    let mut fields = rest.split_ascii_whitespace();
    let state = *fields.next()?.as_bytes().first()?;
    let _ppid = fields.next()?;
    let pgrp = fields.next()?.parse().ok()?;
    let session = fields.next()?.parse().ok()?;
    Some(Stat { state, pgrp, session })
}

/// Every process number in `/proc`.
pub(crate) fn pids() -> Vec<i32> {
    let Ok(entries) = fs::read_dir("/proc") else { return Vec::new() };
    entries.flatten().filter_map(|e| e.file_name().to_str()?.parse().ok()).collect()
}

fn status_field(status: &str, name: &str) -> Option<u64> {
    let line = status.lines().find(|l| l.starts_with(name))?;
    line[name.len()..].split_ascii_whitespace().next()?.parse().ok()
}

/// The process a thread belongs to.
pub(crate) fn tgid(tid: i32) -> Option<i32> {
    let status = fs::read_to_string(format!("/proc/{tid}/status")).ok()?;
    status_field(&status, "Tgid:").map(|v| v as i32)
}

/// Whether the process runs under `no_new_privs` and a seccomp filter, as every process of a
/// command does and cannot undo. Checked before a process found by its session is killed, in case
/// the session's number was reused by an unrelated process.
pub(crate) fn is_sandboxed(pid: i32) -> bool {
    let Ok(status) = fs::read_to_string(format!("/proc/{pid}/status")) else { return false };
    status_field(&status, "NoNewPrivs:") == Some(1) && status_field(&status, "Seccomp:") == Some(2)
}

/// The process a pidfd of `tid` (descriptor `fd` in its table) refers to.
pub(crate) fn pidfd_target(tid: i32, fd: i32) -> Option<i32> {
    let info = fs::read_to_string(format!("/proc/{tid}/fdinfo/{fd}")).ok()?;
    let line = info.lines().find(|l| l.starts_with("Pid:"))?;
    line[4..].trim().parse().ok()
}

/// When the process started, in clock ticks since boot (`/proc/<pid>/stat`, field 22): with its
/// number, it names one process, whatever later reuses the number.
pub(crate) fn start_time(pid: i32) -> Option<u64> {
    let text = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    // Field 22; the 20th after the state (field 3).
    text[text.rfind(')')? + 1..].split_ascii_whitespace().nth(19)?.parse().ok()
}

/// This boot's identifier.
pub(crate) fn boot_id() -> Option<String> {
    Some(fs::read_to_string("/proc/sys/kernel/random/boot_id").ok()?.trim().to_string())
}

/// Whether the process runs as `uid` (real and effective) and is sandboxed as [`is_sandboxed`]
/// says, from one read of its status.
pub(crate) fn sandboxed_as(pid: i32, uid: u32) -> bool {
    let Ok(status) = fs::read_to_string(format!("/proc/{pid}/status")) else { return false };
    let uids = status.lines().find_map(|l| l.strip_prefix("Uid:")).map(|rest| {
        rest.split_ascii_whitespace().take(2).map(|v| v.parse::<u32>().ok()).collect::<Vec<_>>()
    });
    uids == Some(vec![Some(uid), Some(uid)])
        && status_field(&status, "NoNewPrivs:") == Some(1)
        && status_field(&status, "Seccomp:") == Some(2)
}

/// Whether the process works in `folder` or holds a file under it open: its working or root
/// folder, its program, or one of its descriptors.
pub(crate) fn uses_folder(pid: i32, folder: &[u8]) -> bool {
    use std::os::unix::ffi::OsStrExt as _;
    let under = |link: &std::path::Path| {
        fs::read_link(link).is_ok_and(|target| {
            let target = target.as_os_str().as_bytes();
            target.starts_with(folder) && (target.len() == folder.len() || target[folder.len()] == b'/')
        })
    };
    let process = std::path::PathBuf::from(format!("/proc/{pid}"));
    if ["cwd", "root", "exe"].iter().any(|name| under(&process.join(name))) {
        return true;
    }
    let Ok(descriptors) = fs::read_dir(process.join("fd")) else { return false };
    descriptors.flatten().any(|entry| under(&entry.path()))
}
