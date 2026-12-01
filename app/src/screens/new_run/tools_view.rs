//! New run's Tools group (after Sampling): off by default.
//!
//! - With no MCP servers saved, only a link: "Add MCP servers in Tools".
//! - "Use tools" (a switch). On: each server with its switch and how many of its tools are picked;
//!   the chevron lists its tools with a checkbox each and their descriptions. A server that cannot
//!   run (blocked here, off, its last check failed, not checked) has its switch dimmed and says why;
//!   one not checked yet has Check now. Under the servers, "5 tools from 2 servers", and a line for
//!   each tool name two picked servers share: it is sent as `server__tool`.
//! - Under "Use tools", Direct tools | Code mode with one line on what code mode does. Picking
//!   servers and tools works the same in both. In code mode, Setup under it: which of Cloudflare's
//!   setups the run reproduces, as radio rows (Code tool, Durable runtime) with a line each on what
//!   the model does there. A third setup is one more row.
//! - Tool settings (a group that opens): max rounds (a stepper), the tool timeout, the most
//!   characters of a result, and Auto | Required. Code mode adds the code tool's name, its timeout,
//!   result limit (empty: the setup's own, which the placeholder says) and memory limit, and the
//!   tool's description. The code tool setup has where the code finds the tools (one namespace per
//!   server, or all under `codemode`) and a description template (Cloudflare's, or your own text
//!   that starts as it). The runtime setup has a hint per picked server, a switch for the servers'
//!   instructions, and a description that replaces the runtime's whole text: Customize… reads the
//!   text the runtime writes for the picked servers from the server and starts from it.
//! - The footnote: the endpoint must support tool calling, with a link to docs/tools.md.

use std::rc::Rc;

use nsh_base::theme;
use nsh_core::prelude::*;

use super::logic::{Field, runtime_preview};
use super::state::{Data, State};
use super::tools::{CodeSummary, clash_lines, clashes, hint_is_invalid, offered, picked_servers, settings_summary, summary, unpickable};
use crate::api::first_tool_description;
use crate::api::types::{CODE_TOOL_DESCRIPTION, CodeFormat, CodeNamespaces, McpStatus, ToolChoice, ToolMode};
use crate::data::{Load, call};
use crate::theme::text::{body, label, meta, mono};
use crate::theme::{muted_ink, token};
use crate::ui::blocks::error_block;
use crate::ui::button::{Button, Size, Variant, button, external_link, text_link};
use crate::ui::choice::{Choice, ChoiceLayout, checkbox_content, choice_rows, segmented_with_get, switch_with};
use crate::ui::code_trace::setup_name;
use crate::ui::field::{TextField, form_disclosure, form_group, form_item, form_row, text_area, text_field};
use crate::ui::icon::{self, icon};
use crate::ui::info_tip::info_tip;
use crate::ui::overlay::toast_error;
use crate::ui::page::is_phone;
use crate::ui::stepper::number_stepper;
use crate::ui::trace::code_spans;

/// The guide to tools, on GitHub.
const DOCS: &str = "https://github.com/thekozugroup/Stellarator/blob/main/docs/tools.md";

/// The group, what stands in its place, and the settings that open under it.
pub fn tools_section(state: State, data: Data, submit: &Rc<dyn Fn()>) -> impl IntoElement {
    let submit = submit.clone();
    // What decides the section's structure: whether the servers loaded, and whether there are any.
    let shape = computed(move || {
        data.servers.with(|l| match l {
            Load::Loading => 0,
            Load::Failed(_) => 1,
            Load::Loaded(v) if v.is_empty() => 2,
            Load::Loaded(_) => 3,
        })
    });
    let body_el = dynamic(move || -> AnyElement {
        match shape.get() {
            0 => view().into_element(),
            1 => {
                let message = data.servers.with_untracked(|l| l.error().unwrap_or_default().to_owned());
                view()
                    .gap(px(6.0))
                    .child(group_title())
                    .child(error_block(
                        format!("Couldn’t read the MCP servers. {message}"),
                        Some(Rc::new(move || {
                            data.servers.set(Load::Loading);
                            call(|api| async move { api.mcp_servers().await }, move |r| data.servers.set(Load::from(r)));
                        })),
                    ))
                    .into_element()
            }
            2 => view()
                .gap(px(8.0))
                .child(view().px(px(12.0)).child(text_link("Add MCP servers in Tools", None, crate::screens::tools::open)))
                .child(dropped_note(state))
                .into_element(),
            _ => group(state, data, submit.clone()).into_element(),
        }
    });
    view().element_ref(&state.element(Field::Tools)).child(body_el)
}

