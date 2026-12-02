//! Licenses (Settings / Licenses): Stellarator's own license, then the third-party packages and
//! files it includes, with their licenses. The list is THIRD-PARTY-NOTICES.md, which the server
//! has in its binary (`GET /api/notices`; tools/notices/notices.py writes the file).
//!
//! About 530 entries stay usable two ways: grouped by license, each group closed until it is
//! opened; or a search, which lists the entries whose name or license matches. An entry opens in a
//! side sheet with its facts and its license texts, each read when it is opened
//! (`GET /api/notices/texts/{id}`) and kept for the rest of the visit.

use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use nsh_base::theme;
use nsh_core::prelude::*;

use crate::api::types::{NoticeEntry, NoticeText, NoticesOut};
use crate::data::{Load, call};
use crate::theme::text::{body, label, meta, mono, title};
use crate::theme::{background, muted_ink, radius, token};
use crate::ui::blocks::{bar, empty_text, error_block};
use crate::ui::button::external_link;
use crate::ui::field::{form_disclosure, form_group, form_item, text_field};
use crate::ui::icon;
use crate::ui::icon::icon as glyph;
use crate::ui::material::dialog_well;
use crate::ui::overlay::{sheet_close, side_sheet_width};
use crate::ui::page::{is_phone, page, window_width};

/// At most this many entries show for a search; typing more narrows it.
const SEARCH_LIMIT: usize = 100;

/// The group of the material outside Cargo (fonts, icons, JavaScript, the installers' parts).
const OTHER_GROUP: &str = "Fonts, icons and other files";

pub fn screen() -> impl IntoElement {
    let load = signal(Load::<Rc<NoticesOut>>::Loading);
    let reload = move || call(|api| async move { api.notices().await }, move |r| load.set(Load::from(r.map(Rc::new))));
    reload();
    // The license texts read so far, by id: kept at the screen, so a text opened again shows at once.
    let texts = signal(HashMap::<u32, Load<Rc<NoticeText>>>::new());
    let query = signal(String::new());
    let open_groups = signal(BTreeSet::<String>::new());
    let shown = signal(None::<usize>);
    let sheet_open = signal(false);

    let content = dynamic(move || -> AnyElement {
        match load.get() {
            Load::Failed(message) => view()
                .max_w(px(720.0))
                .child(error_block(
                    format!("Couldn’t load the licenses. {message}"),
                    Some(Rc::new(move || {
                        load.set(Load::Loading);
                        reload();
                    })),
                ))
                .into_element(),
            Load::Loading => placeholder().into_element(),
            Load::Loaded(notices) => view()
                .max_w(px(720.0))
                .gap(px(24.0))
                .child(own_license(&notices))
                .child(third_party(notices.clone(), query, open_groups, move |i| {
                    shown.set(Some(i));
                    sheet_open.set(true);
                }))
                .into_element(),
        }
    });
    let sheet = side_sheet_width(sheet_open, "License", 720.0, move || {
        let entry = load.with(|l| l.loaded().and_then(|n| shown.get().and_then(|i| n.entries.get(i).cloned())));
        let notices = load.with(|l| l.loaded().cloned());
        match (entry, notices) {
            (Some(entry), Some(notices)) => entry_sheet(entry, notices, texts, sheet_open).into_element(),
            _ => view().into_element(),
        }
    });
    page("Licenses").child(content).child(sheet)
}

/// Bars where the two groups will be.
fn placeholder() -> impl IntoElement {
    view()
        .max_w(px(720.0))
        .gap(px(24.0))
        .child(view().gap(px(10.0)).child(bar(96.0, 14.0)).child(bar(720.0, 36.0)))
        .child(view().gap(px(10.0)).child(bar(160.0, 14.0)).child(bar(720.0, 32.0)).child(bar(720.0, 240.0)))
}

