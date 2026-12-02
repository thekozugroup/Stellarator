//! The supervisor: Stellarator's side of the seccomp filter's "ask" answers.
//!
//! The filter stops a few system calls and hands them to a listener descriptor that the child sent
//! over a socket before it started the shell. One thread per command reads them here.
//!
//! - **`chmod`, `chown`, `utimes`.** Landlock does not cover them, so a command could change the
//!   mode or dates of any file its user owns. The supervisor resolves the file the call names into
//!   a descriptor of its own, checks that this descriptor is inside the sample's folder, and makes
//!   the change itself on that descriptor. The call never runs in the command's process, so the
//!   command cannot swap the path between the check and the change.
//! - **`setsid`.** Allowed, and the new session's number is recorded with its first process. A
//!   process can leave its process group but not its session without this call, so the recorded
//!   sessions hold every process of the command, and killing them leaves none.
//! - **New processes and threads.** Counted against the command's limits.
//! - **`rename` and `link`.** Allowed (Landlock decides), each as it comes; but this thread also
//!   measures the folder, and answers nothing while it does, so no file or folder moves during a
//!   walk and none is missed by it.
//! - **Another process's limits, priority and processors**, and signals where the kernel's
//!   Landlock is older than ABI 6: allowed to the command's own processes only.
//!
//! A session number alone does not prove that a process is the command's: once every process of
//! a session has ended, the kernel can give the number to a new session of any program, a
//! sibling sample's shell included. So a process counts as the command's when it is in the
//! calling process's own session (which cannot end while its caller waits for the answer), or in
//! a recorded session that one of the processes the command was seen with in it, by number and
//! start time, is still in: while one is, the number cannot have been handed on.
//!
//! When the last process of the command is gone the listener reports a hang-up; that is how the
//! runner knows the tree is empty without looking.

use std::collections::HashMap;
use std::ffi::CString;
use std::os::fd::{AsRawFd as _, FromRawFd as _, OwnedFd, RawFd};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use libc::{c_long, seccomp_notif, seccomp_notif_resp};

use super::procfs::{self, Stat};
use super::seccomp;

// _IOWR('!', 0, struct seccomp_notif), _IOWR('!', 1, struct seccomp_notif_resp), _IOW('!', 2, __u64)
const NOTIF_RECV: u64 = 0xc050_2100;
const NOTIF_SEND: u64 = 0xc018_2101;
const NOTIF_ID_VALID: u64 = 0x4008_2102;
const _: () = assert!(size_of::<seccomp_notif>() == 80 && size_of::<seccomp_notif_resp>() == 24);

/// `SECCOMP_USER_NOTIF_FLAG_CONTINUE`: run the call in the process that made it.
const FLAG_CONTINUE: u32 = 1;

/// The anchors kept per session (see [`Session`]).
const MAX_ANCHORS: usize = 32;

enum Answer {
    /// Let the kernel run the call. Only for calls whose arguments are numbers: a pointer could
    /// be changed after the check.
    Continue,
    /// The call's result is 0; the supervisor did the work.
    Done,
    Error(i32),
}

/// The file a call names.
enum Target {
    /// An open descriptor of the calling process.
    Fd(i32),
    /// A path at `addr` in the caller's memory, relative to `dirfd`.
    Path { dirfd: i32, addr: u64, follow: bool, empty_ok: bool },
}

enum Change {
    Mode(u32),
    Owner(u32, u32),
    Times(Times),
}

/// Where the caller's two times are, by the layout of the call that passed them.
enum Times {
    Timespec(u64),
    /// The older calls, which only x86-64 still has.
    #[cfg(target_arch = "x86_64")]
    Timeval(u64),
    #[cfg(target_arch = "x86_64")]
    Utimbuf(u64),
}

/// A process by its number and its start time: the pair names one process, also after the number
/// is reused (`procfs::Stat::start`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Known {
    pid: i32,
    start: u64,
}

/// A session of the command: the shell's, or one that a `setsid` of the command started.
#[derive(Debug)]
struct Session {
    /// The process that asked for it. Its number is the session's.
    leader: Known,
    /// Processes seen in the session while it was known to be the command's, the leader first.
    anchors: Vec<Known>,
}

impl Session {
    fn new(leader: Known) -> Self {
        Self { leader, anchors: vec![leader] }
    }

    /// Whether the session numbered `number` is still the one the command started: one of its
    /// anchors is alive, the same process by its start time, and still in it. The kernel keeps a
    /// session's number while any process is in it, and a process never returns to a session it
    /// left, so the number cannot have gone to another session since the anchor was seen in it.
    /// Call it after reading what it vouches for. Anchors found gone, or out of the session, are
    /// dropped; the leader stays while it is alive, as it may not have joined yet (a session
    /// leader cannot leave its session).
    fn holds(&mut self, number: i32) -> bool {
        let mut i = 0;
        while let Some(anchor) = self.anchors.get(i).copied() {
            match procfs::stat(anchor.pid) {
                Some(s) if s.start == anchor.start && s.session == number => return true,
                Some(s) if s.start == anchor.start && anchor == self.leader => i += 1,
                _ => {
                    self.anchors.remove(i);
                }
            }
        }
        false
    }

    fn anchor(&mut self, process: Known) {
        if self.anchors.contains(&process) {
            return;
        }
        if self.anchors.len() >= MAX_ANCHORS {
            self.anchors.remove(0);
        }
        self.anchors.push(process);
    }

    /// The leader's number belongs to another process now. While the session lives its number
    /// is held, so this one has ended and its number may be another session's.
    fn ended(&self) -> bool {
        procfs::stat(self.leader.pid).is_some_and(|s| s.start != self.leader.start)
    }

    /// The leader is gone (or is another process now): it can no longer start the session.
    fn leader_gone(&self) -> bool {
        procfs::stat(self.leader.pid).is_none_or(|s| s.start != self.leader.start)
    }
}

/// The session numbers recorded by the commands of this Stellarator: for each, the tracker that
/// recorded it last and its leader's start time. When a later command starts a session with a
/// number an earlier command's ended session had, the earlier command's record is out of date.
static CLAIMS: LazyLock<Mutex<HashMap<i32, (u64, u64)>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static NEXT_TRACKER: AtomicU64 = AtomicU64::new(1);

fn claims() -> std::sync::MutexGuard<'static, HashMap<i32, (u64, u64)>> {
    CLAIMS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether a process or a process group a call names is the command's.
#[derive(Debug, PartialEq, Eq)]
enum Owner {
    Command,
    Other,
    /// No such process: the kernel's answer would be "no such process" too.
    Gone,
}

impl Owner {
    fn answer(self) -> Answer {
        match self {
            Owner::Command => Answer::Continue,
            Owner::Other => Answer::Error(libc::EPERM),
            Owner::Gone => Answer::Error(libc::ESRCH),
        }
    }
}