/// What Run again could not copy, in coral under the group.
fn dropped_note(state: State) -> impl IntoElement {
    dynamic(move || state.tools_note.get().map(|n| meta(text(n)).text_color(token("coral-ink")).px(px(12.0))))
}

fn group_title() -> impl IntoElement {
    body(text("Tools")).px(px(12.0)).font_weight(FontWeight::SEMIBOLD).text_color(muted_ink).role(AccessibilityRole::Header)
}

/// The group with servers to pick from.
fn group(state: State, data: Data, submit: Rc<dyn Fn()>) -> impl IntoElement {
    let on = computed(move || state.tools.with(|t| t.on));
    // In a row as tall as a control, so it lines up with its label.
    let use_row = form_row(
        "Use tools",
        view().h(px(32.0)).flex_row().items_center().child(switch_with(
            "",
            move || on.get(),
            move |next| {
                state.tools.update(|t| t.on = next);
                state.error(Field::Tools).set(None);
            },
            || false,
            "Use tools",
        )),
    )
    .align_end();
    // The servers' rows come and go with the servers (their ids and whether each can be picked),
    // not with the picks: the switches and boxes follow the picks in their own bindings.
    let rows_shape = computed(move || data.servers.with(|l| l.loaded().map(|v| v.iter().map(|s| (s.id, unpickable(s).is_some())).collect::<Vec<_>>()).unwrap_or_default()));
    let rows = move || -> Vec<AnyElement> {
        if !on.get() {
            return Vec::new();
        }
        let mut out: Vec<AnyElement> = vec![mode_row(state)];
        out.extend(rows_shape.get().into_iter().map(|(id, _)| server_row(state, data, id).into_element()));
        out.push(totals_row(state, data).into_element());
        out
    };
    let footnote = view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap_x(px(6.0))
        .child(meta(text("The endpoint must support tool calling.")))
        .child(external_link("About tools", DOCS));
    view()
        .gap(px(8.0))
        .child(form_group(vec![use_row.into_element()]).title("Tools").dynamic_rows(rows).footnote(footnote))
        .child(dropped_note(state))
        .child(when(move || on.get(), move || settings(state, data, submit.clone())))
}

/// A server: its switch, its name, what it offers or why it cannot run, and the chevron that lists
/// its tools.
fn server_row(state: State, data: Data, id: i64) -> impl IntoElement {
    let server = move || data.servers.with(|l| l.loaded().and_then(|v| v.iter().find(|s| s.id == id).cloned()));
    let all = move || data.server_list();
    let Some(first) = untracked(server) else { return view().into_element() };
    let blocked = unpickable(&first);
    let can_pick = blocked.is_none();
    let expanded = move || state.expanded.with(|e| e.contains(&id));
    let picked = move || state.tools.with(|t| t.pick(id).is_some());
    let name = first.name.clone();
    let switch = switch_with(
        "",
        picked,
        move |next| {
            if let Some(s) = untracked(server) {
                let order = untracked(all);
                state.tools.update(|t| t.set_server(&s, next, &order));
                state.error(Field::Tools).set(None);
            }
        },
        move || !can_pick,
        format!("Use {name}"),
    );
    // "4 of 12 tools", or why it cannot run.
    let detail = dynamic(move || -> AnyElement {
        let Some(s) = server() else { return view().into_element() };
        if let Some(why) = unpickable(&s) {
            let negative = s.status == McpStatus::Error;
            return meta(text(why))
                .text_color(move || if negative { token("negative-ink")() } else { muted_ink() })
                .number_of_lines(2)
                .into_element();
        }
        let n = state.tools.with(|t| t.pick(id).map(|p| offered(p, &s).len()));
        let total = s.tools.len();
        let words = match n {
            Some(_) if total == 1 => "1 tool".to_owned(),
            Some(k) if k == total => format!("All {total} tools"),
            Some(k) => format!("{k} of {total} tools"),
            None => if total == 1 { "1 tool".to_owned() } else { format!("{total} tools") },
        };
        meta(text(words)).tabular_nums().into_element()
    });
    let unchecked = first.status == McpStatus::Unchecked && first.tools.is_empty() && first.blocked.is_none() && first.enabled;
    let check = unchecked.then(|| {
        let busy = move || state.checking.with(|c| c.contains(&id));
        crate::ui::button::button("Check now")
            .variant(Variant::Secondary)
            .on_card()
            .size(Size::Sm)
            .busy(busy, "Checking…")
            .on_press(move || check_server(state, data, id))
    });
    let chevron = can_pick.then(|| {
        Button::icon(icon::CHEVRON_DOWN, format!("Tools of {}", first.name))
            .variant(Variant::Ghost)
            .size(Size::IconSm)
            .on_press(move || {
                state.expanded.update(|e| {
                    if e.contains(&id) {
                        e.retain(|x| *x != id);
                    } else {
                        e.push(id);
                    }
                })
            })
    });
    // The switch and the chevron line up with the name, the first line.
    let head = view()
        .flex_row()
        .items_start()
        .gap(px(12.0))
        .child(view().h(px(18.0)).flex_row().items_center().child(switch))
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .gap(px(2.0))
                .opacity(if can_pick { 1.0_f32 } else { 0.7 })
                .child(label(text(first.name.clone())).number_of_lines(1))
                .child(detail),
        )
        // 28 px controls centered on the 18 px first line.
        .child(check.map(|c| view().my(px(-5.0)).child(c)))
        .child(chevron.map(|c| view().my(px(-5.0)).rotate(move || if expanded() { 180.0_f32.to_radians() } else { 0.0 }).child(c)));
    form_item(
        view()
            .gap(px(8.0))
            .child(head)
            .child(when(expanded, move || tool_list(state, data, id))),
    )
    .into_element()
}