/// A group's title: 13 px at 600, muted, 12 px in (as `form_group`'s).
fn section_title(words: impl Into<SharedString>) -> impl IntoElement {
    body(text(words.into())).px(px(12.0)).font_weight(FontWeight::SEMIBOLD).text_color(muted_ink).role(AccessibilityRole::Header)
}

/// Stellarator's license: a group that opens to the text.
fn own_license(notices: &NoticesOut) -> impl IntoElement {
    let open = signal(false);
    let text_body = notices.license_text.clone();
    let holder = copyright_of(&notices.license_text);
    let name = license_name(&notices.license);
    view()
        .gap(px(6.0))
        .child(section_title(format!("Stellarator {}", notices.version)))
        .child(form_disclosure(name, move || holder.clone(), open, move || vec![form_item(text_well(text_body.clone(), background)).into_element()], false))
}

/// The third-party list: the search field, then the groups or the search's results.
fn third_party(notices: Rc<NoticesOut>, query: Signal<String>, open_groups: Signal<BTreeSet<String>>, open_entry: impl Fn(usize) + Copy + 'static) -> impl IntoElement {
    let packages = notices.entries.iter().filter(|e| e.kind == "package").count();
    let others = notices.entries.len() - packages;
    let groups = Rc::new(groups(&notices.entries));
    let list = {
        let notices = notices.clone();
        dynamic(move || -> AnyElement {
            let q = query.get();
            if q.trim().is_empty() {
                group_list(notices.clone(), groups.clone(), open_groups, open_entry).into_element()
            } else {
                search_list(notices.clone(), &q, open_entry).into_element()
            }
        })
    };
    view()
        .gap(px(6.0))
        .child(section_title("Third-party software"))
        .child(
            view()
                .pb(px(4.0))
                .child(text_field(query).search().placeholder("Search names and licenses").accessibility_label("Search names and licenses")),
        )
        .child(list)
        .child(
            view().px(px(12.0)).child(meta(text(format!(
                "{packages} Rust packages and {others} other items. The installers and the Docker image hold the same list, with \
                 every license text, in THIRD-PARTY-NOTICES.md."
            )))),
        )
}

/// The groups by license, each closed until opened.
fn group_list(
    notices: Rc<NoticesOut>,
    groups: Rc<Vec<(String, Vec<usize>)>>,
    open_groups: Signal<BTreeSet<String>>,
    open_entry: impl Fn(usize) + Copy + 'static,
) -> impl IntoElement {
    let rows: Vec<AnyElement> = groups
        .iter()
        .enumerate()
        .map(|(n, (name, members))| {
            let name = name.clone();
            let members = members.clone();
            let notices = notices.clone();
            let is_open = {
                let name = name.clone();
                move || open_groups.with(|g| g.contains(&name))
            };
            let toggle = {
                let name = name.clone();
                move || {
                    open_groups.update(|g| {
                        if !g.remove(&name) {
                            g.insert(name.clone());
                        }
                    })
                }
            };
            let header = view()
                .min_h(px(if is_phone() { 44.0 } else { 36.0 }))
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .px(px(12.0))
                .py(px(6.0))
                .rounded(px(radius::XL))
                .role(AccessibilityRole::Button)
                .label(format!("{name}, {}", entries_count(members.len())))
                .accessibility_state({
                    let is_open = is_open.clone();
                    move || AccessibilityState { expanded: Some(is_open()), ..AccessibilityState::default() }
                })
                .focusable(true)
                .focus_visible(|s| s.ring(px(2.0)).ring_color(token("ring")))
                .cursor(Cursor::Pointer)
                .on_press(toggle)
                .child(glyph(icon::CHEVRON_RIGHT, 16.0, move || theme().muted_foreground).rotate({
                    let is_open = is_open.clone();
                    move || if is_open() { 90.0_f32.to_radians() } else { 0.0 }
                }))
                .child(label(text(name.clone())).flex_1().min_w(px(0.0)))
                .child(meta(text(members.len().to_string())).tabular_nums());
            let body = when(is_open, move || {
                view().children(
                    members
                        .iter()
                        .map(|&i| entry_row(&notices.entries[i], i, false, true, open_entry).into_element())
                        .collect::<Vec<_>>(),
                )
            });
            view().child(header).child(body).child((n > 0).then(hairline)).into_element()
        })
        .collect();
    view().rounded(px(radius::XL)).bg(move || theme().muted).children(rows)
}

