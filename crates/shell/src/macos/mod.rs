//! The macOS sandbox: Seatbelt, through `/usr/bin/sandbox-exec` with a profile made per command.
//!
//! `sandbox-exec` puts the profile on itself and starts the shell, and every process the shell
//! starts inherits it; nothing can take it off. Apple marks the tool deprecated, and it is what
//! Claude Code's and Codex CLI's sandboxes use: there is no other way to confine a child process
//! without an entitlement.
//!
//! Some parts of this module use what not every macOS release may have, so [`probe`] tries each
//! on the machine and the sandbox works without the ones that fail:
//!
//! - the mark ([`Mark`]): how every process of a command is found when the command ends, whatever
//!   session or process group it moved to;
//! - [`NO_NEW_SESSION`]: the fallback when the mark cannot be read, which keeps processes in the
//!   shell's session by refusing `setsid`;
//! - system calls that the profile's "refuse everything" does not cover, refused by number:
//!   [`NO_SYSTEM_V`], [`NO_LOGIN_NAME`], [`NO_CPU_MONITOR`];
//! - [`QUIET`]: refusals that are not written to the system log.

use std::ffi::{CStr, CString, OsString};
use std::io;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use crate::error::Error;
use crate::run::{LimitHit, Limits, Spec};
use crate::support::{Enforced, Mechanism, Support};
use crate::unix::{self, Rlimits};

/// Only this one: a `sandbox-exec` found on `PATH` could be anything.
const SANDBOX_EXEC: &str = "/usr/bin/sandbox-exec";

const PROFILE: &str = include_str!("profile.sbpl");

/// Added when the caller turns the network on: IPv4 and IPv6, name lookups, and the services TLS
/// libraries ask about certificates. Unix sockets stay closed except the resolver's
/// (`mDNSResponder`), which answers name lookups and the rest of DNS-SD: browsing and registering
/// Bonjour services.
///
/// Not here, though Codex allows it: `com.apple.SystemConfiguration.configd`. Its store gives any
/// client the short and the full name of the user at the console and the computer's name, and
/// Seatbelt can only allow the whole service. Name lookups do not use it. Without it a program sees
/// no proxy set in System Settings (curl, Python's `urllib`); the proxy variables still work.
const NETWORK: &str = r#"
; ---- The network (the caller turned it on) --------------------------------------------------------
(allow network-outbound (remote ip "*:*"))
(allow network-inbound (local ip "*:*"))
(allow network-bind (local ip "*:*"))
(allow network-outbound (literal "/private/var/run/mDNSResponder"))
(allow system-socket
  (require-all
    (socket-domain AF_SYSTEM)
    (socket-protocol 2)))
(allow mach-lookup
  (global-name "com.apple.SystemConfiguration.DNSConfiguration")
  (global-name "com.apple.dnssd.service")
  (global-name "com.apple.networkd")
  (global-name "com.apple.SecurityServer")
  (global-name "com.apple.ocspd")
  (global-name "com.apple.trustd")
  (global-name "com.apple.trustd.agent")
  (global-name "com.apple.TrustEvaluationAgent"))
(allow sysctl-read (sysctl-name-prefix "net.routetable."))
(allow file-read* (literal "/Library/Preferences/com.apple.networkd.plist"))
"#;

/// Refuses `setsid` ("Operation not permitted"), so that no process leaves the command's session
/// and the kill at its end reaches all of them. Used only where the mark cannot be read. It does
/// not cover a process started in a new session by `posix_spawn`.
const NO_NEW_SESSION: &str = r#"
; ---- No process leaves the command's session ------------------------------------------------------
(deny syscall-unix (syscall-number SYS_setsid))
"#;

/// Refuses the System V shared memory, semaphore and message queue calls. Seatbelt lets them
/// through under a profile that refuses everything else (a sandboxed `shmget` succeeded on macOS
/// 26), and their objects are shared by number with every program of the user.
const NO_SYSTEM_V: &str = r#"
; ---- System V shared memory, semaphores and message queues ----------------------------------------
(deny syscall-unix
  (syscall-number
    SYS_shmsys SYS_shmat SYS_shmctl SYS_shmdt SYS_shmget
    SYS_semsys SYS_semctl SYS_semget SYS_semop
    SYS_msgsys SYS_msgctl SYS_msgget SYS_msgsnd SYS_msgrcv))
"#;

/// Refuses `getlogin` ("Operation not permitted"): it answers with the user's login name, which the
/// kernel keeps in the session and `setsid` copies into a new one, and no Seatbelt operation
/// covers it. `logname`, Python's `os.getlogin()` and Perl's `getlogin` then fail as `whoami` does.
const NO_LOGIN_NAME: &str = r#"
; ---- The user's login name --------------------------------------------------------------------------
(deny syscall-unix (syscall-number SYS_getlogin))
"#;

/// Refuses `proc_rlimit_control`. It takes the number of any process of the same user, Seatbelt
/// does not check it, and it can make that process's CPU monitor fatal. Programs call it only for
/// themselves, through private interfaces (`proc_set_cpumon_params`).
const NO_CPU_MONITOR: &str = r#"
; ---- Another process's CPU and wake-up monitors ---------------------------------------------------
(deny syscall-unix (syscall-number SYS_proc_rlimit_control))
"#;

