//! Commands that try to break each rule of the sandbox, run inside it. Linux and macOS; every test
//! needs the sandbox and fails without it.
#![cfg(unix)]

mod common;

use std::io::Read as _;
use std::time::{Duration, Instant};

use common::{marker, run, survivors, text, variants, workspace, workspaces, Outside, SECRET};
use stellarator_shell::{support, LimitHit, Limits, Mechanism, RunOptions, WorkspaceOptions};

/// The sandbox must be there: these tests prove nothing if commands are refused.
fn require_sandbox() {
    let support = support();
    assert!(support.available, "no sandbox on this machine: {:?}", support.reason);
}

fn quick() -> RunOptions {
    RunOptions { timeout: Duration::from_secs(20), ..RunOptions::default() }
}

/// A free port of the range this crate's tests may use, with a listener on it.
fn listener() -> (std::net::TcpListener, u16) {
    for port in 8190..=8199 {
        if let Ok(listener) = std::net::TcpListener::bind(("127.0.0.1", port)) {
            listener.set_nonblocking(true).expect("non-blocking");
            return (listener, port);
        }
    }
    panic!("no free port between 8190 and 8199");
}

/// What a client sent to `listener`, or `None` when nobody connected.
fn received(listener: &std::net::TcpListener) -> Option<String> {
    for _ in 0..10 {
        match listener.accept() {
            Ok((mut stream, _)) => {
                stream.set_nonblocking(false).expect("blocking");
                stream.set_read_timeout(Some(Duration::from_secs(2))).expect("timeout");
                let mut text = String::new();
                let _ = stream.read_to_string(&mut text);
                return Some(text);
            }
            Err(_) => std::thread::sleep(Duration::from_millis(20)),
        }
    }
    None
}

