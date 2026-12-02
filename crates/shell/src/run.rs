//! Running one command in a workspace: the options, the result, and the part that is the same on
//! every platform (the environment, the output caps, the timeout and the watch on the folder's
//! size). What confines the command is in `linux/` and `macos/`.

use std::path::PathBuf;
use std::time::Duration;

use crate::error::Error;
use crate::workspace::Workspace;

/// Limits on a command's processes.
///
/// `None` leaves a limit off. Each is per process except `processes`, which is for the whole
/// command: see `docs/shell-sandbox.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limits {
    /// Seconds of processor time one process may use; it is ended with SIGXCPU.
    pub cpu_seconds: Option<u64>,
    /// Bytes of memory one process may use. Linux: its private memory (`RLIMIT_DATA`), so an
    /// allocation past it fails; shared anonymous memory, memfd files and stack-like mappings,
    /// which that limit does not count, are refused, the stack's limit is fixed, and a process
    /// whose resident memory is over this and its stack limit anyway (a moved stack) is found by
    /// the check twice a second, which stops the command. macOS: its footprint is checked twice a
    /// second and the command is stopped when one process is over.
    pub memory_bytes: Option<u64>,
    /// Processes the command may have at once, the shell included. Linux: starting one more fails
    /// ("Resource temporarily unavailable"). macOS: the processes are counted twice a second and
    /// the command is stopped when it has more.
    pub processes: Option<u64>,
    /// Threads the command may have at once, over all its processes (a process's first thread
    /// counts). Linux: starting one more fails ("Resource temporarily unavailable"), as at the
    /// kernel's own limit. macOS: not counted. The default is 2,048, or 64 per processor where
    /// that is more, and at most a sixteenth of the user's own limit (`ulimit -u`).
    pub threads: Option<u64>,
    /// The largest file a process may write; a write past it fails with "File too large".
    pub file_bytes: Option<u64>,
    /// Open files per process. macOS: also, the command's processes may hold at most a sixteenth
    /// of the files the whole computer may have open (`kern.maxfiles`) together, counted twice a
    /// second; `None` turns off both.
    pub open_files: Option<u64>,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            cpu_seconds: Some(240),
            memory_bytes: Some(4 << 30),
            processes: Some(256),
            threads: Some(default_threads()),
            file_bytes: Some(256 << 20),
            open_files: Some(1024),
        }
    }
}

/// [`Limits::threads`]' default: room for the thread pools that runtimes size by the number of
/// processors (a Java runtime's collectors and compilers, `go build`, `cargo`), well below the
/// kernel's own per-user limit. The kernel counts every thread of the user against that limit
/// (`ulimit -u`), the user's own programs' and Stellarator's included, so where it is low (4,096
/// on some distributions) a sixteenth of it, at least 128: 16 commands at the default then fit.
fn default_threads() -> u64 {
    let processors = std::thread::available_parallelism().map_or(1, |n| n.get() as u64);
    let room = processors.saturating_mul(64).max(2048);
    match user_tasks_limit() {
        Some(limit) => room.min((limit / 16).max(128)),
        None => room,
    }
}

/// The soft limit on the user's processes and threads (`RLIMIT_NPROC`), if there is one.
fn user_tasks_limit() -> Option<u64> {
    #[cfg(unix)]
    {
        let mut limit = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
        // SAFETY: getrlimit fills the struct.
        if unsafe { libc::getrlimit(libc::RLIMIT_NPROC, &mut limit) } == 0 && limit.rlim_cur != libc::RLIM_INFINITY {
            return Some(limit.rlim_cur);
        }
        None
    }
    #[cfg(not(unix))]
    {
        None
    }
}

