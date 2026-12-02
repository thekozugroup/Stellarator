//! The run's side of the `repl` format: what a script's `$`, `read`, `write`, `edit` and `tools`
//! reach.
//!
//! - [`ReplRun`], one per run: the run's settings, the folder that holds the workspaces, the
//!   names to keep out of the data, and the run's share of the commands that may run at once.
//! - [`SampleRepl`], one per sample: the sample's workspace (`crates/shell`: a scratch folder,
//!   deleted when the sample ends) and its JavaScript context (`stellarator_codemode::ReplSession`).
//!   Nothing is shared between samples.
//!
//! Every shell command goes through `stellarator_shell::Workspace::run`, which runs it with bash
//! inside the operating system's sandbox or not at all: there is no other way to run a command
//! here. The file helpers go through the workspace's own, which cannot leave it. Both check the
//! run's settings again: a script that calls what its run turned off is refused here too.
//!
//! What a command prints reaches the script (and so the model, the trace and the exports) with
//! the computer's and the user's names replaced ([`Scrub`]); a file's text read with `read` gets
//! the same, and `write` and `edit` put the original names back where the script left the text
//! as `read` gave it.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use stellarator_codemode::{repl_setup, FileOp, HostError, ReplLimits, ReplSession, ReplSetup, ShellResult};
use stellarator_core::schemas::{CodeModeOptions, CodeToolSnapshot};
use stellarator_shell::{Captured, Error as ShellError, LimitHit, RunOptions, Workspace, WorkspaceOptions, Workspaces};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use crate::tools::Allowed;

/// The most bytes of a command's stdout, and of its stderr, a script gets: the first and the
/// last half of it. More than the sandbox's default, since a script reads output with code.
pub const COMMAND_OUTPUT_BYTES: usize = 1024 * 1024;

/// What replaces a host name (the kernel's, and on macOS the computer's name and local host
/// name) in what a script reads.
pub const HOST_PLACEHOLDER: &str = "localhost";
/// What replaces the login name of the user who runs Stellarator.
pub const LOGIN_PLACEHOLDER: &str = "user";
/// What replaces that user's full name.
pub const FULL_NAME_PLACEHOLDER: &str = "User";

/// Names shorter than this many characters are replaced only where they are a whole path
/// component or a whole line: a host named `vm` or a user named `a` would otherwise change
/// `node:vm` or every lone letter `a` in the data.
pub const SHORT_NAME: usize = 3;

/// The ways out when a run wants the shell on a computer that cannot run commands.
pub const SHELL_WAYS_OUT: &str = "Turn the shell off (the file helpers and MCP tools still work), or run Stellarator on macOS, on \
     Linux 6.2 or later, or in the Docker image on such a host.";

/// The version-control folders a template's copy leaves out unless the run sets `template_vcs`.
pub const VCS_FOLDERS: [&str; 3] = [".git", ".hg", ".svn"];

/// `<lead>: <reason>. <the ways out>`: the reason as one sentence, with its final period.
pub fn no_sandbox_message(lead: &str, reason: Option<&str>) -> String {
    let reason = reason.map(str::trim).filter(|r| !r.is_empty()).unwrap_or("this computer has no sandbox for commands");
    let stop = if reason.ends_with(['.', '!', '?']) { "" } else { "." };
    format!("{lead}: {reason}{stop} {SHELL_WAYS_OUT}")
}

// ------------------------------------------------------------------------------ names out of the data

/// What a name is, which decides the word that replaces it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameKind {
    /// A name of the computer: `localhost`.
    Host,
    /// The login name of the user who runs Stellarator: `user`.
    Login,
    /// That user's full name: `User`.
    FullName,
}

impl NameKind {
    fn placeholder(self) -> &'static str {
        match self {
            NameKind::Host => HOST_PLACEHOLDER,
            NameKind::Login => LOGIN_PLACEHOLDER,
            NameKind::FullName => FULL_NAME_PLACEHOLDER,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Name {
    /// ASCII-lowercase.
    text: String,
    kind: NameKind,
    /// Shorter than [`SHORT_NAME`] characters.
    short: bool,
}

/// Account names that name no one (the system's, and those of images, cloud machines and CI), and
/// are not replaced: replacing `root` or `ubuntu` would change ordinary text, and `stellarator`
/// is in every workspace's path.
pub const GENERIC_ACCOUNTS: [&str; 30] = [
    "root",
    "admin",
    "administrator",
    "system administrator",
    "nobody",
    "unprivileged user",
    "daemon",
    "guest",
    "user",
    "test",
    "dev",
    "developer",
    "demo",
    "build",
    "ubuntu",
    "debian",
    "fedora",
    "centos",
    "ec2-user",
    "azureuser",
    "cloud-user",
    "runner",
    "jenkins",
    "gitlab-runner",
    "vagrant",
    "docker",
    "node",
    "codespace",
    "www-data",
    "stellarator",
];

/// Words of the workspaces' paths, never replaced, whatever a name is: replacing one would
/// change every path a command prints.
fn path_words() -> Vec<String> {
    let mut words: Vec<String> = Workspaces::default_base()
        .components()
        .filter_map(|c| c.as_os_str().to_str().map(str::to_ascii_lowercase))
        .filter(|w| !w.is_empty() && w != "/")
        .collect();
    words.extend(["workspace", "home", "tmp", "stellarator"].map(String::from));
    words
}

/// Replaces the names of the computer and of its user in text a script reads.
///
/// A command sees the host name (`hostname`, `uname -a`, a shell prompt in a log), the user's
/// login name and full name (a template's files, `git log`), and on macOS the computer's name; on
/// many computers they hold the owner's name. Each is replaced: a host name (and its first label,
/// `alices-mac` of `alices-mac.local`) and the macOS computer name and local host name by
/// `localhost`, the login name by `user`, the full name by `User`, whatever their letters' case
/// (ASCII letters).
///
/// A name is replaced where it is a whole word: the characters around it are not letters, digits,
/// `_` or `-` (letters of every script count). A name right after an escape that ends in a letter
/// or digit (`\t`, `\n`, `é`, `\x09`, `\011`, `%20`, `^I`, an ANSI color code) is a word of
/// its own. A name shorter than [`SHORT_NAME`] characters is replaced only where it is a whole path
/// component (`/home/vm/`) or a whole line. Generic account names (`root`, `ubuntu`, ...) and the
/// words of the workspaces' paths are never replaced. A host named with an ordinary word has that
/// word replaced wherever a command prints it; `write` and `edit` put it back in a file where the
/// script left the text as `read` gave it ([`Scrub::restore_write`], [`Scrub::restore_edit`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scrub {
    /// Longest first.
    names: Vec<Name>,
}

/// A replacement: where it is in the cleaned text, and what it replaced in the original.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Span {
    clean: (usize, usize),
    raw: (usize, usize),
}

