//! Third-party notices: THIRD-PARTY-NOTICES.md, compressed into the binary by build.rs, and
//! Stellarator's own LICENSE.
//!
//! - `stellarator-server notices` prints the file ([`text`]).
//! - `GET /api/notices` answers its packages and other items, and the titles of its license texts;
//!   `GET /api/notices/texts/{id}` answers one text. The app's About page (Settings) reads them,
//!   in the desktop app through the in-process router and in the web UI over HTTP.
//!
//! The file is decompressed and read the first time it is asked for, and kept.
//!
//! [`parse`] reads the layout tools/notices/notices.py writes: `## Packages` and `## Other
//! third-party material` hold one `### <title>` per item with `- Key: value` lines (copyright lines
//! as a nested list, free text with Markdown's backslash escapes); `## License texts` holds
//! `### Text <n>: <title>` with the text in a fence of four or more backticks.

use std::io::Read as _;
use std::sync::OnceLock;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use stellarator_core::schemas::{NoticeEntry, NoticeText, NoticeTextInfo, NoticeTextRef, NoticesOut};
use stellarator_core::ApiError;

use crate::routes::P;
use crate::AppState;

static COMPRESSED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/THIRD-PARTY-NOTICES.md.deflate"));

/// Stellarator's LICENSE.
pub const LICENSE: &str = include_str!("../../../LICENSE");

/// THIRD-PARTY-NOTICES.md.
pub fn text() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| {
        let mut out = String::new();
        flate2::read::DeflateDecoder::new(COMPRESSED)
            .read_to_string(&mut out)
            .expect("the notices build.rs compressed");
        out
    })
}

/// The size of THIRD-PARTY-NOTICES.md in the binary, compressed.
pub fn compressed_len() -> usize {
    COMPRESSED.len()
}

/// The file, read.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Parsed {
    pub entries: Vec<NoticeEntry>,
    pub texts: Vec<NoticeText>,
}

fn parsed() -> &'static Parsed {
    static PARSED: OnceLock<Parsed> = OnceLock::new();
    PARSED.get_or_init(|| parse(text()))
}

/// Reads the items and the texts of a notices file. Lines it does not know are skipped.
pub fn parse(file: &str) -> Parsed {
    let mut out = Parsed::default();
    let mut section = "";
    let mut entry: Option<NoticeEntry> = None;
    let mut in_copyright = false;
    let mut lines = file.lines();
    while let Some(line) = lines.next() {
        if let Some(heading) = line.strip_prefix("## ") {
            out.entries.extend(entry.take());
            section = match heading.trim() {
                "Packages" => "package",
                "Other third-party material" => "other",
                "License texts" => "texts",
                _ => "",
            };
            continue;
        }
        match section {
            "package" | "other" => {
                if let Some(title) = line.strip_prefix("### ") {
                    out.entries.extend(entry.take());
                    let title = title.trim();
                    let (name, version) = match (section, title.rsplit_once(' ')) {
                        ("package", Some((n, v))) => (n.to_string(), v.to_string()),
                        _ => (title.to_string(), String::new()),
                    };
                    entry = Some(NoticeEntry {
                        kind: section.to_string(),
                        name,
                        version,
                        license: String::new(),
                        ships_in: Vec::new(),
                        authors: None,
                        copyright: Vec::new(),
                        location: None,
                        source: None,
                        note: None,
                        texts: Vec::new(),
                    });
                    in_copyright = false;
                    continue;
                }
                let Some(e) = entry.as_mut() else { continue };
                if let Some(item) = line.strip_prefix("  - ") {
                    if in_copyright {
                        e.copyright.push(unescape(item.trim()));
                    }
                    continue;
                }
                in_copyright = false;
                let Some((key, value)) = line.strip_prefix("- ").and_then(|l| l.split_once(':')) else { continue };
                let value = value.trim();
                match key {
                    "License" => e.license = unescape(value),
                    "Ships in" => e.ships_in = value.split(", ").map(str::to_string).collect(),
                    "Authors" => e.authors = Some(unescape(value)),
                    "Where" => e.location = Some(unescape(value)),
                    "Source" => e.source = Some(value.trim_start_matches('<').trim_end_matches('>').to_string()),
                    "Note" => e.note = Some(unescape(value)),
                    "Copyright" => in_copyright = true,
                    "Texts" => e.texts = text_refs(value),
                    _ => {}
                }
            }
            "texts" => {
                let Some(heading) = line.strip_prefix("### Text ") else { continue };
                let Some((id, title)) = heading.split_once(": ") else { continue };
                let Ok(id) = id.parse::<u32>() else { continue };
                // The fence: four or more backticks, then `text`.
                let fence = loop {
                    match lines.next() {
                        Some(l) if l.starts_with("````") => break Some(l.trim_end_matches("text").to_string()),
                        Some(_) => continue,
                        None => break None,
                    }
                };
                let Some(fence) = fence else { break };
                let mut body: Vec<&str> = Vec::new();
                for l in lines.by_ref() {
                    if l == fence {
                        break;
                    }
                    body.push(l);
                }
                out.texts.push(NoticeText { id, title: title.trim().to_string(), body: body.join("\n") });
            }
            _ => {}
        }
    }
    out.entries.extend(entry);
    out
}

/// `[Text 12](#text-12-mit-license) (`LICENSE-MIT`), [Text 3](...) (`UNLICENSE`)`.
fn text_refs(value: &str) -> Vec<NoticeTextRef> {
    let mut refs = Vec::new();
    let mut rest = value;
    while let Some(start) = rest.find("[Text ") {
        rest = &rest[start + 6..];
        let Some(end) = rest.find(']') else { break };
        let Ok(id) = rest[..end].parse::<u32>() else { continue };
        rest = &rest[end..];
        let file = match (rest.find("(`"), rest.find("[Text ")) {
            (Some(open), next) if next.is_none_or(|n| open < n) => {
                let after = &rest[open + 2..];
                after.find("`)").map(|close| after[..close].to_string()).unwrap_or_default()
            }
            _ => String::new(),
        };
        refs.push(NoticeTextRef { id, file });
    }
    refs
}

