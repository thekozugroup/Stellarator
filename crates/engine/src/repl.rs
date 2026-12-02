//! The run's side of the `repl` format: what a script's `$`, `read`, `write`, `edit` and `tools`
//! reach.
//!
//! - [`ReplRun`], one per run: the run's settings, the folder that holds the workspaces, and the
//!   host name to keep out of the data.
//! - [`SampleRepl`], one per sample: the sample's workspace (`crates/shell`: a scratch folder,
//!   deleted when the sample ends) and its JavaScript context (`stellarator_codemode::ReplSession`).
//!   Nothing is shared between samples.
//!
//! Every shell command goes through `stellarator_shell::Workspace::run`, which runs it with bash
//! inside the operating system's sandbox or not at all: there is no other way to run a command
//! here. The file helpers go through the workspace's own, which cannot leave it.
//!
//! What a command prints reaches the script (and so the model, the trace and the exports) with
//! the computer's host name replaced by `localhost` ([`Scrub`]); a file's text read with `read`
//! gets the same.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use stellarator_codemode::{repl_setup, FileOp, HostError, ReplLimits, ReplSession, ReplSetup, ShellResult};
use stellarator_core::schemas::{CodeModeOptions, CodeToolSnapshot};
use stellarator_shell::{Captured, Error as ShellError, LimitHit, RunOptions, Workspace, WorkspaceOptions, Workspaces};

/// The most bytes of a command's stdout, and of its stderr, a script gets: the first and the
/// last half of it. More than the sandbox's default, since a script reads output with code.
pub const COMMAND_OUTPUT_BYTES: usize = 1024 * 1024;

/// What replaces the host name in what a script reads.
pub const HOST_PLACEHOLDER: &str = "localhost";

/// The ways out when a run wants the shell on a computer that cannot run commands.
pub const SHELL_WAYS_OUT: &str = "Turn the shell off (the file helpers and MCP tools still work), or run Stellarator on macOS, on \
     Linux 6.2 or later, or in the Docker image on such a host.";

/// Replaces the computer's host name in text a script reads.
///
/// A command sees the host name (`hostname`, `uname -a`, a shell prompt in a log), and on many
/// computers it holds the owner's name. Every whole-word occurrence of the name, and of its first
/// label (`alices-mac` of `alices-mac.local`), becomes `localhost`, whatever its letters' case. A
/// word here is a run of letters, digits, `_` and `-`. A host named with an ordinary word has that
/// word replaced wherever a command prints it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scrub {
    /// The names to replace, lowercase, longest first.
    names: Vec<String>,
}

impl Scrub {
    /// For this computer.
    pub fn for_this_host() -> Scrub {
        Scrub::for_name(&host_name().unwrap_or_default())
    }

    /// For a host named `name`.
    pub fn for_name(name: &str) -> Scrub {
        let full = name.trim().trim_end_matches('.').to_ascii_lowercase();
        let short = full.split('.').next().unwrap_or_default().to_string();
        let mut names: Vec<String> = [full, short].into_iter().filter(|n| !n.is_empty() && n != HOST_PLACEHOLDER).collect();
        names.dedup();
        Scrub { names }
    }

