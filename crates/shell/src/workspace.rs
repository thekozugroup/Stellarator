//! One scratch folder per sample.
//!
//! ```text
//! <base>/                 /var/tmp/stellarator (Linux), /private/tmp/stellarator (macOS)
//!   .locks/<n>            held (flock, LockFileEx) while slot <n> is in use
//!   .locks/<n>.sessions.* Linux: the sessions of slot <n>'s commands, one file each, for after a crash
//!   <n>/                  one sample; deleted when its Workspace is dropped
//!     workspace/          the commands' working directory, and the file helpers' root
//!     home/               HOME
//!     tmp/                TMPDIR
//! ```
//!
//! Slots are the lowest free numbers, so the paths a model sees are a small fixed set
//! (`/var/tmp/stellarator/3/workspace`) with no user name in them; where another user holds the
//! base, the fallback (`/var/tmp/stellarator-1001`) puts the user's number in them. The lock is the operating
//! system's and goes with the process: a slot whose lock can be taken is free, and a folder found in
//! it is left over from a process that died. The processes its commands left are killed, then it is
//! deleted (`.locks/<n>.sessions.*` hold the sessions the Linux supervisor saw).

use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use crate::error::{Error, IoContext as _};
use crate::files::FileLimits;
#[cfg(unix)]
use crate::tree;
#[cfg(unix)]
pub(crate) use crate::tree::Usage;

/// Slots tried before giving up. Far above any number of samples in flight.
const MAX_SLOTS: u32 = 4096;

/// How a workspace starts and how large it may grow.
#[derive(Debug, Clone)]
pub struct WorkspaceOptions {
    /// A folder to copy into the workspace, or `None` to start empty. Symlinks are copied as
    /// symlinks; devices, sockets and pipes are left out.
    pub template: Option<PathBuf>,
    /// Leave the template's version control out of the copy: every entry named `.git`, `.hg` or
    /// `.svn`, at any depth, folder or file (a worktree's or a submodule's `.git` file). They hold
    /// the history, its authors' names and addresses, the remotes' addresses (a token in one
    /// included) and the path the template was cloned from. What is left out is neither copied
    /// nor counted toward the caps. Off by default: the copy is the template's, whole.
    pub leave_out_version_control: bool,
    /// The size cap, in bytes, of the sample's folder (workspace, home and tmp together). A
    /// template over it is refused, the file helpers refuse to write past it, and a command that
    /// grows the folder past it is stopped at the next check (twice a second). Files a command
    /// deleted but keeps open count too (docs/shell-sandbox.md), and a folder that cannot be read
    /// counts as over the cap.
    pub max_bytes: u64,
    /// The cap on the number of files, folders and symlinks in the sample's folder. Empty files and
    /// short symlinks take no disk blocks, so `max_bytes` does not bound them, but each uses one of
    /// the file system's inodes. It holds like `max_bytes`: a template with more is refused, the
    /// file helpers refuse to add past it, and a command is stopped at the next check.
    pub max_entries: u64,
    /// The file helpers' caps.
    pub files: FileLimits,
}

impl Default for WorkspaceOptions {
    fn default() -> Self {
        Self { template: None, leave_out_version_control: false, max_bytes: 1 << 30, max_entries: 200_000, files: FileLimits::default() }
    }
}

/// The folder that holds the workspaces.
#[derive(Debug, Clone)]
pub struct Workspaces {
    base: PathBuf,
}

