//! The seccomp filter: what Landlock does not cover.
//!
//! The filter is a denylist over the native system call table. Three answers:
//!
//! - an error, for the network, for other ways out (io_uring, ptrace, mounts, namespaces, the
//!   kernel keyring, ...) and for extended attributes;
//! - the supervisor (`notify.rs`), for the calls whose answer depends on which file or process
//!   they name, or on how many the command has: `chmod`, `chown` and `utimes` (Landlock does not
//!   cover them), `setsid` (so that every session of the command is known when it is killed), new
//!   processes and threads (counted), and, before Landlock ABI 6, signals; and `rename` and `link`,
//!   which it lets through, but not while the folder is being measured;
//! - allowed, for everything else.
//!
//! Unix sockets are closed off entirely, not only with the network off: Landlock does not check
//! `connect` or `sendto` on a socket path, and the session's D-Bus, a Docker socket, an SSH agent
//! or the system log would be a way out. `socketpair` stays for the connected kinds (stream and
//! seqpacket), for pipes between a command's own processes.

use libc::{c_long, sock_filter};

// Classic BPF.
const LD_ABS: u16 = 0x20; // BPF_LD | BPF_W | BPF_ABS
const JEQ: u16 = 0x15; // BPF_JMP | BPF_JEQ | BPF_K
const JGE: u16 = 0x35; // BPF_JMP | BPF_JGE | BPF_K
const JSET: u16 = 0x45; // BPF_JMP | BPF_JSET | BPF_K
const AND: u16 = 0x54; // BPF_ALU | BPF_AND | BPF_K
const RET: u16 = 0x06; // BPF_RET | BPF_K

// Offsets in `struct seccomp_data` (little-endian: the low half of an argument comes first).
const OFF_NR: u32 = 0;
const OFF_ARCH: u32 = 4;
const fn arg(n: u32) -> u32 {
    16 + 8 * n
}

const ALLOW: u32 = 0x7fff_0000;
const KILL_PROCESS: u32 = 0x8000_0000;
const USER_NOTIF: u32 = 0x7fc0_0000;
const fn errno(code: i32) -> u32 {
    0x0005_0000 | (code as u32 & 0xffff)
}

#[cfg(target_arch = "x86_64")]
const NATIVE_ARCH: u32 = 0xc000_003e; // AUDIT_ARCH_X86_64
#[cfg(target_arch = "aarch64")]
const NATIVE_ARCH: u32 = 0xc000_00b7; // AUDIT_ARCH_AARCH64

/// Whether seccomp filters are written for this processor.
pub(crate) const ARCH_SUPPORTED: bool = cfg!(any(target_arch = "x86_64", target_arch = "aarch64"));

// System calls added after the tables were unified (the same number on every architecture), by
// number: not every libc version names them.
pub(crate) const SYS_PIDFD_SEND_SIGNAL: c_long = 424;
const SYS_IO_URING_SETUP: c_long = 425;
const SYS_IO_URING_ENTER: c_long = 426;
const SYS_IO_URING_REGISTER: c_long = 427;
const SYS_OPEN_TREE: c_long = 428;
const SYS_MOVE_MOUNT: c_long = 429;
const SYS_FSOPEN: c_long = 430;
const SYS_FSCONFIG: c_long = 431;
const SYS_FSMOUNT: c_long = 432;
const SYS_FSPICK: c_long = 433;
const SYS_CLONE3: c_long = 435;
const SYS_MOUNT_SETATTR: c_long = 442;
const SYS_QUOTACTL_FD: c_long = 443;
pub(crate) const SYS_FCHMODAT2: c_long = 452;
const SYS_SETXATTRAT: c_long = 463;
const SYS_REMOVEXATTRAT: c_long = 466;
const SYS_OPEN_TREE_ATTR: c_long = 467;
const SYS_FILE_SETATTR: c_long = 469;

/// `CLONE_NEWNS | NEWCGROUP | NEWUTS | NEWIPC | NEWUSER | NEWPID | NEWNET`.
const CLONE_NAMESPACES: u32 = 0x7e02_0000;

