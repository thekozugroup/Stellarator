//! The run's tools in its chip row: a chip "5 tools" whose popover lists the servers the run sends
//! tools from (as they were when the run was made) and each tool's name as the model sees it, with
//! the server's own name after a renamed one (`docs__search`, search).
//!
//! In code mode the chip names the setup the run reproduces: "Code mode · Code tool · 5 tools" or
//! "Code mode · Durable runtime · 5 tools". Its popover names the code tool and the setup, and has
//! three views, one segmented control over them:
//!
//! - Methods: the namespaces the code sees, each with its methods (`lookup.search`, and the tool's
//!   own name after one that was renamed: JavaScript names cannot hold a `-`). For the runtime the
//!   view is called Connectors, and each connector also shows its hint (the line the description
//!   has after its name) and the start of the instructions its MCP server sent.
//! - Types: the TypeScript declarations in a mono block with a copy button. The code tool's model
//!   was given them in the description; the runtime's model could look them up, so they are
//!   shown a connector at a time, as `codemode.describe("<connector>")` returns them.
//! - Description: the tool's description exactly as the model was given it, with a copy button.

use nsh_base::popover;
use nsh_core::prelude::*;

use crate::api::first_tool_description;
use crate::api::types::{CodeConnector, CodeFormat, CodeNamespace, CodeToolSnapshot, ToolMode, ToolSnapshot};
use crate::format::count;
use crate::screens::tools::logic::transport_label;
use crate::theme::fonts::ROBOTO_MONO;
use crate::theme::{muted_ink, radius};
use crate::theme::text::{body, label, meta, mono};
use crate::ui::chip::chip;
use crate::ui::choice::segmented_small;
use crate::ui::code_trace::setup_name;
use crate::ui::material::{dialog_well, material_float, material_thick};
use crate::ui::page::window_width;
use crate::ui::tooltip::copy_button;
use crate::ui::trace::code_spans;

/// How many tools the run sends.
pub fn tool_total(snapshot: &ToolSnapshot) -> usize {
    snapshot.servers.iter().map(|s| s.tools.len()).sum()
}

/// The chip's words: "5 tools", or in code mode the setup too: "Code mode · Durable runtime · 5
/// tools".
pub fn chip_label(snapshot: &ToolSnapshot) -> String {
    let tools = count(tool_total(snapshot) as i64, "tool", "tools");
    match &snapshot.code {
        Some(code) if snapshot.mode == ToolMode::Code => format!("Code mode · {} · {tools}", setup_name(code.kind)),
        _ if snapshot.mode == ToolMode::Code => format!("Code mode · {tools}"),
        _ => tools,
    }
}

/// "3 methods", for a namespace.
pub fn methods_words(ns: &CodeNamespace) -> String {
    count(ns.methods.len() as i64, "method", "methods")
}

/// Whether the methods of `ns` come from more than one server (all tools under `codemode`), so each
/// method says which.
pub fn mixed_servers(ns: &CodeNamespace) -> bool {
    ns.methods.iter().any(|m| m.server_id != ns.methods[0].server_id)
}

/// The declarations of each namespace in `names`, cut out of `types`: one block per namespace,
/// joined by blank lines, each ending with its `declare const <name>: {...}`. For the runtime a
/// block is what `codemode.describe("<name>")` returns as the connector's types (the server's
/// instructions first, when it sent any). `None` when the text is not laid out that way; it is
/// then shown whole.
pub fn types_by_namespace(types: &str, names: &[String]) -> Option<Vec<(String, String)>> {
    let mut rest = types;
    let mut blocks = Vec::new();
    for name in names {
        let marker = format!("declare const {name}: {{");
        let at = rest.match_indices(&marker).map(|(i, _)| i).find(|i| *i == 0 || rest[..*i].ends_with('\n'))?;
        // The declaration's own lines are indented; it ends at the first line that is "}".
        let end = at + rest[at..].find("\n}")? + 2;
        if !(rest[end..].is_empty() || rest[end..].starts_with('\n')) {
            return None;
        }
        blocks.push((name.clone(), rest[..end].trim_start_matches('\n').to_owned()));
        rest = &rest[end..];
    }
    rest.trim().is_empty().then_some(blocks)
}

/// A view of the code mode popover.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shown {
    Methods,
    Types,
    Description,
}

