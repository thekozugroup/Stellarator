//! The `repl` format: Stellarator's REPL, after Claude Code's experimental Code Mode
//! (code.claude.com/docs/en/code-mode). The model gets one tool, `REPL`, whose input is
//! `{"code": string}`: a JavaScript script that runs shell commands with `$`, edits files with
//! `edit`, `read` and `write`, and calls the run's MCP tools as methods of `tools`.
//!
//! Claude Code's page documents the tool's name and input, top-level `await`, `$` with `.text()`
//! and `.nothrow()`, `edit(path, old, new)`, the last expression as the result with promises in
//! it resolved, and the result's field names (`result`, `stdout`, `stderr`, `toolsUsed`,
//! `error`). The tool's description, the result's text, how code calls MCP tools, `read` and
//! `write`, and whether variables persist are not published: those are Stellarator's own here.
//!
//! - [`repl_tool`]: the tool's definition for a run, with a description that states what that
//!   run's scripts have.
//! - [`ReplSession`]: one sample's JavaScript context, on a thread of its own, kept across the
//!   sample's scripts. [`ReplSession::run`] runs one script and returns what the model receives.
//! - [`ReplHost`]: the run's side: shell commands, file helpers and MCP tools. This crate runs
//!   no command and opens no file itself.
//!
//! How a script runs: js/stellarator.js (`replScript`) rewrites its top-level `let`, `const` and
//! `class` into `var`, so that a name can be declared again and a script that fails does not
//! leave names unusable; the result is evaluated as global code with top-level await (QuickJS's
//! async evaluation), which keeps top-level declarations for the next script. js/repl.js is what
//! a script has.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use futures::future::BoxFuture;
use futures::stream::{FuturesUnordered, StreamExt};
use rquickjs::context::EvalOptions;
use rquickjs::loader::{ImportAttributes, Loader, Resolver};
use rquickjs::module::Declared;
use rquickjs::promise::PromiseState;
use rquickjs::{Context, Ctx, Function, Module, Object, Promise, Value as JsValue};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use stellarator_api::{
    CodeExecution, CodeFormat, CodeMethod, CodeModeOptions, CodeNamespace, CodeStatus, CodeToolSnapshot, InnerCallKind,
    InnerToolCall, LiveCode, ShellCall, ToolSnapshotServer, ToolSnapshotTool, REPL_FORMAT, REPL_TOOL_PATTERN,
};

use crate::mcp::unwrap_mcp_result;
use crate::memory::{self, Memory};
use crate::sandbox::{CallAnswer, Execution, MAX_CALLS, PARALLEL_CALLS};
use crate::util::{self, describe};
use crate::{CodeTool, SelectedServer};

/// The prelude of a sample's context: one function of `host`.
const PRELUDE: &str = concat!(
    "(function (host) {\n\"use strict\";\n",
    include_str!("../js/cloudflare-runtime.js"),
    "\n",
    include_str!("../js/v8-json.js"),
    "\n",
    include_str!("../js/workers-globals.js"),
    "\n",
    include_str!("../js/repl.js"),
    "\n})"
);

/// The file name of a script in error stacks (js/workers-globals.js reads it as the model's code).
const SCRIPT_NAME: &str = "repl";
/// The thread's stack and QuickJS's share of it.
const THREAD_STACK: usize = 8 * 1024 * 1024;
const JS_STACK: usize = 1024 * 1024;
/// Extra memory for reading the outcome after a script ran out.
const RENDER_MEMORY: usize = 256 * 1024 * 1024;
/// Extra memory to compile and start a script in a context within this much of its limit: enough
/// for a short script that sets what earlier scripts keep to null.
const START_ROOM: usize = 64 * 1024;
/// After a script's time is up: how long what it left queued may still be interrupted, and how
/// long its commands get to hand over what they printed.
const WIND_DOWN: Duration = Duration::from_secs(1);
/// A command's own timeout is this much later than the script's, so the script always ends first.
const COMMAND_MARGIN: Duration = Duration::from_millis(250);
/// A command in the live view is shown by its first characters.
const LIVE_COMMAND_CHARS: usize = 80;
/// Once a script runs, the thread answers within its time and the wind-down after it (WIND_DOWN
/// for what the script left, and as long again for reading its output): a thread that has not
/// answered this long after the script's time is stuck, and the sample fails. Before the script
/// runs, the thread may wait for the parser it shares with other samples: that wait is given
/// [`STUCK_BEFORE_START`].
const STUCK_AFTER: Duration = Duration::from_secs(10);
const STUCK_BEFORE_START: Duration = Duration::from_secs(300);
/// Names a method of `tools` cannot have (see repl_tool).
const UNUSABLE_METHODS: [&str; 3] = ["then", "toJSON", "__proto__"];

// ------------------------------------------------------------------------------ the tool

/// The tool's input schema.
pub fn repl_parameters() -> Value {
    json!({
        "type": "object",
        "properties": {"code": {"type": "string", "description": "The JavaScript to run"}},
        "required": ["code"],
        "additionalProperties": false
    })
}

/// What the model is told when it calls a tool the run does not offer (the engine's own wording,
/// as in direct mode).
pub fn repl_unknown_tool_message(name: &str, tool_name: &str) -> String {
    format!("There is no tool named \"{name}\". The tools are: {tool_name}.")
}

/// Seconds as a model reads them: `60`, `2.5`.
fn seconds(s: f64) -> String {
    if s.fract() == 0.0 {
        format!("{}", s as i64)
    } else {
        format!("{s}")
    }
}