impl Workspaces {
    /// Where workspaces go on this platform.
    ///
    /// - Linux: `/var/tmp/stellarator`. Not `/tmp`, which is memory on Debian 13 and Fedora; not
    ///   `$TMPDIR` or the cache folder, whose paths hold the user's name.
    /// - macOS: `/private/tmp/stellarator`, the real path of `/tmp`, so that `pwd` and `pwd -P`
    ///   agree. `$TMPDIR` there is a long per-user path under `/var/folders`.
    /// - Windows: `%ProgramData%\Stellarator\workspaces`.
    pub fn default_base() -> PathBuf {
        #[cfg(target_os = "macos")]
        {
            PathBuf::from("/private/tmp/stellarator")
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            PathBuf::from("/var/tmp/stellarator")
        }
        #[cfg(windows)]
        {
            match std::env::var_os("ProgramData") {
                Some(dir) if !dir.is_empty() => PathBuf::from(dir).join("Stellarator").join("workspaces"),
                _ => std::env::temp_dir().join("stellarator-workspaces"),
            }
        }
    }

    /// Opens the default folder, or `/var/tmp/stellarator-<uid>` when it cannot be this user's: see
    /// [`Workspaces::open_shared`].
    pub fn open_default() -> Result<Self, Error> {
        Self::open_shared(Self::default_base())
    }

    /// Opens `base` in a folder other users share (`/var/tmp`). When another user owns `base`, or
    /// something other than a folder is there (a symlink another user planted, say), a folder
    /// named after this user's number is used instead (`/var/tmp/stellarator-1001`).
    pub fn open_shared(base: impl AsRef<Path>) -> Result<Self, Error> {
        let base = base.as_ref();
        match Self::open(base) {
            Err(Error::Base { .. }) if cfg!(unix) => {
                let mut name = base.file_name().unwrap_or_default().to_os_string();
                name.push(format!("-{}", current_uid()));
                Self::open(base.with_file_name(name))
            }
            other => other,
        }
    }

    /// Opens `base`, creating it, and deletes the workspaces a dead process left in it.
    ///
    /// `base` must be a folder of this user that nobody else can write, in a folder that belongs
    /// to this user or to root and that others cannot rename it in (`/var/tmp`, sticky). Its last
    /// component is never followed: a symlink there is refused ([`Error::Base`]), whoever planted
    /// it, and so is a folder of another user. Its mode is set to `0700` through the opened folder.
    pub fn open(base: impl AsRef<Path>) -> Result<Self, Error> {
        let given = base.as_ref();
        let refuse = |reason: String| Error::Base { base: given.to_path_buf(), reason };
        if !given.is_absolute() {
            return Err(refuse("the path must be absolute".into()));
        }
        let (Some(parent), Some(name)) = (given.parent(), given.file_name()) else {
            return Err(refuse("it has no folder above it".into()));
        };
        // Parents (`/var/tmp`, `%ProgramData%\Stellarator`) keep their own permissions.
        fs::create_dir_all(parent).map_err(|e| refuse(e.to_string()))?;
        // The real path, which commands are given as their working directory and the sandbox's
        // rules name: the folder above's, with the base's own name as given, so that a symlink
        // there is seen as one rather than followed.
        let parent = strip_verbatim(fs::canonicalize(parent).map_err(|e| refuse(e.to_string()))?);
        let base = parent.join(name);
        open_base(&parent, &base).map_err(refuse)?;
        create_private_dir_all(&base.join(".locks")).map_err(|e| refuse(e.to_string()))?;
        let workspaces = Self { base };
        workspaces.sweep();
        Ok(workspaces)
    }

    /// The folder, as a real path.
    pub fn base(&self) -> &Path {
        &self.base
    }

    /// Deletes the workspaces no live process holds, and returns how many there were.
    pub fn sweep(&self) -> usize {
        let Ok(entries) = fs::read_dir(&self.base) else { return 0 };
        let mut removed = 0;
        for entry in entries.flatten() {
            let Some(slot) = entry.file_name().to_str().and_then(|n| n.parse::<u32>().ok()) else { continue };
            let Ok(Some(_lock)) = self.lock(slot) else { continue };
            if self.clear(slot, &entry.path()).is_ok() {
                removed += 1;
            }
        }
        removed
    }

