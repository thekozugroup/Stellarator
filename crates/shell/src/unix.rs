//! What Linux and macOS share: the shell, and the part of the child's setup that runs between
//! `fork` and `exec`.
//!
//! Code that runs there must be async-signal-safe: the process is a copy of a multi-threaded one,
//! and a lock another thread held at the fork (the allocator's, for one) is held forever in the
//! copy. So these functions make system calls on values prepared beforehand and do nothing else:
//! no allocation, no formatting, no `std::io::Error::new`.

use std::path::Path;
use std::sync::OnceLock;

use crate::run::Limits;

/// bash where there is one, else sh.
pub(crate) fn shell() -> &'static Path {
    static SHELL: OnceLock<&'static Path> = OnceLock::new();
    SHELL.get_or_init(|| {
        ["/bin/bash", "/usr/bin/bash", "/usr/local/bin/bash", "/bin/sh"]
            .into_iter()
            .map(Path::new)
            .find(|p| p.is_file())
            .unwrap_or(Path::new("/bin/sh"))
    })
}

pub(crate) fn errno() -> i32 {
    std::io::Error::last_os_error().raw_os_error().unwrap_or(libc::EIO)
}

/// The resource limits of a command, ready to apply in the child.
#[derive(Clone, Copy)]
pub(crate) struct Rlimits {
    entries: [(libc::c_int, u64, u64); 7],
    count: usize,
}

/// Linux: the stack limit of a command's processes, soft and hard alike, with a memory limit of
/// `memory`: Stellarator's own soft limit (8 MiB where it has none), at most `memory`.
/// `RLIMIT_DATA` does not count the stack, so a stack the command could raise without end would
/// be memory past the limit.
#[cfg(target_os = "linux")]
pub(crate) fn stack_bytes(memory: u64) -> u64 {
    let mut current = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
    // SAFETY: getrlimit fills the struct.
    let read = unsafe { libc::getrlimit(libc::RLIMIT_STACK, &mut current) } == 0;
    let soft = if read && current.rlim_cur != libc::RLIM_INFINITY { current.rlim_cur as u64 } else { 8 << 20 };
    soft.min(memory)
}

impl Rlimits {
    /// `user_processes`: the value for `RLIMIT_NPROC`, which the kernel compares with the number
    /// of processes of the whole user; `None` to leave it as it is.
    pub(crate) fn new(limits: &Limits, user_processes: Option<u64>) -> Self {
        let mut list = Self { entries: [(0, 0, 0); 7], count: 0 };
        // A core file would be written into the workspace.
        list.push(libc::RLIMIT_CORE as libc::c_int, 0, 0);
        if let Some(seconds) = limits.cpu_seconds {
            // SIGXCPU at the soft limit says why; SIGKILL a second later for a process that
            // ignores it.
            list.push(libc::RLIMIT_CPU as libc::c_int, seconds, seconds.saturating_add(1));
        }
        if let Some(bytes) = limits.file_bytes {
            list.push(libc::RLIMIT_FSIZE as libc::c_int, bytes, bytes);
        }
        if let Some(files) = limits.open_files {
            list.push(libc::RLIMIT_NOFILE as libc::c_int, files, files);
        }
        if let Some(total) = user_processes {
            list.push(libc::RLIMIT_NPROC as libc::c_int, total, total);
        }
        // macOS does not keep RLIMIT_DATA or RLIMIT_AS for memory that malloc maps; the monitor
        // thread watches memory there.
        #[cfg(target_os = "linux")]
        if let Some(bytes) = limits.memory_bytes {
            list.push(libc::RLIMIT_DATA as libc::c_int, bytes, bytes);
            let stack = stack_bytes(bytes);
            list.push(libc::RLIMIT_STACK as libc::c_int, stack, stack);
        }
        list
    }

    fn push(&mut self, resource: libc::c_int, soft: u64, hard: u64) {
        self.entries[self.count] = (resource, soft, hard);
        self.count += 1;
    }