/// Why an edit found no single place for its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditMiss {
    NotFound,
    Many(usize),
}

impl Scrub {
    /// For this computer and the user who runs Stellarator. Runs `scutil` on macOS: call it off
    /// the async threads.
    pub fn for_this_computer() -> Scrub {
        let mut hosts: Vec<String> = host_name().into_iter().collect();
        hosts.extend(mac_names());
        let (login, full) = account();
        Scrub::new(&hosts, login.as_deref(), full.as_deref())
    }

    /// For a host named `name`, and no user.
    pub fn for_name(name: &str) -> Scrub {
        Scrub::new(&[name.to_string()], None, None)
    }

    /// For these host names, login name and full name.
    pub fn new(hosts: &[String], login: Option<&str>, full_name: Option<&str>) -> Scrub {
        let never = path_words();
        let mut wanted: Vec<(String, NameKind)> = Vec::new();
        for host in hosts {
            let full = host.trim().trim_end_matches('.').to_ascii_lowercase();
            let short = full.split('.').next().unwrap_or_default().to_string();
            // macOS writes the computer's name with a typographic apostrophe; commands may print
            // it with a plain one.
            let plain = full.replace('\u{2019}', "'");
            wanted.extend([full, plain, short].map(|n| (n, NameKind::Host)));
        }
        for (name, kind) in [(login, NameKind::Login), (full_name, NameKind::FullName)] {
            let Some(name) = name.map(|n| n.trim().to_ascii_lowercase()) else { continue };
            if !GENERIC_ACCOUNTS.contains(&name.as_str()) {
                wanted.push((name, kind));
            }
        }
        let mut names: Vec<Name> = Vec::new();
        for (text, kind) in wanted {
            let placeholder = [HOST_PLACEHOLDER, LOGIN_PLACEHOLDER, FULL_NAME_PLACEHOLDER].iter().any(|p| text.eq_ignore_ascii_case(p));
            if text.is_empty() || placeholder || never.contains(&text) || names.iter().any(|n| n.text == text) {
                continue;
            }
            let short = text.chars().count() < SHORT_NAME;
            names.push(Name { text, kind, short });
        }
        names.sort_by_key(|n| std::cmp::Reverse(n.text.len()));
        Scrub { names }
    }

    /// True when there is nothing to replace.
    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    /// `text` with the names replaced.
    pub fn clean(&self, text: &str) -> String {
        self.clean_spans(text).0
    }

    /// `text` with the names replaced, and where each replacement is.
    fn clean_spans(&self, text: &str) -> (String, Vec<Span>) {
        if self.names.is_empty() || text.is_empty() {
            return (text.to_string(), Vec::new());
        }
        let bytes = text.as_bytes();
        let firsts: Vec<u8> = self.names.iter().map(|n| n.text.as_bytes()[0]).collect();
        let mut out = String::with_capacity(text.len());
        let mut spans = Vec::new();
        let (mut copied, mut at) = (0usize, 0usize);
        while at < bytes.len() {
            if firsts.contains(&bytes[at].to_ascii_lowercase()) && text.is_char_boundary(at) {
                if let Some(name) = self.names.iter().find(|name| matches_at(text, at, name)) {
                    out.push_str(&text[copied..at]);
                    let start = out.len();
                    out.push_str(name.kind.placeholder());
                    let end = at + name.text.len();
                    spans.push(Span { clean: (start, out.len()), raw: (at, end) });
                    at = end;
                    copied = at;
                    continue;
                }
            }
            at += 1;
        }
        out.push_str(&text[copied..]);
        (out, spans)
    }

    /// What `write(path, text)` puts in a file whose text is now `raw`: `new`, where each line
    /// equal to a line that `read` would give with a name replaced is that line as it is in the
    /// file. A script that reads a file, changes one line and writes it back changes that line
    /// only. Lines the script changed are written as it wrote them.
    pub fn restore_write(&self, raw: &str, new: &str) -> String {
        let (clean, spans) = self.clean_spans(raw);
        if spans.is_empty() {
            return new.to_string();
        }
        // A name holds no line break, so the lines of both texts pair up.
        let mut originals: HashMap<&str, Vec<&str>> = HashMap::new();
        for (c, r) in clean.split('\n').zip(raw.split('\n')) {
            if c != r {
                originals.entry(c).or_default().push(r);
            }
        }
        let mut used: HashMap<&str, usize> = HashMap::new();
        let lines: Vec<&str> = new
            .split('\n')
            .map(|line| match originals.get(line) {
                Some(list) => {
                    let n = used.entry(line).or_default();
                    let original = list[(*n).min(list.len() - 1)];
                    *n += 1;
                    original
                }
                None => line,
            })
            .collect();
        lines.join("\n")
    }