    /// Where the Linux supervisor notes the sessions of a slot's commands, for [`Self::clear`]
    /// after a crash. Beside the lock, where commands cannot write.
    fn record(&self, slot: u32) -> PathBuf {
        self.base.join(".locks").join(format!("{slot}.sessions"))
    }

    /// Makes a free slot empty: kills the processes a command of it left (a Stellarator that died
    /// could not), then deletes its folder. The slot's lock must be held. Fails while a process
    /// that would reach a new folder at the slot's path may still run (macOS, where the sandbox
    /// names the folder by its path): the slot is then not used until a later try finds none.
    fn clear(&self, slot: u32, root: &Path) -> std::io::Result<()> {
        let record = self.record(slot);
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        if !crate::platform::kill_leftovers(root, &record) {
            return Err(std::io::Error::other("a process of an earlier command of the slot could not be killed"));
        }
        remove_tree(root)?;
        remove_records(&record)
    }

    /// Takes the lowest free slot and makes its folders.
    pub fn create(&self, options: &WorkspaceOptions) -> Result<Workspace, Error> {
        let template = match &options.template {
            Some(path) => {
                let real = fs::canonicalize(path)
                    .map_err(|e| Error::Template(format!("{}: {e}", path.display())))?;
                if !real.is_dir() {
                    return Err(Error::Template(format!("{} is not a folder", path.display())));
                }
                Some(real)
            }
            None => None,
        };
        for slot in 1..=MAX_SLOTS {
            let root = self.base.join(slot.to_string());
            let Some(lock) = self.lock_free_slot(slot, &root)? else { continue };
            // What a process that died left here (it held this lock, and we have it now): its
            // commands' processes and its folder.
            if self.clear(slot, &root).is_err() {
                continue;
            }
            let made = (|| {
                create_private_dir(&root)?;
                for name in ["workspace", "home", "tmp"] {
                    create_private_dir(&root.join(name))?;
                }
                Ok(())
            })();
            if let Err(source) = made {
                let _ = remove_tree(&root);
                return Err(Error::io(format!("Creating the workspace {}", root.display()), source));
            }
            let dir = root.join("workspace");
            let handle = cap_std::fs::Dir::open_ambient_dir(&dir, cap_std::ambient_authority())
                .context(|| format!("Opening the workspace {}", dir.display()));
            let handle = match handle {
                Ok(handle) => handle,
                Err(e) => {
                    let _ = remove_tree(&root);
                    return Err(e);
                }
            };
            let workspace = Workspace {
                slot,
                home: root.join("home"),
                tmp: root.join("tmp"),
                dir,
                meter: Arc::new(Meter::new(root.clone(), options.max_entries)),
                record: self.record(slot),
                root,
                max_bytes: options.max_bytes,
                max_entries: options.max_entries,
                files: options.files.clone(),
                handle: Some(handle),
                lock: Some(lock),
            };
            if let Some(template) = &template {
                // Dropping `workspace` on an error deletes what was copied.
                copy_tree(template, &workspace.dir, options)?;
            }
            workspace.measure();
            return Ok(workspace);
        }
        Err(Error::Base {
            base: self.base.clone(),
            reason: format!("all {MAX_SLOTS} workspace slots are in use"),
        })
    }

    /// The lock of a slot that is free, or `None` for one in use.
    ///
    /// A slot in use has its folder. A lock that is held while the folder is not there is about to
    /// be released: its workspace was just deleted, or a child process that was forked while the
    /// lock file was open has not started its program yet (the copy of the descriptor it got
    /// closes then). Such a slot is waited for briefly, so that the lowest free number is used.
    fn lock_free_slot(&self, slot: u32, root: &Path) -> Result<Option<File>, Error> {
        for _ in 0..100 {
            if let Some(lock) = self.lock(slot)? {
                return Ok(Some(lock));
            }
            if root.symlink_metadata().is_ok() {
                return Ok(None);
            }
            std::thread::sleep(std::time::Duration::from_micros(500));
        }
        Ok(None)
    }

