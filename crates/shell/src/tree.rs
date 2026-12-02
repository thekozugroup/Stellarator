//! Measuring and deleting a sample's folder by descriptor (Linux and macOS).
//!
//! A command can leave its folder in any shape: folders without permissions, folders nested tens of
//! thousands deep, paths longer than the system's limit, and on macOS files and folders flagged
//! immutable. While a command runs, or when a process of it outlived Stellarator, it can also swap a
//! folder for a symlink while the walk is under way. So the walk holds descriptors, not paths:
//!
//! - every folder is opened by name beneath the open folder above it, never through a symlink;
//! - a folder's permissions are changed through a handle on the folder itself, never by path;
//! - going back up opens `..` and checks that it is the folder the walk came from (device and
//!   inode); when it is not (a folder was moved meanwhile), the walk reopens that folder by its
//!   names from the top, and stops if they no longer lead to it;
//! - two descriptors are open at any depth (the folder above the root, and the current one; on
//!   macOS a delete also holds the root, into which it moves what is deeper than 32 folders), and
//!   nothing recurses on the stack.

use std::collections::HashSet;
use std::ffi::{CStr, CString};
use std::io;
use std::os::fd::{AsRawFd as _, FromRawFd as _, OwnedFd, RawFd};
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;

/// What a folder holds, as [`measure`] found it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Usage {
    /// Bytes on disk. `u64::MAX`: a folder in it could not be read, so it counts as over any cap.
    pub(crate) bytes: u64,
    /// Files, folders, symlinks and other entries. `u64::MAX`: more than the walk was to count,
    /// where it stopped.
    pub(crate) entries: u64,
}

impl Usage {
    pub(crate) const UNREADABLE: u64 = u64::MAX;
}

/// The access a walk needs to a folder it enters: to list it and look at its entries, or also to
/// delete them.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Need {
    Read,
    Delete,
}

impl Need {
    fn bits(self) -> u32 {
        match self {
            Need::Read => 0o500,
            Need::Delete => 0o700,
        }
    }
}

const DIR: libc::c_int = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC;

#[derive(Clone, Copy)]
struct Node {
    dev: u64,
    ino: u64,
    mode: u32,
    nlink: u64,
    blocks: u64,
    #[cfg(target_os = "macos")]
    flags: u32,
}

// The casts are needed elsewhere: macOS has a 16-bit mode and a 32-bit device.
#[allow(clippy::unnecessary_cast)]
impl Node {
    fn from(stat: &libc::stat) -> Self {
        Node {
            dev: stat.st_dev as u64,
            ino: stat.st_ino as u64,
            mode: stat.st_mode as u32,
            nlink: stat.st_nlink as u64,
            blocks: stat.st_blocks as u64,
            #[cfg(target_os = "macos")]
            flags: stat.st_flags,
        }
    }

    fn is_dir(&self) -> bool {
        self.mode & libc::S_IFMT as u32 == libc::S_IFDIR as u32
    }

    fn same(&self, frame: &Frame) -> bool {
        (self.dev, self.ino) == (frame.dev, frame.ino)
    }
}

fn last_error() -> io::Error {
    io::Error::last_os_error()
}

fn errno_is(error: &io::Error, codes: &[i32]) -> bool {
    error.raw_os_error().is_some_and(|code| codes.contains(&code))
}

/// Out of descriptors or memory: Stellarator's own trouble, not the folder's.
pub(crate) fn own_trouble(error: &io::Error) -> bool {
    errno_is(error, &[libc::EMFILE, libc::ENFILE, libc::ENOMEM])
}

/// Gone, or no longer a folder: something replaced it since it was listed.
fn replaced(error: &io::Error) -> bool {
    errno_is(error, &[libc::ENOENT, libc::ENOTDIR, libc::ELOOP])
}

