//! Code mode traces (DESIGN.md, "Tool traces"): the model's call to the code tool is a card of its
//! own, because what it did is the code and the tool calls the code made, not the arguments.
//!
//! - Pure: [`status_tag`] and [`status_word`] (how an execution ended), [`group_inner_calls`] (the
//!   calls an execution made, a method once with its count), [`code_runs`] (the executions of a
//!   trace), [`counts`] and [`fold_summary`] ("2 code runs · 5 tool calls"), [`fence_for`];
//!   for the durable runtime's format, [`runtime_message`] (its tool message taken apart),
//!   [`runtime_lookups`] (the runtime's own functions a program calls), [`readable_json`] and
//!   [`seen_text`].
//! - [`code_card`]: one execution in the sample viewer. Header: a chevron, the tool's name in mono,
//!   "3 tool calls" muted, the status tag (ERROR, SYNTAX ERROR, TIMEOUT, MEMORY LIMIT), the latency
//!   and a copy button (the code). Open: the code, highlighted as JavaScript, in a ground well; the
//!   tool calls as compact rows that open to their arguments and result; the console output
//!   (muted mono, folded when long); and the result the model saw, which is exactly what the tool
//!   message held.
//! - The durable runtime's tool message is `{"status", "executionId", "result", "logs", "error"}`.
//!   Its card has the same parts: the result the model saw is the message's `result` alone (its
//!   `error` for a failed execution), the console is the console, and a closed row "Tool message
//!   as sent" holds the exact text with its copy button, since that text is what a dataset holds.
//!   An execution that only looks tools up (`codemode.search`, `codemode.describe`) makes no tool
//!   call: its header says "search" or "describe" where another says "3 tool calls".
//! - [`compact_code_runs`]: the same in a preference card, folded to "2 code runs · 5 tool calls".

use std::rc::Rc;

use nsh_base::{TextViewClasses, text_view, theme};
use nsh_core::geometry::relative;
use nsh_core::prelude::*;

use super::button::{Size, Variant, button};
use super::icon::{self, icon};
use super::material::{dialog_muted, dialog_well};
use super::model_text::{TextMode, text_mode};
use super::tooltip::copy_button;
use super::trace::{
    CallBlock, RESULT_CHARS, RESULT_LINES, arguments_well, clamp_lines, data_tag, result_block, result_block_with_title, result_text, show_all_label, shown_well,
    titled_well,
};
use crate::api::types::{CodeExecution, CodeFormat, CodeStatus, InnerToolCall, TraceTool};
use crate::format::{count, duration, int};
use crate::theme::fonts::ROBOTO_MONO;
use crate::theme::text::{body, meta, mono};
use crate::theme::{muted_ink, radius, token};

/// Console output of more lines or characters than this opens folded.
const LOG_LINES: usize = 6;
const LOG_CHARS: usize = 800;

// ------------------------------------------------------------------ pure

/// The status tag's words for an execution that did not return, `None` for one that did.
pub fn status_tag(status: CodeStatus) -> Option<&'static str> {
    match status {
        CodeStatus::Ok => None,
        CodeStatus::Error => Some("ERROR"),
        CodeStatus::SyntaxError => Some("SYNTAX ERROR"),
        CodeStatus::Timeout => Some("TIMEOUT"),
        CodeStatus::MemoryLimit => Some("MEMORY LIMIT"),
    }
}

/// How an execution ended, in a sentence's words (for a label).
pub fn status_word(status: CodeStatus) -> &'static str {
    match status {
        CodeStatus::Ok => "returned",
        CodeStatus::Error => "threw an error",
        CodeStatus::SyntaxError => "has a syntax error",
        CodeStatus::Timeout => "timed out",
        CodeStatus::MemoryLimit => "ran out of memory",
    }
}

/// A method the code called, how many times, and how many of those calls threw.
#[derive(Debug, Clone, PartialEq)]
pub struct MethodCalls {
    pub method: String,
    pub calls: usize,
    pub errors: usize,
}

/// The calls of `calls` grouped by method, in the order each method was first called.
pub fn group_inner_calls(calls: &[InnerToolCall]) -> Vec<MethodCalls> {
    let mut groups: Vec<MethodCalls> = Vec::new();
    for c in calls {
        let error = usize::from(c.is_error);
        match groups.iter_mut().find(|g| g.method == c.method) {
            Some(g) => {
                g.calls += 1;
                g.errors += error;
            }
            None => groups.push(MethodCalls { method: c.method.clone(), calls: 1, errors: error }),
        }
    }
    groups
}

/// "lookup.search ×3, lookup.fetch": each method once with its count (when more than one), at most
/// `max` of them, then "+N".
pub fn method_names(calls: &[InnerToolCall], max: usize) -> String {
    let groups = group_inner_calls(calls);
    let more = groups.len().saturating_sub(max);
    let mut shown = groups
        .iter()
        .take(max)
        .map(|g| if g.calls > 1 { format!("{} ×{}", g.method, int(g.calls as i64)) } else { g.method.clone() })
        .collect::<Vec<_>>()
        .join(", ");
    if more > 0 {
        shown.push_str(&format!(" +{}", int(more as i64)));
    }
    shown
}

/// A call of the code tool that ran: the model's call, the tool message and what happened inside.
#[derive(Debug, Clone, PartialEq)]
pub struct CodeRun {
    pub block: CallBlock,
    pub execution: CodeExecution,
}

/// The code of `block`, when it is a call of the code tool that ran code.
pub fn execution_of(block: &CallBlock) -> Option<&CodeExecution> {
    block.result.as_ref().and_then(|r| r.code.as_ref())
}

/// The code as the model wrote it: the `code` string of the call's arguments (what the dataset
/// export holds), or the normalized code of the execution when the arguments are not
/// `{"code": string}`.
pub fn written_code(block: &CallBlock) -> String {
    let parsed = serde_json::from_str::<serde_json::Value>(&block.call.arguments)
        .ok()
        .and_then(|v| v.get("code").and_then(|c| c.as_str()).map(str::to_owned));
    parsed.or_else(|| execution_of(block).map(|e| e.code.clone())).unwrap_or_default()
}