/// The processes of one command, and the listener that answers for them.
pub(crate) struct Tracker {
    listener: OwnedFd,
    root: i32,
    /// This tracker's number in [`CLAIMS`].
    id: u64,
    /// The sample's folder (its real path): the one place where modes, owners and times change.
    folder: Vec<u8>,
    /// The sessions the command's processes are in: the shell's, and every `setsid` since.
    sessions: Mutex<HashMap<i32, Session>>,
    /// Stellarator runs as root: `chown` then needs the limits an unprivileged caller has.
    privileged: bool,
    counts: Mutex<Counts>,
    empty: AtomicBool,
    /// Held while a thread reads the listener.
    reader: Mutex<()>,
    /// Where the sessions are noted for a later Stellarator, if this one dies (`kill_leftovers`):
    /// a file of this command's own, and its path.
    record: Mutex<Option<(std::fs::File, std::path::PathBuf)>>,
    /// The files each process holds open after deleting them, as last looked at
    /// (`Tracker::held_bytes`).
    pub(super) held: Mutex<Held>,
}

/// What [`Tracker::held_bytes`] found so far: per process (number and start time), the deleted
/// files it holds open (inode and bytes), and the process to look at next.
#[derive(Default)]
pub(crate) struct Held {
    pub(super) files: HashMap<(i32, u64), Vec<(u64, u64)>>,
    pub(super) next: i32,
}

/// The command's limits on processes and threads, and what it may still start.
struct Counts {
    processes: u64,
    threads: u64,
    /// Processes and threads the command may still start before they are counted again.
    process_allowance: u64,
    thread_allowance: u64,
    /// Starts allowed that may not be in `/proc` yet: the kernel makes the process or thread only
    /// after the answer, so a count made meanwhile would miss it.
    starting: Vec<Start>,
    /// The command's processes at the last count, by number and start time: a process seen once
    /// cannot stand for a start again.
    seen: std::collections::HashSet<(i32, u64)>,
}

/// A start the supervisor allowed.
struct Start {
    /// The thread that asked, the call it made, and its process.
    tid: i32,
    nr: c_long,
    process: i32,
    /// When it was allowed, in the clock ticks of `procfs::Stat::start`.
    ticks: u64,
    /// The last process number the kernel had handed out before the answer: the new process's
    /// is later in the kernel's order.
    after: Option<i32>,
    /// Set when the thread that asked made its next call: the start has happened (or failed),
    /// and the new process's number is at most this one, the last handed out by then.
    done_by: Option<Option<i32>>,
    /// A process (and its first thread), not a thread only.
    new_process: bool,
}

impl Counts {
    fn has_room(&self, new_process: bool) -> bool {
        self.thread_allowance > 0 && (!new_process || self.process_allowance > 0)
    }
}

impl Tracker {
    /// `processes` and `threads`: how many the command may have at once, the shell included.
    pub(crate) fn new(
        listener: OwnedFd,
        root: i32,
        folder: &std::path::Path,
        processes: Option<u64>,
        threads: Option<u64>,
    ) -> Self {
        use std::os::unix::ffi::OsStrExt as _;
        let (processes, threads) = (processes.unwrap_or(u64::MAX), threads.unwrap_or(u64::MAX));
        let id = NEXT_TRACKER.fetch_add(1, Ordering::Relaxed);
        // The shell is Stellarator's child and is not waited for yet, so this is the shell.
        let leader = Known { pid: root, start: procfs::stat(root).map_or(0, |s| s.start) };
        claims().insert(root, (id, leader.start));
        Self {
            listener,
            root,
            id,
            folder: folder.as_os_str().as_bytes().to_vec(),
            sessions: Mutex::new(HashMap::from([(root, Session::new(leader))])),
            // The shell is the first process, with one thread.
            counts: Mutex::new(Counts {
                processes,
                threads,
                process_allowance: processes.saturating_sub(1),
                thread_allowance: threads.saturating_sub(1),
                starting: Vec::new(),
                seen: std::collections::HashSet::new(),
            }),
            // SAFETY: geteuid cannot fail.
            privileged: unsafe { libc::geteuid() } == 0,
            empty: AtomicBool::new(false),
            reader: Mutex::new(()),
            record: Mutex::new(None),
            held: Mutex::new(Held::default()),
        }
    }

    /// Notes the command's sessions from now on, the shell's first, in a file of the command's own
    /// beside the slot's `record` (`<n>.sessions.<process>.<command>`: the commands of a sample can
    /// run at once): one line each, the session's number and its first process's start time. A
    /// session that ended is taken out again. A Stellarator that opens the slot after this one
    /// died kills what is left in them (`super::kill_leftovers`).
    pub(crate) fn keep_record(&self, record: &std::path::Path) {
        use std::io::Write as _;
        use std::os::unix::fs::OpenOptionsExt as _;
        let mut name = record.file_name().unwrap_or_default().to_os_string();
        name.push(format!(".{}.{}", std::process::id(), self.id));
        let path = record.with_file_name(name);
        let Ok(mut file) = std::fs::OpenOptions::new().append(true).create(true).truncate(false).mode(0o600).open(&path) else {
            return;
        };
        // Process numbers start over after a restart: the record holds for this boot only.
        let _ = file.set_len(0);
        let _ = writeln!(file, "boot {}", procfs::boot_id().unwrap_or_default());
        *self.record.lock().unwrap_or_else(|e| e.into_inner()) = Some((file, path));
        self.note_session(self.root);
    }

