//! The Stellarator API contract: request and response bodies, as JSON types with no server
//! dependencies (no sqlx, tokio or axum), so the server crates and every client, the nsh app's
//! web build included, share one definition. `stellarator_core::schemas` re-exports them with
//! their validation (the `Validate` impls). Field names, defaults and validation messages match the
//! Python backend this replaced, except where marked "v2" (background imports, prompts-only
//! imports, presets).

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// `{"role": "system" | "user" | "assistant", "content": str}`. Kept as JSON so unusual content
/// (lists of parts) survives.
pub type Message = Value;
pub type JsonMap = serde_json::Map<String, Value>;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub total: i64,
    pub offset: i64,
    pub limit: i64,
}

// ------------------------------------------------------------------------------------ endpoints

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Location {
    #[default]
    Local,
    Cloud,
}

impl Location {
    pub fn as_str(self) -> &'static str {
        match self {
            Location::Local => "local",
            Location::Cloud => "cloud",
        }
    }
}

fn d_concurrency() -> i64 {
    16
}

#[derive(Deserialize, Debug, Clone, Serialize, PartialEq)]
pub struct EndpointIn {
    pub name: String,
    pub base_url: String,
    #[serde(default)]
    pub api_key: Option<String>,
    #[serde(default)]
    pub location: Location,
    #[serde(default = "d_concurrency")]
    pub default_concurrency: i64,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
}

#[derive(Deserialize, Debug, Clone, Default, Serialize, PartialEq)]
pub struct EndpointPatch {
    pub name: Option<String>,
    pub base_url: Option<String>,
    /// None (or absent) leaves the key unchanged; "" removes it.
    pub api_key: Option<String>,
    pub location: Option<Location>,
    pub default_concurrency: Option<i64>,
    pub headers: Option<BTreeMap<String, String>>,
}

#[derive(Serialize, Debug, Clone, Deserialize, PartialEq)]
pub struct EndpointOut {
    pub id: i64,
    pub name: String,
    pub base_url: String,
    pub has_api_key: bool,
    /// Last 4 characters, e.g. "…a9f2".
    pub api_key_hint: Option<String>,
    pub location: String,
    pub default_concurrency: i64,
    pub headers: BTreeMap<String, String>,
    pub models: Vec<String>,
    pub last_checked_at: Option<DateTime<Utc>>,
    pub last_ok: Option<bool>,
    pub last_error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub run_count: i64,
}

#[derive(Deserialize, Debug, Clone, Serialize, PartialEq)]
pub struct EndpointTestIn {
    pub base_url: String,
    #[serde(default)]
    pub api_key: Option<String>,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    /// When testing an existing endpoint's edit form with the key left blank, use its saved key.
    #[serde(default)]
    pub endpoint_id: Option<i64>,
}

#[derive(Serialize, Debug, Clone, Deserialize, PartialEq)]
pub struct EndpointTestOut {
    pub ok: bool,
    pub models: Vec<String>,
    pub latency_ms: Option<i64>,
    pub error: Option<String>,
}

/// v2: a starting point for the Add endpoint form (`GET /api/endpoint-presets`).
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct EndpointPreset {
    /// "openrouter" | "lmstudio" | "ollama" | "vllm" | "sglang" | "llamacpp" | "openai"
    pub id: &'static str,
    pub name: &'static str,
    /// Already adjusted for where Stellarator runs (localhost, or host.docker.internal in Docker).
    pub base_url: String,
    pub location: Location,
    pub default_concurrency: i64,
    pub needs_api_key: bool,
    /// Where to get a key, when one is needed.
    pub api_key_url: Option<&'static str>,
    pub headers: BTreeMap<String, String>,
}

// ------------------------------------------------------------------------------------ prompt sets

/// v2: imports run in the background.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PromptSetStatus {
    Importing,
    Ready,
    Failed,
}

impl PromptSetStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Importing => "importing",
            Self::Ready => "ready",
            Self::Failed => "failed",
        }
    }
    pub fn parse(s: &str) -> Self {
        match s {
            "importing" => Self::Importing,
            "failed" => Self::Failed,
            _ => Self::Ready,
        }
    }
}

#[derive(Serialize, Debug, Clone, Deserialize, PartialEq)]
pub struct PromptSetOut {
    pub id: i64,
    pub name: String,
    pub source_kind: String,
    pub source: Value,
    /// Prompts stored so far (grows while importing).
    pub prompt_count: i64,
    pub created_at: DateTime<Utc>,
    pub run_count: i64,
    /// v2
    pub status: PromptSetStatus,
    /// v2: why it failed, or what it is doing ("Reading train"), else null.
    pub status_detail: Option<String>,
    /// v2: source rows read so far, and the total when known.
    pub rows_read: i64,
    pub rows_total: Option<i64>,
}

#[derive(Deserialize, Debug, Clone, Serialize, PartialEq)]
pub struct PromptSetPatch {
    pub name: String,
}

#[derive(Serialize, Debug, Clone, Deserialize, PartialEq)]
pub struct PromptOut {
    pub id: i64,
    pub idx: i64,
    pub messages: Vec<Message>,
    pub meta: Value,
}

// ------------------------------------------------------------------------------------ imports

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ImportFormat {
    #[default]
    Auto,
    Text,
    Markdown,
    Csv,
    Tsv,
    Json,
    Jsonl,
    Parquet,
}

/// How plain text and Markdown are split into prompts.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum SplitMode {
    /// Pick by content: separators, then headings, then list items, then blank lines.
    #[default]
    Auto,
    Line,
    BlankLine,
    Separator,
    Heading,
    ListItem,
    Whole,
}

/// v2: which part of a conversation becomes the prompt. Assistant turns after the chosen user turn
/// are always dropped, so a distilled dataset's responses never enter the prompt set.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Turns {
    /// Everything up to and including the last user turn (system message and earlier turns kept).
    #[default]
    UpToLastUser,
    /// The system message (if any) and the first user turn only.
    FirstUser,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ImportSource {
    Huggingface {
        /// "owner/name" or a huggingface.co URL.
        dataset: String,
        #[serde(default)]
        config: Option<String>,
        #[serde(default)]
        split: Option<String>,
        /// v2: import every split of the config (split is ignored).
        #[serde(default)]
        all_splits: bool,
    },
    File {
        /// Returned by POST /api/imports/upload.
        upload_id: String,
        #[serde(default)]
        format: ImportFormat,
    },
    Paste {
        text: String,
    },
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq)]
pub struct ImportMapping {
    /// Column holding the prompt: a string, or a list of chat messages (OpenAI {role, content} or
    /// ShareGPT {from, value}). None = auto-detect.
    #[serde(default)]
    pub prompt_field: Option<String>,
    /// Column holding a system prompt. None = detect automatically, "" = none.
    #[serde(default)]
    pub system_field: Option<String>,
    #[serde(default)]
    pub split_mode: SplitMode,
    /// v2
    #[serde(default)]
    pub turns: Turns,
    /// Row window, applied to source rows. limit None = all rows.
    #[serde(default)]
    pub offset: i64,
    #[serde(default)]
    pub limit: Option<i64>,
    /// Drop prompts whose final user text equals an earlier one.
    #[serde(default = "d_true")]
    pub dedupe: bool,
}

fn d_true() -> bool {
    true
}

/// Same as an empty JSON object: dedupe on, everything else automatic. (A derived Default would
/// turn dedupe off for requests that leave `mapping` out.)
impl Default for ImportMapping {
    fn default() -> Self {
        serde_json::from_value(Value::Object(Default::default())).expect("defaults")
    }
}

#[derive(Deserialize, Debug, Clone, Serialize, PartialEq)]
pub struct ImportPreviewIn {
    pub source: ImportSource,
    #[serde(default)]
    pub mapping: ImportMapping,
}

#[derive(Deserialize, Debug, Clone, Serialize, PartialEq)]
pub struct ImportCommitIn {
    pub source: ImportSource,
    #[serde(default)]
    pub mapping: ImportMapping,
    pub name: String,
}

#[derive(Serialize, Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColumnKind {
    Text,
    Messages,
    Number,
    Other,
}

#[derive(Serialize, Debug, Clone, Deserialize, PartialEq)]
pub struct ColumnInfo {
    pub name: String,
    pub kind: ColumnKind,
    /// First non-empty value, shortened.
    pub example: Option<String>,
    /// v2: true when the column looks like model output (response, completion, reasoning...). Such
    /// columns are never picked automatically as the prompt.
    pub looks_like_output: bool,
}

#[derive(Serialize, Debug, Clone, Deserialize, PartialEq)]
pub struct HfSplit {
    pub config: String,
    pub split: String,
    pub num_rows: Option<i64>,
}