/// A server's tools: a checkbox each with its name in mono and its description under it (two
/// lines), indented to the server's name.
fn tool_list(state: State, data: Data, id: i64) -> impl IntoElement {
    let Some(server) = untracked(|| data.servers.with(|l| l.loaded().and_then(|v| v.iter().find(|s| s.id == id).cloned()))) else {
        return view().into_element();
    };
    let order = untracked(|| data.server_list());
    let s = Rc::new(server.clone());
    let order = Rc::new(order);
    let rows: Vec<AnyElement> = server
        .tools
        .iter()
        .map(|tool| {
            let (s1, s2, o) = (s.clone(), s.clone(), order.clone());
            let (n1, n2) = (tool.name.clone(), tool.name.clone());
            let words = view()
                .gap(px(2.0))
                .child(mono(text(tool.name.clone())).text_color(move || theme().foreground))
                .child(tool.description.clone().filter(|d| !d.trim().is_empty()).map(|d| meta(text(d)).number_of_lines(2)));
            checkbox_content(
                move || state.tools.with(|t| t.has_tool(&s1, &n1)),
                move |on| {
                    state.tools.update(|t| t.set_tool(&s2, &n2, on, &o));
                    state.error(Field::Tools).set(None);
                },
                words,
                tool.name.clone(),
            )
            .into_element()
        })
        .collect();
    view()
        .ml(px(44.0))
        .gap(px(8.0))
        .pb(px(4.0))
        .role(AccessibilityRole::Group)
        .label(format!("Tools of {}", server.name))
        .children(rows)
        .into_element()
}

/// Checks a server from the group (one not checked yet), then shows its tools.
fn check_server(state: State, data: Data, id: i64) {
    if state.checking.with_untracked(|c| c.contains(&id)) {
        return;
    }
    state.checking.update(|c| c.push(id));
    call(move |api| async move { api.check_mcp_server(id).await }, move |result| {
        state.checking.update(|c| c.retain(|x| *x != id));
        match result {
            Ok(server) => {
                if server.status == McpStatus::Error {
                    toast_error(format!("{}: {}", server.name, server.error.clone().unwrap_or_else(|| "the check failed.".into())));
                }
                data.servers.update(|l| {
                    if let Load::Loaded(list) = l {
                        for s in list.iter_mut().filter(|s| s.id == server.id) {
                            *s = server.clone();
                        }
                    }
                });
            }
            Err(e) => toast_error(e.message),
        }
    });
}

/// "5 tools from 2 servers" (or the group's error), and a line for each name two servers share.
fn totals_row(state: State, data: Data) -> impl IntoElement {
    form_item(dynamic(move || {
        let servers = data.server_list();
        let form = state.tools.get();
        let error = state.error(Field::Tools).get();
        let found = clashes(&form, &servers);
        let head: AnyElement = match error {
            // The server's messages about names set them between backticks.
            Some(e) => code_spans(&e, 13.0)
                .text_size(px(13.0))
                .line_height(px(18.0))
                .text_color(token("negative-ink"))
                .role(AccessibilityRole::Alert)
                .into_element(),
            None => body(text(summary(&form, &servers))).text_color(muted_ink).tabular_nums().into_element(),
        };
        let lines: Vec<AnyElement> = clash_lines(&found)
            .into_iter()
            .map(|words| {
                view()
                    .flex_row()
                    .items_start()
                    .gap(px(8.0))
                    .child(icon(icon::INFO, 14.0, token("coral-ink")).mt(px(2.0)))
                    .child(code_spans(&words, 13.0).text_size(px(13.0)).line_height(px(18.0)).text_color(token("coral-ink")).flex_1().min_w(px(0.0)))
                    .into_element()
            })
            .collect();
        view().gap(px(6.0)).child(head).children(lines).into_element()
    }))
}

