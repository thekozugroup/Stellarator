//! Workspaces: where they are, how they start, and that they are deleted. Every platform.

mod common;

use common::OwnBase;
use stellarator_shell::{support, Error, RunOptions, WorkspaceOptions, Workspaces};

#[test]
fn the_path_is_short_and_has_the_same_shape_every_time() {
    let own = OwnBase::new("shape");
    let workspaces = Workspaces::open(&own.0).unwrap();
    let first = workspaces.create(&WorkspaceOptions::default()).unwrap();
    let second = workspaces.create(&WorkspaceOptions::default()).unwrap();

    // <base>/<n>/workspace, with the lowest free numbers.
    assert_eq!(first.path(), workspaces.base().join("1").join("workspace"));
    assert_eq!(second.path(), workspaces.base().join("2").join("workspace"));
    assert_eq!((first.slot(), second.slot()), (1, 2));
    assert_eq!(first.home(), workspaces.base().join("1").join("home"));
    assert_eq!(first.tmp(), workspaces.base().join("1").join("tmp"));
    // The real path: no symlink in it, so every tool prints the same one.
    assert_eq!(std::fs::canonicalize(first.path()).unwrap().to_string_lossy().trim_start_matches(r"\\?\"), first.path().to_string_lossy());
    for folder in [first.path(), first.home(), first.tmp()] {
        assert!(folder.is_dir() && std::fs::read_dir(folder).unwrap().next().is_none());
    }

    // A freed number is used again.
    let path = first.path().to_path_buf();
    first.close().unwrap();
    assert!(!path.exists() && !workspaces.base().join("1").exists());
    let third = workspaces.create(&WorkspaceOptions::default()).unwrap();
    assert_eq!(third.path(), path);
}

/// The default folder holds no user name and is the one the documentation names.
#[test]
fn the_default_folder_is_fixed_per_platform() {
    let base = Workspaces::default_base();
    let text = base.to_string_lossy().into_owned();
    if cfg!(target_os = "macos") {
        assert_eq!(text, "/private/tmp/stellarator");
    } else if cfg!(unix) {
        assert_eq!(text, "/var/tmp/stellarator");
    } else {
        assert!(text.ends_with(r"Stellarator\workspaces"), "{text}");
    }
    for name in ["USER", "USERNAME", "LOGNAME"] {
        if let Ok(user) = std::env::var(name) {
            // "runner" or "root" would have to be a path component to be the user's name.
            assert!(!base.components().any(|c| c.as_os_str().to_string_lossy() == user), "{text} has the user name {user}");
        }
    }
    assert!(matches!(Workspaces::open("relative/path"), Err(Error::Base { .. })));
}

#[test]
fn dropping_a_workspace_deletes_it() {
    let own = OwnBase::new("drop");
    let workspaces = Workspaces::open(&own.0).unwrap();
    let workspace = workspaces.create(&WorkspaceOptions::default()).unwrap();
    let slot = workspaces.base().join(workspace.slot().to_string());
    workspace.write("a/b/c.txt", "c").unwrap();
    std::fs::write(workspace.home().join(".cache"), "cache").unwrap();
    #[cfg(unix)]
    {
        // What a command can leave: a folder nobody may enter, and a link out of the workspace.
        use std::os::unix::fs::PermissionsExt as _;
        let locked = workspace.path().join("locked");
        std::fs::create_dir(&locked).unwrap();
        std::fs::write(locked.join("inner.txt"), "x").unwrap();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
        std::os::unix::fs::symlink(own.0.parent().unwrap(), workspace.path().join("out")).unwrap();
    }
    drop(workspace);
    assert!(!slot.exists(), "{} is still there", slot.display());
    // The link was deleted, not followed.
    assert!(own.0.parent().unwrap().is_dir());
}

#[test]
fn workspaces_left_by_a_dead_process_are_swept() {
    let own = OwnBase::new("sweep");
    let workspaces = Workspaces::open(&own.0).unwrap();
    let live = workspaces.create(&WorkspaceOptions::default()).unwrap();
    live.write("keep.txt", "keep").unwrap();
    // As a process that died would leave them: folders without a held lock.
    for stale in ["2", "7"] {
        std::fs::create_dir_all(workspaces.base().join(stale).join("workspace")).unwrap();
        std::fs::write(workspaces.base().join(stale).join("workspace").join("old.txt"), "old").unwrap();
    }
    // Not a workspace: left alone.
    std::fs::create_dir(workspaces.base().join("notes")).unwrap();

    let reopened = Workspaces::open(&own.0).unwrap();
    assert!(!reopened.base().join("2").exists() && !reopened.base().join("7").exists());
    assert!(reopened.base().join("notes").is_dir());
    // The one in use stays, and its number is not handed out.
    assert_eq!(live.read_to_string("keep.txt").unwrap(), "keep");
    let next = reopened.create(&WorkspaceOptions::default()).unwrap();
    assert_eq!(next.slot(), 2);
    assert_eq!(reopened.sweep(), 0);
}

#[test]
fn workspaces_made_at_once_are_distinct() {
    let own = OwnBase::new("many");
    let workspaces = Workspaces::open(&own.0).unwrap();
    let threads: Vec<_> = (0..16)
        .map(|_| {
            let workspaces = workspaces.clone();
            std::thread::spawn(move || workspaces.create(&WorkspaceOptions::default()).unwrap())
        })
        .collect();
    let made: Vec<_> = threads.into_iter().map(|t| t.join().unwrap()).collect();
    let mut slots: Vec<u32> = made.iter().map(|w| w.slot()).collect();
    slots.sort();
    assert_eq!(slots, (1..=16).collect::<Vec<u32>>());
}

/// A template that is a checkout can be copied without its version control: `.git`, `.hg` and
/// `.svn` at any depth, as folders or files, are neither copied nor counted toward the caps.
#[test]
fn a_templates_version_control_can_be_left_out() {
    let own = OwnBase::new("template-vcs");
    let template = own.0.with_extension("src");
    let _ = std::fs::remove_dir_all(&template);
    for folder in [".git/objects", "src", "vendor/lib/.hg", "vendor/lib/src", "old/.svn"] {
        std::fs::create_dir_all(template.join(folder)).unwrap();
    }
    std::fs::write(template.join(".git/config"), "[remote \"origin\"]\n\turl = https://token@example.com/alice/secret.git\n").unwrap();
    // More than the caps below, in the history only.
    std::fs::write(template.join(".git/objects/pack"), vec![0u8; 300_000]).unwrap();
    for i in 0..60 {
        std::fs::write(template.join(format!(".git/objects/{i}")), "").unwrap();
    }
    std::fs::write(template.join("src/.git"), "gitdir: /home/alice/repo/.git/modules/src\n").unwrap();
    std::fs::write(template.join("sub.git"), "kept").unwrap();
    std::fs::write(template.join(".gitignore"), "target\n").unwrap();
    std::fs::write(template.join("src/lib.rs"), "pub fn f() {}\n").unwrap();

    let workspaces = Workspaces::open(&own.0).unwrap();
    let options = WorkspaceOptions {
        template: Some(template.clone()),
        leave_out_version_control: true,
        max_bytes: 100_000,
        max_entries: 40,
        ..WorkspaceOptions::default()
    };
    let workspace = workspaces.create(&options).unwrap();
    let mut left = Vec::new();
    let mut folders = vec![workspace.path().to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap().flatten() {
            left.push(entry.path().strip_prefix(workspace.path()).unwrap().display().to_string().replace('\\', "/"));
            if entry.file_type().unwrap().is_dir() {
                folders.push(entry.path());
            }
        }
    }
    left.sort();
    assert_eq!(left, [".gitignore", "old", "src", "src/lib.rs", "sub.git", "vendor", "vendor/lib", "vendor/lib/src"]);
    assert!(workspace.measure() < 100_000);
    drop(workspace);

    // Whole, the same template is over both caps.
    let whole = WorkspaceOptions { leave_out_version_control: false, ..options.clone() };
    assert!(matches!(workspaces.create(&whole), Err(Error::Template(_))));
    let whole = WorkspaceOptions { leave_out_version_control: false, max_bytes: 1 << 30, ..options };
    assert!(matches!(workspaces.create(&whole), Err(Error::Template(_))));
    let _ = std::fs::remove_dir_all(&template);
}

#[test]
fn a_workspace_can_start_from_a_template() {
    let own = OwnBase::new("template");
    let template = own.0.with_extension("src");
    let _ = std::fs::remove_dir_all(&template);
    std::fs::create_dir_all(template.join("src/nested")).unwrap();
    std::fs::write(template.join("README.md"), "# Project\n").unwrap();
    std::fs::write(template.join("src/nested/lib.rs"), "pub fn f() {}\n").unwrap();
    std::fs::write(template.join("run.sh"), "#!/bin/sh\necho ran\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(template.join("run.sh"), std::fs::Permissions::from_mode(0o755)).unwrap();
        std::os::unix::fs::symlink("README.md", template.join("link")).unwrap();
    }

    let workspaces = Workspaces::open(&own.0).unwrap();
    let options = WorkspaceOptions { template: Some(template.clone()), ..WorkspaceOptions::default() };
    let workspace = workspaces.create(&options).unwrap();
    assert_eq!(workspace.read_to_string("README.md").unwrap(), "# Project\n");
    assert_eq!(workspace.read_to_string("src/nested/lib.rs").unwrap(), "pub fn f() {}\n");
    #[cfg(unix)]
    {
        assert_eq!(common::mode(&workspace.path().join("run.sh")), 0o755);
        assert_eq!(std::fs::read_link(workspace.path().join("link")).unwrap().to_string_lossy(), "README.md");
    }
    // A copy: the template is untouched by what happens in the workspace.
    workspace.write("README.md", "changed").unwrap();
    assert_eq!(std::fs::read_to_string(template.join("README.md")).unwrap(), "# Project\n");
    assert!(workspace.measure() > 0);

    // A template over the cap is refused, and nothing of it stays.
    std::fs::write(template.join("big.bin"), vec![0u8; 300_000]).unwrap();
    let small = WorkspaceOptions { template: Some(template.clone()), max_bytes: 100_000, ..WorkspaceOptions::default() };
    assert!(matches!(workspaces.create(&small), Err(Error::Template(_))));
    assert!(!workspaces.base().join("2").exists());
    let missing = WorkspaceOptions { template: Some(template.join("not-there")), ..WorkspaceOptions::default() };
    assert!(matches!(workspaces.create(&missing), Err(Error::Template(_))));
    let _ = std::fs::remove_dir_all(&template);
}

/// Without a sandbox a command is an error that says why; it never runs unconfined.
#[tokio::test]
async fn without_a_sandbox_commands_are_refused() {
    let support = support();
    println!("{support:#?}");
    if support.available {
        assert!(support.reason.is_none());
        return;
    }
    let reason = support.reason.clone().expect("a reason when there is no sandbox");
    assert!(!reason.is_empty());
    let own = OwnBase::new("refuse");
    let workspace = Workspaces::open(&own.0).unwrap().create(&WorkspaceOptions::default()).unwrap();
    let marker = workspace.path().join("ran.txt");
    match workspace.run("echo ran > ran.txt", &RunOptions::default()).await {
        Err(Error::Unsupported { reason: given }) => assert_eq!(given, reason),
        other => panic!("expected Unsupported, got {other:?}"),
    }
    assert!(!marker.exists(), "the command ran without a sandbox");
    // The file helpers do not need the sandbox.
    workspace.write("note.txt", "still works").unwrap();
    assert_eq!(workspace.read_to_string("note.txt").unwrap(), "still works");
}

/// Folders built by descriptor, as a command can build them: deeper and longer than a path can
/// name.
#[cfg(unix)]
mod build {
    use std::ffi::CString;
    use std::os::fd::{AsRawFd as _, FromRawFd as _, OwnedFd};
    use std::path::Path;

    pub fn open(path: &Path) -> OwnedFd {
        std::fs::File::open(path).expect("the folder opens").into()
    }

    /// `count` folders named `name`, each in the one before, beneath `dir`; returns the deepest.
    pub fn nest(mut dir: OwnedFd, name: &str, count: usize) -> OwnedFd {
        let name = CString::new(name).unwrap();
        for _ in 0..count {
            // SAFETY: valid descriptors and a NUL-terminated name.
            unsafe {
                assert_eq!(libc::mkdirat(dir.as_raw_fd(), name.as_ptr(), 0o700), 0, "{}", std::io::Error::last_os_error());
                let fd = libc::openat(dir.as_raw_fd(), name.as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC);
                assert!(fd >= 0, "{}", std::io::Error::last_os_error());
                dir = OwnedFd::from_raw_fd(fd);
            }
        }
        dir
    }

    /// `count` folders named `name`, each in the one before, beneath `dir`, made from the bottom
    /// up as a command can, never more than two levels down (`mkdir u; mv d u/d; mv u d`), so that
    /// each takes the same time on macOS, which takes longer for a folder made deeper. `bottom` is
    /// given the deepest first.
    pub fn stack(dir: &OwnedFd, name: &str, count: usize, bottom: impl FnOnce(&OwnedFd)) {
        let top = CString::new(name).unwrap();
        let spare = CString::new(format!("{name}.spare")).unwrap();
        let inside = CString::new(format!("{name}.spare/{name}")).unwrap();
        let dir = dir.as_raw_fd();
        let check = |done: libc::c_int| assert_eq!(done, 0, "{}", std::io::Error::last_os_error());
        // SAFETY: valid descriptors and NUL-terminated names.
        unsafe {
            check(libc::mkdirat(dir, top.as_ptr(), 0o700));
            let fd = libc::openat(dir, top.as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC);
            assert!(fd >= 0, "{}", std::io::Error::last_os_error());
            bottom(&OwnedFd::from_raw_fd(fd));
            for _ in 1..count {
                check(libc::mkdirat(dir, spare.as_ptr(), 0o700));
                check(libc::renameat(dir, top.as_ptr(), dir, inside.as_ptr()));
                check(libc::renameat(dir, spare.as_ptr(), dir, top.as_ptr()));
            }
        }
    }

    /// The mode of the entry `path` beneath `dir`.
    pub fn chmod_at(dir: &OwnedFd, path: &str, mode: u32) {
        let path = CString::new(path).unwrap();
        // SAFETY: a valid descriptor and a NUL-terminated path.
        assert_eq!(unsafe { libc::fchmodat(dir.as_raw_fd(), path.as_ptr(), mode as libc::mode_t, 0) }, 0);
    }

    pub fn write(dir: &OwnedFd, name: &str, bytes: usize) {
        let name = CString::new(name).unwrap();
        // SAFETY: as above; the buffer is `bytes` long.
        unsafe {
            let fd = libc::openat(dir.as_raw_fd(), name.as_ptr(), libc::O_WRONLY | libc::O_CREAT | libc::O_CLOEXEC, 0o600);
            assert!(fd >= 0, "{}", std::io::Error::last_os_error());
            let file = OwnedFd::from_raw_fd(fd);
            let data = vec![7u8; bytes];
            assert_eq!(libc::write(file.as_raw_fd(), data.as_ptr().cast(), bytes), bytes as isize);
        }
    }

    pub fn chmod(dir: &OwnedFd, mode: u32) {
        // SAFETY: fchmod on a descriptor we hold.
        assert_eq!(unsafe { libc::fchmod(dir.as_raw_fd(), mode as libc::mode_t) }, 0);
    }
}

/// How deep the test trees go. macOS records the whole path of every folder made or deleted (for
/// FSEvents), so each takes longer the deeper it is: there the trees are made from the bottom up
/// (`build::stack`), as a command can make them cheaply; deleted where they stood, 2,000 levels
/// took 14 s, each level longer than the one above it.
#[cfg(unix)]
const DEEP: usize = 20_000;

/// A command can leave a tree no recursive or path-based delete handles: 20,000 folders deep (one
/// descriptor and one stack frame per level would run out of both), a path over 4,096 bytes with
/// a folder at its end that its owner may not read, folders without permissions on the way.
/// Closing, dropping and sweeping delete all of it, with 256 descriptors and a 256 KiB stack.
#[cfg(unix)]
#[test]
fn deep_and_long_folders_are_deleted() {
    use std::io::{Read as _, Write as _};
    let own = OwnBase::new("deep");
    // In a process of its own: the descriptor limit is the whole process's.
    let mut helper = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "deletion_helper", "--ignored", "--nocapture", "--test-threads=1"])
        .env("STELLARATOR_SHELL_TEST_DELETE", &own.0)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("the helper runs");
    let began = std::time::Instant::now();
    let status = loop {
        if let Some(status) = helper.try_wait().unwrap() {
            break Some(status);
        }
        if began.elapsed() > std::time::Duration::from_secs(900) {
            let _ = helper.kill();
            let _ = helper.wait();
            break None;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    };
    let mut log = String::new();
    let _ = helper.stdout.take().unwrap().read_to_string(&mut log);
    let _ = helper.stderr.take().unwrap().read_to_string(&mut log);
    // For the CI log, past the test harness's capture: how long each part took.
    for line in log.lines().filter(|l| l.contains("TOOK")) {
        let _ = writeln!(std::io::stderr(), "deep_and_long_folders_are_deleted: {}", line.trim());
    }
    if !(status.is_some_and(|s| s.success()) && log.contains("ALL DELETED")) {
        // What is left is too deep for the test's own cleanup.
        std::mem::forget(own);
        panic!("{status:?} after {:?}: {log}", began.elapsed());
    }
}

/// For `deep_and_long_folders_are_deleted`. Does nothing unless that test runs it.
#[cfg(unix)]
#[test]
#[ignore = "run by deep_and_long_folders_are_deleted"]
fn deletion_helper() {
    let Some(base) = std::env::var_os("STELLARATOR_SHELL_TEST_DELETE") else { return };
    // Few descriptors, as a desktop app may have (macOS gives 256).
    let limit = libc::rlimit { rlim_cur: 256, rlim_max: 256 };
    // SAFETY: a valid rlimit.
    assert_eq!(unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &limit) }, 0);
    // A runtime's blocking thread has 2 MiB; this is less.
    let on_small_stack = |work: Box<dyn FnOnce() + Send>| {
        std::thread::Builder::new().stack_size(256 * 1024).spawn(work).unwrap().join().expect("the delete did not crash");
    };
    let workspaces = Workspaces::open(&base).unwrap();
    let mut clock = std::time::Instant::now();
    let mut took = |what: &str| {
        println!("TOOK {what}: {:?}", clock.elapsed());
        clock = std::time::Instant::now();
    };

    // 20,000 folders deep, one on the way without permissions (halfway; the second on macOS), the
    // deepest only writable, with a file in it: closed.
    let deep = workspaces.create(&WorkspaceOptions::default()).unwrap();
    let root = deep.path().parent().unwrap().to_path_buf();
    if cfg!(target_os = "macos") {
        let top = build::open(deep.path());
        build::stack(&top, "d", DEEP, |bottom| {
            build::write(bottom, "f", 1000);
            build::chmod(bottom, 0o300);
        });
        // Without permissions, on the way down.
        build::chmod_at(&top, "d/d", 0);
    } else {
        let halfway = build::nest(build::open(deep.path()), "d", DEEP / 2);
        let bottom = build::nest(halfway.try_clone().unwrap(), "d", DEEP / 2);
        build::write(&bottom, "f", 1000);
        build::chmod(&bottom, 0o300);
        build::chmod(&halfway, 0);
    }
    took(&format!("making {DEEP} folders"));
    on_small_stack(Box::new(move || deep.close().expect("close deletes the deep tree")));
    assert!(!root.exists(), "{} is left", root.display());
    took("close");

    // 18 folders of 250 characters, then one its owner may not read with 1 MB in it: dropped.
    let long = workspaces.create(&WorkspaceOptions::default()).unwrap();
    let root = long.path().parent().unwrap().to_path_buf();
    let end = build::nest(build::open(long.path()), &"x".repeat(250), 18);
    let locked = build::nest(end, "locked", 1);
    build::write(&locked, "data", 1 << 20);
    build::chmod(&locked, 0o300);
    drop(locked);
    on_small_stack(Box::new(move || drop(long)));
    assert!(!root.exists(), "{} is left", root.display());
    took("the long path");

    // Left by a process that died: a slot's folder without its lock, 20,000 deep. Swept by the
    // next open.
    let left = workspaces.base().join("9");
    std::fs::create_dir(&left).unwrap();
    if cfg!(target_os = "macos") {
        build::stack(&build::open(&left), "d", DEEP, |_| {});
    } else {
        drop(build::nest(build::open(&left), "d", DEEP));
    }
    took(&format!("making {DEEP} more"));
    on_small_stack(Box::new(move || drop(Workspaces::open(&base).unwrap())));
    assert!(!left.exists(), "{} is left", left.display());
    took("the sweep");
    println!("ALL DELETED");
}