#[derive(Serialize, Debug, Clone, Deserialize, PartialEq)]
pub struct ImportPreviewOut {
    /// "huggingface", "csv", "markdown", ...
    pub detected_format: String,
    /// Empty for text/markdown/paste.
    pub columns: Vec<ColumnInfo>,
    pub prompt_field: Option<String>,
    pub system_field: Option<String>,
    /// Set for text/markdown/paste.
    pub split_mode: Option<SplitMode>,
    /// Rows in the source (before offset/limit/dedupe), when known.
    pub total_rows: Option<i64>,
    /// Prompts the import will create, when known.
    pub estimated_prompts: Option<i64>,
    /// The first prompts as they will be stored (up to 20).
    pub prompts: Vec<Vec<Message>>,
    pub warnings: Vec<String>,
    /// Hugging Face only: every config/split.
    pub hf_splits: Vec<HfSplit>,
    pub hf_config: Option<String>,
    pub hf_split: Option<String>,
    /// v2: the prompts are taken from conversations, so `turns` applies.
    pub has_conversations: bool,
    /// v2: assistant turns or output columns that the import leaves out, e.g. ["messages: assistant
    /// turns", "response", "reasoning"]. Lets the UI say "Responses are left out" once.
    pub dropped: Vec<String>,
}

#[derive(Serialize, Debug, Clone, Deserialize, PartialEq)]
pub struct UploadOut {
    pub upload_id: String,
    pub filename: String,
    pub size: i64,
    pub detected_format: String,
}

// ------------------------------------------------------------------------------------ runs

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum MaxTokensField {
    #[default]
    #[serde(rename = "max_tokens")]
    MaxTokens,
    #[serde(rename = "max_completion_tokens")]
    MaxCompletionTokens,
}

impl MaxTokensField {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MaxTokens => "max_tokens",
            Self::MaxCompletionTokens => "max_completion_tokens",
        }
    }
}

fn d_samples() -> i64 {
    1
}
fn d_temperature() -> Option<f64> {
    Some(0.7)
}
fn d_max_tokens() -> Option<i64> {
    Some(8192)
}
fn d_think_open() -> String {
    "<think>".into()
}
fn d_think_close() -> String {
    "</think>".into()
}
fn d_attempts() -> i64 {
    4
}
fn d_timeout() -> f64 {
    1800.0
}
fn d_pause_after() -> i64 {
    10
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct RunParams {
    #[serde(default = "d_samples")]
    pub samples_per_prompt: i64,
    #[serde(default = "d_temperature")]
    pub temperature: Option<f64>,
    #[serde(default)]
    pub top_p: Option<f64>,
    #[serde(default = "d_max_tokens")]
    pub max_tokens: Option<i64>,
    /// Some APIs (OpenAI reasoning models) want max_completion_tokens instead of max_tokens.
    #[serde(default)]
    pub max_tokens_field: MaxTokensField,
    #[serde(default)]
    pub seed: Option<i64>,
    /// Replaces any system message from the prompt set when set.
    #[serde(default)]
    pub system_prompt: Option<String>,
    /// Wraps each user prompt; must contain {prompt}.
    #[serde(default)]
    pub user_template: Option<String>,
    /// Merged into the request body last.
    #[serde(default)]
    pub extra_body: JsonMap,
    #[serde(default = "d_true")]
    pub stream: bool,
    #[serde(default = "d_think_open")]
    pub think_open: String,
    #[serde(default = "d_think_close")]
    pub think_close: String,
    #[serde(default = "d_attempts")]
    pub max_attempts: i64,
    #[serde(default = "d_timeout")]
    pub request_timeout_s: f64,
    /// Pause the run after this many samples fail in a row (0 = never).
    #[serde(default = "d_pause_after")]
    pub pause_after_failures: i64,
    /// MCP tools for the model to call. None (the default): no tools. Left out of the JSON when
    /// None, so the parameters of runs without tools stay as they were.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools: Option<RunTools>,
}

fn d_max_rounds() -> i64 {
    8
}
fn d_tool_timeout() -> f64 {
    60.0
}
fn d_max_result_chars() -> i64 {
    20_000
}

/// Whether the model must call a tool.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ToolChoice {
    /// The model decides (`"tool_choice": "auto"`).
    #[default]
    Auto,
    /// The first request of each sample must call a tool (`"required"`); later requests of the
    /// sample use `auto`, so the model can answer once it has the results.
    Required,
}

/// One MCP server picked for a run.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct RunToolServer {
    pub server_id: i64,
    /// The tool names to offer, as the server names them. None: every tool of the server.
    #[serde(default)]
    pub tools: Option<Vec<String>>,
}

/// The tools section of a run's parameters (`params.tools`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct RunTools {
    /// The MCP servers whose tools the model gets. At least one, except in the `repl` format of
    /// code mode, which can run with the shell or the file helpers alone.
    #[serde(default)]
    pub servers: Vec<RunToolServer>,
    /// How many rounds of tool calls one sample may make (1 to 32). A round runs every call of one
    /// answer, then sends the results back; the model gets at most `max_rounds + 1` requests. An
    /// answer that still calls tools after the last round ends the sample as truncated, with finish
    /// reason `tool_rounds`. In code mode a round runs the answer's code tool calls.
    #[serde(default = "d_max_rounds")]
    pub max_rounds: i64,
    /// Seconds one tool call may take (1 to 3600). A call that takes longer returns an error result
    /// to the model.
    #[serde(default = "d_tool_timeout")]
    pub tool_timeout_s: f64,
    /// Longer tool results are cut to this many characters, with a marker (1000 to 1,000,000).
    /// Code mode: the code gets whole results; this only caps the copy of each inner call's result
    /// stored in the trace (the model's budget is `code.max_result_tokens`).
    #[serde(default = "d_max_result_chars")]
    pub max_result_chars: i64,
    #[serde(default)]
    pub tool_choice: ToolChoice,
    /// How the model gets the tools: `direct` (one function per MCP tool) or `code` (one tool
    /// that runs JavaScript: Cloudflare's Code Mode in the `code_tool` and `runtime` formats,
    /// Stellarator's REPL in the `repl` format). Missing in runs made before code mode existed,
    /// which are direct.
    #[serde(default)]
    pub mode: ToolMode,
    /// Code mode settings; null (or absent) means Cloudflare's defaults in the `code_tool` format.
    /// Ignored in direct mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<CodeModeOptions>,
}

impl Default for RunTools {
    fn default() -> Self {
        serde_json::from_value(serde_json::json!({"servers": []})).expect("defaults")
    }
}

/// How a run gives the model its MCP tools (`params.tools.mode`).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ToolMode {
    /// One function tool per MCP tool; the model calls them and gets each result back.
    #[default]
    Direct,
    /// One tool whose input is `{"code": string}`: the model writes JavaScript, Stellarator runs
    /// it in a sandbox, and only its result and output go back to the model. In the `code_tool`
    /// and `runtime` formats this is Code Mode as Cloudflare's `@cloudflare/codemode` defines it
    /// (an async arrow function that calls the MCP tools through namespaces); in the `repl`
    /// format it is Stellarator's REPL (a script that also runs shell commands and edits files).
    Code,
}

/// The code mode format of a run (`params.tools.code.format`): one of Cloudflare's two Code Mode
/// setups, or Stellarator's REPL. They differ in what the model reads, what its code can call and
/// what it gets back.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum CodeFormat {
    /// `createCodeTool({tools, executor})` from `@cloudflare/codemode/ai`
    /// (developers.cloudflare.com/agents/tools/codemode/ai-sdk/). The tool's description holds
    /// TypeScript declarations of every tool; the result is `{"result": ..., "logs": [...]}`, an
    /// error `Error: Code execution failed: ...`.
    #[default]
    CodeTool,
    /// `createCodemodeRuntime({ctx, executor, connectors}).tool()` with one `McpConnector` per
    /// server (developers.cloudflare.com/agents/tools/codemode/mcp/ and durable-runtime/). The
    /// description lists the connectors and a workflow; the code finds tools with
    /// `codemode.search(query)` and reads their types with `codemode.describe(target)`, then calls
    /// `<connector>.<method>(args)`; the result is
    /// `{"status": "completed", "executionId": ..., "result": ..., "logs": [...]}`, an error
    /// `{"status": "error", "executionId": ..., "error": ...}`. Approvals, saved snippets and
    /// rollback are not configured: no call pauses, `codemode.run` finds no snippet.
    Runtime,
    /// Stellarator's REPL, after Claude Code's experimental Code Mode
    /// (code.claude.com/docs/en/code-mode). One tool, `REPL`, whose input is `{"code": string}`:
    /// a JavaScript script with top-level `await`. It runs shell commands in a sandboxed
    /// workspace of the sample with a `$` template (`crates/shell`), edits files there with
    /// `edit`, `read` and `write`, and calls the run's MCP tools as `tools.<name>(args)`. The
    /// value of its last expression statement is the result. One JavaScript context per sample
    /// is kept across the sample's calls. The result is JSON with `result`, `stdout`, `stderr`,
    /// `toolsUsed` and, for a script that failed, `error`.
    ///
    /// Documented by Claude Code and followed: the tool's name and input, top-level `await`, `$`
    /// with `.text()` and `.nothrow()`, `edit(path, old, new)`, the last expression as the
    /// result with promises in it resolved, the result's field names, `Bash` in `toolsUsed` for
    /// `$`. Not published by Claude Code, so Stellarator's own: the tool's description, the
    /// result's text, how code calls MCP tools, `read` and `write`, and that variables persist.
    /// A dataset in this format is not in Claude Code's format.
    Repl,
}