    fn note_session(&self, leader: i32) {
        use std::io::Write as _;
        if let Some((file, _)) = self.record.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            let _ = writeln!(file, "{leader} {}", procfs::start_time(leader).unwrap_or(0));
        }
    }

    /// Writes the record again with the sessions that are left: one that ended can have its
    /// number given to another program's session, which a later sweep must not take for this
    /// command's.
    fn rewrite_record(&self, sessions: &HashMap<i32, Session>) {
        use std::io::Write as _;
        if let Some((file, _)) = self.record.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            let mut text = format!("boot {}\n", procfs::boot_id().unwrap_or_default());
            for (number, session) in sessions {
                text.push_str(&format!("{number} {}\n", session.leader.start));
            }
            // Appended to an empty file: one write.
            let _ = file.set_len(0);
            let _ = file.write_all(text.as_bytes());
        }
    }

    /// The command's processes are all gone: its record goes too.
    fn drop_record(&self) {
        if let Some((_, path)) = self.record.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = std::fs::remove_file(path);
        }
    }

    fn sessions(&self) -> std::sync::MutexGuard<'_, HashMap<i32, Session>> {
        self.sessions.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Records the session that process `leader` is starting.
    fn record_session(&self, leader: Known) {
        self.sessions().insert(leader.pid, Session::new(leader));
        claims().insert(leader.pid, (self.id, leader.start));
    }

    fn forget_session(&self, sessions: &mut HashMap<i32, Session>, number: i32) {
        sessions.remove(&number);
        {
            let mut claims = claims();
            if claims.get(&number).is_some_and(|(owner, _)| *owner == self.id) {
                claims.remove(&number);
            }
        }
        self.rewrite_record(sessions);
    }

    /// The command's processes, as `/proc` shows them now, zombies included; the sessions'
    /// anchors are refreshed on the way. A process counts when its session is one the command
    /// started and still is that session ([`Session::holds`]). Where that can no longer be
    /// proven (every process the command was seen with in the session has ended), the
    /// session's processes still count when they run under a sandbox, the number was not given
    /// to another session since as far as can be seen, and no other command of this Stellarator
    /// recorded the number: a kill must not leave one of the command's processes behind.
    fn processes(&self) -> Vec<(i32, Stat)> {
        let recorded: Vec<i32> = self.sessions().keys().copied().collect();
        let found: Vec<(i32, Stat)> = procfs::pids()
            .into_iter()
            .filter_map(|pid| Some((pid, procfs::stat(pid)?)))
            .filter(|(_, s)| s.state != b'X' && recorded.contains(&s.session))
            .collect();
        // After the scan: which of those sessions are still the command's.
        let mut sessions = self.sessions();
        let mut proven = HashMap::new();
        for number in recorded {
            let Some(session) = sessions.get_mut(&number) else { continue };
            let held = session.holds(number);
            let seen = found.iter().any(|(_, s)| s.session == number);
            if !held && (session.ended() || (!seen && session.leader_gone())) {
                // Ended: its number, if it comes back, is another session's.
                self.forget_session(&mut sessions, number);
                continue;
            }
            proven.insert(number, held);
        }
        let claimed = |number: i32| claims().get(&number).is_some_and(|(owner, _)| *owner == self.id);
        let mut members = Vec::new();
        for (pid, stat) in found {
            match proven.get(&stat.session) {
                Some(true) => {
                    if let Some(session) = sessions.get_mut(&stat.session) {
                        session.anchor(Known { pid, start: stat.start });
                    }
                    members.push((pid, stat));
                }
                Some(false) if claimed(stat.session) && procfs::is_sandboxed(pid) => members.push((pid, stat)),
                _ => {}
            }
        }
        members
    }

    /// The command's live processes ([`Self::processes`]), under its filter.
    pub(crate) fn members(&self) -> Vec<i32> {
        self.members_known().into_iter().map(|(pid, _)| pid).collect()
    }

    /// [`Self::members`], each with its start time.
    pub(crate) fn members_known(&self) -> Vec<(i32, u64)> {
        self.processes()
            .into_iter()
            .filter(|(pid, stat)| !stat.ended() && procfs::is_sandboxed(*pid))
            .map(|(pid, stat)| (pid, stat.start))
            .collect()
    }

    /// Whether the process or thread `pid` is one of the command's, asked by thread `caller` of
    /// the command, which waits in its call meanwhile.
    fn owner(&self, pid: i32, caller: i32) -> Owner {
        if pid <= 0 {
            return Owner::Other;
        }
        let Some(target) = procfs::stat(pid) else { return Owner::Gone };
        if self.is_command(pid, &target, caller) {
            Owner::Command
        } else {
            Owner::Other
        }
    }

    /// The process group `pgrp`: a group lies within one session, so one member answers for all.
    fn group_owner(&self, pgrp: i32, caller: i32) -> Owner {
        if pgrp <= 0 {
            return Owner::Other;
        }
        // The group's leader, when it is still there, answers without a scan.
        let member = procfs::stat(pgrp).filter(|s| s.pgrp == pgrp).map(|s| (pgrp, s)).or_else(|| {
            procfs::pids().into_iter().find_map(|pid| Some((pid, procfs::stat(pid).filter(|s| s.pgrp == pgrp)?)))
        });
        match member {
            Some((pid, stat)) if self.is_command(pid, &stat, caller) => Owner::Command,
            Some(_) => Owner::Other,
            None => Owner::Gone,
        }
    }

    /// `target` was read from `/proc` just before.
    fn is_command(&self, pid: i32, target: &Stat, caller: i32) -> bool {
        // The caller's own session: the caller is the command's and waits in its call, so its
        // session cannot end, nor its number pass to another, before the answer. Should the caller
        // be killed meanwhile, its call never runs.
        if procfs::stat(caller).is_some_and(|c| c.session == target.session) {
            return true;
        }
        let mut sessions = self.sessions();
        let Some(session) = sessions.get_mut(&target.session) else { return false };
        if !session.holds(target.session) {
            return false;
        }
        session.anchor(Known { pid, start: target.start });
        true
    }

    /// Whether the command may start one more process (`new_process`) or thread. Every start
    /// comes through here, so the count is kept without looking: the processes are counted in
    /// `/proc` only when the allowance since the last count is used up, and those that ended
    /// since then are found gone.
    fn may_start(&self, tid: i32, nr: c_long, new_process: bool) -> bool {
        let mut counts = self.counts.lock().unwrap_or_else(|e| e.into_inner());
        if !counts.has_room(new_process) {
            self.recount(&mut counts);
            if !counts.has_room(new_process) {
                return false;
            }
        }
        counts.thread_allowance -= 1;
        if new_process {
            counts.process_allowance -= 1;
        }
        let process = if new_process { procfs::tgid(tid).unwrap_or(tid) } else { tid };
        let after = if new_process { procfs::last_pid() } else { None };
        counts.starting.push(Start { tid, nr, process, ticks: procfs::now_ticks(), after, done_by: None, new_process });
        true
    }

    /// Thread `tid` makes a call: a start it was allowed has happened. A thread's start no longer
    /// counts (the thread is in `/proc` if it runs). A process's is kept until the next count, as
    /// the claim on its child: that child must not be taken for another start still on its way.
    fn past_call(&self, tid: i32) {
        let mut counts = self.counts.lock().unwrap_or_else(|e| e.into_inner());
        if !counts.starting.iter().any(|s| s.tid == tid) {
            return;
        }
        counts.starting.retain(|s| s.tid != tid || s.new_process);
        let last = procfs::last_pid();
        for start in counts.starting.iter_mut().filter(|s| s.tid == tid && s.done_by.is_none()) {
            start.done_by = Some(last);
        }
    }

    fn recount(&self, counts: &mut Counts) {
        // Starts that have happened (or failed), though their thread made no call since: the
        // thread is gone, or is in another system call now. Looked at before the scan, so that
        // the process each made is in the scan.
        for start in counts.starting.iter_mut().filter(|s| s.done_by.is_none()) {
            if procfs::stat(start.tid).is_none() || procfs::current_call(start.tid).is_some_and(|nr| nr != start.nr) {
                start.done_by = Some(None);
            }
        }
        let by_now = procfs::last_pid();
        for start in counts.starting.iter_mut() {
            if start.done_by == Some(None) {
                start.done_by = Some(by_now);
            }
        }
        let members = self.processes();
        let last = procfs::last_pid();
        // `pid` was handed out after `after` (and up to `until`), in the kernel's order: the
        // numbers grow until they wrap around to the low ones.
        let rank = |pid: i32| match last {
            // Numbers above the last one handed out are from before the wrap: earlier.
            Some(last) if pid > last => i64::from(pid) - i64::from(i32::MAX),
            _ => i64::from(pid),
        };
        let between = |pid: i32, after: Option<i32>, until: Option<Option<i32>>| {
            after.is_none_or(|after| rank(pid) > rank(after))
                && match until {
                    Some(Some(until)) => rank(pid) <= rank(until),
                    _ => true,
                }
        };
        // A new process, never seen before, stands for at most one start of its parent, made
        // after the start was allowed. Starts that have happened go first and take what they can
        // (the earliest last number first: the most there can be). A start still on its way is
        // then matched only where it is its process's only one: with two on their way, a new
        // process could be either's, and taking it for the wrong one would leave the other's
        // uncounted once that start is known to have happened. Until then such a start counts
        // twice at worst.
        let mut taken = vec![false; members.len()];
        let mut matched = vec![false; counts.starting.len()];
        let processes_only = |i: &usize| counts.starting[*i].new_process;
        let mut done: Vec<usize> = (0..counts.starting.len()).filter(processes_only).filter(|i| counts.starting[*i].done_by.is_some()).collect();
        done.sort_by_key(|i| counts.starting[*i].done_by.flatten().map_or(i64::MAX, rank));
        let on_way: Vec<usize> = (0..counts.starting.len()).filter(processes_only).filter(|i| counts.starting[*i].done_by.is_none()).collect();
        let alone = on_way.iter().copied().filter(|i| {
            on_way.iter().filter(|j| counts.starting[**j].process == counts.starting[*i].process).count() == 1
        });
        let order: Vec<usize> = done.iter().copied().chain(alone).collect();
        for i in order {
            let start = &counts.starting[i];
            let child = members
                .iter()
                .enumerate()
                .filter(|(j, (pid, m))| {
                    !taken[*j]
                        && !counts.seen.contains(&(*pid, m.start))
                        && m.ppid == start.process
                        && m.start >= start.ticks
                        && between(*pid, start.after, start.done_by)
                })
                .min_by_key(|(_, (pid, _))| rank(*pid));
            if let Some((j, _)) = child {
                taken[j] = true;
                matched[i] = true;
            }
        }
        let mut index = 0;
        counts.starting.retain(|s| {
            let keep = !matched[index] && s.done_by.is_none();
            index += 1;
            keep
        });
        counts.seen = members.iter().map(|(pid, m)| (*pid, m.start)).collect();
        // Zombies count: they hold a process number until their parent waits for them.
        let processes = members.len() as u64 + counts.starting.iter().filter(|s| s.new_process).count() as u64;
        let threads = members.iter().map(|(_, m)| m.threads.max(1)).sum::<u64>() + counts.starting.len() as u64;
        counts.process_allowance = counts.processes.saturating_sub(processes);
        counts.thread_allowance = counts.threads.saturating_sub(threads);
    }

    /// Answers the calls that are waiting, for up to `wait`, and no longer: under a stream of
    /// calls the caller still gets back to its other work (the size check). Returns early once
    /// no call is waiting after one was answered, or the command has no process left.
    pub(crate) fn service(&self, wait: Duration) {
        // One reader at a time: a second thread that saw the same call waiting would block in the
        // receive until the next one came.
        let Ok(_reader) = self.reader.try_lock() else {
            std::thread::sleep(wait.min(Duration::from_millis(5)));
            return;
        };
        let deadline = Instant::now() + wait;
        let mut timeout = wait.as_millis().min(i32::MAX as u128) as i32;
        loop {
            let mut poll = libc::pollfd { fd: self.listener.as_raw_fd(), events: libc::POLLIN, revents: 0 };
            // SAFETY: one valid pollfd.
            let ready = unsafe { libc::poll(&mut poll, 1, timeout) };
            if ready <= 0 {
                return;
            }
            if poll.revents & libc::POLLIN != 0 {
                // A call whose process was killed before it was received is gone: come back later.
                let Some(request) = self.receive() else { return };
                let answer = self.decide(&request);
                self.respond(request.id, answer);
                if Instant::now() >= deadline {
                    return;
                }
                // More may be waiting; do not sleep again.
                timeout = 0;
                continue;
            }
            if poll.revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) != 0 {
                self.empty.store(true, Ordering::Release);
            }
            return;
        }
    }

    /// Whether every process that ran under the command's filter is gone, as the kernel reports
    /// it on the listener.
    pub(crate) fn is_empty(&self) -> bool {
        if self.empty.load(Ordering::Acquire) {
            return true;
        }
        let mut poll = libc::pollfd { fd: self.listener.as_raw_fd(), events: 0, revents: 0 };
        // SAFETY: one valid pollfd; a zero timeout does not block.
        let ready = unsafe { libc::poll(&mut poll, 1, 0) };
        let gone = ready > 0 && poll.revents & libc::POLLHUP != 0;
        if gone {
            self.empty.store(true, Ordering::Release);
        }
        gone
    }

    /// Kills every process of the command. `root_running`: the shell has not been waited for yet,
    /// so its process group number is still its own. Returns whether the tree is known to be gone;
    /// then the command's record of its sessions is deleted, as nothing is left in them.
    pub(crate) fn kill(&self, root_running: bool) -> bool {
        let gone = self.kill_all(root_running);
        if gone {
            self.drop_record();
        }
        gone
    }

    fn kill_all(&self, root_running: bool) -> bool {
        if root_running {
            // SAFETY: the group is the shell's (it called setsid), and the shell is unreaped, so
            // the number cannot have been reused.
            unsafe { libc::kill(-self.root, libc::SIGKILL) };
        }
        let mut quiet = 0;
        for round in 0..300u64 {
            if self.is_empty() {
                return true;
            }
            let mut alive = 0;
            for (pid, stat) in self.processes() {
                if stat.ended() || !procfs::is_sandboxed(pid) {
                    continue;
                }
                alive += 1;
                // SAFETY: a signal to one process, found to be the command's a moment ago.
                unsafe { libc::kill(pid, libc::SIGKILL) };
            }
            // Processes the kernel has not released yet (zombies nobody waits for) keep the
            // listener open; three scans without a live one is as sure as it gets.
            quiet = if alive == 0 { quiet + 1 } else { 0 };
            if quiet >= 3 {
                return true;
            }
            // Keep answering: a process stopped in one of our calls is released by its kill, and
            // a session started meanwhile is recorded.
            self.service(Duration::from_millis((1 + round).min(10)));
        }
        self.is_empty()
    }

    fn receive(&self) -> Option<seccomp_notif> {
        // SAFETY: the kernel wants the struct zeroed and fills it.
        let mut request: seccomp_notif = unsafe { std::mem::zeroed() };
        // SAFETY: a valid listener and a struct of the size the request code names.
        let result = unsafe { libc::ioctl(self.listener.as_raw_fd(), NOTIF_RECV as _, &mut request) };
        (result == 0).then_some(request)
    }

    fn still_waiting(&self, id: u64) -> bool {
        // SAFETY: a valid listener and a u64.
        unsafe { libc::ioctl(self.listener.as_raw_fd(), NOTIF_ID_VALID as _, &id) == 0 }
    }

    fn respond(&self, id: u64, answer: Answer) {
        let (error, flags) = match answer {
            Answer::Continue => (0, FLAG_CONTINUE),
            Answer::Done => (0, 0),
            Answer::Error(code) => (-code, 0),
        };
        let response = seccomp_notif_resp { id, val: 0, error, flags };
        // The caller may have been killed meanwhile; then there is nobody to answer.
        // SAFETY: a valid listener and a response of the size the request code names.
        unsafe { libc::ioctl(self.listener.as_raw_fd(), NOTIF_SEND as _, &response) };
    }

    fn decide(&self, request: &seccomp_notif) -> Answer {
        let nr = request.data.nr as c_long;
        let args = request.data.args;
        let tid = request.pid as i32;
        // A thread making a new call is past the one before: a start it was allowed has happened.
        self.past_call(tid);
        if nr == libc::SYS_setsid {
            // The session's number will be the caller's process number.
            if let Some(process) = procfs::tgid(tid) {
                let start = procfs::stat(process).map(|s| s.start);
                // Read while the caller waited: the process read is the one asking.
                if let (Some(start), true) = (start, self.still_waiting(request.id)) {
                    self.record_session(Known { pid: process, start });
                    self.note_session(process);
                }
            }
            return Answer::Continue;
        }
        if seccomp::process_calls().contains(&nr) {
            let new_process = !(nr == libc::SYS_clone && args[0] as u32 & seccomp::CLONE_THREAD != 0);
            // What the kernel answers at its own process limit.
            return if self.may_start(tid, nr, new_process) { Answer::Continue } else { Answer::Error(libc::EAGAIN) };
        }
        if seccomp::move_calls().contains(&nr) {
            // Held only until the walk of the folder is over: this thread answered nothing
            // meanwhile.
            return Answer::Continue;
        }
        if seccomp::signal_calls().contains(&nr) {
            return self.may_signal(nr, tid, &args);
        }
        if seccomp::tuning_calls().contains(&nr) {
            return self.may_tune(nr, tid, &args);
        }
        match metadata_call(nr, &args) {
            Some((target, change)) => match self.change(request.id, tid, target, change) {
                Ok(()) => Answer::Done,
                Err(code) => Answer::Error(code),
            },
            None => Answer::Error(libc::ENOSYS),
        }
    }

    // ---- Signals, limits, priority ------------------------------------------------------------

    fn may_signal(&self, nr: c_long, tid: i32, args: &[u64; 6]) -> Answer {
        let first = args[0] as i32;
        if nr == libc::SYS_kill {
            return match first {
                0 => Answer::Continue,                     // the caller's own group
                -1 | i32::MIN => Answer::Error(libc::EPERM), // every process of the user
                pid if pid > 0 => self.owner(pid, tid).answer(),
                group => self.group_owner(-group, tid).answer(),
            };
        }
        if nr == libc::SYS_tgkill || nr == libc::SYS_rt_tgsigqueueinfo {
            return match (self.owner(first, tid), self.owner(args[1] as i32, tid)) {
                (Owner::Command, Owner::Command) => Answer::Continue,
                (Owner::Gone, _) | (_, Owner::Gone) => Answer::Error(libc::ESRCH),
                _ => Answer::Error(libc::EPERM),
            };
        }
        if nr == seccomp::SYS_PIDFD_SEND_SIGNAL {
            // A descriptor of a process that has ended says -1. One that is not a pidfd at all
            // (a /proc/<pid> folder, which the call also takes) is refused.
            return match procfs::pidfd_target(tid, first) {
                Some(pid) if pid > 0 => self.owner(pid, tid).answer(),
                Some(_) => Answer::Error(libc::ESRCH),
                None => Answer::Error(libc::EPERM),
            };
        }
        // tkill, rt_sigqueueinfo
        self.owner(first, tid).answer()
    }

    /// Limits, priority and processors of a process named by number: the command's own only.
    fn may_tune(&self, nr: c_long, tid: i32, args: &[u64; 6]) -> Answer {
        let (first, second) = (args[0] as i32, args[1] as i32);
        // setpriority(which, who) and ioprio_set(which, who): a process, a process group, or
        // every process of a user (never: `who` 0 there is the caller's user, so every process of
        // it, Stellarator's included). For a process or a group, `who` 0 is the caller's own.
        let by_kind = |process: u32, group: u32| match args[0] as u32 {
            kind if (kind == process || kind == group) && second == 0 => Answer::Continue,
            kind if kind == process => self.owner(second, tid).answer(),
            kind if kind == group && second > 0 => self.group_owner(second, tid).answer(),
            _ => Answer::Error(libc::EPERM),
        };
        if nr == libc::SYS_setpriority {
            return by_kind(seccomp::PRIO_PROCESS, 1);
        }
        if nr == libc::SYS_ioprio_set {
            return by_kind(seccomp::IOPRIO_WHO_PROCESS, 2);
        }
        // prlimit64 and the sched_set* calls: the number is a process or one of its threads.
        self.owner(first, tid).answer()
    }

    // ---- Modes, owners, times -----------------------------------------------------------------

    fn change(&self, id: u64, tid: i32, target: Target, change: Change) -> Result<(), i32> {
        let times = match &change {
            Change::Times(times) => load_times(tid, times)?,
            _ => None,
        };
        let file = open_target(tid, target)?;
        // The memory and the descriptors read above belong to the caller only while it waits.
        if !self.still_waiting(id) {
            return Err(libc::ESRCH);
        }
        if !self.inside_folder(&file) {
            return Err(libc::EPERM);
        }
        // "/proc/self/fd/N" names the opened file itself, whatever happens to its path now.
        let name = CString::new(format!("/proc/self/fd/{}", file.as_raw_fd())).map_err(|_| libc::EINVAL)?;
        // SAFETY (all three): a valid path; for times, a null pointer or two timespecs.
        let result = match change {
            Change::Mode(mode) => unsafe { libc::fchmodat(libc::AT_FDCWD, name.as_ptr(), mode & 0o7777, 0) },
            Change::Owner(uid, gid) => {
                if self.privileged && !same_owner(&file, uid, gid) {
                    // Stellarator is root and could give the file to anyone; the command has no
                    // such right.
                    return Err(libc::EPERM);
                }
                unsafe { libc::fchownat(libc::AT_FDCWD, name.as_ptr(), uid, gid, 0) }
            }
            Change::Times(_) => {
                let pointer = times.as_ref().map_or(std::ptr::null(), |t| t.as_ptr());
                unsafe { libc::utimensat(libc::AT_FDCWD, name.as_ptr(), pointer, 0) }
            }
        };
        if result == 0 {
            Ok(())
        } else {
            Err(last_errno())
        }
    }

    /// Whether the opened file is in the sample's folder, or is no file on disk at all (a pipe, a
    /// socket pair).
    fn inside_folder(&self, file: &OwnedFd) -> bool {
        let Some(location) = location(file.as_raw_fd()) else { return false };
        if [&b"pipe:["[..], b"socket:[", b"anon_inode:"].iter().any(|p| location.starts_with(p)) {
            return true;
        }
        location == self.folder
            || (location.starts_with(&self.folder) && location.get(self.folder.len()) == Some(&b'/'))
    }
}