/// Files refused without a line in the system log: programs that read them at start would add one
/// each time. Without this block they are refused all the same, by the profile's first rule.
///
/// `.GlobalPreferences.plist` holds the time zone's city and its coordinates; CoreFoundation reads
/// it for the language and region, which come from `LANG` without it. Codex allows it.
const QUIET: &str = r#"
; ---- Refused without a line in the system log -----------------------------------------------------
(deny file-read* (with no-report)
  (literal "/Library/Preferences/.GlobalPreferences.plist"))
"#;

/// What [`probe`] found this macOS to accept.
static MARKS_WORK: AtomicBool = AtomicBool::new(false);
static SESSIONS_HELD: AtomicBool = AtomicBool::new(false);
static SYSTEM_V_CLOSED: AtomicBool = AtomicBool::new(false);
static LOGIN_NAME_HIDDEN: AtomicBool = AtomicBool::new(false);
static CPU_MONITOR_CLOSED: AtomicBool = AtomicBool::new(false);
static QUIET_WORKS: AtomicBool = AtomicBool::new(false);

/// The blocks of rules that [`probe`] tries, each with what says whether this macOS took it.
fn optional_rules() -> [(&'static str, &'static AtomicBool); 4] {
    [
        (NO_SYSTEM_V, &SYSTEM_V_CLOSED),
        (NO_LOGIN_NAME, &LOGIN_NAME_HIDDEN),
        (NO_CPU_MONITOR, &CPU_MONITOR_CLOSED),
        (QUIET, &QUIET_WORKS),
    ]
}

// The sandbox library's query function, part of libSystem. It is not in Apple's public headers;
// Chromium and WebKit call it the same way. `probe` checks that it answers as expected before
// anything relies on it.
extern "C" {
    fn sandbox_check(pid: libc::pid_t, operation: *const libc::c_char, kind: libc::c_int, ...) -> libc::c_int;
}
/// `SANDBOX_FILTER_GLOBAL_NAME | SANDBOX_CHECK_NO_REPORT`: the argument is a Mach service name,
/// and a refusal is not written to the log.
const BY_SERVICE_NAME_QUIETLY: libc::c_int = 2 | 0x4000_0000;

/// A name that only one command's profile allows: the profile's own fingerprint. A process is the
/// command's when it is sandboxed, its sandbox would let it look up `allowed` (a Mach service
/// that does not exist, so the rule gives it nothing), and would not let it look up `refused`.
/// The second test leaves out processes under a profile that allows everything.
struct Mark {
    allowed: CString,
    refused: CString,
}

impl Mark {
    fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos());
        let name = format!(
            "stellarator.sandbox.{}.{}.{nanos}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        );
        Self {
            refused: CString::new(format!("{name}.not")).expect("no NUL in the name"),
            allowed: CString::new(name).expect("no NUL in the name"),
        }
    }

    /// The mark every command of one sample's folder carries, the same in every Stellarator
    /// process: after a crash, the next one finds what the dead one's commands left by it
    /// ([`kill_leftovers`]). The name is a hash of the folder's path.
    fn for_folder(folder: &Path) -> Self {
        use std::os::unix::ffi::OsStrExt as _;
        // FNV-1a, 64 bits: stable across processes and releases, unlike the standard hasher.
        let hash = folder.as_os_str().as_bytes().iter().fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
        });
        let name = format!("stellarator.folder.{hash:016x}");
        Self {
            refused: CString::new(format!("{name}.not")).expect("no NUL in the name"),
            allowed: CString::new(name).expect("no NUL in the name"),
        }
    }

    /// The mark every command of every Stellarator carries: the process ceiling counts the user's
    /// processes without these ([`process_ceiling`]).
    fn for_commands() -> Self {
        Self { allowed: c"stellarator.command".to_owned(), refused: c"stellarator.command.not".to_owned() }
    }

    fn rule(&self) -> String {
        format!(
            "\n; This command's processes are found by this name when it ends.\n\
             (allow mach-lookup (global-name \"{}\"))\n",
            self.allowed.to_string_lossy()
        )
    }

    fn is_on(&self, pid: libc::pid_t) -> bool {
        let may_look_up = |name: &CStr| {
            // SAFETY: valid NUL-terminated strings; the function only reads them.
            unsafe { sandbox_check(pid, c"mach-lookup".as_ptr(), BY_SERVICE_NAME_QUIETLY, name.as_ptr()) == 0 }
        };
        // SAFETY: a null operation asks whether the process is sandboxed at all.
        let sandboxed = unsafe { sandbox_check(pid, std::ptr::null(), 0) } > 0;
        sandboxed && may_look_up(&self.allowed) && !may_look_up(&self.refused)
    }
}