/// A number's field in the settings: 112 px, left-aligned figures, checked when it loses the focus.
fn number_field(state: State, field: Field, submit: &Rc<dyn Fn()>) -> TextField {
    let s = submit.clone();
    text_field(state.value(field))
        .width(112.0)
        .tabular()
        .invalid(move || state.has_error(field))
        .on_change(move |_| state.error(field).set(None))
        .on_blur(move || state.blur(field))
        .on_submit(move || s())
        .element(&state.element(field))
}

/// The Tool settings group: max rounds, the timeout, a result's length, the tool choice; in code
/// mode also the code tool's name, its limits and description, and what the chosen setup has of its
/// own (namespaces; or hints and the instructions switch).
fn settings(state: State, data: Data, submit: Rc<dyn Fn()>) -> impl IntoElement {
    // What decides the rows' structure: the mode and, in code mode, the setup. The rows are made
    // again only when these change, not while a pick or a number changes.
    let setup = computed(move || state.tools.with(|t| (t.mode == ToolMode::Code).then_some(t.format)));
    let rows_submit = submit.clone();
    let rows = move || {
        let submit = rows_submit.clone();
        let setup = setup.get();
        let in_code = setup.is_some();
        let s2 = submit.clone();
        let mut rows = vec![
            form_row(
                "Max rounds",
                number_stepper(state.value(Field::MaxRounds), "rounds", 1, 32)
                    .on_card()
                    .invalid(move || state.has_error(Field::MaxRounds))
                    .on_change(move |_| state.error(Field::MaxRounds).set(None))
                    .on_blur(move || state.blur(Field::MaxRounds))
                    .on_submit(move || s2())
                    .element(&state.element(Field::MaxRounds)),
            )
            .align_end()
            .hint(match setup {
                None => "Rounds of tool calls per sample, 1–32.",
                Some(CodeFormat::CodeTool | CodeFormat::Repl) => "Rounds of code per sample, 1–32.",
                Some(CodeFormat::Runtime) => "Rounds of code per sample, 1–32. Search, describe and call take three.",
            })
            .error(state.error(Field::MaxRounds))
            .into_element(),
            form_row("Tool timeout (s)", number_field(state, Field::ToolTimeout, &submit))
                .align_end()
                .hint(if in_code {
                    "Per tool call in the code. A late call throws in the code."
                } else {
                    "Per call. A late call returns an error to the model."
                })
                .error(state.error(Field::ToolTimeout))
                .into_element(),
            form_row("Max result characters", number_field(state, Field::MaxResultChars, &submit))
                .align_end()
                .hint(if in_code {
                    "Cuts the copy of each tool result kept in the trace. The code gets it whole."
                } else {
                    "Longer results are cut, with a marker."
                })
                .error(state.error(Field::MaxResultChars))
                .into_element(),
            form_row(
                "Tool choice",
                segmented_with_get(
                    vec![(ToolChoice::Auto, "Auto"), (ToolChoice::Required, "Required")],
                    move || state.tools.with(|t| t.choice),
                    move |v| state.tools.update(|t| t.choice = v),
                    "Tool choice",
                    false,
                ),
            )
            .align_end()
            .hint_when(move || {
                Some(
                    match state.tools.with(|t| t.choice) {
                        ToolChoice::Auto => "The model decides.",
                        ToolChoice::Required => "The first request of each sample must call a tool.",
                    }
                    .into(),
                )
            })
            .into_element(),
        ];
        if let Some(format) = setup {
            rows.extend(code_rows(state, data, &submit, format));
        }
        rows
    };
    form_disclosure(
        "Tool settings",
        move || {
            let (timeout, tokens, chars) = (state.get(Field::CodeTimeout), state.get(Field::CodeResultTokens), state.get(Field::CodeResultChars));
            settings_summary(
                &state.get(Field::MaxRounds),
                &state.get(Field::ToolTimeout),
                &state.get(Field::MaxResultChars),
                state.tools.with(|t| t.choice),
                setup.get().map(|format| CodeSummary { format, timeout: &timeout, tokens: &tokens, chars: &chars }),
            )
        },
        state.tools_open,
        rows,
        false,
    )
}

