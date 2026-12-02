//! The reaper: a process that sweeps the bases at once when Stellarator dies.
//!
//! When Stellarator is killed (SIGKILL, the out-of-memory killer, a forced quit), its commands'
//! first processes die with it (`PR_SET_PDEATHSIG`), but what they started in the background is
//! reparented and runs on. The sweep of the next Stellarator that opens the same base kills those
//! processes and deletes their folders; until then they would run, with the network where the run
//! had it on.
//!
//! So the first command starts this program again as a small helper, with one argument that no
//! one types ([`ARGUMENT`]): a hook that runs before `main` in every program that links this crate
//! sees it and runs [`reap`] instead of the program. The helper is in a session of its own, holds
//! nothing of Stellarator's but a socket, and waits for Stellarator to end (a pidfd). Stellarator
//! writes each base it runs commands in to the socket. When Stellarator has ended, the helper opens
//! each base as the next Stellarator would: the sweep kills what the commands left (by the
//! sessions the supervisor noted, and by the folder) and deletes the folders whose lock is free.
//! Then it exits.
//!
//! If the helper is killed too (the whole process group, a cgroup), the next Stellarator that
//! opens the base still sweeps it.

use std::collections::HashSet;
use std::ffi::OsStr;
use std::io::Read as _;
use std::os::fd::{AsRawFd as _, FromRawFd as _, OwnedFd};
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// The helper's argument: this program, started with it, is the reaper.
const ARGUMENT: &str = "--stellarator-shell-reaper-1";

/// The helper's name in `ps`.
pub(crate) const NAME: &str = "stellarator-shell-reaper";

/// What the parent holds: its end of the helper's socket, and the bases written to it so far.
struct Watched {
    socket: OwnedFd,
    bases: HashSet<PathBuf>,
}

fn watched() -> Option<&'static Mutex<Watched>> {
    static WATCHED: OnceLock<Option<Mutex<Watched>>> = OnceLock::new();
    WATCHED.get_or_init(|| start().map(|socket| Mutex::new(Watched { socket, bases: HashSet::new() }))).as_ref()
}

/// Starts the helper; the end of its socket this process writes to.
fn start() -> Option<OwnedFd> {
    // Kept in the program: the hook below is in this file, which the linker then keeps.
    std::hint::black_box(&HOOK);
    if in_appimage() {
        return None;
    }
    let mut ends = [0; 2];
    // SAFETY: socketpair fills the two-element array. A socket rather than a pipe: a write after
    // the helper ended fails without SIGPIPE (MSG_NOSIGNAL).
    if unsafe { libc::socketpair(libc::AF_UNIX, libc::SOCK_STREAM | libc::SOCK_CLOEXEC, 0, ends.as_mut_ptr()) } != 0 {
        return None;
    }
    // SAFETY: two descriptors just made.
    let (theirs, ours) = unsafe { (OwnedFd::from_raw_fd(ends[0]), OwnedFd::from_raw_fd(ends[1])) };
    let mut command = std::process::Command::new("/proc/self/exe");
    command
        .arg0(NAME)
        .arg(ARGUMENT)
        .arg(std::process::id().to_string())
        .stdin(theirs)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .current_dir("/");
    // SAFETY: system calls only, between fork and exec.
    unsafe {
        command.pre_exec(|| {
            // A session of its own: a signal to Stellarator's terminal or process group does not
            // reach it. Nothing of Stellarator's open files goes with it but the socket.
            libc::setsid();
            crate::unix::close_inherited().map_err(std::io::Error::from_raw_os_error)
        });
    }
    // Not waited for: it ends after this process.
    command.spawn().ok()?;
    Some(ours)
}

/// Whether this program runs from an AppImage's mount. The AppImage runtime unmounts it once no
/// process holds the pipe it gave the program, and the helper does not hold it (it closes what it
/// inherits): when Stellarator ends, the helper could no longer load the code that sweeps, and
/// would die of SIGBUS. There the next Stellarator that opens the base sweeps it, as without the
/// helper.
fn in_appimage() -> bool {
    let Some(appdir) = std::env::var_os("APPDIR").map(PathBuf::from) else { return false };
    // An empty or relative value names no mount (and every path starts with the empty one).
    appdir.is_absolute() && appdir != Path::new("/") && std::fs::read_link("/proc/self/exe").is_ok_and(|exe| exe.starts_with(&appdir))
}

