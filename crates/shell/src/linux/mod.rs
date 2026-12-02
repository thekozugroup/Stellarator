//! The Linux sandbox: Landlock for which files a command may open, seccomp for the network and
//! the other ways out, and a supervisor for what neither can decide alone. All three are put on
//! the child between `fork` and `exec`, so nothing needs to be installed.

mod landlock;
mod notify;
mod procfs;
pub(crate) mod reaper;
mod seccomp;
pub(crate) mod spawner;

use std::io;
use std::os::fd::{AsRawFd as _, FromRawFd as _, OwnedFd, RawFd};
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::error::Error;
use crate::run::{LimitHit, Limits, Spec};
use crate::support::{Enforced, Mechanism, Support};
use crate::unix::{self, Rlimits};

pub(crate) use notify::Tracker;

impl Tracker {
    /// Cheap: the kernel reported that the command's last process is gone.
    pub(crate) fn hung_up(&self) -> bool {
        self.is_empty()
    }

    /// The memory a process holds past the limit, which `RLIMIT_DATA` does not count: a stack
    /// grown or moved past it (`mremap` of the stack's mapping). The kernel refuses allocations
    /// past `memory_bytes`; a process whose resident anonymous memory is over `memory_bytes` plus
    /// its stack limit got it another way, and the command is stopped.
    pub(crate) fn over_limit(&self, limits: &Limits) -> Option<LimitHit> {
        let memory = limits.memory_bytes?;
        let most = memory.saturating_add(unix::stack_bytes(memory));
        self.members()
            .into_iter()
            .any(|pid| procfs::anonymous_bytes(pid).is_some_and(|bytes| bytes > most))
            .then_some(LimitHit::Memory)
    }

    /// Bytes on the file system `device` that the command's processes hold in files they deleted
    /// but keep open: no folder lists them, and the disk is not freed until they are closed.
    /// A process that made itself non-dumpable (`PR_SET_DUMPABLE` 0) does not show its
    /// descriptors, and a file passed through a socket and not yet received is in no process.
    ///
    /// The command decides how many descriptors there are to look at (up to `processes` times
    /// `open_files`), so one call looks for at most [`HELD_TURN`], process after process, and the
    /// next goes on where it stopped; what was found in each process counts until it is looked at
    /// again. A command with few processes is looked at whole each time.
    pub(crate) fn held_bytes(&self, device: u64) -> u64 {
        use std::os::unix::fs::MetadataExt as _;
        let mut members = self.members_known();
        members.sort();
        let mut held = self.held.lock().unwrap_or_else(|e| e.into_inner());
        held.files.retain(|known, _| members.binary_search(known).is_ok());
        // From where the last call stopped, round to the start.
        let first = members.partition_point(|(pid, _)| *pid < held.next);
        let deadline = std::time::Instant::now() + HELD_TURN;
        for &(pid, start) in members[first..].iter().chain(&members[..first]) {
            if std::time::Instant::now() >= deadline {
                held.next = pid;
                break;
            }
            held.next = pid + 1;
            let Ok(descriptors) = std::fs::read_dir(procfs::live_view(pid).join("fd")) else { continue };
            let mut files = Vec::new();
            for entry in descriptors.flatten() {
                // stat follows the descriptor's link to the file itself, also one with no name.
                let Ok(meta) = std::fs::metadata(entry.path()) else { continue };
                if meta.file_type().is_file() && meta.nlink() == 0 && meta.dev() == device {
                    files.push((meta.ino(), meta.blocks().saturating_mul(512)));
                }
            }
            held.files.insert((pid, start), files);
        }
        let mut seen = std::collections::HashSet::new();
        held.files.values().flatten().filter(|(ino, _)| seen.insert(*ino)).fold(0u64, |total, (_, bytes)| total.saturating_add(*bytes))
    }
}

/// How long one size check looks through the command's open files for files deleted and kept open
/// (`Tracker::held_bytes`).
const HELD_TURN: std::time::Duration = std::time::Duration::from_millis(200);