/// Where the developer tools are: the folder `xcode-select` points at (Xcode, under whatever name
/// it is installed, or the Command Line Tools). `/usr/bin/git`, `python3` and `cc` are stubs that
/// run the programs in it. For Xcode it is the whole application: its tools load frameworks from
/// beside the `Developer` folder.
fn developer_folders() -> &'static [PathBuf] {
    static FOLDERS: OnceLock<Vec<PathBuf>> = OnceLock::new();
    FOLDERS.get_or_init(|| {
        let mut folders = Vec::new();
        for candidate in ["/var/db/xcode_select_link", "/Applications/Xcode.app/Contents/Developer"] {
            let Ok(real) = std::fs::canonicalize(candidate) else { continue };
            let application = real.ancestors().find(|p| p.extension().is_some_and(|e| e == "app"));
            let folder = application.unwrap_or(&real).to_path_buf();
            if folder.is_dir() && !folders.contains(&folder) {
                folders.push(folder);
            }
        }
        folders
    })
}

/// The profile for one command and the `-D` definitions it refers to.
fn profile(spec: &Spec<'_>, mark: Option<&Mark>) -> Result<(String, Vec<OsString>), Error> {
    let mut text = String::from(PROFILE);
    let mut definitions = Vec::new();
    let mut define = |key: &str, path: &Path| -> Result<(), Error> {
        let Some(value) = path.to_str() else {
            return Err(Error::InvalidOption(format!("{} is not UTF-8", path.display())));
        };
        definitions.push(OsString::from(format!("-D{key}={value}")));
        Ok(())
    };
    define("FOLDER", spec.folder)?;
    let extra = developer_folders().iter().map(PathBuf::as_path).chain(spec.options.read_paths.iter().map(PathBuf::as_path));
    for (index, path) in extra.enumerate() {
        // The real path: Seatbelt compares against what a path resolves to.
        let real = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let key = format!("READ_{index}");
        define(&key, &real)?;
        text.push_str(&format!(
            "\n(allow file-read* file-test-existence (subpath (param \"{key}\")))\n\
             (allow file-read-metadata file-test-existence (path-ancestors (param \"{key}\")))\n"
        ));
    }
    if spec.options.network {
        text.push_str(NETWORK);
    }
    for (rules, taken) in optional_rules() {
        if taken.load(Ordering::Relaxed) {
            text.push_str(rules);
        }
    }
    match mark {
        Some(mark) => text.push_str(&mark.rule()),
        None if SESSIONS_HELD.load(Ordering::Relaxed) => text.push_str(NO_NEW_SESSION),
        None => {}
    }
    text.push_str(&format!(
        "\n; Every command of this sample's folder: found by this name if Stellarator dies.\n\
         (allow mach-lookup (global-name \"{}\"))\n\
         ; Every command of every Stellarator: left out of the user's processes for the process ceiling.\n\
         (allow mach-lookup (global-name \"{}\"))\n",
        Mark::for_folder(spec.folder).allowed.to_string_lossy(),
        Mark::for_commands().allowed.to_string_lossy()
    ));
    Ok((text, definitions))
}

/// What the parent holds between making the command and starting it.
pub(crate) struct Prepared {
    mark: Option<Mark>,
}

/// `sandbox-exec -p <profile> -D... -- <shell> -c <command>`, with the session and the resource
/// limits set in the child before it starts.
pub(crate) fn prepare(spec: &Spec<'_>) -> Result<(Command, Prepared), Error> {
    let mark = MARKS_WORK.load(Ordering::Relaxed).then(Mark::new);
    let (profile, definitions) = profile(spec, mark.as_ref())?;
    let limits = Rlimits::new(&spec.options.limits, spec.options.limits.processes.map(process_ceiling));

    let mut command = Command::new(SANDBOX_EXEC);
    command.arg("-p").arg(profile).args(definitions).arg("--").arg(unix::shell()).arg("-c").arg(spec.command);
    command.current_dir(spec.cwd).env_clear().envs(spec.env.iter().map(|(k, v)| (k, v)));
    // SAFETY: system calls only, on values copied into the closure (see unix.rs).
    unsafe {
        command.pre_exec(move || {
            unix::detach().map_err(io::Error::from_raw_os_error)?;
            unix::close_inherited().map_err(io::Error::from_raw_os_error)?;
            limits.apply().map_err(io::Error::from_raw_os_error)
        })
    };
    Ok((command, Prepared { mark }))
}

impl Prepared {
    pub(crate) fn started(self, pid: u32, _folder: &Path) -> Result<Tracker, Error> {
        Ok(Tracker { root: pid as i32, mark: self.mark })
    }

    pub(crate) fn spawn_failed(self, error: io::Error) -> Error {
        Error::io(format!("Starting {SANDBOX_EXEC}"), error)
    }
}

/// Kills a child that started without a tracker.
pub(crate) fn kill_group(pid: u32) {
    if pid > 0 {
        // SAFETY: the child called setsid, so its group is its own, and it is unreaped.
        unsafe { libc::kill(-(pid as i32), libc::SIGKILL) };
    }
}

// libproc, part of libSystem.
const PROC_ALL_PIDS: u32 = 1;
const PROC_UID_ONLY: u32 = 4;
extern "C" {
    fn proc_listpids(kind: u32, info: u32, buffer: *mut libc::c_void, size: libc::c_int) -> libc::c_int;
}