fn stmt(code: u16, k: u32) -> sock_filter {
    sock_filter { code, jt: 0, jf: 0, k }
}

fn jump(code: u16, k: u32, jt: u8, jf: u8) -> sock_filter {
    sock_filter { code, jt, jf, k }
}

/// A filter under construction. Every block starts and ends with the system call number in the
/// accumulator; a block that loads an argument returns instead of falling through.
struct Program(Vec<sock_filter>);

impl Program {
    /// `nr` gets `action`.
    fn on(&mut self, nr: c_long, action: u32) {
        self.0.push(jump(JEQ, nr as u32, 0, 1));
        self.0.push(stmt(RET, action));
    }

    fn deny(&mut self, calls: &[c_long], code: i32) {
        for nr in calls {
            self.on(*nr, errno(code));
        }
    }

    fn notify(&mut self, calls: &[c_long]) {
        for nr in calls {
            self.on(*nr, USER_NOTIF);
        }
    }

    /// A block for one system call: `body` runs when the number matches and must return.
    fn block(&mut self, nr: c_long, body: Vec<sock_filter>) {
        self.0.push(jump(JEQ, nr as u32, 0, body.len() as u8));
        self.0.extend(body);
    }
}

/// The calls the supervisor answers because they change a file's mode, owner or times.
pub(crate) fn metadata_calls() -> Vec<c_long> {
    #[allow(unused_mut)]
    let mut calls = vec![
        libc::SYS_fchmod,
        libc::SYS_fchmodat,
        SYS_FCHMODAT2,
        libc::SYS_fchown,
        libc::SYS_fchownat,
        libc::SYS_utimensat,
    ];
    #[cfg(target_arch = "x86_64")]
    calls.extend([
        libc::SYS_chmod,
        libc::SYS_chown,
        libc::SYS_lchown,
        libc::SYS_utime,
        libc::SYS_utimes,
        libc::SYS_futimesat,
    ]);
    calls
}

/// The calls that move a file or folder, or give a file another name: the supervisor lets each
/// through as it comes (Landlock decides whether it may), but not while the monitor thread, which
/// answers them, walks the folder to measure it. A command that moved what it wrote out of the
/// walk's way, from a folder not yet listed into one listed already, could otherwise hide it from
/// every check.
pub(crate) fn move_calls() -> Vec<c_long> {
    #[allow(unused_mut)]
    let mut calls = vec![libc::SYS_renameat2, libc::SYS_linkat];
    #[cfg(target_arch = "x86_64")]
    calls.extend([libc::SYS_rename, libc::SYS_renameat, libc::SYS_link]);
    calls
}

/// The calls that send a signal to a process named by number.
pub(crate) fn signal_calls() -> Vec<c_long> {
    vec![
        libc::SYS_kill,
        libc::SYS_tkill,
        libc::SYS_tgkill,
        libc::SYS_rt_sigqueueinfo,
        libc::SYS_rt_tgsigqueueinfo,
        SYS_PIDFD_SEND_SIGNAL,
    ]
}

/// The calls that change how another process runs, named by number: its resource limits (a CPU
/// limit of zero ends a process as surely as a signal), its priority, its processors. Landlock
/// covers none of them, on any kernel.
pub(crate) fn tuning_calls() -> Vec<c_long> {
    vec![
        libc::SYS_prlimit64,
        libc::SYS_sched_setaffinity,
        libc::SYS_sched_setscheduler,
        libc::SYS_sched_setparam,
        libc::SYS_sched_setattr,
        libc::SYS_setpriority,
        libc::SYS_ioprio_set,
    ]
}

/// `PRIO_PROCESS` and `IOPRIO_WHO_PROCESS`: the `which` that makes `who` a process number.
pub(crate) const PRIO_PROCESS: u32 = 0;
pub(crate) const IOPRIO_WHO_PROCESS: u32 = 1;