/// How one command runs.
#[derive(Debug, Clone)]
pub struct RunOptions {
    /// The command and everything it started are killed after this long.
    pub timeout: Duration,
    /// `false` (the default): no network at all, the computer's own addresses included.
    /// `true`: IPv4 and IPv6 as the user has them; on macOS also the system resolver's Unix
    /// socket, which besides name lookups browses and registers Bonjour services.
    pub network: bool,
    /// The most bytes kept of stdout, and of stderr. Past it the beginning and the end are kept
    /// and the middle is dropped; the command keeps running.
    pub max_output_bytes: usize,
    /// Variables added to the command's environment, which otherwise holds a fixed short list
    /// (`PATH`, `HOME`, `TMPDIR`, `USER`, `SHELL`, `LANG`, `TERM`, `TZ`, `PWD`) and nothing of
    /// Stellarator's own. `HOME`, `TMPDIR` and `PWD` cannot be set here.
    pub env: Vec<(String, String)>,
    /// More folders or files the command may read and run, besides the system's: a toolchain in
    /// the user's home folder, for example. Their paths are then visible to the command.
    pub read_paths: Vec<PathBuf>,
    pub limits: Limits,
    /// Linux: let the command read all of `/proc`, as `ps`, `top` and the Java runtime expect. It
    /// then sees the names and command lines of every process on the computer (never their
    /// environment or memory). Off by default: only its own numbers (`/proc/cpuinfo`, `meminfo`,
    /// ...) are readable. No effect on macOS, where `ps` is refused (it is set-user-ID), and the
    /// kernel's record of any process by its number (`sysctl`: name, user, parent and start time)
    /// and the command line and environment of any process of the user are readable either way:
    /// see `docs/shell-sandbox.md`.
    pub show_processes: bool,
    /// For this crate's tests: use Landlock as a kernel with this ABI would.
    #[doc(hidden)]
    pub landlock_abi: Option<u32>,
}

impl Default for RunOptions {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(60),
            network: false,
            max_output_bytes: 128 * 1024,
            env: Vec::new(),
            read_paths: Vec::new(),
            limits: Limits::default(),
            show_processes: false,
            landlock_abi: None,
        }
    }
}

/// One output stream of a command, capped.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Captured {
    /// The whole output, or its beginning when it was cut. Bytes that are not UTF-8 are replaced.
    pub text: String,
    /// The end of the output when it was cut; empty otherwise.
    pub tail: String,
    /// Bytes dropped between `text` and `tail`.
    pub omitted_bytes: u64,
    /// Bytes the command wrote.
    pub total_bytes: u64,
}

impl Captured {
    /// Whether the output was over the cap.
    pub fn truncated(&self) -> bool {
        self.omitted_bytes > 0
    }
}

/// A limit that stopped a command, other than the timeout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LimitHit {
    /// The sample's folder grew past its size cap (`WorkspaceOptions::max_bytes`), counting the
    /// files the command deleted but keeps open; or a folder in it could not be read.
    WorkspaceSize,
    /// The sample's folder grew past its cap on files, folders and symlinks
    /// (`WorkspaceOptions::max_entries`).
    WorkspaceEntries,
    /// A process was over `memory_bytes`. Linux: its resident memory was over it and its stack
    /// limit, held in a way `RLIMIT_DATA` does not count. macOS: its footprint.
    Memory,
    /// macOS: the command had more than `processes` processes.
    Processes,
    /// macOS: the command's processes held more files open together than a sixteenth of the files
    /// the whole computer may have open (`kern.maxfiles`), at least 1,024. Counted with the
    /// processes, while `open_files` is set.
    OpenFiles,
}

/// What a command did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    pub stdout: Captured,
    pub stderr: Captured,
    /// The shell's exit code; `None` when a signal ended it (the timeout and the limits do).
    pub exit_code: Option<i32>,
    /// The signal that ended the shell, if one did: 9 after a timeout, 24 for the CPU limit.
    pub signal: Option<i32>,
    /// The command ran past `timeout` and was killed.
    pub timed_out: bool,
    /// The command was killed for this limit; or it ended between two checks with the folder
    /// over a cap it grew past (the folder is measured once more after every command), and what
    /// it wrote is still there.
    pub limit: Option<LimitHit>,
    pub duration: Duration,
    /// Every process of the command is known to be gone. `false` only when the kill could not be
    /// confirmed (docs/shell-sandbox.md, "After a command").
    pub all_processes_ended: bool,
}