fn open_at(dir: RawFd, name: &CStr, flags: libc::c_int) -> io::Result<OwnedFd> {
    // SAFETY: a valid NUL-terminated name; the descriptor returned is ours.
    let fd = unsafe { libc::openat(dir, name.as_ptr(), flags | libc::O_CLOEXEC) };
    if fd < 0 {
        return Err(last_error());
    }
    // SAFETY: a descriptor we just opened.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

fn stat_fd(fd: RawFd) -> io::Result<Node> {
    // SAFETY: fstat fills a zeroed struct of the right type.
    unsafe {
        let mut stat: libc::stat = std::mem::zeroed();
        if libc::fstat(fd, &mut stat) != 0 {
            return Err(last_error());
        }
        Ok(Node::from(&stat))
    }
}

fn stat_at(dir: RawFd, name: &CStr) -> io::Result<Node> {
    // SAFETY: as above; AT_SYMLINK_NOFOLLOW reports a symlink as itself.
    unsafe {
        let mut stat: libc::stat = std::mem::zeroed();
        if libc::fstatat(dir, name.as_ptr(), &mut stat, libc::AT_SYMLINK_NOFOLLOW) != 0 {
            return Err(last_error());
        }
        Ok(Node::from(&stat))
    }
}

fn chmod_fd(fd: RawFd, mode: u32) -> io::Result<()> {
    // SAFETY: fchmod on a descriptor we hold.
    if unsafe { libc::fchmod(fd, (mode & 0o7777) as libc::mode_t) } != 0 {
        return Err(last_error());
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn clear_errno() {
    // SAFETY: the calling thread's errno.
    unsafe { *libc::__errno_location() = 0 };
}

#[cfg(target_os = "macos")]
fn clear_errno() {
    // SAFETY: the calling thread's errno.
    unsafe { *libc::__error() = 0 };
}

/// The names in an open folder, without `.` and `..`.
fn names(dir: RawFd) -> io::Result<Vec<CString>> {
    // A copy of the descriptor for the directory stream, which closes it. The copy shares the
    // position, so the stream is rewound.
    // SAFETY: fcntl on a descriptor we hold.
    let copy = unsafe { libc::fcntl(dir, libc::F_DUPFD_CLOEXEC, 0) };
    if copy < 0 {
        return Err(last_error());
    }
    // SAFETY: `copy` is ours; the stream owns it from here and closedir closes it.
    let stream = unsafe { libc::fdopendir(copy) };
    if stream.is_null() {
        let error = last_error();
        // SAFETY: fdopendir did not take the descriptor.
        unsafe { libc::close(copy) };
        return Err(error);
    }
    // SAFETY: a valid stream.
    unsafe { libc::rewinddir(stream) };
    let mut found = Vec::new();
    let result = loop {
        clear_errno();
        // SAFETY: a valid stream; the entry it returns lives until the next call.
        let entry = unsafe { libc::readdir(stream) };
        if entry.is_null() {
            let error = last_error();
            break if error.raw_os_error().unwrap_or(0) != 0 { Err(error) } else { Ok(()) };
        }
        // SAFETY: d_name is NUL-terminated.
        let name = unsafe { CStr::from_ptr((*entry).d_name.as_ptr()) };
        if name.to_bytes() != b"." && name.to_bytes() != b".." {
            found.push(name.to_owned());
        }
    };
    // SAFETY: the stream we opened.
    unsafe { libc::closedir(stream) };
    result.map(|()| found)
}

/// Whether this thread reads (and with `Delete`, changes) a folder whatever its mode. On Linux
/// that is the capabilities, not the user: root without CAP_DAC_OVERRIDE and CAP_DAC_READ_SEARCH
/// (a container started with `--cap-drop ALL`, a service with an empty capability set) is held to
/// the mode like anyone, and widens it as the folder's owner.
#[cfg(target_os = "linux")]
fn passes_modes(need: Need) -> bool {
    const DAC_OVERRIDE: u32 = 1 << 1;
    const DAC_READ_SEARCH: u32 = 1 << 2;
    // _LINUX_CAPABILITY_VERSION_3, this thread; two sets of three words (effective, permitted,
    // inheritable), the first for capabilities 0 to 31.
    let mut header: [u32; 2] = [0x2008_0522, 0];
    let mut data = [0u32; 6];
    // SAFETY: capget fills the two structs the header's version names.
    if unsafe { libc::syscall(libc::SYS_capget, header.as_mut_ptr(), data.as_mut_ptr()) } != 0 {
        return false;
    }
    let effective = data[0];
    match need {
        Need::Read => effective & (DAC_OVERRIDE | DAC_READ_SEARCH) != 0,
        Need::Delete => effective & DAC_OVERRIDE != 0,
    }
}

/// macOS has no capabilities: root reads and changes whatever the mode.
#[cfg(target_os = "macos")]
fn passes_modes(_need: Need) -> bool {
    // SAFETY: geteuid cannot fail.
    unsafe { libc::geteuid() == 0 }
}

/// A folder entered: its descriptor, what it was, and its mode before the walk widened it.
struct Entered {
    fd: OwnedFd,
    node: Node,
    widened_from: Option<u32>,
}

/// Opens the folder `name` beneath `dir` without following a symlink, giving its owner the access
/// `need` asks for first when it lacks it. `None`: it is gone, or is no longer a folder.
fn enter(dir: RawFd, name: &CStr, need: Need) -> io::Result<Option<Entered>> {
    let bits = need.bits();
    match open_at(dir, name, DIR) {
        Ok(fd) => {
            let node = stat_fd(fd.as_raw_fd())?;
            if !node.is_dir() {
                return Ok(None);
            }
            #[cfg(target_os = "macos")]
            if need == Need::Delete {
                clear_dir_flags(fd.as_raw_fd(), &node);
            }
            // Root, with its capabilities, reads and deletes whatever the mode.
            let widened_from = if node.mode & bits != bits && !passes_modes(need) {
                chmod_fd(fd.as_raw_fd(), node.mode | bits)?;
                Some(node.mode & 0o7777)
            } else {
                None
            };
            Ok(Some(Entered { fd, node, widened_from }))
        }
        Err(e) if errno_is(&e, &[libc::EACCES]) => enter_locked(dir, name, need),
        Err(e) if replaced(&e) => Ok(None),
        Err(e) => Err(e),
    }
}

/// [`enter`] for a folder its owner may not read: its mode is widened through a handle that cannot
/// be a symlink, then it is opened.
#[cfg(target_os = "linux")]
fn enter_locked(dir: RawFd, name: &CStr, need: Need) -> io::Result<Option<Entered>> {
    // O_PATH needs no permission on the folder itself, and "/proc/self/fd/N" names the folder this
    // descriptor holds, wherever its name points now.
    let handle = match open_at(dir, name, libc::O_PATH | libc::O_DIRECTORY | libc::O_NOFOLLOW) {
        Ok(handle) => handle,
        Err(e) if replaced(&e) => return Ok(None),
        Err(e) => return Err(e),
    };
    let node = stat_fd(handle.as_raw_fd())?;
    let original = node.mode & 0o7777;
    let path = CString::new(format!("/proc/self/fd/{}", handle.as_raw_fd())).expect("no NUL in a number");
    // SAFETY: a valid path that names the opened folder.
    if unsafe { libc::chmod(path.as_ptr(), (original | need.bits()) as libc::mode_t) } != 0 {
        return Err(last_error());
    }
    match open_at(handle.as_raw_fd(), c".", libc::O_RDONLY | libc::O_DIRECTORY) {
        Ok(fd) => Ok(Some(Entered { fd, node, widened_from: Some(original) })),
        Err(e) => {
            // SAFETY: as above.
            unsafe { libc::chmod(path.as_ptr(), original as libc::mode_t) };
            Err(e)
        }
    }
}

/// [`enter`] for a folder its owner may not read. macOS has no handle that opens without access,
/// so the mode is changed by name without following a symlink (a symlink swapped in gets the mode
/// itself), and the folder then opened must be the one that was looked at.
#[cfg(target_os = "macos")]
fn enter_locked(dir: RawFd, name: &CStr, need: Need) -> io::Result<Option<Entered>> {
    let node = match stat_at(dir, name) {
        Ok(node) if node.is_dir() => node,
        Ok(_) => return Ok(None),
        Err(e) if replaced(&e) => return Ok(None),
        Err(e) => return Err(e),
    };
    let original = node.mode & 0o7777;
    // An access list can refuse listing the folder to its owner whatever the mode.
    if need == Need::Delete {
        clear_acl_at(dir, name);
    }
    let chmod = || {
        // SAFETY: a valid name; AT_SYMLINK_NOFOLLOW changes a symlink itself, never its target.
        let done = unsafe {
            libc::fchmodat(dir, name.as_ptr(), (original | need.bits()) as libc::mode_t, libc::AT_SYMLINK_NOFOLLOW)
        };
        if done != 0 {
            Err(last_error())
        } else {
            Ok(())
        }
    };
    match chmod() {
        // An immutable folder's mode cannot change; its flags go first when it is to be deleted.
        Err(e) if need == Need::Delete && errno_is(&e, &[libc::EPERM]) => {
            clear_flags_at(dir, name);
            chmod()?;
        }
        other => other?,
    }
    let fd = match open_at(dir, name, DIR) {
        Ok(fd) => fd,
        Err(e) if replaced(&e) => return Ok(None),
        Err(e) => return Err(e),
    };
    let opened = stat_fd(fd.as_raw_fd())?;
    if (opened.dev, opened.ino) != (node.dev, node.ino) {
        // Swapped between the look and the open: the walk does not know what it widened.
        return Err(io::Error::other("a folder was replaced while it was opened"));
    }
    if need == Need::Delete {
        clear_dir_flags(fd.as_raw_fd(), &opened);
    }
    Ok(Some(Entered { fd, node: opened, widened_from: Some(original) }))
}

/// `chflags(0)` on an open folder flagged immutable or append-only: nothing in it can be deleted
/// otherwise.
#[cfg(target_os = "macos")]
fn clear_dir_flags(fd: RawFd, node: &Node) {
    if node.flags & (libc::UF_IMMUTABLE | libc::UF_APPEND) != 0 {
        // SAFETY: fchflags on a descriptor we hold.
        unsafe { libc::fchflags(fd, 0) };
    }
}

/// Clears the user flags of the entry `name` beneath `dir`, without following a symlink. There is
/// no `chflagsat`; `setattrlistat` with `FSOPT_NOFOLLOW` is the same call by another name.
#[cfg(target_os = "macos")]
fn clear_flags_at(dir: RawFd, name: &CStr) {
    let mut list: libc::attrlist = unsafe { std::mem::zeroed() };
    list.bitmapcount = libc::ATTR_BIT_MAP_COUNT;
    list.commonattr = libc::ATTR_CMN_FLAGS;
    let mut flags: u32 = 0;
    // SAFETY: an attribute list asking for the flags, and a buffer of one u32 for them.
    unsafe {
        libc::setattrlistat(
            dir,
            name.as_ptr(),
            (&mut list as *mut libc::attrlist).cast(),
            (&mut flags as *mut u32).cast(),
            size_of::<u32>(),
            libc::FSOPT_NOFOLLOW,
        )
    };
}

/// Takes the access list off the entry `name` beneath `dir` (`chmod -N`), without following a
/// symlink. A command may give an entry of its folder an access list that refuses its deletion,
/// or the listing of a folder, to everyone, the user included (`chmod +a "everyone deny delete"`).
#[cfg(target_os = "macos")]
fn clear_acl_at(dir: RawFd, name: &CStr) {
    let (mut list, mut value) = no_acl();
    // SAFETY: an attribute list naming the access list, and a buffer with its value.
    unsafe {
        libc::setattrlistat(
            dir,
            name.as_ptr(),
            (&mut list as *mut libc::attrlist).cast(),
            value.as_mut_ptr().cast(),
            value.len(),
            libc::FSOPT_NOFOLLOW,
        )
    };
}

/// [`clear_acl_at`] for an open folder.
#[cfg(target_os = "macos")]
fn clear_acl_fd(fd: RawFd) {
    let (mut list, mut value) = no_acl();
    // SAFETY: as above, on a descriptor we hold.
    unsafe { libc::fsetattrlist(fd, (&mut list as *mut libc::attrlist).cast(), value.as_mut_ptr().cast(), value.len(), 0) };
}

/// `setattrlist`'s list and value for "no access list": an `attrreference_t` to a `kauth_filesec`
/// with `KAUTH_FILESEC_MAGIC` and `KAUTH_FILESEC_NOACL` entries (`<sys/kauth.h>`).
#[cfg(target_os = "macos")]
fn no_acl() -> (libc::attrlist, [u8; 52]) {
    // SAFETY: a struct of plain numbers.
    let mut list: libc::attrlist = unsafe { std::mem::zeroed() };
    list.bitmapcount = libc::ATTR_BIT_MAP_COUNT;
    list.commonattr = libc::ATTR_CMN_EXTENDED_SECURITY;
    let mut value = [0u8; 52];
    // The reference: where the filesec starts, counted from the reference, and its length.
    value[0..4].copy_from_slice(&8i32.to_ne_bytes());
    value[4..8].copy_from_slice(&44u32.to_ne_bytes());
    // The filesec: magic, owner and group (zero: unchanged), then the list's entry count and flags.
    value[8..12].copy_from_slice(&0x012c_c16du32.to_ne_bytes());
    value[44..48].copy_from_slice(&u32::MAX.to_ne_bytes());
    (list, value)
}

/// A folder the walk is in, or above.
struct Frame {
    /// Its name in the folder above.
    name: CString,
    dev: u64,
    ino: u64,
    /// Read already: its sub-folders are in `pending`.
    listed: bool,
    pending: Vec<CString>,
    /// The mode it had before the walk widened it, put back when the walk leaves it.
    widened_from: Option<u32>,
    /// Times it was found not empty when it was to be deleted.
    retries: u32,
}

impl Frame {
    /// `keep_mode`: the walk measures, and puts back a mode it widened; a deleting walk does not.
    fn new(name: CString, entered: &Entered, keep_mode: bool) -> Self {
        Frame {
            name,
            dev: entered.node.dev,
            ino: entered.node.ino,
            listed: false,
            pending: Vec::new(),
            widened_from: entered.widened_from.filter(|_| keep_mode),
            retries: 0,
        }
    }
}

/// The walk's place: the frames from the root down, and the current folder.
struct Walk {
    /// The folder that holds the root.
    top: OwnedFd,
    frames: Vec<Frame>,
    here: OwnedFd,
}

/// The folder a walk is in moved away from under it.
fn moved() -> io::Error {
    io::Error::other("a folder was moved while it was walked")
}

impl Walk {
    /// Steps up from the current folder to the one above it (the frame below the last), putting
    /// back the mode of the folder it leaves. Returns the frame left.
    fn up(&mut self) -> io::Result<Frame> {
        let parent = &self.frames[self.frames.len() - 2];
        // `..` first: looking it up needs the current folder's widened mode.
        let above = open_at(self.here.as_raw_fd(), c"..", libc::O_RDONLY | libc::O_DIRECTORY)
            .ok()
            .filter(|up| stat_fd(up.as_raw_fd()).is_ok_and(|node| node.same(parent)));
        self.put_back_mode();
        let left = self.frames.pop().expect("a frame to leave");
        self.here = match above {
            Some(above) => above,
            // The folder left was moved elsewhere: the one above is found again from the top.
            None => self.reopen()?,
        };
        Ok(left)
    }

    /// The last frame's folder, opened from the top by the frames' names.
    fn reopen(&self) -> io::Result<OwnedFd> {
        let mut dir = open_at(self.top.as_raw_fd(), c".", libc::O_RDONLY | libc::O_DIRECTORY)?;
        for frame in &self.frames {
            let next = match open_at(dir.as_raw_fd(), &frame.name, DIR) {
                Ok(next) => next,
                Err(e) if replaced(&e) => return Err(moved()),
                Err(e) => return Err(e),
            };
            if !stat_fd(next.as_raw_fd())?.same(frame) {
                return Err(moved());
            }
            dir = next;
        }
        Ok(dir)
    }

    /// Puts back the mode of the current folder if the walk widened it.
    fn put_back_mode(&mut self) {
        if let Some(mode) = self.frames.last_mut().and_then(|f| f.widened_from.take()) {
            let _ = chmod_fd(self.here.as_raw_fd(), mode);
        }
    }

    /// Leaves every frame, putting back the modes the walk widened, as far as it can go up.
    fn unwind(&mut self) {
        while self.frames.len() > 1 {
            if self.up().is_err() {
                return;
            }
        }
        self.put_back_mode();
    }
}

/// The folder above `path` (opened; it is the base, checked when it was opened) and `path`'s name.
fn split(path: &Path) -> io::Result<(OwnedFd, CString)> {
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "not a folder's path"));
    };
    let parent = CString::new(parent.as_os_str().as_bytes()).map_err(|_| io::ErrorKind::InvalidInput)?;
    let name = CString::new(name.as_bytes()).map_err(|_| io::ErrorKind::InvalidInput)?;
    // SAFETY: a valid path.
    let fd = unsafe { libc::open(parent.as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC) };
    if fd < 0 {
        return Err(last_error());
    }
    // SAFETY: a descriptor we just opened.
    Ok((unsafe { OwnedFd::from_raw_fd(fd) }, name))
}