/// The calls of `blocks` that ran code, in order.
pub fn code_runs(blocks: &[CallBlock]) -> Vec<CodeRun> {
    blocks.iter().filter_map(|b| execution_of(b).map(|e| CodeRun { block: b.clone(), execution: e.clone() })).collect()
}

/// What a sample's code runs add up to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counts {
    /// Executions of the code tool.
    pub runs: usize,
    /// Tool calls the code made.
    pub calls: usize,
    /// Executions that did not return.
    pub failed_runs: usize,
    /// Tool calls that threw.
    pub failed_calls: usize,
    /// Calls of other tools (the model named one that is not the code tool).
    pub other: usize,
}

/// The counts of `blocks`.
pub fn counts(blocks: &[CallBlock]) -> Counts {
    let mut c = Counts::default();
    for b in blocks {
        match execution_of(b) {
            Some(e) => {
                c.runs += 1;
                c.calls += e.calls.len();
                c.failed_runs += usize::from(e.status != CodeStatus::Ok);
                c.failed_calls += e.calls.iter().filter(|x| x.is_error).count();
            }
            None => c.other += 1,
        }
    }
    c
}

/// "2 code runs · 5 tool calls" (a call of another tool adds "· 1 other call").
pub fn fold_summary(c: &Counts) -> String {
    let mut s = format!("{} · {}", count(c.runs as i64, "code run", "code runs"), count(c.calls as i64, "tool call", "tool calls"));
    if c.other > 0 {
        s.push_str(&format!(" · {}", count(c.other as i64, "other call", "other calls")));
    }
    s
}

/// The count in a code card's header: "3 tool calls", "no tool calls".
pub fn calls_words(e: &CodeExecution) -> String {
    match e.calls.len() {
        0 => "no tool calls".to_owned(),
        n => count(n as i64, "tool call", "tool calls"),
    }
}

// ------------------------------------------------------------------ the durable runtime's format

/// A code mode setup's name, as New run offers it and a run's chip says it: the words Cloudflare's
/// docs use for `createCodeTool` and for `createCodemodeRuntime`.
pub const fn setup_name(format: CodeFormat) -> &'static str {
    match format {
        CodeFormat::CodeTool => "Code tool",
        CodeFormat::Runtime => "Durable runtime",
        CodeFormat::Repl => "REPL",
    }
}

/// A tool message of the durable runtime (`createCodemodeRuntime(...).tool()`), taken apart:
/// `{"status": "completed", "executionId": ..., "result": ..., "logs": [...]}` or
/// `{"status": "error", "executionId": ..., "error": ...}`.
#[derive(Debug, Clone, PartialEq)]
pub struct RuntimeMessage {
    /// "completed" or "error".
    pub status: String,
    pub execution_id: String,
    /// The value the code returned, as the model saw it (after any truncation). `None` when the
    /// message has none: the code returned undefined, or failed.
    pub result: Option<serde_json::Value>,
    /// The console output as the model saw it; empty when the message has none.
    pub logs: Vec<String>,
    /// Why the execution failed, as the model saw it (the console output follows in the same text).
    pub error: Option<String>,
}

/// `content` as the durable runtime's tool message, or `None` for anything else: the code tool's
/// `{"result", "logs"}` (whatever the code returned sits under `result` there, never at the top),
/// its error text, or the AI SDK's own errors.
pub fn runtime_message(content: &str) -> Option<RuntimeMessage> {
    let value: serde_json::Value = serde_json::from_str(content).ok()?;
    let message = value.as_object()?;
    let logs = message
        .get("logs")
        .and_then(|l| l.as_array())
        .map(|l| l.iter().map(|line| line.as_str().map(str::to_owned).unwrap_or_else(|| line.to_string())).collect())
        .unwrap_or_default();
    Some(RuntimeMessage {
        status: message.get("status")?.as_str()?.to_owned(),
        execution_id: message.get("executionId")?.as_str()?.to_owned(),
        result: message.get("result").cloned(),
        logs,
        error: message.get("error").and_then(|e| e.as_str()).map(str::to_owned),
    })
}

/// The runtime's own functions `code` calls (`codemode.search`, `codemode.describe`,
/// `codemode.step`, `codemode.run`), each once, in the order they first appear. They are not tool
/// calls, so an execution's calls do not list them; the code's text is where they show.
pub fn runtime_lookups(code: &str) -> Vec<&'static str> {
    let mut found: Vec<(usize, &'static str)> =
        ["search", "describe", "step", "run"].into_iter().filter_map(|name| code.find(&format!("codemode.{name}(")).map(|at| (at, name))).collect();
    found.sort();
    found.into_iter().map(|(_, name)| name).collect()
}

/// The count in the header of a runtime execution's card. One that made no tool call says what
/// it did instead ("search", "search, describe"), so a lookup does not read as a run that did
/// nothing; any other says what [`calls_words`] says.
pub fn runtime_calls_words(e: &CodeExecution) -> String {
    let own = if e.calls.is_empty() { runtime_lookups(&e.code) } else { Vec::new() };
    if own.is_empty() { calls_words(e) } else { own.join(", ") }
}

/// The header's count for an execution whose tool message is `content`, in either format.
pub fn header_words(e: &CodeExecution, content: &str) -> String {
    if runtime_message(content).is_some() { runtime_calls_words(e) } else { calls_words(e) }
}