/// Kills what the commands of a slot left running when the Stellarator that ran them died, before
/// the slot's folder is deleted or used again: every process of this user that is sandboxed
/// (`no_new_privs` and a seccomp filter) and either is in a session `record` names, or works in
/// `folder` or holds a file under it open.
///
/// A session in the record is the command's while its first process is still the one that
/// started it (same start time), or is gone: a session's number cannot be given to a new process
/// while any process is in the session.
///
/// A process that still runs Stellarator's own program is not taken for one that uses `folder`:
/// that is a command of another slot between its sandbox setup and its `exec`, which still holds a
/// copy of each descriptor Stellarator has open (marked close-on-exec by then, closed at the
/// `exec`), those of other slots' folders included. Taking it for this slot's killed other
/// samples' commands now and then.
///
/// Always `true`: the slot may be used again whatever is left, since a process that outlived this
/// cannot reach the new folder: Landlock holds the folder it was given, not its path.
pub(crate) fn kill_leftovers(folder: &Path, record: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt as _;
    let sessions = read_record(record);
    let in_use = folder.symlink_metadata().is_ok();
    if sessions.is_empty() && !in_use {
        return true;
    }
    let own = std::process::id() as i32;
    // SAFETY: geteuid cannot fail.
    let uid = unsafe { libc::geteuid() };
    let ours = |session: i32| {
        sessions.iter().any(|(number, started)| {
            *number == session && procfs::start_time(session).is_none_or(|now| now == *started)
        })
    };
    let (mut quiet, mut killed) = (0, false);
    for _ in 0..200 {
        let mut found = 0;
        for pid in procfs::pids() {
            let Some(stat) = procfs::stat(pid) else { continue };
            if pid == own || stat.ended() || !procfs::sandboxed_as(pid, uid) {
                continue;
            }
            let uses = || !procfs::runs_this_program(pid) && procfs::uses_folder(pid, folder.as_os_str().as_bytes());
            if ours(stat.session) || (in_use && uses()) {
                found += 1;
                // SAFETY: a signal to one process, found to be the slot's a moment ago.
                unsafe { libc::kill(pid, libc::SIGKILL) };
            }
        }
        // After a kill, one more empty pass: a process may have started another as it died.
        if found == 0 {
            quiet += 1;
            if !killed || quiet >= 2 {
                return true;
            }
        } else {
            (quiet, killed) = (0, true);
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    true
}

/// The sessions in a slot's records (`record`, and each command's beside it: `<record>.<...>`)
/// that were written during this boot.
fn read_record(record: &Path) -> Vec<(i32, u64)> {
    let (Some(folder), Some(name)) = (record.parent(), record.file_name()) else { return Vec::new() };
    let mut prefix = name.to_os_string();
    prefix.push(".");
    let Ok(entries) = std::fs::read_dir(folder) else { return Vec::new() };
    let mut sessions = read_one_record(record);
    for entry in entries.flatten() {
        use std::os::unix::ffi::OsStrExt as _;
        if entry.file_name().as_bytes().starts_with(prefix.as_bytes()) {
            sessions.extend(read_one_record(&entry.path()));
        }
    }
    sessions
}

fn read_one_record(record: &Path) -> Vec<(i32, u64)> {
    let Ok(text) = std::fs::read_to_string(record) else { return Vec::new() };
    let mut lines = text.lines();
    let boot = lines.next().and_then(|l| l.strip_prefix("boot "));
    if boot.is_none() || boot.map(str::to_string) != procfs::boot_id() {
        return Vec::new();
    }
    lines
        .filter_map(|line| {
            let (session, started) = line.split_once(' ')?;
            Some((session.parse().ok()?, started.parse().ok()?))
        })
        .collect()
}

/// Folders a command may read and run programs from.
const READ_EXEC: &[&str] = &[
    "/usr", "/bin", "/sbin", "/lib", "/lib32", "/lib64", "/libx32",
    // NixOS and Guix keep every program here.
    "/nix/store", "/run/current-system/sw", "/gnu/store",
];

/// Files and folders a command may read. `/etc` is a list, not the folder: `passwd`, `group`,
/// `hostname` and `machine-id` would put the user's name and the computer's identity into the
/// command's output (`ls -l` then shows owners as numbers). Left out as well, as they can hold the
/// organization's names and credentials: the package tools' settings (`pip.conf`, `npmrc`, which
/// hold registry tokens), Kerberos's and ssh's; a caller who wants them adds them to `read_paths`.
const READ: &[&str] = &[
    // The loader and the C library.
    "/etc/ld.so.cache", "/etc/ld.so.conf", "/etc/ld.so.conf.d", "/etc/ld.so.preload",
    "/etc/ld-musl-x86_64.path", "/etc/ld-musl-aarch64.path",
    "/etc/nsswitch.conf", "/etc/gai.conf", "/etc/host.conf",
    "/etc/protocols", "/etc/services", "/etc/netconfig",
    "/etc/localtime", "/etc/timezone", "/etc/locale.alias", "/etc/locale.conf", "/etc/default/locale",
    // Which program a name stands for (java, python, editor).
    "/etc/alternatives",
    // Certificates and TLS settings: the public stores and settings only. The folders around them
    // hold private keys (/etc/ssl/private, /etc/pki/tls/private, /etc/pki/entitlement), which a
    // command run as root would otherwise read.
    "/etc/ssl/certs", "/etc/ssl/cert.pem", "/etc/ssl/ca-bundle.pem", "/etc/ssl/openssl.cnf", "/etc/ssl/ct_log_list.cnf",
    "/etc/pki/tls/certs", "/etc/pki/tls/cert.pem", "/etc/pki/tls/cacert.pem", "/etc/pki/tls/openssl.cnf",
    "/etc/pki/tls/openssl.d", "/etc/pki/tls/ct_log_list.cnf", "/etc/pki/tls/fips_local.cnf", "/etc/pki/ca-trust",
    "/etc/pki/java", "/etc/ca-certificates", "/etc/ca-certificates.conf", "/etc/crypto-policies", "/etc/gnutls",
    "/var/lib/ca-certificates",
    // The distribution's name and version.
    "/etc/os-release", "/etc/lsb-release", "/etc/debian_version", "/etc/alpine-release",
    "/etc/redhat-release", "/etc/fedora-release", "/etc/arch-release",
    // System-wide settings of common tools.
    "/etc/gitconfig", "/etc/gitattributes", "/etc/mime.types", "/etc/mailcap", "/etc/magic", "/etc/terminfo",
    "/etc/inputrc", "/etc/shells", "/etc/python3", "/etc/java", "/etc/maven", "/etc/fonts", "/etc/perl", "/etc/xdg",
    // The processors and the memory, as numbers.
    "/proc/cpuinfo", "/proc/meminfo", "/proc/stat", "/proc/uptime", "/proc/loadavg", "/proc/version",
    "/proc/filesystems", "/sys/devices/system/cpu", "/sys/devices/system/node", "/sys/kernel/mm/transparent_hugepage",
    // Kernel settings that C libraries, runtimes and tools read, one by one. All of /proc/sys
    // would also name the network interfaces (net/ipv4/conf/<name>) and this boot
    // (kernel/random/boot_id); /sys/fs/cgroup would list the computer's services and processes.
    "/proc/sys/kernel/osrelease", "/proc/sys/kernel/ostype", "/proc/sys/kernel/version", "/proc/sys/kernel/pid_max",
    "/proc/sys/kernel/threads-max", "/proc/sys/kernel/ngroups_max", "/proc/sys/kernel/cap_last_cap",
    "/proc/sys/kernel/overflowuid", "/proc/sys/kernel/overflowgid", "/proc/sys/kernel/random/uuid",
    "/proc/sys/kernel/random/entropy_avail", "/proc/sys/kernel/random/poolsize", "/proc/sys/kernel/yama/ptrace_scope",
    "/proc/sys/kernel/perf_event_paranoid", "/proc/sys/kernel/unprivileged_userns_clone",
    "/proc/sys/user/max_user_namespaces", "/proc/sys/vm/overcommit_memory", "/proc/sys/vm/max_map_count",
    "/proc/sys/vm/mmap_min_addr", "/proc/sys/fs/file-max", "/proc/sys/fs/nr_open", "/proc/sys/fs/pipe-max-size",
    "/proc/sys/fs/inotify/max_user_watches", "/proc/sys/fs/inotify/max_user_instances", "/proc/sys/net/core/somaxconn",
    "/proc/sys/net/ipv4/ip_local_port_range", "/proc/sys/crypto/fips_enabled",
];

/// Read with the network on only, as name lookups need them: the computer's list of names
/// (`/etc/hosts`, which can name the other computers of the network and the computer's own full
/// name) and the resolver's settings (`/etc/resolv.conf`, with the network's search domain). With
/// the network off nothing can be looked up, and they are left out.
const READ_NETWORK: &[&str] = &["/etc/hosts", "/etc/resolv.conf"];

/// Device files a command may read and write.
const DEVICES: &[&str] = &["/dev/null", "/dev/full", "/dev/random", "/dev/urandom"];

/// Device files a command may read only. `/dev/zero` opened for writing can be mapped shared,
/// which makes shared memory that the memory limit does not count.
const READ_DEVICES: &[&str] = &["/dev/zero"];

/// The cgroup this process is in (cgroup v2), under `/sys/fs/cgroup`: the command's processes are
/// in it too, and runtimes read their memory and processor limits there once they can find it.
fn own_cgroup() -> Option<PathBuf> {
    let text = std::fs::read_to_string("/proc/self/cgroup").ok()?;
    let path = text.lines().find_map(|line| line.strip_prefix("0::"))?;
    Some(Path::new("/sys/fs/cgroup").join(path.trim().trim_start_matches('/')))
}

/// The Landlock ABI to use: the kernel's, or the older one a test asks for.
fn landlock_abi(requested: Option<u32>) -> Result<u32, String> {
    let kernel = landlock::kernel_abi().map_err(|e| match e.raw_os_error() {
        Some(libc::ENOSYS) => "this kernel has no Landlock (it needs Linux 6.2 or later, built with Landlock)".to_string(),
        Some(libc::EOPNOTSUPP) => {
            "Landlock is built into this kernel but turned off at boot (add landlock to the lsm= boot option)".to_string()
        }
        _ => format!("Landlock cannot be used: {e}"),
    })?;
    if kernel < landlock::MIN_ABI {
        return Err(format!(
            "this kernel's Landlock is version {kernel}; the sandbox needs version {} (Linux 6.2) or later",
            landlock::MIN_ABI
        ));
    }
    Ok(kernel.min(landlock::MAX_ABI).min(requested.unwrap_or(u32::MAX)).max(landlock::MIN_ABI))
}

fn ruleset(abi: u32, spec: &Spec<'_>) -> io::Result<landlock::Ruleset> {
    let ruleset = landlock::Ruleset::new(abi, !spec.options.network)?;
    for path in READ_EXEC {
        ruleset.allow(Path::new(path), landlock::READ_EXEC)?;
    }
    for path in READ {
        ruleset.allow(Path::new(path), landlock::READ)?;
    }
    if spec.options.network {
        for path in READ_NETWORK {
            ruleset.allow(Path::new(path), landlock::READ)?;
        }
    }
    if spec.options.show_processes {
        ruleset.allow(Path::new("/proc"), landlock::READ)?;
        // With /proc/self/cgroup readable, a runtime (Java's) looks for its limits here.
        if let Some(cgroup) = own_cgroup() {
            ruleset.allow(&cgroup, landlock::READ)?;
        }
    }
    for path in DEVICES {
        ruleset.allow(Path::new(path), landlock::DEVICE)?;
    }
    for path in READ_DEVICES {
        ruleset.allow(Path::new(path), landlock::READ)?;
    }
    for path in &spec.options.read_paths {
        ruleset.allow(path, landlock::READ_EXEC)?;
    }
    if !ruleset.allow(spec.folder, landlock::workspace(abi))? {
        return Err(io::Error::new(io::ErrorKind::NotFound, "the workspace folder is gone"));
    }
    Ok(ruleset)
}

/// What the child does between `fork` and `exec`, as plain values: see `unix.rs` for why.
struct ChildSetup {
    limits: Rlimits,
    ruleset: RawFd,
    filter: Vec<libc::sock_filter>,
    /// The child's end of the socket the listener goes over.
    socket: RawFd,
    root: bool,
    /// Stellarator's process number.
    parent: libc::pid_t,
}

/// The steps of the child's setup, for the message when one fails.
const STEPS: [&str; 8] = [
    "starting a session",
    "setting the resource limits",
    "dropping capabilities",
    "setting no_new_privs",
    "enforcing the Landlock rules",
    "installing the seccomp filter",
    "handing the seccomp listener to Stellarator",
    "closing Stellarator's descriptors",
];

impl ChildSetup {
    /// # Safety
    /// Runs in the child between `fork` and `exec`: system calls only.
    unsafe fn run(&self) -> io::Result<()> {
        let mut step = 0u8;
        let result = self.steps(&mut step);
        if let Err(code) = result {
            // Tell the parent which step it was; it reads this when the spawn fails.
            libc::write(self.socket, (&step as *const u8).cast(), 1);
            return Err(io::Error::from_raw_os_error(code));
        }
        Ok(())
    }

    unsafe fn steps(&self, step: &mut u8) -> Result<(), i32> {
        // prctl is variadic and reads unsigned longs.
        const ZERO: libc::c_ulong = 0;
        unix::detach()?;
        // The shell dies with Stellarator (with the thread that forked it, strictly: every
        // command is forked on one thread that lives as long as the process, `spawner.rs`).
        if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL as libc::c_ulong, ZERO, ZERO, ZERO) != 0 || libc::getppid() != self.parent {
            return Err(libc::ESRCH);
        }
        *step = 7;
        unix::close_inherited()?;
        *step = 2;
        if self.root {
            // Root keeps no capability: not in the bounding set, so no program can get one back.
            for capability in 0..64 as libc::c_ulong {
                libc::prctl(libc::PR_CAPBSET_DROP, capability, ZERO, ZERO, ZERO);
            }
        }
        *step = 3;
        if libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1 as libc::c_ulong, ZERO, ZERO, ZERO) != 0 {
            return Err(unix::errno());
        }
        *step = 4;
        if landlock::restrict_self(self.ruleset) != 0 {
            return Err(unix::errno());
        }
        if self.root {
            *step = 2;
            // _LINUX_CAPABILITY_VERSION_3, this thread, and three empty sets.
            let header: [u32; 2] = [0x2008_0522, 0];
            let data = [0u32; 6];
            if libc::syscall(libc::SYS_capset, header.as_ptr(), data.as_ptr()) != 0 {
                return Err(unix::errno());
            }
        }
        *step = 5;
        let program = libc::sock_fprog { len: self.filter.len() as u16, filter: self.filter.as_ptr().cast_mut() };
        // Every argument as a full register: `syscall` is variadic and reads longs.
        let listener = libc::syscall(
            libc::SYS_seccomp,
            libc::SECCOMP_SET_MODE_FILTER as libc::c_long,
            libc::SECCOMP_FILTER_FLAG_NEW_LISTENER as libc::c_long,
            &program as *const libc::sock_fprog,
        ) as RawFd;
        if listener < 0 {
            return Err(unix::errno());
        }
        *step = 6;
        send_descriptor(self.socket, listener)?;
        // The command must not hold the listener: it could answer its own calls.
        libc::close(listener);
        // Last: the limit on open files counts the descriptors inherited from Stellarator, which
        // stay open until the shell starts, and the listener above needed a free number.
        *step = 1;
        self.limits.apply()?;
        libc::close(self.socket);
        Ok(())
    }
}