/// Where code mode puts the MCP tools (`params.tools.code.namespaces`).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum CodeNamespaces {
    /// One namespace per server, named after it (`github.list_issues({...})`), as Cloudflare's
    /// `McpConnector` and `createCodeTool` with one named provider per server do.
    #[default]
    Servers,
    /// Every tool under `codemode` (`codemode.list_issues({...})`), as `createCodeTool` does with
    /// one tool set. Tools of the same name on two servers become `<server>__<tool>`. Only in the
    /// `code_tool` format: in the `runtime` format `codemode` is the platform's own namespace.
    Codemode,
}

/// The code tool's default name. Cloudflare's README registers the tool as `tools: { codemode }`.
pub const CODE_TOOL_NAME: &str = "codemode";

/// Cloudflare's default description of the code tool (`DEFAULT_DESCRIPTION` in
/// `packages/codemode/src/shared.ts`). `{{types}}` is replaced by the generated declarations
/// (the first occurrence, with JavaScript's `String.replace` rules).
pub const CODE_TOOL_DESCRIPTION: &str = "Execute code to achieve a goal.

Available:
{{types}}

Write an async arrow function in JavaScript that returns the result.
Do NOT use TypeScript syntax \u{2014} no type annotations, interfaces, or generics.
Do NOT define named functions then call them \u{2014} just write the arrow function body directly.

Example: async () => { const r = await codemode.searchWeb({ query: \"test\" }); return r; }";

/// The Cloudflare release whose formats code mode reproduces.
pub const CODE_MODE_FORMAT: &str = "@cloudflare/codemode 0.5.6";

/// `truncateResult`'s default budget, in tokens of 4 characters: what `max_result_tokens: null`
/// means in the `code_tool` format, and the budget of the console output in the `runtime` format.
pub const CODE_RESULT_TOKENS: i64 = 6000;

/// The `repl` format's default tool name, the name Claude Code gives its Code Mode tool.
pub const REPL_TOOL_NAME: &str = "REPL";

/// The `repl` format's default naming of MCP tools as methods of `tools`: Claude Code's public
/// naming of MCP tools, `mcp__<server>__<tool>`. `{server}` and `{tool}` stand for the names.
pub const REPL_TOOL_PATTERN: &str = "mcp__{server}__{tool}";

/// What a `repl` snapshot's `format` holds: the format's name and version.
pub const REPL_FORMAT: &str = "Stellarator REPL 1";

/// The name to show for the `repl` format wherever a dataset is described (the dataset card, the
/// docs): the format is Stellarator's, modeled on the documented parts of Claude Code's.
pub const REPL_FORMAT_LABEL: &str = "REPL (Stellarator's, after Claude Code's Code Mode)";

impl CodeFormat {
    /// The code tool's name when the run names none: `codemode` for Cloudflare's formats, `REPL`
    /// for the `repl` format.
    pub fn default_tool_name(self) -> &'static str {
        match self {
            CodeFormat::CodeTool | CodeFormat::Runtime => CODE_TOOL_NAME,
            CodeFormat::Repl => REPL_TOOL_NAME,
        }
    }
}

/// Which file helpers a `repl` script has (`params.tools.code.helpers`). All on by default.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReplHelpers {
    /// `read(path)`: the text of a file of the workspace.
    #[serde(default = "d_true")]
    pub read: bool,
    /// `write(path, text)`: creates or replaces a file of the workspace.
    #[serde(default = "d_true")]
    pub write: bool,
    /// `edit(path, oldText, newText)`: replaces one exact text in a file of the workspace.
    #[serde(default = "d_true")]
    pub edit: bool,
}

impl Default for ReplHelpers {
    fn default() -> Self {
        Self { read: true, write: true, edit: true }
    }
}

impl ReplHelpers {
    /// True when every helper is on (the default, left out of stored settings).
    pub fn all_on(&self) -> bool {
        self.read && self.write && self.edit
    }

    /// True when at least one helper is on.
    pub fn any(&self) -> bool {
        self.read || self.write || self.edit
    }
}

fn is_false(v: &bool) -> bool {
    !*v
}
fn d_code_timeout() -> f64 {
    60.0
}
fn d_code_memory_mb() -> i64 {
    128
}

/// Code mode settings (`params.tools.code`). In Cloudflare's formats every default is
/// Cloudflare's, except the memory limit, which Cloudflare leaves to the Workers runtime (128 MB
/// per isolate), and the result budget of the `code_tool` format (see `max_result_tokens`). The
/// `repl` format's settings and defaults are Stellarator's.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(remote = "Self")]
pub struct CodeModeOptions {
    /// The format: `code_tool` (the default) or `runtime` (Cloudflare's two setups), or `repl`
    /// (Stellarator's REPL).
    #[serde(default)]
    pub format: CodeFormat,
    /// The code tool's name (1 to 64 letters, digits, `_` or `-`). Left out or empty: the
    /// format's default, `codemode` for Cloudflare's formats (its docs register both setups'
    /// tools as `codemode`) and `REPL` for the `repl` format.
    #[serde(default)]
    pub tool_name: String,
    /// `code_tool`: the tool's description template, where `{{types}}` stands for the generated
    /// declarations; null: Cloudflare's default, [`CODE_TOOL_DESCRIPTION`]. `runtime`: the whole
    /// description, in place of the one the runtime writes (the `description` option of
    /// `runtime.tool()`); null: the runtime's own, which lists the connectors. `repl`: the
    /// description template, where `{{tools}}` stands for the declarations of the MCP tools;
    /// null: Stellarator's text, which states what the run's scripts have.
    #[serde(default)]
    pub description: Option<String>,
    /// `code_tool` only; the `runtime` format always has one connector per server (`servers`).
    #[serde(default)]
    pub namespaces: CodeNamespaces,
    /// Seconds one execution may take, its tool calls included (1 to 3600; Cloudflare: 60). Each
    /// tool call is also limited by `tool_timeout_s`. `repl`: seconds one script may take, its
    /// commands included; a command still running then is killed.
    #[serde(default = "d_code_timeout")]
    pub timeout_s: f64,
    /// The budget of the result the model sees, in tokens of 4 characters; a larger result is
    /// shrunk the way Cloudflare's `truncateResult` does it. 0: no truncation, else 100 to
    /// 1,000,000. Null: the format's default.
    ///
    /// - `code_tool`: null means [`CODE_RESULT_TOKENS`] (6000), and the console output gets the
    ///   same budget. `createCodeTool` itself never truncates: 0 is what it sends.
    /// - `runtime`: null means no truncation, as the runtime without `transformResult`; a number
    ///   is `transformResult: (r) => truncateResult(r, {maxTokens})`. The console output is always
    ///   bounded by `truncateResult`'s default (6000 tokens), as the runtime's tool does it.
    /// - `repl`: null means 6000. The budget applies to each of `result`, `stdout` and `stderr`:
    ///   a longer text keeps its beginning and its end around a line that says how many
    ///   characters were left out.
    #[serde(default)]
    pub max_result_tokens: Option<i64>,
    /// The same budget in characters; overrides `max_result_tokens * 4` when set (1,000 to
    /// 4,000,000), as `truncateResult`'s `maxChars` does. In the `runtime` format, setting it
    /// alone turns truncation on (`truncateResult(r, {maxChars})`).
    #[serde(default)]
    pub max_result_chars: Option<i64>,
    /// Memory one execution may use, in MB (8 to 1024). `repl`: the memory of the sample's
    /// JavaScript context, which keeps what its scripts declared.
    #[serde(default = "d_code_memory_mb")]
    pub memory_limit_mb: i64,
    /// `runtime` only: a short hint per connector, shown next to its name in the tool's
    /// description (`- \`github\` — <hint>`), as the `connectorHints` option of `runtime.tool()`.
    /// Keys are the servers' names (as given or as their namespaces); at most 2,000 characters
    /// each. Empty by default, as Cloudflare's.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub connector_hints: BTreeMap<String, String>,
    /// `runtime` only: whether `codemode.describe("<connector>")` carries the `instructions` the
    /// MCP server sent when the session was opened. True by default: Cloudflare's `McpConnector`
    /// includes them whenever the MCP connection has them, which the Agents SDK's connections do.
    #[serde(default = "d_true", skip_serializing_if = "is_true")]
    pub server_instructions: bool,
    /// `repl` only: scripts have `$`, which runs shell commands with bash in the sample's
    /// workspace, inside the operating system's sandbox (`crates/shell`). True by default. A run
    /// with the shell is refused where commands cannot run (Windows, Linux before 6.2) and, in
    /// server mode, without STELLARATOR_ALLOW_SHELL=1.
    #[serde(default = "d_true", skip_serializing_if = "is_true")]
    pub shell: bool,
    /// `repl` only: shell commands may use the network (IPv4 and IPv6). False by default: a
    /// command has no network at all. With it a command also reaches this machine's own
    /// services (loopback, the local network, link-local and cloud metadata addresses), so in
    /// server mode it needs STELLARATOR_ALLOW_SHELL_NETWORK=1 besides STELLARATOR_ALLOW_SHELL=1.
    #[serde(default, skip_serializing_if = "is_false")]
    pub network: bool,
    /// `repl` only: a folder on the computer that runs Stellarator, copied into every sample's
    /// workspace before its first script. Null: the workspace starts empty. In server mode a
    /// template needs STELLARATOR_ALLOW_SHELL=1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace_template: Option<String>,
    /// `repl` only, with a `workspace_template`: keep the template's version-control folders
    /// (`.git`, `.hg`, `.svn`, at any depth) in each sample's copy. False by default: they hold
    /// author names, emails, remote URLs (with any token in them) and the path the template was
    /// cloned from, which a command would print into the data. Nothing else is left out.
    #[serde(default, skip_serializing_if = "is_false")]
    pub template_vcs: bool,
    /// `repl` only: the file helpers scripts have. All three by default.
    #[serde(default, skip_serializing_if = "ReplHelpers::all_on")]
    pub helpers: ReplHelpers,
    /// `repl` only: how an MCP tool is named as a method of `tools`. `{server}` and `{tool}`
    /// stand for the server's and the tool's names; the name then becomes a JavaScript
    /// identifier by the rules of the other formats (`sanitizeToolName`). Null:
    /// [`REPL_TOOL_PATTERN`], `mcp__{server}__{tool}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_pattern: Option<String>,
}

// The derive above writes `CodeModeOptions::serialize` and `::deserialize` as plain functions
// (`remote = "Self"`), so that reading can fill in the tool name's default, which follows the
// format.
impl Serialize for CodeModeOptions {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        CodeModeOptions::serialize(self, serializer)
    }
}