/// Code mode's rows in the Tool settings, for the setup `format`: the tool's name, what the setup
/// has of its own (where the code finds the tools; or the connectors' hints and the servers'
/// instructions), the limits, and the description.
fn code_rows(state: State, data: Data, submit: &Rc<dyn Fn()>, format: CodeFormat) -> Vec<AnyElement> {
    let runtime = format == CodeFormat::Runtime;
    let name_submit = submit.clone();
    let mut rows = vec![
        // Where code mode's own settings start.
        form_item(body(text("Code mode")).font_weight(FontWeight::SEMIBOLD).text_color(muted_ink).role(AccessibilityRole::Header)).into_element(),
        form_row(
            "Code tool name",
            text_field(state.value(Field::CodeToolName))
                .mono()
                .width(224.0)
                .invalid(move || state.has_error(Field::CodeToolName))
                .on_change(move |_| state.error(Field::CodeToolName).set(None))
                .on_blur(move || state.blur(Field::CodeToolName))
                .on_submit(move || name_submit())
                .element(&state.element(Field::CodeToolName)),
        )
        .align_end()
        .hint("What the model calls it. Cloudflare names it codemode.")
        .error(state.error(Field::CodeToolName))
        .into_element(),
    ];
    if runtime {
        rows.push(hints_row(state, data));
        rows.push(instructions_row(state));
    } else {
        rows.push(namespaces_row(state));
    }
    rows.extend([
        form_row("Code timeout (s)", number_field(state, Field::CodeTimeout, submit))
            .align_end()
            .hint("One run of code, its tool calls included.")
            .error(state.error(Field::CodeTimeout))
            .into_element(),
        // Empty is the setup's own limit, which the placeholder says; the run then stores null.
        form_row("Result limit (tokens)", number_field(state, Field::CodeResultTokens, submit).placeholder(result_limit_placeholder(format)))
            .align_end()
            .optional()
            .hint(result_limit_hint(format))
            .error(state.error(Field::CodeResultTokens))
            .into_element(),
        form_row("Result limit (characters)", number_field(state, Field::CodeResultChars, submit).placeholder("Tokens × 4"))
            .align_end()
            .optional()
            .hint(if runtime { "Replaces the tokens × 4 when set. Set alone, it turns the limit on." } else { "Replaces the tokens × 4 when set." })
            .error(state.error(Field::CodeResultChars))
            .into_element(),
        form_row("Memory limit (MB)", number_field(state, Field::CodeMemory, submit))
            .align_end()
            .hint("What one run of code may use.")
            .error(state.error(Field::CodeMemory))
            .into_element(),
        if runtime { runtime_description_row(state, data) } else { description_row(state) },
    ]);
    rows
}

/// What the result limit's field shows while it is empty: the setup's own limit.
pub fn result_limit_placeholder(format: CodeFormat) -> &'static str {
    match format {
        CodeFormat::CodeTool | CodeFormat::Repl => "6000",
        CodeFormat::Runtime => "No limit",
    }
}

/// The line under the result limit: what it cuts and what an empty field means in the setup.
pub fn result_limit_hint(format: CodeFormat) -> &'static str {
    match format {
        CodeFormat::CodeTool => "What the model sees of a run’s result and console output. Empty: 6,000. 0 does not cut.",
        CodeFormat::Runtime => "What the model sees of a run’s result. Empty or 0: not cut, as Cloudflare’s runtime. Console output is always cut at 6,000.",
        CodeFormat::Repl => "What the model sees of a script’s result, stdout and stderr. Empty: 6,000 each. 0 does not cut.",
    }
}

/// The code tool setup: where the code finds the tools.
fn namespaces_row(state: State) -> AnyElement {
    form_row(
        "Namespaces",
        segmented_with_get(
            vec![(CodeNamespaces::Servers, "One per server"), (CodeNamespaces::Codemode, "All in codemode")],
            move || state.tools.with(|t| t.namespaces),
            move |v| state.tools.update(|t| t.namespaces = v),
            "Namespaces",
            false,
        ),
    )
    .align_end()
    .hint_element(move || {
        let words = match state.tools.with(|t| t.namespaces) {
            CodeNamespaces::Servers => "Each server is a global named after it: `github.list_issues()`.",
            CodeNamespaces::Codemode => "Every tool is under `codemode`: `codemode.list_issues()`.",
        };
        Some(hint_with_code_end(words))
    })
    .into_element()
}

