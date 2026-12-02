//! Reading `/proc`, from Stellarator's own process: which processes belong to a command.

use std::fs;

/// The fields of `/proc/<pid>/stat` the sandbox uses.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Stat {
    /// `R`, `S`, `Z` (zombie), `X` (dead), ...
    pub(crate) state: u8,
    pub(crate) ppid: i32,
    pub(crate) pgrp: i32,
    pub(crate) session: i32,
    /// Threads of the process (of the thread's process, for a thread).
    pub(crate) threads: u64,
    /// When the process (or thread) started, in clock ticks since boot. With the number it names
    /// one process: a number is handed out again only after every other free number was, which
    /// takes far longer than one tick.
    pub(crate) start: u64,
}

impl Stat {
    /// The process has ended: dead, or a zombie with no thread left. A process whose first thread
    /// ended while others run also shows as a zombie (`Z`), with more than one thread: it still
    /// runs, holds its files, and is ended by a signal to its number.
    pub(crate) fn ended(&self) -> bool {
        self.state == b'X' || (self.state == b'Z' && self.threads <= 1)
    }
}

/// `/proc/<pid>/stat` of a process or thread, or `None` when it is gone.
pub(crate) fn stat(pid: i32) -> Option<Stat> {
    let text = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    parse_stat(&text)
}

fn parse_stat(text: &str) -> Option<Stat> {
    // "pid (comm) state ppid pgrp session tty tpgid flags minflt cminflt majflt cmajflt utime stime
    // cutime cstime priority nice num_threads itrealvalue starttime ...": the name can hold spaces
    // and parentheses, so the fields start after the last ")".
    let rest = &text[text.rfind(')')? + 1..];
    let fields: Vec<&str> = rest.split_ascii_whitespace().take(20).collect();
    let number = |i: usize| fields.get(i)?.parse::<i64>().ok();
    Some(Stat {
        state: *fields.first()?.as_bytes().first()?,
        ppid: number(1)? as i32,
        pgrp: number(2)? as i32,
        session: number(3)? as i32,
        threads: number(17)?.max(0) as u64,
        start: number(19)?.max(0) as u64,
    })
}

/// The folder in `/proc` that shows the process through a thread that still runs: its own, or,
/// when its first thread has ended while others run (it shows as a zombie, with no open files and
/// no memory), one of its other threads'. A process's threads share its files and memory.
pub(crate) fn live_view(pid: i32) -> std::path::PathBuf {
    let own = std::path::PathBuf::from(format!("/proc/{pid}"));
    if stat(pid).is_some_and(|s| s.state == b'Z') {
        let first = pid.to_string();
        if let Ok(tasks) = fs::read_dir(own.join("task")) {
            if let Some(task) = tasks.flatten().find(|t| t.file_name().to_str() != Some(first.as_str())) {
                return task.path();
            }
        }
    }
    own
}

/// The system call a thread is in now, as `/proc/<tid>/syscall` shows it: `None` while it runs,
/// or where Stellarator may not look (the thread is not its descendant and `ptrace_scope` is 1).
pub(crate) fn current_call(tid: i32) -> Option<libc::c_long> {
    let text = fs::read_to_string(format!("/proc/{tid}/syscall")).ok()?;
    text.split_ascii_whitespace().next()?.parse().ok().filter(|nr| *nr >= 0)
}

/// The process's resident anonymous memory (its heap and stacks), in bytes.
pub(crate) fn anonymous_bytes(pid: i32) -> Option<u64> {
    let status = fs::read_to_string(live_view(pid).join("status")).ok()?;
    status_field(&status, "RssAnon:").map(|kib| kib.saturating_mul(1024))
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
/// command does and cannot undo.
pub(crate) fn is_sandboxed(pid: i32) -> bool {
    let Ok(status) = fs::read_to_string(format!("/proc/{pid}/status")) else { return false };
    status_field(&status, "NoNewPrivs:") == Some(1) && status_field(&status, "Seccomp:") == Some(2)
}

/// The process a pidfd of `tid` (descriptor `fd` in its table) refers to; -1 when it has ended.
pub(crate) fn pidfd_target(tid: i32, fd: i32) -> Option<i32> {
    let info = fs::read_to_string(format!("/proc/{tid}/fdinfo/{fd}")).ok()?;
    let line = info.lines().find(|l| l.starts_with("Pid:"))?;
    line[4..].trim().parse().ok()
}

/// When the process started, in clock ticks since boot (`/proc/<pid>/stat`, field 22): with its
/// number, it names one process, whatever later reuses the number.
pub(crate) fn start_time(pid: i32) -> Option<u64> {
    stat(pid).map(|s| s.start)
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

/// Whether the process runs this program: the same file as `/proc/self/exe`. A command's first
/// process does until its `exec`, after its sandbox is in place.
pub(crate) fn runs_this_program(pid: i32) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    let (Ok(own), Ok(other)) = (fs::metadata("/proc/self/exe"), fs::metadata(format!("/proc/{pid}/exe"))) else {
        return false;
    };
    (own.dev(), own.ino()) == (other.dev(), other.ino())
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

/// The process number the kernel handed out last (in this process's PID namespace).
pub(crate) fn last_pid() -> Option<i32> {
    fs::read_to_string("/proc/sys/kernel/ns_last_pid").ok()?.trim().parse().ok()
}

/// Clock ticks since boot, in the unit of [`Stat::start`].
pub(crate) fn now_ticks() -> u64 {
    // SAFETY: a timespec to fill; sysconf cannot fail for this name.
    let (now, hz) = unsafe {
        let mut now: libc::timespec = std::mem::zeroed();
        libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut now);
        (now, libc::sysconf(libc::_SC_CLK_TCK).max(1) as u64)
    };
    // As the kernel converts a start time: whole ticks, rounded down.
    (now.tv_sec as u64) * hz + (now.tv_nsec as u64) / (1_000_000_000 / hz)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stat_line_is_read_after_the_name() {
        let line = "4242 (a (strange) name) S 1 4242 4242 0 -1 4194560 100 0 0 0 1 2 0 0 20 0 3 0 98765 1000 10 \
                    18446744073709551615 1 1 0 0 0 0 0 0 0 0 0 0 17 0 0 0 0 0 0";
        let stat = parse_stat(line).expect("parsed");
        assert_eq!((stat.state, stat.ppid, stat.pgrp, stat.session), (b'S', 1, 4242, 4242));
        assert_eq!((stat.threads, stat.start), (3, 98765));
    }

    #[test]
    fn this_process_started_before_now() {
        let me = stat(std::process::id() as i32).expect("this process");
        assert!(me.start <= now_ticks());
        assert!(me.threads >= 1);
    }
}