impl<'de> Deserialize<'de> for CodeModeOptions {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut options = CodeModeOptions::deserialize(deserializer)?;
        // Blank means left out, as for the other optional texts of the settings.
        if options.tool_name.trim().is_empty() {
            options.tool_name = options.format.default_tool_name().to_string();
        }
        Ok(options)
    }
}

fn is_true(v: &bool) -> bool {
    *v
}

impl CodeModeOptions {
    /// `truncateResult`'s budget for the result, as (characters, tokens); None: no truncation.
    pub fn result_budget(&self) -> Option<(i64, i64)> {
        let tokens = match (self.max_result_tokens, self.format) {
            (Some(t), _) => t,
            (None, CodeFormat::CodeTool | CodeFormat::Repl) => CODE_RESULT_TOKENS,
            (None, CodeFormat::Runtime) if self.max_result_chars.is_some() => CODE_RESULT_TOKENS,
            (None, CodeFormat::Runtime) => 0,
        };
        (tokens > 0).then(|| (self.max_result_chars.unwrap_or(tokens * 4), tokens))
    }

    /// `truncateResult`'s budget for the console output, as (characters, tokens).
    pub fn logs_budget(&self) -> Option<(i64, i64)> {
        match self.format {
            CodeFormat::CodeTool | CodeFormat::Repl => self.result_budget(),
            CodeFormat::Runtime => Some((CODE_RESULT_TOKENS * 4, CODE_RESULT_TOKENS)),
        }
    }
}

impl Default for CodeModeOptions {
    fn default() -> Self {
        serde_json::from_value(Value::Object(Default::default())).expect("defaults")
    }
}

/// One tool as a run sends it: its name in the request and its name on the MCP server (they differ
/// when two selected servers have a tool of the same name: both become `<server>__<tool>`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ToolSnapshotTool {
    /// Direct mode: the function name sent. Code mode: how the code calls it,
    /// `<namespace>.<method>`.
    pub name: String,
    pub server_tool: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ToolSnapshotServer {
    pub server_id: i64,
    /// The server's name when the run was created.
    pub name: String,
    pub transport: McpTransport,
    pub tools: Vec<ToolSnapshotTool>,
}

/// The tools a run sends, fixed when the run is created (`RunOut.tools`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ToolSnapshot {
    pub servers: Vec<ToolSnapshotServer>,
    /// Exactly the request's `tools` array: OpenAI function definitions,
    /// `{"type": "function", "function": {"name", "description", "parameters"}}`. In code mode,
    /// the one code tool, its description holding the generated types.
    pub definitions: Vec<Value>,
    /// The mode the run uses (absent in snapshots made before code mode: direct).
    #[serde(default)]
    pub mode: ToolMode,
    /// Code mode: the code tool and how its namespace methods map to MCP tools. Absent in direct
    /// mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<CodeToolSnapshot>,
}

/// The code tool of a code mode run, as sent.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct CodeToolSnapshot {
    /// The tool's name (also `definitions[0].function.name`).
    pub tool_name: String,
    /// The generated TypeScript declarations, one block per namespace (input and output types,
    /// then `declare const <namespace>: {...}`). `code_tool`: what replaced `{{types}}` in the
    /// description. `runtime`: what `codemode.describe("<connector>")` returns for each connector,
    /// joined by blank lines; the description does not hold them. `repl`: the declarations of
    /// `tools`, what replaced `{{tools}}` in the description; empty for a run without MCP tools.
    pub types: String,
    /// The namespaces the code sees, in the order they are declared. `repl`: one, `tools`, with
    /// a method per MCP tool; none for a run without MCP tools.
    pub namespaces: Vec<CodeNamespace>,
    /// The Cloudflare release whose formats were followed, [`CODE_MODE_FORMAT`]; for the `repl`
    /// format, [`REPL_FORMAT`].
    pub format: String,
    /// The run's format (`params.tools.code.format`). Absent in snapshots made before the
    /// `runtime` format: `code_tool`.
    #[serde(default)]
    pub kind: CodeFormat,
    /// `runtime`: the connectors as the runtime describes them, in order; what
    /// `codemode.search` and `codemode.describe` read. Absent in the `code_tool` format.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub connectors: Vec<CodeConnector>,
}

/// A connector of the `runtime` format: one MCP server as Cloudflare's `McpConnector` describes it
/// (`connector.describe()`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CodeConnector {
    /// The connector's name, the global the code calls (also its `CodeNamespace.name`).
    pub name: String,
    /// The MCP server's `instructions`, shown by `codemode.describe("<name>")`; null when the
    /// server sent none or `server_instructions` is off.
    pub instructions: Option<String>,
    /// The hint shown next to the name in the description (`connector_hints`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    /// The methods, in the server's order.
    pub tools: Vec<CodeConnectorTool>,
}

/// A method of a connector, as `codemode.search` and `codemode.describe` see it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CodeConnectorTool {
    /// The method's name ([`CodeMethod::name`]).
    pub name: String,
    pub description: Option<String>,
    /// JSON Schema of the arguments, as the MCP server declares it.
    pub input_schema: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_schema: Option<Value>,
}

/// A global object of the sandbox, with one async method per MCP tool.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CodeNamespace {
    /// The global's name, a JavaScript identifier: the server's name through Cloudflare's
    /// `sanitizeToolName` (`my-server` becomes `my_server`), or `codemode`.
    pub name: String,
    pub methods: Vec<CodeMethod>,
}

/// `<namespace>.<name>(input)` calls `tool` on the MCP server `server`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CodeMethod {
    /// The tool's name through `sanitizeToolName` (`list-issues` becomes `list_issues`, `delete`
    /// becomes `delete_`).
    pub name: String,
    pub server_id: i64,
    /// The server's name when the run was created.
    pub server: String,
    /// The tool's name on the MCP server.
    pub tool: String,
}

impl Default for RunParams {
    fn default() -> Self {
        serde_json::from_value(Value::Object(Default::default())).expect("defaults")
    }
}

#[derive(Deserialize, Debug, Clone, Serialize, PartialEq)]
pub struct RunCreate {
    /// Default: "<model> on <prompt set name>".
    #[serde(default)]
    pub name: Option<String>,
    pub endpoint_id: i64,
    pub model: String,
    pub prompt_set_id: i64,
    #[serde(default = "d_concurrency")]
    pub concurrency: i64,
    #[serde(default)]
    pub params: RunParams,
}

#[derive(Deserialize, Debug, Clone, Default, Serialize, PartialEq)]
pub struct RunPatch {
    pub name: Option<String>,
    pub concurrency: Option<i64>,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum RunStatus {
    Running,
    /// No new requests; waiting for in-flight ones to finish.
    Pausing,
    Paused,
    Completed,
}

impl RunStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Pausing => "pausing",
            Self::Paused => "paused",
            Self::Completed => "completed",
        }
    }
    pub fn parse(s: &str) -> Self {
        match s {
            "running" => Self::Running,
            "pausing" => Self::Pausing,
            "paused" => Self::Paused,
            _ => Self::Completed,
        }
    }
}

#[derive(Serialize, Debug, Clone, Deserialize, PartialEq)]
pub struct RunOut {
    pub id: i64,
    pub name: String,
    pub endpoint_id: Option<i64>,
    pub endpoint_name: String,
    pub model: String,
    pub prompt_set_id: i64,
    pub prompt_set_name: String,
    pub params: RunParams,
    pub concurrency: i64,
    pub status: RunStatus,
    pub status_reason: Option<String>,
    pub total: i64,
    pub done: i64,
    pub failed: i64,
    pub truncated: i64,
    /// total - done - failed - in flight
    pub pending: i64,
    pub prompt_tokens: i64,
    pub completion_tokens: i64,
    pub reasoning_tokens: i64,
    pub active_seconds: f64,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
    /// The tool definitions the run sends and the servers they come from; null for runs without
    /// tools.
    #[serde(default)]
    pub tools: Option<ToolSnapshot>,
    /// Tool calls run so far, over all finished samples. In code mode: the code tool's calls
    /// (executions).
    #[serde(default)]
    pub tool_calls: i64,
    /// Code mode: the calls the executions made, over all finished samples: MCP tool calls and,
    /// in the `repl` format, shell commands and file helper calls. 0 in direct mode.
    #[serde(default)]
    pub inner_tool_calls: i64,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    /// No token yet.
    Waiting,
    Thinking,
    Answering,
    /// Tools are running (`LiveSequence.tools` names them).
    Tool,
    /// Code mode: the model's code is running (`LiveSequence.code` has its tool calls).
    Code,
}