/// The runtime setup: a hint per picked server, one line each (the server's name in mono, its
/// field). The lines come and go with the picks. What is typed is kept by server id in
/// `State::hints`, so a server picked again has its hint back; each field has a signal of its own,
/// made with its line.
fn hints_row(state: State, data: Data) -> AnyElement {
    // The picked servers: the lines are made again only when these change, not while a hint is typed.
    let picked = computed(move || {
        let servers = data.server_list();
        state.tools.with(|t| picked_servers(t, &servers).iter().map(|s| (s.id, s.name.clone())).collect::<Vec<_>>())
    });
    let lines = dynamic(move || -> AnyElement {
        let list = picked.get();
        if list.is_empty() {
            return view().min_h(px(32.0)).justify_center().child(body(text("No servers picked yet.")).text_color(muted_ink)).into_element();
        }
        let stacked = is_phone();
        let lines: Vec<AnyElement> = list
            .into_iter()
            .map(|(id, name)| {
                let value = signal(state.hints.with_untracked(|h| h.get(&id).cloned().unwrap_or_default()));
                let field = text_field(value)
                    .placeholder("What this server is for")
                    .accessibility_label(format!("Hint for {name}"))
                    .invalid(move || state.has_error(Field::CodeHints) && value.with(|v| hint_is_invalid(v)))
                    .on_change(move |text| {
                        state.hints.update(|h| {
                            h.insert(id, text.to_owned());
                        });
                        state.error(Field::CodeHints).set(None);
                    });
                let name = mono(text(name)).text_color(move || theme().foreground).number_of_lines(1);
                if stacked {
                    view().gap(px(4.0)).child(name).child(field).into_element()
                } else {
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(12.0))
                        .child(view().w(px(144.0)).flex_none().child(name))
                        .child(view().flex_1().min_w(px(0.0)).child(field))
                        .into_element()
                }
            })
            .collect();
        view().gap(px(8.0)).children(lines).into_element()
    });
    form_row("Connector hints", view().element_ref(&state.element(Field::CodeHints)).child(lines))
        .stacked()
        .optional()
        .hint("One line per server, shown after its connector’s name in the tool’s description.")
        .error(state.error(Field::CodeHints))
        .into_element()
}

/// The runtime setup: whether a connector's description starts with its server's instructions.
fn instructions_row(state: State) -> AnyElement {
    form_row(
        "Server instructions",
        view().h(px(32.0)).flex_row().items_center().child(switch_with(
            "",
            move || state.tools.with(|t| t.server_instructions),
            move |next| state.tools.update(|t| t.server_instructions = next),
            || false,
            "Server instructions",
        )),
    )
    .align_end()
    .hint_element(|| Some(hint_with_code_end("`codemode.describe` of a connector starts with the instructions its MCP server sent.")))
    .into_element()
}

/// A hint line with `backticked` parts in mono.
fn hint_with_code(words: &str) -> AnyElement {
    hint_text(words).into_element()
}

/// [`hint_with_code`] under a control at its column's end (`align_end`): from 768 px its lines end
/// at the control's edge, as a plain hint's do there.
fn hint_with_code_end(words: &str) -> AnyElement {
    if is_phone() { hint_text(words).into_element() } else { hint_text(words).text_right().into_element() }
}

fn hint_text(words: &str) -> Text {
    code_spans(words, 12.0).text_size(px(12.0)).line_height(px(16.0)).text_color(muted_ink)
}

/// The code tool setup's description: Cloudflare's default (with a button to write your own), or a
/// text area prefilled with that default and a button to go back to it.
fn description_row(state: State) -> AnyElement {
    let custom = computed(move || state.tools.with(|t| t.custom_description));
    let control = dynamic(move || -> AnyElement {
        if !custom.get() {
            return view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(body(text("Cloudflare’s default")).text_color(muted_ink))
                .child(
                    button("Customize…")
                        .variant(Variant::Secondary)
                        .on_card()
                        .size(Size::Sm)
                        .on_press(move || {
                            // The text starts as the default, so it can be edited, not rewritten.
                            if state.peek(Field::CodeDescription).trim().is_empty() {
                                state.value(Field::CodeDescription).set(CODE_TOOL_DESCRIPTION.to_owned());
                            }
                            state.tools.update(|t| t.custom_description = true);
                        }),
                )
                .into_element();
        }
        view()
            .gap(px(8.0))
            .child(
                text_area(state.value(Field::CodeDescription))
                    .mono()
                    .height(224.0)
                    .invalid(move || state.has_error(Field::CodeDescription))
                    .on_change(move |_| state.error(Field::CodeDescription).set(None))
                    .element(&state.element(Field::CodeDescription)),
            )
            .child(
                view().flex_row().child(
                    button("Reset to default")
                        .variant(Variant::Secondary)
                        .on_card()
                        .size(Size::Sm)
                        .on_press(move || {
                            state.value(Field::CodeDescription).set(String::new());
                            state.error(Field::CodeDescription).set(None);
                            state.tools.update(|t| t.custom_description = false);
                        }),
                ),
            )
            .into_element()
    });
    form_row("Tool description", control)
        .stacked()
        .hint_element(move || {
            Some(hint_with_code(if custom.get() {
                "`{{types}}` stands for the TypeScript declarations of the tools. Without it the model is not told what it can call."
            } else {
                "Lists the tools as TypeScript declarations, where Cloudflare’s text has `{{types}}`."
            }))
        })
        .error(state.error(Field::CodeDescription))
        .into_element()
}