/// The byte that goes with the listener: no step's number, so that a failure after it (the
/// shell could not be started) is not taken for a step's.
const LISTENER_SENT: u8 = 0xff;

/// Sends `descriptor` over a Unix socket (`SCM_RIGHTS`).
unsafe fn send_descriptor(socket: RawFd, descriptor: RawFd) -> Result<(), i32> {
    let mut byte = LISTENER_SENT;
    let mut data = libc::iovec { iov_base: (&mut byte as *mut u8).cast(), iov_len: 1 };
    // Room for one descriptor, aligned as a control message header.
    let mut control = [0u64; 4];
    let mut message: libc::msghdr = std::mem::zeroed();
    message.msg_iov = &mut data;
    message.msg_iovlen = 1;
    message.msg_control = control.as_mut_ptr().cast();
    message.msg_controllen = libc::CMSG_SPACE(size_of::<RawFd>() as u32) as _;
    let header = libc::CMSG_FIRSTHDR(&message);
    (*header).cmsg_level = libc::SOL_SOCKET;
    (*header).cmsg_type = libc::SCM_RIGHTS;
    (*header).cmsg_len = libc::CMSG_LEN(size_of::<RawFd>() as u32) as _;
    std::ptr::copy_nonoverlapping((&descriptor as *const RawFd).cast::<u8>(), libc::CMSG_DATA(header), size_of::<RawFd>());
    if libc::sendmsg(socket, &message, libc::MSG_NOSIGNAL) < 0 {
        return Err(unix::errno());
    }
    Ok(())
}