    /// The slot's lock, or `None` when a live process (or another thread of this one) holds it.
    fn lock(&self, slot: u32) -> Result<Option<File>, Error> {
        let path = self.base.join(".locks").join(slot.to_string());
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
            .context(|| format!("Opening the lock file {}", path.display()))?;
        match file.try_lock() {
            Ok(()) => Ok(Some(file)),
            Err(fs::TryLockError::WouldBlock) => Ok(None),
            Err(fs::TryLockError::Error(e)) => Err(Error::io(format!("Locking {}", path.display()), e)),
        }
    }
}

/// One sample's folder. Dropping it deletes the folder; [`Workspace::close`] does the same and
/// reports a failure.
#[derive(Debug)]
pub struct Workspace {
    slot: u32,
    /// `<base>/<n>`: everything a command may write.
    pub(crate) root: PathBuf,
    /// `<base>/<n>/workspace`.
    pub(crate) dir: PathBuf,
    pub(crate) home: PathBuf,
    pub(crate) tmp: PathBuf,
    pub(crate) max_bytes: u64,
    pub(crate) max_entries: u64,
    pub(crate) files: FileLimits,
    /// Measures `root`; shared with the thread that watches a running command.
    pub(crate) meter: Arc<Meter>,
    /// Where the supervisor notes the sessions of this slot's commands (Linux).
    pub(crate) record: PathBuf,
    /// `dir`, opened once: the file helpers resolve every path beneath it. `None` once the folder
    /// is being deleted (Windows does not delete a folder that is open).
    handle: Option<cap_std::fs::Dir>,
    lock: Option<File>,
}

impl Workspace {
    /// The commands' working directory and the file helpers' root. This is the path a model sees.
    pub fn path(&self) -> &Path {
        &self.dir
    }

    /// `HOME` of the commands.
    pub fn home(&self) -> &Path {
        &self.home
    }

    /// `TMPDIR` of the commands.
    pub fn tmp(&self) -> &Path {
        &self.tmp
    }

    /// The slot number, the one part of the path that differs between samples in flight.
    pub fn slot(&self) -> u32 {
        self.slot
    }

    /// The size cap in bytes.
    pub fn max_bytes(&self) -> u64 {
        self.max_bytes
    }

    /// The cap on the number of files, folders and symlinks.
    pub fn max_entries(&self) -> u64 {
        self.max_entries
    }

    /// Measures the sample's folder (workspace, home and tmp): the bytes its files take on disk.
    /// `u64::MAX` when a folder in it cannot be read: it counts as over any cap.
    pub fn measure(&self) -> u64 {
        self.meter.measure().bytes
    }

    /// Deletes the folder now and frees the slot.
    pub fn close(mut self) -> Result<(), Error> {
        self.remove()
    }

    /// The open workspace folder that file paths are resolved beneath.
    pub(crate) fn beneath(&self) -> &cap_std::fs::Dir {
        self.handle.as_ref().expect("the workspace is open until it is dropped")
    }

    fn remove(&mut self) -> Result<(), Error> {
        let Some(lock) = self.lock.take() else { return Ok(()) };
        self.handle = None;
        // A process the end of a command could not kill (`Output::all_processes_ended`) goes now.
        // One that outlives this keeps the slot from being used again (`Workspaces::clear`).
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        let _ = crate::platform::kill_leftovers(&self.root, &self.record);
        let removed = remove_tree(&self.root).context(|| format!("Deleting the workspace {}", self.root.display()));
        let _ = remove_records(&self.record);
        // Released after the delete: a slot is never handed out while its old folder is going.
        drop(lock);
        removed
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = self.remove();
    }
}