/// The runtime setup's description. Until Customize… the runtime writes it (null is sent).
/// Customize… reads the text the runtime writes for the picked servers and their hints from the
/// server (it is Cloudflare's own code that writes it, so the app holds no copy), and the text area
/// starts as that text; what is sent then replaces the whole description. Reset to default goes
/// back to sending null.
fn runtime_description_row(state: State, data: Data) -> AnyElement {
    let custom = computed(move || state.tools.with(|t| t.custom_runtime_description));
    let control = dynamic(move || -> AnyElement {
        if !custom.get() {
            return view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(body(text("Cloudflare’s default")).text_color(muted_ink))
                .child(
                    button("Customize…")
                        .variant(Variant::Secondary)
                        .on_card()
                        .size(Size::Sm)
                        .busy(move || state.describing.get(), "Reading…")
                        .on_press(move || read_runtime_description(state, data)),
                )
                .into_element();
        }
        view()
            .gap(px(8.0))
            .child(
                text_area(state.value(Field::RuntimeDescription))
                    .mono()
                    .height(224.0)
                    .placeholder("Empty: the runtime writes the description.")
                    .invalid(move || state.has_error(Field::RuntimeDescription))
                    .on_change(move |_| state.error(Field::RuntimeDescription).set(None))
                    .element(&state.element(Field::RuntimeDescription)),
            )
            .child(
                view().flex_row().child(
                    button("Reset to default")
                        .variant(Variant::Secondary)
                        .on_card()
                        .size(Size::Sm)
                        .on_press(move || {
                            state.value(Field::RuntimeDescription).set(String::new());
                            state.error(Field::RuntimeDescription).set(None);
                            state.tools.update(|t| {
                                t.custom_runtime_description = false;
                                t.runtime_default = None;
                            });
                        }),
                ),
            )
            .into_element()
    });
    form_row("Tool description", control)
        .stacked()
        .hint_element(move || {
            Some(hint_with_code(if custom.get() {
                "Sent as the whole description. It names the connectors and hints picked when it was read, and does not follow later picks."
            } else {
                "Names the connectors and tells the model to find tools with `codemode.search` and `codemode.describe`. It holds no types."
            }))
        })
        .error(state.error(Field::RuntimeDescription))
        .into_element()
}

/// Customize… in the runtime setup: asks the server what a run with the picked servers and their
/// hints would send, and starts the text area from that description. The answer is kept as the
/// default, so a text left as it is still sends null.
fn read_runtime_description(state: State, data: Data) {
    if state.describing.get_untracked() {
        return;
    }
    let servers = data.servers.with_untracked(|l| l.loaded().cloned().unwrap_or_default());
    let Some(tools) = runtime_preview(&state.snapshot(), &servers) else { return };
    state.error(Field::RuntimeDescription).set(None);
    state.describing.set(true);
    call(move |api| async move { api.tool_snapshot(&tools).await }, move |result| {
        state.describing.set(false);
        let read = result.map_err(|e| e.message).and_then(|snapshot| {
            first_tool_description(&snapshot).map(str::to_owned).ok_or_else(|| "The server sent no description.".to_owned())
        });
        match read {
            Ok(description) => {
                state.value(Field::RuntimeDescription).set(description.clone());
                state.tools.update(|t| {
                    t.runtime_default = Some(description);
                    t.custom_runtime_description = true;
                });
            }
            Err(why) => state.error(Field::RuntimeDescription).set(Some(format!("Couldn’t read the runtime’s description. {why}"))),
        }
    });
}