fn last_errno() -> i32 {
    std::io::Error::last_os_error().raw_os_error().unwrap_or(libc::EIO)
}

/// Which file a call changes and how, from its number and arguments.
fn metadata_call(nr: c_long, a: &[u64; 6]) -> Option<(Target, Change)> {
    let path = |dirfd: u64, addr: u64, flags: u64| Target::Path {
        dirfd: dirfd as i32,
        addr,
        follow: flags & libc::AT_SYMLINK_NOFOLLOW as u64 == 0,
        empty_ok: flags & libc::AT_EMPTY_PATH as u64 != 0,
    };
    #[cfg(target_arch = "x86_64")]
    {
        let cwd = libc::AT_FDCWD as u64;
        let nofollow = libc::AT_SYMLINK_NOFOLLOW as u64;
        match nr {
            libc::SYS_chmod => return Some((path(cwd, a[0], 0), Change::Mode(a[1] as u32))),
            libc::SYS_chown => return Some((path(cwd, a[0], 0), Change::Owner(a[1] as u32, a[2] as u32))),
            libc::SYS_lchown => return Some((path(cwd, a[0], nofollow), Change::Owner(a[1] as u32, a[2] as u32))),
            libc::SYS_utime => return Some((path(cwd, a[0], 0), Change::Times(Times::Utimbuf(a[1])))),
            libc::SYS_utimes => return Some((path(cwd, a[0], 0), Change::Times(Times::Timeval(a[1])))),
            libc::SYS_futimesat => {
                // Without a path, the descriptor itself.
                let target = if a[1] == 0 { Target::Fd(a[0] as i32) } else { path(a[0], a[1], 0) };
                return Some((target, Change::Times(Times::Timeval(a[2]))));
            }
            _ => {}
        }
    }
    Some(match nr {
        libc::SYS_fchmod => (Target::Fd(a[0] as i32), Change::Mode(a[1] as u32)),
        // The kernel's fchmodat has no flags; fchmodat2 has.
        libc::SYS_fchmodat => (path(a[0], a[1], 0), Change::Mode(a[2] as u32)),
        seccomp::SYS_FCHMODAT2 => (path(a[0], a[1], a[3]), Change::Mode(a[2] as u32)),
        libc::SYS_fchown => (Target::Fd(a[0] as i32), Change::Owner(a[1] as u32, a[2] as u32)),
        libc::SYS_fchownat => (path(a[0], a[1], a[4]), Change::Owner(a[2] as u32, a[3] as u32)),
        libc::SYS_utimensat => {
            // futimens(fd) is utimensat(fd, NULL).
            let target = if a[1] == 0 { Target::Fd(a[0] as i32) } else { path(a[0], a[1], a[3]) };
            (target, Change::Times(Times::Timespec(a[2])))
        }
        _ => return None,
    })
}