/// Deletes a slot's record of sessions (Linux) and each command's beside it (`<record>.<...>`).
fn remove_records(record: &Path) -> std::io::Result<()> {
    let (Some(folder), Some(name)) = (record.parent(), record.file_name()) else { return Ok(()) };
    let mut prefix = name.to_string_lossy().into_owned();
    prefix.push('.');
    let mut result = match fs::remove_file(record) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    };
    if let Ok(entries) = fs::read_dir(folder) {
        for entry in entries.flatten() {
            if entry.file_name().to_string_lossy().starts_with(&prefix) {
                if let Err(e) = fs::remove_file(entry.path()) {
                    if e.kind() != std::io::ErrorKind::NotFound {
                        result = Err(e);
                    }
                }
            }
        }
    }
    result
}

// ---- Folders ---------------------------------------------------------------------------------

fn current_uid() -> u32 {
    #[cfg(unix)]
    {
        // SAFETY: geteuid has no failure mode and touches no memory.
        unsafe { libc::geteuid() }
    }
    #[cfg(not(unix))]
    {
        0
    }
}

/// `\\?\C:\...` as `C:\...`: `canonicalize` on Windows returns the verbatim form.
fn strip_verbatim(path: PathBuf) -> PathBuf {
    #[cfg(windows)]
    {
        if let Some(text) = path.to_str() {
            if let Some(rest) = text.strip_prefix(r"\\?\") {
                if !rest.starts_with("UNC\\") {
                    return PathBuf::from(rest);
                }
            }
        }
    }
    path
}

/// A folder only its owner can enter. On Windows it takes the parent's access list.
fn create_private_dir(path: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        fs::DirBuilder::new().mode(0o700).create(path)
    }
    #[cfg(not(unix))]
    {
        fs::create_dir(path)
    }
}

fn create_private_dir_all(path: &Path) -> std::io::Result<()> {
    if path.is_dir() {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        // Parents (`/var/tmp`, `%ProgramData%\Stellarator`) keep their own permissions.
        fs::create_dir_all(parent)?;
    }
    match create_private_dir(path) {
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && path.is_dir() => Ok(()),
        other => other,
    }
}