/// A request in flight, for the run screen.
#[derive(Serialize, Debug, Clone, Deserialize, PartialEq)]
pub struct LiveSequence {
    pub sample_id: i64,
    pub prompt_idx: i64,
    pub sample_idx: i64,
    /// First ~160 chars of the last user message.
    pub prompt_preview: String,
    pub phase: Phase,
    /// Streamed so far (chunk count when the server does not report usage).
    pub tokens: i64,
    /// Last ~240 characters streamed (thinking or answer, per phase).
    pub tail: String,
    pub elapsed_ms: i64,
    pub attempt: i64,
    /// The request of the sample in flight: 1, then one more after each round of tool calls.
    #[serde(default = "d_one")]
    pub round: i64,
    /// While `phase` is `tool`: the tools running (as the model named them), else empty. While
    /// `phase` is `code`: the code tool's name.
    #[serde(default)]
    pub tools: Vec<String>,
    /// While `phase` is `code`, the executions' tool calls; else null.
    #[serde(default)]
    pub code: Option<LiveCode>,
}

/// The tool calls of the code running for a sample (all its executions of this round together,
/// when the model called the code tool more than once in one answer).
#[derive(Serialize, Debug, Clone, Deserialize, PartialEq, Default)]
pub struct LiveCode {
    /// Tool calls the code started so far, finished or not. `repl`: shell commands and file
    /// helper calls count too.
    pub calls: i64,
    /// The tool calls in progress, as the code called them (`github.list_issues`), oldest first.
    /// `repl`: `tools.<method>` for an MCP tool, `$ <command>` for a shell command (its first
    /// 80 characters), `edit <path>`, `read <path>` or `write <path>` for a file helper.
    pub running: Vec<String>,
}

fn d_one() -> i64 {
    1
}

#[derive(Serialize, Debug, Clone, Deserialize, PartialEq)]
pub struct MetricPoint {
    pub t: DateTime<Utc>,
    pub tokens_per_s: f64,
    pub samples_per_min: f64,
    pub active: i64,
    pub concurrency: i64,
    pub done: i64,
    pub failed: i64,
}

#[derive(Serialize, Debug, Clone, Deserialize, PartialEq)]
pub struct RunLive {
    pub run: RunOut,
    pub in_flight: i64,
    /// Up to 64, oldest first.
    pub sequences: Vec<LiveSequence>,
    /// Over the last ~10 s.
    pub tokens_per_s: f64,
    /// Over the last ~60 s.
    pub samples_per_min: f64,
    pub eta_seconds: Option<f64>,
    /// Downsampled to at most 240 points.
    pub metrics: Vec<MetricPoint>,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SampleStatus {
    Pending,
    Running,
    Done,
    Failed,
}

impl SampleStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Done => "done",
            Self::Failed => "failed",
        }
    }
    pub fn parse(s: &str) -> Self {
        match s {
            "running" => Self::Running,
            "done" => Self::Done,
            "failed" => Self::Failed,
            _ => Self::Pending,
        }
    }
}

#[derive(Serialize, Debug, Clone, Deserialize, PartialEq)]
pub struct SampleOut {
    pub id: i64,
    pub run_id: i64,
    pub prompt_id: i64,
    pub prompt_idx: i64,
    pub sample_idx: i64,
    pub status: SampleStatus,
    pub reasoning: Option<String>,
    pub response: Option<String>,
    pub finish_reason: Option<String>,
    pub prompt_tokens: Option<i64>,
    pub completion_tokens: Option<i64>,
    pub reasoning_tokens: Option<i64>,
    pub latency_ms: Option<i64>,
    pub ttft_ms: Option<i64>,
    pub attempts: i64,
    pub error: Option<String>,
    pub completed_at: Option<DateTime<Utc>>,
    /// The prompt as sent (after system_prompt and user_template).
    pub messages: Vec<Message>,
    /// Runs with tools: every message after the prompt, in order (assistant turns with their tool
    /// calls, tool results, the final answer). `reasoning` and `response` above are the last
    /// assistant turn's. Null for runs without tools and for samples not finished.
    #[serde(default)]
    pub trace: Option<Vec<TraceMessage>>,
    /// Tool calls run for this sample. In code mode: the code tool's calls (executions).
    #[serde(default)]
    pub tool_calls: i64,
    /// Code mode: the calls this sample's code made: MCP tool calls and, in the `repl` format,
    /// shell commands and file helper calls. 0 in direct mode.
    #[serde(default)]
    pub inner_tool_calls: i64,
}

/// A tool call the model made: `arguments` is the JSON text exactly as the model wrote it (it may
/// not parse).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

/// One assistant turn of a trace.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct TraceAssistant {
    pub reasoning: Option<String>,
    pub content: String,
    #[serde(default)]
    pub tool_calls: Vec<ToolCall>,
    pub finish_reason: Option<String>,
    pub prompt_tokens: Option<i64>,
    pub completion_tokens: Option<i64>,
    pub reasoning_tokens: Option<i64>,
    pub latency_ms: i64,
}

/// One tool result of a trace, as sent back to the model.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct TraceTool {
    pub tool_call_id: String,
    /// The tool's name as the model called it.
    pub name: String,
    /// The MCP server that ran it ("" when no server has a tool of that name, and for the code
    /// tool).
    pub server: String,
    /// The text sent to the model: the tool's text parts joined, a placeholder for each image or
    /// other part, or the error. Code mode: the code tool's result as Cloudflare's Code Mode sends
    /// it through the AI SDK. `code_tool` format: `{"result": ..., "logs": [...]}` as JSON, or
    /// `Error: Code execution failed: ...` (with the console output). `runtime` format:
    /// `{"status": "completed", "executionId": ..., "result": ..., "logs": [...]}`, or
    /// `{"status": "error", "executionId": ..., "error": ...}`. `repl` format:
    /// `{"result": ..., "stdout": ..., "stderr": ..., "toolsUsed": [...]}`, with `error` and no
    /// `result` for a script that failed.
    pub content: String,
    /// The tool reported an error, the arguments were not valid JSON, the tool is unknown, or the
    /// call timed out. The error text is still sent to the model. Code mode: the execution failed
    /// (or the input was not `{"code": string}`).
    pub is_error: bool,
    /// The result was longer than the run's `max_result_chars` and was cut. Code mode: the result
    /// or the console output was over `code.max_result_tokens` and was shrunk.
    pub truncated: bool,
    pub latency_ms: i64,
    /// Code mode: what happened inside the execution, for viewing and audit. The model saw only
    /// `content`; exports other than raw leave this out. Absent in direct mode, and when no code
    /// ran (the input was not `{"code": string}`, or the model called an unknown tool).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<CodeExecution>,
}

/// How a code execution ended.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CodeStatus {
    /// The code returned (its value, possibly undefined, went back to the model).
    Ok,
    /// The code threw (an uncaught exception, also from a tool call).
    Error,
    /// The code is not valid JavaScript.
    SyntaxError,
    /// The execution ran past `code.timeout_s` (also in a tight loop: it is interrupted).
    Timeout,
    /// The execution ran out of its `code.memory_limit_mb`.
    MemoryLimit,
}

/// One code execution: the code tool's call, from the model's code to what it returned.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct CodeExecution {
    /// The code as it ran: the model's `code` after Cloudflare's `normalizeCode` (fences stripped,
    /// wrapped in an async arrow function when it was not one). `repl`: the script as the model
    /// wrote it (the result's `code` field in Claude Code, which is kept here and not sent back).
    pub code: String,
    pub status: CodeStatus,
    /// The calls the code made, in the order it made them: MCP tool calls and, in the `repl`
    /// format, shell commands and file helper calls (`InnerToolCall.kind` tells them apart).
    pub calls: Vec<InnerToolCall>,
    /// The console output, in full: `console.log` lines as is, `console.warn` with `[warn] `,
    /// `console.error` with `[error] ` (as Cloudflare's executor captures them). Empty in the
    /// `repl` format, which has `stdout` and `stderr`.
    pub logs: Vec<String>,
    /// The value the code returned, as JSON text, before any truncation; null when it returned
    /// undefined or failed.
    pub result: Option<String>,
    /// Why it failed; null when it returned. In the `code_tool` format, the error's message (the
    /// text after `Code execution failed: ` in what the model saw); in the `runtime` and `repl`
    /// formats, the result's `error` as the model saw it.
    pub error: Option<String>,
    pub latency_ms: i64,
    /// `repl`: everything the script wrote to its standard output before any truncation
    /// (`console.log`, `console.info`, `console.debug`, and the output of commands that was not
    /// captured). Absent in the other formats.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stdout: Option<String>,
    /// `repl`: the same for the standard error (`console.warn`, `console.error`, commands).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stderr: Option<String>,
}