/// A process of the sample that outlived its command (only a dead Stellarator leaves one) can swap
/// a folder for a symlink to somewhere else while the folder is deleted. The delete never follows
/// it: nothing outside changes mode (or, on macOS, flags).
#[cfg(unix)]
#[test]
fn deleting_never_follows_a_folder_swapped_for_a_symlink() {
    use std::os::unix::fs::PermissionsExt as _;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    let own = OwnBase::new("swap");
    let workspaces = Workspaces::open(&own.0).unwrap();
    let outside = common::Outside::new(false);
    let target = outside.dir.join("b");
    std::fs::create_dir(&target).unwrap();
    for dir in [&outside.dir, &target] {
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    #[cfg(target_os = "macos")]
    set_nodump(&target);

    for trial in 0..40 {
        let workspace = workspaces.create(&WorkspaceOptions::default()).unwrap();
        let dir = workspace.path().to_path_buf();
        // A folder without permissions deep inside `a`, so a delete has to come back for it, and
        // many entries beside `b`, so that a walk takes a while between `a` and `a/b`.
        for i in 0..40 {
            std::fs::create_dir_all(dir.join(format!("a/b/s{i}/t"))).unwrap();
        }
        for i in 0..1000 {
            std::fs::write(dir.join(format!("a/f{i}")), "").unwrap();
        }
        let locked = dir.join("a/b/locked");
        std::fs::create_dir(&locked).unwrap();
        std::fs::write(locked.join("f"), "x").unwrap();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();

        let stop = Arc::new(AtomicBool::new(false));
        let racer = {
            let (stop, dir, outside) = (stop.clone(), dir.clone(), outside.dir.clone());
            std::thread::spawn(move || {
                while !stop.load(Ordering::Relaxed) {
                    if std::fs::rename(dir.join("a"), dir.join("a.real")).is_err() {
                        std::thread::yield_now();
                        continue;
                    }
                    let _ = std::os::unix::fs::symlink(&outside, dir.join("a"));
                    std::thread::sleep(std::time::Duration::from_micros(200));
                    let _ = std::fs::remove_file(dir.join("a"));
                    let _ = std::fs::rename(dir.join("a.real"), dir.join("a"));
                    std::thread::sleep(std::time::Duration::from_micros(200));
                }
            })
        };
        // It may fail while the racer runs; what it leaves is swept below.
        let _ = workspace.close();
        stop.store(true, Ordering::Relaxed);
        racer.join().unwrap();
        assert_eq!(common::mode(&outside.dir), 0o755, "trial {trial}: the delete changed a folder outside");
        assert_eq!(common::mode(&target), 0o755, "trial {trial}: the delete changed a folder outside");
        #[cfg(target_os = "macos")]
        assert!(has_nodump(&target), "trial {trial}: the delete cleared the flags of a folder outside");
        assert!(target.is_dir() && outside.secret.is_file(), "trial {trial}: the delete removed something outside");
    }
    drop(workspaces);
    let workspaces = Workspaces::open(&own.0).unwrap();
    let left: Vec<_> = std::fs::read_dir(workspaces.base())
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name != ".locks")
        .collect();
    assert!(left.is_empty(), "left after the sweep: {left:?}");
}