/// Creates `base` if it is not there and checks it, by descriptor: a folder of this user, not a
/// symlink, that only this user can enter (its mode is set to 0700 through the opened folder). The
/// folder above must belong to this user or to root, and be sticky if others may write in it:
/// otherwise another user could rename the base and put something else in its place.
#[cfg(unix)]
fn open_base(parent: &Path, base: &Path) -> Result<(), String> {
    use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _, PermissionsExt as _};
    let above = parent.metadata().map_err(|e| e.to_string())?;
    if above.uid() != 0 && above.uid() != current_uid() {
        return Err(format!("the folder above it belongs to another user (uid {})", above.uid()));
    }
    if above.mode() & 0o022 != 0 && above.mode() & 0o1000 == 0 {
        return Err("other users may write in the folder above it, and it is not sticky".into());
    }
    match create_private_dir(base) {
        Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => return Err(e.to_string()),
        _ => {}
    }
    let opened = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
        .open(base)
        .map_err(|e| match e.raw_os_error() {
            // Linux answers ENOTDIR for a symlink opened as a folder, macOS ELOOP.
            Some(libc::ELOOP | libc::ENOTDIR) if base.symlink_metadata().is_ok_and(|m| m.file_type().is_symlink()) => {
                "it is a symlink".to_string()
            }
            Some(libc::ELOOP | libc::ENOTDIR) => "it is not a folder".to_string(),
            _ => e.to_string(),
        })?;
    let meta = opened.metadata().map_err(|e| e.to_string())?;
    if !meta.is_dir() {
        return Err("it is not a folder".into());
    }
    if meta.uid() != current_uid() {
        return Err(format!("it belongs to another user (uid {})", meta.uid()));
    }
    if meta.mode() & 0o077 != 0 {
        opened.set_permissions(fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Creates `base` if it is not there: a folder, not a symlink or a junction.
#[cfg(not(unix))]
fn open_base(_parent: &Path, base: &Path) -> Result<(), String> {
    match create_private_dir(base) {
        Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => return Err(e.to_string()),
        _ => {}
    }
    let meta = base.symlink_metadata().map_err(|e| e.to_string())?;
    if meta.file_type().is_symlink() {
        return Err("it is a symlink or a junction".into());
    }
    if !meta.is_dir() {
        return Err("it is not a folder".into());
    }
    Ok(())
}

/// What a folder holds: bytes on disk and entries.
#[cfg(not(unix))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Usage {
    pub(crate) bytes: u64,
    pub(crate) entries: u64,
}

/// Measures one sample's folder. One walk at a time: a walk widens the mode of a folder its owner
/// may not read while it is in it, and two at once could put back each other's.
#[derive(Debug)]
pub(crate) struct Meter {
    root: PathBuf,
    #[cfg_attr(not(unix), allow(dead_code))]
    max_entries: u64,
    walking: Mutex<()>,
    /// The last measurement, raised by what the file helpers added since.
    bytes: AtomicU64,
    entries: AtomicU64,
}

impl Meter {
    fn new(root: PathBuf, max_entries: u64) -> Self {
        Self { root, max_entries, walking: Mutex::new(()), bytes: AtomicU64::new(0), entries: AtomicU64::new(0) }
    }

    /// Walks the folder, counting entries up to twice the cap. `None` when Stellarator itself is
    /// out of descriptors or memory: no answer this time.
    pub(crate) fn try_measure(&self) -> Option<Usage> {
        self.try_measure_within(self.max_entries.saturating_mul(2))
    }

    /// [`Self::try_measure`], counting entries up to `count_to`: past it, `entries` is `u64::MAX`.
    pub(crate) fn try_measure_within(&self, count_to: u64) -> Option<Usage> {
        let _one = self.walking.lock().unwrap_or_else(|e| e.into_inner());
        #[cfg(unix)]
        let usage = tree::measure(&self.root, count_to).ok()?;
        #[cfg(not(unix))]
        let usage = {
            let _ = count_to;
            measure_by_path(&self.root)
        };
        self.bytes.store(usage.bytes, Ordering::Relaxed);
        self.entries.store(usage.entries, Ordering::Relaxed);
        Some(usage)
    }

    /// Walks the folder; the last measurement when it cannot.
    pub(crate) fn measure(&self) -> Usage {
        self.try_measure().unwrap_or_else(|| self.estimate())
    }

    /// The last measurement and what was added since, without a walk.
    pub(crate) fn estimate(&self) -> Usage {
        Usage { bytes: self.bytes.load(Ordering::Relaxed), entries: self.entries.load(Ordering::Relaxed) }
    }

    /// The file helpers added this much.
    pub(crate) fn added(&self, bytes: u64, entries: u64) {
        // Saturating: u64::MAX (a folder that cannot be read) stays so.
        let add = |counter: &AtomicU64, more: u64| {
            let mut now = counter.load(Ordering::Relaxed);
            while let Err(actual) = counter.compare_exchange_weak(now, now.saturating_add(more), Ordering::Relaxed, Ordering::Relaxed) {
                now = actual;
            }
        };
        add(&self.bytes, bytes);
        add(&self.entries, entries);
    }

    /// The file system the folder is on.
    #[cfg(unix)]
    pub(crate) fn device(&self) -> Option<u64> {
        use std::os::unix::fs::MetadataExt as _;
        self.root.symlink_metadata().ok().map(|m| m.dev())
    }
}

/// [`Meter`]'s walk where commands do not run (Windows): by path through `cap-std`, for the file
/// helpers' caps.
#[cfg(not(unix))]
fn measure_by_path(path: &Path) -> Usage {
    let mut usage = Usage::default();
    let Ok(root) = cap_std::fs::Dir::open_ambient_dir(path, cap_std::ambient_authority()) else { return usage };
    let mut pending = vec![root];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = dir.entries() else { continue };
        for entry in entries.flatten() {
            let Ok(meta) = entry.metadata() else { continue };
            usage.entries += 1;
            usage.bytes = usage.bytes.saturating_add(meta.len());
            if meta.is_dir() {
                if let Ok(sub) = entry.open_dir() {
                    pending.push(sub);
                }
            }
        }
    }
    usage
}