/// `RLIMIT_NPROC` of a command. The kernel compares it with the number of processes of the whole
/// user, so it cannot be one command's limit (the commands of other samples would use it up); it
/// bounds what the commands start in the half second between two counts of their processes
/// ([`Tracker::over_limit`]).
///
/// It is the number of the user's own processes when the command starts, plus 4 times `processes`
/// (at least 1,024), and at most seven eighths of the user's limit, so that the user's other
/// programs, and Stellarator's own starts of `sandbox-exec`, keep the last eighth. "Own" leaves out
/// the processes of every command of every Stellarator ([`Mark::for_commands`]): counted, they
/// would raise the ceiling of each command that starts while others run. Taken per command, the
/// count follows the user's programs as they start and end. Where the mark cannot be read, the
/// count is the one taken when the first command started.
fn process_ceiling(processes: u64) -> u64 {
    static USER_LIMIT: OnceLock<u64> = OnceLock::new();
    let user_limit = *USER_LIMIT.get_or_init(user_limit);
    ceiling(users_own_processes(), processes, user_limit)
}

fn ceiling(own_processes: u64, processes: u64, user_limit: u64) -> u64 {
    own_processes.saturating_add(processes.saturating_mul(4).max(1024)).min(user_limit - user_limit / 8)
}

/// The user's processes that are not commands of a Stellarator.
fn users_own_processes() -> u64 {
    // SAFETY: geteuid cannot fail.
    let uid = unsafe { libc::geteuid() };
    if !MARKS_WORK.load(Ordering::Relaxed) {
        static AT_FIRST: OnceLock<u64> = OnceLock::new();
        return *AT_FIRST.get_or_init(|| user_pids(uid).len() as u64);
    }
    let commands = Mark::for_commands();
    user_pids(uid).into_iter().filter(|pid| !commands.is_on(*pid)).count() as u64
}