/// Copies from the caller's memory. Needs the same right as attaching a debugger to a child, which
/// `kernel.yama.ptrace_scope` 2 and 3 take away; the call then fails with "not permitted".
fn read_memory(tid: i32, addr: u64, buffer: &mut [u8]) -> Result<usize, i32> {
    let local = libc::iovec { iov_base: buffer.as_mut_ptr().cast(), iov_len: buffer.len() };
    let remote = libc::iovec { iov_base: addr as *mut libc::c_void, iov_len: buffer.len() };
    // SAFETY: `local` describes a buffer we own; `remote` is only an address in the other process.
    let read = unsafe { libc::process_vm_readv(tid, &local, 1, &remote, 1, 0) };
    if read < 0 {
        return Err(match last_errno() {
            libc::ESRCH => libc::ESRCH,
            libc::EPERM => libc::EPERM,
            _ => libc::EFAULT,
        });
    }
    Ok(read as usize)
}

fn read_exact(tid: i32, addr: u64, buffer: &mut [u8]) -> Result<(), i32> {
    if read_memory(tid, addr, buffer)? == buffer.len() {
        Ok(())
    } else {
        Err(libc::EFAULT)
    }
}

/// A NUL-terminated path from the caller's memory, without the NUL.
fn read_path(tid: i32, addr: u64) -> Result<Vec<u8>, i32> {
    const PAGE: u64 = 4096;
    let mut path = Vec::new();
    let mut at = addr;
    while path.len() < libc::PATH_MAX as usize {
        // Up to the end of the page: the next one may not be mapped.
        let mut chunk = [0u8; PAGE as usize];
        let wanted = (PAGE - at % PAGE) as usize;
        let read = read_memory(tid, at, &mut chunk[..wanted])?;
        if read == 0 {
            return Err(libc::EFAULT);
        }
        if let Some(end) = chunk[..read].iter().position(|b| *b == 0) {
            path.extend_from_slice(&chunk[..end]);
            return Ok(path);
        }
        path.extend_from_slice(&chunk[..read]);
        at += read as u64;
    }
    Err(libc::ENAMETOOLONG)
}