    /// Applies the limits to the calling process. A limit above what the process may set is
    /// lowered to that. Returns the `errno` of a call that failed.
    ///
    /// # Safety
    /// Async-signal-safe; meant for the child between `fork` and `exec`.
    pub(crate) unsafe fn apply(&self) -> Result<(), i32> {
        for (resource, soft, hard) in &self.entries[..self.count] {
            let mut current = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
            if libc::getrlimit(*resource as _, &mut current) != 0 {
                return Err(errno());
            }
            let hard = (*hard as libc::rlim_t).min(current.rlim_max);
            let wanted = libc::rlimit { rlim_cur: (*soft as libc::rlim_t).min(hard), rlim_max: hard };
            if libc::setrlimit(*resource as _, &wanted) != 0 {
                return Err(errno());
            }
        }
        Ok(())
    }
}

/// Starts a session of the command's own (so that one signal reaches its process group, and it has
/// no terminal), and makes a write past the file size limit an error instead of a signal.
///
/// # Safety
/// Async-signal-safe; meant for the child between `fork` and `exec`.
pub(crate) unsafe fn detach() -> Result<(), i32> {
    if libc::setsid() < 0 {
        return Err(errno());
    }
    // Ignored signals stay ignored across exec: writes then fail with EFBIG, which tools report.
    libc::signal(libc::SIGXFSZ, libc::SIG_IGN);
    Ok(())
}

/// Marks every descriptor above stderr close-on-exec, so the command inherits nothing Stellarator
/// has open. Rust opens its own files that way already; libraries may not. Returns the `errno` of
/// a failure: a command must not start with Stellarator's descriptors.
///
/// # Safety
/// Async-signal-safe; meant for the child between `fork` and `exec`.
pub(crate) unsafe fn close_inherited() -> Result<(), i32> {
    #[cfg(target_os = "linux")]
    {
        // Linux 5.11; the sandbox needs 6.2. A container's own seccomp policy can still refuse it
        // (Docker's did before 20.10.6): then each descriptor that /proc/self/fd lists.
        let marked = libc::syscall(
            libc::SYS_close_range,
            3 as libc::c_long,
            u32::MAX as libc::c_long,
            libc::CLOSE_RANGE_CLOEXEC as libc::c_long,
        );
        if marked == 0 {
            return Ok(());
        }
        mark_listed()
    }
    #[cfg(not(target_os = "linux"))]
    {
        let mut limit = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
        let highest = if libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) == 0 {
            limit.rlim_cur.min(65_536) as libc::c_int
        } else {
            4096
        };
        for fd in 3..highest {
            let flags = libc::fcntl(fd, libc::F_GETFD);
            if flags >= 0 && flags & libc::FD_CLOEXEC == 0 {
                libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC);
            }
        }
        Ok(())
    }
}

/// Marks close-on-exec each descriptor above stderr that `/proc/self/fd` lists.
///
/// # Safety
/// Async-signal-safe: system calls and a buffer on the stack.
#[cfg(target_os = "linux")]
unsafe fn mark_listed() -> Result<(), i32> {
    let dir = libc::open(c"/proc/self/fd".as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC);
    if dir < 0 {
        return Err(errno());
    }
    // struct linux_dirent64: d_ino (8 bytes), d_off (8), d_reclen (2), d_type (1), d_name.
    let mut words = [0u64; 512];
    let result = 'listing: loop {
        let read = libc::syscall(libc::SYS_getdents64, dir as libc::c_long, words.as_mut_ptr(), size_of_val(&words));
        if read < 0 {
            break Err(errno());
        }
        if read == 0 {
            break Ok(());
        }
        let bytes = std::slice::from_raw_parts(words.as_ptr().cast::<u8>(), read as usize);
        let mut at = 0;
        while at + 19 < bytes.len() {
            let length = u16::from_ne_bytes([bytes[at + 16], bytes[at + 17]]) as usize;
            if length < 20 || at + length > bytes.len() {
                break 'listing Err(libc::EIO);
            }
            let mut fd: i64 = 0;
            let mut digits = 0;
            for &b in &bytes[at + 19..at + length] {
                if !b.is_ascii_digit() || digits > 10 {
                    break;
                }
                fd = fd * 10 + i64::from(b - b'0');
                digits += 1;
            }
            let fd = fd as libc::c_int;
            if digits > 0 && fd > 2 && fd != dir {
                let flags = libc::fcntl(fd, libc::F_GETFD);
                if flags >= 0 && flags & libc::FD_CLOEXEC == 0 && libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC) != 0 {
                    break 'listing Err(errno());
                }
            }
            at += length;
        }
    };
    libc::close(dir);
    result
}