/// The most processes the user may have: this process's `RLIMIT_NPROC`, and `kern.maxprocperuid`,
/// which the kernel holds every user but root to.
fn user_limit() -> u64 {
    let mut own = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
    // SAFETY: an rlimit for the kernel to fill.
    let soft = match unsafe { libc::getrlimit(libc::RLIMIT_NPROC, &mut own) } {
        0 if own.rlim_cur > 0 => own.rlim_cur as u64,
        _ => u64::MAX,
    };
    let mut per_user: libc::c_int = 0;
    let mut size = size_of::<libc::c_int>();
    // SAFETY: a NUL-terminated name and a buffer of the size given.
    let read = unsafe {
        libc::sysctlbyname(
            c"kern.maxprocperuid".as_ptr(),
            (&mut per_user as *mut libc::c_int).cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    if read == 0 && per_user > 0 {
        soft.min(per_user as u64)
    } else {
        soft
    }
}

/// The processes of `uid`, the newest first. A command's processes are the user's: Seatbelt
/// refuses set-user-ID programs, so none of them can change its user.
fn user_pids(uid: u32) -> Vec<libc::pid_t> {
    // SAFETY: a null buffer asks for a size that fits every process; then a buffer of that size,
    // which the kernel fills with the user's processes and returns the bytes written.
    unsafe {
        let room = proc_listpids(PROC_UID_ONLY, uid, std::ptr::null_mut(), 0);
        if room <= 0 {
            return Vec::new();
        }
        let mut pids = vec![0 as libc::pid_t; room as usize / size_of::<libc::pid_t>() + 64];
        let bytes = (pids.len() * size_of::<libc::pid_t>()) as libc::c_int;
        let filled = proc_listpids(PROC_UID_ONLY, uid, pids.as_mut_ptr().cast(), bytes);
        pids.truncate(filled.max(0) as usize / size_of::<libc::pid_t>());
        pids
    }
}

/// The `count` newest processes on the machine, the newest first. The kernel puts each process it
/// makes at the head of its list, and fills a buffer from the head, so a small buffer holds the
/// newest.
fn newest_pids(count: usize) -> Vec<libc::pid_t> {
    let mut pids = vec![0 as libc::pid_t; count];
    let bytes = (pids.len() * size_of::<libc::pid_t>()) as libc::c_int;
    // SAFETY: a buffer of the size given, which the kernel fills and returns the bytes written.
    let filled = unsafe { proc_listpids(PROC_ALL_PIDS, 0, pids.as_mut_ptr().cast(), bytes) };
    pids.truncate(filled.max(0) as usize / size_of::<libc::pid_t>());
    pids
}

/// The newest processes looked at in each scan, before and after the list of all.
const NEWEST: usize = 16;
/// The process numbers tried above the newest process: the kernel gives the next process it makes
/// the next free number, so a process made after a list was taken has one of these.
const FRONTIER: i32 = 32;
/// The kernel's process numbers end below this and start again at 100.
const PID_MAX: i32 = 99_999;

/// The number `step` places after `pid` in the order the kernel hands numbers out.
fn number_after(pid: libc::pid_t, step: i32) -> libc::pid_t {
    let next = pid.saturating_add(step);
    if next >= PID_MAX {
        next - PID_MAX + 100
    } else {
        next
    }
}

/// Scans in a row that must find none of a command's processes before they count as gone.
/// macOS gives no signal for "the last one ended", and one scan is not a snapshot of one moment:
/// a process can end between the list and its check, after starting the next.
const QUIET_SCANS: u32 = 3;
/// The pause between two scans that found nothing.
const QUIET_PAUSE: Duration = Duration::from_millis(2);
/// How long the kill at the end of a command keeps finding processes before it gives up.
const GIVE_UP: Duration = Duration::from_secs(2);
/// How long no process under a folder's profile may be seen, scan after scan, before the folder is
/// deleted and its slot given to another sample ([`kill_leftovers`]): some 40 scans. A process
/// missed by the three scans at the end of a command (a chain of processes that each start the next
/// and end) is looked for this long once more, twice: when the workspace is closed, and when its
/// slot is taken again.
const SLOT_QUIET: Duration = Duration::from_millis(100);

/// One look for the processes `is_member` accepts; each is killed the moment it is found, with its
/// process group. Returns how many were found.
///
/// A list of processes is not taken in one moment: a process can end between the list and its
/// check, after it started another that is not in the list. So each scan looks at the newest
/// processes and the numbers the next ones get ([`FRONTIER`]), then at every process of the user,
/// then at the newest again: a chain of processes that each start the next and end is found by the
/// one alive at the moment.
///
/// The group holds the command's processes only (a group belongs to one session, and the command
/// started every session its processes are in), and one signal to it also reaches a process the
/// scan has not seen yet: the next one of such a chain, until it starts a session of its own.
fn scan(spared: Option<libc::pid_t>, is_member: &impl Fn(libc::pid_t) -> bool) -> usize {
    let own = std::process::id() as libc::pid_t;
    // SAFETY: getpgrp and geteuid cannot fail.
    let (own_group, uid) = unsafe { (libc::getpgrp(), libc::geteuid()) };
    let mut found = 0;
    let mut check = |pid: libc::pid_t| {
        if pid <= 0 || pid == own || Some(pid) == spared || !is_member(pid) {
            return;
        }
        found += 1;
        // SAFETY: signals to one process, found to be the command's a moment ago, and to its
        // process group, read before the process could end.
        unsafe {
            let group = libc::getpgid(pid);
            libc::kill(pid, libc::SIGKILL);
            if group > 1 && group != own_group {
                libc::kill(-group, libc::SIGKILL);
            }
        }
    };
    let newest = |check: &mut dyn FnMut(libc::pid_t)| {
        let pids = newest_pids(NEWEST);
        for pid in &pids {
            check(*pid);
        }
        if let Some(top) = pids.first() {
            for step in 1..=FRONTIER {
                check(number_after(*top, step));
            }
        }
    };
    newest(&mut check);
    for pid in user_pids(uid) {
        check(pid);
    }
    newest(&mut check);
    found
}

/// Kills every process that `is_member` accepts, scan after scan ([`scan`]), until [`QUIET_SCANS`]
/// scans in a row, over `quiet_for` at least, find none. `false` when processes were still found
/// after [`GIVE_UP`]. `spared` is left alone (a shell that was killed and not yet waited for).
fn kill_until_quiet(quiet_for: Duration, spared: Option<libc::pid_t>, is_member: impl Fn(libc::pid_t) -> bool) -> bool {
    let started = Instant::now();
    let mut quiet = 0;
    let mut quiet_since = started;
    let mut round = 0u64;
    loop {
        let began = Instant::now();
        if scan(spared, &is_member) == 0 {
            if quiet == 0 {
                quiet_since = began;
            }
            quiet += 1;
            if quiet >= QUIET_SCANS && quiet_since.elapsed() >= quiet_for {
                return true;
            }
            std::thread::sleep(QUIET_PAUSE);
        } else {
            quiet = 0;
            if started.elapsed() >= GIVE_UP {
                return false;
            }
            round += 1;
            std::thread::sleep(Duration::from_millis(round.min(10)));
        }
    }
}

/// The processes of one command: those under its profile (by the mark), and those in the session
/// its shell started.
pub(crate) struct Tracker {
    root: i32,
    mark: Option<Mark>,
}

impl Tracker {
    fn is_member(&self, pid: libc::pid_t) -> bool {
        // SAFETY: getsid reads one process's session number.
        let in_session = unsafe { libc::getsid(pid) } == self.root;
        in_session || self.mark.as_ref().is_some_and(|m| m.is_on(pid))
    }

    fn members(&self) -> Vec<libc::pid_t> {
        let own = std::process::id() as libc::pid_t;
        // SAFETY: geteuid cannot fail.
        let uid = unsafe { libc::geteuid() };
        user_pids(uid).into_iter().filter(|pid| *pid > 0 && *pid != own && self.is_member(*pid)).collect()
    }

    /// Nothing to answer on macOS: Seatbelt decides in the kernel.
    pub(crate) fn service(&self, wait: Duration) {
        std::thread::sleep(wait);
    }

    /// There is no cheap signal for "all gone" on macOS.
    pub(crate) fn hung_up(&self) -> bool {
        false
    }

    /// Whether [`QUIET_SCANS`] scans in a row find none of the command's processes. Takes a few
    /// milliseconds.
    pub(crate) fn is_empty(&self) -> bool {
        for scan in 0..QUIET_SCANS {
            if !self.members().is_empty() {
                return false;
            }
            if scan + 1 < QUIET_SCANS {
                std::thread::sleep(QUIET_PAUSE);
            }
        }
        true
    }

    /// Kills every process of the command. Returns whether none is left: [`QUIET_SCANS`] scans in a
    /// row found none within about two seconds. What these scans miss is looked for again, by the
    /// folder's mark, before the slot goes to another sample ([`kill_leftovers`]).
    pub(crate) fn kill(&self, root_running: bool) -> bool {
        if root_running {
            // SAFETY: the group is the shell's (it called setsid), and the shell is unreaped.
            unsafe { libc::kill(-self.root, libc::SIGKILL) };
        }
        // The shell itself stays a member until it is waited for.
        kill_until_quiet(Duration::ZERO, root_running.then_some(self.root), |pid| self.is_member(pid))
    }

    /// Stops every process of the command (SIGSTOP) until the value returned is dropped, which
    /// continues them: while the folder is measured. A process that runs during the walk could
    /// otherwise move what the walk has not reached yet into a folder it has read, every time (it
    /// can tell when a walk starts: the walk widens a folder its owner may not read, which a kqueue
    /// on it reports), or change back a mode the walk widened.
    pub(crate) fn pause(&self) -> Paused {
        let mut stopped: Vec<libc::pid_t> = Vec::new();
        // Stopped before the check (the command's own `kill -STOP`): left out, so that the check
        // does not continue it. Only another of the command's processes could continue it, and
        // those are stopped.
        let mut stopped_already: Vec<libc::pid_t> = Vec::new();
        // One found running may start another before it stops: until a look finds no new one.
        for _ in 0..8 {
            let found: Vec<libc::pid_t> = self
                .members()
                .into_iter()
                .filter(|pid| !stopped.contains(pid) && !stopped_already.contains(pid))
                .collect();
            if found.is_empty() {
                break;
            }
            for pid in found {
                if is_stopped_or_gone(pid) {
                    stopped_already.push(pid);
                    continue;
                }
                // SAFETY: a signal to one process, found to be the command's a moment ago.
                unsafe { libc::kill(pid, libc::SIGSTOP) };
                stopped.push(pid);
            }
        }
        // The signal stops a process at its next return from the kernel: wait for that, briefly.
        let deadline = Instant::now() + Duration::from_millis(20);
        for pid in &stopped {
            while !is_stopped_or_gone(*pid) && Instant::now() < deadline {
                std::thread::sleep(Duration::from_micros(200));
            }
        }
        Paused(stopped)
    }

    /// Bytes on the file system `device` that the command's processes hold in files they deleted
    /// but keep open: no folder lists them, and the disk is not freed until they are closed.
    pub(crate) fn held_bytes(&self, device: u64) -> u64 {
        let mut seen = std::collections::HashSet::new();
        let mut total = 0u64;
        for pid in self.members() {
            for fd in vnode_descriptors(pid) {
                // SAFETY: a zeroed struct of plain numbers, filled by the kernel up to its size.
                let mut info: VnodeFdInfo = unsafe { std::mem::zeroed() };
                let size = size_of::<VnodeFdInfo>() as libc::c_int;
                let filled = unsafe { libc::proc_pidfdinfo(pid, fd, PROC_PIDFDVNODEINFO, (&mut info as *mut VnodeFdInfo).cast(), size) };
                if filled < size {
                    continue;
                }
                let stat = &info.pvi.vi_stat;
                let regular = stat.vst_mode & libc::S_IFMT == libc::S_IFREG;
                if regular && stat.vst_nlink == 0 && stat.vst_dev as i32 as u64 == device && seen.insert(stat.vst_ino) {
                    total = total.saturating_add((stat.vst_blocks.max(0) as u64).saturating_mul(512));
                }
            }
        }
        total
    }

    /// The limits the kernel does not keep on macOS, checked from outside: the number of the
    /// command's processes, and the memory of each.
    pub(crate) fn over_limit(&self, limits: &Limits) -> Option<LimitHit> {
        let members = self.members();
        if limits.processes.is_some_and(|limit| members.len() as u64 > limit) {
            return Some(LimitHit::Processes);
        }
        // macOS bounds the open files of the whole computer only: one command could take them all
        // (256 processes of 1,024 files each, with the defaults) and keep every program of every
        // user from opening a file until it ends.
        if limits.open_files.is_some() {
            let open: u64 = members.iter().map(|pid| descriptors(*pid).len() as u64).sum();
            if open > files_ceiling() {
                return Some(LimitHit::OpenFiles);
            }
        }
        let limit = limits.memory_bytes?;
        let over = members.into_iter().any(|pid| {
            // SAFETY: the kernel fills a zeroed rusage_info_v2 for flavor 2.
            let footprint = unsafe {
                let mut usage: libc::rusage_info_v2 = std::mem::zeroed();
                let buffer = (&mut usage as *mut libc::rusage_info_v2).cast();
                if libc::proc_pid_rusage(pid, libc::RUSAGE_INFO_V2, buffer) != 0 {
                    return false;
                }
                usage.ri_phys_footprint
            };
            footprint > limit
        });
        over.then_some(LimitHit::Memory)
    }
}

/// The processes [`Tracker::pause`] stopped; continued (SIGCONT) when dropped.
pub(crate) struct Paused(Vec<libc::pid_t>);

impl Drop for Paused {
    fn drop(&mut self) {
        for pid in &self.0 {
            // SAFETY: a signal to a process this stopped a moment ago; stopped, it cannot end
            // unless killed, and its number is not given out again so soon.
            unsafe { libc::kill(*pid, libc::SIGCONT) };
        }
    }
}

/// Whether `pid` is stopped, or no longer there.
fn is_stopped_or_gone(pid: libc::pid_t) -> bool {
    // SAFETY: a zeroed struct of plain numbers, filled by the kernel up to its size.
    let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    let size = size_of::<libc::proc_bsdinfo>() as libc::c_int;
    let filled = unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDTBSDINFO, 0, (&mut info as *mut libc::proc_bsdinfo).cast(), size) };
    filled < size || info.pbi_status == libc::SSTOP || info.pbi_status == libc::SZOMB
}