impl Workspace {
    /// Runs `command` with bash (sh where there is no bash) in the workspace, inside the sandbox.
    ///
    /// The command's processes are all gone when this returns: what it left in the background is
    /// killed with it. Dropping the returned future kills them too.
    ///
    /// Errors are about the sandbox, not the command: a command that fails returns `Ok` with its
    /// exit code. [`Error::Unsupported`] when this machine has no sandbox ([`crate::support`]).
    /// Call it on a Tokio runtime with I/O and time enabled.
    pub async fn run(&self, command: &str, options: &RunOptions) -> Result<Output, Error> {
        let support = crate::support();
        if !support.available {
            let reason = support.reason.clone().unwrap_or_else(|| "no sandbox on this machine".into());
            return Err(Error::Unsupported { reason });
        }
        if command.contains('\0') {
            return Err(Error::InvalidOption("the command has a NUL character".into()));
        }
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        {
            imp::run(self, command, options).await
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        {
            let _ = options;
            Err(Error::Unsupported { reason: "no sandbox on this platform".into() })
        }
    }
}

/// Cuts a buffer's end back to whole UTF-8 characters and converts it.
#[cfg(any(target_os = "linux", target_os = "macos", test))]
fn text_from(mut bytes: Vec<u8>) -> String {
    if let Err(e) = std::str::from_utf8(&bytes) {
        if e.error_len().is_none() {
            bytes.truncate(e.valid_up_to());
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// One stream's bytes as they arrive, keeping at most `cap`: everything while it fits, then the
/// first half and the last half.
#[cfg(any(target_os = "linux", target_os = "macos", test))]
pub(crate) struct Capture {
    cap: usize,
    head: Vec<u8>,
    tail: std::collections::VecDeque<u8>,
    total: u64,
}

#[cfg(any(target_os = "linux", target_os = "macos", test))]
impl Capture {
    pub(crate) fn new(cap: usize) -> Self {
        Self { cap, head: Vec::new(), tail: std::collections::VecDeque::new(), total: 0 }
    }

    pub(crate) fn push(&mut self, bytes: &[u8]) {
        let was_whole = self.total <= self.cap as u64;
        self.total += bytes.len() as u64;
        if self.total <= self.cap as u64 {
            self.head.extend_from_slice(bytes);
            return;
        }
        let half = self.cap / 2;
        if was_whole {
            // The first time over: what is held splits into the two halves.
            self.head.extend_from_slice(bytes);
            let rest = self.head.split_off(half.min(self.head.len()));
            self.tail.extend(rest);
        } else {
            self.tail.extend(bytes);
        }
        let extra = self.tail.len().saturating_sub(self.cap - half);
        self.tail.drain(..extra);
    }

    pub(crate) fn finish(self) -> Captured {
        let kept = (self.head.len() + self.tail.len()) as u64;
        let mut tail: Vec<u8> = self.tail.into();
        // The cut may be inside a character: drop the pieces of it.
        let partial = tail.iter().take(3).take_while(|b| (**b & 0xc0) == 0x80).count();
        tail.drain(..partial);
        Captured {
            text: text_from(self.head),
            tail: String::from_utf8_lossy(&tail).into_owned(),
            omitted_bytes: self.total - kept,
            total_bytes: self.total,
        }
    }
}

/// What a platform needs to start one command.
#[cfg_attr(not(any(target_os = "linux", target_os = "macos")), allow(dead_code))]
pub(crate) struct Spec<'a> {
    /// The sample's folder: the one place the command may write.
    pub(crate) folder: &'a std::path::Path,
    /// Where the Linux supervisor notes the sessions the command's processes are in, so that a
    /// later Stellarator can kill them if this one dies (`Workspaces::sweep`). `None` for the
    /// self-test.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub(crate) record: Option<&'a std::path::Path>,
    pub(crate) cwd: &'a std::path::Path,
    pub(crate) command: &'a str,
    pub(crate) env: Vec<(String, String)>,
    pub(crate) options: &'a RunOptions,
}

/// The command's whole environment: a fixed list, then the caller's variables.
#[cfg(unix)]
pub(crate) fn environment(
    cwd: &std::path::Path,
    home: &std::path::Path,
    tmp: &std::path::Path,
    extra: &[(String, String)],
) -> Result<Vec<(String, String)>, Error> {
    let path = |p: &std::path::Path| {
        p.to_str().map(str::to_owned).ok_or_else(|| Error::InvalidOption(format!("{} is not UTF-8", p.display())))
    };
    #[cfg(target_os = "macos")]
    let (search, lang) =
        ("/opt/homebrew/bin:/opt/homebrew/sbin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin", "en_US.UTF-8");
    #[cfg(not(target_os = "macos"))]
    let (search, lang) = ("/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin", "C.UTF-8");
    let fixed = [("HOME", path(home)?), ("TMPDIR", path(tmp)?), ("PWD", path(cwd)?)];
    let mut env: Vec<(String, String)> = vec![
        ("PATH".into(), search.into()),
        ("USER".into(), "user".into()),
        ("LOGNAME".into(), "user".into()),
        ("SHELL".into(), crate::unix::shell().display().to_string()),
        ("LANG".into(), lang.into()),
        ("TERM".into(), "dumb".into()),
        ("TZ".into(), "UTC".into()),
    ];
    for (name, value) in extra {
        if name.is_empty() || name.contains(['=', '\0']) {
            return Err(Error::InvalidOption(format!("{name:?} is not a usable environment variable")));
        }
        if value.contains('\0') {
            return Err(Error::InvalidOption(format!("the value of the environment variable {name:?} has a NUL character")));
        }
        if fixed.iter().any(|(fixed, _)| fixed == name) {
            continue;
        }
        env.retain(|(existing, _)| existing != name);
        env.push((name.clone(), value.clone()));
    }
    env.extend(fixed.into_iter().map(|(name, value)| (name.to_owned(), value)));
    Ok(env)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod imp {
    use std::process::Stdio;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    use tokio::io::{AsyncRead, AsyncReadExt as _};

    use super::{Capture, Captured, LimitHit, Limits, Output, RunOptions, Spec};
    use crate::error::Error;
    use crate::platform::{self, Tracker};
    use crate::workspace::{Meter, Usage, Workspace};

    /// How often the monitor looks at the folder's size and the processes' memory.
    const CHECK_EVERY: Duration = Duration::from_millis(500);
    /// The longest wait between two checks, however long the last walk of the folder took.
    const MAX_GAP: Duration = Duration::from_secs(2);
    /// How far the walk before a command counts entries, in caps: past it the folder's count is
    /// not known, and every later walk of the command finds it over.
    const START_COUNT: u64 = 64;
    /// How long the pipes may stay open after the last process is gone.
    const DRAIN: Duration = Duration::from_secs(2);

    /// Kills the command's processes when the run is dropped before it finished.
    struct Running {
        tracker: Arc<Tracker>,
        stop: Arc<AtomicBool>,
        /// The shell has not been waited for: its process group is still its own.
        root_running: bool,
        finished: bool,
    }

    impl Drop for Running {
        fn drop(&mut self) {
            if !self.finished {
                self.tracker.kill(self.root_running);
            }
            self.stop.store(true, Ordering::Release);
        }
    }

    type Shared = Arc<Mutex<Capture>>;

    async fn capture(mut pipe: impl AsyncRead + Unpin, into: Shared) {
        let mut buffer = vec![0u8; 16 * 1024];
        loop {
            match pipe.read(&mut buffer).await {
                Ok(0) | Err(_) => return,
                Ok(read) => into.lock().unwrap_or_else(|e| e.into_inner()).push(&buffer[..read]),
            }
        }
    }

    /// Waits for a stream's end, for `DRAIN` at most, and returns what arrived.
    async fn collect(task: tokio::task::JoinHandle<()>, from: Shared, cap: usize) -> Captured {
        let abort = task.abort_handle();
        if tokio::time::timeout(DRAIN, task).await.is_err() {
            abort.abort();
        }
        let capture = std::mem::replace(&mut *from.lock().unwrap_or_else(|e| e.into_inner()), Capture::new(cap));
        capture.finish()
    }

    /// How far the walks during a command count the folder's entries: twice the cap, or the cap
    /// more than the folder had before the command, whichever is more. A walk that counts past it
    /// finds the folder over its cap and grown since the command started.
    fn count_to(start: Usage, caps: Usage) -> u64 {
        let most = caps.entries.saturating_mul(START_COUNT);
        caps.entries.saturating_mul(2).max(start.entries.saturating_add(caps.entries)).min(most)
    }

    /// The command's thread: answers the sandbox's questions (Linux) and watches the limits that
    /// no kernel setting keeps.
    fn monitor(
        tracker: Arc<Tracker>,
        stop: Arc<AtomicBool>,
        meter: Arc<Meter>,
        caps: Usage,
        start: Usage,
        limits: Limits,
        hit: tokio::sync::oneshot::Sender<LimitHit>,
    ) {
        let mut hit = Some(hit);
        let device = meter.device();
        let count_to = count_to(start, caps);
        let mut last = start;
        let mut next_check = Instant::now() + CHECK_EVERY;
        while !stop.load(Ordering::Acquire) && !tracker.hung_up() {
            tracker.service(Duration::from_millis(100));
            if hit.is_none() || Instant::now() < next_check {
                continue;
            }
            // macOS: the command's processes are stopped while their folder is walked.
            #[cfg(target_os = "macos")]
            let paused = tracker.pause();
            let began = Instant::now();
            let measured = meter.try_measure_within(count_to);
            // A large folder takes a while to walk: at most a twentieth of the time goes there,
            // and the next check comes within MAX_GAP whatever the walk took.
            let gap = (began.elapsed() * 20).clamp(CHECK_EVERY, MAX_GAP);
            // The files the command's processes hold open after deleting them. Not part of the
            // wait above: how long this takes is the command's doing (descriptors it opens), and
            // must not put off the next check.
            let measured = measured.map(|mut now| {
                if let Some(device) = device {
                    now.bytes = now.bytes.saturating_add(tracker.held_bytes(device));
                }
                now
            });
            #[cfg(target_os = "macos")]
            drop(paused);
            // None: Stellarator is short of descriptors itself; the folder waits for the next check.
            let breach = match measured {
                Some(now) => {
                    let breach = over_caps(now, last, caps).or_else(|| tracker.over_limit(&limits));
                    last = now;
                    breach
                }
                None => tracker.over_limit(&limits),
            };
            next_check = Instant::now() + gap;
            if let Some(breach) = breach {
                // The run does the killing: it knows whether the shell has been waited for.
                if let Some(hit) = hit.take() {
                    let _ = hit.send(breach);
                }
            }
        }
    }

    /// The cap the folder is over, if any. Over the cap and grown since `before`: a command that
    /// deletes its way back under is left alone. A folder that could not be read is over, and so
    /// is one whose entries were counted past [`count_to`].
    fn over_caps(now: Usage, before: Usage, caps: Usage) -> Option<LimitHit> {
        if now.bytes == Usage::UNREADABLE || (now.bytes > caps.bytes && now.bytes > before.bytes) {
            return Some(LimitHit::WorkspaceSize);
        }
        if now.entries == u64::MAX || (now.entries > caps.entries && now.entries > before.entries) {
            return Some(LimitHit::WorkspaceEntries);
        }
        None
    }

    pub(super) async fn run(workspace: &Workspace, command: &str, options: &RunOptions) -> Result<Output, Error> {
        let started = Instant::now();
        // Should this process die, what the command leaves is killed at once (`reaper.rs`).
        #[cfg(target_os = "linux")]
        if let Some(base) = workspace.root.parent() {
            platform::reaper::watch(base);
        }
        let spec = Spec {
            folder: &workspace.root,
            record: Some(&workspace.record),
            cwd: &workspace.dir,
            command,
            env: super::environment(&workspace.dir, &workspace.home, &workspace.tmp, &options.env)?,
            options,
        };
        let (mut command, prepared) = platform::prepare(&spec)?;
        command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        // The folder before the command: what "grew" means for the checks while it runs and for
        // the one after it ends.
        let caps = Usage { bytes: workspace.max_bytes, entries: workspace.max_entries };
        let before = {
            let meter = workspace.meter.clone();
            let most = caps.entries.saturating_mul(START_COUNT);
            tokio::task::spawn_blocking(move || meter.try_measure_within(most).unwrap_or_else(|| meter.estimate()))
                .await
                .unwrap_or_default()
        };
        let mut command = tokio::process::Command::from(command);
        command.kill_on_drop(true);
        #[cfg(target_os = "linux")]
        let spawned = platform::spawner::spawn(command).await;
        #[cfg(not(target_os = "linux"))]
        let spawned = {
            let spawned = command.spawn();
            drop(command);
            spawned
        };
        let mut child = match spawned {
            Ok(child) => child,
            Err(error) => {
                let too_long = error.raw_os_error() == Some(libc::E2BIG);
                return match prepared.spawn_failed(error) {
                    // The sandbox was in place and the shell could not start: the command's own
                    // failure, as a shell that runs it reports it.
                    Error::Io { .. } if too_long => Ok(too_long_output(started)),
                    failed => Err(failed),
                };
            }
        };
        let pid = child.id().unwrap_or(0);
        let tracker = match prepared.started(pid, &workspace.root) {
            Ok(tracker) => Arc::new(tracker),
            Err(error) => {
                platform::kill_group(pid);
                let _ = child.wait().await;
                return Err(error);
            }
        };
        let stop = Arc::new(AtomicBool::new(false));
        let mut running =
            Running { tracker: tracker.clone(), stop: stop.clone(), root_running: true, finished: false };

        let (hit_sender, mut hit_receiver) = tokio::sync::oneshot::channel();
        {
            let (tracker, stop, meter) = (tracker.clone(), stop.clone(), workspace.meter.clone());
            let limits = options.limits.clone();
            std::thread::Builder::new()
                .name("shell-monitor".into())
                .stack_size(256 * 1024)
                .spawn(move || monitor(tracker, stop, meter, caps, before, limits, hit_sender))
                .map_err(|e| Error::Sandbox(format!("could not start the monitor thread: {e}")))?;
        }
        let cap = options.max_output_bytes;
        let (stdout, stderr) = (Shared::new(Mutex::new(Capture::new(cap))), Shared::new(Mutex::new(Capture::new(cap))));
        let stdout_task = tokio::spawn(capture(child.stdout.take().expect("piped"), stdout.clone()));
        let stderr_task = tokio::spawn(capture(child.stderr.take().expect("piped"), stderr.clone()));

        let mut timed_out = false;
        let mut limit = None;
        let mut status = None;
        tokio::select! {
            exited = child.wait() => status = Some(exited),
            () = tokio::time::sleep(options.timeout) => timed_out = true,
            Ok(hit) = &mut hit_receiver => limit = Some(hit),
        }
        // Nothing of the command outlives it: what it left in the background goes now.
        let root_running = status.is_none();
        running.root_running = root_running;
        // Also after a normal exit: on Linux the kill returns at once when the kernel reports the
        // last process gone; on macOS, which has no such report, after several scans that found
        // none (one scan can miss a process that started another and ended).
        let all_processes_ended = {
            let tracker = tracker.clone();
            tokio::task::spawn_blocking(move || tracker.kill(root_running)).await.unwrap_or(false)
        };
        let status = match status {
            Some(status) => status,
            None => child.wait().await,
        }
        .map_err(|e| Error::io("Waiting for the command", e))?;
        running.finished = true;
        drop(running);
        // A limit found while the shell was already ending still counts.
        if limit.is_none() {
            limit = hit_receiver.try_recv().ok();
        }
        // Once more now that it is gone: a command that ended between two checks (or before the
        // first) and left the folder over a cap it grew past is reported. What it wrote stays.
        let after = {
            let meter = workspace.meter.clone();
            let count_to = count_to(before, caps);
            tokio::task::spawn_blocking(move || meter.try_measure_within(count_to)).await.ok().flatten()
        };
        if let (None, Some(after)) = (limit, after) {
            limit = over_caps(after, before, caps);
        }

        // With every process gone the pipes are at their end; the wait covers a process that
        // could not be killed.
        let (stdout, stderr) = tokio::join!(collect(stdout_task, stdout, cap), collect(stderr_task, stderr, cap));

        use std::os::unix::process::ExitStatusExt as _;
        Ok(Output {
            stdout,
            stderr,
            exit_code: status.code(),
            signal: status.signal(),
            timed_out,
            limit,
            duration: started.elapsed(),
            all_processes_ended,
        })
    }

    /// A command line, or one environment value, too long for the kernel to start the shell with
    /// (Linux: 128 KiB each; every argument and value together, a quarter of the stack limit;
    /// macOS: 1 MiB together). Reported as bash reports a program it could not start for that.
    fn too_long_output(started: Instant) -> Output {
        let shell = crate::unix::shell();
        let name = shell.file_name().map_or_else(|| "bash".into(), |n| n.to_string_lossy());
        let message = format!("{name}: {}: Argument list too long\n", shell.display());
        let mut stderr = Capture::new(message.len());
        stderr.push(message.as_bytes());
        Output {
            stdout: Captured::default(),
            stderr: stderr.finish(),
            exit_code: Some(126),
            signal: None,
            timed_out: false,
            limit: None,
            duration: started.elapsed(),
            all_processes_ended: true,
        }
    }

    /// What [`run_blocking`] returns.
    pub(crate) struct Finished {
        pub(crate) exit_code: Option<i32>,
        pub(crate) stdout: Vec<u8>,
        pub(crate) stderr: Vec<u8>,
    }

    /// Runs a command without a runtime, for the self-test behind [`crate::support`]. The
    /// command's output must fit a pipe's buffer.
    pub(crate) fn run_blocking(spec: &Spec<'_>, wait: Duration) -> Result<Finished, Error> {
        use std::io::Read as _;
        let (mut command, prepared) = platform::prepare(spec)?;
        command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        #[cfg(target_os = "linux")]
        let spawned = platform::spawner::spawn_blocking(command);
        #[cfg(not(target_os = "linux"))]
        let spawned = {
            let spawned = command.spawn();
            drop(command);
            spawned
        };
        let mut child = match spawned {
            Ok(child) => child,
            Err(error) => return Err(prepared.spawn_failed(error)),
        };
        let tracker = match prepared.started(child.id(), spec.folder) {
            Ok(tracker) => tracker,
            Err(error) => {
                platform::kill_group(child.id());
                let _ = child.wait();
                return Err(error);
            }
        };
        let deadline = Instant::now() + wait;
        let status = loop {
            tracker.service(Duration::from_millis(5));
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if Instant::now() < deadline => {}
                Ok(None) => {
                    tracker.kill(true);
                    let _ = child.wait();
                    return Err(Error::Sandbox("the self-test command did not finish".into()));
                }
                Err(e) => return Err(Error::io("Waiting for the self-test command", e)),
            }
        };
        if !tracker.is_empty() {
            tracker.kill(false);
        }
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        if let Some(mut pipe) = child.stdout.take() {
            let _ = pipe.read_to_end(&mut stdout);
        }
        if let Some(mut pipe) = child.stderr.take() {
            let _ = pipe.read_to_end(&mut stderr);
        }
        Ok(Finished { exit_code: status.code(), stdout, stderr })
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) use imp::run_blocking;

#[cfg(test)]
mod tests {
    use super::Capture;

    #[test]
    fn output_under_the_cap_is_kept_whole() {
        let mut capture = Capture::new(10);
        capture.push(b"hello");
        capture.push(b"12345");
        let captured = capture.finish();
        assert_eq!((captured.text.as_str(), captured.tail.as_str()), ("hello12345", ""));
        assert_eq!((captured.omitted_bytes, captured.total_bytes), (0, 10));
        assert!(!captured.truncated());
    }

    #[test]
    fn output_over_the_cap_keeps_both_ends() {
        let mut capture = Capture::new(10);
        capture.push(b"abcdefgh");
        capture.push(b"ijklmnop");
        capture.push(b"qrstuvwxyz");
        let captured = capture.finish();
        assert_eq!((captured.text.as_str(), captured.tail.as_str()), ("abcde", "vwxyz"));
        assert_eq!((captured.omitted_bytes, captured.total_bytes), (16, 26));
        assert!(captured.truncated());
    }

    #[test]
    fn a_cut_inside_a_character_drops_the_character() {
        // "é" is two bytes; the caps fall inside one at both ends.
        let mut capture = Capture::new(6);
        capture.push("ééééé".as_bytes());
        let captured = capture.finish();
        assert_eq!((captured.text.as_str(), captured.tail.as_str()), ("é", "é"));
    }
}