/// The calls that start a process. `clone` also starts threads; the filter lets those through.
pub(crate) fn process_calls() -> Vec<c_long> {
    #[allow(unused_mut)]
    let mut calls = vec![libc::SYS_clone];
    #[cfg(target_arch = "x86_64")]
    calls.extend([libc::SYS_fork, libc::SYS_vfork]);
    calls
}

/// `CLONE_THREAD`: the new task is a thread of the caller, not a process.
pub(crate) const CLONE_THREAD: u32 = 0x0001_0000;
/// `CLONE_FILES`: the new task shares the caller's table of open files.
const CLONE_FILES: u32 = 0x0000_0400;
/// `CLONE_PARENT`: the new process is a child of the caller's parent, not of the caller.
const CLONE_PARENT: u32 = 0x0000_8000;

const SYS_MEMFD_SECRET: c_long = 447;

/// What the filter of one command depends on.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Rules {
    /// The caller turned the network on.
    pub(crate) network: bool,
    /// The kernel's Landlock cannot scope signals, so the supervisor answers them.
    pub(crate) mediate_signals: bool,
    /// The command has a process limit: the supervisor is asked before each new process.
    pub(crate) count_processes: bool,
    /// The command has a thread limit: the supervisor is asked before each new thread as well.
    pub(crate) count_threads: bool,
}

/// Where a test in a [`Block`] goes on.
#[derive(Clone, Copy)]
enum To {
    Next,
    Deny,
    Allow,
}

/// The body of a block, written with named targets. Past its last test it allows.
struct Block(Vec<(sock_filter, To, To)>);

impl Block {
    fn load(k: u32) -> Self {
        Self(vec![(stmt(LD_ABS, k), To::Next, To::Next)])
    }

    fn test(mut self, code: u16, k: u32, yes: To, no: To) -> Self {
        self.0.push((jump(code, k, 0, 0), yes, no));
        self
    }

    fn op(mut self, code: u16, k: u32) -> Self {
        self.0.push((stmt(code, k), To::Next, To::Next));
        self
    }

    /// The instructions, then "allow" (also where the tests run out) and `deny`.
    fn finish(self, deny: sock_filter) -> Vec<sock_filter> {
        let (allow_at, deny_at) = (self.0.len(), self.0.len() + 1);
        let mut body: Vec<sock_filter> = self
            .0
            .into_iter()
            .enumerate()
            .map(|(i, (mut ins, yes, no))| {
                let offset = |to| match to {
                    To::Next => 0,
                    To::Deny => (deny_at - i - 1) as u8,
                    To::Allow => (allow_at - i - 1) as u8,
                };
                if ins.code & 0x07 == 0x05 {
                    ins.jt = offset(yes);
                    ins.jf = offset(no);
                }
                ins
            })
            .collect();
        body.push(stmt(RET, ALLOW));
        body.push(deny);
        body
    }
}