/// `PROC_PIDFDVNODEINFO` of `<sys/proc_info.h>`: what an open file is.
const PROC_PIDFDVNODEINFO: libc::c_int = 1;

/// `struct proc_fileinfo`.
#[repr(C)]
struct ProcFileInfo {
    open_flags: u32,
    status: u32,
    offset: libc::off_t,
    kind: i32,
    guard_flags: u32,
}

/// `struct vnode_fdinfo`.
#[repr(C)]
struct VnodeFdInfo {
    pfi: ProcFileInfo,
    pvi: libc::vnode_info,
}

/// The descriptors of `pid` that are files or folders.
fn vnode_descriptors(pid: libc::pid_t) -> Vec<libc::c_int> {
    descriptors(pid).into_iter().filter(|f| f.proc_fdtype == libc::PROX_FDTYPE_VNODE as u32).map(|f| f.proc_fd).collect()
}

/// The open files of `pid`, of every kind.
fn descriptors(pid: libc::pid_t) -> Vec<libc::proc_fdinfo> {
    let entry = size_of::<libc::proc_fdinfo>();
    // SAFETY: a null buffer asks for the size; then a buffer of that size, filled by the kernel.
    unsafe {
        let room = libc::proc_pidinfo(pid, libc::PROC_PIDLISTFDS, 0, std::ptr::null_mut(), 0);
        if room <= 0 {
            return Vec::new();
        }
        let mut list: Vec<libc::proc_fdinfo> = (0..room as usize / entry + 16).map(|_| std::mem::zeroed()).collect();
        let bytes = (list.len() * entry) as libc::c_int;
        let filled = libc::proc_pidinfo(pid, libc::PROC_PIDLISTFDS, 0, list.as_mut_ptr().cast(), bytes);
        list.truncate(filled.max(0) as usize / entry);
        list
    }
}