/// What a call made by code was (`InnerToolCall.kind`).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum InnerCallKind {
    /// A call of an MCP tool. The only kind in Cloudflare's formats, and left out of the JSON.
    #[default]
    Mcp,
    /// `repl`: a shell command (`$`). `InnerToolCall.shell` has its exit code and output.
    Shell,
    /// `repl`: `edit(path, oldText, newText)`.
    Edit,
    /// `repl`: `read(path)`.
    Read,
    /// `repl`: `write(path, text)`.
    Write,
}

impl InnerCallKind {
    pub fn is_mcp(&self) -> bool {
        *self == InnerCallKind::Mcp
    }
}

/// A shell command a `repl` script ran (`InnerToolCall.shell`).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct ShellCall {
    /// The shell's exit code as the script got it: 128 plus the signal's number when a signal
    /// ended the shell (137 after a kill); null when the command did not start.
    pub exit_code: Option<i32>,
    /// What the command wrote to its standard output, as the script got it: capped by the
    /// sandbox (the beginning and the end kept), the computer's host name replaced. Stored cut
    /// to the run's `max_result_chars` (`InnerToolCall.truncated`).
    pub stdout: String,
    /// The same for the standard error.
    pub stderr: String,
    /// The script's time ran out while the command ran, and the command was killed.
    pub timed_out: bool,
    /// The limit that stopped the command: `workspace_size`, `workspace_entries`, `memory`,
    /// `processes` or `open_files`; null when none did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<String>,
}

/// A call the model's code made inside an execution: of an MCP tool or, in the `repl` format, a
/// shell command or a file helper.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct InnerToolCall {
    /// What the call was. Left out for an MCP tool call, so traces of Cloudflare's formats read as
    /// they did.
    #[serde(default, skip_serializing_if = "InnerCallKind::is_mcp")]
    pub kind: InnerCallKind,
    /// As the code called it: `<namespace>.<method>`. `repl`: `tools.<method>`, `$`, `edit`,
    /// `read` or `write`.
    pub method: String,
    /// The MCP server and the tool's name there; both "" when the namespace has no such method.
    /// `repl`: for a shell command or a file helper the server is "" and the tool is the name
    /// the result's `toolsUsed` lists: `Bash`, `Edit`, `Read` or `Write`.
    pub server: String,
    pub tool: String,
    /// The first argument the code passed (the tool's arguments), as JSON; null when none.
    /// `repl`: `{"command": ...}` for a shell command, as bash got it; `{"path": ...}` for
    /// `read`; `{"path", "old_text", "new_text"}` for `edit`; `{"path", "text"}` for `write`
    /// (long texts cut to the run's `max_result_chars`).
    pub arguments: Value,
    /// What the code got back: a string as is, any other value as JSON text. For an error, the
    /// message of the exception the call threw in the code. `repl`: a command's standard output;
    /// the text `read` returned; a sentence saying what `edit` or `write` changed.
    pub result: String,
    /// The call threw in the code: the tool reported an error, failed or timed out, the method does
    /// not exist, or the execution ended before the call finished. `repl`: also a command that
    /// exited with another code than 0, whether or not the script let it throw.
    pub is_error: bool,
    /// `result` is stored cut to the run's `max_result_chars` (the code got all of it).
    pub truncated: bool,
    pub latency_ms: i64,
    /// `repl`: a shell command's exit code and output. Absent for every other call.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shell: Option<ShellCall>,
}

/// A message of a sample's trace, tagged by `role`: `{"role": "assistant", ...TraceAssistant}` or
/// `{"role": "tool", ...TraceTool}`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "role", rename_all = "lowercase")]
pub enum TraceMessage {
    Assistant(TraceAssistant),
    Tool(TraceTool),
}

/// A row in a run's sample table (text shortened).
#[derive(Serialize, Debug, Clone, Deserialize, PartialEq)]
pub struct SampleSummary {
    pub id: i64,
    pub prompt_idx: i64,
    pub sample_idx: i64,
    pub status: SampleStatus,
    pub prompt_preview: String,
    pub response_preview: Option<String>,
    pub has_reasoning: bool,
    pub finish_reason: Option<String>,
    pub completion_tokens: Option<i64>,
    pub latency_ms: Option<i64>,
    pub error: Option<String>,
    /// Tool calls run for this sample (code mode: executions).
    #[serde(default)]
    pub tool_calls: i64,
    /// Code mode: the MCP tool calls this sample's code made.
    #[serde(default)]
    pub inner_tool_calls: i64,
}

// ------------------------------------------------------------------------------------ MCP servers

/// How Stellarator talks to an MCP server: a child process on stdin/stdout, or streamable HTTP.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum McpTransport {
    #[default]
    Stdio,
    Http,
}

impl McpTransport {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stdio => "stdio",
            Self::Http => "http",
        }
    }
    pub fn parse(s: &str) -> Self {
        if s == "http" {
            Self::Http
        } else {
            Self::Stdio
        }
    }
}

/// `POST /api/mcp-servers`. Stdio servers need `command`; HTTP servers need `url`.
#[derive(Deserialize, Debug, Clone, Serialize, PartialEq)]
pub struct McpServerIn {
    /// Letters, digits, `_` and `-`; 1 to 64 characters; unique (ignoring case).
    pub name: String,
    pub transport: McpTransport,
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub args: Vec<String>,
    /// Environment variables for the process (stdio). Secret: never returned.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    #[serde(default)]
    pub url: Option<String>,
    /// HTTP headers sent with every request (http), e.g. Authorization. Secret: never returned.
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    #[serde(default = "d_true")]
    pub enabled: bool,
}

/// `PATCH /api/mcp-servers/{id}`. Absent fields stay as they are.
///
/// `env` and `headers`, when given, are the complete new set of names: a name with a string value
/// gets that value, a name with `null` keeps its saved value (422 if it has none), and a saved name
/// left out is removed.
#[derive(Deserialize, Debug, Clone, Default, Serialize, PartialEq)]
pub struct McpServerPatch {
    pub name: Option<String>,
    pub transport: Option<McpTransport>,
    pub command: Option<String>,
    pub args: Option<Vec<String>>,
    pub env: Option<BTreeMap<String, Option<String>>>,
    pub url: Option<String>,
    pub headers: Option<BTreeMap<String, Option<String>>>,
    pub enabled: Option<bool>,
}

/// A secret's name and the end of its value, e.g. `{"name": "GITHUB_TOKEN", "hint": "…a9f2"}`
/// (`"…"` for values of 8 characters or fewer, null for an empty value).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct SecretHint {
    pub name: String,
    pub hint: Option<String>,
}

/// The outcome of the last check (`POST /api/mcp-servers/{id}/check`).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum McpStatus {
    /// Never checked, or changed since the last check.
    #[default]
    Unchecked,
    Ok,
    Error,
}

impl McpStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unchecked => "unchecked",
            Self::Ok => "ok",
            Self::Error => "error",
        }
    }
    pub fn parse(s: &str) -> Self {
        match s {
            "ok" => Self::Ok,
            "error" => Self::Error,
            _ => Self::Unchecked,
        }
    }
}

/// A tool as the MCP server lists it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct McpTool {
    pub name: String,
    pub description: Option<String>,
    /// JSON Schema of the arguments.
    pub input_schema: Value,
    /// JSON Schema of the structured result, when the server declares one (code mode types the
    /// method's result with it). Absent otherwise, and in lists saved before code mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_schema: Option<Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct McpServerOut {
    pub id: i64,
    pub name: String,
    pub transport: McpTransport,
    pub command: Option<String>,
    pub args: Vec<String>,
    /// Names and hints only; values are never returned.
    pub env: Vec<SecretHint>,
    pub url: Option<String>,
    /// Names and hints only; values are never returned.
    pub headers: Vec<SecretHint>,
    pub enabled: bool,
    pub status: McpStatus,
    /// Why the last check failed.
    pub error: Option<String>,
    pub checked_at: Option<DateTime<Utc>>,
    /// The name and version the server reported at the last check, e.g. "github-mcp 1.2.0".
    pub server_info: Option<String>,
    /// The tools found by the last successful check.
    pub tools: Vec<McpTool>,
    /// Null when this server can be used here; otherwise why not (a stdio server in server mode
    /// without STELLARATOR_ALLOW_STDIO_MCP=1).
    pub blocked: Option<String>,
    /// Runs that use this server.
    pub run_count: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// `POST /api/mcp-servers/import`: pasted JSON in any common shape: `{"mcpServers": {...}}`
/// (Claude Desktop, Cursor, Windsurf), `{"servers": {...}}` (VS Code), `{"name": {...}}`, or one
/// server object.
#[derive(Deserialize, Debug, Clone, Serialize, PartialEq)]
pub struct McpImportIn {
    pub text: String,
    /// Check each created server before answering (connect and list its tools).
    #[serde(default)]
    pub check: bool,
}

/// A pasted entry and what happened to it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct McpImportNote {
    /// The entry's name in the pasted JSON ("" for a single unnamed object).
    pub entry: String,
    pub message: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct McpImportOut {
    pub created: Vec<McpServerOut>,
    /// Entries not imported, with the reason.
    pub errors: Vec<McpImportNote>,
    /// Entries imported with a change: renamed because the name was taken, or a legacy SSE URL
    /// saved as streamable HTTP.
    pub notes: Vec<McpImportNote>,
}