/// A count as a model reads it: `24,000`.
fn grouped(n: i64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// The default description of the `REPL` tool for a run: Stellarator's text. It states only what
/// the run's scripts have: a part that is off is not mentioned. `{{tools}}` stands for the
/// declarations of the MCP tools.
pub fn repl_description(options: &CodeModeOptions, has_tools: bool) -> String {
    let mut parts: Vec<String> = Vec::new();
    let cut = match options.result_budget() {
        Some((chars, _)) => format!(" A `result`, `stdout` or `stderr` longer than {} characters is cut in the middle.", grouped(chars)),
        None => String::new(),
    };
    parts.push(format!(
        "Run JavaScript in a REPL.\n\n\
         `code` is a script. It may use `await` at the top level. When its last statement is an expression, the value of \
         that expression is the result, and promises in it are awaited. Do not use `return` at the top level. Variables, \
         functions and classes declared at the top level stay defined for the next script of this conversation.\n\n\
         The answer is JSON: `result` (left out when the script has none), `stdout` and `stderr` (what the script wrote with \
         `console.log` and `console.error`), `toolsUsed`, and, when the script failed or was stopped, `error` in place of \
         `result`.{cut}"
    ));
    if options.shell {
        let network = if options.network { "Commands can use the network." } else { "Commands have no network." };
        let heredoc = if options.helpers.write {
            "A value cannot go in the text of a here-document (`<<`): write such a file with `write`."
        } else {
            "A value cannot go in the text of a here-document (`<<`)."
        };
        parts.push(format!(
            "Shell: $`command` runs the command with bash in the working directory.\n\
             - `await $`ls src`` gives `{{ stdout, stderr, exitCode }}` and copies the command's output to `stdout` and `stderr`.\n\
             - `.text()` gives the standard output as a string, `.json()` parses it, `.lines()` iterates over its lines. With \
             these, and with `.quiet()`, the output is not copied to `stdout` and `stderr`.\n\
             - An exit code other than 0 throws an error with `exitCode`, `stdout` and `stderr`. `.nothrow()` gives the output \
             instead.\n\
             - `${{value}}` in the command is passed as one argument, whatever characters it has. An array is passed as one \
             argument per element. {heredoc}\n\
             - Builtins that evaluate a value (`test -v`, `printf -v`, `read`, `let`, `declare -i`, `[[ ... -eq ]]`) can run \
             code in it: pass values to other commands, as plain arguments.\n\
             - `.cwd(dir)` runs the command in another folder. `.env({{ NAME: \"value\" }})` adds environment variables; \
             `HOME`, `TMPDIR` and `PWD` cannot be set.\n\
             - Every command starts a new shell: a `cd` or a variable set in one command is gone in the next, and a process \
             left in the background ends with its command.\n\
             - {network}"
        ));
    }
    let helpers = options.helpers;
    if helpers.any() {
        let mut lines = vec!["Files, with paths relative to the working directory:".to_string()];
        if helpers.read {
            lines.push("- `await read(path)` gives the file's text.".into());
        }
        if helpers.write {
            lines.push("- `await write(path, text)` creates the file or replaces all of it.".into());
        }
        if helpers.edit {
            lines.push(
                "- `await edit(path, oldText, newText)` replaces `oldText` with `newText`. `oldText` must be in the file exactly \
                 once; otherwise it throws and the file stays as it was."
                    .into(),
            );
        }
        parts.push(lines.join("\n"));
    }
    if has_tools {
        parts.push(
            "Tools: each is an async method of `tools`. It takes one object and returns the tool's result. A tool's error \
             throws.\n{{tools}}"
                .to_string(),
        );
    }
    if options.shell || helpers.any() {
        let start = if options.workspace_template.is_some() { "It starts as a copy of a project folder." } else { "It starts empty." };
        // The sandbox lets commands write in the sample's whole folder: the working directory and,
        // beside it, the home and the temporary folders (crates/shell, run.rs: `folder` is the
        // workspace's root).
        let reach = match (options.shell, helpers.any()) {
            (true, true) => {
                "Commands can read the system's programs, and write only in the folder of this conversation that holds the working \
                 directory, `~` and `$TMPDIR`. The file helpers cannot leave the working directory."
            }
            (true, false) => {
                "Commands can read the system's programs, and write only in the folder of this conversation that holds the working \
                 directory, `~` and `$TMPDIR`."
            }
            _ => "The file helpers cannot leave it.",
        };
        parts.push(format!("The working directory is a folder made for this conversation. {start} {reach}"));
    }
    parts.push(format!(
        "Not available: `fetch`, `require`, `import`, `process` and Node.js modules. A script is stopped after {} seconds.",
        seconds(options.timeout_s)
    ));
    parts.join("\n\n")
}

/// The `REPL` tool for `servers` with `options`: its definition, and the methods of `tools` mapped
/// to MCP tools. Err says what cannot be used.
pub fn repl_tool(servers: &[SelectedServer], options: &CodeModeOptions) -> Result<CodeTool, String> {
    let pattern = options.tool_pattern.as_deref().unwrap_or(REPL_TOOL_PATTERN);
    // The keys the type generator names the methods from, in the servers' order.
    let mut entries: Vec<(String, &SelectedServer, &stellarator_api::McpTool)> = Vec::new();
    for s in servers {
        for t in &s.tools {
            entries.push((pattern.replace("{server}", &s.name).replace("{tool}", &t.name), s, t));
        }
    }
    let (mut types, mut methods, mut listed) = (String::new(), Vec::new(), HashMap::<i64, Vec<ToolSnapshotTool>>::new());
    if !entries.is_empty() {
        let spec = json!({
            "description": "{{types}}",
            "namespaces": [{
                "name": "tools",
                "tools": entries.iter().map(|(key, _, t)| json!([key, crate::tool_descriptor(t)])).collect::<Vec<_>>(),
            }],
        });
        let built: Value = serde_json::from_str(&util::code_tool_json(spec.to_string())?).map_err(|e| e.to_string())?;
        types = built["types"].as_str().unwrap_or_default().to_string();
        let mut seen: HashMap<String, String> = HashMap::new();
        let mut problems = Vec::new();
        let named = built["namespaces"][0]["methods"].as_array().cloned().unwrap_or_default();
        // The generator answers one method per key, in order; two keys that are equal come back once.
        let mut names: HashMap<&str, &str> = HashMap::new();
        for m in &named {
            names.insert(m["key"].as_str().unwrap_or_default(), m["name"].as_str().unwrap_or_default());
        }
        let mut unusable = Vec::new();
        for (key, s, t) in &entries {
            let name = names.get(key.as_str()).copied().unwrap_or_default().to_string();
            // A name JavaScript gives a meaning of its own: `__proto__` is no property of a plain
            // object, `then` makes `tools` a thenable, `toJSON` is called by JSON.stringify.
            if name.is_empty() || UNUSABLE_METHODS.contains(&name.as_str()) || !names.contains_key(key.as_str()) {
                let shown = if name.is_empty() { key.clone() } else { name };
                unusable.push(format!("\"{} of {}\" would be `tools.{shown}`", t.name, s.name));
                continue;
            }
            if let Some(other) = seen.insert(name.clone(), format!("{} of {}", t.name, s.name)) {
                problems.push(format!("\"{other}\" and \"{} of {}\" both become `tools.{name}`", t.name, s.name));
                continue;
            }
            listed.entry(s.server_id).or_default().push(ToolSnapshotTool { name: format!("tools.{name}"), server_tool: t.name.clone() });
            methods.push(CodeMethod { name, server_id: s.server_id, server: s.name.clone(), tool: t.name.clone() });
        }
        if !unusable.is_empty() {
            return Err(format!(
                "These tools cannot be methods of `tools`: {}. JavaScript gives `then`, `toJSON` and `__proto__` a meaning of \
                 their own, and a method needs a name. Leave them out, or use a tool naming pattern that adds a prefix, such as \
                 mcp__{{server}}__{{tool}}.",
                unusable.join("; ")
            ));
        }
        if !problems.is_empty() {
            return Err(format!(
                "These tools would have the same name in the REPL: {}. Leave one of each out, or use a tool naming pattern with \
                 {{server}} in it.",
                problems.join("; ")
            ));
        }
    }
    if !options.shell && !options.helpers.any() && methods.is_empty() {
        return Err(if servers.is_empty() {
            "This run would give the model nothing to use: the shell and the file helpers are off and no MCP server is picked."
                .to_string()
        } else {
            "The selected servers offer no tools, and the shell and the file helpers are off. Check the servers, or turn the \
             shell or a helper on."
                .to_string()
        });
    }
    let template = options.description.clone().unwrap_or_else(|| repl_description(options, !methods.is_empty()));
    let description = template.replacen("{{tools}}", &types, 1);
    let definition = json!({"type": "function", "function": {
        "name": options.tool_name,
        "description": description,
        "parameters": repl_parameters(),
    }});
    let namespaces = if methods.is_empty() { Vec::new() } else { vec![CodeNamespace { name: "tools".into(), methods }] };
    let snapshot_servers = servers
        .iter()
        .map(|s| ToolSnapshotServer {
            server_id: s.server_id,
            name: s.name.clone(),
            transport: s.transport,
            tools: listed.remove(&s.server_id).unwrap_or_default(),
        })
        .collect();
    Ok(CodeTool {
        definition,
        snapshot: CodeToolSnapshot {
            tool_name: options.tool_name.clone(),
            types,
            namespaces,
            format: REPL_FORMAT.to_string(),
            kind: CodeFormat::Repl,
            connectors: Vec::new(),
        },
        servers: snapshot_servers,
    })
}

// ------------------------------------------------------------------------------ the run's side

/// A script's limits.
#[derive(Clone, Debug)]
pub struct ReplLimits {
    /// One script may take this long, its commands and calls included.
    pub timeout: Duration,
    /// The memory of the sample's context.
    pub memory_bytes: usize,
    /// The most characters of each of `result`, `stdout` and `stderr` the model gets; None: all.
    pub budget: Option<usize>,
    /// Inner calls are stored with their texts cut to this many characters.
    pub store_chars: usize,
}

/// What every script of a run has.
#[derive(Clone, Debug)]
pub struct ReplSetup {
    pub tool_name: String,
    /// Scripts have `$`.
    pub shell: bool,
    pub read: bool,
    pub write: bool,
    pub edit: bool,
    /// The methods of `tools`.
    pub methods: Vec<String>,
    pub limits: ReplLimits,
}

/// What a sample's context needs from a run's snapshot and settings.
pub fn repl_setup(snapshot: &CodeToolSnapshot, options: &CodeModeOptions, limits: ReplLimits) -> ReplSetup {
    ReplSetup {
        tool_name: snapshot.tool_name.clone(),
        shell: options.shell,
        read: options.helpers.read,
        write: options.helpers.write,
        edit: options.helpers.edit,
        methods: snapshot.namespaces.iter().flat_map(|n| n.methods.iter().map(|m| m.name.clone())).collect(),
        limits,
    }
}

/// A file helper's call.
#[derive(Clone, Debug, PartialEq)]
pub enum FileOp {
    Read { path: String },
    Write { path: String, text: String },
    Edit { path: String, old_text: String, new_text: String },
}

/// What a shell command did, as the script gets it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShellResult {
    /// The shell's exit code; None when a signal ended it.
    pub exit_code: Option<i32>,
    pub signal: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    /// The command ran until the time it was given and was killed.
    pub timed_out: bool,
    /// The limit that stopped it (`workspace_size`, `workspace_entries`, `memory`, `processes`,
    /// `open_files`).
    pub limit: Option<String>,
}

/// Why a command or a file helper call did not happen.
#[derive(Clone, Debug, PartialEq)]
pub enum HostError {
    /// The call throws this message in the script (a file that is not there, a path outside the
    /// workspace).
    Thrown(String),
    /// The script stops and the sample fails with this message (the sandbox could not be set up).
    Fatal(String),
}