/// Receives the descriptor the child sent.
fn receive_descriptor(socket: &OwnedFd) -> io::Result<OwnedFd> {
    let mut byte = 0u8;
    let mut data = libc::iovec { iov_base: (&mut byte as *mut u8).cast(), iov_len: 1 };
    let mut control = [0u64; 4];
    // SAFETY: a zeroed msghdr is valid; the buffers above outlive the call.
    unsafe {
        let mut message: libc::msghdr = std::mem::zeroed();
        message.msg_iov = &mut data;
        message.msg_iovlen = 1;
        message.msg_control = control.as_mut_ptr().cast();
        message.msg_controllen = size_of_val(&control) as _;
        if libc::recvmsg(socket.as_raw_fd(), &mut message, libc::MSG_CMSG_CLOEXEC) < 0 {
            return Err(io::Error::last_os_error());
        }
        let header = libc::CMSG_FIRSTHDR(&message);
        if header.is_null() || (*header).cmsg_level != libc::SOL_SOCKET || (*header).cmsg_type != libc::SCM_RIGHTS {
            return Err(io::Error::other("the child sent no seccomp listener"));
        }
        let mut descriptor: RawFd = -1;
        std::ptr::copy_nonoverlapping(libc::CMSG_DATA(header), (&mut descriptor as *mut RawFd).cast::<u8>(), size_of::<RawFd>());
        Ok(OwnedFd::from_raw_fd(descriptor))
    }
}