/// `value` laid out for reading: as pretty-printed JSON (two spaces), except that a string holding
/// line breaks is written on lines of its own, as it is, between its quotes. The declarations
/// `codemode.describe` returns are such a string. The text is no longer JSON; Raw shows the JSON.
pub fn readable_json(value: &serde_json::Value) -> String {
    fn write(value: &serde_json::Value, indent: usize, out: &mut String) {
        let pad = |n: usize| " ".repeat(n);
        match value {
            serde_json::Value::String(s) if s.contains('\n') => {
                out.push('"');
                out.push_str(&s.replace('\n', &format!("\n{}", pad(indent))));
                out.push('"');
            }
            serde_json::Value::Array(items) if !items.is_empty() => {
                out.push_str("[\n");
                for (i, item) in items.iter().enumerate() {
                    out.push_str(&pad(indent + 2));
                    write(item, indent + 2, out);
                    out.push_str(if i + 1 < items.len() { ",\n" } else { "\n" });
                }
                out.push_str(&pad(indent));
                out.push(']');
            }
            serde_json::Value::Object(fields) if !fields.is_empty() => {
                out.push_str("{\n");
                for (i, (key, item)) in fields.iter().enumerate() {
                    out.push_str(&pad(indent + 2));
                    out.push_str(&serde_json::Value::String(key.clone()).to_string());
                    out.push_str(": ");
                    write(item, indent + 2, out);
                    out.push_str(if i + 1 < fields.len() { ",\n" } else { "\n" });
                }
                out.push_str(&pad(indent));
                out.push('}');
            }
            other => out.push_str(&other.to_string()),
        }
    }
    let mut out = String::new();
    write(value, 0, &mut out);
    out
}

/// What stands in the result's place when a runtime message has none.
const NOTHING_RETURNED: &str = "(nothing returned)";

/// What the model saw of an execution, for the few lines a folded card has: the error or the
/// result of a runtime message alone (its status and execution id say nothing there), any other
/// message as it is.
pub fn seen_text(content: &str) -> String {
    match runtime_message(content) {
        Some(m) => m.error.or_else(|| m.result.map(|v| v.to_string())).unwrap_or_else(|| NOTHING_RETURNED.to_owned()),
        None => content.to_owned(),
    }
}

/// A fence for `code` in Markdown: three backticks, or one more than the longest run in the code.
pub fn fence_for(code: &str) -> String {
    let mut longest = 0;
    let mut run = 0;
    for ch in code.chars() {
        if ch == '`' {
            run += 1;
            longest = longest.max(run);
        } else {
            run = 0;
        }
    }
    "`".repeat(longest.max(2) + 1)
}

/// `code` as a fenced JavaScript block.
pub fn js_markdown(code: &str) -> String {
    let fence = fence_for(code);
    format!("{fence}js\n{}\n{fence}", code.trim_end_matches('\n'))
}

/// The inner call as the tool result it is shown as (the result well and its tags are the same).
pub fn inner_as_result(c: &InnerToolCall) -> TraceTool {
    TraceTool {
        tool_call_id: String::new(),
        name: c.method.clone(),
        server: c.server.clone(),
        content: c.result.clone(),
        is_error: c.is_error,
        truncated: c.truncated,
        latency_ms: c.latency_ms,
        code: None,
    }
}

/// An inner call's arguments as JSON text (compact; the well pretty-prints it); empty when none.
fn arguments_json(c: &InnerToolCall) -> String {
    if c.arguments.is_null() { String::new() } else { serde_json::to_string(&c.arguments).unwrap_or_default() }
}

/// `method(key: value, …)` for a preference card's row.
pub fn inner_call_line(c: &InnerToolCall) -> String {
    let args = match &c.arguments {
        serde_json::Value::Object(o) => o.iter().map(|(k, v)| format!("{k}: {}", short(v))).collect::<Vec<_>>().join(", "),
        serde_json::Value::Null => String::new(),
        other => short(other),
    };
    format!("{}({args})", c.method)
}

fn short(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) if s.chars().count() > 40 => format!("\"{}…\"", s.chars().take(40).collect::<String>()),
        serde_json::Value::Array(a) => format!("[{}]", count(a.len() as i64, "item", "items")),
        serde_json::Value::Object(_) => "{…}".to_owned(),
        other => other.to_string(),
    }
}

// ------------------------------------------------------------------ pieces

/// JavaScript, highlighted by the text view (its own palette) in a ground well. The block's own
/// fill, border and padding are taken off by classes (the well around it has them): classes reach
/// a text view wherever it is made, parts given as a context do not reach one in a sheet. Long
/// lines scroll sideways, as the text view's code blocks do.
fn code_well(code: String) -> impl IntoElement {
    let markdown = js_markdown(&code);
    let view_el = dynamic(move || {
        let classes = TextViewClasses {
            root: Some("text-[12px] leading-[19.5px] text-foreground".into()),
            code_block: Some("border-0 bg-transparent rounded-none".into()),
            code_block_code: Some("p-0 font-mono text-[12px] leading-[19.5px]".into()),
            ..TextViewClasses::default()
        };
        let markdown = markdown.clone();
        text_view().classes(classes).markdown(move || Some(SharedString::from(markdown.clone()))).selectable(true)
    });
    view().rounded(px(radius::SM)).bg(dialog_well).px(px(12.0)).py(px(10.0)).child(view_el)
}

/// The code, its start with "Show all N lines" when it is long.
fn code_block(code: String) -> impl IntoElement {
    let full = signal(false);
    dynamic(move || match clamp_lines(&code, RESULT_LINES, RESULT_CHARS).filter(|_| !full.get()) {
        None => code_well(code.clone()).into_element(),
        Some(start) => view()
            .gap(px(4.0))
            .child(code_well(start))
            .child(
                view().flex_row().child(
                    button(show_all_label(&code)).variant(Variant::Ghost).size(Size::Sm).on_press(move || full.set(true)),
                ),
            )
            .into_element(),
    })
}

/// A row that folds: a chevron and `title`, `open` to show `content`.
fn fold_row(open: Signal<bool>, label: String, title: impl IntoElement) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .min_h(px(28.0))
        .mx(px(-4.0))
        .px(px(4.0))
        .rounded(px(radius::XS))
        .role(AccessibilityRole::Button)
        .label(label)
        .accessibility_state(move || AccessibilityState { expanded: Some(open.get()), ..AccessibilityState::default() })
        .focusable(true)
        .focus_visible(|s| s.ring(px(2.0)).ring_color(token("ring")))
        .cursor(Cursor::Pointer)
        .on_press(move || open.update(|o| *o = !*o))
        .child(icon(icon::CHEVRON_RIGHT, 16.0, move || theme().muted_foreground).rotate(move || if open.get() { 90.0_f32.to_radians() } else { 0.0 }))
        .child(title)
}