/// The run's side of a script: the shell, the files and the MCP tools.
pub trait ReplHost: Send + Sync {
    /// The MCP server and tool behind `tools.<method>`, or None.
    fn route(&self, method: &str) -> Option<(String, String)>;
    /// Call `tools.<method>` with the script's first argument.
    fn tool(&self, method: String, arguments: Option<Map<String, Value>>) -> BoxFuture<'_, CallAnswer>;
    /// Run `command` with bash in the sample's workspace, with `env` added to its environment,
    /// for at most `time_left`. Dropping the future stops the command.
    fn shell(&self, command: String, env: Vec<(String, String)>, time_left: Duration) -> BoxFuture<'_, Result<ShellResult, HostError>>;
    /// A file helper's call; `Read` answers the file's text, the others an empty text.
    fn file(&self, op: FileOp) -> BoxFuture<'_, Result<String, HostError>>;
}

// ------------------------------------------------------------------------------ what the model receives

/// `text` cut to `max` characters: its beginning and its end, around a line that says how much
/// is left out.
pub fn cut_middle(text: &str, max: usize) -> (String, bool) {
    let count = text.chars().count();
    if count <= max {
        return (text.to_string(), false);
    }
    let half = max / 2;
    let head: String = text.chars().take(half).collect();
    let tail: String = text.chars().skip(count - half).collect();
    (format!("{head}\n[... {} characters omitted ...]\n{tail}", count - 2 * half), true)
}

/// What a script ended with, before anything is cut for the model.
#[derive(Clone, Debug, Default, PartialEq)]
struct Outcome {
    /// The result as JSON text; None when the script has none or failed.
    result: Option<String>,
    error: Option<String>,
    stdout: String,
    stderr: String,
    tools_used: Vec<String>,
}

/// The tool message: JSON with Claude Code's documented field names, in its example's order.
/// `result` is left out when there is none and when the script failed; `error` is there only
/// for a script that failed. Each of `result`, `stdout`, `stderr` and `error` is cut to the budget.
fn render(outcome: &Outcome, budget: Option<usize>) -> (String, bool) {
    let mut truncated = false;
    let mut text = |s: &str| -> String {
        let shown = match budget {
            Some(max) => {
                let (shown, cut) = cut_middle(s, max);
                truncated |= cut;
                shown
            }
            None => s.to_string(),
        };
        Value::String(shown).to_string()
    };
    let mut fields: Vec<String> = Vec::new();
    if let (Some(result), None) = (&outcome.result, &outcome.error) {
        let over = budget.is_some_and(|max| result.chars().count() > max);
        let shown = if !over {
            result.clone()
        } else {
            // A long text stays a text; any other value is shown as its JSON text, cut.
            match serde_json::from_str::<Value>(result) {
                Ok(Value::String(s)) => text(&s),
                _ => text(result),
            }
        };
        fields.push(format!("\"result\":{shown}"));
    }
    fields.push(format!("\"stdout\":{}", text(&outcome.stdout)));
    fields.push(format!("\"stderr\":{}", text(&outcome.stderr)));
    fields.push(format!("\"toolsUsed\":{}", json!(outcome.tools_used)));
    if let Some(error) = &outcome.error {
        fields.push(format!("\"error\":{}", text(error)));
    }
    (format!("{{{}}}", fields.join(",")), truncated)
}

/// The tool message for an input that is not `{"code": string}`.
fn invalid_input(why: &str) -> Execution {
    let outcome = Outcome { error: Some(format!("The input must be a JSON object with one string, `code`: {why}")), ..Outcome::default() };
    Execution { content: render(&outcome, None).0, is_error: true, truncated: false, detail: None }
}

/// The script in the tool call's arguments, or why there is none.
fn script_of(arguments: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(arguments.trim()).map_err(|e| format!("the arguments are not valid JSON ({e})."))?;
    match value.get("code") {
        Some(Value::String(code)) => Ok(code.clone()),
        Some(_) => Err("`code` is not a string.".into()),
        None if value.is_object() => Err("`code` is missing.".into()),
        None => Err("the arguments are not an object.".into()),
    }
}

// ------------------------------------------------------------------------------ async side

enum Event {
    /// The script was parsed and runs now.
    Started,
    Call { id: f64, kind: String, name: String, payload: String },
}

struct Reply {
    id: f64,
    json: String,
}

/// How a script ended, as the thread reports it.
struct Ended {
    status: CodeStatus,
    outcome: Outcome,
    /// The call whose answer the script could not take, and why.
    undelivered: Option<(f64, &'static str)>,
}

struct Job {
    source: String,
    events: tokio::sync::mpsc::UnboundedSender<Event>,
    replies: mpsc::Receiver<Reply>,
    done: tokio::sync::oneshot::Sender<Result<Ended, String>>,
    cancel: Arc<AtomicBool>,
}

struct CancelOnDrop(Arc<AtomicBool>);
impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

/// What a finished call answers: to the script, and for the record.
enum Answered {
    Tool(CallAnswer),
    Shell(Result<ShellResult, HostError>),
    File(Result<String, HostError>),
}

type Pending<'a> = BoxFuture<'a, (usize, f64, Answered)>;

/// A call waiting for a free slot.
enum Queued {
    Tool { method: String, arguments: Option<Map<String, Value>> },
    Shell { command: String, env: Vec<(String, String)> },
    File(FileOp),
}

fn cut(text: &str, max: usize) -> (String, bool) {
    let count = text.chars().count();
    if count <= max {
        return (text.to_string(), false);
    }
    let kept: String = text.chars().take(max).collect();
    (format!("{kept}\n[truncated: {} more characters]", count - max), true)
}

/// The exit code a script sees: the shell's, or 128 plus the signal that ended it.
fn exit_code(result: &ShellResult) -> i32 {
    result.exit_code.unwrap_or_else(|| 128 + result.signal.unwrap_or(0))
}

/// One sample's REPL: a JavaScript context on a thread of its own, kept until this is dropped.
pub struct ReplSession {
    jobs: mpsc::Sender<Job>,
    setup: ReplSetup,
    stop: Arc<AtomicBool>,
}

impl Drop for ReplSession {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

impl ReplSession {
    /// Starts the context. Err: the sandbox could not start (the sample fails).
    pub async fn start(setup: ReplSetup) -> Result<ReplSession, String> {
        let (jobs, rx) = mpsc::channel::<Job>();
        let (ready_tx, ready_rx) = tokio::sync::oneshot::channel::<Result<(), String>>();
        let stop = Arc::new(AtomicBool::new(false));
        {
            let (setup, stop) = (setup.clone(), stop.clone());
            std::thread::Builder::new()
                .name("repl".into())
                .stack_size(THREAD_STACK)
                .spawn(move || serve(&setup, rx, stop, ready_tx))
                .map_err(|e| format!("Couldn't start the REPL: {e}."))?;
        }
        ready_rx.await.map_err(|_| "The REPL stopped while it started.".to_string())??;
        Ok(ReplSession { jobs, setup, stop })
    }