/// What the parent holds between making the command and starting it.
pub(crate) struct Prepared {
    /// Kept open until the child has enforced it.
    _ruleset: landlock::Ruleset,
    parent_socket: OwnedFd,
    child_socket: OwnedFd,
    processes: Option<u64>,
    threads: Option<u64>,
    record: Option<PathBuf>,
}

/// The shell command for `spec`, with the sandbox applied in the child before it starts.
pub(crate) fn prepare(spec: &Spec<'_>) -> Result<(Command, Prepared), Error> {
    let abi = landlock_abi(spec.options.landlock_abi).map_err(|reason| Error::Unsupported { reason })?;
    let ruleset = ruleset(abi, spec).map_err(|e| Error::Sandbox(format!("the Landlock rules could not be made: {e}")))?;

    let mut sockets = [0 as RawFd; 2];
    // SAFETY: socketpair fills the two-element array.
    if unsafe { libc::socketpair(libc::AF_UNIX, libc::SOCK_STREAM | libc::SOCK_CLOEXEC, 0, sockets.as_mut_ptr()) } != 0 {
        return Err(Error::Sandbox(format!("socketpair: {}", io::Error::last_os_error())));
    }
    // SAFETY: two descriptors we just made.
    let (parent_socket, child_socket) = unsafe { (OwnedFd::from_raw_fd(sockets[0]), OwnedFd::from_raw_fd(sockets[1])) };

    let (processes, threads) = (spec.options.limits.processes, spec.options.limits.threads);
    let setup = ChildSetup {
        // No RLIMIT_NPROC: the kernel counts every process and thread of the user against it, so
        // the commands of other samples would use up this one's allowance. The supervisor counts.
        limits: Rlimits::new(&spec.options.limits, None),
        ruleset: ruleset.raw_fd(),
        filter: seccomp::program(seccomp::Rules {
            network: spec.options.network,
            // Before ABI 6 Landlock does not keep signals inside; the supervisor does.
            mediate_signals: abi < 6,
            count_processes: processes.is_some(),
            count_threads: threads.is_some(),
        }),
        socket: child_socket.as_raw_fd(),
        // SAFETY: geteuid cannot fail.
        root: unsafe { libc::geteuid() } == 0,
        // SAFETY: getpid cannot fail.
        parent: unsafe { libc::getpid() },
    };

    let mut command = Command::new(unix::shell());
    command.arg("-c").arg(spec.command).current_dir(spec.cwd).env_clear().envs(spec.env.iter().map(|(k, v)| (k, v)));
    // SAFETY: `ChildSetup::run` makes system calls only, on values that live in the closure.
    unsafe { command.pre_exec(move || setup.run()) };
    let record = spec.record.map(Path::to_path_buf);
    Ok((command, Prepared { _ruleset: ruleset, parent_socket, child_socket, processes, threads, record }))
}