/// One tool call the code made: a compact row (method, server, tags, latency) that opens to its
/// arguments and its result.
fn inner_call_row(c: InnerToolCall) -> impl IntoElement {
    let open = signal(false);
    let known = !c.server.is_empty();
    let title = view()
        .flex_1()
        .min_w(px(0.0))
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .child(mono(text(c.method.clone())).font_weight(FontWeight::MEDIUM).text_size(px(12.0)).number_of_lines(1).flex_shrink(1.0))
        .child(if known {
            body(text(c.server.clone())).text_color(muted_ink).number_of_lines(1).flex_shrink(1.0).into_element()
        } else {
            meta(text("no such method")).text_color(token("negative-ink")).number_of_lines(1).into_element()
        })
        .child(c.is_error.then(|| data_tag("ERROR", "negative-tint", "negative-ink")))
        .child(c.truncated.then(|| data_tag("TRUNCATED", "coral-tint", "coral-ink")))
        .child(view().flex_1())
        .child(mono(text(duration(Some(c.latency_ms as f64)))).text_color(muted_ink).flex_none());
    let args = arguments_json(&c);
    let result = inner_as_result(&c);
    view()
        .role(AccessibilityRole::Group)
        .label(format!("Tool call {}", c.method))
        .child(fold_row(open, format!("Tool call {}", c.method), title))
        .child(when(move || open.get(), move || {
            view().pl(px(22.0)).pt(px(2.0)).pb(px(6.0)).gap(px(6.0)).child(arguments_well(args.clone())).child(result_block(result.clone()))
        }))
}

/// The console output: "Console · 3 lines" folded or open, in muted mono. `note` is a line under
/// it (the model saw a shortened copy).
fn console(logs: Vec<String>, note: Option<&'static str>) -> impl IntoElement {
    let joined = logs.join("\n");
    let long = logs.len() > LOG_LINES || joined.chars().count() > LOG_CHARS;
    let open = signal(!long);
    let title = view()
        .flex_row()
        .items_baseline()
        .gap(px(8.0))
        .child(body(text("Console")).font_weight(FontWeight::SEMIBOLD))
        .child(meta(text(count(logs.len() as i64, "line", "lines"))).tabular_nums());
    let copy = joined.clone();
    view()
        .gap(px(2.0))
        .child(
            view()
                .flex_row()
                .items_center()
                .pr(px(2.0))
                .child(view().flex_1().min_w(px(0.0)).child(fold_row(open, "Console output".to_owned(), title)))
                .child(copy_button(copy, "Copy console output")),
        )
        .child(when(move || open.get(), move || {
            let shown = clamp_lines(&joined, RESULT_LINES, RESULT_CHARS).unwrap_or_else(|| joined.clone());
            view()
                .gap(px(4.0))
                .child(
                    view().rounded(px(radius::SM)).bg(dialog_well).px(px(12.0)).py(px(10.0)).child(
                        mono(text(shown)).line_height(px(19.5)).selectable(true).text_color(muted_ink),
                    ),
                )
                .child(note.map(|n| meta(text(n)).px(px(8.0))))
        }))
}

/// The tool calls of one execution, under a "Tool calls 3" line.
fn inner_calls(calls: Vec<InnerToolCall>) -> impl IntoElement {
    let n = calls.len();
    let failed = calls.iter().filter(|c| c.is_error).count();
    let rows: Vec<AnyElement> = calls.into_iter().map(|c| inner_call_row(c).into_element()).collect();
    view()
        .gap(px(2.0))
        .child(
            view()
                .flex_row()
                .items_baseline()
                .gap(px(8.0))
                .min_h(px(28.0))
                .pl(px(8.0))
                .child(body(text("Tool calls")).font_weight(FontWeight::SEMIBOLD))
                .child(meta(text(if failed > 0 { format!("{} · {} failed", int(n as i64), int(failed as i64)) } else { int(n as i64) })).tabular_nums()),
        )
        .children(rows)
}

/// "Ran as normalized code", closed: what actually ran when it differs from what the model wrote.
fn ran_as(code: String) -> impl IntoElement {
    let open = signal(false);
    let title = view()
        .flex_row()
        .flex_wrap()
        .items_baseline()
        .gap_x(px(8.0))
        .min_w(px(0.0))
        .flex_1()
        .child(body(text("Ran as normalized code")).text_color(muted_ink))
        // On a phone the hint wraps under the words in the row's own width.
        .child(meta(text("Fences removed and wrapped in an async arrow function before running.")).w(px(if super::page::is_phone() { 300.0 } else { 520.0 })).max_w(relative(1.0)));
    view().gap(px(4.0)).child(fold_row(open, "Ran as normalized code".to_owned(), title)).child(when(move || open.get(), move || code_block(code.clone())))
}