    /// Run one call of the `REPL` tool: `arguments` is the JSON text the model wrote for
    /// `{"code": string}`. `progress` hears the script's calls as they start and finish. Err: the
    /// sample must fail (an MCP server or the sandbox could not be reached).
    pub async fn run(&self, arguments: &str, host: &dyn ReplHost, progress: &(dyn Fn(&LiveCode) + Sync)) -> Result<Execution, String> {
        let source = match script_of(arguments) {
            Ok(source) => source,
            Err(why) => return Ok(invalid_input(&why)),
        };
        let started = Instant::now();
        let setup = &self.setup;
        let limits = &setup.limits;
        let deadline = started + limits.timeout;
        let (ev_tx, mut ev_rx) = tokio::sync::mpsc::unbounded_channel::<Event>();
        let (reply_tx, reply_rx) = mpsc::channel::<Reply>();
        let (done_tx, mut done_rx) = tokio::sync::oneshot::channel::<Result<Ended, String>>();
        let cancel = Arc::new(AtomicBool::new(false));
        let _cancel_on_drop = CancelOnDrop(cancel.clone());
        self.jobs
            .send(Job { source: source.clone(), events: ev_tx, replies: reply_rx, done: done_tx, cancel: cancel.clone() })
            .map_err(|_| "The REPL of this sample stopped.".to_string())?;

        // Each call: its record, when it started, and whether it finished.
        let mut calls: Vec<(InnerToolCall, Instant, bool)> = Vec::new();
        // The record of each call that runs, by the script's id for it; the calls that began.
        let mut by_id: HashMap<u64, usize> = HashMap::new();
        let mut began: HashSet<usize> = HashSet::new();
        // Calls over MAX_CALLS are refused; the first of them has a record, which counts them all.
        let (mut admitted, mut refused, mut first_refused) = (0usize, 0usize, None::<usize>);
        let mut live = LiveCode::default();
        let mut labels: Vec<String> = Vec::new();
        let mut running = FuturesUnordered::<Pending<'_>>::new();
        let mut files_running = 0usize;
        let mut queued: VecDeque<(usize, f64, Queued)> = VecDeque::new();
        let store = limits.store_chars.max(1);
        let begin = |i: usize, id: f64, what: Queued| -> Pending<'_> {
            match what {
                Queued::Tool { method, arguments } => Box::pin(async move { (i, id, Answered::Tool(host.tool(method, arguments).await)) }),
                Queued::Shell { command, env } => {
                    let time_left = deadline.saturating_duration_since(Instant::now()) + COMMAND_MARGIN;
                    Box::pin(async move { (i, id, Answered::Shell(host.shell(command, env, time_left).await)) })
                }
                Queued::File(op) => Box::pin(async move { (i, id, Answered::File(host.file(op).await)) }),
            }
        };
        let error_json = |e: &str| json!({"error": e}).to_string();
        let too_many = format!("Too many calls in one script (the limit is {MAX_CALLS}).");
        let stuck = tokio::time::sleep_until(tokio::time::Instant::from_std(started + STUCK_BEFORE_START));
        tokio::pin!(stuck);
        let ended = loop {
            tokio::select! {
                biased;
                Some(event) = ev_rx.recv() => {
                    let (id, kind, name, payload) = match event {
                        Event::Started => {
                            stuck.as_mut().reset(tokio::time::Instant::now() + limits.timeout + STUCK_AFTER);
                            continue;
                        }
                        Event::Call { id, kind, name, payload } => (id, kind, name, payload),
                    };
                    if admitted >= MAX_CALLS {
                        refused += 1;
                        if first_refused.is_none() {
                            let (record, _, _) = describe_call(setup, &kind, &name, &payload, host, store);
                            calls.push((record, Instant::now(), false));
                            labels.push(String::new());
                            let i = calls.len() - 1;
                            finish_failed(&mut calls[i], &too_many, store);
                            first_refused = Some(i);
                            live.calls += 1;
                            progress(&live);
                        }
                        let _ = reply_tx.send(Reply { id, json: error_json(&too_many) });
                        continue;
                    }
                    admitted += 1;
                    let i = calls.len();
                    let (record, label, what) = describe_call(setup, &kind, &name, &payload, host, store);
                    calls.push((record, Instant::now(), false));
                    labels.push(label.clone());
                    live.calls += 1;
                    match what {
                        Err(message) => {
                            finish_failed(&mut calls[i], &message, store);
                            let _ = reply_tx.send(Reply { id, json: error_json(&message) });
                        }
                        Ok(what) => {
                            by_id.insert(id.to_bits(), i);
                            live.running.push(label);
                            if running.len() < PARALLEL_CALLS {
                                files_running += usize::from(matches!(what, Queued::File(_)));
                                began.insert(i);
                                running.push(begin(i, id, what));
                            } else {
                                queued.push_back((i, id, what));
                            }
                        }
                    }
                    progress(&live);
                }
                Some((i, id, answer)) = running.next(), if !running.is_empty() => {
                    files_running -= usize::from(is_file(calls[i].0.kind));
                    let json = match record_answer(&mut calls[i], answer, store) {
                        Ok(json) => json,
                        Err(fatal) => {
                            cancel.store(true, Ordering::SeqCst);
                            return Err(fatal);
                        }
                    };
                    let _ = reply_tx.send(Reply { id, json });
                    if let Some(pos) = live.running.iter().position(|l| *l == labels[i]) {
                        live.running.remove(pos);
                    }
                    if let Some((i, id, what)) = queued.pop_front() {
                        files_running += usize::from(matches!(what, Queued::File(_)));
                        began.insert(i);
                        running.push(begin(i, id, what));
                    }
                    progress(&live);
                }
                out = &mut done_rx => {
                    break out.unwrap_or_else(|_| Err("The REPL of this sample stopped unexpectedly.".to_string()));
                }
                () = &mut stuck => {
                    // Whatever the thread runs, its interrupt ends it now; the session is done.
                    self.stop.store(true, Ordering::SeqCst);
                    cancel.store(true, Ordering::SeqCst);
                    return Err(format!(
                        "The REPL of this sample stopped answering: a script was still running {} seconds after its time limit.",
                        STUCK_AFTER.as_secs()
                    ));
                }
            }
        };
        let ended = ended?;
        // Calls the script made as it ended: recorded, and never run.
        while let Ok(event) = ev_rx.try_recv() {
            let Event::Call { kind, name, payload, .. } = event else { continue };
            if admitted >= MAX_CALLS {
                refused += 1;
                if first_refused.is_none() {
                    let (record, _, _) = describe_call(setup, &kind, &name, &payload, host, store);
                    calls.push((record, Instant::now(), false));
                    let i = calls.len() - 1;
                    finish_failed(&mut calls[i], &too_many, store);
                    first_refused = Some(i);
                }
                continue;
            }
            admitted += 1;
            let (record, _, _) = describe_call(setup, &kind, &name, &payload, host, store);
            calls.push((record, Instant::now(), false));
        }
        if let Some(i) = first_refused {
            calls[i].0.result = match refused {
                1 => format!("{too_many} This call was refused."),
                n => format!("{too_many} This call and the {} after it were refused.", n - 1),
            };
        }
        if let Some((i, why)) = ended.undelivered.and_then(|(id, why)| Some((*by_id.get(&id.to_bits())?, why))) {
            let call = &mut calls[i].0;
            call.result = why.to_string();
            (call.is_error, call.truncated) = (true, false);
        }
        let timed_out = ended.status == CodeStatus::Timeout;
        if !running.is_empty() && (timed_out || files_running > 0) {
            // After a timeout, commands get a moment to hand over what they printed. A file
            // helper's call cannot be stopped, so it is waited for, and recorded as it ended.
            let _ = tokio::time::timeout(WIND_DOWN, async {
                while timed_out || files_running > 0 {
                    let Some((i, _, answer)) = running.next().await else { break };
                    files_running -= usize::from(is_file(calls[i].0.kind));
                    let _ = record_answer(&mut calls[i], answer, store);
                    if let Some(shell) = calls[i].0.shell.as_mut().filter(|_| timed_out) {
                        shell.timed_out = true;
                    }
                }
            })
            .await;
        }
        // Dropping what still runs stops it: a command is killed, a tool call is abandoned.
        drop(running);
        let unfinished = if timed_out { "The script's time ran out before this call finished." } else { "The script ended before this call finished." };
        for (i, c) in calls.iter_mut().enumerate().filter(|(_, c)| !c.2) {
            if let Some(shell) = c.0.shell.as_mut() {
                shell.timed_out = timed_out;
            }
            // A write or an edit that began cannot be stopped: it may still change the file.
            let message = if began.contains(&i) && matches!(c.0.kind, InnerCallKind::Write | InnerCallKind::Edit) {
                format!("{unfinished} It may still have changed the file.")
            } else {
                unfinished.to_string()
            };
            finish_failed(c, &message, store);
        }
        let (content, truncated) = render(&ended.outcome, limits.budget);
        let outcome = ended.outcome;
        let detail = CodeExecution {
            code: source,
            status: ended.status,
            calls: calls.into_iter().map(|c| c.0).collect(),
            logs: Vec::new(),
            result: outcome.result,
            error: outcome.error.clone(),
            latency_ms: started.elapsed().as_millis() as i64,
            stdout: Some(outcome.stdout),
            stderr: Some(outcome.stderr),
        };
        Ok(Execution { content, is_error: outcome.error.is_some(), truncated, detail: Some(detail) })
    }
}

/// A call of a file helper.
fn is_file(kind: InnerCallKind) -> bool {
    matches!(kind, InnerCallKind::Read | InnerCallKind::Write | InnerCallKind::Edit)
}

/// `text` for the live view: its first characters.
fn short(text: &str) -> String {
    if text.chars().count() > LIVE_COMMAND_CHARS {
        format!("{}…", text.chars().take(LIVE_COMMAND_CHARS).collect::<String>())
    } else {
        text.to_string()
    }
}

/// The record of a call as it starts, its label for the live view, and what to run (Err: the
/// message the call throws at once). Only what the run's setup has runs: js/repl.js defines no
/// `$` or helper that is off, and this refuses one all the same.
fn describe_call(
    setup: &ReplSetup,
    kind: &str,
    name: &str,
    payload: &str,
    host: &dyn ReplHost,
    store: usize,
) -> (InnerToolCall, String, Result<Queued, String>) {
    // A text the script sent may hold half of a character (a lone surrogate): it reads as U+FFFD.
    let (value, unreadable) = match serde_json::from_str::<Value>(&util::well_formed_json(payload)) {
        Ok(value) => (value, None),
        Err(e) => (Value::Null, Some(e.to_string())),
    };
    let was_cut = std::cell::Cell::new(false);
    let stored = |s: &str| {
        let (text, cut) = cut(s, store);
        was_cut.set(was_cut.get() || cut);
        Value::String(text)
    };
    let blank = |kind: InnerCallKind, method: &str, tool: &str, arguments: Value| InnerToolCall {
        kind,
        method: method.to_string(),
        server: String::new(),
        tool: tool.to_string(),
        arguments,
        result: String::new(),
        is_error: false,
        truncated: false,
        latency_ms: 0,
        shell: None,
    };
    let text = |key: &str| value.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
    let (mut record, label, what) = match kind {
        "shell" => {
            let command = text("command");
            let env: Vec<(String, String)> = value
                .get("env")
                .and_then(Value::as_object)
                .map(|o| o.iter().map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_string())).collect())
                .unwrap_or_default();
            let mut arguments = json!({"command": stored(&command)});
            if !env.is_empty() {
                arguments["env"] = json!(env.iter().map(|(k, v)| (k.clone(), stored(v))).collect::<Map<String, Value>>());
            }
            let mut record = blank(InnerCallKind::Shell, "$", "Bash", arguments);
            record.shell = Some(ShellCall::default());
            let label = format!("$ {}", short(&command.split_whitespace().collect::<Vec<_>>().join(" ")));
            let what = if !setup.shell {
                Err("This run has no shell.".to_string())
            } else if command.contains('\0') {
                Err("A command cannot contain a NUL character.".to_string())
            } else {
                Ok(Queued::Shell { command, env })
            };
            (record, label, what)
        }
        "file" => {
            let path = text("path");
            let (kind, tool, on, arguments, op) = match name {
                "read" => (InnerCallKind::Read, "Read", setup.read, json!({"path": stored(&path)}), FileOp::Read { path: path.clone() }),
                "write" => {
                    let contents = text("text");
                    let arguments = json!({"path": stored(&path), "text": stored(&contents)});
                    (InnerCallKind::Write, "Write", setup.write, arguments, FileOp::Write { path: path.clone(), text: contents })
                }
                "edit" => {
                    let (old_text, new_text) = (text("old_text"), text("new_text"));
                    let arguments = json!({"path": stored(&path), "old_text": stored(&old_text), "new_text": stored(&new_text)});
                    (InnerCallKind::Edit, "Edit", setup.edit, arguments, FileOp::Edit { path: path.clone(), old_text, new_text })
                }
                other => {
                    let what = Err(format!("The REPL has no file helper named \"{other}\"."));
                    return (blank(InnerCallKind::Mcp, other, "", value.clone()), short(other), what);
                }
            };
            let what = if on { Ok(Queued::File(op)) } else { Err(format!("This run has no {name} helper.")) };
            (blank(kind, name, tool, arguments), format!("{name} {}", short(&path)), what)
        }
        "tool" => {
            let method = format!("tools.{name}");
            let route = host.route(name);
            let (server, tool) = route.clone().unwrap_or_default();
            let mut record = blank(InnerCallKind::Mcp, &method, &tool, value.clone());
            record.server = server;
            let what = if route.is_none() {
                Err(format!("Tool \"{name}\" not found"))
            } else {
                match value {
                    Value::Null => Ok(Queued::Tool { method: name.to_string(), arguments: None }),
                    Value::Object(m) => Ok(Queued::Tool { method: name.to_string(), arguments: Some(m) }),
                    _ => Err(format!("The arguments of {method} must be an object of the tool's parameters.")),
                }
            };
            (record, method, what)
        }
        other => {
            let what = Err(format!("The REPL has no calls of the kind \"{other}\"."));
            return (blank(InnerCallKind::Mcp, other, "", value.clone()), short(other), what);
        }
    };
    record.truncated = was_cut.get();
    match unreadable {
        // The call throws, and the trace keeps what the script sent.
        Some(why) => {
            record.arguments = stored(payload);
            record.truncated = was_cut.get();
            let what = Err(format!("The REPL could not read the arguments of {}: {why}.", record.method));
            (record, label, what)
        }
        None => (record, label, what),
    }
}