// ------------------------------------------------------------------------------------ exports

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum SftFormat {
    #[default]
    Messages,
    Sharegpt,
    Alpaca,
    PromptCompletion,
    Raw,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum PrefFormat {
    #[default]
    Dpo,
    Kto,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum FileType {
    #[default]
    Jsonl,
    Json,
    Parquet,
    Csv,
}

/// Where the thinking trace goes in the exported assistant turn.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ReasoningPlacement {
    #[default]
    ThinkTags,
    ReasoningContent,
    Thinking,
    Omit,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ExportOptions {
    #[serde(default)]
    pub format: SftFormat,
    #[serde(default)]
    pub file_type: FileType,
    #[serde(default)]
    pub reasoning: ReasoningPlacement,
    #[serde(default = "d_true", deserialize_with = "de_bool")]
    pub include_system: bool,
    #[serde(default = "d_true", deserialize_with = "de_bool")]
    pub exclude_truncated: bool,
    #[serde(default, deserialize_with = "de_bool")]
    pub require_reasoning: bool,
    #[serde(default, deserialize_with = "de_bool")]
    pub first_sample_only: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct PrefExportOptions {
    #[serde(default)]
    pub format: PrefFormat,
    #[serde(default)]
    pub file_type: FileType,
    #[serde(default)]
    pub reasoning: ReasoningPlacement,
    #[serde(default = "d_true", deserialize_with = "de_bool")]
    pub include_system: bool,
    /// True: prompt/chosen/rejected are message lists (TRL conversational). False: plain strings.
    #[serde(default = "d_true", deserialize_with = "de_bool")]
    pub conversational: bool,
}

/// Accepts JSON booleans and the query-string forms "true"/"false"/"1"/"0".
fn de_bool<'de, D: serde::Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum B {
        B(bool),
        S(String),
    }
    match B::deserialize(d)? {
        B::B(b) => Ok(b),
        B::S(s) => match s.as_str() {
            "true" | "1" | "True" => Ok(true),
            "false" | "0" | "False" => Ok(false),
            other => Err(serde::de::Error::custom(format!(
                "invalid value: \"{other}\", expected true or false"
            ))),
        },
    }
}

#[derive(Serialize, Debug, Clone, Deserialize, PartialEq)]
pub struct ExportPreviewOut {
    /// Records the export will contain.
    pub count: i64,
    /// Reason -> count, e.g. {"truncated": 12, "failed": 3}.
    pub skipped: BTreeMap<String, i64>,
    /// The first record exactly as it will be written.
    pub example: Option<Value>,
    pub filename: String,
}

fn d_split() -> String {
    "train".into()
}

#[derive(Deserialize, Debug, Clone, Serialize, PartialEq)]
pub struct HubPushIn {
    /// "owner/name"
    pub repo_id: String,
    #[serde(default = "d_true")]
    pub private: bool,
    #[serde(default = "d_split")]
    pub split: String,
}

#[derive(Deserialize, Debug, Clone, Serialize, PartialEq)]
pub struct RunHubIn {
    #[serde(default = "default_export_options")]
    pub options: ExportOptions,
    pub target: HubPushIn,
}

#[derive(Deserialize, Debug, Clone, Serialize, PartialEq)]
pub struct PrefHubIn {
    #[serde(default = "default_pref_options")]
    pub options: PrefExportOptions,
    pub target: HubPushIn,
}

fn default_export_options() -> ExportOptions {
    serde_json::from_value(Value::Object(Default::default())).expect("defaults")
}
fn default_pref_options() -> PrefExportOptions {
    serde_json::from_value(Value::Object(Default::default())).expect("defaults")
}

#[derive(Serialize, Debug, Clone, Deserialize, PartialEq)]
pub struct HubPushOut {
    pub url: String,
    pub count: i64,
}

// ------------------------------------------------------------------------------------ preferences

#[derive(Deserialize, Debug, Clone, Serialize, PartialEq)]
pub struct PreferenceSetCreate {
    pub name: String,
    pub run_ids: Vec<i64>,
}

#[derive(Serialize, Debug, Clone, Deserialize, PartialEq)]
pub struct RunRef {
    pub id: i64,
    pub name: String,
    pub model: String,
}

#[derive(Serialize, Debug, Clone, Deserialize, PartialEq)]
pub struct PreferenceSetOut {
    pub id: i64,
    pub name: String,
    pub prompt_set_id: i64,
    pub prompt_set_name: String,
    pub run_ids: Vec<i64>,
    pub runs: Vec<RunRef>,
    /// Prompts with at least two finished candidates.
    pub prompt_count: i64,
    /// Prompts with a pair.
    pub decided: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize, Debug, Clone, Deserialize, PartialEq)]
pub struct Candidate {
    pub sample_id: i64,
    pub run_id: i64,
    pub run_name: String,
    pub model: String,
    pub sample_idx: i64,
    pub reasoning: Option<String>,
    pub response: Option<String>,
    pub finish_reason: Option<String>,
    pub completion_tokens: Option<i64>,
    pub reasoning_tokens: Option<i64>,
    /// Tool calls run for this sample (code mode: executions).
    #[serde(default)]
    pub tool_calls: i64,
    /// Code mode: the MCP tool calls this sample's code made.
    #[serde(default)]
    pub inner_tool_calls: i64,
    /// The sample's trace (runs with tools), as in `SampleOut.trace`.
    #[serde(default)]
    pub trace: Option<Vec<TraceMessage>>,
}

#[derive(Serialize, Debug, Clone, Deserialize, PartialEq)]
pub struct PreferenceItem {
    pub prompt_id: i64,
    pub prompt_idx: i64,
    pub messages: Vec<Message>,
    pub candidates: Vec<Candidate>,
    pub chosen_sample_id: Option<i64>,
    pub rejected_sample_id: Option<i64>,
    pub source: Option<String>,
}

#[derive(Deserialize, Debug, Clone, Serialize, PartialEq)]
pub struct PairIn {
    pub chosen_sample_id: i64,
    pub rejected_sample_id: i64,
}

// Pair rules (different samples, same prompt, finished, in the set's runs) need the database and
// must answer 404 before 422, so the preferences routes check them in the handler.

/// Prefer every finished sample of one run over another run's, prompt by prompt.
#[derive(Deserialize, Debug, Clone, Serialize, PartialEq)]
pub struct AutoPairIn {
    pub chosen_run_id: i64,
    pub rejected_run_id: i64,
    /// Replace pairs already made by hand.
    #[serde(default)]
    pub overwrite: bool,
}

#[derive(Serialize, Debug, Clone, Deserialize, PartialEq)]
pub struct AutoPairOut {
    pub created: i64,
    pub skipped: i64,
}

// ------------------------------------------------------------------------------------ settings

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct SettingsOut {
    pub hf_token_set: bool,
    pub hf_token_hint: Option<String>,
    pub hf_token_from_env: bool,
    pub data_dir: String,
    pub version: String,
    /// v2: "docker" | "desktop" | "native"
    pub mode: &'static str,
    /// Stdio MCP servers can be added and run: always in the desktop app; in server mode only with
    /// STELLARATOR_ALLOW_STDIO_MCP=1.
    pub stdio_mcp_allowed: bool,
    /// Whether runs in the `repl` format can use the shell here.
    pub shell: ShellSupportOut,
}

/// Whether `repl` runs can run shell commands on this computer (`SettingsOut.shell`). A run with
/// `shell: true` is created only when both `available` and `allowed` are true.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ShellSupportOut {
    /// This computer has a sandbox for commands, and it passed its self-test: macOS, or Linux
    /// 6.2 or later with Landlock. False on Windows.
    pub available: bool,
    /// The sandbox: `landlock` (Linux: Landlock and seccomp), `seatbelt` (macOS) or `none`.
    pub mechanism: String,
    /// Why commands cannot run here, in a sentence for the user; null when they can.
    pub reason: Option<String>,
    /// Limits of the sandbox on this computer that a user should know.
    pub notes: Vec<String>,
    /// Runs may use the shell and a workspace template: always in the desktop app; in server
    /// mode only with STELLARATOR_ALLOW_SHELL=1.
    pub allowed: bool,
    /// Runs may also give their commands the network (`network: true`): always in the desktop
    /// app; in server mode only with STELLARATOR_ALLOW_SHELL_NETWORK=1 besides
    /// STELLARATOR_ALLOW_SHELL=1. A command with the network reaches this machine's own services,
    /// Stellarator's API among them (docs/tools.md, "Where the shell runs").
    #[serde(default)]
    pub network_allowed: bool,
}

#[derive(Deserialize, Debug, Clone, Default, Serialize, PartialEq)]
pub struct SettingsIn {
    /// None leaves it unchanged; "" removes it.
    #[serde(default)]
    pub hf_token: Option<String>,
}

// ------------------------------------------------------------------------------------ notices

/// `GET /api/notices`: Stellarator's own license and the third-party notices
/// (THIRD-PARTY-NOTICES.md, which the server has in its binary), without the license texts:
/// `GET /api/notices/texts/{id}` answers one.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct NoticesOut {
    pub version: String,
    /// Stellarator's license, as an SPDX expression: `MIT`.
    pub license: String,
    /// Stellarator's LICENSE file.
    pub license_text: String,
    /// The Cargo packages by name, then the other material (fonts, icons, JavaScript, the
    /// installers' parts), in the file's order.
    pub entries: Vec<NoticeEntry>,
    /// The license texts, without their bodies, in the file's order.
    pub texts: Vec<NoticeTextInfo>,
}