/// The chip and its popover.
pub fn tools_chip(snapshot: ToolSnapshot) -> impl IntoElement {
    let trigger = chip(chip_label(&snapshot)).popover_trigger();
    let code = snapshot.code.clone().filter(|_| snapshot.mode == ToolMode::Code);
    let shown = signal(Shown::Methods);
    let content: AnyElement = match code {
        Some(code) => {
            let description = first_tool_description(&snapshot).unwrap_or_default().to_owned();
            code_content(code, description, shown).into_element()
        }
        None => direct_content(&snapshot).into_element(),
    };
    // 400 px in code mode (the declarations are wide), never wider than a phone with its margins.
    let width = (if snapshot.mode == ToolMode::Code { 400.0 } else { 320.0_f32 }).min(window_width() - 32.0);
    let panel = material_float(material_thick(view().w(px(width)).max_h(px(420.0)).rounded(px(radius::LG)).overflow_hidden()))
        .role(AccessibilityRole::Dialog)
        .label("Tools this run sends")
        .child(scroll().child(view().p(px(14.0)).gap(px(16.0)).child(content)));
    popover().placement(Placement::Bottom).align(Align::Start).offset(px(6.0)).margin(px(16.0)).trigger(trigger).child(panel)
}

/// Direct mode: each server and its tools.
fn direct_content(snapshot: &ToolSnapshot) -> impl IntoElement {
    let servers: Vec<AnyElement> = snapshot
        .servers
        .iter()
        .map(|s| {
            let tools: Vec<AnyElement> = s
                .tools
                .iter()
                .map(|t| {
                    view()
                        .flex_row()
                        .items_baseline()
                        .gap(px(8.0))
                        .min_w(px(0.0))
                        .child(mono(text(t.name.clone())).number_of_lines(1).flex_shrink(1.0).min_w(px(0.0)))
                        .child((t.name != t.server_tool).then(|| meta(text(t.server_tool.clone())).number_of_lines(1)))
                        .into_element()
                })
                .collect();
            view()
                .gap(px(6.0))
                .child(
                    view()
                        .flex_row()
                        .items_baseline()
                        .gap(px(8.0))
                        .child(label(text(s.name.clone())).number_of_lines(1).flex_shrink(1.0))
                        .child(meta(text(format!("{} · {}", transport_label(s.transport), count(s.tools.len() as i64, "tool", "tools"))))),
                )
                .child(view().gap(px(4.0)).children(tools))
                .into_element()
        })
        .collect();
    view().gap(px(16.0)).children(servers)
}

/// Code mode: the code tool and its setup, then the view the segmented control picks: the
/// namespaces and methods (the connectors, for the runtime), the declarations, or the description.
fn code_content(code: CodeToolSnapshot, description: String, shown: Signal<Shown>) -> impl IntoElement {
    let runtime = code.kind == CodeFormat::Runtime;
    let head = view()
        .gap(px(10.0))
        .child(
            view()
                .flex_row()
                .items_baseline()
                .gap(px(8.0))
                .min_w(px(0.0))
                .child(mono(text(code.tool_name.clone())).font_weight(FontWeight::MEDIUM).number_of_lines(1).flex_shrink(1.0))
                .child(meta(text(setup_name(code.kind))).number_of_lines(1)),
        )
        .child(segmented_small(
            vec![(Shown::Methods, if runtime { "Connectors" } else { "Methods" }), (Shown::Types, "Types"), (Shown::Description, "Description")],
            move || shown.get(),
            move |v| shown.set(v),
            "What to show of the code tool",
        ));
    let body_el = dynamic(move || -> AnyElement {
        match shown.get() {
            Shown::Methods => namespaces_list(&code.namespaces, &code.connectors).into_element(),
            Shown::Types => types_view(&code).into_element(),
            Shown::Description => text_block("Description the model was given", description.clone(), "Copy description", code.format.clone()).into_element(),
        }
    });
    view().gap(px(12.0)).child(head).child(body_el)
}