fn finish_failed(call: &mut (InnerToolCall, Instant, bool), message: &str, store: usize) {
    let (text, truncated) = cut(message, store);
    call.0.result = text;
    call.0.is_error = true;
    call.0.truncated = call.0.truncated || truncated;
    call.0.latency_ms = call.1.elapsed().as_millis() as i64;
    call.2 = true;
}

/// `v` with whole floats as integers, so its JSON text reads as JavaScript writes it (5, not 5.0).
fn js_numbers(v: &Value) -> Value {
    match v {
        Value::Number(n) if n.is_f64() => match n.as_f64() {
            Some(f) if f.fract() == 0.0 && f.abs() < 9_007_199_254_740_992.0 => json!(f as i64),
            _ => v.clone(),
        },
        Value::Array(a) => Value::Array(a.iter().map(js_numbers).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), js_numbers(v))).collect()),
        _ => v.clone(),
    }
}

/// Records a finished call and returns the reply for the script, as JSON. Err: the sample fails.
fn record_answer(call: &mut (InnerToolCall, Instant, bool), answer: Answered, store: usize) -> Result<String, String> {
    let error_json = |e: &str| json!({"error": e}).to_string();
    let reply = match answer {
        Answered::Tool(CallAnswer::Fatal(e)) | Answered::Shell(Err(HostError::Fatal(e))) | Answered::File(Err(HostError::Fatal(e))) => return Err(e),
        Answered::Tool(CallAnswer::Thrown(e)) | Answered::Shell(Err(HostError::Thrown(e))) | Answered::File(Err(HostError::Thrown(e))) => {
            finish_failed(call, &e, store);
            return Ok(error_json(&e));
        }
        Answered::Tool(CallAnswer::Mcp(raw)) => {
            let (text, is_error) = match unwrap_mcp_result(&raw) {
                Ok(Value::String(s)) => (s, false),
                Ok(v) => (js_numbers(&v).to_string(), false),
                Err(e) => (e, true),
            };
            let (text, truncated) = cut(&text, store);
            call.0.result = text;
            call.0.is_error = is_error;
            call.0.truncated = call.0.truncated || truncated;
            json!({"raw": raw}).to_string()
        }
        Answered::Shell(Ok(result)) => {
            let code = exit_code(&result);
            let (stdout, cut_out) = cut(&result.stdout, store);
            let (stderr, cut_err) = cut(&result.stderr, store);
            call.0.result = stdout.clone();
            call.0.is_error = code != 0;
            call.0.truncated = call.0.truncated || cut_out || cut_err;
            call.0.shell = Some(ShellCall { exit_code: Some(code), stdout, stderr, timed_out: result.timed_out, limit: result.limit.clone() });
            json!({"exitCode": code, "stdout": result.stdout, "stderr": result.stderr}).to_string()
        }
        Answered::File(Ok(text)) => {
            let (shown, truncated) = match call.0.kind {
                InnerCallKind::Read => cut(&text, store),
                InnerCallKind::Write => (format!("Wrote {}.", call.0.arguments["path"].as_str().unwrap_or_default()), false),
                _ => (format!("Edited {}.", call.0.arguments["path"].as_str().unwrap_or_default()), false),
            };
            call.0.result = shown;
            call.0.truncated = call.0.truncated || truncated;
            if call.0.kind == InnerCallKind::Read { json!({"text": text}).to_string() } else { "{}".to_string() }
        }
    };
    call.0.latency_ms = call.1.elapsed().as_millis() as i64;
    call.2 = true;
    Ok(reply)
}

// ------------------------------------------------------------------------------ the thread

/// What js/stellarator.js's `replScript` answers.
#[derive(Debug, Default, Deserialize)]
struct Script {
    code: Option<String>,
    #[serde(default)]
    expression: bool,
    error: Option<String>,
}

/// What js/repl.js's `finish` resolves to.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Finished {
    result_json: Option<String>,
    error: Option<String>,
}

/// What js/repl.js's `collect` returns.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Collected {
    stdout: String,
    stderr: String,
    tools_used: Vec<String>,
}

/// What the interrupt handler reads: it ends code that never yields, after the script's time or
/// when the sample is cancelled (while armed), and whatever runs once the session is stopped.
struct Watch {
    armed: AtomicBool,
    interrupted: AtomicBool,
    deadline: parking_lot::Mutex<Option<Instant>>,
    cancel: parking_lot::Mutex<Option<Arc<AtomicBool>>>,
    stop: Arc<AtomicBool>,
}

impl Watch {
    fn cancelled(&self) -> bool {
        self.stop.load(Ordering::Relaxed) || self.cancel.lock().as_ref().is_some_and(|c| c.load(Ordering::Relaxed))
    }
    fn past_deadline(&self) -> bool {
        self.deadline.lock().is_some_and(|d| Instant::now() > d)
    }
}

/// A script has no modules.
struct NoModules;

impl Resolver for NoModules {
    fn resolve<'js>(&mut self, _ctx: &Ctx<'js>, _base: &str, name: &str, _attributes: Option<ImportAttributes<'js>>) -> rquickjs::Result<String> {
        Ok(name.to_string())
    }
}

impl Loader for NoModules {
    fn load<'js>(&mut self, ctx: &Ctx<'js>, name: &str, _attributes: Option<ImportAttributes<'js>>) -> rquickjs::Result<Module<'js, Declared>> {
        let message = Value::String(format!("Cannot find module '{name}': the REPL has no modules."));
        Module::declare(ctx.clone(), name.replace('\0', ""), format!("throw new Error({message});"))
    }
}