/// Measures the folder at `path`: the bytes its entries take on disk (a file with several links
/// once) and how many entries it has. A folder its owner may not read is made readable for the
/// moment the walk is in it, then given its mode back; one that cannot be read even so makes the
/// bytes [`Usage::UNREADABLE`]. Entries that vanish while it walks are skipped; the walk stops
/// counting past `count_to` entries, and `entries` is then `u64::MAX`.
///
/// `Err` is Stellarator's own trouble (no descriptor or memory left): no answer this time.
pub(crate) fn measure(path: &Path, count_to: u64) -> io::Result<Usage> {
    let (top, name) = match split(path) {
        Ok(split) => split,
        Err(e) if replaced(&e) => return Ok(Usage::default()),
        Err(e) => return Err(e),
    };
    let entered = match enter(top.as_raw_fd(), &name, Need::Read) {
        Ok(Some(entered)) => entered,
        Ok(None) => return Ok(Usage::default()),
        Err(e) if own_trouble(&e) => return Err(e),
        Err(_) => return Ok(Usage { bytes: Usage::UNREADABLE, entries: 0 }),
    };
    let frame = Frame::new(name, &entered, true);
    let mut walk = Walk { top, frames: vec![frame], here: entered.fd };
    let mut usage = Usage::default();
    let mut linked = HashSet::new();
    let stop_at = count_to;
    let result = (|| -> io::Result<()> {
        loop {
            let here = walk.here.as_raw_fd();
            let frame = walk.frames.last_mut().expect("a frame");
            if !frame.listed {
                frame.listed = true;
                for name in names(here)? {
                    let node = match stat_at(here, &name) {
                        Ok(node) => node,
                        Err(e) if replaced(&e) => continue,
                        Err(e) => return Err(e),
                    };
                    usage.entries += 1;
                    if usage.entries > stop_at {
                        usage.entries = u64::MAX;
                        return Ok(());
                    }
                    // A file with several names takes its blocks once.
                    if node.is_dir() || node.nlink <= 1 || linked.insert((node.dev, node.ino)) {
                        usage.bytes = usage.bytes.saturating_add(node.blocks.saturating_mul(512));
                    }
                    if node.is_dir() {
                        frame.pending.push(name);
                    }
                }
                continue;
            }
            if let Some(child) = frame.pending.pop() {
                if let Some(entered) = enter(here, &child, Need::Read)? {
                    walk.frames.push(Frame::new(child, &entered, true));
                    walk.here = entered.fd;
                }
                continue;
            }
            if walk.frames.len() == 1 {
                walk.put_back_mode();
                return Ok(());
            }
            walk.up()?;
        }
    })();
    walk.unwind();
    match result {
        Ok(()) => Ok(usage),
        Err(e) if own_trouble(&e) => Err(e),
        // Moved while it was walked (a command renaming its folders): what was counted.
        Err(e) if e.raw_os_error().is_none() => Ok(usage),
        Err(_) => Ok(Usage { bytes: Usage::UNREADABLE, ..usage }),
    }
}