fn read_longs<const N: usize>(tid: i32, addr: u64) -> Result<[i64; N], i32> {
    let mut bytes = vec![0u8; N * 8];
    read_exact(tid, addr, &mut bytes)?;
    let mut longs = [0i64; N];
    for (long, chunk) in longs.iter_mut().zip(bytes.as_chunks::<8>().0) {
        *long = i64::from_ne_bytes(*chunk);
    }
    Ok(longs)
}

/// The two times of the call, or `None` for "now" (a null pointer).
fn load_times(tid: i32, times: &Times) -> Result<Option<[libc::timespec; 2]>, i32> {
    let spec = |sec: i64, nsec: i64| libc::timespec { tv_sec: sec, tv_nsec: nsec };
    Ok(match *times {
        Times::Timespec(0) => None,
        #[cfg(target_arch = "x86_64")]
        Times::Timeval(0) | Times::Utimbuf(0) => None,
        Times::Timespec(addr) => {
            let [s0, n0, s1, n1] = read_longs::<4>(tid, addr)?;
            Some([spec(s0, n0), spec(s1, n1)])
        }
        #[cfg(target_arch = "x86_64")]
        Times::Timeval(addr) => {
            let [s0, u0, s1, u1] = read_longs::<4>(tid, addr)?;
            if !(0..1_000_000).contains(&u0) || !(0..1_000_000).contains(&u1) {
                return Err(libc::EINVAL);
            }
            Some([spec(s0, u0 * 1000), spec(s1, u1 * 1000)])
        }
        #[cfg(target_arch = "x86_64")]
        Times::Utimbuf(addr) => {
            let [access, modification] = read_longs::<2>(tid, addr)?;
            Some([spec(access, 0), spec(modification, 0)])
        }
    })
}