/// The entries whose name or license has `query`, at most [`SEARCH_LIMIT`].
fn search_list(notices: Rc<NoticesOut>, query: &str, open_entry: impl Fn(usize) + Copy + 'static) -> impl IntoElement {
    let found = matching(&notices.entries, query);
    if found.is_empty() {
        return view().px(px(12.0)).py(px(16.0)).child(empty_text(format!("Nothing matches “{}”.", query.trim()))).into_element();
    }
    let total = found.len();
    let rows: Vec<AnyElement> = found
        .into_iter()
        .take(SEARCH_LIMIT)
        .enumerate()
        .map(|(n, i)| view().child(entry_row(&notices.entries[i], i, true, false, open_entry)).child((n > 0).then(hairline)).into_element())
        .collect();
    view()
        .gap(px(6.0))
        .child(view().rounded(px(radius::XL)).bg(move || theme().muted).children(rows))
        .child((total > SEARCH_LIMIT).then(|| {
            view().px(px(12.0)).child(meta(text(format!("{SEARCH_LIMIT} of {total} shown. Type more to narrow the list."))).tabular_nums())
        }))
        .into_element()
}

/// One entry: its name and version, and under them its license (in a search) or where it ships.
fn entry_row(entry: &NoticeEntry, index: usize, with_license: bool, indented: bool, open_entry: impl Fn(usize) + Copy + 'static) -> impl IntoElement {
    let second = if with_license { entry.license.clone() } else { ships_summary(&entry.ships_in) };
    let name = entry.name.clone();
    view()
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .min_h(px(if is_phone() { 52.0 } else { 44.0 }))
        .pl(px(if indented { 36.0 } else { 12.0 }))
        .pr(px(12.0))
        .py(px(6.0))
        .rounded(px(radius::XL))
        .role(AccessibilityRole::Button)
        .label(format!("{name} {}", entry.version).trim().to_string())
        .focusable(true)
        .focus_visible(|s| s.ring(px(2.0)).ring_color(token("ring")))
        .cursor(Cursor::Pointer)
        .active(|s| s.bg(move || theme().accent))
        .on_press(move || open_entry(index))
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .gap(px(2.0))
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .items_baseline()
                        .gap_x(px(6.0))
                        // A long name (an item outside Cargo) wraps within the row.
                        .child(label(text(name)).flex_shrink(1.0).min_w(px(0.0)))
                        .child((!entry.version.is_empty()).then(|| mono(text(entry.version.clone())).text_color(muted_ink))),
                )
                .child(meta(text(second)).number_of_lines(2)),
        )
        .child(glyph(icon::CHEVRON_RIGHT, 16.0, muted_ink))
}

/// A hairline 12 px in from each side, above a row of a group.
fn hairline() -> impl IntoElement {
    view().absolute().top(px(0.0)).left(px(12.0)).right(px(12.0)).h(px(1.0)).bg(move || theme().border)
}