/// The most files a command's processes may hold open together ([`LimitHit::OpenFiles`]): a
/// sixteenth of the files the whole computer may have open, at least 1,024.
fn files_ceiling() -> u64 {
    static CEILING: OnceLock<u64> = OnceLock::new();
    *CEILING.get_or_init(|| (computers_files() / 16).max(1024))
}

/// `kern.maxfiles`: the files the whole computer may have open; 12,288 (macOS's smallest) if
/// unreadable.
fn computers_files() -> u64 {
    let mut most: libc::c_int = 0;
    let mut size = size_of::<libc::c_int>();
    // SAFETY: a NUL-terminated name and a buffer of the size given.
    let read = unsafe {
        libc::sysctlbyname(c"kern.maxfiles".as_ptr(), (&mut most as *mut libc::c_int).cast(), &mut size, std::ptr::null_mut(), 0)
    };
    if read == 0 && most > 0 {
        most as u64
    } else {
        12_288
    }
}

/// Kills what the commands of a sample's folder left running, before the folder is deleted or
/// used again: every process whose profile carries the folder's mark ([`Mark::for_folder`]). Such
/// a process would reach a new folder at the same path, since the profile names the folder by its
/// path. Returns whether scans then found none for [`SLOT_QUIET`]; when not, the slot must not be
/// given to another sample yet. Where the sandbox library does not answer as expected (`support()`
/// reports `process_tree_killed: false`), none is found.
pub(crate) fn kill_leftovers(folder: &Path, _record: &Path) -> bool {
    let mark = Mark::for_folder(folder);
    kill_until_quiet(SLOT_QUIET, None, |pid| mark.is_on(pid))
}

fn sandbox_exec(extra: &str, program: &[&str]) -> Command {
    let mut command = Command::new(SANDBOX_EXEC);
    command.arg("-p").arg(format!("{PROFILE}{NETWORK}{extra}")).arg("-DFOLDER=/private/var/empty").arg("--").args(program);
    command.env_clear().stdin(std::process::Stdio::null());
    command
}