    /// What `edit(path, old, new)` makes of a file whose text is now `raw`. `old` is looked for
    /// in the text as `read` gives it (with the names replaced) and must be there once; the part
    /// that `new` changes is replaced in the file, and what `old` and `new` share at their start
    /// and end keeps the file's own text. When `old` is not in that text, it is looked for in the
    /// file as it is (a script that wrote a name itself).
    pub fn restore_edit(&self, raw: &str, old: &str, new: &str) -> Result<String, EditMiss> {
        let raw_edit = || match if old.is_empty() { 0 } else { raw.matches(old).count() } {
            0 => Err(EditMiss::NotFound),
            1 => Ok(raw.replacen(old, new, 1)),
            n => Err(EditMiss::Many(n)),
        };
        let (clean, spans) = self.clean_spans(raw);
        if spans.is_empty() || old.is_empty() {
            return raw_edit();
        }
        let start = match clean.matches(old).count() {
            0 => return raw_edit(),
            1 => clean.find(old).unwrap_or_default(),
            n => return Err(EditMiss::Many(n)),
        };
        let prefix = common_prefix(old, new);
        let suffix = common_suffix(&old[prefix..], &new[prefix..]);
        let (mut from, mut to) = (start + prefix, start + old.len() - suffix);
        let mut text = new[prefix..new.len() - suffix].to_string();
        // A replaced name that the change cuts into is changed whole, as the script saw it.
        for span in &spans {
            if span.clean.0 < from && from < span.clean.1 {
                text.insert_str(0, &clean[span.clean.0..from]);
                from = span.clean.0;
            }
            if span.clean.0 < to && to < span.clean.1 {
                text.push_str(&clean[to..span.clean.1]);
                to = span.clean.1;
            }
        }
        let (raw_from, raw_to) = (raw_at(&spans, from), raw_at(&spans, to));
        Ok(format!("{}{text}{}", &raw[..raw_from], &raw[raw_to..]))
    }
}

/// Where a position of the cleaned text is in the original. Not for a position inside a
/// replacement.
fn raw_at(spans: &[Span], clean: usize) -> usize {
    let mut at = clean as isize;
    for span in spans.iter().take_while(|s| s.clean.1 <= clean) {
        at += (span.raw.1 - span.raw.0) as isize - (span.clean.1 - span.clean.0) as isize;
    }
    at as usize
}

/// Bytes `a` and `b` share at their start, on a character boundary.
fn common_prefix(a: &str, b: &str) -> usize {
    a.char_indices().zip(b.chars()).find(|((_, x), y)| x != y).map_or_else(|| a.len().min(b.len()), |((i, _), _)| i)
}

/// Bytes `a` and `b` share at their end, on a character boundary.
fn common_suffix(a: &str, b: &str) -> usize {
    a.chars().rev().zip(b.chars().rev()).take_while(|(x, y)| x == y).map(|(x, _)| x.len_utf8()).sum()
}

/// A letter (of any script), a digit, `_` or `-`.
fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '-'
}

/// `name` is at `at` in `text`, as a name to replace.
fn matches_at(text: &str, at: usize, name: &Name) -> bool {
    let end = at + name.text.len();
    if end > text.len() || !text.as_bytes()[at..end].eq_ignore_ascii_case(name.text.as_bytes()) {
        return false;
    }
    if name.short {
        whole_component(text, at, end) || whole_line(text, at, end)
    } else {
        starts_word(text, at) && !text[end..].chars().next().is_some_and(is_word)
    }
}

/// A word starts at `at`: what comes before is no letter, digit, `_` or `-`, or ends an escape.
fn starts_word(text: &str, at: usize) -> bool {
    let before = &text[..at];
    match before.chars().next_back() {
        None => true,
        Some(c) if !is_word(c) => true,
        Some(_) => after_escape(before.as_bytes()),
    }
}

/// `before` ends with an escape whose last character is a letter or a digit: `\t` and the other
/// one-letter backslash escapes, `\uXXXX`, `\xXX`, `\NNN`, `%XX`, `^I` (caret notation) or an
/// ANSI control sequence (`ESC[1;32m`, also written `\x1b[`, `\u001b[`, `\033[`, `\e[` or `^[[`).
fn after_escape(before: &[u8]) -> bool {
    let n = before.len();
    let hex = |b: &[u8]| b.iter().all(u8::is_ascii_hexdigit);
    let tail = |k: usize| if n >= k { &before[n - k..] } else { &[][..] };
    if n >= 2 && before[n - 2] == b'\\' && b"tnrfvab0e".contains(&before[n - 1]) {
        return true;
    }
    if n >= 3 && before[n - 3] == b'%' && hex(tail(2)) {
        return true;
    }
    if n >= 4 && before[n - 4] == b'\\' && matches!(before[n - 3], b'x' | b'X') && hex(tail(2)) {
        return true;
    }
    if n >= 4 && before[n - 4] == b'\\' && tail(3).iter().all(|b| (b'0'..=b'7').contains(b)) {
        return true;
    }
    if n >= 6 && before[n - 6] == b'\\' && before[n - 5] == b'u' && hex(tail(4)) {
        return true;
    }
    if n >= 2 && before[n - 2] == b'^' && before[n - 1].is_ascii_uppercase() {
        return true;
    }
    // A control sequence: `[`, parameter bytes, and a final byte.
    if !(0x40..=0x7e).contains(&before[n - 1]) {
        return false;
    }
    let mut i = n - 1;
    while i > 0 && (0x30..=0x3f).contains(&before[i - 1]) {
        i -= 1;
    }
    if i == 0 || before[i - 1] != b'[' {
        return false;
    }
    let intro = &before[..i - 1];
    intro.ends_with(b"\x1b")
        || [&b"\\x1b"[..], b"\\u001b", b"\\033", b"\\e", b"^["].iter().any(|s| intro.len() >= s.len() && intro[intro.len() - s.len()..].eq_ignore_ascii_case(s))
}

/// The name at `at..end` is a whole component of an absolute path: a `/` before it, and after it
/// a `/` or the end of the path.
fn whole_component(text: &str, at: usize, end: usize) -> bool {
    let bytes = text.as_bytes();
    at > 0 && bytes[at - 1] == b'/' && (end == bytes.len() || b"/ \t\r\n\"'`),;:]}>|&".contains(&bytes[end]))
}