/// One execution in the sample viewer: a card, open while `open` holds.
pub fn code_card(block: CallBlock, open_at_first: bool) -> impl IntoElement {
    let open = signal(open_at_first);
    let CallBlock { call, result } = block;
    let result = result.expect("a code run has its result");
    let execution = result.code.clone().expect("a code run has its execution");
    let written = written_code(&CallBlock { call: call.clone(), result: Some(result.clone()) });
    let normalized = (written != execution.code).then(|| execution.code.clone());
    let tag = status_tag(execution.status);
    // The durable runtime's message has parts of its own; the code tool's is shown as it is.
    let runtime = runtime_message(&result.content);
    let words = if runtime.is_some() { runtime_calls_words(&execution) } else { calls_words(&execution) };
    let label = format!("Code run {}: {}", call.name, status_word(execution.status));
    let trigger = view()
        .flex_1()
        .min_w(px(0.0))
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .mx(px(-4.0))
        .px(px(4.0))
        .min_h(px(28.0))
        .rounded(px(radius::XS))
        .role(AccessibilityRole::Button)
        .label(label.clone())
        .accessibility_state(move || AccessibilityState { expanded: Some(open.get()), ..AccessibilityState::default() })
        .focusable(true)
        .focus_visible(|s| s.ring(px(2.0)).ring_color(token("ring")))
        .cursor(Cursor::Pointer)
        .on_press(move || open.update(|o| *o = !*o))
        .child(icon(icon::CHEVRON_RIGHT, 16.0, move || theme().muted_foreground).rotate(move || if open.get() { 90.0_f32.to_radians() } else { 0.0 }))
        .child(mono(text(call.name.clone())).font_weight(FontWeight::MEDIUM).text_size(px(13.0)).number_of_lines(1).flex_shrink(1.0))
        .child(body(text(words)).text_color(muted_ink).number_of_lines(1).flex_shrink(1.0))
        .child(tag.map(|t| data_tag(t, "negative-tint", "negative-ink")))
        .child(view().flex_1())
        .child(mono(text(duration(Some(execution.latency_ms as f64)))).text_color(muted_ink).flex_none());
    let header = view()
        .min_h(px(32.0))
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .pl(px(8.0))
        .pr(px(2.0))
        .child(trigger)
        .child(copy_button(written.clone(), "Copy code"));
    let body_el = when(move || open.get(), move || {
        let e = execution.clone();
        let r = result.clone();
        // The console is the execution's whole output. The runtime sends the model a copy of at
        // most 6,000 tokens: when that copy is shorter, the card says where the copy is.
        let shortened = runtime.as_ref().is_some_and(|m| m.error.is_none() && m.logs != e.logs);
        let note = shortened.then_some("The model saw a shortened copy. The tool message below has it.");
        view()
            .gap(px(8.0))
            .pt(px(4.0))
            .child(code_block(written.clone()))
            .child(normalized.clone().map(ran_as))
            .child((!e.calls.is_empty()).then(|| inner_calls(e.calls.clone())))
            .child((!e.logs.is_empty()).then(|| console(e.logs.clone(), note)))
            .child(match runtime.clone() {
                Some(message) => runtime_result(r, message).into_element(),
                None => model_result(r).into_element(),
            })
    });
    view()
        .rounded(px(radius::XL))
        .bg(dialog_muted)
        .p(px(8.0))
        .role(AccessibilityRole::Group)
        .label(label)
        .child(header)
        .child(body_el)
}

/// What the model saw: the tool message's content, as the other tool results show theirs.
fn model_result(r: TraceTool) -> impl IntoElement {
    let words = if r.is_error { "Error the model saw" } else { "Result the model saw" };
    result_block_with_title(r, words)
}

/// What the model saw of a runtime execution, in the code tool card's parts: the message's
/// `result` under "Result the model saw" (laid out for reading in Rendered, as JSON in Raw), or
/// its `error` under "Error the model saw" in the negative tint; then the whole message as it was
/// sent, closed.
fn runtime_result(r: TraceTool, message: RuntimeMessage) -> impl IntoElement {
    let part: AnyElement = match (message.error, message.result) {
        (Some(error), _) => {
            let shown = error.clone();
            titled_well("Error the model saw", true, r.truncated, error, shown_well(Rc::new(move || shown.clone()), true)).into_element()
        }
        (None, Some(value)) => {
            let copy = value.to_string();
            let shown = Rc::new(move || if text_mode() == TextMode::Rendered { readable_json(&value) } else { value.to_string() });
            titled_well("Result the model saw", false, r.truncated, copy, shown_well(shown, false)).into_element()
        }
        // The code returned undefined: the message has a status and an id, and nothing else to copy.
        (None, None) => {
            titled_well("Result the model saw", false, r.truncated, r.content.clone(), shown_well(Rc::new(|| NOTHING_RETURNED.to_owned()), false))
                .into_element()
        }
    };
    view().gap(px(8.0)).child(part).child(as_sent(r.content))
}

/// "Tool message as sent", closed: the exact text the model received (and a dataset holds), with
/// the runtime's status and execution id. Never laid out again: Rendered and Raw show the same
/// text. Its copy button is in the row, so the text can be copied without opening it.
fn as_sent(content: String) -> impl IntoElement {
    let open = signal(false);
    let title = view()
        .flex_row()
        .flex_wrap()
        .items_baseline()
        .gap_x(px(8.0))
        .min_w(px(0.0))
        .flex_1()
        .child(body(text("Tool message as sent")).text_color(muted_ink))
        // On a phone the hint wraps under the words in the row's own width.
        .child(meta(text("The exact text the model received, with the runtime’s status and execution id.")).w(px(if super::page::is_phone() { 260.0 } else { 480.0 })).max_w(relative(1.0)));
    let copy = content.clone();
    view()
        .gap(px(4.0))
        .child(
            view()
                .flex_row()
                .items_center()
                .pr(px(2.0))
                .child(view().flex_1().min_w(px(0.0)).child(fold_row(open, "Tool message as sent".to_owned(), title)))
                .child(copy_button(copy, "Copy tool message")),
        )
        .child(when(move || open.get(), move || {
            let content = content.clone();
            shown_well(Rc::new(move || content.clone()), false)
        }))
}

// ------------------------------------------------------------------ preference card