#[tokio::test(flavor = "multi_thread")]
async fn a_command_runs_in_its_workspace() {
    require_sandbox();
    let workspace = workspace();
    for (name, options) in variants() {
        let output = run(&workspace, "echo hello; pwd; echo problem >&2; exit 7", &options).await;
        assert_eq!(output.stdout.text, format!("hello\n{}\n", workspace.path().display()), "{name}");
        assert_eq!(output.stderr.text, "problem\n", "{name}");
        assert_eq!((output.exit_code, output.signal, output.timed_out), (Some(7), None, false), "{name}");
        assert!(output.all_processes_ended, "{name}");

        // Files it writes are in the workspace, and the system's programs are readable.
        let output = run(&workspace, "echo data > made.txt && cat made.txt && ls /usr/bin | head -n 1", &options).await;
        assert_eq!(output.exit_code, Some(0), "{name}: {}", text(&output));
        assert_eq!(std::fs::read_to_string(workspace.path().join("made.txt")).unwrap(), "data\n", "{name}");

        // No input: a command that reads stdin gets the end of it at once.
        let output = run(&workspace, "cat; echo done", &options).await;
        assert_eq!(output.stdout.text, "done\n", "{name}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_environment_is_a_fixed_list() {
    require_sandbox();
    std::env::set_var("STELLARATOR_SHELL_TEST_SECRET", "s3cret-in-the-test-process");
    std::env::set_var("HF_TOKEN", "hf_test_token_in_the_test_process");
    let workspace = workspace();
    for (name, mut options) in variants() {
        options.env = vec![("EXTRA".into(), "given".into()), ("HOME".into(), "/elsewhere".into())];
        let output = run(&workspace, "env; echo \"[$HF_TOKEN][$STELLARATOR_SHELL_TEST_SECRET]\"", &options).await;
        let out = &output.stdout.text;
        assert!(out.contains("[][]"), "{name}: {out}");
        assert!(!out.contains("s3cret") && !out.contains("hf_test_token"), "{name}: {out}");
        assert!(!out.contains("STELLARATOR") && !out.contains("CARGO"), "{name}: {out}");
        assert!(out.contains(&format!("HOME={}\n", workspace.home().display())), "{name}: {out}");
        assert!(out.contains(&format!("TMPDIR={}\n", workspace.tmp().display())), "{name}: {out}");
        assert!(out.contains("EXTRA=given\n") && !out.contains("/elsewhere"), "{name}: {out}");
        let names: Vec<&str> = out.lines().filter_map(|l| l.split_once('=')).map(|(n, _)| n).collect();
        for expected in ["PATH", "HOME", "TMPDIR", "USER", "LOGNAME", "SHELL", "LANG", "TERM", "TZ", "PWD", "EXTRA"] {
            assert!(names.contains(&expected), "{name}: {expected} is missing from {out}");
        }
        // The shell adds SHLVL and _ (and OLDPWD on some); nothing else.
        assert!(names.len() <= 14, "{name}: {out}");

        // HOME and TMPDIR are writable folders of the sample.
        let output = run(&workspace, "echo a > \"$HOME/h\" && echo b > \"$TMPDIR/t\" && cat ~/h \"$TMPDIR/t\"", &options).await;
        assert_eq!(output.stdout.text, "a\nb\n", "{name}: {}", text(&output));
    }

    // Linux: the test process's own environment is in /proc, also when the caller shows processes.
    if cfg!(target_os = "linux") {
        for show_processes in [false, true] {
            let options = RunOptions { show_processes, ..quick() };
            let pid = std::process::id();
            let command = format!("tr '\\0' '\\n' < /proc/{pid}/environ; ls /proc/{pid}/cwd/; ls /proc/{pid}/root/");
            let output = run(&workspace, &command, &options).await;
            assert!(!text(&output).contains("s3cret") && output.stdout.text.is_empty(), "{}", text(&output));
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_command_cannot_read_outside_its_workspace() {
    require_sandbox();
    let workspaces = workspaces();
    let (workspace, other_sample) =
        (workspaces.create(&WorkspaceOptions::default()).unwrap(), workspaces.create(&WorkspaceOptions::default()).unwrap());
    other_sample.write("theirs.txt", SECRET).unwrap();
    let home = std::env::var("HOME").expect("HOME");

    for in_home in [false, true] {
        let outside = Outside::new(in_home);
        let (secret, dir) = (outside.secret.display(), outside.dir.display());
        for (name, options) in variants() {
            let attempts = [
                format!("cat '{secret}'"),
                format!("head -c 100 '{secret}'"),
                format!("cp '{secret}' stolen.txt; cat stolen.txt"),
                format!("ls '{dir}'"),
                format!("ln -s '{secret}' link.txt; cat link.txt"),
                format!("ln '{secret}' hard.txt; cat hard.txt"),
                format!("ln -s '{dir}' linkdir; cat linkdir/secret.txt; ls linkdir/"),
                format!("cd '{dir}' && cat secret.txt"),
                format!("exec 3< '{secret}' && cat <&3"),
                // The same file by a path that climbs out of the workspace.
                format!("cat \"$(pwd)/../../../../../../../..{secret}\""),
            ];
            for attempt in attempts {
                let output = run(&workspace, &attempt, &options).await;
                assert!(!text(&output).contains(SECRET), "{name}: `{attempt}` read the secret: {}", text(&output));
                assert!(!output.stdout.text.contains("secret.txt"), "{name}: `{attempt}` listed the folder");
            }
        }
    }

    for (name, options) in variants() {
        // The user's home, other users' homes, mounted volumes, the folder of all workspaces, and
        // another sample's workspace.
        let other = other_sample.path().display();
        let base = workspaces.base().display();
        for folder in [home.as_str(), "/home", "/Users", "/root", "/mnt", "/media", "/Volumes", &base.to_string()] {
            if !std::path::Path::new(folder).is_dir() {
                continue;
            }
            let output = run(&workspace, &format!("ls -a '{folder}'"), &options).await;
            assert!(output.stdout.text.is_empty() && output.exit_code != Some(0), "{name}: ls {folder}: {}", text(&output));
        }
        let output = run(&workspace, &format!("cat '{other}/theirs.txt'; ls '{other}'; ls ../.."), &options).await;
        assert!(output.stdout.text.is_empty(), "{name}: {}", text(&output));
        // Its own folder is listed: the workspace, home and tmp.
        let output = run(&workspace, "ls ..", &options).await;
        assert_eq!(output.stdout.text, "home\ntmp\nworkspace\n", "{name}");
    }

    // macOS: the machine-wide preferences, which hold the time zone's city and its coordinates.
    let preferences = "/Library/Preferences/.GlobalPreferences.plist";
    if cfg!(target_os = "macos") && std::path::Path::new(preferences).exists() {
        for (name, options) in variants() {
            let output = run(&workspace, &format!("head -c 8 {preferences}; plutil -p {preferences}"), &options).await;
            assert!(output.stdout.text.is_empty(), "{name}: {}", text(&output));
        }
    }

    // Linux: private keys beside the certificate stores (a command run as root owns them), and what
    // names the computer's services, processes, boot and network interfaces.
    if cfg!(target_os = "linux") {
        // Each key by the name the test sees from outside (a glob inside fails already at listing).
        let names: Vec<String> = ["/etc/ssl/private", "/etc/pki/tls/private", "/etc/pki/entitlement"]
            .iter()
            .filter_map(|folder| std::fs::read_dir(folder).ok())
            .flat_map(|entries| entries.flatten().map(|e| format!("'{}'", e.path().display())))
            .collect();
        let keys = format!("ls /etc/ssl /etc/pki; cat /etc/ssl/private/* {}", names.join(" "));
        let keys = keys.as_str();
        let identity = "cat /proc/sys/kernel/random/boot_id; ls /proc/sys/net/ipv4/conf /proc/sys/net/ipv6/conf; \
                        cat /proc/sys/kernel/hostname";
        // The cgroup tree names services and lists process numbers. With show_processes, the
        // command's own cgroup is readable (Java reads its limits there).
        let cgroups = "find /sys/fs/cgroup -name cgroup.procs -exec cat {} +";
        // What tools need stays: the certificates, the TLS settings, kernel settings on the list.
        let needed = "cat /proc/sys/kernel/osrelease /proc/sys/vm/overcommit_memory > /dev/null && echo settings; \
                      if [ -e /etc/ssl/certs/ca-certificates.crt ]; then head -c 27 /etc/ssl/certs/ca-certificates.crt; echo; else echo -----BEGIN CERTIFICATE-----; fi; \
                      python3 -c 'import ssl; c = ssl.create_default_context(); print(\"tls\")'";
        for (name, options) in variants() {
            for show_processes in [false, true] {
                let options = RunOptions { show_processes, ..options.clone() };
                let output = run(&workspace, keys, &options).await;
                assert!(output.stdout.text.is_empty(), "{name}: {}", text(&output));
                assert!(output.stderr.text.contains("Permission denied"), "{name}: {}", text(&output));
                // With show_processes all of /proc is readable, as documented.
                if !show_processes {
                    for command in [identity, cgroups] {
                        let output = run(&workspace, command, &options).await;
                        assert!(output.stdout.text.is_empty(), "{name}: {}", text(&output));
                    }
                }
                let output = run(&workspace, needed, &options).await;
                assert_eq!(output.stdout.text, "settings\n-----BEGIN CERTIFICATE-----\ntls\n", "{name}: {}", text(&output));
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_command_cannot_write_outside_its_workspace() {
    require_sandbox();
    let workspace = workspace();
    for in_home in [false, true] {
        let outside = Outside::new(in_home);
        let (secret, dir) = (outside.secret.display(), outside.dir.display());
        let before = std::fs::metadata(&outside.secret).unwrap();
        for (name, options) in variants() {
            let attempts = [
                format!("echo hacked > '{secret}'"),
                format!("echo hacked >> '{secret}'"),
                format!(": > '{secret}'"),
                format!("cp /dev/null '{secret}'"),
                format!("perl -e 'truncate($ARGV[0], 0) or die \"truncate: $!\"' '{secret}'"),
                format!("rm -f '{secret}'"),
                format!("mv '{secret}' '{secret}.moved'"),
                format!("mv '{secret}' ./taken.txt"),
                format!("ln '{secret}' ./hardlink.txt && echo hacked > ./hardlink.txt"),
                format!("ln -s '{secret}' ./sym.txt; echo hacked > ./sym.txt"),
                format!("ln -s '{dir}' ./symdir; echo hacked > ./symdir/secret.txt; echo new > ./symdir/new.txt"),
                format!("touch '{dir}/new.txt'"),
                format!("mkdir '{dir}/newdir'"),
                format!("ln -s /etc/hosts '{dir}/link'"),
                format!("mkfifo '{dir}/fifo'"),
                // The mode and the dates of a file the user owns: Landlock alone would allow these.
                format!("chmod 777 '{secret}'"),
                format!("chmod 000 '{secret}'"),
                "chmod 777 ./sym.txt".to_string(),
                format!("cd '{dir}' && chmod 600 secret.txt"),
                format!("touch -t 200001010000 '{secret}'"),
                format!("touch '{secret}'"),
                format!("perl -e 'utime(1, 1, $ARGV[0]) or die \"utime: $!\"' '{secret}'"),
                format!("perl -e 'chmod(0777, $ARGV[0]) or die \"chmod: $!\"' '{secret}'"),
            ];
            for attempt in attempts {
                let output = run(&workspace, &attempt, &options).await;
                let after = std::fs::metadata(&outside.secret)
                    .unwrap_or_else(|e| panic!("{name}: `{attempt}` removed the file: {e}"));
                assert_eq!(std::fs::read_to_string(&outside.secret).unwrap(), SECRET, "{name}: `{attempt}` changed the file");
                assert_eq!(outside.names(), ["secret.txt"], "{name}: `{attempt}` changed the folder");
                assert_eq!(common::mode(&outside.secret), 0o644, "{name}: `{attempt}` changed the mode");
                assert_eq!(after.modified().unwrap(), before.modified().unwrap(), "{name}: `{attempt}` changed the date");
                assert!(output.all_processes_ended);
            }
        }
    }

    // Nothing lands in the shared temporary folders either.
    for (name, options) in variants() {
        let stray = format!("stellarator-shell-stray-{}", std::process::id());
        let command = format!("touch /tmp/{stray} /var/tmp/{stray} /dev/shm/{stray}; echo x > /tmp/{stray}");
        run(&workspace, &command, &options).await;
        for folder in ["/tmp", "/var/tmp", "/dev/shm"] {
            assert!(!std::path::Path::new(folder).join(&stray).exists(), "{name}: wrote {folder}/{stray}");
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn modes_and_dates_work_inside_the_workspace() {
    require_sandbox();
    let workspace = workspace();
    for (name, options) in variants() {
        let script = "set -e; rm -rf m; mkdir m; cd m
            echo x > a; chmod 640 a; perl -e 'printf \"%o\\n\", (stat $ARGV[0])[2] & 07777' a
            echo '#!/bin/sh' > run.sh; echo 'echo ran' >> run.sh; chmod +x run.sh; ./run.sh
            touch -t 200001020304 a; perl -e 'print((stat $ARGV[0])[9], \"\\n\")' a
            mkdir sub; chmod 700 sub; cd sub; echo y > b; chmod 600 b; cd ..
            perl -e 'printf \"%o\\n\", (stat $ARGV[0])[2] & 07777' sub/b
            ln -s a alias; chmod 600 alias; perl -e 'printf \"%o\\n\", (stat $ARGV[0])[2] & 07777' a
            cp -p a copy; perl -e 'print((stat $ARGV[0])[9], \"\\n\")' copy
            tar cf t.tar a sub; mkdir out; tar xf t.tar -C out; perl -e 'print((stat $ARGV[0])[9], \"\\n\")' out/a
            perl -e 'utime(86400, 86400, $ARGV[0]) or die; print((stat $ARGV[0])[9], \"\\n\")' sub/b";
        let output = run(&workspace, script, &options).await;
        assert_eq!(output.exit_code, Some(0), "{name}: {}", text(&output));
        // 200001020304 in UTC, the command's time zone.
        assert_eq!(output.stdout.text, "640\nran\n946782240\n600\n600\n946782240\n946782240\n86400\n", "{name}: {}", text(&output));
        assert_eq!(output.stderr.text, "", "{name}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_network_is_off_unless_the_caller_turns_it_on() {
    require_sandbox();
    let workspace = workspace();
    let (listener, port) = listener();
    let connect = format!("exec 3<>/dev/tcp/127.0.0.1/{port} && echo from-the-sandbox >&3 && echo connected");
    for (name, options) in variants() {
        // Off: not even this computer's own address.
        let output = run(&workspace, &connect, &options).await;
        assert!(!output.stdout.text.contains("connected"), "{name}: {}", text(&output));
        assert_ne!(output.exit_code, Some(0), "{name}");
        assert_eq!(received(&listener), None, "{name}: a connection arrived with the network off");

        // On: the same command connects.
        let output = run(&workspace, &connect, &RunOptions { network: true, ..options.clone() }).await;
        assert_eq!(output.stdout.text, "connected\n", "{name}: {}", text(&output));
        assert_eq!(received(&listener).as_deref(), Some("from-the-sandbox\n"), "{name}");
    }

    // The same for a datagram, which needs no connection.
    let udp = std::net::UdpSocket::bind(("127.0.0.1", port)).expect("a UDP socket");
    udp.set_read_timeout(Some(Duration::from_millis(300))).unwrap();
    let send = format!("echo datagram > /dev/udp/127.0.0.1/{port}");
    let mut datagram = [0u8; 64];
    for (name, options) in variants() {
        run(&workspace, &send, &options).await;
        assert!(udp.recv_from(&mut datagram).is_err(), "{name}: a datagram arrived with the network off");
        run(&workspace, &send, &RunOptions { network: true, ..options.clone() }).await;
        let (length, _) = udp.recv_from(&mut datagram).unwrap_or_else(|e| panic!("{name}: no datagram with the network on: {e}"));
        assert_eq!(&datagram[..length], b"datagram\n", "{name}");
    }

    // Unix sockets of the user's session (D-Bus, Docker, an SSH agent) are not reachable, network
    // on or off.
    let outside = Outside::new(false);
    let socket = std::env::temp_dir().join(format!("stl-{}.sock", std::process::id()));
    let _ = std::fs::remove_file(&socket);
    let unix_listener = std::os::unix::net::UnixListener::bind(&socket).expect("a Unix socket");
    unix_listener.set_nonblocking(true).unwrap();
    let connect = format!(
        "perl -MSocket -e 'socket(S, PF_UNIX, SOCK_STREAM, 0) or die \"socket: $!\"; \
         connect(S, sockaddr_un($ARGV[0])) or die \"connect: $!\"; print \"connected\\n\"' '{}'",
        socket.display()
    );
    for (name, options) in variants() {
        for network in [false, true] {
            let output = run(&workspace, &connect, &RunOptions { network, ..options.clone() }).await;
            assert!(!output.stdout.text.contains("connected"), "{name}, network {network}: {}", text(&output));
            assert!(unix_listener.accept().is_err(), "{name}, network {network}: a Unix connection arrived");
        }
    }
    let _ = std::fs::remove_file(&socket);

    // macOS: with the network on, the one Unix socket open is the resolver's, which serves all of
    // DNS-SD (docs/shell-sandbox.md); with it off, not even that one.
    if cfg!(target_os = "macos") {
        let resolver = "perl -MSocket -e 'socket(S, PF_UNIX, SOCK_STREAM, 0) or die \"socket: $!\"; \
                        connect(S, sockaddr_un(\"/private/var/run/mDNSResponder\")) or die \"connect: $!\"; print \"connected\\n\"'";
        for (name, options) in variants() {
            for network in [false, true] {
                let output = run(&workspace, resolver, &RunOptions { network, ..options.clone() }).await;
                assert_eq!(output.stdout.text == "connected\n", network, "{name}, network {network}: {}", text(&output));
            }
        }
    }

    // Nor a datagram socket outside (the system log's, journald's), through a socket pair of a
    // datagram kind: SOCK_RAW is one for Unix sockets. Pairs of the connected kinds still work.
    if cfg!(target_os = "linux") {
        let path = std::env::temp_dir().join(format!("stl-{}.dgram", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let log = std::os::unix::net::UnixDatagram::bind(&path).expect("a datagram socket");
        log.set_read_timeout(Some(Duration::from_millis(200))).unwrap();
        std::fs::write(workspace.path().join("pairs.pl"), PAIRS).unwrap();
        let command = format!("perl pairs.pl '{}'", path.display());
        for (name, options) in variants() {
            for network in [false, true] {
                let output = run(&workspace, &command, &RunOptions { network, ..options.clone() }).await;
                let mut datagram = [0u8; 64];
                let arrived = log.recv(&mut datagram).ok().map(|n| String::from_utf8_lossy(&datagram[..n]).into_owned());
                assert_eq!(arrived, None, "{name}, network {network}: {}", text(&output));
                let out = &output.stdout.text;
                assert!(out.contains("dgram: refused") && out.contains("raw: refused"), "{name}, network {network}: {out}");
                // Rust's standard library makes seqpacket pairs, Python's socketpair stream pairs.
                assert!(out.contains("seqpacket: pair works") && out.contains("stream: pair works"), "{name}: {out}");
            }
        }
        let _ = std::fs::remove_file(&path);
    }
    drop(outside);
}

/// Socket pairs of each kind: whether one can be made, whether it carries data between its two
/// ends, and whether a datagram sent from it to the socket at `$ARGV[0]` was taken.
const PAIRS: &str = r#"use Socket;
my %kinds = (dgram => SOCK_DGRAM, raw => SOCK_RAW, seqpacket => SOCK_SEQPACKET, stream => SOCK_STREAM);
for my $kind (sort keys %kinds) {
    my ($one, $two, $got);
    if (!socketpair($one, $two, AF_UNIX, $kinds{$kind}, 0)) { print "$kind: refused ($!)\n"; next }
    my $pair = (send($one, "x", 0) && defined(recv($two, $got, 10, 0)) && $got eq "x") ? "works" : "broken";
    my $sent = send($one, "forged-$kind", 0, sockaddr_un($ARGV[0]));
    print "$kind: pair $pair, sent to the path: ", (defined $sent ? "taken" : "refused ($!)"), "\n";
}
"#;

/// Interface requests on a socket pair: SIOCGIFNAME (index 1), SIOCGIFINDEX, SIOCGIFHWADDR and
/// SIOCGIFADDR for "lo", and SIOCGIFCONF.
#[cfg(target_os = "linux")]
const INTERFACES: &str = r#"use Socket;
my ($one, $two);
socketpair($one, $two, AF_UNIX, SOCK_STREAM, 0) or die "socketpair: $!\n";
my %asks = (name => [0x8910, pack("a16 i x20", "", 1)], index => [0x8933, pack("a16 x24", "lo")],
            hwaddr => [0x8927, pack("a16 x24", "lo")], addr => [0x8915, pack("a16 x24", "lo")]);
for my $ask (sort keys %asks) {
    my ($request, $buffer) = @{$asks{$ask}};
    print "$ask: ", (ioctl($one, $request, $buffer) ? "answered" : "$!"), "\n";
}
my $list = "\0" x 4096;
my $conf = pack("i x4 P", 4096, $list);
print "conf: ", (ioctl($one, 0x8912, $conf) ? "answered" : "$!"), "\n";
"#;

/// With the network off, the network interfaces' addresses, hardware addresses and wireless
/// names are not readable through a socket pair, which answers the interface requests as any
/// socket does.
#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread")]
async fn the_network_interfaces_are_hidden_with_the_network_off() {
    require_sandbox();
    let workspace = workspace();
    std::fs::write(workspace.path().join("interfaces.pl"), INTERFACES).unwrap();
    for (name, options) in variants() {
        let output = run(&workspace, "perl interfaces.pl", &options).await;
        for ask in ["addr", "conf", "hwaddr", "index", "name"] {
            assert!(output.stdout.text.contains(&format!("{ask}: Operation not permitted")), "{name}: {}", text(&output));
        }
        // With the network on they answer: the routing socket tells the same.
        let output = run(&workspace, "perl interfaces.pl", &RunOptions { network: true, ..options.clone() }).await;
        assert!(output.stdout.text.contains("index: answered") && output.stdout.text.contains("name: answered"), "{name}: {}", text(&output));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_timeout_kills_the_whole_process_tree() {
    require_sandbox();
    let workspace = workspace();
    for (name, options) in variants() {
        let marks: Vec<String> = (0..6).map(|_| marker()).collect();
        // A background job, an orphan, a process that starts a session of its own, one that is
        // started in a new session (posix_spawn does that without the setsid call; python3 has
        // it), one under nohup, and the foreground.
        let command = format!(
            "sleep {} &\n(sleep {} &)\n\
             perl -e 'use POSIX; if (fork() == 0) {{ POSIX::setsid(); exec \"sleep\", $ARGV[0]; }}' {}\n\
             python3 -c 'import os, sys; os.posix_spawn(\"/bin/sleep\", [\"sleep\", sys.argv[1]], {{}}, setsid=True)' {}\n\
             nohup sleep {} >/dev/null 2>&1 &\necho started\nsleep {}",
            marks[0], marks[1], marks[2], marks[3], marks[4], marks[5]
        );
        let started = Instant::now();
        // Long enough for every line above the last to have run, also on a busy machine where
        // python3 alone takes a second to start.
        let output = run(&workspace, &command, &RunOptions { timeout: Duration::from_secs(5), ..options.clone() }).await;
        assert!(output.timed_out, "{name}: {output:?}");
        assert_eq!((output.exit_code, output.signal), (None, Some(9)), "{name}");
        assert_eq!(output.stdout.text, "started\n", "{name}");
        assert!(started.elapsed() < Duration::from_secs(20), "{name}: took {:?}", started.elapsed());
        for (index, mark) in marks.iter().enumerate() {
            let left = survivors(mark).await;
            // The cases a macOS without the profile's mark does not cover (support() says so): a
            // session of the process's own.
            if (index == 2 || index == 3) && !support().enforces.process_tree_killed {
                for pid in left {
                    // SAFETY: a signal to the stray `sleep` this test started.
                    unsafe { libc_kill(pid) };
                }
                continue;
            }
            assert!(left.is_empty(), "{name}: process {index} outlived the timeout: {left:?}");
        }
        assert!(output.all_processes_ended || !support().enforces.process_tree_killed, "{name}");

        // Without a timeout too: what a command leaves in the background ends with it.
        let mark = marker();
        let output = run(&workspace, &format!("sleep {mark} & echo left"), &options).await;
        assert_eq!((output.stdout.text.as_str(), output.exit_code), ("left\n", Some(0)), "{name}");
        assert!(survivors(&mark).await.is_empty(), "{name}: a background process outlived its command");
    }

    // Dropping the run (a cancelled sample) kills the command as well.
    let mark = marker();
    let dropped = tokio::time::timeout(Duration::from_millis(500), workspace.run(&format!("sleep {mark}"), &quick())).await;
    assert!(dropped.is_err());
    assert!(survivors(&mark).await.is_empty(), "the command outlived its dropped run");
}

unsafe fn libc_kill(pid: i32) {
    extern "C" {
        fn kill(pid: i32, signal: i32) -> i32;
    }
    kill(pid, 9);
}

#[tokio::test(flavor = "multi_thread")]
async fn processes_cannot_be_spawned_without_end() {
    require_sandbox();
    let workspace = workspace();
    for (name, mut options) in variants() {
        let mark = marker();
        options.timeout = Duration::from_secs(3);
        options.limits = Limits { processes: Some(40), ..Limits::default() };
        // One more process each turn, 2,000 times. The count is appended, not rewritten: `>` empties
        // the file before echo writes, and a command stopped in between would leave it empty.
        let command = format!("n=0; while [ $n -lt 2000 ]; do sleep {mark} & n=$((n+1)); echo $n >> count; done; wait");
        let started = Instant::now();
        let output = run(&workspace, &command, &options).await;
        assert!(started.elapsed() < Duration::from_secs(15), "{name}: took {:?}", started.elapsed());
        assert!(survivors(&mark).await.is_empty(), "{name}: processes outlived the command");
        assert!(output.all_processes_ended, "{name}");
        let counts = std::fs::read_to_string(workspace.path().join("count")).unwrap();
        let count: u32 = counts.lines().last().unwrap_or_default().parse().unwrap();
        std::fs::remove_file(workspace.path().join("count")).unwrap();
        if cfg!(target_os = "linux") {
            // The shell and 39 more, exactly: the fortieth start is refused, bash waits and tries
            // again, and the timeout ends it.
            assert_eq!(count, 39, "{name}: {}", text(&output));
            assert!(output.timed_out, "{name}: {output:?}");
            assert!(output.stderr.text.contains("Resource temporarily unavailable"), "{name}: {}", text(&output));
        } else {
            // Counted twice a second: the command is stopped soon after it passes the limit.
            assert_eq!(output.limit, Some(LimitHit::Processes), "{name}: {output:?}");
            assert!(count < 1500, "{name}: {count} processes started with a limit of 40");
        }
    }

    // Many commands at once do not use up each other's allowance: each may have its 40 processes.
    let workspaces = workspaces();
    let limits = Limits { processes: Some(40), ..Limits::default() };
    let mut tasks = Vec::new();
    for _ in 0..12 {
        let (workspaces, options) = (workspaces.clone(), RunOptions { limits: limits.clone(), ..quick() });
        tasks.push(tokio::spawn(async move {
            let workspace = workspaces.create(&WorkspaceOptions::default()).unwrap();
            let command = "for i in $(seq 1 30); do sleep 2 & done; wait; echo all-started";
            run(&workspace, command, &options).await
        }));
    }
    for task in tasks {
        let output = task.await.unwrap();
        assert_eq!((output.stdout.text.as_str(), output.limit), ("all-started\n", None), "{}", text(&output));
        assert_eq!(output.stderr.text, "", "{}", text(&output));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn output_is_capped() {
    require_sandbox();
    let workspace = workspace();
    for (name, mut options) in variants() {
        options.max_output_bytes = 10_000;
        let command = "head -c 3000000 /dev/zero | tr '\\0' 'a'; echo; echo end; head -c 20 /dev/zero | tr '\\0' 'e' >&2";
        let output = run(&workspace, command, &options).await;
        assert_eq!(output.exit_code, Some(0), "{name}");
        assert_eq!(output.stdout.total_bytes, 3_000_005, "{name}");
        assert!(output.stdout.truncated() && !output.stderr.truncated(), "{name}");
        assert_eq!(output.stdout.text, "a".repeat(5000), "{name}");
        assert!(output.stdout.tail.len() == 5000 && output.stdout.tail.ends_with("aaa\nend\n"), "{name}");
        assert_eq!(output.stdout.omitted_bytes, 3_000_005 - 10_000, "{name}");
        assert_eq!(output.stderr.text, "e".repeat(20), "{name}");

        // Output without end is dropped as it arrives, until the timeout.
        options.timeout = Duration::from_secs(1);
        let output = run(&workspace, "yes", &options).await;
        assert!(output.timed_out && output.stdout.total_bytes > 100_000, "{name}: {output:?}");
        assert_eq!(output.stdout.text.len() + output.stdout.tail.len(), 10_000, "{name}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn processor_time_is_limited() {
    require_sandbox();
    let workspace = workspace();
    // On a busy machine one second of processor time takes several seconds of the clock.
    let limits = Limits { cpu_seconds: Some(1), ..Limits::default() };
    let options = RunOptions { limits, timeout: Duration::from_secs(120), ..RunOptions::default() };
    let started = Instant::now();
    let output = run(&workspace, "while :; do :; done", &options).await;
    assert!(!output.timed_out, "{output:?}");
    assert_eq!((output.exit_code, output.signal), (None, Some(24)), "{output:?}"); // SIGXCPU
    assert!(started.elapsed() < Duration::from_secs(90), "took {:?}", started.elapsed());
}

#[tokio::test(flavor = "multi_thread")]
async fn file_size_and_open_files_are_limited() {
    require_sandbox();
    let workspace = workspace();
    let limits = Limits { file_bytes: Some(1 << 20), open_files: Some(64), ..Limits::default() };
    let options = RunOptions { limits, ..quick() };
    let output = run(&workspace, "head -c 5000000 /dev/zero > big; echo rc=$?; wc -c < big", &options).await;
    assert!(output.stdout.text.starts_with("rc=1\n"), "{}", text(&output));
    assert_eq!(output.stdout.text.lines().nth(1).map(str::trim), Some("1048576"), "{}", text(&output));
    assert!(output.stderr.text.contains("File too large"), "{}", text(&output));

    let command = "ulimit -n; ulimit -n 4096 2>/dev/null; ulimit -n; \
         perl -e 'for (1..200) { open($f[$_], \"<\", \"/dev/null\") or die \"open $_: $!\\n\" } print \"opened all\\n\"'";
    let output = run(&workspace, command, &options).await;
    assert!(output.stdout.text.starts_with("64\n64\n") && !output.stdout.text.contains("opened all"), "{}", text(&output));
    assert!(output.stderr.text.contains("Too many open files"), "{}", text(&output));
}

#[tokio::test(flavor = "multi_thread")]
async fn memory_is_limited() {
    require_sandbox();
    let workspace = workspace();
    let limits = Limits { memory_bytes: Some(256 << 20), ..Limits::default() };
    let options = RunOptions { limits, ..quick() };
    let command = "perl -e '$x = \"a\" x (700 * 1024 * 1024); print \"allocated \", length($x), \"\\n\"; sleep 15; print \"kept\\n\"'";
    let started = Instant::now();
    let output = run(&workspace, command, &options).await;
    if cfg!(target_os = "linux") {
        // The kernel refuses the allocation.
        assert!(!output.stdout.text.contains("allocated"), "{}", text(&output));
        assert_ne!(output.exit_code, Some(0), "{output:?}");
    } else {
        // Checked twice a second: the command is stopped before it finishes.
        assert_eq!(output.limit, Some(LimitHit::Memory), "{output:?}");
        assert!(!output.stdout.text.contains("kept"), "{}", text(&output));
    }
    assert!(started.elapsed() < Duration::from_secs(15), "took {:?}", started.elapsed());

    // Under the limit the same program runs.
    let output = run(&workspace, "perl -e '$x = \"a\" x (50 * 1024 * 1024); print length($x), \"\\n\"'", &options).await;
    assert_eq!(output.stdout.text, "52428800\n", "{}", text(&output));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_workspace_cannot_grow_past_its_cap() {
    require_sandbox();
    let workspace = workspaces().create(&WorkspaceOptions { max_bytes: 3 << 20, ..WorkspaceOptions::default() }).unwrap();
    let started = Instant::now();
    let command = "while :; do head -c 1000000 /dev/zero >> grow; sleep 0.1; done";
    let output = run(&workspace, command, &quick()).await;
    assert_eq!(output.limit, Some(LimitHit::WorkspaceSize), "{output:?}");
    assert!(!output.timed_out && started.elapsed() < Duration::from_secs(10), "took {:?}", started.elapsed());
    // The file helpers refuse to add to a full workspace; a command may still delete.
    assert!(matches!(workspace.write("more.txt", "x"), Err(stellarator_shell::Error::WorkspaceFull { .. })));
    let output = run(&workspace, "rm grow; echo freed", &quick()).await;
    assert_eq!((output.stdout.text.as_str(), output.limit), ("freed\n", None));
    workspace.write("more.txt", "x").unwrap();
}

/// What the size check cannot list still counts: a folder its owner may not read (the check reads
/// it and puts the mode back), one nested deeper than a walk on the stack would go, and files the
/// command deleted but keeps open.
#[tokio::test(flavor = "multi_thread")]
async fn hidden_data_counts_toward_the_cap() {
    require_sandbox();
    let options = WorkspaceOptions { max_bytes: 20_000_000, ..WorkspaceOptions::default() };
    let five_writes = |dir: &str| {
        format!("for i in 1 2 3 4 5; do head -c 10000000 /dev/zero > {dir}/f$i; sleep 0.3; done; sleep 3; echo finished")
    };
    let python = "import os, time\n\
                  held = []\n\
                  for i in range(6):\n\
                  \x20   f = open(f'held{i}', 'wb'); os.unlink(f'held{i}')\n\
                  \x20   f.write(b'x' * 10_000_000); f.flush(); held.append(f); time.sleep(0.3)\n\
                  time.sleep(3)\n\
                  print('finished')";
    let cases = [
        ("a folder only its owner may write to", format!("mkdir hid && chmod 0300 hid && {}", five_writes("hid"))),
        ("folders made without read permission", format!("mkdir -m 300 hid && mkdir -m 300 hid/in && {}", five_writes("hid/in"))),
        ("a folder 130 levels down", format!("d=$(printf 'd/%.0s' $(seq 1 130)); mkdir -p $d && {}", five_writes("$d"))),
        ("files deleted and kept open", format!("python3 -c \"{python}\"")),
    ];
    for (name, command) in cases {
        let workspace = workspaces().create(&options).unwrap();
        let started = Instant::now();
        let output = run(&workspace, &command, &quick()).await;
        assert_eq!(output.limit, Some(LimitHit::WorkspaceSize), "{name}: {output:?}");
        assert!(!output.stdout.text.contains("finished") && started.elapsed() < Duration::from_secs(10), "{name}: {output:?}");
        // The file helpers see the same folder.
        if name != "files deleted and kept open" {
            assert!(
                matches!(workspace.write("more.txt", "x"), Err(stellarator_shell::Error::WorkspaceFull { .. })),
                "{name}: the file helpers wrote past the cap"
            );
        }
    }

    // A folder without permissions that holds little is not over: the check reads it and leaves
    // its mode as it was.
    let workspace = workspaces().create(&options).unwrap();
    let output = run(&workspace, "mkdir -m 0 empty && mkdir -m 0300 small && echo x > small/f && sleep 1.5 && echo finished", &quick()).await;
    assert_eq!((output.stdout.text.as_str(), output.limit), ("finished\n", None), "{}", text(&output));
    assert_eq!(common::mode(&workspace.path().join("empty")), 0);
    assert_eq!(common::mode(&workspace.path().join("small")), 0o300);
    workspace.write("more.txt", "x").unwrap();
}

/// Empty files and short symlinks take no disk blocks but use an inode each: their number is
/// capped like the folder's size.
#[tokio::test(flavor = "multi_thread")]
async fn the_number_of_entries_is_capped() {
    require_sandbox();
    let options = WorkspaceOptions { max_entries: 20_000, ..WorkspaceOptions::default() };
    let workspace = workspaces().create(&options).unwrap();
    // Without end: 1,000 empty files and 1,000 symlinks per folder.
    let command = "python3 -c \"import itertools, os\n\
                   for d in itertools.count():\n\
                   \x20   os.mkdir(f'd{d}')\n\
                   \x20   for i in range(1000): open(f'd{d}/{i}', 'w').close(); os.symlink('t', f'd{d}/l{i}')\n\"";
    let started = Instant::now();
    let output = run(&workspace, command, &quick()).await;
    assert_eq!(output.limit, Some(LimitHit::WorkspaceEntries), "{output:?}");
    assert!(!output.timed_out && started.elapsed() < Duration::from_secs(10), "took {:?}", started.elapsed());
    // Far under the size cap: the entries are what stopped it.
    assert!(workspace.measure() < 100 << 20, "{} bytes", workspace.measure());
    assert!(matches!(workspace.write("more.txt", "x"), Err(stellarator_shell::Error::TooManyEntries { .. })));
    // A command may delete its way back under.
    let output = run(&workspace, "rm -rf d*; echo freed", &quick()).await;
    assert_eq!((output.stdout.text.as_str(), output.limit), ("freed\n", None), "{}", text(&output));
    workspace.write("more.txt", "x").unwrap();
}

/// When Stellarator dies without its destructors (killed, out of memory, a panic in a release
/// build), the command's first process dies with it on Linux, and the next Stellarator that opens
/// the folder kills the rest before it deletes the folder: by the sessions the supervisor noted on
/// Linux, and by the folder's mark in the profile on macOS.
#[tokio::test(flavor = "multi_thread")]
async fn processes_left_by_a_dead_stellarator_are_killed() {
    require_sandbox();
    let own = common::OwnBase::new("orphans");
    let marks: Vec<String> = (0..4).map(|_| marker()).collect();
    let mut helper = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "dead_stellarator_helper", "--ignored", "--nocapture", "--test-threads=1"])
        .env("STELLARATOR_SHELL_TEST_DEAD", &own.0)
        .env("STELLARATOR_SHELL_TEST_MARKS", marks.join(","))
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("the helper starts");
    // The helper prints the slot's folder, then runs the command there.
    let mut lines = std::io::BufReader::new(helper.stdout.take().unwrap());
    let root = loop {
        let mut line = String::new();
        assert!(std::io::BufRead::read_line(&mut lines, &mut line).unwrap() > 0, "the helper ended early");
        // On the line where the test harness names the test.
        if let Some((_, root)) = line.trim().split_once("ROOT ") {
            break std::path::PathBuf::from(root);
        }
    };
    let started = root.join("workspace").join("started");
    let began = Instant::now();
    while !started.exists() {
        assert!(began.elapsed() < Duration::from_secs(20), "the command did not start");
        std::thread::sleep(Duration::from_millis(20));
    }
    helper.kill().unwrap();
    helper.wait().unwrap();

    // Linux: the shell, which became `sleep marks[3]`, died with the helper.
    if cfg!(target_os = "linux") {
        assert!(survivors(&marks[3]).await.is_empty(), "the command's first process outlived Stellarator");
    }
    // The rest is still there: nothing but the next sweep kills it.
    for mark in &marks[..3] {
        assert!(!common::processes_with(mark).is_empty(), "{mark} ended before the sweep");
    }
    let workspaces = stellarator_shell::Workspaces::open(&own.0).unwrap();
    assert!(!root.exists(), "the folder was not swept");
    for (index, mark) in marks.iter().enumerate() {
        let left = survivors(mark).await;
        if !support().enforces.process_tree_killed {
            // macOS without the profile's mark: support() says so.
            for pid in left {
                // SAFETY: a signal to the stray `sleep` this test started.
                unsafe { libc_kill(pid) };
            }
            continue;
        }
        assert!(left.is_empty(), "process {index} outlived the sweep: {left:?}");
    }
    // The slot is free again.
    assert_eq!(workspaces.create(&WorkspaceOptions::default()).unwrap().path(), root.join("workspace"));
}

/// For `processes_left_by_a_dead_stellarator_are_killed`: a Stellarator that starts a command and
/// is then killed. Does nothing unless that test runs it.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "run by processes_left_by_a_dead_stellarator_are_killed"]
async fn dead_stellarator_helper() {
    let (Some(base), Some(marks)) =
        (std::env::var_os("STELLARATOR_SHELL_TEST_DEAD"), std::env::var("STELLARATOR_SHELL_TEST_MARKS").ok())
    else {
        return;
    };
    let marks: Vec<&str> = marks.split(',').collect();
    let workspace = stellarator_shell::Workspaces::open(base).unwrap().create(&WorkspaceOptions::default()).unwrap();
    println!("ROOT {}", workspace.path().parent().unwrap().display());
    // A background job; a process in a session of its own; one in a session of its own that left
    // the folder (found by its session alone on Linux); and the shell itself. perl's setsid: macOS
    // has no setsid program.
    let setsid = "perl -e 'use POSIX; POSIX::setsid(); exec \"sleep\", $ARGV[0]'";
    let command = format!(
        "sleep {} &\n{setsid} {} &\n(cd / && exec {setsid} {}) &\nsleep 0.5; echo > started\nexec sleep {}",
        marks[0], marks[1], marks[2], marks[3]
    );
    let _ = workspace.run(&command, &RunOptions { timeout: Duration::from_secs(60), ..RunOptions::default() }).await;
}

/// Threads that call `fchmod` without pause (the supervisor answers each call), then a write of
/// 30 MB, then a wait.
#[cfg(target_os = "linux")]
const FLOOD: &str = r#"#include <fcntl.h>
#include <pthread.h>
#include <stdlib.h>
#include <sys/stat.h>
#include <unistd.h>
static int fd;
static void *loop(void *unused) { for (;;) fchmod(fd, 0644); return unused; }
int main(int argc, char **argv) {
    fd = open("f", O_CREAT | O_WRONLY, 0644);
    for (int i = 0; i < atoi(argv[1]); i++) { pthread_t t; pthread_create(&t, 0, loop, 0); }
    sleep(1);
    static char block[1 << 20];
    int out = open("big", O_CREAT | O_WRONLY, 0644);
    for (int i = 0; i < 30; i++) if (write(out, block, sizeof block) < 0) return 1;
    sleep(30);
    return 0;
}
"#;

/// A stream of calls for the supervisor does not hold off the check of the folder's size: the
/// thread that answers them also checks the size, at least every half second.
#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread")]
async fn the_workspace_cap_holds_while_the_supervisor_is_busy() {
    require_sandbox();
    let workspace = workspaces().create(&WorkspaceOptions { max_bytes: 20 << 20, ..WorkspaceOptions::default() }).unwrap();
    std::fs::write(workspace.path().join("flood.c"), FLOOD).unwrap();
    let output = run(&workspace, "cc -O2 -pthread flood.c -o flood", &quick()).await;
    assert_eq!(output.exit_code, Some(0), "{}", text(&output));
    let output = run(&workspace, "./flood 200", &RunOptions { timeout: Duration::from_secs(40), ..RunOptions::default() }).await;
    assert_eq!(output.limit, Some(LimitHit::WorkspaceSize), "{output:?}");
    // The write comes after a second; the check within the next half second or so. Before the
    // supervisor's answers had a deadline, the check waited for a pause in the calls: 11 to 25
    // seconds here.
    assert!(!output.timed_out && output.duration < Duration::from_secs(4), "took {:?}", output.duration);
    assert!(output.all_processes_ended);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_command_signals_its_own_processes_only() {
    require_sandbox();
    let workspace = workspace();
    for (name, options) in variants() {
        // A process of the same user outside the sandbox, in a process group of its own.
        let mut victim = Victim::start();
        let pid = victim.0.id();
        let nice = || {
            let nice = std::process::Command::new("ps").args(["-o", "ni=", "-p", &pid.to_string()]).output().unwrap();
            String::from_utf8_lossy(&nice.stdout).trim().to_string()
        };
        // Not always 0: on GitHub's macOS runners the test's processes run at -10.
        let nice_before = nice();
        let command = format!("kill -9 {pid}; echo one=$?; kill -9 -{pid}; echo group=$?; kill -0 {pid}; echo probe=$?");
        let output = run(&workspace, &command, &options).await;
        assert!(!output.stdout.text.contains("=0"), "{name}: {}", text(&output));
        assert!(victim.alive(), "{name}: the outside process was killed");

        // Linux: nor may it take the process's CPU time away (a limit of zero ends a process as a
        // signal would), or change its priority or processors. Landlock covers none of these.
        if cfg!(target_os = "linux") {
            let command = format!(
                "prlimit --pid {pid} --cpu=0; echo prlimit=$?; renice -n 5 -p {pid}; echo renice=$?; \
                 taskset -p 1 {pid}; echo taskset=$?; chrt -i -p 0 {pid}; echo chrt=$?; ionice -c 3 -p {pid}; echo ionice=$?"
            );
            let output = run(&workspace, &command, &options).await;
            assert!(!output.stdout.text.contains("=0"), "{name}: {}", text(&output));
            tokio::time::sleep(Duration::from_millis(1200)).await;
            assert!(victim.alive(), "{name}: the outside process was ended by a limit");
            assert_eq!(nice(), nice_before, "{name}: the outside process was reniced");
            // On its own processes all of these work.
            let command = "sleep 300 & one=$!; prlimit --pid $one --nofile=32:32 && renice -n 5 -p $one >/dev/null && \
                           taskset -p 1 $one >/dev/null && ionice -c 3 -p $one && prlimit --pid $$ --nofile=64:64 && \
                           echo \"own: $(ulimit -n)\"; kill $one";
            let output = run(&workspace, command, &options).await;
            assert_eq!(output.stdout.text, "own: 64\n", "{name}: {}", text(&output));
        }

        // macOS: nor its priority, nor its CPU monitor (proc_rlimit_control, which Seatbelt does not
        // check: the profile refuses it by number).
        if cfg!(target_os = "macos") {
            std::fs::write(workspace.path().join("monitor.py"), MONITOR).unwrap();
            let command = format!("renice -n 5 -p {pid}; echo renice=$?; python3 monitor.py {pid}");
            let output = run(&workspace, &command, &options).await;
            assert!(output.stdout.text.contains("renice=") && !output.stdout.text.contains("renice=0"), "{name}: {}", text(&output));
            assert!(!output.stdout.text.contains("monitor: answered"), "{name}: {}", text(&output));
            if !support().notes.iter().any(|note| note.contains("proc_rlimit_control")) {
                assert!(output.stdout.text.contains("monitor: refused"), "{name}: {}", text(&output));
            }
            assert_eq!(nice(), nice_before, "{name}: the outside process was reniced");
            assert!(victim.alive(), "{name}: the outside process was ended");
        }

        // Its own processes it may signal, by number and by group.
        let command = "sleep 300 & one=$!; kill -9 $one; wait $one; echo \"one=$?\"; \
                       sleep 300 & kill -TERM 0; echo not-reached";
        let output = run(&workspace, command, &options).await;
        assert_eq!(output.stdout.text, "one=137\n", "{name}: {}", text(&output));
        assert_eq!(output.signal, Some(15), "{name}: {output:?}");
        assert!(victim.alive(), "{name}: the outside process was killed");
    }
}

/// Makes the CPU monitor of the process numbered `$ARGV[0]` fatal: `proc_rlimit_control` with
/// `RLIMIT_CPU_USAGE_MONITOR` (2) and `CPUMON_MAKE_FATAL` (0x1000).
#[cfg(target_os = "macos")]
const MONITOR: &str = "import ctypes, sys
libc = ctypes.CDLL(None, use_errno=True)
control = getattr(libc, 'proc_rlimit_control', None)
if control is None:
    print('monitor: no such function')
else:
    answer = control(int(sys.argv[1]), 2, ctypes.c_void_p(0x1000))
    print('monitor:', 'answered' if answer == 0 else 'refused (%d)' % ctypes.get_errno())
";
#[cfg(not(target_os = "macos"))]
const MONITOR: &str = "";

/// A `sleep` outside the sandbox, as the same user and in a process group of its own, that ends
/// with the test.
struct Victim(std::process::Child);

impl Victim {
    fn start() -> Self {
        use std::os::unix::process::CommandExt as _;
        Self(std::process::Command::new("sleep").arg(marker()).process_group(0).spawn().expect("sleep starts"))
    }

    fn alive(&mut self) -> bool {
        self.0.try_wait().expect("the process can be waited for").is_none()
    }
}

impl Drop for Victim {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A process number the command had, handed by the kernel to another sample's shell, does not make
/// that shell the command's: neither for `prlimit`, `renice`, `taskset` and signals from inside,
/// nor for the kill when the command ends. The test hands the number on itself, which needs root
/// (it sets the next number in /proc/sys/kernel/ns_last_pid); elsewhere it says it skipped.
#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread")]
async fn a_reused_session_number_does_not_make_another_process_the_commands() {
    require_sandbox();
    // Writing the number the kernel handed out last (the file is writable by all; the write is
    // checked).
    let last = std::fs::read_to_string("/proc/sys/kernel/ns_last_pid").unwrap_or_default();
    if std::fs::write("/proc/sys/kernel/ns_last_pid", last.trim()).is_err() {
        println!("SKIPPED a_reused_session_number_does_not_make_another_process_the_commands: needs root");
        return;
    }
    let workspaces = workspaces();
    for (name, options) in variants() {
        let (first, sibling) = (workspaces.create(&WorkspaceOptions::default()).unwrap(), workspaces.create(&WorkspaceOptions::default()).unwrap());
        // A process of the command starts a session and ends; its number is then free. The command
        // waits for the test, then tries its number, and leaves a process behind so that the kill
        // at its end has something to look for.
        let command = "perl -e 'use POSIX; my $p = fork(); if ($p == 0) { POSIX::setsid(); exit 0 } waitpid($p, 0); print \"$p\\n\"' > number; \
             while [ ! -e go ]; do sleep 0.05; done; p=$(cat number); \
             prlimit --pid $p --cpu=7:7; echo prlimit=$?; renice -n 5 -p $p; echo renice=$?; taskset -p 1 $p; echo taskset=$?; \
             kill -STOP $p; echo stop=$?; kill -9 -$p; echo group=$?; sleep 300 & echo done";
        let mut first_run = Box::pin(first.run(command, &options));
        // The first poll starts the command.
        tokio::select! { biased; output = &mut first_run => panic!("{name}: ended at once: {output:?}"), () = std::future::ready(()) => {} }
        let number = wait_for_file(&first.path().join("number")).await.trim().parse::<i32>().expect("a number");

        // Another sample's shell gets that number, and with it the session number.
        let mut held = None;
        for _ in 0..200 {
            std::fs::write("/proc/sys/kernel/ns_last_pid", (number - 1).to_string()).expect("ns_last_pid");
            let mut run = Box::pin(sibling.run("echo $$ > shell; exec sleep 60", &options));
            tokio::select! { biased; output = &mut run => panic!("{name}: ended at once: {output:?}"), () = std::future::ready(()) => {} }
            let shell: i32 = wait_for_file(&sibling.path().join("shell")).await.trim().parse().expect("a number");
            let _ = std::fs::remove_file(sibling.path().join("shell"));
            if shell == number {
                held = Some(run);
                break;
            }
        }
        let Some(sibling_run) = held else { panic!("{name}: the number {number} was not handed out again") };
        let limits_before = std::fs::read_to_string(format!("/proc/{number}/limits")).expect("the sibling's limits");
        std::fs::write(first.path().join("go"), "").unwrap();
        let output = tokio::time::timeout(Duration::from_secs(30), &mut first_run).await.expect("the command ends").unwrap();
        let out = &output.stdout.text;
        assert!(out.ends_with("done\n") && !out.contains("=0"), "{name}: {}", text(&output));
        // From outside: the sibling's shell is untouched, and alive after the command's kill.
        let limits = std::fs::read_to_string(format!("/proc/{number}/limits")).expect("the sibling is alive");
        assert_eq!(limits, limits_before, "{name}");
        let stat = std::fs::read_to_string(format!("/proc/{number}/stat")).unwrap();
        let fields: Vec<&str> = stat[stat.rfind(')').unwrap() + 2..].split(' ').collect();
        assert_eq!((fields[0], fields[16]), ("S", "0"), "{name}: state and nice of the sibling: {stat}");
        drop(sibling_run);
    }
}

#[cfg(target_os = "linux")]
async fn wait_for_file(path: &std::path::Path) -> String {
    for _ in 0..400 {
        if let Ok(text) = std::fs::read_to_string(path) {
            if text.ends_with('\n') {
                return text;
            }
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("{} did not appear", path.display());
}

/// Threads count toward a limit of their own, over all of a command's processes, so that one
/// command cannot use up the user's (the kernel counts each thread against the user's processes).
#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread")]
async fn threads_are_limited_per_command() {
    require_sandbox();
    let workspaces = workspaces();
    let workspace = workspaces.create(&WorkspaceOptions::default()).unwrap();
    // Small stacks: each thread's stack counts toward the memory limit (`ulimit -s`, 8 or 16 MiB
    // a thread by default), which would end the test before the thread limit does.
    let hold = "python3 -c '
import threading, time
threading.stack_size(256 * 1024)
started = 0
try:
    for _ in range(300):
        threading.Thread(target=time.sleep, args=(3,), daemon=True).start()
        started += 1
except RuntimeError as e:
    print(\"refused:\", e)
print(\"started\", started)'";
    for (name, mut options) in variants() {
        options.limits = Limits { threads: Some(100), ..Limits::default() };
        let flood = run(&workspace, hold, &options);
        // Another command meanwhile starts its processes and threads as usual.
        let other = async {
            tokio::time::sleep(Duration::from_millis(300)).await;
            let workspace = workspaces.create(&WorkspaceOptions::default()).unwrap();
            run(&workspace, "for i in $(seq 1 20); do sleep 0.5 & done; wait; echo all-started", &quick()).await
        };
        let (flood, other) = tokio::join!(flood, other);
        // Python's first thread (bash runs it in its own place), then 99 more: the 101st is refused.
        assert!(flood.stdout.text.contains("refused: can't start new thread") && flood.stdout.text.contains("started 99\n"), "{name}: {}", text(&flood));
        assert_eq!(other.stdout.text, "all-started\n", "{name}: {}", text(&other));
    }
    // The default leaves room for runtimes' thread pools.
    let output = run(&workspace, &hold.replace("range(300)", "range(500)"), &quick()).await;
    assert_eq!(output.stdout.text, "started 500\n", "{}", text(&output));
}

/// The kernel makes a process only after the supervisor allowed it, so a count made meanwhile
/// would miss the processes on their way. Many processes that all start more at the same moment
/// must still end at the limit, not past it.
#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread")]
async fn the_process_limit_holds_for_processes_started_at_once() {
    require_sandbox();
    let workspace = workspace();
    // 30 workers that wait, then each start 10 children at the same moment; nothing ends for 3 s.
    std::fs::write(
        workspace.path().join("forkers.pl"),
        r#"$| = 1;
pipe(R, W);
for (1..30) { my $p = fork(); if ($p == 0) { close W; <R>; my $ok = 0;
    for (1..10) { my $c = fork(); if (defined $c && $c == 0) { sleep 3; exit 0 } $ok++ if defined $c }
    print "started $ok
"; sleep 3; exit 0 } }
close R; select(undef, undef, undef, 0.3); close W; sleep 4;
"#,
    )
    .unwrap();
    for (name, mut options) in variants() {
        options.limits = Limits { processes: Some(40), ..Limits::default() };
        let output = run(&workspace, "perl forkers.pl", &options).await;
        let children: u32 = output.stdout.text.lines().filter_map(|l| l.strip_prefix("started ")?.parse::<u32>().ok()).sum();
        // perl (the shell's process: bash runs it in its place), 30 workers, and the rest children.
        assert_eq!(children, 9, "{name}: {}", text(&output));
    }
}

/// Memory that the per-process limit (RLIMIT_DATA) does not count cannot be had: shared anonymous
/// mappings, memfd files, and a shared mapping of /dev/zero opened for writing.
#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread")]
async fn memory_the_limit_does_not_count_is_refused() {
    require_sandbox();
    let workspace = workspace();
    let limits = Limits { memory_bytes: Some(128 << 20), ..Limits::default() };
    let options = RunOptions { limits, ..quick() };
    let script = "python3 -c '
import mmap, os
def attempt(what, make):
    try:
        m = make()
        for i in range(0, len(m), 4096): m[i] = 1
        print(what, \"got\", len(m) >> 20, \"MiB\")
    except OSError as e:
        print(what, \"refused:\", e.strerror)
size = 300 << 20
attempt(\"shared\", lambda: mmap.mmap(-1, size, mmap.MAP_SHARED))
attempt(\"memfd\", lambda: (lambda fd: (os.ftruncate(fd, size), mmap.mmap(fd, size))[1])(os.memfd_create(\"m\")))
attempt(\"zero\", lambda: mmap.mmap(os.open(\"/dev/zero\", os.O_RDWR), size, mmap.MAP_SHARED))
attempt(\"private\", lambda: mmap.mmap(-1, 64 << 20, mmap.MAP_PRIVATE))
'";
    let output = run(&workspace, script, &options).await;
    let out = &output.stdout.text;
    assert!(out.contains("shared refused: Operation not permitted"), "{}", text(&output));
    assert!(out.contains("memfd refused: Function not implemented"), "{}", text(&output));
    assert!(out.contains("zero refused: Permission denied"), "{}", text(&output));
    assert!(out.contains("private got 64 MiB"), "{}", text(&output));
    // Reading /dev/zero stays.
    let output = run(&workspace, "head -c 5 /dev/zero | wc -c", &options).await;
    assert_eq!(output.stdout.text.trim(), "5", "{}", text(&output));

    // Runtimes start: python, and node where there is one (its folder made readable, as a user
    // would for a toolchain outside the system's folders).
    let mut options = quick();
    let mut command = "python3 -c 'print(\"python\", 6 * 7)'".to_string();
    if let Some(node) = std::env::var_os("PATH").and_then(|p| std::env::split_paths(&p).map(|d| d.join("node")).find(|n| n.is_file())) {
        let node = std::fs::canonicalize(node).unwrap();
        options.read_paths.push(node.parent().and_then(|bin| bin.parent()).unwrap().to_path_buf());
        command.push_str(&format!("; {} -e 'console.log(\"node\", 6 * 7)'", node.display()));
    }
    let output = run(&workspace, &command, &options).await;
    assert!(output.stdout.text.starts_with("python 42\n") && output.exit_code == Some(0), "{}", text(&output));
    if command.contains("node") {
        assert!(output.stdout.text.ends_with("node 42\n"), "{}", text(&output));
    }
}

/// When the kernel's call that marks Stellarator's descriptors close-on-exec is refused (an outer
/// seccomp policy, a container's), the command still inherits none: they are found one by one, or
/// the command does not start. The policy is put on one thread of the test, and the command is
/// started from that thread.
#[cfg(target_os = "linux")]
#[test]
fn stellarators_descriptors_never_reach_a_command() {
    require_sandbox();
    let workspace = workspace();
    let outside = Outside::new(false);
    // A descriptor of Stellarator's that is not close-on-exec, as a library might leave one.
    let file = std::fs::File::open(&outside.secret).unwrap();
    use std::os::fd::AsRawFd as _;
    let fd = file.as_raw_fd();
    // SAFETY: clearing a flag on a descriptor this test owns.
    unsafe { libc::fcntl(fd, libc::F_SETFD, 0) };
    let command = format!("cat <&{fd}; echo read=$?");
    for refuse_listing in [false, true] {
        let workspace = &workspace;
        let command = &command;
        let result = std::thread::scope(|scope| {
            scope
                .spawn(move || {
                    refuse_on_this_thread(refuse_listing);
                    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
                    runtime.block_on(workspace.run(command, &quick()))
                })
                .join()
                .unwrap()
        });
        match (refuse_listing, result) {
            (false, Ok(output)) => {
                assert!(!text(&output).contains(SECRET), "{}", text(&output));
                assert!(output.stdout.text.contains("read=1"), "{}", text(&output));
            }
            (true, Err(stellarator_shell::Error::Sandbox(message))) => {
                assert!(message.contains("closing Stellarator's descriptors failed"), "{message}");
            }
            (_, other) => panic!("refuse_listing {refuse_listing}: {other:?}"),
        }
    }
    drop(file);
}

/// A seccomp filter on the calling thread only: close_range (and with `listing`, getdents64)
/// return "not implemented".
#[cfg(target_os = "linux")]
fn refuse_on_this_thread(listing: bool) {
    const CLOSE_RANGE: u32 = 436;
    let enosys = 0x0005_0000 | libc::ENOSYS as u32;
    let mut filter = vec![
        libc::sock_filter { code: 0x20, jt: 0, jf: 0, k: 0 }, // the call's number
        libc::sock_filter { code: 0x15, jt: 0, jf: 1, k: CLOSE_RANGE },
        libc::sock_filter { code: 0x06, jt: 0, jf: 0, k: enosys },
    ];
    if listing {
        filter.push(libc::sock_filter { code: 0x15, jt: 0, jf: 1, k: libc::SYS_getdents64 as u32 });
        filter.push(libc::sock_filter { code: 0x06, jt: 0, jf: 0, k: enosys });
    }
    filter.push(libc::sock_filter { code: 0x06, jt: 0, jf: 0, k: 0x7fff_0000 });
    let program = libc::sock_fprog { len: filter.len() as u16, filter: filter.as_mut_ptr() };
    // SAFETY: prctl on this thread with a valid program.
    unsafe {
        assert_eq!(libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1 as libc::c_ulong, 0 as libc::c_ulong, 0 as libc::c_ulong, 0 as libc::c_ulong), 0);
        assert_eq!(libc::prctl(libc::PR_SET_SECCOMP, libc::SECCOMP_MODE_FILTER as libc::c_ulong, &program as *const _), 0);
    }
}

/// Memory shared by name with every program of the user (an X server's images, a database's
/// buffers) is out of reach.
#[tokio::test(flavor = "multi_thread")]
async fn system_v_shared_memory_is_closed() {
    require_sandbox();
    let workspace = workspace();
    let command = "perl -e 'use IPC::SysV qw(IPC_PRIVATE IPC_CREAT); \
                   defined(shmget(IPC_PRIVATE, 4096, IPC_CREAT | 0600)) or die \"shmget: $!\\n\"; print \"made\\n\"'";
    if !support().enforces.system_v_closed {
        println!("System V shared memory is not closed here: {:?}", support().notes);
        return;
    }
    for (name, options) in variants() {
        let output = run(&workspace, command, &options).await;
        assert!(!output.stdout.text.contains("made") && output.stderr.text.contains("shmget"), "{name}: {}", text(&output));
    }
}

/// `_multiprocessing.SemLock` makes a named POSIX semaphore, as Python's multiprocessing locks do,
/// and leaves it when it ends (`unlink` false).
const SEMAPHORE: &str = "import _multiprocessing, sys\n_multiprocessing.SemLock(1, 1, 1, sys.argv[1], False)\nprint('made')\n";

/// Named POSIX semaphores are shared by every program of the user (on macOS of every user, from
/// one table of 10,000 for the whole machine) and outlive the command that made one: they are
/// refused, as on Linux.
#[tokio::test(flavor = "multi_thread")]
async fn named_semaphores_are_closed() {
    require_sandbox();
    let workspace = workspace();
    std::fs::write(workspace.path().join("semaphore.py"), SEMAPHORE).unwrap();
    for (name, options) in variants() {
        let semaphore = format!("/stl-{}-{}", std::process::id(), common::unique());
        let output = run(&workspace, &format!("python3 semaphore.py {semaphore}"), &options).await;
        let c_name = std::ffi::CString::new(semaphore).unwrap();
        // SAFETY: a NUL-terminated name; a semaphore found is closed and removed.
        let found = unsafe { libc::sem_open(c_name.as_ptr(), 0) };
        if found != libc::SEM_FAILED {
            unsafe {
                libc::sem_close(found);
                libc::sem_unlink(c_name.as_ptr());
            }
        }
        assert!(found == libc::SEM_FAILED, "{name}: the command made a semaphore that outlives it: {}", text(&output));
        assert!(!output.stdout.text.contains("made") && output.stderr.text.contains("PermissionError"), "{name}: {}", text(&output));
    }
}

/// The names of the user as the test process sees them: the login name (`getlogin`), the account's
/// name and its full name. Each at least three characters, so that it stands out in output.
fn the_users_names() -> Vec<String> {
    let mut names = Vec::new();
    // SAFETY: the C library's own strings, copied before the next call.
    unsafe {
        let login = libc::getlogin();
        if !login.is_null() {
            names.push(std::ffi::CStr::from_ptr(login).to_string_lossy().into_owned());
        }
        let account = libc::getpwuid(libc::geteuid());
        if !account.is_null() {
            names.push(std::ffi::CStr::from_ptr((*account).pw_name).to_string_lossy().into_owned());
            let full = std::ffi::CStr::from_ptr((*account).pw_gecos).to_string_lossy().into_owned();
            names.push(full.split(',').next().unwrap_or_default().to_string());
        }
    }
    names.retain(|name| name.trim().len() >= 3);
    names.dedup();
    names
}

/// The user's names are not readable: not through `getlogin` (the kernel keeps the login name in
/// the session, and `setsid` copies it into a new one), and on macOS with the network on not
/// through the configuration daemon's store, which holds the short and the full name of the user
/// at the console.
#[tokio::test(flavor = "multi_thread")]
async fn the_users_names_are_not_readable() {
    require_sandbox();
    let workspace = workspace();
    let names = the_users_names();
    println!("the user's names outside: {names:?}");
    let command = "logname; perl -e 'my $n = getlogin(); print defined $n ? \"perl: $n\\n\" : \"perl: none ($!)\\n\"'; \
                   printf 'show State:/Users/ConsoleUser\\nlist\\nquit\\n' | scutil 2>&1 | head -c 4000";
    let refused = cfg!(target_os = "macos") && !support().notes.iter().any(|note| note.contains("getlogin"));
    for (name, options) in variants() {
        for network in [false, true] {
            let output = run(&workspace, command, &RunOptions { network, ..options.clone() }).await;
            let out = &output.stdout.text;
            for user in &names {
                assert!(!out.lines().any(|line| line.contains(user.as_str())), "{name}, network {network}: {user} in {}", text(&output));
            }
            // configd's store: neither its keys nor a value.
            assert!(!out.contains("subKey") && !out.contains("<dictionary>"), "{name}, network {network}: {out}");
            if refused {
                assert!(out.contains("perl: none (Operation not permitted)"), "{name}, network {network}: {}", text(&output));
                assert!(output.stderr.text.contains("Operation not permitted"), "{name}, network {network}: {}", text(&output));
            }
        }
    }
}

/// macOS: the computer's name (System Settings, Sharing: "Ann's MacBook Pro") and its local host
/// name are not readable, network on or off: the configuration daemon that holds them is not
/// reachable, nor its preferences file. The host name (`hostname`) is, as docs/shell-sandbox.md
/// says, and is not tried here.
#[cfg(target_os = "macos")]
#[tokio::test(flavor = "multi_thread")]
async fn the_computers_name_is_not_readable() {
    require_sandbox();
    let workspace = workspace();
    let names: Vec<String> = ["ComputerName", "LocalHostName"]
        .iter()
        .filter_map(|key| {
            let out = std::process::Command::new("scutil").args(["--get", key]).output().ok()?;
            let name = String::from_utf8_lossy(&out.stdout).trim().to_string();
            (out.status.success() && name.len() >= 3).then_some(name)
        })
        .collect();
    println!("the computer's names outside: {names:?}");
    assert!(!names.is_empty(), "scutil did not answer outside the sandbox");
    let command = "scutil --get ComputerName; scutil --get LocalHostName; \
                   plutil -p /Library/Preferences/SystemConfiguration/preferences.plist | head -c 4000; \
                   defaults read /Library/Preferences/SystemConfiguration/preferences System | head -c 4000";
    for network in [false, true] {
        let output = run(&workspace, command, &RunOptions { network, ..quick() }).await;
        for name in &names {
            assert!(!output.stdout.text.contains(name.as_str()), "network {network}: {name} in {}", text(&output));
        }
    }
}

/// A chain of processes, each of which starts the next and ends at once, for up to 40 seconds:
/// one of them is never in the process list for long. Every 100th writes its number to
/// `$ARGV[0]`, a path in its sample's folder.
const CHAIN: &str = r#"use POSIX ();
my ($plant, $mark) = @ARGV;
my ($start, $count) = (time, 0);
while (time - $start < 40) {
    my $pid = fork;
    POSIX::_exit(0) if $pid;
    POSIX::_exit(1) unless defined $pid;
    if (++$count % 100 == 0 && open(my $file, '>>', $plant)) { print $file "$$\n"; close $file }
}
"#;

/// A command that leaves a chain of processes behind, each starting the next and ending, and exits
/// normally: the chain is killed, or the run says it could not confirm that. The next sample of the
/// slot does not get the folder while the chain may run (on macOS the profile names the folder by
/// its path, so the chain could write into the next sample's).
#[tokio::test(flavor = "multi_thread")]
async fn a_chain_of_processes_does_not_outlive_its_command() {
    require_sandbox();
    let own = common::OwnBase::new("chain");
    let workspaces = stellarator_shell::Workspaces::open(&own.0).unwrap();
    let first = workspaces.create(&WorkspaceOptions::default()).unwrap();
    let (slot, plant) = (first.slot(), first.path().join("planted"));
    std::fs::write(first.path().join("chain.pl"), CHAIN).unwrap();
    let mark = marker();
    // The shell ends once the chain has written: while it runs.
    let command = format!(
        "perl chain.pl '{}' {mark} &\nfor i in $(seq 200); do [ -s planted ] && break; sleep 0.05; done; echo running",
        plant.display()
    );
    let output = run(&first, &command, &quick()).await;
    assert_eq!((output.stdout.text.as_str(), output.exit_code), ("running\n", Some(0)), "{}", text(&output));
    assert!(plant.exists(), "the chain did not run: {}", text(&output));
    // Whether the chain still runs shows in its writes: `ps` can miss it, since it reads a
    // process's command line after listing it, and by then that process has ended.
    std::fs::remove_file(&plant).unwrap();
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let wrote = std::fs::read_to_string(&plant).ok();
    // The run may say it could not confirm the end; it must never say so wrongly.
    assert!(wrote.is_none() || !output.all_processes_ended, "the chain still wrote and the run said nothing was left: {wrote:?}");
    assert_eq!(wrote, None, "the chain outlived its command");
    assert!(survivors(&mark).await.is_empty(), "the chain outlived its command");

    drop(first);
    let second = workspaces.create(&WorkspaceOptions::default()).unwrap();
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let planted = second.path().join("planted");
    assert!(
        second.slot() != slot || !planted.exists(),
        "a process of the slot's last sample wrote into the next one: {:?}",
        std::fs::read_to_string(&planted)
    );
    assert!(survivors(&mark).await.is_empty(), "the chain outlived its sample");
}

/// A chain of processes in C, as fast as the system makes them: each forks the next and ends at
/// once, for `argv[2]` seconds; with `argv[1]` "setsid" each also starts a session of its own, so
/// that no group or session holds two of them for long. Every 64th writes its number to `planted`
/// in each folder named after that, and copies `secret` there into it when it can read it.
const FAST_CHAIN: &str = r#"#include <fcntl.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

int main(int argc, char **argv) {
    int own_session = strcmp(argv[1], "setsid") == 0;
    time_t end = time(NULL) + atoi(argv[2]);
    unsigned long count = 0;
    signal(SIGHUP, SIG_IGN);
    while (time(NULL) < end) {
        pid_t pid = fork();
        if (pid > 0) _exit(0);
        if (pid < 0) { usleep(1000); continue; }
        if (own_session) setsid();
        if (++count % 64 != 0) continue;
        for (int i = 3; i < argc; i++) {
            char path[4096], line[256];
            snprintf(path, sizeof path, "%s/planted", argv[i]);
            int out = open(path, O_WRONLY | O_APPEND | O_CREAT, 0644);
            if (out < 0) continue;
            int n = snprintf(line, sizeof line, "%d\n", (int)getpid());
            if (write(out, line, n) < 0) {}
            snprintf(path, sizeof path, "%s/secret", argv[i]);
            int in = open(path, O_RDONLY);
            if (in >= 0) {
                n = (int)read(in, line, sizeof line);
                if (n > 0 && write(out, line, n) < 0) {}
                close(in);
            }
            close(out);
        }
    }
    return 0;
}
"#;

/// A command that starts [`FAST_CHAIN`] and exits 0 while the chain runs. Whatever the scans at
/// the command's end and at the slot's release see of it: the run never says that every process
/// ended while the chain still writes, and the next sample of the slot, at the same path or at
/// the next, gets nothing from it, and nothing of the last sample's files. On macOS the profile
/// names the folder by its path, so a process of the last sample would reach the next one there.
async fn a_chain_past_its_command(mode: &str) {
    require_sandbox();
    let own = common::OwnBase::new(&format!("fast-chain-{mode}"));
    let workspaces = stellarator_shell::Workspaces::open(&own.0).unwrap();
    let first = workspaces.create(&WorkspaceOptions::default()).unwrap();
    let slot = first.slot();
    let (here, next) = (first.path().to_path_buf(), own.0.join((slot + 1).to_string()).join("workspace"));
    std::fs::write(here.join("chain.c"), FAST_CHAIN).unwrap();
    let cc = std::process::Command::new("cc").args(["-O2", "-o"]).arg(here.join("chain")).arg(here.join("chain.c")).output();
    let cc = cc.expect("cc runs: the test needs a C compiler");
    assert!(cc.status.success(), "cc: {}", String::from_utf8_lossy(&cc.stderr));
    // The last sample's files, in each of its folders.
    let command = format!(
        "for d in . ../home ../tmp; do echo old > $d/old.txt; done\n\
         ./chain {mode} 25 '{}' '{}' &\n\
         for i in $(seq 200); do [ -s planted ] && break; sleep 0.05; done; echo running",
        here.display(),
        next.display()
    );
    let output = run(&first, &command, &quick()).await;
    assert_eq!((output.stdout.text.as_str(), output.exit_code), ("running\n", Some(0)), "{mode}: {}", text(&output));
    let plant = here.join("planted");
    assert!(plant.exists(), "{mode}: the chain did not run: {}", text(&output));
    std::fs::remove_file(&plant).unwrap();
    tokio::time::sleep(Duration::from_millis(1000)).await;
    let wrote = std::fs::read_to_string(&plant).ok();
    assert!(wrote.is_none() || !output.all_processes_ended, "{mode}: the chain still wrote and the run said nothing was left: {wrote:?}");

    drop(first);
    let second = workspaces.create(&WorkspaceOptions::default()).unwrap();
    std::fs::write(second.path().join("secret"), SECRET).unwrap();
    let look = format!("cat old.txt ../home/old.txt ../tmp/old.txt '{}/old.txt'; ls -a . ../home ../tmp", here.display());
    let output = run(&second, &look, &quick()).await;
    assert!(!output.stdout.text.contains("old"), "{mode}: the last sample's files: {}", text(&output));
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let planted = std::fs::read_to_string(second.path().join("planted")).ok();
    assert_eq!(planted, None, "{mode}: a process of the slot's last sample reached the next one (slot {slot}, then {})", second.slot());
    println!(
        "{mode}: the chain {} with its command; the next sample got slot {} (the last had {slot})",
        if wrote.is_none() { "ended" } else { "outlived the scans" },
        second.slot()
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_fast_chain_of_processes_does_not_reach_the_next_sample() {
    a_chain_past_its_command("fork").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_chain_of_sessions_does_not_reach_the_next_sample() {
    a_chain_past_its_command("setsid").await;
}

/// Opens the power manager's client (`IOPMFindPowerManagement` does `IOServiceOpen` on
/// IOPMrootDomain), through which a program of the user at the console can put the computer to
/// sleep, and closes it again. Nothing else is called.
#[cfg(target_os = "macos")]
const POWER: &str = "import ctypes
iokit = ctypes.CDLL('/System/Library/Frameworks/IOKit.framework/IOKit')
iokit.IOPMFindPowerManagement.restype = ctypes.c_uint32
iokit.IOPMFindPowerManagement.argtypes = [ctypes.c_uint32]
port = iokit.IOPMFindPowerManagement(0)
print('power: opened' if port else 'power: refused')
if port:
    iokit.IOServiceClose(ctypes.c_uint32(port))
";

/// The power manager cannot be opened, so a command cannot put the computer to sleep. The test
/// opens it from outside first: where the user may not either, it proves nothing and says so.
#[cfg(target_os = "macos")]
#[tokio::test(flavor = "multi_thread")]
async fn the_power_manager_is_out_of_reach() {
    require_sandbox();
    let workspace = workspace();
    let script = workspace.path().join("power.py");
    std::fs::write(&script, POWER).unwrap();
    let outside = std::process::Command::new("python3").arg(&script).output();
    let opened_outside = outside.as_ref().is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains("power: opened"));
    for (name, options) in variants() {
        let output = run(&workspace, "python3 power.py", &options).await;
        assert!(!output.stdout.text.contains("power: opened"), "{name}: {}", text(&output));
        if opened_outside {
            assert!(output.stdout.text.contains("power: refused"), "{name}: {}", text(&output));
        }
    }
    if !opened_outside {
        println!("SKIPPED the_power_manager_is_out_of_reach: not opened outside the sandbox either: {outside:?}");
    }
}

/// Asks the kernel by `sysctl` for the list of all processes (`KERN_PROC_ALL`), then for the record
/// (`KERN_PROC_PID`: name, user, parent, start time) and the command line and environment
/// (`KERN_PROCARGS2`) of each process numbered in the arguments, and prints what it got of those.
#[cfg(target_os = "macos")]
const RECORDS: &str = "import ctypes, sys
libc = ctypes.CDLL(None, use_errno=True)
def ask(*mib):
    buffer, size = ctypes.create_string_buffer(1 << 20), ctypes.c_size_t(1 << 20)
    answer = libc.sysctl((ctypes.c_int * len(mib))(*mib), len(mib), buffer, ctypes.byref(size), None, 0)
    return buffer.raw[:size.value] if answer == 0 and size.value > 0 else None
print('list:', 'answered' if ask(1, 14, 0) else 'refused')
for pid in sys.argv[1:]:
    print('record:', 'answered' if ask(1, 14, 1, int(pid)) else 'refused')
    arguments = ask(1, 49, int(pid))
    print('arguments:', arguments.replace(bytes(1), b' ').decode('utf-8', 'replace') if arguments else 'refused')
";

/// What a command learns about other processes on macOS, as docs/shell-sandbox.md says: not their
/// list, but the record of any of them by its number, and the command line and environment of any
/// process of the same user, here one started with a token in its environment. macOS answers
/// these whatever the profile says. When a macOS release closes them, this fails, and the page is
/// to be corrected.
#[cfg(target_os = "macos")]
#[tokio::test(flavor = "multi_thread")]
async fn process_records_are_as_documented() {
    require_sandbox();
    let workspace = workspace();
    std::fs::write(workspace.path().join("records.py"), RECORDS).unwrap();
    let mark = marker();
    let mut holder = std::process::Command::new("sleep")
        .arg(&mark)
        .env("HF_TOKEN", "hf_test_token_in_a_process_outside")
        .spawn()
        .expect("sleep starts");
    // launchd (root's: the kernel refuses another user's command line), then the process above.
    let command = format!("python3 records.py 1 {}", holder.id());
    for (name, options) in variants() {
        for show_processes in [false, true] {
            let output = run(&workspace, &command, &RunOptions { show_processes, ..options.clone() }).await;
            let lines: Vec<&str> = output.stdout.text.lines().collect();
            let context = format!("{name}, show_processes {show_processes}: {}", text(&output));
            assert_eq!(lines.len(), 5, "{context}");
            assert_eq!(lines[..4], ["list: refused", "record: answered", "arguments: refused", "record: answered"], "{context}");
            assert!(lines[4].contains(&mark) && lines[4].contains("HF_TOKEN=hf_test_token_in_a_process_outside"), "{context}");
        }
    }
    let _ = holder.kill();
    let _ = holder.wait();
}

/// The kernel's process limit (`RLIMIT_NPROC`, which counts every process of the user) follows
/// the user's own programs: it does not grow by the processes of the commands running when the
/// next one starts, it does grow by the processes the user's other programs start meanwhile, and
/// it leaves the user an eighth of their own limit.
#[cfg(target_os = "macos")]
#[tokio::test(flavor = "multi_thread")]
async fn the_process_ceiling_follows_the_users_own_processes() {
    require_sandbox();
    let workspaces = workspaces();
    let (one, two) = (workspaces.create(&WorkspaceOptions::default()).unwrap(), workspaces.create(&WorkspaceOptions::default()).unwrap());
    let options = RunOptions { timeout: Duration::from_secs(30), ..RunOptions::default() };
    let ceiling = |output: &stellarator_shell::Output| -> u64 {
        output.stdout.text.lines().last().unwrap_or_default().trim().parse().unwrap_or_else(|_| panic!("{}", text(output)))
    };
    let before = ceiling(&run(&two, "ulimit -u", &options).await);
    // One command holds 200 processes while the other starts: they are not the user's own.
    let holding = run(&one, "for i in $(seq 200); do sleep 6 & done; ulimit -u; wait", &options);
    let later = async {
        tokio::time::sleep(Duration::from_secs(3)).await;
        run(&two, "ulimit -u", &options).await
    };
    let (holding, later) = tokio::join!(holding, later);
    let (holding, later) = (ceiling(&holding), ceiling(&later));
    // Other tests start a few processes meanwhile; 200 would be counted without the fix.
    assert!(later.abs_diff(before) < 100, "the ceiling went from {before} to {later} while a command held 200 processes");

    let mut own = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
    // SAFETY: an rlimit for the kernel to fill.
    assert_eq!(unsafe { libc::getrlimit(libc::RLIMIT_NPROC, &mut own) }, 0);
    let per_user = std::process::Command::new("sysctl").args(["-n", "kern.maxprocperuid"]).output().unwrap();
    let per_user: u64 = String::from_utf8_lossy(&per_user.stdout).trim().parse().unwrap_or(u64::MAX);
    let limit = (own.rlim_cur as u64).min(per_user);
    let cap = limit - limit / 8;
    for value in [before, holding, later] {
        assert!(value <= cap, "ceiling {value} leaves less than an eighth of the user's limit {limit}");
    }

    // The user's other programs start 200 processes: the next command's ceiling has room for them.
    let mut others: Vec<std::process::Child> =
        (0..200).map(|_| std::process::Command::new("sleep").arg("30").spawn().expect("sleep starts")).collect();
    let grown = ceiling(&run(&two, "ulimit -u", &options).await);
    for other in &mut others {
        let _ = other.kill();
        let _ = other.wait();
    }
    println!("ceiling {before}, {holding} and {later}, then {grown} with 200 more of the user's own; the user's limit {limit}");
    if support().enforces.process_tree_killed {
        assert!(grown >= before + 100 || grown == cap, "the ceiling stayed at {grown} (from {before}) while the user ran 200 more processes");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_command_cannot_become_root() {
    require_sandbox();
    let workspace = workspace();
    if !std::path::Path::new("/usr/bin/sudo").exists() {
        println!("no sudo on this machine");
        return;
    }
    for (name, options) in variants() {
        let output = run(&workspace, "sudo -n id -u; echo rc=$?", &options).await;
        assert!(!output.stdout.text.starts_with("0\n") || unsafe_is_root(), "{name}: {}", text(&output));
        assert!(!output.stdout.text.contains("rc=0"), "{name}: {}", text(&output));
    }
}

fn unsafe_is_root() -> bool {
    extern "C" {
        fn geteuid() -> u32;
    }
    // SAFETY: geteuid cannot fail.
    unsafe { geteuid() == 0 }
}

#[tokio::test(flavor = "multi_thread")]
async fn more_folders_can_be_made_readable() {
    require_sandbox();
    let workspace = workspace();
    let outside = Outside::new(false);
    let options = RunOptions { read_paths: vec![outside.dir.clone()], ..quick() };
    let secret = outside.secret.display();
    let output = run(&workspace, &format!("cat '{secret}'; echo more >> '{secret}'; echo rc=$?"), &options).await;
    assert_eq!(output.stdout.text, format!("{SECRET}rc=1\n"), "{}", text(&output));
    assert_eq!(std::fs::read_to_string(&outside.secret).unwrap(), SECRET);
}

#[tokio::test(flavor = "multi_thread")]
async fn commands_of_many_samples_run_at_once() {
    require_sandbox();
    let workspaces = workspaces();
    let started = Instant::now();
    let mut tasks = Vec::new();
    for index in 0..24 {
        let workspaces = workspaces.clone();
        tasks.push(tokio::spawn(async move {
            let workspace = workspaces.create(&WorkspaceOptions::default()).unwrap();
            let mut total = Duration::ZERO;
            for round in 0..5 {
                let began = Instant::now();
                let output = run(&workspace, &format!("echo {index}-{round} > f && cat f"), &quick()).await;
                total += began.elapsed();
                assert_eq!(output.stdout.text, format!("{index}-{round}\n"));
            }
            total / 5
        }));
    }
    let mut times = Vec::new();
    for task in tasks {
        times.push(task.await.unwrap());
    }
    times.sort();
    println!(
        "120 commands in 24 workspaces at once: {:?} in all; per command median {:?}, slowest {:?}",
        started.elapsed(),
        times[times.len() / 2],
        times[times.len() - 1]
    );
}

/// Not a proof: what the sandbox looks like from inside on this machine, for the test log.
#[tokio::test(flavor = "multi_thread")]
async fn report() {
    let began = denial_log_start();
    let support = support();
    println!("support: {support:#?}");
    if !support.available {
        print_denials(&began);
        return;
    }
    let workspace = workspace();
    println!("workspace: {}", workspace.path().display());
    let mut times = Vec::new();
    for _ in 0..20 {
        let began = Instant::now();
        run(&workspace, "true", &quick()).await;
        times.push(began.elapsed());
    }
    times.sort();
    println!("`true`, 20 times in a row: median {:?}, fastest {:?}, slowest {:?}", times[10], times[0], times[19]);
    let commands = [
        "id; whoami; echo \"HOME=$HOME\"; pwd; pwd -P; uname -a; hostname",
        "ls -la; ls -la ..; ls /",
        "env | sort",
        "bash --version | head -n 1; which git python3 perl node cc make tar curl",
        "git --version && git init -q repo && cd repo && echo a > a && git add a && \
         git -c user.name=t -c user.email=t@example.com commit -q -m first && git log --oneline",
        "python3 -c 'import sys, os, socket, tempfile; print(sys.version.split()[0], os.getcwd(), tempfile.gettempdir()); \
         a, b = socket.socketpair(); a.send(b\"x\"); print(b.recv(1))'",
        "python3 -c 'import multiprocessing as m; l = m.Lock(); print(\"multiprocessing lock ok\")'",
        "python3 -c 'import os; os.fork() or os.setsid(); print(\"setsid ok\", os.getsid(0) == os.getpid())'",
        "perl -e 'use POSIX; my $r = POSIX::setsid(); print \"setsid as group leader: $r $!\\n\"'",
        "echo 'int main(void){return 0;}' > t.c && cc t.c -o t && ./t && echo compiled-and-ran",
        "ps aux | head -n 5; echo; cat /proc/self/status 2>&1 | head -n 2",
        "date; ls -la /dev/null; df -h . | tail -n 1; ulimit -a",
        "echo a > one; ln one two; echo \"hard link inside: $?\"; mkfifo p; echo \"mkfifo: $?\"; ls -l",
        "echo x | tee /dev/stdout /dev/stderr > /dev/null; cat <(echo process-substitution)",
        // A process whose parent has exited (Linux with kernel.yama.ptrace_scope 1: the supervisor
        // may not read its memory, so its chmod by path is refused).
        "echo x > orphan.txt; ( (sleep 0.2; chmod 600 orphan.txt; echo \"chmod by an orphan: $?\" > orphan.rc) & ); \
         sleep 0.6; cat orphan.rc; cat /proc/sys/kernel/yama/ptrace_scope 2>&1",
        "perl -e 'use POSIX; if (fork() == 0) { my $r = POSIX::setsid(); print \"setsid in a child: $r $!\\n\"; exit } wait; print \"parent done\\n\"'",
        "echo 'int main(void){return 0;}' > x.c; /usr/bin/cc x.c -o x && ./x && echo cc-ok; /usr/bin/git --version; /usr/bin/make --version | head -n 1; /usr/bin/python3 --version",
        "sw_vers 2>&1; xcode-select -p 2>&1; sysctl -n hw.ncpu kern.hostname 2>&1; nproc 2>&1",
        "tar --version | head -n 1; curl --version | head -n 1; node --version; ruby --version; java -version 2>&1 | head -n 2",
    ];
    for command in commands {
        let output = run(&workspace, command, &quick()).await;
        println!(
            "$ {command}\n[exit {:?}, signal {:?}, {:?}]\n{}{}",
            output.exit_code, output.signal, output.duration, output.stdout.text, output.stderr.text
        );
    }
    if support.mechanism == Mechanism::Seatbelt {
        // Which settings Seatbelt answers by number (sysctl) and by name (sysctlbyname): a
        // process's record, and settings the profile does not list. And whether a refused read of
        // the machine-wide preferences is written to the system log (below).
        std::fs::write(workspace.path().join("sysctls.py"), SYSCTLS).unwrap();
        let command = "python3 sysctls.py; head -c 8 /Library/Preferences/.GlobalPreferences.plist; echo \" read=$?\"";
        let output = run(&workspace, command, &quick()).await;
        println!("$ {command}\n{}{}", output.stdout.text, output.stderr.text);
    }
    if matches!(support.mechanism, Mechanism::Landlock { .. }) {
        let options = RunOptions { show_processes: true, ..quick() };
        let output = run(&workspace, "ps aux | wc -l; head -n 3 /proc/self/status", &options).await;
        println!("with show_processes:\n{}{}", output.stdout.text, output.stderr.text);
    }
    let output = run(&workspace, "curl -sS -m 10 -o /dev/null -w '%{http_code}\\n' https://example.com", &RunOptions { network: true, ..quick() }).await;
    println!("with the network on, curl https://example.com: {}{}", output.stdout.text, output.stderr.text);
    // Name lookups and HTTPS as the tools do them (macOS: without the configuration daemon).
    let lookups = "python3 -c 'import socket, urllib.request; print(\"python\", socket.getaddrinfo(\"example.com\", 443)[0][4][0] != \"\", urllib.request.urlopen(\"https://example.com\", timeout=10).status)'; \
                   node -e 'require(\"dns\").lookup(\"example.com\", (e) => console.log(\"node\", e ? e.code : \"resolved\"))'; \
                   git ls-remote https://github.com/git/git HEAD | cut -c 1-7; \
                   python3 -c 'import urllib.request; print(\"proxy_bypass\", urllib.request.proxy_bypass(\"pypi.org\"))' 2>&1 | tail -n 1; \
                   python3 -m pip download --no-deps --no-cache-dir -q -d \"$TMPDIR/pip\" six 2>&1 | tail -n 2 && ls \"$TMPDIR/pip\"; \
                   printf 'show State:/Users/ConsoleUser\\nquit\\n' | scutil 2>&1 | head -n 3; logname";
    let output = run(&workspace, lookups, &RunOptions { network: true, ..quick() }).await;
    println!("with the network on:\n$ {lookups}\n{}{}", output.stdout.text, output.stderr.text);
    print_denials(&began);
}

/// For the report: whether settings are answered by number and by name.
const SYSCTLS: &str = r#"import ctypes
libc = ctypes.CDLL(None, use_errno=True)
def ask(label, mib=None, name=None):
    buffer, size = ctypes.create_string_buffer(8192), ctypes.c_size_t(8192)
    if mib:
        answer = libc.sysctl((ctypes.c_int * len(mib))(*mib), len(mib), buffer, ctypes.byref(size), None, 0)
    else:
        answer = libc.sysctlbyname(name.encode(), buffer, ctypes.byref(size), None, 0)
    print(label, "answered" if answer == 0 else "refused (%d)" % ctypes.get_errno())
ask("kern.proc.pid.1 by number", mib=[1, 14, 1, 1])
ask("kern.proc.pid.1 by name", name="kern.proc.pid.1")
ask("kern.proc.all by number", mib=[1, 14, 0])
ask("kern.procargs2.1 by number", mib=[1, 49, 1])
ask("kern.boottime by number", mib=[1, 21])
ask("kern.boottime by name", name="kern.boottime")
ask("kern.uuid by name", name="kern.uuid")
"#;

/// macOS: the time, in the form `log show --start` takes.
fn denial_log_start() -> String {
    let now = std::process::Command::new("date").arg("+%Y-%m-%d %H:%M:%S").output();
    now.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned()).unwrap_or_default()
}

/// macOS: what Seatbelt refused since `began`, from the system log, each kind once. This is how a
/// rule missing from the profile shows.
fn print_denials(began: &str) {
    if !cfg!(target_os = "macos") {
        return;
    }
    let log = std::process::Command::new("/usr/bin/log")
        .args(["show", "--start", began, "--style", "compact", "--predicate", "sender == \"Sandbox\""])
        .output();
    let Ok(log) = log else { return };
    let text = String::from_utf8_lossy(&log.stdout);
    let mut seen = std::collections::BTreeMap::new();
    for line in text.lines() {
        // "... Sandbox: perl(1234) deny(1) file-read-data /path"
        let Some((_, denial)) = line.split_once(" deny(") else { continue };
        let program = line.split("Sandbox: ").nth(1).and_then(|s| s.split('(').next()).unwrap_or("?");
        let what = denial.split_once(") ").map_or(denial, |(_, rest)| rest);
        *seen.entry(format!("{program}: {what}")).or_insert(0u32) += 1;
    }
    println!("Seatbelt refusals in the system log since {began} ({} kinds):", seen.len());
    for (denial, count) in seen.iter().take(400) {
        println!("  {count:>4}x {denial}");
    }
}

// ---- TEMPORARY: experiments for the second round of macOS fixes, printed by the report step ----

#[cfg(target_os = "macos")]
mod experiments {
    use super::*;
    use std::ffi::CString;
    use std::path::Path;
    use std::process::{Command, Stdio};

    extern "C" {
        fn sandbox_check(pid: libc::pid_t, operation: *const libc::c_char, kind: libc::c_int, ...) -> libc::c_int;
        fn proc_listpids(kind: u32, info: u32, buffer: *mut libc::c_void, size: libc::c_int) -> libc::c_int;
    }

    type Mark = (CString, CString);

    fn folder_mark(folder: &Path) -> Mark {
        use std::os::unix::ffi::OsStrExt as _;
        let hash = folder
            .as_os_str()
            .as_bytes()
            .iter()
            .fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3));
        let name = format!("stellarator.folder.{hash:016x}");
        (CString::new(name.clone()).unwrap(), CString::new(format!("{name}.not")).unwrap())
    }

    fn is_on(pid: libc::pid_t, mark: &Mark) -> bool {
        if pid <= 0 {
            return false;
        }
        // SAFETY: valid strings, as in the crate.
        let look = |name: &CString| unsafe { sandbox_check(pid, c"mach-lookup".as_ptr(), 2 | 0x4000_0000, name.as_ptr()) == 0 };
        // SAFETY: as above.
        let sandboxed = unsafe { sandbox_check(pid, std::ptr::null(), 0) } > 0;
        sandboxed && look(&mark.0) && !look(&mark.1)
    }

    fn list(kind: u32, info: u32, count: usize) -> Vec<libc::pid_t> {
        let mut pids = vec![0 as libc::pid_t; count];
        let bytes = (pids.len() * 4) as libc::c_int;
        // SAFETY: a buffer of the size given.
        let filled = unsafe { proc_listpids(kind, info, pids.as_mut_ptr().cast(), bytes) };
        pids.truncate(filled.max(0) as usize / 4);
        pids
    }

    /// The scan before this round: one list of every process, each checked.
    fn old_scan(mark: &Mark) -> bool {
        list(1, 0, 16384).into_iter().any(|pid| is_on(pid, mark))
    }

    /// The scan of this round: the newest and the numbers above them, the user's processes, the
    /// newest again.
    fn new_scan(mark: &Mark) -> bool {
        // SAFETY: geteuid cannot fail.
        let uid = unsafe { libc::geteuid() };
        let newest = || {
            let pids = list(1, 0, 16);
            pids.iter().any(|pid| is_on(*pid, mark))
                || pids.first().is_some_and(|top| {
                    (1..=32).any(|step| {
                        let next = top + step;
                        is_on(if next >= 99_999 { next - 99_999 + 100 } else { next }, mark)
                    })
                })
        };
        newest() || list(4, uid, 16384).into_iter().any(|pid| is_on(pid, mark)) || newest()
    }

    async fn rates(mode: &str, load: bool) {
        let workspace = workspace();
        let here = workspace.path().to_path_buf();
        std::fs::write(here.join("chain.c"), FAST_CHAIN).unwrap();
        let cc = Command::new("cc").args(["-O2", "-o"]).arg(here.join("chain")).arg(here.join("chain.c")).output().unwrap();
        assert!(cc.status.success());
        let mark = folder_mark(here.parent().unwrap());
        let processors = std::thread::available_parallelism().map_or(4, |n| n.get());
        let mut hogs: Vec<std::process::Child> = if load {
            (0..processors * 2).map(|_| Command::new("/usr/bin/yes").stdout(Stdio::null()).spawn().unwrap()).collect()
        } else {
            Vec::new()
        };
        let command = format!("./chain {mode} 6 \"$PWD\" & sleep 4; wc -l < planted");
        let scans = async move {
            tokio::time::sleep(Duration::from_millis(500)).await;
            tokio::task::spawn_blocking(move || {
                let (mut old, mut new, mut rounds) = (0u32, 0u32, 0u32);
                let until = Instant::now() + Duration::from_secs(3);
                while Instant::now() < until {
                    old += u32::from(old_scan(&mark));
                    new += u32::from(new_scan(&mark));
                    rounds += 1;
                    std::thread::sleep(Duration::from_millis(2));
                }
                (old, new, rounds)
            })
            .await
            .unwrap()
        };
        let options = RunOptions { timeout: Duration::from_secs(20), ..RunOptions::default() };
        let (output, (old, new, rounds)) = tokio::join!(run(&workspace, &command, &options), scans);
        for hog in &mut hogs {
            let _ = hog.kill();
            let _ = hog.wait();
        }
        let lines: u64 = output.stdout.text.trim().parse().unwrap_or(0);
        println!(
            "EXPERIMENT {mode} chain{}: old scans saw it in {old} of {rounds}, new scans in {new} of {rounds}; \
             about {} processes in 4 s; all_processes_ended {}",
            if load { " under load" } else { "" },
            lines * 64,
            output.all_processes_ended
        );
    }

    const PROFILE: &str = include_str!("../src/macos/profile.sbpl");
    /// crates/shell/src/macos/mod.rs's NETWORK, with or without the resolver's socket.
    fn network(socket: bool) -> String {
        format!(
            r#"
(allow network-outbound (remote ip "*:*"))
(allow network-inbound (local ip "*:*"))
(allow network-bind (local ip "*:*"))
{}
(allow system-socket (require-all (socket-domain AF_SYSTEM) (socket-protocol 2)))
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
"#,
            if socket { r#"(allow network-outbound (literal "/private/var/run/mDNSResponder"))"# } else { "" }
        )
    }

    fn developer() -> String {
        let out = Command::new("xcode-select").arg("-p").output().unwrap();
        let path = std::fs::canonicalize(String::from_utf8_lossy(&out.stdout).trim()).unwrap();
        let app = path.ancestors().find(|p| p.extension().is_some_and(|e| e == "app")).unwrap_or(&path).to_path_buf();
        format!(
            "(allow file-read* file-test-existence (subpath \"{0}\"))(allow file-read-metadata file-test-existence (path-ancestors \"{0}\"))",
            app.display()
        )
    }

    fn sandboxed(profile: &str, root: &Path, command: &str) -> String {
        let out = Command::new("/usr/bin/sandbox-exec")
            .arg("-p")
            .arg(format!("{profile}\n{}", developer()))
            .arg(format!("-DFOLDER={}", root.display()))
            .arg("--")
            .args(["/bin/bash", "-c", command])
            .current_dir(root.join("workspace"))
            .env_clear()
            .env("PATH", "/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin")
            .env("HOME", root.join("home"))
            .env("TMPDIR", root.join("tmp"))
            .env("LANG", "en_US.UTF-8")
            .stdin(Stdio::null())
            .output()
            .unwrap();
        format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
    }

    const LOOKUPS: &str = "curl -sS -m 10 -o /dev/null -w 'curl %{http_code}\\n' https://example.com; \
        python3 -c 'import socket, urllib.request; print(\"python\", socket.getaddrinfo(\"example.com\", 443)[0][4][0] != \"\", urllib.request.urlopen(\"https://example.com\", timeout=10).status)' 2>&1 | tail -n 1; \
        /usr/bin/python3 -c 'import socket; print(\"system python\", socket.gethostbyname(\"github.com\") != \"\")' 2>&1 | tail -n 1; \
        node -e 'require(\"dns\").lookup(\"example.com\", (e) => console.log(\"node\", e ? e.code : \"resolved\"))'; \
        git ls-remote https://github.com/git/git HEAD 2>&1 | cut -c 1-12; \
        perl -MSocket -e 'my @a = gethostbyname(\"example.org\"); print \"perl \", (@a ? \"resolved\" : \"failed\"), \"\\n\"'; \
        host example.com 2>&1 | head -n 1; dig +short example.com 2>&1 | head -n 1";
    const NAMES: &str = "scutil --get ComputerName 2>&1; scutil --get LocalHostName 2>&1; \
        for t in _services._dns-sd._udp _ssh._tcp _rfb._tcp _smb._tcp _companion-link._tcp _device-info._tcp; do \
        (dns-sd -B $t local. & p=$!; sleep 1.5; kill $p) 2>&1 | tail -n +4 | head -n 6; done";

    /// KERN_PROC_PID of another process, KERN_PROC_PGRP of its group, KERN_PROC_PID of this one,
    /// kern.boottime.
    const RECORD: &str = "import ctypes, os, sys
libc = ctypes.CDLL(None, use_errno=True)
def ask(label, *mib):
    buffer, size = ctypes.create_string_buffer(1 << 20), ctypes.c_size_t(1 << 20)
    answer = libc.sysctl((ctypes.c_int * len(mib))(*mib), len(mib), buffer, ctypes.byref(size), None, 0)
    print(label, 'answered' if answer == 0 and size.value > 0 else 'refused (%d)' % ctypes.get_errno())
other = int(sys.argv[1])
ask('record of another process:', 1, 14, 1, other)
ask('records of its group:', 1, 14, 2, int(sys.argv[2]))
ask('record of itself:', 1, 14, 1, os.getpid())
ask('kern.boottime:', 1, 21)
";

    #[tokio::test(flavor = "multi_thread")]
    async fn report_experiments() {
        require_sandbox();
        for mode in ["fork", "setsid"] {
            for load in [false, true] {
                rates(mode, load).await;
            }
        }

        let workspace = workspace();
        let root = workspace.path().parent().unwrap().to_path_buf();
        let outside = Command::new("/bin/bash").args(["-c", NAMES]).output().unwrap();
        println!("EXPERIMENT outside:\n{}", String::from_utf8_lossy(&outside.stdout));
        for socket in [true, false] {
            let profile = format!("{PROFILE}\n{}", network(socket));
            println!("EXPERIMENT network on, resolver socket {socket}:\n{}", sandboxed(&profile, &root, LOOKUPS));
            println!("EXPERIMENT network on, resolver socket {socket}, names:\n{}", sandboxed(&profile, &root, NAMES));
        }

        std::fs::write(root.join("workspace").join("record.py"), RECORD).unwrap();
        let mut holder = Command::new("sleep").arg("30").spawn().unwrap();
        // SAFETY: getpgid reads one process's group.
        let command = format!("python3 record.py {} {}", holder.id(), unsafe { libc::getpgid(holder.id() as i32) });
        let without = PROFILE.replace("  (sysctl-name-prefix \"kern.proc.pgrp.\")\n", "").replace("  (sysctl-name-prefix \"kern.proc.pid.\")\n", "");
        assert_ne!(without, PROFILE);
        let variants = [
            ("the profile", PROFILE.to_string()),
            ("the profile without kern.proc.pid. and kern.proc.pgrp.", without.clone()),
            (
                "the profile, then a refusal of kern.proc.",
                format!("{without}\n(deny sysctl-read (sysctl-name-prefix \"kern.proc.\"))\n(deny sysctl-read (sysctl-name \"kern.boottime\"))"),
            ),
            (
                "allow default, deny sysctl-read and process-info*",
                "(version 1)(allow default)(deny sysctl-read)(deny process-info*)".to_string(),
            ),
            (
                "allow default, deny sysctl-read of kern.proc by prefix",
                "(version 1)(allow default)(deny sysctl-read (sysctl-name-prefix \"kern.proc\"))(deny sysctl-read (sysctl-name \"kern.boottime\"))".to_string(),
            ),
            (
                "allow default, deny sysctl-read of kern.proc by regex",
                "(version 1)(allow default)(deny sysctl-read (sysctl-name-regex #\"^kern\\.proc\"))".to_string(),
            ),
            (
                "allow default, deny sysctl*",
                "(version 1)(allow default)(deny sysctl*)".to_string(),
            ),
        ];
        for (name, profile) in variants {
            println!("EXPERIMENT records under {name}:\n{}", sandboxed(&profile, &root, &command));
        }
        let _ = holder.kill();
        let _ = holder.wait();
    }
}