/// The name at `at..end` is a whole line.
fn whole_line(text: &str, at: usize, end: usize) -> bool {
    let bytes = text.as_bytes();
    let starts = at == 0 || bytes[at - 1] == b'\n';
    let ends = end == bytes.len() || bytes[end] == b'\n' || (bytes[end] == b'\r' && (end + 1 == bytes.len() || bytes[end + 1] == b'\n'));
    starts && ends
}

/// The host name as the kernel has it (`gethostname`); None where it cannot be read.
fn host_name() -> Option<String> {
    #[cfg(unix)]
    {
        let mut buffer = vec![0u8; 256];
        // SAFETY: the buffer is valid for its length; gethostname writes at most that many bytes.
        let done = unsafe { libc::gethostname(buffer.as_mut_ptr().cast(), buffer.len()) };
        if done != 0 {
            return None;
        }
        let end = buffer.iter().position(|b| *b == 0).unwrap_or(buffer.len());
        String::from_utf8(buffer[..end].to_vec()).ok().filter(|n| !n.is_empty())
    }
    #[cfg(not(unix))]
    {
        std::env::var("COMPUTERNAME").ok().filter(|n| !n.is_empty())
    }
}

/// macOS: the computer's name (Settings > General > Sharing, often "Alice's MacBook Pro") and its
/// local host name (`Alices-MacBook-Pro`), which commands with the network can read and which the
/// kernel's host name does not always match. Read here, outside the sandbox.
fn mac_names() -> Vec<String> {
    #[cfg(target_os = "macos")]
    {
        ["ComputerName", "LocalHostName"]
            .iter()
            .filter_map(|key| std::process::Command::new("/usr/sbin/scutil").args(["--get", key]).output().ok())
            .filter(|out| out.status.success())
            .filter_map(|out| String::from_utf8(out.stdout).ok())
            .map(|name| name.trim().to_string())
            .filter(|name| !name.is_empty())
            .collect()
    }
    #[cfg(not(target_os = "macos"))]
    {
        Vec::new()
    }
}

/// The login name and the full name of the user who runs Stellarator: the passwd entry (its
/// name field up to the first comma), on macOS the account's full name (`id -F`).
fn account() -> (Option<String>, Option<String>) {
    let from_env = || ["USER", "LOGNAME", "USERNAME"].iter().find_map(|v| std::env::var(v).ok().filter(|n| !n.trim().is_empty()));
    #[cfg(unix)]
    {
        use std::ffi::CStr;
        // SAFETY: getpwuid_r writes the entry into `entry` and its strings into `buffer`, both
        // valid for their sizes; the strings are read only while `buffer` lives.
        let (login, gecos) = unsafe {
            let mut entry: libc::passwd = std::mem::zeroed();
            let mut buffer = vec![0 as libc::c_char; 16 * 1024];
            let mut found: *mut libc::passwd = std::ptr::null_mut();
            let rc = libc::getpwuid_r(libc::getuid(), &mut entry, buffer.as_mut_ptr(), buffer.len(), &mut found);
            if rc != 0 || found.is_null() {
                (None, None)
            } else {
                let text = |p: *const libc::c_char| (!p.is_null()).then(|| CStr::from_ptr(p).to_string_lossy().into_owned());
                (text(entry.pw_name), text(entry.pw_gecos))
            }
        };
        let full = gecos.and_then(|g| g.split(',').next().map(str::trim).map(String::from)).filter(|n| !n.is_empty());
        #[cfg(target_os = "macos")]
        let full = std::process::Command::new("/usr/bin/id")
            .arg("-F")
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|n| n.trim().to_string())
            .filter(|n| !n.is_empty())
            .or(full);
        (login.filter(|n| !n.is_empty()).or_else(from_env), full)
    }
    #[cfg(not(unix))]
    {
        (from_env(), None)
    }
}

// ------------------------------------------------------------------------------ commands at once

/// Commands that may run at once in this Stellarator, over all runs: `STELLARATOR_MAX_COMMANDS`
/// (1 to 4096), or four per processor and at least 8. Each command may start up to 256 processes,
/// so this keeps the runs together under the user's process limit.
pub fn max_commands() -> usize {
    static MAX: OnceLock<usize> = OnceLock::new();
    *MAX.get_or_init(|| {
        let set = std::env::var("STELLARATOR_MAX_COMMANDS").ok().and_then(|v| v.trim().parse::<usize>().ok()).filter(|n| (1..=4096).contains(n));
        set.unwrap_or_else(|| (4 * processors()).max(8))
    })
}

/// Commands that may run at once in one run: two per processor and at least 4, at most
/// [`max_commands`], so that one run leaves room for another.
pub fn max_commands_per_run() -> usize {
    (2 * processors()).max(4).min(max_commands())
}

fn processors() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get())
}

fn shared_slots() -> Arc<Semaphore> {
    static SLOTS: OnceLock<Arc<Semaphore>> = OnceLock::new();
    SLOTS.get_or_init(|| Arc::new(Semaphore::new(max_commands()))).clone()
}

/// A run's share of the commands that may run at once, and the whole Stellarator's.
#[derive(Clone, Debug)]
struct CommandSlots {
    run: Arc<Semaphore>,
    shared: Arc<Semaphore>,
}

impl CommandSlots {
    /// A slot of the run's, then of the whole Stellarator's. Dropping them frees them.
    async fn take(&self) -> Option<(OwnedSemaphorePermit, OwnedSemaphorePermit)> {
        let run = self.run.clone().acquire_owned().await.ok()?;
        let shared = self.shared.clone().acquire_owned().await.ok()?;
        Some((run, shared))
    }
}

// ------------------------------------------------------------------------------ the run and its samples

/// What every sample of a `repl` run starts from.
pub struct ReplRun {
    pub(crate) setup: ReplSetup,
    network: bool,
    /// Where the samples' workspaces go; None for a run with neither shell nor file helpers.
    workspaces: Option<Workspaces>,
    template: Option<PathBuf>,
    /// Keep the template's version-control folders.
    template_vcs: bool,
    scrub: Scrub,
    commands: CommandSlots,
}