/// The filter for one command.
pub(crate) fn program(rules: Rules) -> Vec<sock_filter> {
    let Rules { network, mediate_signals, count_processes, count_threads } = rules;
    let mut p = Program(Vec::with_capacity(256));

    // Only the native table: a filter written for it means nothing for another one, so a 32-bit
    // program (or the x32 table on x86-64) is ended at its first call.
    p.0.push(stmt(LD_ABS, OFF_ARCH));
    p.0.push(jump(JEQ, NATIVE_ARCH, 1, 0));
    p.0.push(stmt(RET, KILL_PROCESS));
    p.0.push(stmt(LD_ABS, OFF_NR));
    #[cfg(target_arch = "x86_64")]
    {
        p.0.push(jump(JGE, 0x4000_0000, 0, 1));
        p.0.push(stmt(RET, KILL_PROCESS));
    }

    // ---- The network ----------------------------------------------------------------------
    let deny = stmt(RET, errno(libc::EPERM));
    let allow = stmt(RET, ALLOW);
    if network {
        // IPv4, IPv6 and the routing socket that getaddrinfo and `ip` read; nothing else.
        p.block(
            libc::SYS_socket,
            vec![
                stmt(LD_ABS, arg(0)),
                jump(JEQ, libc::AF_INET as u32, 5, 0),
                jump(JEQ, libc::AF_INET6 as u32, 4, 0),
                jump(JEQ, libc::AF_NETLINK as u32, 0, 2),
                stmt(LD_ABS, arg(2)),
                jump(JEQ, libc::NETLINK_ROUTE as u32, 1, 0),
                deny,
                allow,
            ],
        );
    } else {
        p.deny(
            &[
                libc::SYS_socket,
                libc::SYS_connect,
                libc::SYS_bind,
                libc::SYS_listen,
                libc::SYS_accept,
                libc::SYS_accept4,
            ],
            libc::EPERM,
        );
    }
    // A pair of connected Unix sockets of the two connected kinds, and no other: a datagram socket
    // (SOCK_DGRAM, and SOCK_RAW, which Unix sockets take as datagram) can send to any socket's
    // path, the system log's included. A stream or seqpacket pair stays connected to its peer: the
    // kernel ignores an address given to sendto on it, and connect fails. Rust's standard library
    // makes a seqpacket pair to start a process (cargo starting rustc).
    p.block(
        libc::SYS_socketpair,
        Block::load(arg(0))
            .test(JEQ, libc::AF_UNIX as u32, To::Next, To::Deny)
            .op(LD_ABS, arg(1))
            .op(AND, 0xf)
            .test(JEQ, libc::SOCK_STREAM as u32, To::Allow, To::Next)
            .test(JEQ, libc::SOCK_SEQPACKET as u32, To::Allow, To::Deny)
            .finish(deny),
    );

    // ---- Other ways out -------------------------------------------------------------------
    // "Not implemented" where libraries fall back on it: io_uring (which would make sockets
    // without `socket`), clone3 (its flags are in memory the filter cannot read; glibc falls back
    // to clone, whose flags are checked below) and the kernel keyring.
    p.deny(
        &[
            SYS_IO_URING_SETUP,
            SYS_IO_URING_ENTER,
            SYS_IO_URING_REGISTER,
            SYS_CLONE3,
            libc::SYS_add_key,
            libc::SYS_request_key,
            libc::SYS_keyctl,
        ],
        libc::ENOSYS,
    );
    // New namespaces: a user namespace hands out capabilities inside it. New processes and threads
    // are counted by the supervisor when the command has a limit on them. The kernel's own limit
    // (RLIMIT_NPROC) counts every process and thread of the user, so one command's would use up
    // another's allowance, and the user's own programs'.
    // Refused too: a process made a child of the caller's parent (CLONE_PARENT), which the count
    // could take for another start of that parent; and a thread with a table of open files of its
    // own (CLONE_THREAD without CLONE_FILES), whose files the size check would not see. Thread
    // libraries (glibc, musl, Go, Java) share the table.
    let ask = stmt(RET, USER_NOTIF);
    let new_thread = if count_threads { ask } else { allow };
    let new_process = if count_processes || count_threads { ask } else { allow };
    p.block(
        libc::SYS_clone,
        vec![
            stmt(LD_ABS, arg(0)),
            jump(JSET, CLONE_NAMESPACES | CLONE_PARENT, 0, 1),
            deny,
            jump(JSET, CLONE_THREAD, 0, 3),
            jump(JSET, CLONE_FILES, 1, 0),
            deny,
            new_thread,
            new_process,
        ],
    );
    #[cfg(target_arch = "x86_64")]
    if count_processes || count_threads {
        p.notify(&[libc::SYS_fork, libc::SYS_vfork]);
    }
    p.deny(
        &[
            libc::SYS_unshare,
            libc::SYS_setns,
            libc::SYS_ptrace,
            libc::SYS_process_vm_readv,
            libc::SYS_process_vm_writev,
            libc::SYS_kcmp,
            libc::SYS_mount,
            libc::SYS_umount2,
            SYS_OPEN_TREE,
            SYS_OPEN_TREE_ATTR,
            SYS_MOVE_MOUNT,
            SYS_FSOPEN,
            SYS_FSCONFIG,
            SYS_FSMOUNT,
            SYS_FSPICK,
            SYS_MOUNT_SETATTR,
            libc::SYS_pivot_root,
            libc::SYS_chroot,
            libc::SYS_name_to_handle_at,
            libc::SYS_open_by_handle_at,
            libc::SYS_bpf,
            libc::SYS_perf_event_open,
            libc::SYS_userfaultfd,
            libc::SYS_fanotify_init,
            libc::SYS_kexec_load,
            libc::SYS_kexec_file_load,
            libc::SYS_init_module,
            libc::SYS_finit_module,
            libc::SYS_delete_module,
            libc::SYS_reboot,
            libc::SYS_swapon,
            libc::SYS_swapoff,
            libc::SYS_acct,
            libc::SYS_quotactl,
            SYS_QUOTACTL_FD,
            libc::SYS_syslog,
            libc::SYS_settimeofday,
            libc::SYS_clock_settime,
            libc::SYS_clock_adjtime,
            libc::SYS_adjtimex,
            libc::SYS_sethostname,
            libc::SYS_setdomainname,
            SYS_FILE_SETATTR,
        ],
        libc::EPERM,
    );

    // ---- What Landlock leaves open on files ---------------------------------------------------
    // Extended attributes: "not supported", which cp, tar and rsync take quietly.
    p.deny(
        &[
            libc::SYS_setxattr,
            libc::SYS_lsetxattr,
            libc::SYS_fsetxattr,
            libc::SYS_removexattr,
            libc::SYS_lremovexattr,
            libc::SYS_fremovexattr,
            SYS_SETXATTRAT,
            SYS_REMOVEXATTRAT,
        ],
        libc::ENOTSUP,
    );
    p.notify(&metadata_calls());
    p.notify(&move_calls());

    // ---- Memory the memory limit does not count ---------------------------------------------
    // RLIMIT_DATA counts a process's private memory only. Shared anonymous memory and memfd files
    // are shared memory (Shmem), which no limit of the process counts: refused, so that the memory
    // limit holds. ("Not implemented" for memfd, where libraries fall back on a file.) Shared
    // file mappings stay: their pages are the file's, in the workspace, counted by its size cap.
    p.deny(&[libc::SYS_memfd_create, SYS_MEMFD_SECRET], libc::ENOSYS);
    // A mapping that grows down like a stack (MAP_GROWSDOWN) is not counted either.
    const MAP_SHARED: u32 = 0x01; // MAP_SHARED_VALIDATE (0x03) has the bit too
    const MAP_ANONYMOUS: u32 = 0x20;
    const MAP_GROWSDOWN: u32 = 0x0100;
    p.block(
        libc::SYS_mmap,
        Block::load(arg(3))
            .test(JSET, MAP_GROWSDOWN, To::Deny, To::Next)
            .test(JSET, MAP_ANONYMOUS, To::Next, To::Allow)
            .test(JSET, MAP_SHARED, To::Deny, To::Allow)
            .finish(deny),
    );

    // ---- Memory and queues shared by name with every process of the user ----------------------
    // System V shared memory, semaphores and message queues, and POSIX message queues: another
    // program's (an X server's images, a database's buffers) could be attached.
    p.deny(
        &[
            libc::SYS_shmget,
            libc::SYS_shmat,
            libc::SYS_shmctl,
            libc::SYS_shmdt,
            libc::SYS_semget,
            libc::SYS_semop,
            libc::SYS_semtimedop,
            libc::SYS_semctl,
            libc::SYS_msgget,
            libc::SYS_msgsnd,
            libc::SYS_msgrcv,
            libc::SYS_msgctl,
            libc::SYS_mq_open,
            libc::SYS_mq_unlink,
            libc::SYS_mq_notify,
        ],
        libc::ENOSYS,
    );

    // ---- Processes --------------------------------------------------------------------------
    p.notify(&[libc::SYS_setsid]);
    // A process that takes its descendants' orphans as its own children (PR_SET_CHILD_SUBREAPER)
    // would have children it did not start, which the process count could take for its own starts.
    const PR_SET_CHILD_SUBREAPER: u32 = 36;
    p.block(libc::SYS_prctl, Block::load(arg(0)).test(JEQ, PR_SET_CHILD_SUBREAPER, To::Deny, To::Allow).finish(deny));
    // On itself (process 0) a process may set what it likes; any other number is asked about.
    for nr in [
        libc::SYS_prlimit64,
        libc::SYS_sched_setaffinity,
        libc::SYS_sched_setscheduler,
        libc::SYS_sched_setparam,
        libc::SYS_sched_setattr,
    ] {
        p.block(nr, vec![stmt(LD_ABS, arg(0)), jump(JEQ, 0, 1, 0), ask, allow]);
    }
    for (nr, own_process) in [(libc::SYS_setpriority, PRIO_PROCESS), (libc::SYS_ioprio_set, IOPRIO_WHO_PROCESS)] {
        p.block(
            nr,
            vec![
                stmt(LD_ABS, arg(0)),
                jump(JEQ, own_process, 0, 2),
                stmt(LD_ABS, arg(1)),
                jump(JEQ, 0, 1, 0),
                ask,
                allow,
            ],
        );
    }
    // A descriptor's owner gets a signal (any signal, with F_SETSIG) when the descriptor is ready:
    // a signal to a process of the caller's choice. Landlock ABI 6 checks the owner.
    const FIOSETOWN: u32 = 0x8901;
    const SIOCSPGRP: u32 = 0x8902;
    if mediate_signals {
        p.notify(&signal_calls());
        const F_SETOWN: u32 = 8;
        const F_SETOWN_EX: u32 = 15;
        p.block(
            libc::SYS_fcntl,
            vec![stmt(LD_ABS, arg(1)), jump(JEQ, F_SETOWN, 1, 0), jump(JEQ, F_SETOWN_EX, 0, 1), deny, allow],
        );
    }
    // The network interfaces, with the network off: the generic socket requests (SIOCGIFCONF,
    // SIOCGIFHWADDR, SIOCETHTOOL, ...) and the wireless ones answer on any socket, a socket pair's
    // too, with every interface's addresses, MAC and network name. The range holds the old-style
    // requests from SIOCGIFNAME (0x8910) to the last wireless one (0x8BFF); below it stay
    // FIOGETOWN, SIOCATMARK and the time stamps. The kernel reads the request as 32 bits.
    // With the network on, the routing socket tells the same.
    const INTERFACES: std::ops::Range<u32> = 0x8910..0x8C00;
    if mediate_signals || !network {
        let mut ioctl = Block::load(arg(1));
        if mediate_signals {
            ioctl = ioctl.test(JEQ, FIOSETOWN, To::Deny, To::Next).test(JEQ, SIOCSPGRP, To::Deny, To::Next);
        }
        if !network {
            ioctl = ioctl.test(JGE, INTERFACES.start, To::Next, To::Allow).test(JGE, INTERFACES.end, To::Allow, To::Deny);
        }
        p.block(libc::SYS_ioctl, ioctl.finish(deny));
    }

    p.0.push(allow);
    p.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every_rules() -> Vec<Rules> {
        let mut all = Vec::new();
        for bits in 0..16u8 {
            all.push(Rules {
                network: bits & 1 != 0,
                mediate_signals: bits & 2 != 0,
                count_processes: bits & 4 != 0,
                count_threads: bits & 8 != 0,
            });
        }
        all
    }

    /// Every jump lands inside the program, and the program ends by returning.
    #[test]
    fn the_filter_is_well_formed() {
        for rules in every_rules() {
            let program = program(rules);
            assert!(program.len() < 4096);
            for (i, ins) in program.iter().enumerate() {
                if ins.code & 0x07 == 0x05 {
                    let after = i + 1;
                    assert!(after + (ins.jt as usize) < program.len(), "jt of {i}");
                    assert!(after + (ins.jf as usize) < program.len(), "jf of {i}");
                }
            }
            assert_eq!(program.last().map(|i| (i.code, i.k)), Some((RET, ALLOW)));
        }
    }

    /// What the filter answers to one call, worked out as the kernel does.
    fn answer(rules: Rules, nr: c_long, args: [u64; 6]) -> u32 {
        let program = program(rules);
        // struct seccomp_data as 32-bit words: nr, arch, the instruction pointer, the arguments.
        let mut data = [0u32; 16];
        data[0] = nr as u32;
        data[1] = NATIVE_ARCH;
        for (i, a) in args.iter().enumerate() {
            data[4 + 2 * i] = *a as u32;
            data[5 + 2 * i] = (*a >> 32) as u32;
        }
        let (mut accumulator, mut pc) = (0u32, 0usize);
        loop {
            let ins = program[pc];
            pc += 1;
            let jump = |taken: bool| if taken { ins.jt as usize } else { ins.jf as usize };
            match ins.code {
                LD_ABS => accumulator = data[(ins.k / 4) as usize],
                AND => accumulator &= ins.k,
                RET => return ins.k,
                JEQ => pc += jump(accumulator == ins.k),
                JGE => pc += jump(accumulator >= ins.k),
                JSET => pc += jump(accumulator & ins.k != 0),
                code => panic!("instruction {code:#x} at {}", pc - 1),
            }
        }
    }

    const REFUSED: u32 = 0x0005_0000 | libc::EPERM as u32;

    #[test]
    fn socket_pairs_are_connected_unix_pairs_only() {
        for rules in every_rules() {
            let pair = |family: i32, kind: i32| answer(rules, libc::SYS_socketpair, [family as u64, kind as u64, 0, 0, 0, 0]);
            assert_eq!(pair(libc::AF_UNIX, libc::SOCK_STREAM), ALLOW);
            assert_eq!(pair(libc::AF_UNIX, libc::SOCK_STREAM | libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK), ALLOW);
            assert_eq!(pair(libc::AF_UNIX, libc::SOCK_SEQPACKET | libc::SOCK_CLOEXEC), ALLOW);
            for kind in [libc::SOCK_DGRAM, libc::SOCK_RAW, libc::SOCK_RDM, 10, libc::SOCK_DGRAM | libc::SOCK_CLOEXEC] {
                assert_eq!(pair(libc::AF_UNIX, kind), REFUSED, "{rules:?} type {kind:#x}");
            }
            assert_eq!(pair(libc::AF_INET, libc::SOCK_STREAM), REFUSED);
            assert_eq!(pair(libc::AF_TIPC, libc::SOCK_RDM), REFUSED);
        }
    }

    #[test]
    fn interface_requests_are_refused_with_the_network_off() {
        const SIOCGIFHWADDR: u64 = 0x8927;
        for rules in every_rules() {
            let ioctl = |request: u64| answer(rules, libc::SYS_ioctl, [3, request, 0, 0, 0, 0]);
            let interfaces = if rules.network { ALLOW } else { REFUSED };
            // SIOCGIFNAME, SIOCGIFCONF, SIOCGIFHWADDR, SIOCETHTOOL, SIOCGIWESSID, the last wireless one.
            for request in [0x8910, 0x8912, SIOCGIFHWADDR, 0x8946, 0x8B1B, 0x8BFF] {
                assert_eq!(ioctl(request), interfaces, "{rules:?} {request:#x}");
            }
            // The kernel reads the request as 32 bits: high bits do not hide it.
            assert_eq!(ioctl(0x1_0000_0000 | SIOCGIFHWADDR), interfaces, "{rules:?}");
            // Terminals, FIONREAD, SIOCATMARK, FIOGETOWN, a file system request, the next range.
            for request in [0x5401, 0x541B, 0x8905, 0x8903, 0x8008_6601, 0x8C00] {
                assert_eq!(ioctl(request), ALLOW, "{rules:?} {request:#x}");
            }
            let owner = if rules.mediate_signals { REFUSED } else { ALLOW };
            assert_eq!(ioctl(0x8901), owner, "{rules:?} FIOSETOWN");
            assert_eq!(ioctl(0x8902), owner, "{rules:?} SIOCSPGRP");
        }
    }

    #[test]
    fn shared_memory_outside_the_limit_is_refused() {
        const PRIVATE: u64 = 0x02;
        const SHARED: u64 = 0x01;
        const SHARED_VALIDATE: u64 = 0x03;
        const ANONYMOUS: u64 = 0x20;
        for rules in every_rules() {
            let mmap = |flags: u64| answer(rules, libc::SYS_mmap, [0, 4096, 3, flags, u64::MAX, 0]);
            assert_eq!(mmap(SHARED | ANONYMOUS), REFUSED);
            assert_eq!(mmap(SHARED_VALIDATE | ANONYMOUS), REFUSED);
            assert_eq!(mmap(PRIVATE | ANONYMOUS), ALLOW);
            assert_eq!(mmap(SHARED), ALLOW, "a file's pages are the file's");
            assert_eq!(mmap(PRIVATE), ALLOW);
            assert_eq!(mmap(PRIVATE | ANONYMOUS | 0x0100), REFUSED, "MAP_GROWSDOWN");
            assert_eq!(answer(rules, libc::SYS_memfd_create, [0; 6]), 0x0005_0000 | libc::ENOSYS as u32);
        }
    }

    #[test]
    fn moves_go_to_the_supervisor() {
        for rules in every_rules() {
            for nr in move_calls() {
                assert_eq!(answer(rules, nr, [0; 6]), USER_NOTIF, "{rules:?} {nr}");
            }
        }
    }

    #[test]
    fn no_process_takes_orphans_as_its_children() {
        for rules in every_rules() {
            assert_eq!(answer(rules, libc::SYS_prctl, [36, 1, 0, 0, 0, 0]), REFUSED, "{rules:?} PR_SET_CHILD_SUBREAPER");
            // PR_SET_NAME, PR_SET_PDEATHSIG and the others stay.
            assert_eq!(answer(rules, libc::SYS_prctl, [15, 0, 0, 0, 0, 0]), ALLOW, "{rules:?}");
            assert_eq!(answer(rules, libc::SYS_prctl, [1, 9, 0, 0, 0, 0]), ALLOW, "{rules:?}");
        }
    }

    #[test]
    fn new_threads_and_processes_go_to_the_supervisor_when_counted() {
        const SIGCHLD: u64 = 17;
        // As glibc makes a thread: CLONE_VM, CLONE_FILES, CLONE_SIGHAND, CLONE_THREAD.
        let thread = (CLONE_THREAD | 0x0000_0100 | CLONE_FILES | 0x0000_0800) as u64 | SIGCHLD;
        for rules in every_rules() {
            let clone = |flags: u64| answer(rules, libc::SYS_clone, [flags, 0, 0, 0, 0, 0]);
            let counted = |yes: bool| if yes { USER_NOTIF } else { ALLOW };
            assert_eq!(clone(thread), counted(rules.count_threads), "{rules:?}");
            assert_eq!(clone(SIGCHLD), counted(rules.count_processes || rules.count_threads), "{rules:?}");
            assert_eq!(clone(0x1000_0000 | SIGCHLD), REFUSED, "{rules:?} CLONE_NEWUSER");
            assert_eq!(clone(u64::from(CLONE_PARENT) | SIGCHLD), REFUSED, "{rules:?} CLONE_PARENT");
            assert_eq!(clone(thread & !u64::from(CLONE_FILES)), REFUSED, "{rules:?} a thread without the files");
        }
    }
}