/// Deletes the entry `name` beneath `dir` that is not a folder (or is no longer one). On macOS,
/// when the system refuses, an immutable or append-only flag and the access lists of the entry
/// and of the folder are cleared first.
fn unlink(dir: RawFd, name: &CStr) -> io::Result<()> {
    remove_entry(dir, name, 0)
}

/// Deletes the empty folder `name` beneath `dir`, as [`unlink`] does an entry.
fn remove_dir(dir: RawFd, name: &CStr) -> io::Result<()> {
    remove_entry(dir, name, libc::AT_REMOVEDIR)
}

fn remove_entry(dir: RawFd, name: &CStr, flags: libc::c_int) -> io::Result<()> {
    let once = || {
        // SAFETY: a valid name beneath a folder we hold.
        if unsafe { libc::unlinkat(dir, name.as_ptr(), flags) } != 0 {
            Err(last_error())
        } else {
            Ok(())
        }
    };
    match once() {
        Ok(()) => Ok(()),
        Err(e) if errno_is(&e, &[libc::ENOENT]) => Ok(()),
        #[cfg(target_os = "macos")]
        Err(e) if errno_is(&e, &[libc::EPERM, libc::EACCES]) => {
            clear_flags_at(dir, name);
            clear_acl_at(dir, name);
            clear_acl_fd(dir);
            match once() {
                Err(e) if errno_is(&e, &[libc::ENOENT]) => Ok(()),
                other => other,
            }
        }
        Err(e) => Err(e),
    }
}