impl ReplRun {
    /// Checks that the run can start here and opens the folder for its workspaces. Err is the
    /// reason the run cannot go on (it pauses with it).
    pub async fn open(snapshot: &CodeToolSnapshot, options: &CodeModeOptions, limits: ReplLimits, allowed: Allowed) -> Result<ReplRun, String> {
        let setup = repl_setup(snapshot, options, limits);
        let template = options.workspace_template.as_ref().map(PathBuf::from);
        if (setup.shell || template.is_some()) && !allowed.shell {
            let why = if setup.shell { stellarator_core::config::SHELL_BLOCKED } else { stellarator_core::config::TEMPLATE_BLOCKED };
            return Err(why.to_string());
        }
        if setup.shell && options.network && !allowed.shell_network {
            return Err(stellarator_core::config::SHELL_NETWORK_BLOCKED.to_string());
        }
        let needs_workspace = setup.shell || setup.read || setup.write || setup.edit;
        let (shell, check_template) = (setup.shell, template.clone());
        let opened = tokio::task::spawn_blocking(move || -> Result<(Option<Workspaces>, Scrub), String> {
            if shell {
                let support = stellarator_shell::support();
                if !support.available {
                    return Err(no_sandbox_message("Commands cannot run here", support.reason.as_deref()));
                }
            }
            let scrub = Scrub::for_this_computer();
            if !needs_workspace {
                return Ok((None, scrub));
            }
            let workspaces = Workspaces::open_default().map_err(|e| e.to_string())?;
            if check_template.is_some() {
                // One copy now: a template that is gone or too large stops the run, not every sample.
                let options = WorkspaceOptions { template: check_template, ..WorkspaceOptions::default() };
                workspaces.create(&options).map_err(|e| e.to_string())?;
            }
            Ok((Some(workspaces), scrub))
        })
        .await
        .map_err(|e| format!("The workspaces could not be opened: {e}."))??;
        let (workspaces, scrub) = opened;
        let commands = CommandSlots { run: Arc::new(Semaphore::new(max_commands_per_run())), shared: shared_slots() };
        Ok(ReplRun { setup, network: options.network, workspaces, template, template_vcs: options.template_vcs, scrub, commands })
    }

    /// The names this run keeps out of the data, in place of this computer's (for tests).
    pub fn set_scrub(&mut self, scrub: Scrub) {
        self.scrub = scrub;
    }

    /// At most `per_run` commands of this run at once, and at most as many as `shared` has
    /// permits over every run that shares it (for tests; runs share [`max_commands`]).
    pub fn set_command_slots(&mut self, per_run: usize, shared: Arc<Semaphore>) {
        self.commands = CommandSlots { run: Arc::new(Semaphore::new(per_run.max(1))), shared };
    }

    /// A sample's workspace and JavaScript context. Err: the sample fails.
    pub async fn start_sample(&self) -> Result<SampleRepl, String> {
        let workspace = match &self.workspaces {
            Some(workspaces) => {
                let (workspaces, template, keep_vcs) = (workspaces.clone(), self.template.clone(), self.template_vcs);
                let made = tokio::task::spawn_blocking(move || -> Result<Workspace, String> {
                    let copied = template.is_some();
                    let workspace = workspaces
                        .create(&WorkspaceOptions { template, ..WorkspaceOptions::default() })
                        .map_err(|e| format!("The sample's workspace could not be made: {e}"))?;
                    if copied && !keep_vcs {
                        // Dropping the workspace on an error deletes it.
                        leave_out_vcs(workspace.path()).map_err(|e| format!("The sample's workspace could not be made: {e}"))?;
                        // The size and entries the caps count, without them.
                        let _ = workspace.measure();
                    }
                    Ok(workspace)
                })
                .await
                .map_err(|e| format!("The sample's workspace could not be made: {e}."))??;
                Some(Arc::new(made))
            }
            None => None,
        };
        let session = ReplSession::start(self.setup.clone()).await?;
        Ok(SampleRepl {
            session,
            workspace,
            setup: self.setup.clone(),
            network: self.network,
            scrub: self.scrub.clone(),
            commands: self.commands.clone(),
            files: Arc::new(Mutex::new(())),
        })
    }
}

/// Deletes the version-control folders ([`VCS_FOLDERS`]) at every depth of `root`, without
/// following links. A `.git` that is a file (a worktree's or a submodule's pointer) goes too.
fn leave_out_vcs(root: &Path) -> Result<(), String> {
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        let entries = std::fs::read_dir(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("{}: {e}", folder.display()))?;
            let kind = entry.file_type().map_err(|e| format!("{}: {e}", entry.path().display()))?;
            let path = entry.path();
            if VCS_FOLDERS.iter().any(|name| entry.file_name() == *name) {
                let removed = if kind.is_dir() { std::fs::remove_dir_all(&path) } else { std::fs::remove_file(&path) };
                removed.map_err(|e| format!("the template's {} could not be left out: {e}", path.display()))?;
            } else if kind.is_dir() {
                folders.push(path);
            }
        }
    }
    Ok(())
}

/// A stream of a command as a script gets it: all of it, or its beginning and its end around a
/// line that says how many bytes the sandbox dropped.
fn kept(captured: &Captured) -> String {
    if !captured.truncated() {
        return captured.text.clone();
    }
    format!("{}\n[... {} bytes omitted ...]\n{}", captured.text, captured.omitted_bytes, captured.tail)
}

/// A file helper's error as a script reads it.
fn file_error(error: ShellError) -> HostError {
    let text = error.to_string();
    // "(os error 2)" is the operating system's number, of no use to a model.
    let text = match text.rfind(" (os error ") {
        Some(at) if text.ends_with(')') => text[..at].to_string(),
        _ => text,
    };
    HostError::Thrown(text)
}