/// The sheet of one entry: its facts, then its license texts.
fn entry_sheet(entry: NoticeEntry, notices: Rc<NoticesOut>, texts: Signal<HashMap<u32, Load<Rc<NoticeText>>>>, open: Signal<bool>) -> impl IntoElement {
    let wide = window_width() >= 640.0;
    let header = view()
        .gap(px(2.0))
        .px(px(if wide { 20.0 } else { 16.0 }))
        .pt(px(14.0))
        .pb(px(12.0))
        .pr(px(56.0))
        .border_b_1()
        .border_color(move || theme().border)
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_baseline()
                .gap_x(px(8.0))
                .child(title(text(entry.name.clone())).role(AccessibilityRole::Header).selectable(true).flex_shrink(1.0).min_w(px(0.0)))
                .child((!entry.version.is_empty()).then(|| mono(text(entry.version.clone())).text_color(muted_ink))),
        )
        .child(body(text(entry.license.clone())).text_color(muted_ink).selectable(true));

    let mut facts: Vec<AnyElement> = vec![fact("Ships in", body(text(entry.ships_in.join(", "))).selectable(true)).into_element()];
    if let Some(authors) = entry.authors.clone() {
        facts.push(fact("Authors", body(text(authors)).selectable(true)).into_element());
    }
    if !entry.copyright.is_empty() {
        let lines: Vec<AnyElement> = entry.copyright.iter().map(|c| body(text(c.clone())).selectable(true).into_element()).collect();
        facts.push(fact("Copyright", view().gap(px(4.0)).children(lines)).into_element());
    }
    if let Some(location) = entry.location.clone() {
        facts.push(fact("In Stellarator", body(text(location)).selectable(true)).into_element());
    }
    if let Some(source) = entry.source.clone() {
        facts.push(fact("Source", external_link(source.clone(), source)).into_element());
    }
    if let Some(note) = entry.note.clone() {
        facts.push(form_item(body(text(note)).text_color(muted_ink).selectable(true)).into_element());
    }

    let titles: HashMap<u32, String> = notices.texts.iter().map(|t| (t.id, t.title.clone())).collect();
    let text_groups: Vec<AnyElement> = entry
        .texts
        .iter()
        .map(|r| {
            let id = r.id;
            let open_text = signal(false);
            // Read the text the first time its group opens.
            effect(move || {
                if open_text.get() && untracked(|| texts.with(|t| !t.contains_key(&id))) {
                    fetch_text(id, texts);
                }
            });
            let heading = titles.get(&id).cloned().unwrap_or_else(|| format!("Text {id}"));
            let file = r.file.clone();
            form_disclosure(heading, move || file.clone(), open_text, move || vec![form_item(license_text(id, texts)).into_element()], true)
                .into_element()
        })
        .collect();

    let content = view()
        .gap(px(20.0))
        .child(form_group(facts).in_dialog())
        .child(view().gap(px(6.0)).child(section_title(if entry.texts.len() == 1 { "License text" } else { "License texts" })).child(view().gap(px(8.0)).children(text_groups)));
    view()
        .flex_1()
        .min_h(px(0.0))
        .child(header)
        .child(scroll().flex_1().min_h(px(0.0)).child(view().p(px(if wide { 16.0 } else { 12.0 })).child(content)))
        .child(sheet_close(open))
}

/// A fact of the sheet: its muted label beside the value from 640 px, above it below.
fn fact(name: &'static str, value: impl IntoElement) -> impl IntoElement {
    let wide = window_width() >= 640.0;
    let label_el = if wide { body(text(name)).text_color(muted_ink).w(px(120.0)).flex_none() } else { meta(text(name)) };
    view()
        .px(px(12.0))
        .py(px(10.0))
        .gap(px(if wide { 16.0 } else { 2.0 }))
        .style_when(move || wide, |s| s.flex_row().items_start())
        .child(label_el)
        .child(view().flex_1().min_w(px(0.0)).child(value))
}

fn fetch_text(id: u32, texts: Signal<HashMap<u32, Load<Rc<NoticeText>>>>) {
    texts.update(|t| {
        t.insert(id, Load::Loading);
    });
    call(
        move |api| async move { api.notice_text(id).await },
        move |r| {
            texts.update(|t| {
                t.insert(id, Load::from(r.map(Rc::new)));
            })
        },
    );
}