/// Deletes a folder a command may have left in any state: folders without permissions, nested
/// deeper than a path can name, and on macOS files flagged immutable. Symlinks are deleted, never
/// followed, also when a process swaps a folder for one meanwhile.
#[cfg(unix)]
pub(crate) fn remove_tree(path: &Path) -> std::io::Result<()> {
    tree::remove(path)
}

/// Deletes a folder (Windows, where no command runs in it): read-only files are made writable
/// first.
#[cfg(not(unix))]
pub(crate) fn remove_tree(path: &Path) -> std::io::Result<()> {
    match fs::remove_dir_all(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => {
            let mut pending = vec![path.to_path_buf()];
            while let Some(current) = pending.pop() {
                let Ok(meta) = current.symlink_metadata() else { continue };
                if meta.file_type().is_symlink() {
                    continue;
                }
                let mut permissions = meta.permissions();
                if permissions.readonly() {
                    #[allow(clippy::permissions_set_readonly_false)]
                    permissions.set_readonly(false);
                    let _ = fs::set_permissions(&current, permissions);
                }
                if meta.is_dir() {
                    if let Ok(entries) = fs::read_dir(&current) {
                        pending.extend(entries.flatten().map(|e| e.path()));
                    }
                }
            }
            match fs::remove_dir_all(path) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                other => other,
            }
        }
    }
}

/// The names [`WorkspaceOptions::leave_out_version_control`] leaves out.
pub const VERSION_CONTROL: [&str; 3] = [".git", ".hg", ".svn"];

/// Copies the template into an empty workspace, refusing one over `max_bytes` or `max_entries`.
fn copy_tree(from: &Path, to: &Path, options: &WorkspaceOptions) -> Result<(), Error> {
    let (max_bytes, max_entries) = (options.max_bytes, options.max_entries);
    let too_large = || Error::Template(format!("{} is larger than the workspace's {max_bytes} bytes", from.display()));
    let failed = |path: &Path, e: std::io::Error| Error::Template(format!("{}: {e}", path.display()));
    let mut bytes = 0u64;
    let mut count = 0u64;
    let mut pending = vec![(from.to_path_buf(), to.to_path_buf())];
    while let Some((source_dir, target_dir)) = pending.pop() {
        for entry in fs::read_dir(&source_dir).map_err(|e| failed(&source_dir, e))? {
            let entry = entry.map_err(|e| failed(&source_dir, e))?;
            if options.leave_out_version_control && VERSION_CONTROL.iter().any(|name| entry.file_name() == *name) {
                continue;
            }
            let source = entry.path();
            let target = target_dir.join(entry.file_name());
            let meta = source.symlink_metadata().map_err(|e| failed(&source, e))?;
            count += 1;
            if count > max_entries {
                return Err(Error::Template(format!("{} has more than {max_entries} files and folders", from.display())));
            }
            let kind = meta.file_type();
            if kind.is_dir() {
                create_private_dir(&target).map_err(|e| failed(&target, e))?;
                pending.push((source, target));
            } else if kind.is_file() {
                bytes = bytes.saturating_add(meta.len());
                if bytes > max_bytes {
                    return Err(too_large());
                }
                // Keeps the permission bits, so scripts stay executable.
                fs::copy(&source, &target).map_err(|e| failed(&source, e))?;
            } else if kind.is_symlink() {
                #[cfg(unix)]
                {
                    let link = fs::read_link(&source).map_err(|e| failed(&source, e))?;
                    std::os::unix::fs::symlink(link, &target).map_err(|e| failed(&target, e))?;
                }
            }
            // Devices, sockets and pipes are left out.
        }
    }
    Ok(())
}