/// How deep a deleting walk goes on macOS before it moves the folders below up into the root.
/// macOS writes down the whole path of each folder it changes or deletes (for FSEvents), so each
/// takes longer the deeper it is (2,000 levels deleted where they stand took 14 s), and a command
/// can build a tree of any depth at little cost, working two levels down: `mkdir u; mv t u/d;
/// mv u t`. Moved up, no folder is changed deeper than this.
#[cfg(target_os = "macos")]
const LIFT_DEPTH: usize = 32;

/// Moves the folder `name` beneath `dir` into `root`, under a name nothing there has, and returns
/// that name; `None` when it cannot be moved (it is then deleted where it is). Nothing leaves the
/// sample's folder: `root` is its top.
#[cfg(target_os = "macos")]
fn lift(dir: RawFd, name: &CStr, root: RawFd, counter: &mut u64) -> Option<CString> {
    let mut cleared = false;
    for _ in 0..16 {
        *counter += 1;
        let moved = CString::new(format!(".stellarator-deleting-{counter}")).expect("no NUL in a number");
        // SAFETY: valid names beneath folders we hold; RENAME_EXCL replaces nothing.
        if unsafe { libc::renameatx_np(dir, name.as_ptr(), root, moved.as_ptr(), libc::RENAME_EXCL) } == 0 {
            return Some(moved);
        }
        let error = last_error();
        if errno_is(&error, &[libc::EEXIST]) {
            continue;
        }
        if !cleared && errno_is(&error, &[libc::EPERM, libc::EACCES]) {
            cleared = true;
            clear_flags_at(dir, name);
            clear_acl_at(dir, name);
            continue;
        }
        return None;
    }
    None
}