/// Whether `sandbox-exec` accepts the profile with `extra` added, by running `/usr/bin/true` under
/// it.
fn accepts(extra: &str) -> Result<(), String> {
    let output = sandbox_exec(extra, &["/usr/bin/true"])
        .output()
        .map_err(|e| format!("{SANDBOX_EXEC} could not be started: {e}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!("{SANDBOX_EXEC} refused the profile: {}", String::from_utf8_lossy(&output.stderr).trim()))
    }
}

/// Whether a command's processes can be told by their mark on this macOS: a process under a
/// profile with a mark must show it, and must not show another mark; this process, which has no
/// sandbox, must show none.
fn marks_work() -> bool {
    let (mark, other) = (Mark::new(), Mark::new());
    let Ok(mut child) = sandbox_exec(&mark.rule(), &["/bin/sleep", "10"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
    else {
        return false;
    };
    let pid = child.id() as libc::pid_t;
    // The profile is on once `sandbox-exec` has become `sleep`.
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut shown = false;
    while !shown && Instant::now() < deadline {
        shown = mark.is_on(pid);
        if !shown {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    let exact = !other.is_on(pid) && !mark.is_on(std::process::id() as libc::pid_t) && !mark.is_on(1);
    let _ = child.kill();
    let _ = child.wait();
    shown && exact
}

/// What this machine has, before the self-test.
pub(crate) fn probe() -> Support {
    if !Path::new(SANDBOX_EXEC).is_file() {
        return Support::none(format!("{SANDBOX_EXEC} is not on this Mac"));
    }
    if let Err(reason) = accepts("") {
        return Support::none(reason);
    }
    let marks = marks_work();
    let sessions_held = !marks && accepts(NO_NEW_SESSION).is_ok();
    // One start of sandbox-exec when this macOS takes every block, one per block when it does not.
    let all: String = optional_rules().iter().map(|(rules, _)| *rules).collect();
    let all_taken = accepts(&all).is_ok();
    for (rules, taken) in optional_rules() {
        taken.store(all_taken || accepts(rules).is_ok(), Ordering::Relaxed);
    }
    MARKS_WORK.store(marks, Ordering::Relaxed);
    SESSIONS_HELD.store(sessions_held, Ordering::Relaxed);
    let system_v_closed = SYSTEM_V_CLOSED.load(Ordering::Relaxed);

    let mut notes = vec![
        "Apple marks sandbox-exec deprecated; a macOS release without it would leave Stellarator without a sandbox.".to_string(),
        "Memory and the number of processes are checked twice a second, not held by the kernel: a command can pass either limit for up to half a second.".to_string(),
        "Unix sockets are not available to commands, except, with the network on, the system resolver's (mDNSResponder), which also browses and registers Bonjour services (the services this Mac advertises carry its computer name). With the network off, only socket pairs between a command's own processes work.".to_string(),
        "A command can read the command line and environment of every process of the user, Stellarator's own as it started included, and the name and user of every process: the kernel answers these whatever the profile says. Start Stellarator without tokens in its environment.".to_string(),
    ];
    if !marks {
        notes.push(if sessions_held {
            "The processes of a command cannot be told by their sandbox on this macOS, so setsid is refused instead; a process started in a new session by posix_spawn is not killed with its command, and keeps access to its folder's path, which a later sample of the same slot gets.".to_string()
        } else {
            "The processes of a command cannot be told by their sandbox on this macOS: a process that starts its own session is not killed with its command, and keeps access to its folder's path, which a later sample of the same slot gets.".to_string()
        });
    }
    if !system_v_closed {
        notes.push("System V shared memory is not closed on this macOS: a command can attach a segment of another program of the user.".to_string());
    }
    if !LOGIN_NAME_HIDDEN.load(Ordering::Relaxed) {
        notes.push("getlogin is not refused on this macOS: a command can read the user's login name (logname), so output that is exported should have it replaced.".to_string());
    }
    if !CPU_MONITOR_CLOSED.load(Ordering::Relaxed) {
        notes.push("proc_rlimit_control is not refused on this macOS: a command can make the CPU monitor of another process of the user fatal.".to_string());
    }
    Support {
        available: true,
        mechanism: Mechanism::Seatbelt,
        reason: None,
        enforces: Enforced {
            writes_confined: true,
            reads_confined: true,
            network_blocked: true,
            signals_confined: true,
            process_tree_killed: marks,
            system_v_closed,
            cpu_time: true,
            memory: true,
            processes: true,
            // Not counted on macOS (docs/shell-sandbox.md).
            threads: false,
            file_size: true,
            open_files: true,
        },
        notes,
    }
}

#[cfg(test)]
mod tests {
    use super::{ceiling, number_after};

    #[test]
    fn the_process_ceiling_leaves_the_user_an_eighth() {
        // The user's own processes plus 4 times the command's limit, at least 1,024.
        assert_eq!(ceiling(300, 256, 10_000), 1324);
        assert_eq!(ceiling(300, 1000, 10_000), 4300);
        // Never more than seven eighths of the user's limit, however many the user runs.
        assert_eq!(ceiling(2000, 256, 2784), 2436);
        assert_eq!(ceiling(u64::MAX, u64::MAX, 2784), 2436);
    }

    #[test]
    fn process_numbers_start_again_at_100() {
        assert_eq!(number_after(500, 1), 501);
        assert_eq!(number_after(99_997, 1), 99_998);
        assert_eq!(number_after(99_998, 1), 100);
        assert_eq!(number_after(99_998, 3), 102);
    }
}