/// A package or another item of THIRD-PARTY-NOTICES.md.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct NoticeEntry {
    /// `package`: a Cargo package. `other`: material outside Cargo.
    pub kind: String,
    pub name: String,
    /// The package's version; empty for other material.
    pub version: String,
    /// The license, as an SPDX expression where there is one (`MIT OR Apache-2.0`).
    pub license: String,
    /// What ships it: `Docker image`, `macOS app`, `web UI`, `Linux AppImage`, ...
    pub ships_in: Vec<String>,
    pub authors: Option<String>,
    pub copyright: Vec<String>,
    /// Where it is in Stellarator (other material).
    pub location: Option<String>,
    pub source: Option<String>,
    pub note: Option<String>,
    pub texts: Vec<NoticeTextRef>,
}

/// One of an entry's license texts, and the file of the package it is.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct NoticeTextRef {
    pub id: u32,
    pub file: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct NoticeTextInfo {
    pub id: u32,
    /// `MIT License`, `Apache License 2.0`, `NOTICE of arrow-array`, ...
    pub title: String,
}

/// `GET /api/notices/texts/{id}`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct NoticeText {
    pub id: u32,
    pub title: String,
    pub body: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tools_saved_before_code_mode_are_direct() {
        let old: RunTools = serde_json::from_value(serde_json::json!({
            "servers": [{"server_id": 1, "tools": null}], "max_rounds": 8, "tool_timeout_s": 60.0,
            "max_result_chars": 20000, "tool_choice": "auto"
        }))
        .unwrap();
        assert_eq!((old.mode, old.code.as_ref()), (ToolMode::Direct, None));
        let saved = serde_json::to_value(&old).unwrap();
        assert_eq!(saved["mode"], "direct");
        assert!(saved.get("code").is_none());
        let snap: ToolSnapshot = serde_json::from_value(serde_json::json!({"servers": [], "definitions": []})).unwrap();
        assert_eq!((snap.mode, snap.code), (ToolMode::Direct, None));
    }

    #[test]
    fn code_options_default_to_cloudflare() {
        let o = CodeModeOptions::default();
        assert_eq!(o.tool_name, "codemode");
        assert_eq!((o.description.as_deref(), o.namespaces), (None, CodeNamespaces::Servers));
        assert_eq!((o.format, o.max_result_tokens, o.server_instructions), (CodeFormat::CodeTool, None, true));
        assert!(o.connector_hints.is_empty());
        // The result budget follows the format: 6000 tokens for the code tool, none for the runtime.
        assert_eq!((o.result_budget(), o.logs_budget()), (Some((24000, 6000)), Some((24000, 6000))));
        let r: CodeModeOptions = serde_json::from_value(serde_json::json!({"format": "runtime"})).unwrap();
        assert_eq!((r.format, r.result_budget(), r.logs_budget()), (CodeFormat::Runtime, None, Some((24000, 6000))));
        let r: CodeModeOptions =
            serde_json::from_value(serde_json::json!({"format": "runtime", "max_result_tokens": 500, "max_result_chars": 1000})).unwrap();
        assert_eq!((r.result_budget(), r.logs_budget()), (Some((1000, 500)), Some((24000, 6000))));
        let zero: CodeModeOptions = serde_json::from_value(serde_json::json!({"max_result_tokens": 0})).unwrap();
        assert_eq!(zero.result_budget(), None);
        let chars: CodeModeOptions = serde_json::from_value(serde_json::json!({"format": "runtime", "max_result_chars": 2000})).unwrap();
        assert_eq!(chars.result_budget(), Some((2000, 6000)));
        // Defaults stay out of the stored settings; a snapshot made before the runtime format reads as code_tool.
        let saved = serde_json::to_value(&o).unwrap();
        assert!(saved.get("connector_hints").is_none() && saved.get("server_instructions").is_none());
        let old: CodeToolSnapshot = serde_json::from_value(serde_json::json!({
            "tool_name": "codemode", "types": "", "namespaces": [], "format": "@cloudflare/codemode 0.5.6"})).unwrap();
        assert_eq!((old.kind, old.connectors.len()), (CodeFormat::CodeTool, 0));
        assert_eq!((o.timeout_s, o.max_result_tokens, o.max_result_chars, o.memory_limit_mb), (60.0, None, None, 128));
        let t: RunTools = serde_json::from_value(serde_json::json!({"servers": [], "mode": "code"})).unwrap();
        assert_eq!((t.mode, t.code), (ToolMode::Code, None));
    }

    #[test]
    fn repl_options_have_their_own_defaults() {
        let r: CodeModeOptions = serde_json::from_value(serde_json::json!({"format": "repl"})).unwrap();
        assert_eq!((r.format, r.tool_name.as_str()), (CodeFormat::Repl, "REPL"));
        assert_eq!((r.shell, r.network, r.workspace_template.as_deref(), r.tool_pattern.as_deref()), (true, false, None, None));
        assert!(r.helpers.all_on());
        assert_eq!((r.timeout_s, r.memory_limit_mb, r.result_budget()), (60.0, 128, Some((24000, 6000))));
        // The name follows the format unless the run gives one; an empty name is the default too.
        let named: CodeModeOptions = serde_json::from_value(serde_json::json!({"format": "repl", "tool_name": "js"})).unwrap();
        assert_eq!(named.tool_name, "js");
        let empty: CodeModeOptions = serde_json::from_value(serde_json::json!({"tool_name": ""})).unwrap();
        assert_eq!(empty.tool_name, "codemode");
        // Blank is empty: the format's default, not a name the check refuses.
        let blank: CodeModeOptions = serde_json::from_value(serde_json::json!({"format": "repl", "tool_name": " \t "})).unwrap();
        assert_eq!(blank.tool_name, "REPL");
        // Stored settings: the resolved name, and the repl settings only where they differ.
        let saved = serde_json::to_value(&r).unwrap();
        assert_eq!((saved["format"].clone(), saved["tool_name"].clone()), (serde_json::json!("repl"), serde_json::json!("REPL")));
        for key in ["shell", "network", "workspace_template", "template_vcs", "helpers", "tool_pattern"] {
            assert!(saved.get(key).is_none(), "{key}");
        }
        assert!(!r.template_vcs);
        assert!(serde_json::to_value(CodeModeOptions::default()).unwrap().get("shell").is_none());
        let off: CodeModeOptions = serde_json::from_value(serde_json::json!({
            "format": "repl", "shell": false, "network": true, "helpers": {"write": false}, "workspace_template": "/srv/project",
            "template_vcs": true, "tool_pattern": "{tool}"})).unwrap();
        assert_eq!((off.shell, off.network, off.helpers), (false, true, ReplHelpers { read: true, write: false, edit: true }));
        let saved = serde_json::to_value(&off).unwrap();
        assert_eq!(saved["template_vcs"], true);
        assert_eq!(saved["helpers"], serde_json::json!({"read": true, "write": false, "edit": true}));
        assert_eq!((saved["shell"].clone(), saved["tool_pattern"].clone()), (serde_json::json!(false), serde_json::json!("{tool}")));
        assert_eq!(serde_json::from_value::<CodeModeOptions>(saved).unwrap(), off);
        // A repl run needs no MCP server.
        let t: RunTools = serde_json::from_value(serde_json::json!({"mode": "code", "code": {"format": "repl"}})).unwrap();
        assert!(t.servers.is_empty());
    }

    #[test]
    fn traces_of_the_cloudflare_formats_read_and_write_as_before() {
        let text = r#"{"method":"docs.add","server":"docs","tool":"add","arguments":{"a":2},"result":"4","is_error":false,"truncated":false,"latency_ms":3}"#;
        let call: InnerToolCall = serde_json::from_str(text).unwrap();
        assert_eq!((call.kind, call.shell.as_ref()), (InnerCallKind::Mcp, None));
        assert_eq!(serde_json::to_string(&call).unwrap(), text);
        let text = r#"{"code":"async () => 1","status":"ok","calls":[],"logs":[],"result":"1","error":null,"latency_ms":2}"#;
        let execution: CodeExecution = serde_json::from_str(text).unwrap();
        assert_eq!((execution.stdout.as_ref(), execution.stderr.as_ref()), (None, None));
        assert_eq!(serde_json::to_string(&execution).unwrap(), text);
        let shell = InnerToolCall {
            kind: InnerCallKind::Shell,
            method: "$".into(),
            server: String::new(),
            tool: "Bash".into(),
            arguments: serde_json::json!({"command": "ls"}),
            result: "a.txt\n".into(),
            is_error: false,
            truncated: false,
            latency_ms: 4,
            shell: Some(ShellCall { exit_code: Some(0), stdout: "a.txt\n".into(), ..ShellCall::default() }),
        };
        let saved = serde_json::to_value(&shell).unwrap();
        assert_eq!(saved["kind"], "shell");
        assert_eq!(saved["shell"], serde_json::json!({"exit_code": 0, "stdout": "a.txt\n", "stderr": "", "timed_out": false}));
    }
}