fn open_path(dir: RawFd, path: &[u8], flags: libc::c_int) -> Result<OwnedFd, i32> {
    let c_path = CString::new(path).map_err(|_| libc::EINVAL)?;
    // SAFETY: a valid NUL-terminated path; O_PATH opens nothing for reading or writing.
    let fd = unsafe { libc::openat(dir, c_path.as_ptr(), libc::O_PATH | libc::O_CLOEXEC | flags) };
    if fd < 0 {
        return Err(last_errno());
    }
    // SAFETY: a descriptor we just opened.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

/// Opens, as Stellarator, the file a call of thread `tid` names: a handle on the file itself that
/// can be checked and then changed, wherever its path points afterwards.
fn open_target(tid: i32, target: Target) -> Result<OwnedFd, i32> {
    // The caller's working directory or one of its descriptors, through /proc.
    let base = |dirfd: i32| {
        if dirfd == libc::AT_FDCWD {
            Ok(format!("/proc/{tid}/cwd"))
        } else if dirfd >= 0 {
            Ok(format!("/proc/{tid}/fd/{dirfd}"))
        } else {
            Err(libc::EBADF)
        }
    };
    let bad_descriptor = |code| if code == libc::ENOENT { libc::EBADF } else { code };
    match target {
        Target::Fd(fd) => open_path(libc::AT_FDCWD, base(fd.max(-1))?.as_bytes(), 0).map_err(bad_descriptor),
        Target::Path { dirfd, addr, follow, empty_ok } => {
            let path = read_path(tid, addr)?;
            let nofollow = if follow { 0 } else { libc::O_NOFOLLOW };
            if path.is_empty() {
                if !empty_ok {
                    return Err(libc::ENOENT);
                }
                return open_path(libc::AT_FDCWD, base(dirfd)?.as_bytes(), 0).map_err(bad_descriptor);
            }
            if path[0] == b'/' {
                return open_path(libc::AT_FDCWD, &path, nofollow);
            }
            let directory = open_path(libc::AT_FDCWD, base(dirfd)?.as_bytes(), libc::O_DIRECTORY).map_err(bad_descriptor)?;
            open_path(directory.as_raw_fd(), &path, nofollow)
        }
    }
}

/// Where an open descriptor's file is, as the kernel names it.
fn location(fd: RawFd) -> Option<Vec<u8>> {
    let name = CString::new(format!("/proc/self/fd/{fd}")).ok()?;
    let mut buffer = vec![0u8; libc::PATH_MAX as usize + 64];
    // SAFETY: a valid path and a buffer of the length given.
    let length = unsafe { libc::readlink(name.as_ptr(), buffer.as_mut_ptr().cast(), buffer.len()) };
    if length <= 0 || length as usize >= buffer.len() {
        return None;
    }
    buffer.truncate(length as usize);
    Some(buffer)
}

/// Whether `chown(uid, gid)` would leave the file's owner and group as they are.
fn same_owner(file: &OwnedFd, uid: u32, gid: u32) -> bool {
    // SAFETY: fstat on a descriptor we own, into a zeroed stat. It works on O_PATH descriptors.
    let stat = unsafe {
        let mut stat: libc::stat = std::mem::zeroed();
        if libc::fstat(file.as_raw_fd(), &mut stat) != 0 {
            return false;
        }
        stat
    };
    (uid == u32::MAX || uid == stat.st_uid) && (gid == u32::MAX || gid == stat.st_gid)
}

impl Drop for Tracker {
    fn drop(&mut self) {
        claims().retain(|_, (owner, _)| *owner != self.id);
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::process::CommandExt as _;
    use std::process::{Child, Command, Stdio};

    use super::*;

    /// A program in a session of its own, outside the sandbox. `sandboxed`: under `no_new_privs`
    /// and a seccomp filter (one that allows everything), as another command's processes are.
    fn session_leader(program: &str, args: &[&str], sandboxed: bool) -> Child {
        let mut command = Command::new(program);
        command.args(args).stdin(Stdio::piped());
        // SAFETY: system calls only, between fork and exec.
        unsafe {
            command.pre_exec(move || {
                if libc::setsid() < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                if sandboxed {
                    const ZERO: libc::c_ulong = 0;
                    let allow = [libc::sock_filter { code: 0x06, jt: 0, jf: 0, k: 0x7fff_0000 }];
                    let program = libc::sock_fprog { len: 1, filter: allow.as_ptr().cast_mut() };
                    if libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1 as libc::c_ulong, ZERO, ZERO, ZERO) != 0
                        || libc::prctl(libc::PR_SET_SECCOMP, libc::SECCOMP_MODE_FILTER as libc::c_ulong, &program) != 0
                    {
                        return Err(std::io::Error::last_os_error());
                    }
                }
                Ok(())
            });
        }
        command.spawn().expect("the program starts")
    }

    struct Reaped(Child);

    impl Drop for Reaped {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    fn tracker(root: i32, processes: Option<u64>, threads: Option<u64>) -> Tracker {
        let listener: OwnedFd = std::fs::File::open("/dev/null").expect("/dev/null").into();
        Tracker::new(listener, root, std::path::Path::new("/nonexistent"), processes, threads)
    }

    fn start(pid: i32) -> u64 {
        procfs::stat(pid).expect("the process is there").start
    }

    fn this_thread() -> i32 {
        // SAFETY: gettid cannot fail.
        unsafe { libc::gettid() }
    }

    /// The command recorded a session whose number a new, unrelated session now has: a sibling
    /// sample's shell, or any program that started one on a reused number. Before the fix, the
    /// number alone made it the command's.
    #[test]
    fn a_session_number_given_to_another_process_is_not_the_commands() {
        let shell = Reaped(session_leader("sleep", &["30"], false));
        let other = Reaped(session_leader("sleep", &["30"], true));
        let (shell_pid, other_pid) = (shell.0.id() as i32, other.0.id() as i32);
        let tracker = tracker(shell_pid, None, None);
        // The command's own process with that number started earlier, and has ended.
        tracker.record_session(Known { pid: other_pid, start: start(other_pid) - 1 });
        assert_eq!(tracker.owner(other_pid, shell_pid), Owner::Other);
        assert_eq!(tracker.group_owner(other_pid, shell_pid), Owner::Other);
        // Nor is it killed with the command, though it runs under a sandbox.
        let members: Vec<i32> = tracker.processes().into_iter().map(|(pid, _)| pid).collect();
        assert_eq!(members, [shell_pid]);

        // The session the command did start is the command's, from any of its sessions.
        let tracker = tracker_with(shell_pid, other_pid);
        assert_eq!(tracker.owner(other_pid, shell_pid), Owner::Command);
        assert_eq!(tracker.group_owner(other_pid, shell_pid), Owner::Command);
        let mut members: Vec<i32> = tracker.processes().into_iter().map(|(pid, _)| pid).collect();
        members.sort();
        let mut expected = vec![shell_pid, other_pid];
        expected.sort();
        assert_eq!(members, expected);
    }

    fn tracker_with(root: i32, session: i32) -> Tracker {
        let tracker = tracker(root, None, None);
        tracker.record_session(Known { pid: session, start: start(session) });
        tracker
    }

    #[test]
    fn the_callers_own_session_is_the_commands() {
        let shell = Reaped(session_leader("sleep", &["30"], false));
        let shell_pid = shell.0.id() as i32;
        let tracker = tracker(shell_pid, None, None);
        assert_eq!(tracker.owner(shell_pid, shell_pid), Owner::Command);
        // Another program, in a session the command never recorded.
        let other = Reaped(session_leader("sleep", &["30"], true));
        assert_eq!(tracker.owner(other.0.id() as i32, shell_pid), Owner::Other);
        // A number nobody has.
        let mut gone = Command::new("true").spawn().expect("true starts");
        let gone_pid = gone.id() as i32;
        gone.wait().unwrap();
        assert_eq!(tracker.owner(gone_pid, shell_pid), Owner::Gone);
    }

    /// The leader of a session ended and left a process the command was never seen with: the
    /// session can no longer be proven the command's, so calls on that process are refused.
    #[test]
    fn a_session_with_no_known_process_left_is_not_proven() {
        let shell = Reaped(session_leader("sleep", &["30"], false));
        let shell_pid = shell.0.id() as i32;
        let mut leader = session_leader("sh", &["-c", "sleep 30 & read line"], false);
        let leader_pid = leader.id() as i32;
        let tracker = tracker_with(shell_pid, leader_pid);
        let in_session = || -> Vec<i32> {
            procfs::pids()
                .into_iter()
                .filter(|pid| *pid != leader_pid && procfs::stat(*pid).is_some_and(|s| s.session == leader_pid))
                .collect()
        };
        let mut left = Vec::new();
        for _ in 0..200 {
            left = in_session();
            if !left.is_empty() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(left.len(), 1, "{left:?}");
        let _cleanup = Killed(left[0]);
        // The leader ends; its child stays in the session.
        drop(leader.stdin.take());
        leader.wait().unwrap();
        assert_eq!(in_session(), left);
        assert_eq!(tracker.owner(left[0], shell_pid), Owner::Other);
        // It is not under a sandbox: the kill leaves it alone too.
        assert!(tracker.processes().iter().all(|(pid, _)| *pid != left[0]));
    }

    struct Killed(i32);

    impl Drop for Killed {
        fn drop(&mut self) {
            // SAFETY: a signal to the test's own stray `sleep`.
            unsafe { libc::kill(self.0, libc::SIGKILL) };
        }
    }

    /// The kernel makes a process only after the supervisor's answer: a count made before it
    /// appears must count it all the same.
    #[test]
    fn starts_on_their_way_are_counted() {
        let shell = Reaped(session_leader("sleep", &["30"], false));
        let tracker = tracker(shell.0.id() as i32, Some(3), None);
        // A thread still in its call (the test's own thread, reading /proc, is in another).
        let busy = Busy::start();
        let me = busy.0;
        assert!(tracker.may_start(me, libc::SYS_clone, true));
        assert!(tracker.may_start(me, libc::SYS_clone, true));
        // The shell and two on their way: the limit, however long they take.
        assert!(!tracker.may_start(me, libc::SYS_clone, true));
        std::thread::sleep(Duration::from_millis(1100));
        assert!(!tracker.may_start(me, libc::SYS_clone, true));
        // The thread that asked makes its next call: its starts have happened, and made nothing
        // that is still there.
        tracker.past_call(me);
        assert!(tracker.may_start(me, libc::SYS_clone, true));
    }

    /// Each command notes its sessions in a file of its own (two commands of a sample can run at
    /// once), a session that ended is taken out of it (its number can go to another program's
    /// session, which a sweep must not kill), and the file goes when the command does.
    #[test]
    fn the_record_holds_the_sessions_left() {
        let dir = std::env::temp_dir().join(format!("stellarator-record-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let slot = dir.join("1.sessions");
        let shell = Reaped(session_leader("sleep", &["30"], false));
        let shell_pid = shell.0.id() as i32;
        let (first, second) = (tracker(shell_pid, None, None), tracker(shell_pid, None, None));
        first.keep_record(&slot);
        second.keep_record(&slot);
        let path = |t: &Tracker| t.record.lock().unwrap().as_ref().map(|(_, path)| path.clone()).unwrap();
        let sessions = |t: &Tracker| -> Vec<i32> {
            let text = std::fs::read_to_string(path(t)).unwrap();
            let mut numbers: Vec<i32> = text.lines().skip(1).map(|l| l.split(' ').next().unwrap().parse().unwrap()).collect();
            numbers.sort();
            numbers
        };
        let mut short = session_leader("sleep", &["0.2"], false);
        let short_pid = short.id() as i32;
        first.record_session(Known { pid: short_pid, start: start(short_pid) });
        first.note_session(short_pid);
        let mut both = vec![shell_pid, short_pid];
        both.sort();
        assert_eq!(sessions(&first), both);
        assert_eq!(sessions(&second), [shell_pid]);
        // The session ends: the next scan finds it so and takes it out.
        short.wait().unwrap();
        let _ = first.processes();
        assert_eq!(sessions(&first), [shell_pid]);
        let (first_path, second_path) = (path(&first), path(&second));
        first.drop_record();
        assert!(!first_path.exists() && second_path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A thread of the test that runs without a system call until it is dropped, as one whose
    /// start of a process has not come back yet would look from outside; its number.
    struct Busy(i32, std::sync::Arc<AtomicBool>);

    impl Busy {
        fn start() -> Self {
            let (number, told) = std::sync::mpsc::channel();
            let stop = std::sync::Arc::new(AtomicBool::new(false));
            let stopped = stop.clone();
            std::thread::spawn(move || {
                number.send(this_thread()).unwrap();
                while !stopped.load(Ordering::Relaxed) {
                    std::hint::spin_loop();
                }
            });
            Self(told.recv().unwrap(), stop)
        }
    }

    impl Drop for Busy {
        fn drop(&mut self) {
            self.1.store(true, Ordering::Relaxed);
        }
    }

    /// Two threads of one process are allowed a process each. One has made its process and its
    /// next call; the other's process is still on its way. The new process stands for the first
    /// start only: before, it was taken for the second one, which then counted no more.
    #[test]
    fn a_new_process_stands_for_one_start_only() {
        let shell = Reaped(session_leader("sleep", &["30"], false));
        let shell_pid = shell.0.id() as i32;
        let tracker = tracker(shell_pid, Some(3), None);
        let busy = Busy::start();
        let (first, second) = (this_thread(), busy.0);
        assert!(tracker.may_start(first, libc::SYS_clone, true));
        assert!(tracker.may_start(second, libc::SYS_clone, true));
        // The first start's process: a child of this process, in a session the command recorded.
        let made = Reaped(session_leader("sleep", &["30"], false));
        let made_pid = made.0.id() as i32;
        tracker.record_session(Known { pid: made_pid, start: start(made_pid) });
        tracker.past_call(first);
        // The shell, the first start's process and the second's on its way: the limit.
        assert!(!tracker.may_start(first, libc::SYS_clone, true));
        // The second start happens and makes nothing (its thread is in another call, or gone):
        // room for one.
        drop(busy);
        std::thread::sleep(Duration::from_millis(100));
        assert!(tracker.may_start(first, libc::SYS_clone, true));
    }

    #[test]
    fn threads_are_counted_over_the_whole_command() {
        let shell = Reaped(session_leader("sleep", &["30"], false));
        let tracker = tracker(shell.0.id() as i32, None, Some(4));
        let busy = Busy::start();
        let me = busy.0;
        for _ in 0..3 {
            assert!(tracker.may_start(me, libc::SYS_clone, false));
        }
        assert!(!tracker.may_start(me, libc::SYS_clone, false));
        assert!(!tracker.may_start(me, libc::SYS_clone, true));
    }
}