/// Each namespace with its methods as the code calls them. A connector of the runtime also shows
/// its hint and the start of its server's instructions (the Types view has them whole).
fn namespaces_list(namespaces: &[CodeNamespace], connectors: &[CodeConnector]) -> impl IntoElement {
    let rows: Vec<AnyElement> = namespaces
        .iter()
        .map(|ns| {
            let mixed = mixed_servers(ns);
            let methods: Vec<AnyElement> = ns
                .methods
                .iter()
                .map(|m| {
                    // After the method: the server when the namespace mixes several, and the
                    // tool's own name when it differs (`list_issues`, from `list-issues`).
                    let mut notes: Vec<String> = Vec::new();
                    if mixed {
                        notes.push(m.server.clone());
                    }
                    if m.name != m.tool {
                        notes.push(m.tool.clone());
                    }
                    view()
                        .flex_row()
                        .items_baseline()
                        .gap(px(8.0))
                        .min_w(px(0.0))
                        .child(mono(text(format!("{}.{}", ns.name, m.name))).number_of_lines(1).flex_shrink(1.0).min_w(px(0.0)))
                        .child((!notes.is_empty()).then(|| meta(text(notes.join(" · "))).number_of_lines(1).flex_shrink(2.0).min_w(px(0.0))))
                        .into_element()
                })
                .collect();
            let connector = connectors.iter().find(|c| c.name == ns.name);
            let hint = connector.and_then(|c| c.hint.clone()).filter(|h| !h.trim().is_empty());
            let instructions = connector.and_then(|c| c.instructions.clone()).filter(|i| !i.trim().is_empty());
            view()
                .gap(px(6.0))
                .child(
                    view()
                        .flex_row()
                        .items_baseline()
                        .gap(px(8.0))
                        .child(label(text(ns.name.clone())).font_family(ROBOTO_MONO.family).number_of_lines(1).flex_shrink(1.0))
                        .child(meta(text(methods_words(ns)))),
                )
                .child(hint.map(|h| said("Hint", h, None)))
                .child(instructions.map(|i| said("Instructions", i, Some(4))))
                .child(view().gap(px(4.0)).children(methods))
                .into_element()
        })
        .collect();
    view().gap(px(16.0)).children(rows)
}

/// A named line of a connector: the name in 12 px muted over the words in 13 px, at most `lines`
/// lines of them.
fn said(name: &'static str, words: String, lines: Option<u32>) -> impl IntoElement {
    let mut words = body(text(words));
    if let Some(n) = lines {
        words = words.number_of_lines(n);
    }
    view().gap(px(1.0)).child(meta(text(name))).child(words)
}

/// The Types view. The code tool: the declarations the model was given, as one block. The runtime:
/// a block per connector, which is what `codemode.describe` of that connector returns.
fn types_view(code: &CodeToolSnapshot) -> impl IntoElement {
    let release = code.format.clone();
    if code.kind != CodeFormat::Runtime {
        return text_block("Types the model was given", code.types.clone(), "Copy types", release).into_element();
    }
    let names: Vec<String> = code.namespaces.iter().map(|n| n.name.clone()).collect();
    let note = "What `codemode.describe` returns, a connector at a time. The description holds none of it.";
    let blocks: Vec<AnyElement> = match types_by_namespace(&code.types, &names) {
        Some(list) => list
            .into_iter()
            .map(|(name, types)| {
                view()
                    .gap(px(4.0))
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .child(label(text(name.clone())).font_family(ROBOTO_MONO.family).number_of_lines(1).flex_shrink(1.0))
                            .child(copy_button(types.clone(), format!("Copy the types of {name}"))),
                    )
                    .child(well(types))
                    .into_element()
            })
            .collect(),
        None => vec![view().gap(px(4.0)).child(view().flex_row().justify_end().child(copy_button(code.types.clone(), "Copy types"))).child(well(code.types.clone())).into_element()],
    };
    view()
        .gap(px(12.0))
        .child(view().gap(px(2.0)).child(body(text("Types the model could look up")).font_weight(FontWeight::SEMIBOLD)).child(code_spans(note, 12.0).text_size(px(12.0)).line_height(px(16.0)).text_color(muted_ink)))
        .children(blocks)
        .child(meta(text(release)))
        .into_element()
}

/// A mono block (a well, 8 px corners): the text selectable, on the popover's well.
fn well(words: String) -> impl IntoElement {
    view().rounded(px(radius::SM)).bg(dialog_well).px(px(12.0)).py(px(10.0)).child(mono(text(words)).line_height(px(19.5)).selectable(true))
}