/// Runs a file helper's work on this thread (`block_in_place` hands the runtime's other tasks to
/// another thread meanwhile), so that a helper call has finished by the time its future has: when
/// a script ends, a call that had not started does not run, and none is left halfway, done but
/// recorded as unfinished.
fn in_place<T>(work: impl FnOnce() -> T) -> T {
    use tokio::runtime::{Handle, RuntimeFlavor};
    match Handle::try_current().map(|h| h.runtime_flavor()) {
        Ok(RuntimeFlavor::MultiThread) => tokio::task::block_in_place(work),
        _ => work(),
    }
}

/// One sample's REPL: its workspace and its JavaScript context, both gone when this is dropped.
pub struct SampleRepl {
    pub(crate) session: ReplSession,
    workspace: Option<Arc<Workspace>>,
    /// What the run's scripts may use: checked again here, whatever a script sends.
    setup: ReplSetup,
    network: bool,
    scrub: Scrub,
    commands: CommandSlots,
    /// One file helper call at a time: `write` replaces a file in two steps and `edit` reads,
    /// then writes.
    files: Arc<Mutex<()>>,
}

impl Drop for SampleRepl {
    fn drop(&mut self) {
        // Deleting the folder can take a while: off the async threads where there is a runtime.
        if let (Some(workspace), Ok(runtime)) = (self.workspace.take(), tokio::runtime::Handle::try_current()) {
            runtime.spawn_blocking(move || {
                // The last holder deletes it. A folder that could not be deleted is tried again
                // when its slot is next taken, or by the next sweep.
                if let Ok(workspace) = Arc::try_unwrap(workspace) {
                    if let Err(error) = workspace.close() {
                        tracing::warn!(%error, "a sample's workspace could not be deleted");
                    }
                }
            });
        }
    }
}

impl SampleRepl {
    /// The sample's JavaScript context.
    pub fn session(&self) -> &ReplSession {
        &self.session
    }

    /// The sample's workspace folder, as commands see it.
    pub fn workspace_path(&self) -> Option<&std::path::Path> {
        self.workspace.as_deref().map(Workspace::path)
    }

    /// One command, with bash, in the sample's workspace, inside the sandbox. It waits for a
    /// free slot ([`max_commands_per_run`], [`max_commands`]) within `time_left`.
    pub async fn shell(&self, command: String, env: Vec<(String, String)>, time_left: Duration) -> Result<ShellResult, HostError> {
        let (true, Some(workspace)) = (self.setup.shell, &self.workspace) else {
            return Err(HostError::Thrown("This run has no shell.".into()));
        };
        let deadline = Instant::now() + time_left;
        let Ok(Some(_slots)) = tokio::time::timeout(time_left, self.commands.take()).await else {
            return Err(HostError::Thrown(
                "The command did not start: as many commands as may run at once were running until the script's time ran out.".into(),
            ));
        };
        let time_left = deadline.saturating_duration_since(Instant::now());
        let options = RunOptions { timeout: time_left, network: self.network, max_output_bytes: COMMAND_OUTPUT_BYTES, env, ..RunOptions::default() };
        let output = match workspace.run(&command, &options).await {
            Ok(output) => output,
            // The script's own mistake: a variable name that cannot be one.
            Err(ShellError::InvalidOption(message)) => return Err(HostError::Thrown(message)),
            Err(e) => return Err(HostError::Fatal(format!("A command could not be run in the sandbox: {e}"))),
        };
        let mut stderr = self.scrub.clean(&kept(&output.stderr));
        let limit = output.limit.map(|hit| {
            let (name, note) = match hit {
                LimitHit::WorkspaceSize => ("workspace_size", format!("the working directory grew past its limit of {} bytes", workspace.max_bytes())),
                LimitHit::WorkspaceEntries => (
                    "workspace_entries",
                    format!("the working directory has more than {} files and folders", workspace.max_entries()),
                ),
                LimitHit::Memory => ("memory", "a process used more memory than the limit".to_string()),
                LimitHit::Processes => ("processes", "the command started more processes than the limit".to_string()),
            };
            if !stderr.is_empty() && !stderr.ends_with('\n') {
                stderr.push('\n');
            }
            stderr.push_str(&format!("[stopped: {note}]\n"));
            name.to_string()
        });
        Ok(ShellResult {
            exit_code: output.exit_code,
            signal: output.signal,
            stdout: self.scrub.clean(&kept(&output.stdout)),
            stderr,
            timed_out: output.timed_out,
            limit,
        })
    }

    /// A file helper's call, confined to the sample's workspace. It runs to its end once
    /// started ([`in_place`]), one at a time.
    pub async fn file(&self, op: FileOp) -> Result<String, HostError> {
        let (name, on) = match &op {
            FileOp::Read { .. } => ("read", self.setup.read),
            FileOp::Write { .. } => ("write", self.setup.write),
            FileOp::Edit { .. } => ("edit", self.setup.edit),
        };
        let Some(workspace) = self.workspace.clone().filter(|_| on) else {
            return Err(HostError::Thrown(format!("This run has no {name} helper.")));
        };
        let (scrub, files) = (self.scrub.clone(), self.files.clone());
        in_place(move || {
            let _one_at_a_time = files.lock();
            file_op(&workspace, &scrub, op)
        })
        .map_err(file_error)
    }
}