/// A license text as it loads: a bar, the text, or what failed with Retry.
fn license_text(id: u32, texts: Signal<HashMap<u32, Load<Rc<NoticeText>>>>) -> impl IntoElement {
    dynamic(move || -> AnyElement {
        match texts.with(|t| t.get(&id).cloned()) {
            Some(Load::Loaded(t)) => text_well(t.body.clone(), dialog_well).into_element(),
            Some(Load::Failed(message)) => {
                error_block(format!("Couldn’t load this text. {message}"), Some(Rc::new(move || fetch_text(id, texts)))).into_element()
            }
            _ => view().gap(px(8.0)).child(bar(320.0, 12.0)).child(bar(280.0, 12.0)).child(bar(300.0, 12.0)).into_element(),
        }
    })
}

/// A license text in mono in a well (8 px corners), selectable: `fill` is the ground on a page's
/// card, `dialog_well` on a card in a sheet.
fn text_well(words: String, fill: fn() -> AdaptiveColor) -> impl IntoElement {
    view()
        .rounded(px(radius::SM))
        .bg(fill)
        .px(px(12.0))
        .py(px(10.0))
        .child(mono(text(words)).line_height(px(18.0)).selectable(true))
}

// ------------------------------------------------------------------------------------- logic

/// "1 entry", "12 entries".
fn entries_count(n: usize) -> String {
    if n == 1 { "1 entry".into() } else { format!("{n} entries") }
}

/// An SPDX license expression as a group's name: `/` is OR, and the choices of a plain OR are in
/// one order, so `MIT/Apache-2.0`, `Apache-2.0 OR MIT` and `MIT OR Apache-2.0` are one group.
pub fn license_group(expression: &str) -> String {
    let words = expression.replace(" / ", " OR ").replace('/', " OR ");
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    if words.contains('(') || words.contains(" AND ") || words.contains(" WITH ") {
        return words;
    }
    let mut choices: Vec<&str> = words.split(" OR ").collect();
    choices.sort_by_key(|c| c.to_ascii_lowercase());
    choices.dedup();
    choices.join(" OR ")
}

/// The groups: the other material first, then each license, the largest first.
pub fn groups(entries: &[NoticeEntry]) -> Vec<(String, Vec<usize>)> {
    let mut by: HashMap<String, Vec<usize>> = HashMap::new();
    let mut others = Vec::new();
    for (i, e) in entries.iter().enumerate() {
        if e.kind == "package" {
            by.entry(license_group(&e.license)).or_default().push(i);
        } else {
            others.push(i);
        }
    }
    let mut out: Vec<(String, Vec<usize>)> = by.into_iter().collect();
    out.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase())));
    if !others.is_empty() {
        out.insert(0, (OTHER_GROUP.to_string(), others));
    }
    out
}

/// The entries whose name or license contains every word of `query`, ignoring case; names that
/// start with the query first.
pub fn matching(entries: &[NoticeEntry], query: &str) -> Vec<usize> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    if words.is_empty() {
        return Vec::new();
    }
    let first = words[0].clone();
    let mut found: Vec<(bool, usize)> = entries
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            let hay = format!("{} {} {}", e.name, e.version, e.license).to_lowercase();
            words.iter().all(|w| hay.contains(w.as_str()))
        })
        .map(|(i, e)| (!e.name.to_lowercase().starts_with(&first), i))
        .collect();
    found.sort();
    found.into_iter().map(|(_, i)| i).collect()
}

/// Where an entry ships, short: the three desktop apps are "desktop app".
pub fn ships_summary(ships: &[String]) -> String {
    let apps = ["macOS app", "Windows app", "Linux app"];
    let all_apps = apps.iter().all(|a| ships.iter().any(|s| s == a));
    let mut out: Vec<String> = Vec::new();
    for s in ships {
        if all_apps && apps.contains(&s.as_str()) {
            if !out.iter().any(|o| o == "desktop app") {
                out.push("desktop app".into());
            }
        } else {
            out.push(s.clone());
        }
    }
    // A line starts with a capital: "Desktop app, web UI", "Web UI" (not "MacOS").
    if let Some(first) = out.first_mut() {
        if first == "desktop app" || first == "web UI" {
            *first = format!("{}{}", first[..1].to_uppercase(), &first[1..]);
        }
    }
    out.join(", ")
}