/// A titled mono block with its copy button, and under it the release of Cloudflare's Code Mode
/// the text follows.
fn text_block(title: &'static str, words: String, copy: &'static str, release: String) -> impl IntoElement {
    view()
        .gap(px(8.0))
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(body(text(title)).font_weight(FontWeight::SEMIBOLD))
                .child(copy_button(words.clone(), copy)),
        )
        .child(well(words))
        .child(meta(text(release)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn snapshot(mode: &str) -> ToolSnapshot {
        let mut v = json!({
            "servers": [
                {"server_id": 1, "name": "lookup", "transport": "http", "tools": [{"name": "lookup.search", "server_tool": "search"}, {"name": "lookup.fetch", "server_tool": "fetch"}]},
                {"server_id": 2, "name": "gh", "transport": "stdio", "tools": [{"name": "gh.list_issues", "server_tool": "list-issues"}]}
            ],
            "definitions": [], "mode": mode
        });
        if mode == "code" {
            v["code"] = json!({
                "tool_name": "codemode", "types": "declare const lookup: {};", "format": "@cloudflare/codemode 0.5.6",
                "namespaces": [
                    {"name": "lookup", "methods": [{"name": "search", "server_id": 1, "server": "lookup", "tool": "search"}, {"name": "fetch", "server_id": 1, "server": "lookup", "tool": "fetch"}]},
                    {"name": "gh", "methods": [{"name": "list_issues", "server_id": 2, "server": "gh", "tool": "list-issues"}]}
                ]
            });
        }
        serde_json::from_value(v).unwrap()
    }

    #[test]
    fn the_chip_says_the_mode_the_setup_and_counts_the_tools() {
        assert_eq!(chip_label(&snapshot("direct")), "3 tools");
        // A snapshot made before the runtime setup has no kind: the code tool.
        let mut code = snapshot("code");
        assert_eq!(chip_label(&code), "Code mode · Code tool · 3 tools");
        code.code.as_mut().unwrap().kind = CodeFormat::Runtime;
        assert_eq!(chip_label(&code), "Code mode · Durable runtime · 3 tools");
        code.code = None;
        assert_eq!(chip_label(&code), "Code mode · 3 tools");
    }

    #[test]
    fn a_namespace_says_how_many_methods_and_whether_servers_are_mixed() {
        let code = snapshot("code").code.unwrap();
        assert_eq!(methods_words(&code.namespaces[0]), "2 methods");
        assert_eq!(methods_words(&code.namespaces[1]), "1 method");
        assert!(!mixed_servers(&code.namespaces[0]));
        let mut all = code.namespaces[0].clone();
        all.methods.extend(code.namespaces[1].methods.clone());
        assert!(mixed_servers(&all));
    }

    #[test]
    fn the_runtimes_types_are_cut_a_connector_at_a_time() {
        // As the server stores them: a block per connector joined by blank lines; a connector
        // whose server sent instructions starts with them.
        let mock = "type AddInput = {\n    a: number;\n}\ntype AddOutput = unknown\n\ndeclare const mock: {\n\t/**\n\t * Add two numbers.\n\t */\n\tadd: (input: AddInput) => Promise<AddOutput>;\n}";
        let tracker = "A mock issue tracker.\n\ntype SearchInput = {\n    query: string;\n}\n\ndeclare const tracker: {\n\tsearch: (input: SearchInput) => Promise<unknown>;\n\n\tdelete_: (input: {}) => Promise<unknown>;\n}";
        let names = ["mock".to_owned(), "tracker".to_owned()];
        let cut = types_by_namespace(&format!("{mock}\n\n{tracker}"), &names).unwrap();
        assert_eq!(cut, [("mock".to_owned(), mock.to_owned()), ("tracker".to_owned(), tracker.to_owned())]);
        // One connector is the whole text.
        assert_eq!(types_by_namespace(mock, &names[..1]).unwrap(), [("mock".to_owned(), mock.to_owned())]);
        // A text that is not laid out that way is not cut: a connector missing, or text left over.
        assert_eq!(types_by_namespace(mock, &names), None);
        assert_eq!(types_by_namespace(&format!("{mock}\n\n{tracker}"), &names[..1]), None);
        assert_eq!(types_by_namespace("", &names), None);
        // A name that only ends another's is not mistaken for it.
        assert_eq!(types_by_namespace("declare const my_mock: {\n}", &names[..1]), None);
    }
}
