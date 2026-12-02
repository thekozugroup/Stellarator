# The shell sandbox

`crates/shell` runs shell commands and file edits for one sample in a scratch folder, inside the
operating system's sandbox. It is the foundation for runs where the model works as coding harnesses
do: every sample of such a run executes model-written commands on the user's own computer.

This page says what is enforced on each platform, what is not, and how each rule is proven. Runs
in the REPL format use the crate: their scripts' `$` commands and file helpers go through it
([tools.md](tools.md#the-repl-format)).

- [What a command gets](#what-a-command-gets)
- [What is enforced](#what-is-enforced)
- [What is not enforced](#what-is-not-enforced)
- [Limits and defaults](#limits-and-defaults)
- [Cost](#cost)
- [Linux](#linux)
- [macOS](#macos)
- [Windows](#windows)
- [After a command](#after-a-command)
- [File helpers](#file-helpers)
- [Proof](#proof)

There is no unsandboxed mode. Where the sandbox is missing, running a command is an error that
says why (`Error::Unsupported`), and `support()` reports the same reason beforehand.

## What a command gets

**A workspace per sample.** `Workspaces::create` makes a folder for one sample, empty or as a copy
of a template folder, and deletes it when the `Workspace` is dropped. Folders left by a process
that died are deleted, after the processes their commands left are killed, at once on Linux (by
the reaper, a helper process that Stellarator started), and otherwise when the next process opens
the same base ([If Stellarator dies](#if-stellarator-dies)). `WorkspaceOptions::leave_out_version_control`
leaves a template's `.git`, `.hg` and `.svn` (at any depth, folders or files) out of the copy:
they are neither copied nor counted toward the caps.

| Platform | Base | Why there |
| --- | --- | --- |
| Linux | `/var/tmp/stellarator` | On disk everywhere. `/tmp` is memory on Debian 13 and Fedora, so a workspace there would use RAM. `$TMPDIR` and `~/.cache` hold the user's name. |
| macOS | `/private/tmp/stellarator` | The real path of `/tmp`, so `pwd` and `pwd -P` print the same. `$TMPDIR` is a long per-user path under `/var/folders`. |
| Windows | `%ProgramData%\Stellarator\workspaces` | No user name in it. Commands do not run on Windows; the file helpers do. |

```text
/var/tmp/stellarator/
  .locks/3            held by the operating system while slot 3 is in use
  3/                  one sample; the one place its commands may write
    workspace/        the working directory, and the file helpers' root
    home/             HOME
    tmp/              TMPDIR
```

A command's working directory is `/var/tmp/stellarator/<n>/workspace`. `<n>` is the lowest free
number, so with 8 samples in flight every path a model sees is one of eight, with the same shape on
every run and no user name. One exception: where another user owns the base (below), the base is
`/var/tmp/stellarator-<uid>`, so the paths hold the user's number (which a command reads with
`id -u` anyway) and differ from one user to the next. A name without the number would have to be
found by trying, and another user who made the names first could make it differ from run to run.
`HOME` and `TMPDIR` are beside the workspace, not in it, so that caches and dot files do not show
up in `ls -a` or get added by `git add -A`. The base can also be set by the caller.

`/var/tmp` is shared by every user of the computer, so another user can create
`/var/tmp/stellarator` first. `Workspaces::open` checks the base before it uses it:

| The base is | Result |
| --- | --- |
| A folder of this user | Used. Its mode is set to `0700` through the opened folder |
| A symlink, whoever made it and wherever it points | Refused (`Error::Base`); the last component of the path is never followed |
| A folder of another user | Refused |
| In a folder that is not root's or this user's, or that others may write in without the sticky bit | Refused: another user could rename the base and put something else in its place |

`Workspaces::open_default` (and `open_shared` for another base) then uses `/var/tmp/stellarator-<uid>`
instead.

**The shell.** `bash -c <command>` (`/bin/bash`, `/usr/bin/bash` or `/usr/local/bin/bash`); `sh`
where there is no bash. Standard input is empty.

**The environment.** A fixed list, with nothing from Stellarator's own environment: tokens such as
`HF_TOKEN` are not passed to a command. On macOS a command can still read Stellarator's
environment as it was when Stellarator started, and every other process's of the user, through
the kernel ([What is not enforced](#what-is-not-enforced)): there, keep tokens out of it.

| Variable | Value |
| --- | --- |
| `PATH` | Linux: `/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`. macOS: `/opt/homebrew/bin:/opt/homebrew/sbin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin` |
| `HOME`, `TMPDIR`, `PWD` | The sample's `home`, `tmp` and `workspace` folders. The caller cannot change these |
| `USER`, `LOGNAME` | `user` |
| `SHELL` | The shell's path |
| `LANG` | Linux: `C.UTF-8`. macOS: `en_US.UTF-8` |
| `TERM`, `TZ` | `dumb`, `UTC` |
| The caller's `RunOptions::env` | Added, or replacing one of the above |

## What is enforced

| Rule | Linux | macOS | Windows |
| --- | --- | --- | --- |
| Mechanism | Landlock, seccomp, and a supervisor thread in Stellarator | Seatbelt, through `/usr/bin/sandbox-exec` | none |
| Runs commands | yes, Linux 6.2 or later on x86-64 and arm64 | yes | no: refused with the reason |
| Writes only in the sample's folder | Landlock | Seatbelt | |
| Mode, owner and dates change only in the sample's folder | supervisor: Landlock does not cover `chmod`, `chown` and `utimes` | Seatbelt | |
| Reads only the sample's folder and the system's programs, libraries and a list of settings files | Landlock | Seatbelt | |
| Not readable: the user's home, other users' homes, mounted volumes, Stellarator's data folder, other samples | yes | yes | |
| No network unless the caller sets `network: true` | seccomp refuses every socket; Landlock also refuses TCP (Linux 6.7) | Seatbelt | |
| With the network on: IPv4 and IPv6 only | seccomp | Seatbelt | |
| No Unix sockets (D-Bus, Docker, SSH agent, the system log), network on or off | seccomp; socket pairs of the two connected kinds (stream, seqpacket) work, datagram pairs are refused | Seatbelt; socket pairs work. One exception with the network on: the system resolver's socket ([What is not enforced](#what-is-not-enforced)) | |
| With the network off: the network interfaces' names, addresses and hardware addresses are not readable | seccomp refuses the interface requests (`SIOCGIF*`, `SIOCETHTOOL`, the wireless ones) | | |
| Signals reach the command's own processes only | Landlock (Linux 6.12); the supervisor on older kernels | Seatbelt | |
| Another process's resource limits, priority and processors cannot be changed | supervisor: Landlock does not cover them | Seatbelt (priority). `proc_rlimit_control`, which can make the CPU monitor of any process of the user fatal and which Seatbelt does not check, is refused by number in the profile. macOS has no call for another process's processors | |
| "The command's own processes", for the two rows above | the caller's own session, or a session the command started that a process it was seen with (number and start time) is still in. A session's number alone is not enough: the kernel hands it out again once the session is empty | Seatbelt | |
| System V shared memory, semaphores and message queues | refused by seccomp | refused by number in the profile: Seatbelt's "refuse everything" does not cover them | |
| Named POSIX semaphores, which every program of the user shares by name and which outlive the command | Landlock: `/dev/shm` is not writable | Seatbelt: refused. On macOS they are shared by every user, from one table of 10,000 for the machine | |
| The user's names (login name, account name, full name) are not readable | `/etc/passwd`, `/etc/group` and the login records (`/run/utmp`) are not readable | the directory service is not reachable; `getlogin` (the login name, which the kernel keeps per session and `setsid` copies) is refused by number in the profile; the configuration daemon, whose store holds the name of the user at the console, is not reachable, with the network on too. **Not** the account name in the environments of the user's processes (`USER`, `LOGNAME`, `HOME=/Users/<name>`), which the kernel gives any command ([What is not enforced](#what-is-not-enforced)) | |
| Other processes' names, users and start times are not readable | `/proc` holds only machine-wide files, unless the caller sets `show_processes` | **no**: the kernel's record of any process is readable by its number ([What is not enforced](#what-is-not-enforced)). The lists of all processes and of a process group are refused, and `ps` is set-user-ID and refused | |
| No driver of the computer is reached | only `/dev/null`, `zero`, `full`, `random` and `urandom` open | Seatbelt: no IOKit client (Codex allows the power manager's, through which the computer can be put to sleep). Of the devices, the standard ones open, and `/dev/dtracehelper` and `/dev/autofs_nowait`, which system libraries open at start | |
| The environment is the fixed list | yes | yes | |
| Stellarator's environment, and other processes' environments and command lines, are not readable | yes: `/proc/<pid>/environ` is never readable; command lines only with `show_processes` | **no**: the kernel answers them for any process of the user, whatever the profile says ([What is not enforced](#what-is-not-enforced)) | |
| No gain of privileges (`sudo`, set-user-ID programs) | `no_new_privs` | Seatbelt refuses set-user-ID programs | |
| A timeout kills every process of the command | process group and every session the command started | process group, session, and every process under the command's profile, each with its process group ([After a command](#after-a-command)) | |
| Processes left when Stellarator dies are killed | the shell at once (`PR_SET_PDEATHSIG`), and the rest at once by the reaper, a helper process started with the first command (not in the AppImage); where there is no reaper or it was killed too, when the next Stellarator opens the base | when the next Stellarator opens the base | |
| Processor time per process | `RLIMIT_CPU` | `RLIMIT_CPU` | |
| Memory per process | `RLIMIT_DATA`: the allocation fails. Shared anonymous memory, memfd files and mappings that grow down like a stack, which it does not count, are refused, `/dev/zero` is read-only, and the stack's limit cannot be raised. Memory had another way (part of the stack moved with `mremap`) is checked twice a second: the command is stopped | checked twice a second: the command is stopped | |
| Number of processes per command | supervisor: starting one more fails. Starts it allowed that the kernel has not made yet count, and a new process stands for one start at most | checked twice a second: the command is stopped | |
| Number of threads per command, over all its processes | supervisor: starting one more fails | not counted | |
| File size | `RLIMIT_FSIZE`: the write fails with "File too large" | the same | |
| Open files per process | `RLIMIT_NOFILE` | the same | |
| Open files of all the command's processes together, at most a sixteenth of the computer's (`kern.maxfiles`), at least 1,024 | not needed: Linux bounds the open files of the whole computer far higher (`fs.file-max`) | checked twice a second with the processes: the command is stopped | |
| Size of the sample's folder, at any depth, also folders the user may not read, and files the command deleted but keeps open | checked twice a second, at most 2 s apart, and when the command ends: the command is stopped, or, when it ended first, the limit reported | the same | |
| Number of files, folders and symlinks in the sample's folder | the same | the same | |
| Settings files that name the network's computers or hold credentials are not readable | `/etc/hosts` and `/etc/resolv.conf` with the network off; `pip.conf`, `npmrc`, `krb5.conf` and ssh's settings never ([What is not enforced](#what-is-not-enforced)) | | |
| Output kept | capped per stream; the beginning and the end are kept | the same | |

## What is not enforced

These hold on every platform:

- **The folder's size and number of entries, and memory past what the kernel's limits count, are
  checked twice a second** (on macOS memory and the process count too), not held by the kernel. A
  command can pass a cap until the next check: half a second after the last, or, where walking the
  folder took more than 25 ms, twenty times as long as the walk, and never more than 2 s after the
  last check ended. 150,000 folders of mode `0` took 1.6 s to walk on the 4-core VM, so the checks
  were 3.6 s apart. Looking through the command's processes' open files (for files deleted and kept
  open, below) takes as long as the command has descriptors, so it is not part of that wait, and on
  Linux a check spends at most 0.2 s on it and the next goes on where it stopped. With 249
  processes holding 1,000 descriptors each (0.7 s to look through all), 30 MB written against a
  20 MB cap were stopped 1.2 s after the writes began (18.7 s when the next check waited twenty
  times as long as the whole check), and 30 MB in a file deleted and kept open 0.5 to 2.6 s after.
  On Linux the thread that checks also answers the supervisor's calls, in turns of at most 0.1 s,
  so a command that makes such calls without pause delays a check by 0.1 s at most.
- **Commands shorter than a check.** The folder is measured before each command and once more
  after it ends. A command that ended past a cap it grew past, before any check stopped it, has
  that cap in `Output::limit`, but what it wrote stays: a series of commands, each shorter than
  half a second, each adds what it can write in that time, and each reports the limit. A command
  that starts with the folder over a cap is stopped at its first check if it adds to the folder; one
  that deletes, or adds nothing, runs on. To tell growth apart, a walk counts entries up to twice
  the cap or the cap more than there were before the command, whichever is more (and at most 64
  times the cap, past which every check finds the folder over). There is no disk quota: what the
  samples running at once write together is bounded only by each sample's cap.
- **How the folder is measured.** The check walks the folder by descriptor, at any depth, and
  counts a file with several names once. A folder the user may not read (`chmod 0300`,
  `mkdir -m 0`) is given read access for the moment the check reads it, then its mode is put back
  (on Linux a command's `chmod` waits for the check). A folder that cannot be read even so (on
  macOS, one flagged immutable, or with an access list that refuses its listing) counts as over
  the cap. A command that moved folders out of the walk's way while it walks would hide what is
  in them, and it can tell when a check starts (the widened mode, or on Linux inotify), so: on
  Linux its `rename` and `link` wait while the check walks (the supervisor holds them: each costs
  a round trip to it, 20,000 renames took 0.70 s against 0.04 s outside the sandbox on the 4-core
  VM; one already under way in the kernel when a walk begins is not held); on macOS
  the command's processes are stopped (SIGSTOP) while the check walks, and continued after: none
  can move or change anything meanwhile. A process the command had stopped itself is left out and
  stays stopped. A process the scan for them misses (below, "Finding a
  command's processes is a scan") is not stopped; a program outside the sandbox that moved the
  data out of the walk's way at each check hid 80 MB from it in the test.
- **Files a command deleted but keeps open** still take disk space and no folder lists them. The
  check adds those its processes hold open (Linux: `/proc/<pid>/fd`; macOS: `proc_pidfdinfo`). It
  does not see a file held only by a memory map, a file passed through a Unix socket pair and not
  yet received, or, on Linux, the descriptors of a process that is not dumpable (it called
  `prctl(PR_SET_DUMPABLE, 0)`, or runs a program it may not read, of mode `0111`). On Linux a
  process whose first thread ended while others run (`/proc` shows it as a zombie with no open
  files) is looked at through one of its other threads, and a thread with a table of open files
  of its own (`clone` with `CLONE_THREAD` but not `CLONE_FILES`) is refused. Each such file is at
  most `file_bytes` long, but nothing bounds how many a command holds; their space is freed when
  the command's processes end, at the timeout at the latest. Each also uses one of the file
  system's inodes, and they do not count toward `max_entries`: at most `processes` times
  `open_files` (262,144 with the defaults) per command, until its processes end.
- **CPU time and memory are limits per process.** A command with 10 processes can use 10 times the
  memory limit. Only the timeout and the process and thread limits bound the whole command.
- **Limits are per command.** Commands that run at once add up: 8 commands may have 8 times
  `threads` threads, and the kernel counts each against the user's own limit (`ulimit -u`, about
  32,000 on a computer with 8 GB of memory, 4,096 on some distributions). The default `threads`
  is at most a sixteenth of that limit (at least 128): with `ulimit -u` 4,096 a command starts
  255 threads besides its first; before, it started 2,047, and two such commands took the user's
  whole limit. Sixteen commands at the default still take it all; the crate keeps no total
  over the commands that run at once. It has no cap on commands at once either; runs in the REPL
  format have one: 2 per processor (at least 4) per run, and 4 per processor (at least 8,
  `STELLARATOR_MAX_COMMANDS`) in the whole Stellarator ([tools.md](tools.md#shell-commands-)).
- **A command sees the computer's host name**, the user's number (not name; on macOS the account
  name too, in other processes' environments, below), the kernel version,
  the hardware and the time zone the computer is set to (`uname -a`, `hostname`, `id`,
  `readlink /etc/localtime`). On many Macs the host name holds the owner's first name. Output
  goes into training data, so a run that exports it should replace the host name.
  Runs in the REPL format do: the host name, the user's login name and full name, and on macOS
  the computer name and local host name are replaced (`localhost`, `user`, `User`) in what a
  command prints, before a script reads it ([tools.md](tools.md#what-stays-out-of-the-data)).
- **With `network: true` there is no filter on where a command connects.** It reaches every
  address the computer reaches: loopback, and so every service of the computer that listens there
  (in server mode Stellarator's own API, which has no sign-in); the local network; link-local and
  cloud metadata addresses (`169.254.169.254`, `fd00:ec2::254`); and the internet. Runs in the
  REPL format need a second opt-in for it in server mode, `STELLARATOR_ALLOW_SHELL_NETWORK=1`
  ([tools.md](tools.md#what-a-command-with-the-network-reaches)).
- **Disk and processor use below the limits** is not throttled: a command can keep every core busy
  until its timeout.
- **Stellarator itself can die** (killed, out of memory, a panic in a release build, a forced
  quit) without killing what a command started. On Linux the reaper kills what is left at once.
  On macOS, in the AppImage, and on Linux where the reaper was killed too, what is left runs until the next
  Stellarator opens the same base, or the computer restarts: see
  [If Stellarator dies](#if-stellarator-dies). With `network: true` it keeps its network access
  meanwhile.

Linux:

- **A command can see whether a path outside the workspace exists, and its size and dates**
  (`stat`). Landlock does not cover it. It cannot list a folder or read a file there.
- **With `show_processes: true`** a command reads the names and command lines of every process on
  the computer, as `ps` shows them, and all of `/proc`: also this boot's identifier and the
  network interfaces' names (`/proc/sys`). It can read the cgroup Stellarator runs in, under
  `/sys/fs/cgroup`, where Java finds its limits; that is all of `/sys/fs/cgroup` where Stellarator
  runs in the root cgroup (a container with its own cgroup namespace, or no systemd). Their
  environment, memory and open files stay unreadable.
- **With `network: true`** a command reads the network interfaces' names, addresses and hardware
  addresses, through the routing socket (`ip addr`) as through the interface requests.
- **A process in a session whose known processes have all ended.** A process counts as the
  command's when the supervisor can prove it (the table above). Where a command starts a session,
  its first process starts another and ends before Stellarator sees the second (`setsid sh -c
  'job & exit'`), `kill` (before Linux 6.12), `prlimit`, `renice`, `taskset` and `chrt` on that
  process from another of the command's sessions are refused with "Operation not permitted". It is
  still killed when the command ends: it runs under a sandbox, and no other command of this
  Stellarator recorded the session.
- **A check and the call it allows are two steps.** The kernel runs `kill`, `prlimit` and the
  others after the supervisor's answer. If the process named ends in between and the kernel gives
  its number to another process, the call reaches that one; the kernel hands a number out again
  only after every other free number (`kernel.pid_max`, 32,768 or 4,194,304), so this takes a
  command that starts that many processes in that moment.
- **The process count is exact, or counts a start twice.** A start the supervisor allowed counts
  until its new process is in `/proc`, or until the thread that asked is known past it (it made
  another call that the supervisor answers, is in another system call, or is gone; looking at
  another process's system call needs the access `ptrace_scope` 1 gives to descendants, so an
  orphan's thread is known past it only by its next call). A new process stands for one start at
  most. While two starts of one process are on their way, a new process of it stands for neither
  until one of them is known done, so meanwhile a start can count twice and a start that would
  fit under the limit can be refused. Refused, so that a new process is always a child of the one
  that asked: `clone` with `CLONE_PARENT`, and `prctl(PR_SET_CHILD_SUBREAPER)` (`tini` and
  `dumb-init` use it), which makes a process the parent of its descendants' orphans. 200 threads
  of one process that each start a process with the bare `clone` call at the same moment, against
  a limit of 40, started 39 in each of 29 runs; 81 to 125 with the first round's matching, which
  let one new process stand for several starts.
- **Threads cost a round trip.** Each new thread waits for the supervisor's answer: about 30 µs
  more per thread on the 4-core VM (38 µs to 70 µs to start and join one).
- **A thread's stack counts toward its process's memory limit** (`RLIMIT_DATA`): 8 MiB a thread
  by default (`ulimit -s`; some systems give 16 MiB), so with the default 4 GiB one process can
  start about 500 threads (509 measured; 255 with 16 MiB stacks) before `threads` is reached.
  Programs that set a smaller stack size start more. The first thread's stack does not count: its
  limit is Stellarator's own (8 MiB where Stellarator has none, at most `memory_bytes`), and a
  command cannot raise it (`ulimit -s unlimited` fails).
- **Memory past the limit is found twice a second.** A process can move part of its stack's
  mapping elsewhere and grow it there (`mremap`), which neither `RLIMIT_DATA` nor the stack's
  limit counts, and which seccomp cannot tell from other moves. The check stops the command when
  a process's resident anonymous memory is over `memory_bytes` and its stack limit: a process that
  filled 512 MiB that way under a limit of 128 MiB was stopped at the first check (before, it kept
  them).
- **With `network: true` a command reads `/etc/hosts` and `/etc/resolv.conf`**, which name lookups
  need: they can name the network's other computers and this computer's full name, and the
  network's search domain. With the network off neither is readable. `/etc/pip.conf` and
  `/etc/npmrc` (which can hold registry tokens), `/etc/krb5.conf` and ssh's settings are not
  readable either way; `read_paths` adds them for a caller who wants them.
- **The reaper** is a second process of Stellarator's own program, `stellarator-shell-reaper` in
  `ps`, started with the first command in its own session. It holds only a socket to Stellarator,
  waits for Stellarator to end, then sweeps the bases its commands ran in and exits. A process of
  a program that links this crate checks, before its `main`, whether it was started as the reaper.
  The AppImage does not start it: its program is on the AppImage's mount, which goes away when
  Stellarator ends, so the reaper could not load the code it sweeps with. There the next
  Stellarator that opens the base sweeps it.
- **`kernel.yama.ptrace_scope`.** The supervisor reads the path that a `chmod` names from the
  caller's memory, which this setting can forbid. With 2 or 3, `chmod`, `chown` and `touch -d` by
  path fail inside the workspace too. With 1 (Ubuntu's default) they fail only for a process whose
  parent has exited, such as the job in `( job & )`: Stellarator may then read its descendants'
  memory only, and an orphan is no longer one.
- **The seccomp filter is a denylist** over the kernel's system calls. A kernel bug in a call that
  stays allowed is not covered.

macOS:

- **`sandbox-exec` is deprecated by Apple.** It works on macOS 26 and is what Claude Code's and
  Codex CLI's sandboxes use. If a release removes it, `support()` reports no sandbox and commands
  are refused; there is no replacement that confines a child process without an entitlement from
  Apple.
- **Finding a command's processes uses `sandbox_check`**, a function of the system's sandbox
  library that is not in Apple's public headers (Chromium and WebKit call it too). `support()`
  tries it on the machine first. Where it does not answer as expected, `setsid` is refused inside
  the sandbox instead, and a process that `posix_spawn` starts in a new session outlives its
  command; `support()` then reports `process_tree_killed: false`. Such a process keeps its
  profile, whose rules name the sample's folder by its path, so it reaches the folder of the next
  sample given the same slot.
- **Finding a command's processes is a scan**, and macOS reports nothing when the last one ends.
  A list of processes is not taken in one moment: a process can end between the list and its
  check, after starting the next, which is then not in the list. So each scan looks at the newest
  processes and at the numbers the kernel gives the next processes it makes (one more each time),
  then at every process of the user, then at the newest again; each process found is killed at
  once, together with its process group (which also reaches a process the scan has not seen). A
  command counts as ended, `all_processes_ended: true`, after three scans in a row, 2 ms apart,
  find none of its processes; `false` when processes are still found after 2 seconds. A chain of
  processes that each start the next and end could be missed by those three scans: the run then
  says `true` wrongly. Such a process keeps its profile, which names the sample's folder by its
  path, so the folder is looked at once more, twice, before another sample gets it: when the
  workspace is closed or dropped, and when `Workspaces::create` takes the slot again. Each time
  Stellarator scans for processes under the folder's profile until none has been seen for 100 ms
  (some 40 scans), killing those it finds; when processes are still found after 2 seconds, the
  slot is not given out (`create` takes the next free one) until a later look finds none. The
  next sample of the slot is reached only by a chain that every scan of the three looks missed.
  How likely a miss is was measured on `macos-26-intel` (December 2026): a C program that forks
  the next process and ends, 550 to 2,300 processes a second, with and without a session of its
  own each, and with twice as many busy processes as processors beside it, was seen by every one
  of about 4,500 scans (two runs), also by the scan used before, which only goes through the
  list of all processes. The look at the newest processes and the 100 ms at a slot's release are
  a margin for a busier computer; no chain that escaped was seen.
- **The kernel's process limit is a ceiling the commands share.** `RLIMIT_NPROC` counts every
  process of the user, so it cannot be a command's limit; it bounds what the commands start in
  the half second between two counts. Each command's is the number of the user's own processes
  when it starts, plus 4 times `processes` (at least 1,024), and at most seven eighths of the
  user's own limit (`ulimit -u`, and `kern.maxprocperuid`): the commands that run at once share
  the room above the user's own processes, and the user's other programs, and Stellarator's own
  starts of `sandbox-exec`, keep the last eighth. "Own" leaves out every process under the
  profile of a command of any Stellarator, so the commands running when the next one starts do
  not give it more room; and the count is taken for each command, so the room follows the
  programs the user starts and ends. Where the user already runs more processes than the
  ceiling, a command cannot start one. Where the profile's mark cannot be read (`support()`
  reports `process_tree_killed: false`), the count is the one taken when the first command
  started.
- **One command can use up the files the whole computer may have open, for a moment.** macOS
  bounds the files open on the whole computer (`sysctl kern.maxfiles`; fewer than 250,000 on the
  CI runner), and no kernel limit covers a group of processes: the default limits let one
  command's processes open 256 × 1,024 = 262,144. Every program of every user then fails to open
  files: on the CI runner, 249 processes holding 1,000 descriptors each made other samples'
  commands, and a program outside the sandbox, fail (December 2026). So the check that counts the
  command's processes also counts their open files, and stops the command past a sixteenth of
  `kern.maxfiles` (15,360 where it is 245,760): what is left is the time until that check, half a
  second, or 2 s at most for a large folder. Commands that run at once each have that sixteenth.
  Lower `processes` or `open_files` to bound it further. 1,024 files per process stays the default
  because the linker opens every library it links, and `rustc` raises its own limit for it.
- **With `network: true` the system resolver's Unix socket is open**
  (`/private/var/run/mDNSResponder`). Besides name lookups it serves the rest of DNS-SD: a command
  can browse and register Bonjour services on the local network. Most of that is also possible by
  multicast once the network is on. Browsing shows the services this Mac advertises, named after
  the computer (`dns-sd -B _ssh._tcp` with Remote Login on gives the computer's name), so the
  computer's name is readable this way. The socket cannot be closed without losing name lookups:
  without it, on macOS 26.6, curl, Python, Node, git and Perl failed to resolve any name; only
  `host` and `dig`, which ask the DNS server themselves, still did (December 2026, `macos-26-intel`;
  the lookup service `com.apple.dnssd.service`, which stays allowed, did not answer them). Runs in
  the REPL format replace the computer's name in output.
- **A command reads the command line and environment of every process of the user**,
  Stellarator's own included, **and the record of every process on the computer.** `sysctl` with
  `KERN_PROCARGS2` gives a process's program, arguments and environment as they were when it
  started: the tokens in Stellarator's environment (`HF_TOKEN`), and those a user exported in a
  terminal, in the environment of every program started there. `KERN_PROC_PID` gives any process's
  name (16 characters), user, parent, process group and start time, and a loop over the numbers
  finds them all: the apps the user runs, by name. macOS 26 answers both under every profile
  tried: `(deny sysctl*)`, `(deny process-info*)`, and refusals of `kern.proc` by name, by prefix
  and by regular expression refused other settings and left these two answered, with nothing in
  the system log. The profile's rule for `kern.proc.pid.` changes nothing either way and is kept,
  for a release that would honor it, where a program's questions about itself would otherwise
  fail. The kernel itself refuses `KERN_PROCARGS2` for another user's process, so what would
  close it is a user account of its own for commands (the second mechanism under
  [Windows](#windows)), which needs an installation step. Until then, on
  macOS: start Stellarator without tokens in its environment (enter the Hugging Face token in the
  settings), and know that the command lines and environments of the user's other programs are
  readable. Refused: the list of all processes (`kern.proc.all`), the list of a process group
  (`kern.proc.pgrp`, which Codex allows), and `ps`. `show_processes` changes nothing on macOS.
- **`getlogin` and `proc_rlimit_control` are refused by number**, as System V is: Seatbelt's
  "refuse everything" does not cover them. On a macOS that does not accept one of these rules,
  `support()` says so in its notes; without the `getlogin` rule a command reads the user's login
  name (`logname`), and a run that exports output should replace it as it does the host name.
- **`/private/var/db/eligibilityd/eligibility.plist` is readable**: system frameworks read it at
  start. It can hold the country or region the Mac's features are offered in.
- **POSIX shared memory named `/__KMP_REGISTERED_LIB_<number>` can be made, read and deleted.**
  OpenMP runtimes (libomp, which PyTorch ships) register themselves under that name, and older
  ones stop with "OMP: Error #179" when they cannot. Such an object is shared by every program on
  the computer and stays until it is deleted or the computer restarts: a command can leave them
  behind, without a limit on their number, see whether another sample made one, or delete one.
- **Access lists.** A command can give the entries of its folder an access list that refuses
  everyone, the user included, their deletion or the listing of a folder (`chmod +a`). Deleting
  the folder takes such lists off first. A folder whose list refuses its listing cannot be
  measured, so it counts as over the size cap, and the command is stopped at the next check.

## Limits and defaults

All are fields of `RunOptions`, `Limits`, `WorkspaceOptions` and `FileLimits`, set per command or
per workspace. `None` turns a limit off.

| Limit | Default | Field |
| --- | --- | --- |
| Timeout | 60 s | `RunOptions::timeout` |
| Network | off | `RunOptions::network` |
| Output kept, per stream | 128 KiB (the first and the last 64 KiB) | `RunOptions::max_output_bytes` |
| Processor time per process | 240 s, then SIGXCPU | `Limits::cpu_seconds` |
| Memory per process | 4 GiB | `Limits::memory_bytes` |
| Processes per command | 256 | `Limits::processes` |
| Threads per command, over all its processes | 2,048, or 64 per processor where that is more; at most a sixteenth of `ulimit -u` (at least 128) | `Limits::threads` |
| Stack per process (Linux) | Stellarator's own limit (8 MiB where it has none), at most `memory_bytes`; cannot be raised | with `Limits::memory_bytes` |
| File size | 256 MiB | `Limits::file_bytes` |
| Open files per process | 1024 | `Limits::open_files` |
| Size of the sample's folder | 1 GiB | `WorkspaceOptions::max_bytes` |
| Files, folders and symlinks in the sample's folder | 200,000 | `WorkspaceOptions::max_entries` |
| File helper: read | 1 MiB | `FileLimits::max_read_bytes` |
| File helper: write | 1 MiB | `FileLimits::max_write_bytes` |
| File helper: list | 2,000 entries | `FileLimits::max_list_entries` |
| More readable folders | none | `RunOptions::read_paths` |
| Core files | never written | fixed |

## Cost

`Workspace::run` is async (Tokio, with I/O and time enabled); the file helpers are blocking calls
that take microseconds on small files.

| | Linux | macOS |
| --- | --- | --- |
| One `true`, start to result (median of 20, debug build) | 1.4 ms on GitHub's `ubuntu-latest` (November 2026); 3.3 ms on a 4-core VM, where it was 2.6 ms before the folder was also walked before and after each command (December 2026) | 30 to 80 ms on `macos-26-intel` (the medians of CI runs: 30, 41, 45 and 59 ms in November 2026; 51 to 78 ms in December), most of it `sandbox-exec` reading the profile |
| Held per running command | one thread (256 KiB stack), three descriptors. For the whole process: one thread that starts every command, and the reaper, a process that sleeps | one thread, two descriptors |
| While it runs | the supervisor answers `chmod`, `rename`, `link`, `setsid`, and process and thread starts: one round trip between two threads each (about 30 µs on the 4-core VM). Every half second: a walk of the folder, and passes over `/proc` for the command's open files and memory | every half second: a walk of the folder, while the command's processes are stopped (two more passes over the process list), and one pass over the process list and each process's open files |
| When it ends | the kernel reports the last process gone; a walk of the folder | three passes over the process list that find none of its processes, 2 ms apart. When a workspace is created or deleted: passes for its folder's processes until none has been seen for 100 ms |
| Commands at once | no cap in the crate. 24 workspaces with 5 commands each, in parallel: 0.22 s in all on the 4-core VM | no cap; the same test passes |

## Linux

Three parts are put on the child process between `fork` and `exec`, so nothing needs to be
installed. Every command is forked from one thread that lives as long as Stellarator: the shell's
parent-death signal follows the thread that forked it, and a runtime's worker thread can end
before the runtime does (`block_in_place` hands its place to a new thread). The first command
also starts the reaper ([If Stellarator dies](#if-stellarator-dies)).

| Part | What it does |
| --- | --- |
| Landlock | An allowlist of what a command may open. Read and run: `/usr`, `/bin`, `/sbin`, `/lib*`, and `/nix/store` or `/gnu/store` where they exist. Read: a list of files in `/etc` (the loader's, the time zone, settings of git, Python and others; `hosts` and `resolv.conf` with the network on only; not `pip.conf`, `npmrc`, `krb5.conf` or ssh's), the certificate stores and TLS settings (`/etc/ssl/certs`, `/etc/ssl/cert.pem`, `/etc/ssl/openssl.cnf`, `/etc/pki/tls/certs`, `/etc/pki/ca-trust`, `/etc/pki/java`, `/etc/ca-certificates`, `/etc/crypto-policies`; not `/etc/ssl/private` or anything else in `/etc/ssl` and `/etc/pki`), `/proc/cpuinfo`, `meminfo`, `stat`, `uptime`, `loadavg`, `version`, a list of 27 kernel settings in `/proc/sys` (`kernel/osrelease`, `vm/overcommit_memory`, `fs/nr_open`, `net/core/somaxconn` and others that C libraries and runtimes read; not `kernel/random/boot_id` or the network interfaces), the processors under `/sys`. Read and write: `/dev/null`, `full`, `random`, `urandom`. Read: `/dev/zero`. Everything: the sample's folder. |
| seccomp | Refuses sockets, datagram socket pairs, io_uring, ptrace, mounts, new namespaces, the kernel keyring, System V and POSIX message-queue calls, memfd, shared anonymous memory and mappings that grow down, `clone` with `CLONE_PARENT` or of a thread without `CLONE_FILES`, `PR_SET_CHILD_SUBREAPER`, extended attributes and 32-bit system calls; with the network off, the network interface requests. |
| Supervisor | A thread per command that answers the calls neither can decide alone (seccomp user notification): `chmod`, `chown` and `utimes` (done by the supervisor on a file it has checked is in the sample's folder), `setsid` (allowed, and the session recorded with its first process for the kill and noted in a file of the command's own, `<base>/.locks/<n>.sessions.<...>`), new processes and threads (counted), another process's limits and priority, signals before Linux 6.12 (allowed to the command's own processes), and `rename` and `link` (allowed, but not while it measures the folder). It answers for at most 0.1 s at a time, then checks the folder's size. |

**Requirements.** Linux 6.2 or later (Landlock ABI 3, the first that covers `truncate`), with
Landlock in the kernel's `lsm=` list, on x86-64 or arm64. The tests ran on x86-64 (Linux 6.18 and
7.0); the arm64 build compiles and has not been run.

| Distribution | Kernel | Sandbox |
| --- | --- | --- |
| Ubuntu 24.04 and later, Debian 13, Fedora 40 and later | 6.8 or later | yes |
| Ubuntu 22.04 with the HWE kernel | 6.5 or later | yes |
| Ubuntu 22.04 with the 5.15 kernel, Debian 12 | 5.15, 6.1 | no: commands are refused |
| Docker | the host's | as the host, with Docker's default settings ([docker.md](docker.md#the-shell-of-repl-runs)) |

`support()` runs one command through the sandbox the first time it is called and reports
unavailable, with the reason, if that fails: a container that blocks seccomp or Landlock shows up
there.

**What does not work inside.** These follow from the rules above. A model sees them as errors.

| What | Why | Result |
| --- | --- | --- |
| `ls /`, `ls /etc` | A Landlock rule on `/` would cover every folder | "Permission denied"; files on the list are readable by name |
| `whoami`, owner names in `ls -l` | `/etc/passwd` and `/etc/group` are not readable: they hold the user's name | `ls -l` shows numbers; `whoami` fails |
| `ps`, `top`, `/proc/self/...` | Only machine-wide files of `/proc` are readable, so that other programs' command lines are not | Empty or an error. `show_processes: true` allows all of `/proc`. Java prints a warning about `/proc/self/stat` without it |
| Python's `multiprocessing` locks, pools and queues | They are named semaphores in `/dev/shm`, which every program of the user shares | `PermissionError` |
| Local servers | No sockets with the network off; no Unix sockets ever | With `network: true`, TCP and UDP on `127.0.0.1` work |
| `socket.socketpair(type=socket.SOCK_DGRAM)` and other datagram pairs | A datagram socket can send to any socket's path | "Operation not permitted"; stream and seqpacket pairs work |
| `ifconfig`, `ip addr`, `hostname -I`, Python's `uuid.getnode()`, with the network off | No sockets, and the interface requests are refused on socket pairs too | "Operation not permitted" (`uuid.getnode()` returns a random number) |
| `mmap.mmap(-1, n)` in Python (shared by default), `os.memfd_create`, Java's ZGC, writing to `/dev/zero` | Shared memory is not counted by the memory limit | "Operation not permitted", "Function not implemented", "Permission denied". `mmap.mmap(-1, n, mmap.MAP_PRIVATE)` works |
| `mmap` with `MAP_GROWSDOWN`, `ulimit -s unlimited` | Stack memory is not counted by the memory limit | "Operation not permitted"; "cannot modify limit" |
| `tini`, `dumb-init` and other programs that call `prctl(PR_SET_CHILD_SUBREAPER)` | The process count | "Operation not permitted" |
| Name lookups with the network off (`getent hosts localhost`) | `/etc/hosts` is not readable then | Not found |
| The system's settings in `/etc/pip.conf`, `/etc/npmrc`, `/etc/krb5.conf`, `/etc/ssh/ssh_config` | Not readable: they can hold tokens and the organization's names | Not applied, or "Permission denied". `read_paths` makes them readable |
| A command line, or one environment value, of 128 KiB or more | The kernel starts no program with an argument that long (131,072 bytes; a quarter of the stack limit for all together) | Exit code 126 and bash's "Argument list too long", as for a program bash cannot start. Write the data to a file instead |
| More threads than `threads` in one command | The thread limit | Python: `RuntimeError: can't start new thread`; C: `pthread_create` returns `EAGAIN` |
| `docker`, `podman`, `unshare`, `strace`, `gdb` | Namespaces and ptrace are refused | "Operation not permitted" |
| `setfattr`, `setfacl`, `cp --preserve=xattr` | Extended attributes are refused | "Operation not supported"; `cp -a` and `tar` continue |
| 32-bit programs | The filter is written for the 64-bit call table | Killed at start |
| Tools installed in the home folder (nvm, pyenv, rustup, conda) | The home folder is not readable | Not found. `read_paths` makes a folder readable, and `env` can add it to `PATH` |

**Running as root.** A command then keeps no capability (the bounding set is emptied), and
`chown` in the workspace may only keep a file's owner. It still owns root's files, so the read
list holds only files that may be public: the certificate stores, not the folders with private
keys beside them. The Docker image runs as a normal user. Stellarator run as root without
`CAP_DAC_OVERRIDE` and `CAP_DAC_READ_SEARCH` (`docker run --user 0 --cap-drop ALL`, a service with
an empty capability set) measures and deletes folders without permissions as any user does, by
giving them access as their owner for the moment it is in them; the capabilities are asked, not
the user's number.

## macOS

`sandbox-exec -p <profile>` starts the shell under a Seatbelt profile made per command
(`crates/shell/src/macos/profile.sbpl`, adapted from Codex CLI's, see `crates/shell/NOTICE.md`).
The profile refuses everything and then allows: starting programs, signals to the command's own
processes, a list of machine facts, reading the system's programs and libraries, Homebrew
(`/opt/homebrew`, `/usr/local`, without their `var` and `etc`), the developer tools that
`xcode-select` points at, a list of files in `/private/etc`, and everything in the sample's folder.

**What does not work inside.**

| What | Why | Result |
| --- | --- | --- |
| `ps`, `top`, `sudo` | Seatbelt refuses set-user-ID programs | "Operation not permitted" |
| `whoami`, owner names in `ls -l` | The directory service is not reachable: it holds the user's name | `ls -l` shows the user's number |
| Local servers | No sockets with the network off; no Unix sockets, except with the network on the resolver's | With `network: true`, TCP and UDP on `127.0.0.1` work |
| Python's `multiprocessing` locks, pools and queues | They are named POSIX semaphores, which every program of every user shares and which outlive the command | `PermissionError`, as on Linux |
| `logname`, Python's `os.getlogin()` | The login name | "Operation not permitted". `USER` and `LOGNAME` are `user` |
| A proxy set in System Settings | The configuration daemon, which holds it, is not reachable | Not used. Set `https_proxy` and `http_proxy` in `RunOptions::env` |
| `pmset sleepnow` and other IOKit clients | No IOKit client is allowed | An error |
| Tools installed in the home folder | The home folder is not readable | Not found. `read_paths` makes a folder readable |
| A Java from `/usr/bin/java` that lives in the home folder | The same | "Unable to locate a Java Runtime" |

## Windows

Commands do not run on Windows: `support()` reports no sandbox and `Workspace::run` returns
`Error::Unsupported`. The workspaces and the file helpers work.

No mechanism was found that gives the same rules without an installation step by an administrator
or a recent Windows build, and a shell is not part of Windows.

| Mechanism | Writes confined | Reads confined | Network blocked | Needs |
| --- | --- | --- | --- | --- |
| Restricted token (`CreateRestrictedToken` with `WRITE_RESTRICTED`) and a job object | yes, by access lists on the allowed folders | no: a write-restricted token reads what the user reads | no | nothing. Codex CLI's unelevated mode is this; it points proxy variables at a closed port instead of blocking the network |
| A separate local account for commands, with firewall filters on that account | yes | yes | yes | one installation with administrator rights. Codex CLI's elevated mode and Anthropic's sandbox-runtime (`srt-win`) are this |
| AppContainer | yes | yes, by default | by capability | a shell that starts in an AppContainer; not tried. sandbox-runtime does not use MXC's AppContainer tiers and calls their network enforcement cooperative |
| Microsoft MXC, BaseContainer tier | yes | yes | yes | a Windows build that has it (sandbox-runtime measured Windows 11 25H2, build 26200); Microsoft's `mxc-sdk`. Both Codex CLI and sandbox-runtime offer it as an option |

A job object gives the limits on every row: processor time, memory, the number of processes, and
the kill of the whole tree. It has no limit on file size or open files.

What a Windows sandbox to the standard of the other two would take:

1. MXC's BaseContainer where the Windows build has it, and commands refused elsewhere; or the
   separate account with firewall filters, which needs an installer step with administrator
   rights and its removal on uninstall.
2. A shell. Git for Windows' bash is the likely one; sandbox-runtime documents that programs using
   Windows' own TLS (`curl.exe`, cargo) fail under its token. PowerShell would make the commands
   in the training data differ from the other platforms'.
3. The same tests as on Linux and macOS, on the Windows runner.

## After a command

`Workspace::run` returns when every process of the command is gone: what it left in the background
is killed with it, also after a normal exit. A process cannot be left running for a later command
of the same sample.

| Platform | How the processes are found | `Output::all_processes_ended` is `false` when |
| --- | --- | --- |
| Linux | The shell's process group, then every process in a session the command started. The kernel reports when the last process under the command's filter is gone | a process could not be killed within about 2 seconds |
| macOS | The shell's process group, then every process in the shell's session or under the command's profile. Each command's profile allows one name of its own, and the sandbox library says which processes run under a profile that allows it. Each scan also looks at the newest processes and the numbers the next ones get. Each process found is killed at once with its process group; the command counts as ended after three scans in a row find none | processes were still found after 2 seconds. A chain of processes that each start the next and end, missed by the three scans, makes it `true` wrongly; its slot is looked at again before another sample gets it ([What is not enforced](#what-is-not-enforced)) |

Dropping the future that `run` returns (a cancelled sample) kills the command the same way.

### If Stellarator dies

Every kill above is done by Stellarator. When it dies without running its destructors, the
command's processes are not in a cgroup or a PID namespace that the kernel would end with it.

| | Linux | macOS |
| --- | --- | --- |
| At once | The shell (the command's first process) gets SIGKILL: `PR_SET_PDEATHSIG`, set before it starts. The reaper, which the first command started (this program again, in a session of its own, holding only a socket to Stellarator), sees Stellarator end and opens each base its commands ran in as the next Stellarator would (the last row): the processes left are killed and the folders deleted. | Nothing: macOS has no such signal. |
| Meanwhile (Linux: in the AppImage, or where the reaper was killed too) | The remaining processes cannot start sessions, nor processes while `processes` is set (the default): those calls go to a supervisor that is gone, and fail. Landlock still confines them to the old folder; its rules hold that folder itself, not its path, so a new folder of the same slot is out of their reach. | The remaining processes keep their profile. Its rules name the folder by its path, so they would reach a new folder of the same slot: the slot is not given to a sample while one is found (the row below). |
| When the next Stellarator opens the same base (`Workspaces::open`), or takes the slot (`create`), before it deletes the folder | It kills every sandboxed process of the user (`no_new_privs` and a seccomp filter) that is in a session noted in one of the slot's `.sessions` files during this boot, or works in the folder, or holds a file under it open | It kills every process whose profile carries the folder's mark, with its process group, until none has been seen for 100 ms: each command's profile allows a Mach service name made from the folder's path, the same in every Stellarator process. When processes are still found after 2 seconds, the slot is skipped and the next free one taken. Where the mark cannot be read (`support()` reports `process_tree_killed: false`), none is found. |

A session in the files is taken as the command's while its first process is still the one noted
(same start time) or is gone: a session's number is not given to a new process while any process
is in the session. Each command has a file of its own (the commands of a sample can run at once),
a session that ended is taken out of it at the next check (half a second), so that its number,
once given to another program's session, is not taken for the command's, and the file is deleted
when the command ends with all its processes gone: the files hold the sessions of the commands
that were running when Stellarator died. A session that ended in the half second before
Stellarator died, whose number another command (of another Stellarator) took at once, could still
be taken for the dead command's, and that command's process in it killed. On Linux a process
the sweep misses or cannot kill does not keep the slot from being used again: Landlock holds the
folder it was given, not its path, so it cannot reach the new folder. Where the reaper is gone
(killed with Stellarator), until the next Stellarator opens the base nothing ends the remaining
processes.
`Workspace::close` and dropping a workspace do the same before they delete its folder, for a
process the end of a command could not kill.

## File helpers

`Workspace::read`, `write`, `edit` and `list` run in Stellarator's own process, not in the sandbox,
while a command of the same sample may be running. A command can plant a symlink to any path, so no
path is checked first and opened afterwards: every path is resolved beneath the open workspace
folder by `cap-std` (`openat2` with `RESOLVE_BENEATH` on Linux, one component at a time elsewhere).

| Path | Result |
| --- | --- |
| Relative, or absolute inside the workspace | used |
| `..` that leaves the workspace, an absolute path elsewhere | `Error::OutsideWorkspace` |
| A symlink that leads outside, at any component | `Error::OutsideWorkspace` |
| A symlink that stays inside | followed. One with an absolute target is refused, also when the target is inside |
| A named pipe or a folder where a file is expected | `Error::WrongKind`; the helper does not wait on a pipe |

`edit` replaces one exact string: `Error::NoMatch` when it is not in the file,
`Error::MultipleMatches` with the count when it is there more than once. `write` and `edit` refuse
to grow the folder past its caps: `Error::WorkspaceFull` for its size, `Error::TooManyEntries` for
its number of entries.

**Deleting a folder.** A command can leave its folder in any shape: folders without permissions,
20,000 folders deep, paths longer than the system's 4,096 bytes, and on macOS files flagged
immutable and access lists that refuse deletion to everyone; a process left by a dead Stellarator
could even swap a folder for a symlink while the folder is deleted. The delete walks by
descriptor, with two descriptors open and nothing on the stack per level: each folder is opened
beneath the one above without following a symlink, its mode (and on macOS its flags and access
list) is changed through a handle on the folder itself or by name beneath it, and going up checks
that `..` is the folder it came from. A symlink is deleted, never followed. On macOS, which writes
down the whole path of each folder it changes or deletes, so that each takes longer the deeper it
is, the delete moves what is more than 32 folders deep up into the sample's folder (a third
descriptor) and deletes it from there, so that no folder is changed deeper than that. Deleted in
place, 2,000 levels took 14 s, each level longer than the one above it, and a command can build
200,000 levels cheaply, from the bottom up.

## Proof

`crates/shell/tests/sandbox.rs` runs commands inside the sandbox that try to break each rule, and
checks from outside that nothing changed. On Linux each test also runs as a kernel with Landlock
ABI 3 would enforce it (signals by the supervisor, the network by seccomp alone).

| Rule | Test | What it tries |
| --- | --- | --- |
| Reads | `a_command_cannot_read_outside_its_workspace` | `cat`, `cp`, `ls`, a symlink, a hard link, `cd`, a `..` path to a secret in the temporary folder and in the real home; the home, `/home` or `/Users`, `/mnt`, `/Volumes`, the base folder, another sample. Linux: the private keys in `/etc/ssl/private` and `/etc/pki` (readable to a command run as root before), the cgroup tree's process numbers, the boot's identifier, the network interfaces' names in `/proc/sys`; and that the certificate store, the kernel settings on the list and Python's `ssl.create_default_context()` still work. macOS: the machine-wide preferences file, which holds the time zone's city |
| Writes | `a_command_cannot_write_outside_its_workspace` | 23 ways to change a file outside: write, append, truncate, remove, rename, link, create beside it, `chmod`, `touch`, `utime` |
| Modes and dates inside | `modes_and_dates_work_inside_the_workspace` | `chmod`, `touch -t`, `cp -p`, `tar` and `utime` give the same results as without a sandbox |
| Network | `the_network_is_off_unless_the_caller_turns_it_on` | TCP and UDP to a listener the test holds on `127.0.0.1`, and a Unix socket, with the option off and on. Linux: a datagram sent to a datagram socket outside through socket pairs of each kind (`SOCK_DGRAM`, `SOCK_RAW`, `SOCK_SEQPACKET`, `SOCK_STREAM`). macOS: the resolver's socket, open with the network on only |
| Network interfaces | `the_network_interfaces_are_hidden_with_the_network_off` | `SIOCGIFNAME`, `SIOCGIFINDEX`, `SIOCGIFHWADDR`, `SIOCGIFADDR` and `SIOCGIFCONF` on a socket pair, network off and on |
| Environment | `the_environment_is_a_fixed_list` | `HF_TOKEN` and another variable set in the test process; on Linux also `/proc/<pid>/environ` of the test process |
| Timeout and tree | `a_timeout_kills_the_whole_process_tree` | a background job, an orphan, a process that calls `setsid`, one that `posix_spawn` starts in a new session, one under `nohup`; also a background job after a normal exit, and a dropped run |
| Processes | `processes_cannot_be_spawned_without_end`, `the_process_limit_holds_for_processes_started_at_once` | a loop that starts 2,000 processes with a limit of 40; 12 commands with 31 processes each at once; 30 processes that start 10 each at the same moment with a limit of 40; on Linux 200 threads of one process that start a process each with the bare `clone` call at the same moment, limit 40: at most 39 more. Unit tests: starts the supervisor allowed and the kernel has not made yet count; a new process stands for one start only; `CLONE_PARENT`, threads without `CLONE_FILES` and `PR_SET_CHILD_SUBREAPER` are refused |
| Threads | `threads_are_limited_per_command` | 300 Python threads with a limit of 100, while another command starts 20 processes; 500 threads under the default |
| Output | `output_is_capped` | 3 MB with a cap of 10,000 bytes; `yes` until the timeout |
| Limits | `processor_time_is_limited`, `memory_is_limited`, `file_size_and_open_files_are_limited`, `the_workspace_cannot_grow_past_its_cap`, `the_commands_open_files_are_counted_together` (macOS) | a busy loop, a 700 MB allocation, a 5 MB file with a 1 MiB limit, 200 open files with a limit of 64, a file that grows 10 MB a second; on macOS, processes holding half the open-files ceiling together run to their end, and processes holding 2,000 more than it are stopped |
| Memory the limit does not count | `memory_the_limit_does_not_count_is_refused` | 300 MiB with a limit of 128 MiB as a shared anonymous mapping, a memfd, a shared mapping of `/dev/zero` and a mapping that grows down; `ulimit -s unlimited`; 512 MiB in a page of the stack moved with `mremap` and grown: stopped for memory; a private mapping still works; Python, Node and Java still start |
| The size check under load | `the_workspace_cap_holds_while_the_supervisor_is_busy` | 200 threads that call `fchmod` without pause, then 30 MB with a cap of 20 MB: stopped within 4 s (1.6 s here; 11 to 25 s before the supervisor's turns had a deadline) |
| Hidden size | `hidden_data_counts_toward_the_cap` | 50 MB with a cap of 20 MB: in a folder of mode `0300`, in two nested folders made with `mkdir -m 300`, 130 folders down, and in files deleted and kept open; an empty folder of mode `0` is not over and keeps its mode |
| Entries | `the_number_of_entries_is_capped` | empty files and symlinks without end with a cap of 20,000; then 45,000 more made from outside, past twice the cap: a command that adds nothing runs on, one that deletes is not stopped, and the file helper's error says "more than 40000"; a command that adds 20 entries past the cap and ends before the first check reports the limit |
| Moves during the check | `moving_folders_during_the_check_hides_nothing` (Linux), `data_moved_out_of_the_checks_way_still_counts` (macOS) | a program that watches for the check (inotify on Linux, a kqueue on macOS) and moves the folder it writes into out of the walk's way at every check: stopped for the cap. Without the hold (Linux) it wrote 15 MB under a 5 MB cap and finished |
| The cost of a check | `a_costly_check_does_not_put_off_the_next` (Linux) | 249 processes holding 1,000 descriptors each, then 30 MB against a 20 MB cap: stopped within 4 s of the first write (1.2 s here; 18.7 s when the next check waited twenty times as long as the whole check); also 30 MB in a file deleted and kept open: stopped within 10 s (0.5 to 2.6 s here) |
| Root without its capabilities | `root_without_its_capabilities_measures_and_deletes` (Linux, as root) | a helper process without `CAP_DAC_OVERRIDE` and `CAP_DAC_READ_SEARCH`: folders of mode `0` and `0300` with little in them are not over the cap and keep their modes, the folder is deleted, and 50 MB in a `0300` folder stop the command |
| A process whose first thread ended | `a_process_whose_first_thread_ended_is_still_the_commands` (Linux) | a process whose first thread ends while another writes every 50 ms: killed with its command; one that holds 60 MB in deleted files that way: stopped for the cap |
| A dead Stellarator | `processes_left_by_a_dead_stellarator_are_killed` | a helper process that starts a command (a background job, two processes in sessions of their own, one of them out of the folder) and is killed: the shell dies with it on Linux, and the rest at once, killed by the reaper, which deletes the folder too; with the reaper killed first, and on macOS, the rest at the next open |
| The thread that started a command | `a_command_outlives_the_thread_that_started_it` | a command started on a runtime's only worker, which `block_in_place` then sends to the blocking pool, where it ends after a keep-alive of 0.1 s: the command runs to its end |
| Signals | `a_command_signals_its_own_processes_only` | `kill` of a process outside, by number and by group; on Linux also `prlimit`, `renice`, `taskset`, `chrt` and `ionice` on it, and `renice -u` and `setpriority(PRIO_USER, 0, 19)` on every process of the user; on macOS `renice` and `proc_rlimit_control` (its CPU monitor made fatal) |
| A reused session number | `a_reused_session_number_does_not_make_another_process_the_commands` (Linux, as root: the test chooses the next process number in `/proc/sys/kernel/ns_last_pid`) | a command starts a session and ends it; another sample's shell is given that number; the command's `prlimit`, `renice`, `taskset`, `kill -STOP` and group kill on it, and the kill at the command's end, leave it as it was. Unit tests: the same with a session recorded with another start time, and a session whose known processes have ended |
| Inherited descriptors | `stellarators_descriptors_never_reach_a_command` (Linux) | a descriptor of a helper process that is not close-on-exec, with `close_range` refused by a seccomp filter on every thread of the helper: not readable by the command; with `getdents64` refused too, the command does not start |
| A long command line | `a_command_too_long_to_start_fails_as_its_own` | a command line and an environment value too long to start a program with (140,000 bytes on Linux, 1,100,000 on macOS): exit code 126 and "Argument list too long"; just under it they run; a NUL in a value is reported as the value's |
| Settings files | `settings_that_name_the_network_or_hold_credentials_are_not_readable` (Linux) | `/etc/hosts` and `/etc/resolv.conf` with the network off, `pip.conf`, `npmrc`, `krb5.conf` and ssh's settings network off and on, each where the machine has it; `getent hosts localhost` with the network on; Python, git, curl, pip and Node start |
| Privileges | `a_command_cannot_become_root` | `sudo -n` |
| Shared memory | `system_v_shared_memory_is_closed` | `shmget` |
| Named semaphores | `named_semaphores_are_closed` | a semaphore made with Python's `_multiprocessing.SemLock` and left behind: refused, and not there afterwards |
| The user's names | `the_users_names_are_not_readable` | `logname`, Perl's `getlogin`, and the configuration daemon's store through `scutil`, network off and on, against the login name, account name and full name the test process sees |
| The computer's name | `the_computers_name_is_not_readable` (macOS) | `scutil --get ComputerName` and `LocalHostName`, and the configuration's preferences file, network off and on, against the names `scutil` gives outside |
| A chain of processes | `a_chain_of_processes_does_not_outlive_its_command` | a process that starts the next and ends, without pause, left by a command that exits 0: killed, and the next sample of the slot does not get what it writes |
| A fast chain of processes | `a_fast_chain_of_processes_does_not_reach_the_next_sample`, `a_chain_of_sessions_does_not_reach_the_next_sample` | a C program that forks the next process and ends, as fast as the system allows, each in a session of its own in the second test, left by a command that exits 0: the run does not say all ended while it writes; the next sample, at the slot's path or the next slot's, finds none of the last sample's files, and the chain neither writes there nor reads its files |
| Access lists | `access_lists_do_not_keep_a_folder_from_being_deleted` (macOS) | a command gives files, folders, its working folder, `home` and the sample's folder access lists that refuse everyone their deletion, the listing, and changes to the lists; one file is also flagged immutable: `close` deletes all of it |
| The power manager | `the_power_manager_is_out_of_reach` (macOS) | `IOPMFindPowerManagement`, which opens its client; also tried from outside, where it opens |
| Process records | `process_records_are_as_documented` (macOS) | `sysctl` for the list of all processes: refused; for launchd's command line: refused by the kernel (another user's); `KERN_PROC_PID` for launchd and a process outside, and the command line and environment of the process outside, with a token in it: answered. It asserts the leaks this page states, so that the page is corrected when macOS closes them |
| The process ceiling | `the_process_ceiling_follows_the_users_own_processes` (macOS) | `ulimit -u` in a command that starts while another holds 200 processes: not 200 higher; then while the user's other programs run 200 more: higher by them; at most seven eighths of the user's limit. Unit test: the cap |
| File helpers | `tests/files.rs` | `..`, absolute paths, symlinks to a file, a folder, the parent and `/`, a dangling link, a named pipe, the size caps |
| Workspaces | `tests/workspace.rs` | the path's shape, deletion (also of a folder without permissions), the sweep, 16 created at once, a template and its cap, a template's version control left out (neither copied nor counted); a tree 20,000 deep (on macOS made from the bottom up, as a command can make it cheaply) and a 4,500-byte path deleted by `close`, drop and the sweep with 256 descriptors and a 256 KiB stack; a folder swapped for a symlink to a folder outside, 40 times, while it is deleted; a base planted as a symlink or owned by another user |

Where they run: the Linux tests in `cargo test --workspace` on the `ubuntu-latest` runner, and
`tests/sandbox.rs` once more as root there; the macOS tests on `macos-26-intel` and the Windows
tests on `windows-latest`, in the "Shell sandbox" job of `.github/workflows/ci.yml`. Each job
prints a report of what a command sees inside the sandbox. The filter's answers are also checked
by `src/linux/seccomp.rs`'s unit tests, which run the filter on made-up calls as the kernel does.

On Linux four of the rules were checked the other way round as well, by taking one answer of the
supervisor out and running the test again. Without its answer for `chmod`, `chmod 777` on a file
outside the workspace succeeded under Landlock alone. Without its answer for signals on ABI 3,
`kill -9` ended a process outside. Without its answer for `prlimit`, a CPU limit of zero was set
on a process outside. Without its record of `setsid`, a process in a session of its own outlived
the timeout.

Each test added for the security review of December 2026 failed with its fix taken out: the size
check under 200 `fchmod` threads came after 31 s instead of 1.6 s; `prlimit`, `renice` and
`taskset` reached another sample's shell on a reused number; a `SOCK_RAW` pair delivered a
datagram to a socket outside; the interface requests answered with the network off; 300 threads
started against a limit of 100; a command run as root printed `/etc/ssl/private`'s key; a
descriptor of the test process was read through `cat <&N`; a start the kernel had not made yet
was not counted; 300 MiB of shared memory were had with a limit of 128 MiB. In the second round,
on Linux: a command started on a worker thread that `block_in_place` retired was killed 0.2 s in
(signal 9); `setpriority(PRIO_USER, 0, 19)` reniced every process of the user; the processes a
dead Stellarator left ran on until the next open; a folder moved out of the walk's way at every
check held 15 MB under a 5 MB cap; a command that ended before the first check left the folder
past its cap with no limit reported; once the folder was over twice its cap, `sleep 1.2` was
stopped; 249 processes with 1,000 descriptors each put the stop 18.7 s after the writes began;
200 threads that cloned at once started 81 to 125 processes against a limit of 40; a mapping that
grows down gave 300 MiB, `ulimit -s unlimited` worked and a moved stack held 512 MiB, all with a
limit of 128 MiB; Stellarator as root without its capabilities stopped a command for the size of
a mode-0 folder that held one file; a command line of 140,000 bytes was a sandbox that could not be
set up ("starting a session failed"); `/etc/hosts` was readable with the network off; a template's
`.git` was copied and counted; a process whose first thread had ended outlived its command. On
macOS (run on
`macos-26-intel` with the profile and the code as they were before): a chain of processes left by
a command that exited 0 wrote into the next sample of its slot; `logname` printed the login name,
and `scutil` with the network on the name of the user at the console; a semaphore made inside was
there afterwards; the power manager's client opened; the machine-wide preferences file was read;
`proc_rlimit_control` made the CPU monitor of a process outside fatal; a command that started
while another held 100 processes had a ceiling 105 higher. In the second round, on the same
runner: the program of `data_moved_out_of_the_checks_way_still_counts`, run where the check does
not stop it, moved its data out of the walk's way at each check and wrote 80 MB under a 20 MB cap
unseen (inside, stopped during the walk, it was stopped for the cap after 5.6 s); with Codex's
rule for `kern.proc.pgrp.` a command read the list of another process group; a tree of 2,000
levels deleted in place took 14.5 s, where 20,000 levels moved up as they are deleted took 3.6 s;
a file a command gave an access list refusing its deletion could not be deleted by the user
either (`EACCES`), which the delete did not handle before. The new process-ceiling test was not
run against the code before, which took the count once, at the first command, and so could not
follow the 200 processes the test starts afterwards (here the ceiling went from 1,300 to 1,498).