type Timers = Rc<RefCell<HashMap<u32, Instant>>>;
type EventSlot = Rc<RefCell<Option<tokio::sync::mpsc::UnboundedSender<Event>>>>;

type Ready = Option<tokio::sync::oneshot::Sender<Result<(), String>>>;

fn serve(setup: &ReplSetup, jobs: mpsc::Receiver<Job>, stop: Arc<AtomicBool>, ready: tokio::sync::oneshot::Sender<Result<(), String>>) {
    let watch = Arc::new(Watch {
        armed: AtomicBool::new(false),
        interrupted: AtomicBool::new(false),
        deadline: parking_lot::Mutex::new(None),
        cancel: parking_lot::Mutex::new(None),
        stop,
    });
    let mut ready = Some(ready);
    // A context whose script left work that could not be stopped is replaced by a fresh one.
    while context(setup, &jobs, &watch, &mut ready) {}
}

/// One JavaScript context: serves scripts until the sample ends (false) or the context must be
/// replaced (true).
fn context(setup: &ReplSetup, jobs: &mpsc::Receiver<Job>, watch: &Arc<Watch>, ready: &mut Ready) -> bool {
    let failed = |e: String| format!("Couldn't start the REPL: {e}.");
    let refuse = |ready: &mut Ready, message: String| {
        if let Some(ready) = ready.take() {
            let _ = ready.send(Err(message));
        }
        false
    };
    let (rt, memory) = match memory::runtime(setup.limits.memory_bytes) {
        Ok(made) => made,
        Err(e) => return refuse(ready, failed(e.to_string())),
    };
    rt.set_max_stack_size(JS_STACK);
    rt.set_loader(NoModules, NoModules);
    {
        let watch = watch.clone();
        rt.set_interrupt_handler(Some(Box::new(move || {
            let stop = watch.stop.load(Ordering::Relaxed) || (watch.armed.load(Ordering::Relaxed) && (watch.cancelled() || watch.past_deadline()));
            if stop {
                watch.interrupted.store(true, Ordering::SeqCst);
            }
            stop
        })));
    }
    let ctx = match Context::full(&rt) {
        Ok(ctx) => ctx,
        Err(e) => return refuse(ready, failed(e.to_string())),
    };
    let started = Instant::now();
    ctx.with(|ctx| {
        let timers: Timers = Rc::new(RefCell::new(HashMap::new()));
        let slot: EventSlot = Rc::new(RefCell::new(None));
        let api = match prelude(&ctx, setup, &timers, &slot, started) {
            Ok(api) => api,
            Err(e) => return refuse(ready, failed(describe(&ctx, e))),
        };
        if let Some(ready) = ready.take() {
            let _ = ready.send(Ok(()));
        }
        // One script at a time, for as long as the sample lives.
        while let Ok(job) = jobs.recv() {
            if watch.stop.load(Ordering::SeqCst) {
                return false;
            }
            *slot.borrow_mut() = Some(job.events.clone());
            let (ended, replace) = run_script(&ctx, &api, setup, &job, watch, &timers, &memory);
            *slot.borrow_mut() = None;
            let _ = job.done.send(ended);
            if replace {
                return true;
            }
        }
        false
    })
}

/// Stellarator's side of js/repl.js: the functions of the object it returns.
struct Api<'js> {
    finish: Function<'js>,
    deliver: Function<'js>,
    fire: Function<'js>,
    abandon: Function<'js>,
    collect: Function<'js>,
}

/// Sets up what a script has (js/repl.js) and returns Stellarator's side of it.
fn prelude<'js>(ctx: &Ctx<'js>, setup: &ReplSetup, timers: &Timers, slot: &EventSlot, started: Instant) -> rquickjs::Result<Api<'js>> {
    let host = Object::new(ctx.clone())?;
    let events = slot.clone();
    host.set(
        "call",
        Function::new(ctx.clone(), move |id: f64, kind: String, name: String, payload: String| {
            if let Some(tx) = events.borrow().as_ref() {
                let _ = tx.send(Event::Call { id, kind, name, payload });
            }
        })?,
    )?;
    let t = timers.clone();
    host.set(
        "timer",
        Function::new(ctx.clone(), move |id: f64, ms: f64| {
            let ms = if ms.is_finite() && ms > 0.0 { ms.min(1e12) } else { 0.0 };
            t.borrow_mut().insert(id as u32, Instant::now() + Duration::from_secs_f64(ms / 1000.0));
        })?,
    )?;
    let t = timers.clone();
    host.set(
        "clearTimer",
        Function::new(ctx.clone(), move |id: f64| {
            t.borrow_mut().remove(&(id as u32));
        })?,
    )?;
    host.set("url", Function::new(ctx.clone(), crate::url::op)?)?;
    host.set(
        "random",
        Function::new(ctx.clone(), |n: f64| {
            let mut bytes = vec![0u8; (n.max(0.0) as usize).min(65536)];
            let _ = getrandom::fill(&mut bytes);
            bytes
        })?,
    )?;
    host.set("now", Function::new(ctx.clone(), move || started.elapsed().as_secs_f64() * 1000.0)?)?;
    let config = Object::new(ctx.clone())?;
    config.set("repl", true)?;
    config.set("shell", setup.shell)?;
    config.set("read", setup.read)?;
    config.set("write", setup.write)?;
    config.set("edit", setup.edit)?;
    config.set("methods", setup.methods.clone())?;
    // What js/workers-globals.js reads of the other formats' settings.
    config.set("stepLine", 0)?;
    host.set("config", config)?;
    let prelude: Function = ctx.eval(PRELUDE)?;
    let api: Object = prelude.call((host,))?;
    Ok(Api {
        finish: api.get("finish")?,
        deliver: api.get("deliver")?,
        fire: api.get("fire")?,
        abandon: api.get("abandon")?,
        collect: api.get("collect")?,
    })
}

fn collect_garbage(ctx: &Ctx<'_>) {
    // SAFETY: the context is alive, this thread holds its runtime, and no JavaScript is running.
    unsafe {
        let rt = rquickjs::qjs::JS_GetRuntime(ctx.as_raw().as_ptr());
        rquickjs::qjs::JS_RunGC(rt);
    }
}

/// Jobs (promise reactions) are queued in the context.
fn jobs_pending(ctx: &Ctx<'_>) -> bool {
    // SAFETY: as above.
    unsafe {
        let rt = rquickjs::qjs::JS_GetRuntime(ctx.as_raw().as_ptr());
        rquickjs::qjs::JS_IsJobPending(rt) as i32 != 0
    }
}

/// How a script stopped.
enum Stopped<'js> {
    /// The promise of its outcome settled.
    Settled(Promise<'js>),
    TimedOut,
    Cancelled,
    /// The engine did not compile it: its message.
    NotCompiled(String),
    /// The REPL could not follow it (js/repl.js's `finish` failed): why.
    Unfollowed(String),
    /// The answer of call `id` could not be given to it: why.
    Undelivered(f64, String),
}