/// The mode row: its label and Direct tools | Code mode on one line, and under them, across the
/// row, one line on what the mode does (the control's own column is too narrow for it). In code
/// mode the setup's choice follows in the same row, under a hairline.
fn mode_row(state: State) -> AnyElement {
    let control = segmented_with_get(
        vec![(ToolMode::Direct, "Direct tools"), (ToolMode::Code, "Code mode")],
        move || state.tools.with(|t| t.mode),
        move |v| {
            // What a field of the other mode said no longer applies.
            for f in Field::ALL.iter().filter(|f| f.in_code_settings()) {
                state.error(*f).set(None);
            }
            state.tools.update(|t| t.mode = v);
        },
        "Tool mode",
        false,
    );
    let code = computed(move || state.tools.with(|t| t.mode == ToolMode::Code));
    form_item(
        view()
            .gap(px(6.0))
            .child(
                view()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_x(px(16.0))
                    .gap_y(px(6.0))
                    .child(body(text("Mode")))
                    .child(control),
            )
            .child(dynamic(move || meta(text(mode_hint(state.tools.with(|t| t.mode)))).text_color(muted_ink)))
            .child(when(move || code.get(), move || setup_choice(state))),
    )
    .into_element()
}

/// The line under the mode control.
pub fn mode_hint(mode: ToolMode) -> &'static str {
    match mode {
        ToolMode::Direct => "The model calls each tool and gets every result back.",
        ToolMode::Code => "The model writes JavaScript that calls the tools, and only the result goes back.",
    }
}

/// Code mode's setups, in the order they are offered: the name a person who knows Cloudflare's
/// docs looks for, then Cloudflare's function and what the model does differently. A setup added
/// later is one more entry.
pub const SETUPS: [Choice<CodeFormat>; 2] = [
    Choice {
        value: CodeFormat::CodeTool,
        label: setup_name(CodeFormat::CodeTool),
        hint: Some("`createCodeTool`. Every tool’s types are in the tool’s description. Usually one run of code per answer."),
    },
    Choice {
        value: CodeFormat::Runtime,
        label: setup_name(CodeFormat::Runtime),
        hint: Some(
            "`createCodemodeRuntime`. The model finds tools with `codemode.search` and `codemode.describe`, so the prompt stays the same size as tools grow.",
        ),
    },
];

/// What the (i) after "Setup" says.
const SETUP_INFO: &str = "Cloudflare’s Code Mode has two setups, and a run reproduces one of them. A model trained on one does not know the other: the tool’s description, how tools are found and the shape of results all differ.";

/// Which setup the run reproduces: "Setup" with its (i), then a radio row per setup, under a
/// hairline that sets it off from the mode.
fn setup_choice(state: State) -> impl IntoElement {
    view()
        .mt(px(2.0))
        .pt(px(8.0))
        .gap(px(2.0))
        .child(view().absolute().top(px(0.0)).left(px(0.0)).right(px(0.0)).h(px(1.0)).bg(move || theme().border))
        .child(view().flex_row().items_center().gap(px(4.0)).child(body(text("Setup"))).child(info_tip("Setup", SETUP_INFO)))
        .child(choice_rows(
            "Code mode setup",
            SETUPS.to_vec(),
            |_| None,
            move || state.tools.with(|t| t.format),
            move |format| {
                // What a field of the other setup said no longer applies.
                for f in Field::ALL.iter().filter(|f| f.of_format().is_some()) {
                    state.error(*f).set(None);
                }
                state.tools.update(|t| t.format = format);
            },
            ChoiceLayout::Inline,
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_setup_is_offered_once_with_cloudflares_name_for_it() {
        assert_eq!(SETUPS.map(|c| c.value), [CodeFormat::CodeTool, CodeFormat::Runtime]);
        assert_eq!(SETUPS.map(|c| c.label), ["Code tool", "Durable runtime"]);
        assert!(SETUPS[0].hint.unwrap().starts_with("`createCodeTool`."));
        assert!(SETUPS[1].hint.unwrap().starts_with("`createCodemodeRuntime`."));
        assert!(SETUPS[1].hint.unwrap().contains("`codemode.search`") && SETUPS[1].hint.unwrap().contains("`codemode.describe`"));
    }

    #[test]
    fn an_empty_result_limit_says_the_setups_own() {
        assert_eq!(result_limit_placeholder(CodeFormat::CodeTool), "6000");
        assert_eq!(result_limit_placeholder(CodeFormat::Runtime), "No limit");
        assert!(result_limit_hint(CodeFormat::CodeTool).contains("Empty: 6,000."));
        assert!(result_limit_hint(CodeFormat::Runtime).contains("Empty or 0: not cut"));
    }

}
