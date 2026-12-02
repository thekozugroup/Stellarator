//! The `repl` format's `$` against Bun Shell's.
//!
//! crates/codemode/tests/bun/fixtures.json holds what real Bun returned, threw and printed for
//! every case of the corpus there (README.md in that folder says how it is written). This test
//! runs the same source through Stellarator: a sample's REPL, its workspace, bash in the sandbox.
//! It compares, for each case:
//!
//! - what the case returned or threw (the error's name, message, exit code, stdout and stderr);
//! - what was printed to stdout and to stderr (the output of commands that were not quiet).
//!
//! Cases that differ are listed, with their cause and what Stellarator gives for each (`stellarator`),
//! in crates/codemode/tests/bun/known-differences.json. The test fails on a difference that is not
//! listed, on a listed case that matches (so the list stays the statement of the gap), and on a
//! listed case whose outcome is not the one recorded (so a listed case cannot change unseen). A
//! recorded text `{"contains": "..."}` matches any text that holds it, for bash's own wording.
//!
//! `BUN_ONLY=<text>` runs the cases whose id contains the text (the list is not checked).
//! Commands need the sandbox: where this computer has none, the test says so and returns.

mod common;

use std::collections::BTreeMap;
use std::time::Duration;

use common::shell_or_skip;
use futures::future::BoxFuture;
use futures::StreamExt;
use serde_json::{json, Map, Value};
use stellarator_codemode::{code_tool, CallAnswer, FileOp, HostError, ReplHost, ReplLimits, ShellResult};
use stellarator_core::schemas::{CodeModeOptions, LiveCode};
use stellarator_engine::repl::{ReplRun, SampleRepl};
use stellarator_engine::tools::Allowed;

const FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../codemode/tests/bun");

fn load(name: &str) -> Value {
    let path = format!("{FOLDER}/{name}");
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))).unwrap()
}

/// A sample's side of a script, without MCP tools.
struct Host<'a>(&'a SampleRepl);

impl ReplHost for Host<'_> {
    fn route(&self, _method: &str) -> Option<(String, String)> {
        None
    }
    fn tool(&self, method: String, _arguments: Option<Map<String, Value>>) -> BoxFuture<'_, CallAnswer> {
        Box::pin(async move { CallAnswer::Thrown(format!("Tool \"{method}\" not found")) })
    }
    fn shell(&self, command: String, env: Vec<(String, String)>, time_left: Duration) -> BoxFuture<'_, Result<ShellResult, HostError>> {
        Box::pin(self.0.shell(command, env, time_left))
    }
    fn file(&self, op: FileOp) -> BoxFuture<'_, Result<String, HostError>> {
        Box::pin(self.0.file(op))
    }
}

/// What the case did in Stellarator, in the fixture's shape: `{value | error, stdout, stderr}`.
async fn run_case(run: &ReplRun, code: &str, values: &Value) -> Value {
    let sample = run.start_sample().await.unwrap();
    // The case's function, called as case.mjs calls it, with the error read the same way.
    let script = format!(
        "const __case = ({code});\nconst __values = {values};\nlet __outcome;\ntry {{\n  __outcome = {{ value: await __case($, __values) }};\n}} catch (e) {{\n  \
         __outcome = {{ error: {{ name: e?.name, message: e?.message, exitCode: e?.exitCode, stdout: e?.stdout?.toString(), stderr: e?.stderr?.toString() }} }};\n}}\n__outcome"
    );
    let host = Host(&sample);
    let e = sample.session().run(&json!({ "code": script }).to_string(), &host, &|_: &LiveCode| {}).await.unwrap();
    let detail = e.detail.expect("the script ran");
    let mut out = match detail.result.as_deref().map(serde_json::from_str::<Value>) {
        Some(Ok(Value::Object(outcome))) => outcome,
        _ => Map::from_iter([("failed".to_string(), json!(detail.error))]),
    };
    out.insert("stdout".into(), json!(detail.stdout.unwrap_or_default()));
    out.insert("stderr".into(), json!(detail.stderr.unwrap_or_default()));
    Value::Object(out)
}

/// `got` is what `want` records: equal, where a text `{"contains": part}` is any text that holds
/// `part`.
fn as_recorded(want: &Value, got: &Value) -> bool {
    match want {
        Value::Object(w) if w.len() == 1 && w.get("contains").is_some_and(Value::is_string) => {
            got.as_str().zip(w["contains"].as_str()).is_some_and(|(text, part)| text.contains(part))
        }
        Value::Object(w) => got.as_object().is_some_and(|g| g.len() == w.len() && w.iter().all(|(k, v)| g.get(k).is_some_and(|gv| as_recorded(v, gv)))),
        Value::Array(w) => got.as_array().is_some_and(|g| g.len() == w.len() && w.iter().zip(g).all(|(a, b)| as_recorded(a, b))),
        _ => want == got,
    }
}