impl Prepared {
    /// The child runs the shell: take the listener it sent and start tracking its processes.
    pub(crate) fn started(self, pid: u32, folder: &Path) -> Result<Tracker, Error> {
        // Only the child's copy stays, so a child that died without sending reads as end-of-file.
        drop(self.child_socket);
        let listener = receive_descriptor(&self.parent_socket)
            .map_err(|e| Error::Sandbox(format!("the seccomp listener did not arrive: {e}")))?;
        let tracker = Tracker::new(listener, pid as i32, folder, self.processes, self.threads);
        if let Some(record) = &self.record {
            tracker.keep_record(record);
        }
        Ok(tracker)
    }

    /// Why the child did not start: the step of the sandbox setup that failed, if it was one.
    /// The child writes the listener's byte ([`LISTENER_SENT`]) once that is sent, and a step's
    /// number when a step fails; the last byte says which. Neither, or the listener's byte last:
    /// the setup was done and the shell itself did not start (a command line too long, say).
    pub(crate) fn spawn_failed(self, error: io::Error) -> Error {
        drop(self.child_socket);
        let mut last = None;
        // A message with a descriptor is read on its own, so one byte at a time.
        for _ in 0..4 {
            let mut byte = 0u8;
            // SAFETY: a one-byte read into a one-byte buffer; MSG_DONTWAIT keeps it from blocking.
            let read = unsafe { libc::recv(self.parent_socket.as_raw_fd(), (&mut byte as *mut u8).cast(), 1, libc::MSG_DONTWAIT) };
            if read != 1 {
                break;
            }
            last = Some(byte);
        }
        match last.and_then(|step| STEPS.get(step as usize)) {
            Some(step) => Error::Sandbox(format!("{step} failed: {error}")),
            None => Error::io(format!("Starting {}", unix::shell().display()), error),
        }
    }
}