/// Runs one script. Returns how it ended (Err: the sample fails), and whether the context must be
/// replaced: work the script left kept running after its end and could not be stopped.
fn run_script<'js>(
    ctx: &Ctx<'js>,
    api: &Api<'js>,
    setup: &ReplSetup,
    job: &Job,
    watch: &Watch,
    timers: &Timers,
    memory: &Memory,
) -> (Result<Ended, String>, bool) {
    let limits = &setup.limits;
    let ended = |status: CodeStatus, result: Option<String>, error: Option<String>, collected: Collected| Ended {
        status,
        outcome: Outcome { result, error, stdout: collected.stdout, stderr: collected.stderr, tools_used: collected.tools_used },
        undelivered: None,
    };
    // Not JavaScript: nothing runs.
    let script = util::repl_script(&job.source).and_then(|json| serde_json::from_str::<Script>(&json).map_err(|e| e.to_string()));
    let script = match script {
        Ok(script) => script,
        Err(e) => return (Err(e), false),
    };
    let Some(code) = script.code else {
        let error = format!("SyntaxError: {}", script.error.unwrap_or_default());
        return (Ok(ended(CodeStatus::SyntaxError, None, Some(error), Collected::default())), false);
    };

    // What earlier scripts left in memory, after their garbage was collected.
    let held = memory.used();
    memory.clear_refused();
    let deadline = Instant::now() + limits.timeout;
    *watch.deadline.lock() = Some(deadline);
    *watch.cancel.lock() = Some(job.cancel.clone());
    watch.interrupted.store(false, Ordering::SeqCst);
    watch.armed.store(true, Ordering::SeqCst);
    let _ = job.events.send(Event::Started);
    let interrupted = || watch.interrupted.load(Ordering::SeqCst) || watch.past_deadline();

    let mut options = EvalOptions::default();
    options.global = true;
    options.strict = false;
    options.promise = true;
    options.backtrace_barrier = true;
    options.filename = Some(SCRIPT_NAME.into());
    // Earlier scripts may have left the context so full that a script could not even be compiled
    // to free what they hold: such a script gets START_ROOM more than that until its first `await`.
    let room = held.saturating_add(START_ROOM) > limits.memory_bytes;
    if room {
        memory.set_limit(held.max(limits.memory_bytes) + START_ROOM);
    }
    let evaluated = ctx.eval_with_options::<Promise<'js>, _>(code, options);
    if room {
        memory.set_limit(limits.memory_bytes);
    }
    let stopped = match evaluated {
        Err(_) if watch.cancelled() => Stopped::Cancelled,
        Err(_) if interrupted() => {
            let _ = ctx.catch();
            Stopped::TimedOut
        }
        // The engine refuses what the parser accepted.
        Err(e) => Stopped::NotCompiled(describe(ctx, e)),
        Ok(evaluation) => match api.finish.call::<_, Promise<'js>>((evaluation, script.expression)) {
            Err(_) if interrupted() => {
                let _ = ctx.catch();
                Stopped::TimedOut
            }
            Err(e) => Stopped::Unfollowed(describe(ctx, e)),
            Ok(outcome) => event_loop(ctx, api, job, watch, timers, deadline, outcome),
        },
    };
    // Whether the script hit the memory limit: the allocator knows, whatever was thrown.
    let out_of_memory = memory.refused();
    let finished = match &stopped {
        Stopped::Settled(outcome) => Some(read_outcome(ctx, outcome)),
        _ => None,
    };
    let (collected, stuck) = wind_down(ctx, api, watch, timers, memory, limits, matches!(stopped, Stopped::TimedOut));
    if matches!(stopped, Stopped::Cancelled) {
        return (Err("The script was cancelled.".into()), stuck);
    }
    let mut collected = match collected {
        Ok(collected) => collected,
        // The context's state is not known: a fresh one serves the next script.
        Err(e) => return (Err(e), true),
    };

    let mut memory_error = format!("The script ran out of memory: the limit is {} MB.", limits.memory_bytes >> 20);
    if held > limits.memory_bytes / 2 {
        memory_error.push_str(" What earlier scripts keep in variables counts toward it: set what is no longer needed to null.");
    }
    let mut undelivered = None;
    let (status, result, mut error) = match stopped {
        Stopped::TimedOut => {
            let error = format!("The script ran past its time limit of {} seconds and was stopped.", seconds(limits.timeout.as_secs_f64()));
            (CodeStatus::Timeout, None, Some(error))
        }
        Stopped::Undelivered(id, _) if out_of_memory => {
            undelivered = Some((id, "The script ran out of memory as it took this call's answer, so it did not get it."));
            (CodeStatus::MemoryLimit, None, Some(memory_error))
        }
        Stopped::Undelivered(id, why) => {
            undelivered = Some((id, "The REPL could not give the script this call's answer."));
            (CodeStatus::Error, None, Some(format!("The REPL could not give the script a call's answer: {why}")))
        }
        Stopped::NotCompiled(_) | Stopped::Unfollowed(_) if out_of_memory => (CodeStatus::MemoryLimit, None, Some(memory_error)),
        Stopped::NotCompiled(message) => {
            let message = if message.contains("Error: ") { message } else { format!("SyntaxError: {message}") };
            (CodeStatus::SyntaxError, None, Some(message))
        }
        Stopped::Unfollowed(why) => (CodeStatus::Error, None, Some(format!("The REPL could not follow the script: {why}"))),
        Stopped::Settled(_) => match finished.unwrap_or_else(|| Err("The REPL lost a script's outcome.".into())) {
            Err(e) => return (Err(e), true),
            Ok(Finished { error: None, result_json }) => (CodeStatus::Ok, result_json.map(|r| util::well_formed_json(&r).into_owned()), None),
            Ok(Finished { error: Some(_), .. }) if out_of_memory => (CodeStatus::MemoryLimit, None, Some(memory_error)),
            Ok(Finished { error: Some(error), .. }) => (CodeStatus::Error, None, Some(error)),
        },
        Stopped::Cancelled => unreachable!(),
    };
    if stuck {
        let note = "What the script left running could not be stopped, so the REPL was started again: the variables, functions and \
                    classes of earlier scripts are gone. Files are kept.";
        match error.as_mut() {
            Some(error) => {
                error.push(' ');
                error.push_str(note);
            }
            None => collected.stderr.push_str(&format!("[{note}]\n")),
        }
    }
    let mut done = ended(status, result, error, collected);
    done.undelivered = undelivered;
    (Ok(done), stuck)
}

/// Runs what a script queued (promise jobs, timers, the answers of its calls) until the promise of
/// its outcome settles, its time is up, or it is cancelled.
fn event_loop<'js>(ctx: &Ctx<'js>, api: &Api<'js>, job: &Job, watch: &Watch, timers: &Timers, deadline: Instant, outcome: Promise<'js>) -> Stopped<'js> {
    let run_jobs = || {
        while ctx.execute_pending_job() {
            if watch.interrupted.load(Ordering::SeqCst) {
                break;
            }
        }
    };
    loop {
        run_jobs();
        if watch.cancelled() {
            return Stopped::Cancelled;
        }
        if watch.interrupted.load(Ordering::SeqCst) {
            return Stopped::TimedOut;
        }
        if outcome.state() != PromiseState::Pending {
            return Stopped::Settled(outcome);
        }
        if Instant::now() > deadline {
            return Stopped::TimedOut;
        }
        let now = Instant::now();
        let next_timer = timers.borrow().values().min().copied();
        let wake = next_timer.map_or(deadline, |t| t.min(deadline));
        match job.replies.recv_timeout(wake.saturating_duration_since(now)) {
            Ok(Reply { id, json }) => {
                if let Err(e) = api.deliver.call::<_, ()>((id, json)) {
                    let why = describe(ctx, e);
                    if watch.cancelled() {
                        return Stopped::Cancelled;
                    }
                    if watch.interrupted.load(Ordering::SeqCst) {
                        return Stopped::TimedOut;
                    }
                    // The call's promise would never settle: the script ends here.
                    return Stopped::Undelivered(id, why);
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => return Stopped::Cancelled,
        }
        let now = Instant::now();
        let mut due: Vec<(Instant, u32)> = timers.borrow().iter().filter(|(_, at)| **at <= now).map(|(id, at)| (*at, *id)).collect();
        due.sort_unstable();
        for (_, id) in due {
            timers.borrow_mut().remove(&id);
            // An exception in a timer's callback is dropped, as an uncaught one in a callback is.
            let _ = api.fire.call::<_, ()>((id,));
            let _ = ctx.catch();
            run_jobs();
        }
    }
}

/// What js/repl.js's `finish` resolved to.
fn read_outcome<'js>(ctx: &Ctx<'js>, outcome: &Promise<'js>) -> Result<Finished, String> {
    match outcome.result::<JsValue>() {
        Some(Ok(v)) => {
            let json = v.as_string().and_then(|s| s.to_string().ok()).ok_or_else(|| "The REPL lost a script's outcome.".to_string())?;
            serde_json::from_str(&util::well_formed_json(&json)).map_err(|e| e.to_string())
        }
        // `finish` could not even describe what the script threw.
        Some(Err(e)) => Ok(Finished { result_json: None, error: Some(format!("The script failed, and its error could not be read: {}", describe(ctx, e))) }),
        None => Err("The REPL lost a script's outcome.".to_string()),
    }
}