/// Deletes `path` and everything in it, whatever the modes, the depth or the length of the paths
/// inside. Symlinks are deleted, never followed. A missing `path` is not an error.
pub(crate) fn remove(path: &Path) -> io::Result<()> {
    let (top, name) = match split(path) {
        Ok(split) => split,
        Err(e) if errno_is(&e, &[libc::ENOENT]) => return Ok(()),
        Err(e) => return Err(e),
    };
    let Some(entered) = enter(top.as_raw_fd(), &name, Need::Delete)? else {
        return unlink(top.as_raw_fd(), &name);
    };
    let frame = Frame::new(name, &entered, false);
    // macOS: the root, into which folders deeper than `LIFT_DEPTH` are moved.
    #[cfg(target_os = "macos")]
    let (lift_into, mut lifted) = (entered.fd.try_clone()?, 0u64);
    let mut walk = Walk { top, frames: vec![frame], here: entered.fd };
    loop {
        let here = walk.here.as_raw_fd();
        let frame = walk.frames.last_mut().expect("a frame");
        if !frame.listed {
            frame.listed = true;
            for name in names(here)? {
                match stat_at(here, &name) {
                    Ok(node) if node.is_dir() => frame.pending.push(name),
                    Ok(_) => unlink(here, &name)?,
                    Err(e) if errno_is(&e, &[libc::ENOENT]) => {}
                    Err(e) => return Err(e),
                }
            }
            continue;
        }
        if let Some(child) = frame.pending.pop() {
            #[cfg(target_os = "macos")]
            if walk.frames.len() >= LIFT_DEPTH {
                if let Some(moved) = lift(here, &child, lift_into.as_raw_fd(), &mut lifted) {
                    walk.frames[0].pending.push(moved);
                    continue;
                }
            }
            match enter(here, &child, Need::Delete)? {
                Some(entered) => {
                    walk.frames.push(Frame::new(child, &entered, false));
                    walk.here = entered.fd;
                }
                // Replaced by something that is not a folder; a folder that comes back is found
                // when this one is not empty.
                None => {
                    let _ = unlink(here, &child);
                }
            }
            continue;
        }
        // Empty: delete it from the folder above.
        let (left, above) = if walk.frames.len() == 1 {
            (walk.frames.pop().expect("the root"), walk.top.as_raw_fd())
        } else {
            let left = walk.up()?;
            (left, walk.here.as_raw_fd())
        };
        match remove_dir(above, &left.name) {
            Ok(()) => {}
            // Something was added meanwhile (a process of the command still running): once more.
            Err(e) if errno_is(&e, &[libc::ENOTEMPTY, libc::EEXIST]) && left.retries < 3 => {
                let Some(entered) = enter(above, &left.name, Need::Delete)? else { continue };
                let mut again = Frame::new(left.name, &entered, false);
                again.retries = left.retries + 1;
                walk.frames.push(again);
                walk.here = entered.fd;
                continue;
            }
            Err(e) => return Err(e),
        }
        if walk.frames.is_empty() {
            return Ok(());
        }
    }
}