/// Has the helper sweep `base` when this process ends. Best effort: without the helper, the next
/// Stellarator that opens the base sweeps it.
pub(crate) fn watch(base: &Path) {
    let Some(watched) = watched() else { return };
    let mut watched = watched.lock().unwrap_or_else(|e| e.into_inner());
    if watched.bases.contains(base) {
        return;
    }
    let mut record = base.as_os_str().as_bytes().to_vec();
    record.push(0);
    // SAFETY: a send of a buffer we own on a socket we hold; MSG_NOSIGNAL: no SIGPIPE.
    let sent = unsafe { libc::send(watched.socket.as_raw_fd(), record.as_ptr().cast(), record.len(), libc::MSG_NOSIGNAL) };
    if sent == record.len() as isize {
        watched.bases.insert(base.to_path_buf());
    }
}

/// Runs before `main` in every program that links this crate (glibc and musl run `.init_array`),
/// and does nothing unless the program was started as the helper.
#[used]
#[link_section = ".init_array"]
static HOOK: extern "C" fn() = hook;

extern "C" fn hook() {
    let Ok(arguments) = std::fs::read("/proc/self/cmdline") else { return };
    let mut arguments = arguments.split(|b| *b == 0);
    let (_, Some(argument), Some(parent)) = (arguments.next(), arguments.next(), arguments.next()) else { return };
    if argument != ARGUMENT.as_bytes() {
        return;
    }
    let parent = std::str::from_utf8(parent).ok().and_then(|p| p.parse::<i32>().ok()).unwrap_or(0);
    let _ = std::panic::catch_unwind(|| reap(parent));
    // SAFETY: ends this process without running the program's `main`.
    unsafe { libc::_exit(0) }
}

/// The helper: waits for `parent` to end, reading the bases it sends, then sweeps them.
fn reap(parent: i32) {
    // SAFETY: signal dispositions of this process only; a terminal's signals do not end it.
    unsafe {
        libc::signal(libc::SIGINT, libc::SIG_IGN);
        libc::signal(libc::SIGHUP, libc::SIG_IGN);
    }
    // SAFETY: stdin is the socket from the parent.
    let mut socket = unsafe { std::fs::File::from_raw_fd(0) };
    // SAFETY: pidfd_open on a number; the result is checked.
    let pidfd = unsafe { libc::syscall(libc::SYS_pidfd_open, parent, 0) } as i32;
    // The pidfd names the parent only if it was still the parent once opened.
    // SAFETY: getppid cannot fail.
    let alive = pidfd >= 0 && unsafe { libc::getppid() } == parent;
    let mut received = Vec::new();
    let mut open = true;
    if alive {
        loop {
            let mut polls = [
                libc::pollfd { fd: pidfd, events: libc::POLLIN, revents: 0 },
                libc::pollfd { fd: if open { 0 } else { -1 }, events: libc::POLLIN, revents: 0 },
            ];
            // SAFETY: two valid pollfds (a negative descriptor is skipped).
            let ready = unsafe { libc::poll(polls.as_mut_ptr(), 2, if open { -1 } else { 2000 }) };
            if ready < 0 && std::io::Error::last_os_error().raw_os_error() == Some(libc::EINTR) {
                continue;
            }
            // The parent ended; or its end of the socket closed and it did not end within 2 s (it
            // ran another program, which no longer holds the workspaces).
            if ready <= 0 || polls[0].revents != 0 {
                break;
            }
            if polls[1].revents != 0 {
                let mut buffer = [0u8; 4096];
                match socket.read(&mut buffer) {
                    Ok(0) | Err(_) => open = false,
                    Ok(read) => received.extend_from_slice(&buffer[..read]),
                }
            }
        }
    }
    // What the parent wrote last.
    let _ = socket.read_to_end(&mut received);
    let bases: HashSet<&[u8]> = received.split(|b| *b == 0).filter(|b| !b.is_empty()).collect();
    for base in bases {
        let base = Path::new(OsStr::from_bytes(base));
        if base.is_dir() {
            // Opening sweeps: what the dead parent's commands left is killed, then deleted.
            let _ = crate::Workspaces::open(base);
        }
    }
    if pidfd >= 0 {
        // SAFETY: a descriptor this process opened.
        unsafe { libc::close(pidfd) };
    }
}