/// Markdown's backslash escapes undone: `\<` is `<`.
fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(next) = chars.next() {
                out.push(next);
                continue;
            }
        }
        out.push(c);
    }
    out
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/notices", get(index))
        .route("/api/notices/texts/{id}", get(one_text))
}

async fn index(State(state): State<AppState>) -> Json<NoticesOut> {
    let parsed = parsed();
    Json(NoticesOut {
        version: state.ctx.config.version.to_string(),
        license: "MIT".into(),
        license_text: LICENSE.to_string(),
        entries: parsed.entries.clone(),
        texts: parsed.texts.iter().map(|t| NoticeTextInfo { id: t.id, title: t.title.clone() }).collect(),
    })
}

async fn one_text(P(id): P<u32>) -> Result<Json<NoticeText>, ApiError> {
    parsed()
        .texts
        .iter()
        .find(|t| t.id == id)
        .cloned()
        .map(Json)
        .ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "No license text has this id."))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "# Third-party notices

Intro.

## What ships

| a | b |

## Packages

### aho-corasick 1.1.5

- License: Unlicense OR MIT
- Ships in: Docker image, macOS app, web UI
- Authors: Andrew Gallant \\<jamslam@gmail.com\\>
- Copyright:
  - Copyright (c) 2015 Andrew Gallant
- Texts: [Text 2](#text-2-mit-license) (`LICENSE-MIT`), [Text 1](#text-1-the-unlicense) (`UNLICENSE`)

### option-ext 0.2.0

- License: MPL-2.0
- Ships in: Linux app
- Source: <https://crates.io/crates/option-ext/0.2.0>
- Note: Source code: https://static.crates.io/crates/option-ext/option-ext-0.2.0.crate
- Texts: [Text 1](#text-1-the-unlicense) (`LICENSE.md`)

## Other third-party material

### Inter (font)

- License: OFL-1.1
- Ships in: macOS app, web UI
- Where: app/assets/fonts/Inter-\\*.ttf
- Texts: [Text 2](#text-2-mit-license) (`Inter-LICENSE.txt`)

## Files left out

- something

## License texts

### Text 1: The Unlicense

Used by: aho-corasick 1.1.5

````text
This is free and unencumbered software.

```
not the end
```
````

### Text 2: MIT License

Used by: aho-corasick 1.1.5

`````text
Permission is hereby granted.
`````
";

    #[test]
    fn reads_the_items_and_the_texts() {
        let p = parse(SAMPLE);
        assert_eq!(p.entries.len(), 3);
        let a = &p.entries[0];
        assert_eq!((a.kind.as_str(), a.name.as_str(), a.version.as_str()), ("package", "aho-corasick", "1.1.5"));
        assert_eq!(a.license, "Unlicense OR MIT");
        assert_eq!(a.ships_in, vec!["Docker image", "macOS app", "web UI"]);
        assert_eq!(a.authors.as_deref(), Some("Andrew Gallant <jamslam@gmail.com>"));
        assert_eq!(a.copyright, vec!["Copyright (c) 2015 Andrew Gallant"]);
        assert_eq!(
            a.texts,
            vec![NoticeTextRef { id: 2, file: "LICENSE-MIT".into() }, NoticeTextRef { id: 1, file: "UNLICENSE".into() }]
        );
        let o = &p.entries[1];
        assert_eq!(o.source.as_deref(), Some("https://crates.io/crates/option-ext/0.2.0"));
        assert!(o.note.as_deref().unwrap().starts_with("Source code: "));
        let inter = &p.entries[2];
        assert_eq!((inter.kind.as_str(), inter.name.as_str(), inter.version.as_str()), ("other", "Inter (font)", ""));
        assert_eq!(inter.location.as_deref(), Some("app/assets/fonts/Inter-*.ttf"));
        assert_eq!(p.texts.len(), 2);
        assert_eq!(p.texts[0].title, "The Unlicense");
        assert_eq!(p.texts[0].body, "This is free and unencumbered software.\n\n```\nnot the end\n```");
        assert_eq!((p.texts[1].id, p.texts[1].body.as_str()), (2, "Permission is hereby granted."));
    }

    /// The file in the binary reads whole: every item has a license, ships somewhere and has
    /// texts, and every text it names is there with a body.
    #[test]
    fn the_embedded_file_reads_whole() {
        let p = parse(text());
        let packages = p.entries.iter().filter(|e| e.kind == "package").count();
        assert!(packages > 300, "{packages} packages");
        assert!(p.entries.iter().any(|e| e.kind == "other" && e.name.starts_with("Inter")));
        assert!(p.entries.iter().any(|e| e.name == "serde"));
        let ids: std::collections::HashSet<u32> = p.texts.iter().map(|t| t.id).collect();
        assert_eq!(ids.len(), p.texts.len(), "text ids are unique");
        for e in &p.entries {
            assert!(!e.license.is_empty() && !e.ships_in.is_empty() && !e.texts.is_empty(), "{e:?}");
            for r in &e.texts {
                assert!(ids.contains(&r.id), "{} {} names text {}", e.name, e.version, r.id);
                assert!(!r.file.is_empty(), "{} {}", e.name, e.version);
            }
        }
        for t in &p.texts {
            assert!(!t.title.is_empty() && !t.body.trim().is_empty(), "text {}", t.id);
        }
        assert!(compressed_len() * 3 < text().len());
    }
}