#[test]
fn a_recorded_outcome_matches_only_itself() {
    let want = json!({"value": {"exitCode": 127, "stderr": {"contains": "x: command not found"}}, "stdout": "", "stderr": ""});
    let bash5 = json!({"value": {"exitCode": 127, "stderr": "/bin/bash: line 1: x: command not found\n"}, "stdout": "", "stderr": ""});
    let bash3 = json!({"value": {"exitCode": 127, "stderr": "/bin/bash: x: command not found\n"}, "stdout": "", "stderr": ""});
    assert!(as_recorded(&want, &bash5) && as_recorded(&want, &bash3));
    for other in [
        json!({"value": {"exitCode": 1, "stderr": "/bin/bash: x: command not found\n"}, "stdout": "", "stderr": ""}),
        json!({"value": {"exitCode": 127, "stderr": "bun: command not found: x\n"}, "stdout": "", "stderr": ""}),
        json!({"value": {"exitCode": 127, "stderr": "/bin/bash: x: command not found\n"}, "stdout": "x", "stderr": ""}),
        json!({"value": {"exitCode": 127, "stderr": "command not found", "more": 1}, "stdout": "", "stderr": ""}),
        json!({"error": {"name": "Error"}, "stdout": "", "stderr": ""}),
    ] {
        assert!(!as_recorded(&want, &other), "{other}");
    }
    assert!(as_recorded(&json!({"value": [239, 191, 189]}), &json!({"value": [239, 191, 189]})));
    assert!(!as_recorded(&json!({"value": [239, 191, 189]}), &json!({"value": [255]})));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_dollar_of_the_repl_answers_as_buns_does() {
    if !shell_or_skip("the_dollar_of_the_repl_answers_as_buns_does") {
        return;
    }
    let fixtures = load("fixtures.json");
    let known = load("known-differences.json");
    let only = std::env::var("BUN_ONLY").ok();
    let options: CodeModeOptions = serde_json::from_value(json!({"format": "repl"})).unwrap();
    let built = code_tool(&[], &options).unwrap();
    let limits = ReplLimits { timeout: Duration::from_secs(30), memory_bytes: 128 << 20, budget: None, store_chars: 100_000 };
    let run = ReplRun::open(&built.snapshot, &options, limits, Allowed { shell: true, shell_network: true, ..Allowed::default() }).await.unwrap();

    // The cause each listed case is under.
    let mut failures: Vec<String> = Vec::new();
    let mut listed: BTreeMap<String, String> = BTreeMap::new();
    // What Stellarator gives for each listed case, as recorded.
    let mut recorded: BTreeMap<String, Value> = BTreeMap::new();
    for cause in known["causes"].as_array().unwrap() {
        let outcomes = cause.get("stellarator").and_then(Value::as_object).cloned().unwrap_or_default();
        for id in cause["cases"].as_array().unwrap() {
            let id = id.as_str().unwrap();
            if let Some(first) = listed.insert(id.to_string(), cause["id"].as_str().unwrap().to_string()) {
                failures.push(format!("{id}: listed under two causes ({first} and {})", cause["id"]));
            }
            match outcomes.get(id) {
                Some(outcome) => {
                    recorded.insert(id.to_string(), outcome.clone());
                }
                None => failures.push(format!("{id}: listed under \"{}\" without the outcome Stellarator gives (`stellarator`)", cause["id"])),
            }
        }
        for id in outcomes.keys().filter(|id| !cause["cases"].as_array().unwrap().iter().any(|c| c == *id)) {
            failures.push(format!("{id}: has an outcome under \"{}\" but is not one of its cases", cause["id"]));
        }
    }
    let cases: Vec<&Value> =
        fixtures["cases"].as_array().unwrap().iter().filter(|c| only.as_deref().is_none_or(|o| c["id"].as_str().unwrap().contains(o))).collect();
    // A case's source is ASCII (corpus.mjs says why): what it runs is what it reads as.
    for case in &cases {
        if !case["code"].as_str().unwrap().is_ascii() {
            failures.push(format!("{}: its code has a character that is not ASCII; write it as an escape in corpus.mjs", case["id"]));
        }
    }
    let (run, values) = (&run, &fixtures["values"]);
    let results: Vec<(String, Value, Value)> = futures::stream::iter(cases.iter().map(|case| async move {
        let ours = run_case(run, case["code"].as_str().unwrap(), values).await;
        (case["id"].as_str().unwrap().to_string(), case["bun"].clone(), ours)
    }))
    .buffer_unordered(8)
    .collect()
    .await;

    let (mut matching, mut differing) = (0, 0);
    for (id, bun, ours) in &results {
        let cause = listed.get(id);
        if bun == ours {
            matching += 1;
            if let Some(cause) = cause.filter(|_| only.is_none()) {
                failures.push(format!("{id}: listed under \"{cause}\" in known-differences.json, but it matches now. Remove it from the list."));
            }
            continue;
        }
        differing += 1;
        if cause.is_none() {
            failures.push(format!("{id}: differs, and the case is not in known-differences.json\n  Bun:         {bun}\n  Stellarator: {ours}"));
        }
        // A listed case differs as recorded, not in some other way.
        if let Some(want) = recorded.get(id).filter(|want| !as_recorded(want, ours)) {
            failures.push(format!(
                "{id}: listed in known-differences.json, but Stellarator no longer gives what is recorded there\n  Recorded:    {want}\n  Stellarator: {ours}"
            ));
        }
    }
    if only.is_none() {
        let ids: Vec<&str> = results.iter().map(|(id, _, _)| id.as_str()).collect();
        for id in listed.keys().filter(|id| !ids.contains(&id.as_str())) {
            failures.push(format!("{id}: listed in known-differences.json, but the fixtures have no such case"));
        }
    }
    let summary = format!(
        "Bun {}: {} cases, {matching} the same, {differing} differ",
        fixtures["source"]["bun"].as_str().unwrap_or("?"),
        results.len()
    );
    println!("{summary}");
    assert!(failures.is_empty(), "{} problems:\n\n{}\n\n{summary}", failures.len(), failures.join("\n\n"));
}