#[cfg(target_os = "macos")]
fn set_nodump(path: &std::path::Path) {
    use std::os::unix::ffi::OsStrExt as _;
    let path = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
    // SAFETY: a valid path.
    assert_eq!(unsafe { libc::chflags(path.as_ptr(), libc::UF_NODUMP) }, 0);
}

#[cfg(target_os = "macos")]
fn has_nodump(path: &std::path::Path) -> bool {
    use std::os::macos::fs::MetadataExt as _;
    std::fs::metadata(path).unwrap().st_flags() & libc::UF_NODUMP != 0
}

/// Another user of the computer can plant `/var/tmp/stellarator` before Stellarator first runs: as
/// a symlink to a folder of this user, or as a folder of their own. Neither is used, and the folder
/// the symlink points at is left as it was (its mode, and its folders with numbers for names).
#[cfg(unix)]
#[test]
fn a_base_planted_by_another_user_is_not_used() {
    use std::os::unix::fs::PermissionsExt as _;
    // SAFETY: geteuid cannot fail.
    let uid = unsafe { libc::geteuid() };
    // A shared folder like /var/tmp: anyone may write, and only an entry's owner may rename it.
    let shared = OwnBase::new("shared");
    std::fs::create_dir(&shared.0).unwrap();
    std::fs::set_permissions(&shared.0, std::fs::Permissions::from_mode(0o1777)).unwrap();
    let victim = OwnBase::new("victim");
    for name in ["2023", "500", "docs"] {
        std::fs::create_dir_all(victim.0.join(name)).unwrap();
    }
    std::fs::write(victim.0.join("notes.txt"), "notes").unwrap();
    std::fs::set_permissions(&victim.0, std::fs::Permissions::from_mode(0o755)).unwrap();

    let planted = shared.0.join("stellarator");
    std::os::unix::fs::symlink(&victim.0, &planted).unwrap();
    match Workspaces::open(&planted) {
        Err(Error::Base { reason, .. }) => assert!(reason.contains("symlink"), "{reason}"),
        other => panic!("a planted symlink was used: {other:?}"),
    }
    let fallback = Workspaces::open_shared(&planted).unwrap();
    let real_shared = std::fs::canonicalize(&shared.0).unwrap();
    assert_eq!(fallback.base(), real_shared.join(format!("stellarator-{uid}")));
    fallback.create(&WorkspaceOptions::default()).unwrap();
    assert_eq!(common::mode(&victim.0), 0o755);
    for name in ["2023", "500", "docs", "notes.txt"] {
        assert!(victim.0.join(name).exists(), "{name} was deleted");
    }

    // A folder of another user (root can make one to test this).
    if uid == 0 {
        let theirs = shared.0.join("theirs");
        std::fs::create_dir(&theirs).unwrap();
        std::os::unix::fs::chown(&theirs, Some(65534), Some(65534)).unwrap();
        match Workspaces::open(&theirs) {
            Err(Error::Base { reason, .. }) => assert!(reason.contains("another user"), "{reason}"),
            other => panic!("another user's folder was used: {other:?}"),
        }
        assert_eq!(Workspaces::open_shared(&theirs).unwrap().base(), real_shared.join("theirs-0"));
    }

    // A folder above that others may write in and that is not sticky: they could rename the base.
    let open = OwnBase::new("open");
    std::fs::create_dir(&open.0).unwrap();
    std::fs::set_permissions(&open.0, std::fs::Permissions::from_mode(0o777)).unwrap();
    assert!(matches!(Workspaces::open(open.0.join("stellarator")), Err(Error::Base { .. })));
}