/// The end of a script: the calls it left waiting answer that it ended, and what that queues runs
/// for at most WIND_DOWN (after a timeout, interrupted at once, as its time is up); then what it
/// wrote is read and its timers are cleared. Returns that output, and whether jobs were still
/// queued after WIND_DOWN (the context cannot go on: they would run in the next script).
fn wind_down<'js>(
    ctx: &Ctx<'js>,
    api: &Api<'js>,
    watch: &Watch,
    timers: &Timers,
    memory: &Memory,
    limits: &ReplLimits,
    timed_out: bool,
) -> (Result<Collected, String>, bool) {
    let until = Instant::now() + WIND_DOWN;
    if !timed_out {
        *watch.deadline.lock() = Some(until);
    }
    if api.abandon.call::<_, ()>(()).is_err() {
        let _ = ctx.catch();
    }
    while Instant::now() < until && ctx.execute_pending_job() {}
    let stuck = jobs_pending(ctx);
    // Reading the output runs no code of the script, and the time limit stays on all the same; a
    // cancelled sample's output is read too, so that none of it reaches a later script.
    *watch.cancel.lock() = None;
    *watch.deadline.lock() = Some(Instant::now() + WIND_DOWN);
    watch.interrupted.store(false, Ordering::SeqCst);
    // The script may have used all its memory: room to read what it wrote.
    memory.set_limit(limits.memory_bytes + RENDER_MEMORY);
    let collected = match api.collect.call::<_, String>(()) {
        Ok(json) => serde_json::from_str::<Collected>(&util::well_formed_json(&json)).map_err(|e| e.to_string()),
        Err(e) => Err(format!("The REPL failed: {}.", describe(ctx, e))),
    };
    timers.borrow_mut().clear();
    collect_garbage(ctx);
    memory.set_limit(limits.memory_bytes);
    watch.armed.store(false, Ordering::SeqCst);
    (collected, stuck)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_texts_keep_both_ends() {
        assert_eq!(cut_middle("short", 10), ("short".to_string(), false));
        let (text, cut) = cut_middle("abcdefghijklmnopqrstuvwxyz", 10);
        assert!(cut);
        assert_eq!(text, "abcde\n[... 16 characters omitted ...]\nvwxyz");
        // Counted in characters, not bytes.
        assert_eq!(cut_middle("ééééé", 5), ("ééééé".to_string(), false));
    }

    #[test]
    fn the_tool_message_has_the_documented_fields() {
        let ok = Outcome { result: Some("\"deploy token: abc123\"".into()), tools_used: vec!["Bash".into()], ..Outcome::default() };
        assert_eq!(render(&ok, Some(24000)).0, r#"{"result":"deploy token: abc123","stdout":"","stderr":"","toolsUsed":["Bash"]}"#);
        // No result: the field is left out.
        let none = Outcome { stdout: "hi\n".into(), ..Outcome::default() };
        assert_eq!(render(&none, None).0, r#"{"stdout":"hi\n","stderr":"","toolsUsed":[]}"#);
        // A failed script: `error`, and no result.
        let failed = Outcome { result: Some("1".into()), error: Some("Error: boom".into()), stderr: "warned\n".into(), ..Outcome::default() };
        assert_eq!(render(&failed, None), (r#"{"stdout":"","stderr":"warned\n","toolsUsed":[],"error":"Error: boom"}"#.to_string(), false));
    }

    #[test]
    fn results_over_the_budget_are_cut() {
        let long = Outcome { result: Some(Value::String("x".repeat(30)).to_string()), stdout: "y".repeat(30), ..Outcome::default() };
        let (content, truncated) = render(&long, Some(10));
        assert!(truncated);
        let v: Value = serde_json::from_str(&content).unwrap();
        assert_eq!(v["result"], "xxxxx\n[... 20 characters omitted ...]\nxxxxx");
        assert_eq!(v["stdout"], "yyyyy\n[... 20 characters omitted ...]\nyyyyy");
        // A value that is not a text is shown as its JSON text, cut.
        let list = Outcome { result: Some("[1,2,3,4,5,6,7,8,9]".into()), ..Outcome::default() };
        let v: Value = serde_json::from_str(&render(&list, Some(10)).0).unwrap();
        assert_eq!(v["result"], "[1,2,\n[... 9 characters omitted ...]\n,8,9]");
        assert_eq!(render(&list, None).0, r#"{"result":[1,2,3,4,5,6,7,8,9],"stdout":"","stderr":"","toolsUsed":[]}"#);
    }

    #[test]
    fn the_input_must_be_a_code_string() {
        assert_eq!(script_of(r#"{"code": "1 + 1"}"#), Ok("1 + 1".to_string()));
        assert!(script_of(r#"{"code": 5}"#).unwrap_err().contains("not a string"));
        assert!(script_of("{}").unwrap_err().contains("missing"));
        assert!(script_of("[1]").unwrap_err().contains("not an object"));
        let e = invalid_input(&script_of("{\"code\": \"unterminated").unwrap_err());
        let v: Value = serde_json::from_str(&e.content).unwrap();
        assert!(v["error"].as_str().unwrap().starts_with("The input must be a JSON object with one string, `code`: the arguments are not valid JSON"));
        assert!(e.is_error && e.detail.is_none());
    }

    struct NoTools;

    impl ReplHost for NoTools {
        fn route(&self, _method: &str) -> Option<(String, String)> {
            None
        }
        fn tool(&self, _method: String, _arguments: Option<Map<String, Value>>) -> BoxFuture<'_, CallAnswer> {
            unreachable!()
        }
        fn shell(&self, _command: String, _env: Vec<(String, String)>, _time_left: Duration) -> BoxFuture<'_, Result<ShellResult, HostError>> {
            unreachable!()
        }
        fn file(&self, _op: FileOp) -> BoxFuture<'_, Result<String, HostError>> {
            unreachable!()
        }
    }

    #[test]
    fn a_call_runs_only_when_the_run_has_what_it_needs() {
        let limits = ReplLimits { timeout: Duration::from_secs(1), memory_bytes: 1 << 20, budget: None, store_chars: 100 };
        let on = ReplSetup { tool_name: "REPL".into(), shell: true, read: true, write: true, edit: true, methods: Vec::new(), limits };
        let off = ReplSetup { shell: false, read: false, write: false, edit: false, ..on.clone() };
        let call = |setup: &ReplSetup, kind: &str, name: &str, payload: &str| describe_call(setup, kind, name, payload, &NoTools, 100).2.map(|_| ());
        let write = r#"{"path": "a.txt", "text": "x"}"#;
        assert_eq!(call(&on, "shell", "$", r#"{"command": "ls", "env": null}"#), Ok(()));
        assert_eq!(call(&on, "file", "write", write), Ok(()));
        assert_eq!(call(&off, "shell", "$", r#"{"command": "ls", "env": null}"#), Err("This run has no shell.".into()));
        assert_eq!(call(&off, "file", "write", write), Err("This run has no write helper.".into()));
        assert_eq!(call(&off, "file", "read", r#"{"path": "a.txt"}"#), Err("This run has no read helper.".into()));
        // Names and kinds js/repl.js never sends.
        assert_eq!(call(&on, "file", "delete", write), Err("The REPL has no file helper named \"delete\".".into()));
        assert_eq!(call(&on, "exec", "x", "{}"), Err("The REPL has no calls of the kind \"exec\".".into()));
        // Arguments that cannot be read throw; they never run as an empty command.
        let (record, _, what) = describe_call(&on, "shell", "$", "{\"command\": ", &NoTools, 100);
        assert!(what.is_err_and(|e| e.starts_with("The REPL could not read the arguments of $: ")));
        assert_eq!(record.arguments, json!("{\"command\": "));
    }

    #[test]
    fn the_description_states_what_the_run_has() {
        let all: CodeModeOptions = serde_json::from_value(json!({"format": "repl"})).unwrap();
        let text = repl_description(&all, true);
        let reach = "Commands can read the system's programs, and write only in the folder of this conversation that holds the working \
                     directory, `~` and `$TMPDIR`. The file helpers cannot leave the working directory.";
        let heredoc = "per element. A value cannot go in the text of a here-document (`<<`): write such a file with `write`.\n";
        let builtins = "\n- Builtins that evaluate a value (`test -v`, `printf -v`, `read`, `let`, `declare -i`, `[[ ... -eq ]]`) can run code \
                        in it: pass values to other commands, as plain arguments.\n";
        let env = "adds environment variables; `HOME`, `TMPDIR` and `PWD` cannot be set.\n";
        for part in ["Shell: $`command`", "`await read(path)`", "`await write(path, text)`", "`await edit(path, oldText, newText)`", "{{tools}}", "Commands have no network.", "It starts empty.", "stopped after 60 seconds", "`error` in place of `result`. A `result`, `stdout` or `stderr` longer than 24,000 characters is cut in the middle.", reach, heredoc, builtins, env] {
            assert!(text.contains(part), "{part}: {text}");
        }
        let bare: CodeModeOptions = serde_json::from_value(json!({
            "format": "repl", "shell": false, "helpers": {"read": true, "write": false, "edit": false}, "timeout_s": 2.5})).unwrap();
        let text = repl_description(&bare, false);
        for part in ["$`", "write(", "edit(", "{{tools}}", "network", "`tools`"] {
            assert!(!text.contains(part), "{part}: {text}");
        }
        assert!(text.contains("`await read(path)`") && text.contains("The file helpers cannot leave it.") && text.contains("after 2.5 seconds"));
        let net: CodeModeOptions = serde_json::from_value(json!({
            "format": "repl", "network": true, "workspace_template": "/srv/demo", "helpers": {"read": false, "write": false, "edit": false},
            "max_result_tokens": 0})).unwrap();
        let text = repl_description(&net, false);
        assert!(text.contains("Commands can use the network.") && text.contains("It starts as a copy of a project folder.") && !text.contains("Files,"));
        // No budget: nothing is cut, so nothing says so.
        assert!(!text.contains("is cut") && text.contains("`error` in place of `result`.\n\n"), "{text}");
        assert_eq!((grouped(999), grouped(24000), grouped(1234567)), ("999".to_string(), "24,000".to_string(), "1,234,567".to_string()));
    }
}