/// The first copyright line of a license text.
fn copyright_of(text: &str) -> String {
    text.lines().map(str::trim).find(|l| l.to_lowercase().starts_with("copyright")).unwrap_or_default().to_string()
}

/// "MIT License" for `MIT`.
fn license_name(spdx: &str) -> String {
    match spdx {
        "MIT" => "MIT License".into(),
        other => other.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(kind: &str, name: &str, license: &str) -> NoticeEntry {
        NoticeEntry {
            kind: kind.into(),
            name: name.into(),
            version: if kind == "package" { "1.0.0".into() } else { String::new() },
            license: license.into(),
            ships_in: vec![],
            authors: None,
            copyright: vec![],
            location: None,
            source: None,
            note: None,
            texts: vec![],
        }
    }

    #[test]
    fn license_expressions_group_by_their_choices() {
        assert_eq!(license_group("MIT/Apache-2.0"), "Apache-2.0 OR MIT");
        assert_eq!(license_group("Apache-2.0 / MIT"), "Apache-2.0 OR MIT");
        assert_eq!(license_group("MIT OR Apache-2.0"), "Apache-2.0 OR MIT");
        assert_eq!(license_group("Zlib OR Apache-2.0 OR MIT"), "Apache-2.0 OR MIT OR Zlib");
        assert_eq!(license_group("(MIT OR Apache-2.0) AND Unicode-3.0"), "(MIT OR Apache-2.0) AND Unicode-3.0");
        assert_eq!(license_group("Apache-2.0 WITH LLVM-exception OR MIT"), "Apache-2.0 WITH LLVM-exception OR MIT");
        assert_eq!(license_group("MIT"), "MIT");
    }

    #[test]
    fn groups_put_other_material_first_then_the_largest() {
        let entries = vec![
            entry("package", "a", "MIT"),
            entry("package", "b", "MIT OR Apache-2.0"),
            entry("package", "c", "Apache-2.0/MIT"),
            entry("other", "Inter (font)", "OFL-1.1"),
            entry("package", "d", "BSD-3-Clause"),
        ];
        let g = groups(&entries);
        let names: Vec<&str> = g.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, [OTHER_GROUP, "Apache-2.0 OR MIT", "BSD-3-Clause", "MIT"]);
        assert_eq!(g[1].1, [1, 2]);
        assert_eq!(g[0].1, [3]);
    }

    #[test]
    fn a_search_matches_names_and_licenses() {
        let entries = vec![entry("package", "serde_json", "MIT OR Apache-2.0"), entry("package", "json5", "ISC"), entry("package", "serde", "MIT")];
        assert_eq!(matching(&entries, "serde"), [0, 2]);
        assert_eq!(matching(&entries, "JSON"), [1, 0]);
        assert_eq!(matching(&entries, "isc"), [1]);
        assert_eq!(matching(&entries, "serde apache"), [0]);
        assert!(matching(&entries, "  ").is_empty());
    }

    #[test]
    fn the_three_desktop_apps_read_as_one() {
        let all: Vec<String> = ["Docker image", "macOS app", "Windows app", "Linux app", "web UI"].map(String::from).to_vec();
        assert_eq!(ships_summary(&all), "Docker image, desktop app, web UI");
        let apps: Vec<String> = ["macOS app", "Windows app", "Linux app", "web UI"].map(String::from).to_vec();
        assert_eq!(ships_summary(&apps), "Desktop app, web UI");
        let some: Vec<String> = ["macOS app (Intel)", "Linux app"].map(String::from).to_vec();
        assert_eq!(ships_summary(&some), "macOS app (Intel), Linux app");
        assert_eq!(ships_summary(&["web UI".to_string()]), "Web UI");
    }

    #[test]
    fn the_copyright_line_of_a_license() {
        assert_eq!(copyright_of("MIT License\n\nCopyright (c) 2026 The Kozu Group\n\nPermission"), "Copyright (c) 2026 The Kozu Group");
    }
}