/// A preference card's code runs, folded to one line in a ground well ("2 code runs · 5 tool
/// calls"); open, each run's code and its tool calls with the result's first lines.
pub fn compact_code_runs(blocks: Vec<CallBlock>, muted: Rc<dyn Fn() -> bool>) -> impl IntoElement {
    let open = signal(false);
    let c = counts(&blocks);
    let summary = fold_summary(&c);
    let failed = c.failed_runs + c.failed_calls;
    let trigger = view()
        .min_h(px(36.0))
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .px(px(12.0))
        .rounded(px(radius::SM))
        .role(AccessibilityRole::Button)
        .label(summary.clone())
        .accessibility_state(move || AccessibilityState { expanded: Some(open.get()), ..AccessibilityState::default() })
        .focusable(true)
        .focus_visible(|s| s.ring(px(2.0)).ring_color(token("ring")))
        .cursor(Cursor::Pointer)
        .on_press(move || open.update(|o| *o = !*o))
        .child(icon(icon::CHEVRON_RIGHT, 16.0, muted_ink).rotate(move || if open.get() { 90.0_f32.to_radians() } else { 0.0 }))
        .child(body(text(summary)).text_color(muted_ink).number_of_lines(1).flex_shrink(1.0).min_w(px(0.0)))
        .child((failed > 0).then(|| data_tag(if failed == 1 { "1 ERROR" } else { "ERRORS" }, "negative-tint", "negative-ink")));
    view().rounded(px(radius::SM)).bg(move || theme().background).child(trigger).child(when(move || open.get(), move || {
        let rows: Vec<AnyElement> =
            blocks.iter().cloned().enumerate().map(|(i, b)| compact_run(b, i, muted.clone()).into_element()).collect();
        scroll().max_h(px(512.0)).border_t_1().border_color(move || theme().border).child(view().px(px(12.0)).py(px(6.0)).children(rows))
    }))
}