    /// `text` with the host name replaced.
    pub fn clean(&self, text: &str) -> String {
        if self.names.is_empty() || text.is_empty() {
            return text.to_string();
        }
        // ASCII lowercase keeps every byte's position.
        let lower = text.to_ascii_lowercase();
        let (bytes, low) = (text.as_bytes(), lower.as_bytes());
        let in_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'-';
        let mut out = String::with_capacity(text.len());
        let (mut copied, mut at) = (0usize, 0usize);
        while at < bytes.len() {
            let hit = self.names.iter().find(|name| {
                let end = at + name.len();
                low[at..].starts_with(name.as_bytes()) && (at == 0 || !in_word(bytes[at - 1])) && (end == bytes.len() || !in_word(bytes[end]))
            });
            match hit {
                Some(name) => {
                    out.push_str(&text[copied..at]);
                    out.push_str(HOST_PLACEHOLDER);
                    at += name.len();
                    copied = at;
                }
                None => at += 1,
            }
        }
        out.push_str(&text[copied..]);
        out
    }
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

/// What every sample of a `repl` run starts from.
pub struct ReplRun {
    pub(crate) setup: ReplSetup,
    network: bool,
    /// Where the samples' workspaces go; None for a run with neither shell nor file helpers.
    workspaces: Option<Workspaces>,
    template: Option<PathBuf>,
    scrub: Scrub,
}

impl ReplRun {
    /// Checks that the run can start here and opens the folder for its workspaces. Err is the
    /// reason the run cannot go on (it pauses with it).
    pub async fn open(snapshot: &CodeToolSnapshot, options: &CodeModeOptions, limits: ReplLimits, allow_shell: bool) -> Result<ReplRun, String> {
        let setup = repl_setup(snapshot, options, limits);
        let template = options.workspace_template.as_ref().map(PathBuf::from);
        if (setup.shell || template.is_some()) && !allow_shell {
            let why = if setup.shell { stellarator_core::config::SHELL_BLOCKED } else { stellarator_core::config::TEMPLATE_BLOCKED };
            return Err(why.to_string());
        }
        let needs_workspace = setup.shell || setup.read || setup.write || setup.edit;
        let (shell, check_template) = (setup.shell, template.clone());
        let opened = tokio::task::spawn_blocking(move || -> Result<Option<Workspaces>, String> {
            if shell {
                let support = stellarator_shell::support();
                if !support.available {
                    let reason = support.reason.clone().unwrap_or_else(|| "this computer has no sandbox for commands".into());
                    return Err(format!("Commands cannot run here: {reason} {SHELL_WAYS_OUT}"));
                }
            }
            if !needs_workspace {
                return Ok(None);
            }
            let workspaces = Workspaces::open_default().map_err(|e| e.to_string())?;
            if check_template.is_some() {
                // One copy now: a template that is gone or too large stops the run, not every sample.
                let options = WorkspaceOptions { template: check_template, ..WorkspaceOptions::default() };
                workspaces.create(&options).map_err(|e| e.to_string())?;
            }
            Ok(Some(workspaces))
        })
        .await
        .map_err(|e| format!("The workspaces could not be opened: {e}."))??;
        Ok(ReplRun { setup, network: options.network, workspaces: opened, template, scrub: Scrub::for_this_host() })
    }

    /// A sample's workspace and JavaScript context. Err: the sample fails.
    pub async fn start_sample(&self) -> Result<SampleRepl, String> {
        let workspace = match &self.workspaces {
            Some(workspaces) => {
                let (workspaces, template) = (workspaces.clone(), self.template.clone());
                let made = tokio::task::spawn_blocking(move || workspaces.create(&WorkspaceOptions { template, ..WorkspaceOptions::default() }))
                    .await
                    .map_err(|e| format!("The sample's workspace could not be made: {e}."))?
                    .map_err(|e| format!("The sample's workspace could not be made: {e}"))?;
                Some(Arc::new(made))
            }
            None => None,
        };
        let session = ReplSession::start(self.setup.clone()).await?;
        Ok(SampleRepl { session, workspace, network: self.network, scrub: self.scrub.clone() })
    }
}

/// One sample's REPL: its workspace and its JavaScript context, both gone when this is dropped.
pub struct SampleRepl {
    pub(crate) session: ReplSession,
    workspace: Option<Arc<Workspace>>,
    network: bool,
    scrub: Scrub,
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

    /// One command, with bash, in the sample's workspace, inside the sandbox.
    pub async fn shell(&self, command: String, env: Vec<(String, String)>, time_left: Duration) -> Result<ShellResult, HostError> {
        let Some(workspace) = &self.workspace else {
            return Err(HostError::Thrown("This run has no shell.".into()));
        };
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

    /// A file helper's call, confined to the sample's workspace.
    pub async fn file(&self, op: FileOp) -> Result<String, HostError> {
        let Some(workspace) = self.workspace.clone() else {
            return Err(HostError::Thrown("This run has no file helpers.".into()));
        };
        let scrub = self.scrub.clone();
        tokio::task::spawn_blocking(move || match op {
            FileOp::Read { path } => workspace.read_to_string(&path).map(|text| scrub.clean(&text)),
            FileOp::Write { path, text } => workspace.write(&path, text).map(|()| String::new()),
            FileOp::Edit { path, old_text, new_text } => workspace.edit(&path, &old_text, &new_text).map(|()| String::new()),
        })
        .await
        .map_err(|e| HostError::Fatal(format!("A file helper stopped: {e}.")))?
        .map_err(file_error)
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
}