/// A file helper's work, with the names of [`Scrub`] replaced in what `read` gives and put back
/// by `write` and `edit`.
fn file_op(workspace: &Workspace, scrub: &Scrub, op: FileOp) -> Result<String, ShellError> {
    match op {
        FileOp::Read { path } => workspace.read_to_string(&path).map(|text| scrub.clean(&text)),
        FileOp::Write { path, text } if scrub.is_empty() => workspace.write(&path, text).map(|()| String::new()),
        FileOp::Write { path, text } => {
            // A file that is there and is text: lines the script left as `read` gave them keep
            // the file's own names.
            let text = match workspace.read_to_string(&path) {
                Ok(raw) => scrub.restore_write(&raw, &text),
                Err(_) => text,
            };
            workspace.write(&path, text).map(|()| String::new())
        }
        FileOp::Edit { path, old_text, new_text } if scrub.is_empty() => workspace.edit(&path, &old_text, &new_text).map(|()| String::new()),
        FileOp::Edit { path, old_text, new_text } => {
            let raw = workspace.read_to_string(&path)?;
            match scrub.restore_edit(&raw, &old_text, &new_text) {
                Ok(text) => workspace.write(&path, text).map(|()| String::new()),
                Err(EditMiss::NotFound) => Err(ShellError::NoMatch { path: PathBuf::from(&path) }),
                Err(EditMiss::Many(count)) => Err(ShellError::MultipleMatches { path: PathBuf::from(&path), count }),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_host_name_is_replaced_as_a_whole_word() {
        let scrub = Scrub::for_name("Alices-MacBook-Pro.local");
        assert_eq!(scrub.clean("alices-macbook-pro.local\n"), "localhost\n");
        assert_eq!(scrub.clean("Darwin Alices-MacBook-Pro.local 25.1.0 Darwin Kernel"), "Darwin localhost 25.1.0 Darwin Kernel");
        assert_eq!(scrub.clean("user@Alices-MacBook-Pro:~/work$ ls"), "user@localhost:~/work$ ls");
        assert_eq!(scrub.clean("ALICES-MACBOOK-PRO.lan and alices-macbook-pro"), "localhost.lan and localhost");
        // Part of a longer word: another name.
        assert_eq!(scrub.clean("alices-macbook-pro-2 xalices-macbook-pro"), "alices-macbook-pro-2 xalices-macbook-pro");
        assert_eq!(scrub.clean("héllo Alices-MacBook-Pro ☃"), "héllo localhost ☃");
        assert_eq!(scrub.clean(""), "");
        // A host named localhost, or without a name: nothing to replace.
        assert_eq!(Scrub::for_name("localhost").clean("localhost build"), "localhost build");
        assert_eq!(Scrub::for_name("").clean("anything"), "anything");
        // An ordinary word as the name is replaced as a word.
        assert_eq!(Scrub::for_name("build").clean("build: build-essential rebuild Build\n"), "localhost: build-essential rebuild localhost\n");
        assert_eq!(Scrub::for_name("box.example.com").clean("box.example.com box box.other"), "localhost localhost localhost.other");
    }

    #[test]
    fn a_name_after_an_escape_is_a_word_of_its_own() {
        let scrub = Scrub::for_name("alices-macbook-pro");
        for (text, want) in [
            // JSON and Python's repr of a tab-separated /etc/hosts line, and of a line break.
            ("127.0.1.1\\talices-macbook-pro", "127.0.1.1\\tlocalhost"),
            ("x\\nAlices-MacBook-Pro y", "x\\nlocalhost y"),
            ("a\\ralices-macbook-pro", "a\\rlocalhost"),
            ("\\u0009alices-macbook-pro", "\\u0009localhost"),
            ("\\x09alices-macbook-pro", "\\x09localhost"),
            ("\\011alices-macbook-pro", "\\011localhost"),
            // cat -A and sed -n l.
            ("127.0.1.1^Ialices-macbook-pro$", "127.0.1.1^Ilocalhost$"),
            // A URL.
            ("a%20alices-macbook-pro", "a%20localhost"),
            ("host=%3Dalices-macbook-pro%2F", "host=%3Dlocalhost%2F"),
            // ANSI colors, as printed and as escaped in JSON or a log.
            ("\x1b[1;32malices-macbook-pro\x1b[0m", "\x1b[1;32mlocalhost\x1b[0m"),
            ("\\u001b[32malices-macbook-pro\\u001b[0m", "\\u001b[32mlocalhost\\u001b[0m"),
            ("\\x1b[32malices-macbook-pro", "\\x1b[32mlocalhost"),
            ("\\033[32malices-macbook-pro", "\\033[32mlocalhost"),
            ("^[[32malices-macbook-pro", "^[[32mlocalhost"),
        ] {
            assert_eq!(scrub.clean(text), want, "{text}");
        }
        // Still part of a longer word: no escape before it.
        assert_eq!(scrub.clean("talices-macbook-pro 32malices-macbook-pro"), "talices-macbook-pro 32malices-macbook-pro");
    }

    #[test]
    fn letters_of_every_script_make_a_word() {
        let scrub = Scrub::for_name("box");
        assert_eq!(scrub.clean("ébox boxé 仮box想 box"), "ébox boxé 仮box想 localhost");
        assert_eq!(scrub.clean("Ωbox box日本 (box)"), "Ωbox box日本 (localhost)");
    }

    #[test]
    fn a_short_name_is_replaced_only_as_a_path_component_or_a_line() {
        let scrub = Scrub::for_name("vm");
        assert_eq!(scrub.clean("vm\n"), "localhost\n");
        assert_eq!(scrub.clean("first\nVM\r\nlast vm"), "first\nlocalhost\r\nlast vm");
        assert_eq!(scrub.clean("/home/vm/x /srv/vm vm:/bin/sh /a/vm:/b"), "/home/localhost/x /srv/localhost vm:/bin/sh /a/localhost:/b");
        // Everywhere else it is text.
        for text in ["require(\"node:vm\")", "the vm is up", "vm/x", "/vm.txt", "/vmware", "kvm"] {
            assert_eq!(scrub.clean(text), text);
        }
        let user = Scrub::new(&[], Some("a"), None);
        assert_eq!(user.clean("a b c\na\n/home/a/notes"), "a b c\nuser\n/home/user/notes");
    }

    #[test]
    fn the_users_names_are_replaced_and_generic_ones_are_not() {
        let scrub = Scrub::new(&["Alice’s MacBook Pro".into(), "alices-mbp".into()], Some("alice"), Some("Alice Example"));
        assert_eq!(
            scrub.clean("Author: Alice Example <alice@corp.example.com>\n/Users/alice/src on Alice’s MacBook Pro (Alice's MacBook Pro), alices-mbp"),
            "Author: User <user@corp.example.com>\n/Users/user/src on localhost (localhost), localhost"
        );
        // The login name of an account of the system, and the words of the workspaces' paths.
        let generic = Scrub::new(&["tmp".into()], Some("root"), Some("stellarator"));
        assert!(generic.is_empty(), "{generic:?}");
        assert_eq!(generic.clean("root /var/tmp/stellarator/1/workspace"), "root /var/tmp/stellarator/1/workspace");
        assert!(Scrub::new(&[], Some("ubuntu"), Some("")).is_empty());
        assert!(Scrub::new(&[], Some("test"), Some("Build")).is_empty());
    }

    #[test]
    fn write_and_edit_keep_the_names_the_script_did_not_change() {
        // A host named like a common word.
        let scrub = Scrub::for_name("ubuntu");
        let raw = "FROM ubuntu:24.04\nRUN apt-get update\nLABEL host=ubuntu\n";
        let read = scrub.clean(raw);
        assert_eq!(read, "FROM localhost:24.04\nRUN apt-get update\nLABEL host=localhost\n");
        // Read, change one other line, write: the untouched lines keep their bytes.
        let changed = read.replace("apt-get update", "apt-get update && apt-get install -y git");
        assert_eq!(scrub.restore_write(raw, &changed), "FROM ubuntu:24.04\nRUN apt-get update && apt-get install -y git\nLABEL host=ubuntu\n");
        // A line the script changed is written as it wrote it.
        assert_eq!(scrub.restore_write(raw, "FROM localhost:22.04 AS build\n"), "FROM localhost:22.04 AS build\n");
        // Edit with text from read: only the changed part is replaced.
        assert_eq!(scrub.restore_edit(raw, "FROM localhost:24.04", "FROM localhost:22.04").unwrap(), raw.replace("24.04", "22.04"));
        assert_eq!(
            scrub.restore_edit(raw, "RUN apt-get update\nLABEL host=localhost", "RUN apt-get update\nLABEL host=localhost team=x").unwrap(),
            "FROM ubuntu:24.04\nRUN apt-get update\nLABEL host=ubuntu team=x\n"
        );
        // A change inside a replaced name changes it whole, as the script saw it.
        assert_eq!(scrub.restore_edit(raw, "host=localhost", "host=localhorse").unwrap(), raw.replace("host=ubuntu", "host=localhorse"));
        // The rules of one match hold for the text as read; the file's own text is the fallback.
        assert_eq!(scrub.restore_edit(raw, "localhost", "x"), Err(EditMiss::Many(2)));
        assert_eq!(scrub.restore_edit(raw, "nothing", "x"), Err(EditMiss::NotFound));
        assert_eq!(scrub.restore_edit(raw, "", "x"), Err(EditMiss::NotFound));
        assert_eq!(scrub.restore_edit(raw, "FROM ubuntu", "FROM debian").unwrap(), raw.replace("FROM ubuntu", "FROM debian"));
        // A file without the names is edited as it is.
        assert_eq!(scrub.restore_edit("a b a", "b", "c").unwrap(), "a c a");
        assert_eq!(scrub.restore_write("plain\n", "new\n"), "new\n");
    }

    #[test]
    fn the_reason_without_a_sandbox_is_a_sentence() {
        let ways = format!(" {SHELL_WAYS_OUT}");
        assert_eq!(no_sandbox_message("Commands cannot run here", Some("No such file or directory (os error 2)")), format!("Commands cannot run here: No such file or directory (os error 2).{ways}"));
        assert_eq!(no_sandbox_message("Commands cannot run here", Some("Windows has no sandbox.")), format!("Commands cannot run here: Windows has no sandbox.{ways}"));
        assert_eq!(no_sandbox_message("Lead", None), format!("Lead: this computer has no sandbox for commands.{ways}"));
    }

    #[test]
    fn output_the_sandbox_cut_says_so() {
        let whole = Captured { text: "all of it\n".into(), tail: String::new(), omitted_bytes: 0, total_bytes: 10 };
        assert_eq!(kept(&whole), "all of it\n");
        let cut = Captured { text: "start".into(), tail: "end\n".into(), omitted_bytes: 4096, total_bytes: 4105 };
        assert_eq!(kept(&cut), "start\n[... 4096 bytes omitted ...]\nend\n");
    }

    #[test]
    fn file_errors_read_without_the_systems_number() {
        let missing = ShellError::NoMatch { path: "a.txt".into() };
        assert_eq!(file_error(missing), HostError::Thrown("The text to replace was not found in a.txt".into()));
    }

    #[test]
    fn version_control_folders_are_left_out_at_every_depth() {
        let dir = tempfile_dir();
        for path in [".git/objects", "src", "vendor/lib/.hg", "vendor/lib/src", "old/.svn"] {
            std::fs::create_dir_all(dir.join(path)).unwrap();
        }
        std::fs::write(dir.join(".git/config"), "[remote \"origin\"]\n").unwrap();
        std::fs::write(dir.join("sub.git"), "kept").unwrap();
        std::fs::write(dir.join("src/.git"), "gitdir: /home/alice/repo/.git/modules/src\n").unwrap();
        std::fs::write(dir.join(".gitignore"), "target\n").unwrap();
        leave_out_vcs(&dir).unwrap();
        let mut left: Vec<String> = Vec::new();
        let mut stack = vec![dir.clone()];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).unwrap().flatten() {
                left.push(e.path().strip_prefix(&dir).unwrap().display().to_string().replace('\\', "/"));
                if e.file_type().unwrap().is_dir() {
                    stack.push(e.path());
                }
            }
        }
        left.sort();
        assert_eq!(left, [".gitignore", "old", "src", "sub.git", "vendor", "vendor/lib", "vendor/lib/src"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn tempfile_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("stellarator-repl-test-{}-{}", std::process::id(), fastrand::u64(..)));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
}