/// Kills a child that started without a tracker.
pub(crate) fn kill_group(pid: u32) {
    if pid > 0 {
        // SAFETY: the child called setsid, so its group is its own, and it is unreaped.
        unsafe { libc::kill(-(pid as i32), libc::SIGKILL) };
    }
}

/// What this machine has, before the self-test.
pub(crate) fn probe() -> Support {
    let unavailable = |mechanism, reason: String| Support {
        available: false,
        mechanism,
        reason: Some(reason),
        enforces: Enforced::default(),
        notes: Vec::new(),
    };
    if !seccomp::ARCH_SUPPORTED {
        return unavailable(Mechanism::None, format!("no seccomp filter is written for {} processors", std::env::consts::ARCH));
    }
    let abi = match landlock_abi(None) {
        Ok(abi) => abi,
        Err(reason) => return unavailable(Mechanism::None, reason),
    };
    let mut notes = vec![
        "Unix sockets are not available to commands (socket pairs of the connected kinds are), and with the network off no other socket either.".to_string(),
        "A command can see whether a path exists outside the workspace, and its size and dates, but cannot list or read it.".to_string(),
    ];
    if abi < 6 {
        notes.push(format!(
            "Landlock version {abi}: signals are checked by Stellarator's supervisor instead of the kernel (Linux 6.12 does it in the kernel)."
        ));
    }
    Support {
        available: true,
        mechanism: Mechanism::Landlock { abi },
        reason: None,
        enforces: Enforced {
            writes_confined: true,
            reads_confined: true,
            network_blocked: true,
            signals_confined: true,
            process_tree_killed: true,
            system_v_closed: true,
            cpu_time: true,
            memory: true,
            processes: true,
            threads: true,
            file_size: true,
            open_files: true,
        },
        notes,
    }
}