/// One run in a preference card: its status and latency, the code's start, a line per tool call, and
/// the start of what the model saw.
fn compact_run(b: CallBlock, index: usize, muted: Rc<dyn Fn() -> bool>) -> impl IntoElement {
    let m1 = muted.clone();
    let Some(result) = b.result.clone() else {
        return view().py(px(8.0)).child(meta(text("Not run.")).text_color(token("coral-ink"))).into_element();
    };
    let ink = move || if m1() { muted_ink() } else { theme().foreground };
    let Some(e) = result.code.clone() else {
        // A call of another tool: the name and the start of its result.
        let shown = result_text(&result.content, TextMode::Raw);
        let start = clamp_lines(&shown, 4, 400).unwrap_or(shown);
        return view().py(px(8.0)).gap(px(4.0)).child(mono(text(b.call.name.clone())).text_color(ink)).child(meta(text(start)).font_family(ROBOTO_MONO.family)).into_element();
    };
    let tag = status_tag(e.status);
    let written = written_code(&b);
    let code_start = clamp_lines(&written, 6, 500).unwrap_or(written);
    let lines: Vec<AnyElement> = e
        .calls
        .iter()
        .map(|c| {
            let line = inner_call_line(c);
            let error = c.is_error;
            let m = muted.clone();
            view()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(
                    mono(text(line))
                        .number_of_lines(2)
                        .flex_1()
                        .min_w(px(0.0))
                        .text_color(move || if error { token("negative-ink")() } else if m() { muted_ink() } else { theme().foreground }),
                )
                .child((!c.server.is_empty()).then(|| meta(text(c.server.clone())).number_of_lines(1).flex_none()))
                .child(meta(text(duration(Some(c.latency_ms as f64)))).font_family(ROBOTO_MONO.family).flex_none())
                .into_element()
        })
        .collect();
    let seen = seen_text(&result.content);
    let seen_start = clamp_lines(&seen, 4, 400).unwrap_or(seen);
    let error = result.is_error;
    let words = header_words(&e, &result.content);
    view()
        .py(px(8.0))
        .gap(px(6.0))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(meta(text(format!("Run {} · {words}", int(index as i64 + 1)))).number_of_lines(1).flex_shrink(1.0).min_w(px(0.0)))
                .child(tag.map(|t| data_tag(t, "negative-tint", "negative-ink")))
                .child(view().flex_1())
                .child(meta(text(duration(Some(e.latency_ms as f64)))).font_family(ROBOTO_MONO.family).flex_none()),
        )
        .child(mono(text(code_start)).text_size(px(12.0)).line_height(px(18.0)).text_color(ink))
        .child((!lines.is_empty()).then(|| view().gap(px(2.0)).pl(px(12.0)).children(lines)))
        .child(
            meta(text(seen_start))
                .font_family(ROBOTO_MONO.family)
                .number_of_lines(4)
                .text_color(move || if error { token("negative-ink")() } else { muted_ink() }),
        )
        .child((index > 0).then(|| view().absolute().top(px(0.0)).left(px(0.0)).right(px(0.0)).h(px(1.0)).bg(move || theme().border)))
        .into_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::types::{ToolCall, TraceTool};
    use serde_json::json;

    fn inner(method: &str, error: bool) -> InnerToolCall {
        InnerToolCall {
            kind: Default::default(),
            method: method.into(),
            server: "lookup".into(),
            tool: method.split('.').next_back().unwrap_or("").into(),
            arguments: json!({"q": "x", "limit": 3}),
            result: "ok".into(),
            is_error: error,
            truncated: false,
            latency_ms: 40,
            shell: None,
        }
    }

    fn execution(status: CodeStatus, calls: Vec<InnerToolCall>) -> CodeExecution {
        CodeExecution { code: "async () => 1".into(), status, calls, logs: vec![], result: Some("1".into()), error: None, latency_ms: 120, stdout: None, stderr: None }
    }

    fn block(id: &str, exec: Option<CodeExecution>) -> CallBlock {
        CallBlock {
            call: ToolCall { id: id.into(), name: "codemode".into(), arguments: "{\"code\":\"async () => 1\"}".into() },
            result: Some(TraceTool {
                tool_call_id: id.into(),
                name: "codemode".into(),
                server: String::new(),
                content: "{\"result\":1,\"logs\":[]}".into(),
                is_error: false,
                truncated: false,
                latency_ms: 120,
                code: exec,
            }),
        }
    }

    #[test]
    fn the_written_code_is_the_models_text_not_the_normalized_code() {
        let mut b = block("a", Some(execution(CodeStatus::Ok, vec![])));
        // Fenced, no arrow function: what the model wrote differs from what ran.
        b.call.arguments = serde_json::json!({"code": "```js\nreturn 1;\n```"}).to_string();
        assert_eq!(written_code(&b), "```js\nreturn 1;\n```");
        assert_ne!(written_code(&b), execution_of(&b).unwrap().code);
        // Already an arrow function, as it ran: the same text.
        b.call.arguments = serde_json::json!({"code": "async () => 1"}).to_string();
        assert_eq!(written_code(&b), execution_of(&b).unwrap().code);
        // Arguments that are not {"code": string} fall back to the execution's code.
        for bad in ["{oops", "{\"code\": 3}", "{}", ""] {
            b.call.arguments = bad.into();
            assert_eq!(written_code(&b), "async () => 1", "{bad}");
        }
    }

    #[test]
    fn statuses_have_their_tags_and_words() {
        assert_eq!(status_tag(CodeStatus::Ok), None);
        assert_eq!(status_tag(CodeStatus::Error), Some("ERROR"));
        assert_eq!(status_tag(CodeStatus::SyntaxError), Some("SYNTAX ERROR"));
        assert_eq!(status_tag(CodeStatus::Timeout), Some("TIMEOUT"));
        assert_eq!(status_tag(CodeStatus::MemoryLimit), Some("MEMORY LIMIT"));
        assert_eq!(status_word(CodeStatus::Ok), "returned");
        assert_eq!(status_word(CodeStatus::SyntaxError), "has a syntax error");
    }

    #[test]
    fn inner_calls_group_by_method_in_first_call_order() {
        let calls = [inner("lookup.search", false), inner("lookup.fetch", true), inner("lookup.search", true), inner("lookup.search", false)];
        assert_eq!(
            group_inner_calls(&calls),
            vec![
                MethodCalls { method: "lookup.search".into(), calls: 3, errors: 1 },
                MethodCalls { method: "lookup.fetch".into(), calls: 1, errors: 1 },
            ]
        );
        assert_eq!(method_names(&calls, 3), "lookup.search ×3, lookup.fetch");
        assert_eq!(method_names(&calls, 1), "lookup.search ×3 +1");
        assert_eq!(method_names(&[], 3), "");
    }

    #[test]
    fn a_traces_code_runs_add_up() {
        let blocks = vec![
            block("a", Some(execution(CodeStatus::Ok, vec![inner("lookup.search", false), inner("lookup.fetch", false)]))),
            block("b", Some(execution(CodeStatus::Error, vec![inner("lookup.search", true), inner("lookup.search", false), inner("lookup.fetch", false)]))),
            block("c", None),
        ];
        assert_eq!(code_runs(&blocks).len(), 2);
        let c = counts(&blocks);
        assert_eq!(c, Counts { runs: 2, calls: 5, failed_runs: 1, failed_calls: 1, other: 1 });
        assert_eq!(fold_summary(&c), "2 code runs · 5 tool calls · 1 other call");
        let one = counts(&blocks[..1]);
        assert_eq!(fold_summary(&one), "1 code run · 2 tool calls");
        assert_eq!(fold_summary(&counts(&[block("d", Some(execution(CodeStatus::SyntaxError, vec![])))])), "1 code run · 0 tool calls");
        assert_eq!(calls_words(&execution(CodeStatus::Ok, vec![])), "no tool calls");
        assert_eq!(calls_words(&execution(CodeStatus::Ok, vec![inner("a.b", false)])), "1 tool call");
    }

    #[test]
    fn code_is_fenced_so_its_own_backticks_cannot_end_the_block() {
        assert_eq!(fence_for("async () => 1"), "```");
        assert_eq!(fence_for("`a` + ```b```"), "````");
        let md = js_markdown("const s = `x`;\n");
        assert_eq!(md, "```js\nconst s = `x`;\n```");
    }

    #[test]
    fn an_inner_call_reads_as_a_result_and_a_line() {
        let c = inner("lookup.search", true);
        let r = inner_as_result(&c);
        assert_eq!((r.name.as_str(), r.server.as_str(), r.content.as_str(), r.is_error, r.latency_ms), ("lookup.search", "lookup", "ok", true, 40));
        assert_eq!(inner_call_line(&c), "lookup.search(q: \"x\", limit: 3)");
        let mut none = c.clone();
        none.arguments = serde_json::Value::Null;
        assert_eq!(inner_call_line(&none), "lookup.search()");
        assert_eq!(arguments_json(&none), "");
    }

    /// A runtime execution whose normalized code is `code` and whose tool message is `content`.
    fn runtime_block(code: &str, content: &str, calls: Vec<InnerToolCall>, status: CodeStatus) -> CallBlock {
        let mut b = block("r", Some(CodeExecution { code: code.into(), status, calls, logs: vec![], result: None, error: None, latency_ms: 30, stdout: None, stderr: None }));
        b.call.arguments = json!({"code": code}).to_string();
        let r = b.result.as_mut().unwrap();
        r.content = content.into();
        r.is_error = status != CodeStatus::Ok;
        b
    }

    const SEARCHED: &str = r#"{"status":"completed","executionId":"exec_0001795548996899_84f39cec-42a4-4e06-943f-2c8c9301a9c1","result":{"results":[{"path":"tracker.list_issues","score":526}],"total":1,"truncated":false}}"#;
    const THREW: &str = r#"{"status":"error","executionId":"exec_0001795548997121_e59210e3-f4c9-4e1e-84bf-47c399a6c715","error":"Code execution failed: boom\n\nConsole output:\nbefore"}"#;

    #[test]
    fn a_runtime_tool_message_comes_apart() {
        let m = runtime_message(SEARCHED).unwrap();
        assert_eq!((m.status.as_str(), m.execution_id.as_str()), ("completed", "exec_0001795548996899_84f39cec-42a4-4e06-943f-2c8c9301a9c1"));
        assert_eq!(m.result.as_ref().unwrap()["total"], 1);
        assert!(m.logs.is_empty() && m.error.is_none());
        let logged = runtime_message(r#"{"status":"completed","executionId":"exec_1","result":9,"logs":["sum 9","[warn] late"]}"#).unwrap();
        assert_eq!((logged.result, logged.logs), (Some(json!(9)), vec!["sum 9".to_owned(), "[warn] late".to_owned()]));
        let failed = runtime_message(THREW).unwrap();
        assert_eq!((failed.status.as_str(), failed.result), ("error", None));
        assert_eq!(failed.error.as_deref(), Some("Code execution failed: boom\n\nConsole output:\nbefore"));
        // The code returned undefined: a completed message with no result.
        let nothing = runtime_message(r#"{"status":"completed","executionId":"exec_2"}"#).unwrap();
        assert_eq!((nothing.result, nothing.error), (None, None));
        // The code tool's messages are not the runtime's, whatever the code returned.
        for other in [
            r#"{"result":9,"logs":["sum 9"]}"#,
            r#"{"result":{"status":"completed","executionId":"exec_3"}}"#,
            "Error: Code execution failed: boom",
            "AI_NoSuchToolError: Model tried to call unavailable tool 'x'. Available tools: codemode.",
            r#"{"status":"completed"}"#,
            "[1,2]",
            "",
        ] {
            assert_eq!(runtime_message(other), None, "{other}");
        }
    }

    #[test]
    fn a_lookup_says_what_it_looked_up_where_another_run_counts_its_calls() {
        assert_eq!(runtime_lookups("async () => codemode.search(\"list issues\")"), ["search"]);
        assert_eq!(runtime_lookups("async () => codemode.describe(\"tracker.list_issues\")"), ["describe"]);
        // In the order the code calls them, each once.
        let both = "async () => {\n  const m = await codemode.search(\"x\");\n  if (!m.results.length) return codemode.search(\"y\");\n  return codemode.describe(m.results[0].path);\n}";
        assert_eq!(runtime_lookups(both), ["search", "describe"]);
        assert_eq!(runtime_lookups("async () => { const d = await codemode.step(\"day\", () => 1); return codemode.run(\"saved\"); }"), ["step", "run"]);
        assert!(runtime_lookups("async () => tracker.list_issues({ limit: 3 })").is_empty());
        // The header: a lookup names itself; a run with tool calls counts them; a run with neither
        // made no tool calls.
        let words = |code: &str, calls| runtime_calls_words(&CodeExecution { code: code.into(), ..execution(CodeStatus::Ok, calls) });
        assert_eq!(words("async () => codemode.search(\"x\")", vec![]), "search");
        assert_eq!(words(both, vec![]), "search, describe");
        assert_eq!(words("async () => { await codemode.search(\"x\"); return tracker.list_issues({}); }", vec![inner("tracker.list_issues", false)]), "1 tool call");
        assert_eq!(words("async () => 1 + 1", vec![]), "no tool calls");
        // Only a runtime message makes a card a runtime's: under the code tool, `codemode.search`
        // would be a tool of the run, listed among the calls.
        let e = CodeExecution { code: "async () => codemode.search(\"x\")".into(), ..execution(CodeStatus::Ok, vec![]) };
        assert_eq!(header_words(&e, SEARCHED), "search");
        assert_eq!(header_words(&e, r#"{"result":[]}"#), "no tool calls");
    }

    #[test]
    fn a_result_reads_with_its_long_strings_on_their_own_lines() {
        // What `codemode.describe` returns: the declarations are one string with line breaks.
        let described = json!({"path": "mock.add", "description": "Add two numbers.", "types": "type AddInput = {\n    a: number;\n}\ntype AddOutput = unknown", "kind": "method"});
        assert_eq!(
            readable_json(&described),
            "{\n  \"path\": \"mock.add\",\n  \"description\": \"Add two numbers.\",\n  \"types\": \"type AddInput = {\n      a: number;\n  }\n  type AddOutput = unknown\",\n  \"kind\": \"method\"\n}"
        );
        // Without such a string it is the pretty-printed JSON, empty lists and objects included.
        for plain in [json!({"issues": [{"id": 5, "labels": []}], "total": 333, "meta": {}}), json!([1, "two", null, true]), json!(9), json!("a \"quoted\" line"), json!([])] {
            assert_eq!(readable_json(&plain), serde_json::to_string_pretty(&plain).unwrap(), "{plain}");
        }
        // A text that is the whole result keeps its quotes.
        assert_eq!(readable_json(&json!("one\ntwo")), "\"one\ntwo\"");
    }

    #[test]
    fn a_folded_card_shows_the_result_or_the_error_not_the_envelope() {
        assert_eq!(seen_text(SEARCHED), r#"{"results":[{"path":"tracker.list_issues","score":526}],"total":1,"truncated":false}"#);
        assert_eq!(seen_text(THREW), "Code execution failed: boom\n\nConsole output:\nbefore");
        assert_eq!(seen_text(r#"{"status":"completed","executionId":"exec_2"}"#), "(nothing returned)");
        // The code tool's message is already the result and the logs.
        assert_eq!(seen_text(r#"{"result":9,"logs":["sum 9"]}"#), r#"{"result":9,"logs":["sum 9"]}"#);
        assert_eq!(seen_text("Error: Code execution failed: boom"), "Error: Code execution failed: boom");
        // A search, a describe and a call count as three runs with one tool call.
        let blocks = vec![
            runtime_block("async () => codemode.search(\"list issues\")", SEARCHED, vec![], CodeStatus::Ok),
            runtime_block("async () => codemode.describe(\"tracker.list_issues\")", SEARCHED, vec![], CodeStatus::Ok),
            runtime_block("async () => tracker.list_issues({ limit: 3 })", SEARCHED, vec![inner("tracker.list_issues", false)], CodeStatus::Ok),
        ];
        assert_eq!(fold_summary(&counts(&blocks)), "3 code runs · 1 tool call");
        let words: Vec<String> = blocks.iter().map(|b| header_words(execution_of(b).unwrap(), &b.result.as_ref().unwrap().content)).collect();
        assert_eq!(words, ["search", "describe", "1 tool call"]);
    }
}
