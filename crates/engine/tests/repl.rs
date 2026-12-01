//! Runs in the `repl` format, end to end: the mock model writes scripts for the `REPL` tool
//! (crates/mock, `mock-tools` given that tool), each sample gets a workspace and a JavaScript
//! context of its own, shell commands run with bash in the sandbox of crates/shell, the file
//! helpers stay in the workspace, and `tools` reaches the mock's MCP server.
//!
//! The tests that run commands need the sandbox. Where this computer has none (Windows, Linux
//! before 6.2) they print `SKIPPED <test>: ...` and return; the tests of runs without a shell,
//! and of runs that are refused, run everywhere.

mod common;

use std::path::Path;

use axum::http::StatusCode;
use common::{assert_counters_match, env, env_allowing_shell, i, s, shell_or_skip, Env};
use serde_json::{json, Value};
use stellarator_codemode::{code_tool, ReplLimits};
use stellarator_core::schemas::CodeModeOptions;
use stellarator_core::time;
use stellarator_engine::repl::ReplRun;

async fn mcp_server(e: &Env, name: &str) -> i64 {
    let now = time::now_db();
    let url = e.mock.trim_end_matches("/v1").to_string() + "/mcp";
    sqlx::query("INSERT INTO mcp_servers (name, transport, url, created_at, updated_at) VALUES (?, 'http', ?, ?, ?)")
        .bind(name)
        .bind(url)
        .bind(&now)
        .bind(&now)
        .execute(&e.db)
        .await
        .unwrap()
        .last_insert_rowid()
}

async fn prompts(e: &Env, list: &[&str]) -> i64 {
    let list: Vec<String> = list.iter().map(|p| p.to_string()).collect();
    let n = list.len() as i64;
    e.make_prompt_set_with(n, "REPL prompts", "ready", move |k| json!([{"role": "user", "content": list[k as usize]}])).await
}

async fn samples(e: &Env, rid: i64) -> Vec<Value> {
    let page = e.get(&format!("/api/runs/{rid}/samples?limit=100")).await;
    let mut out = Vec::new();
    for item in page["items"].as_array().unwrap() {
        out.push(e.get(&format!("/api/samples/{}", i(&item["id"]))).await);
    }
    out.sort_by_key(|x| i(&x["prompt_idx"]));
    out
}

fn roles(trace: &Value) -> Vec<&str> {
    trace.as_array().unwrap().iter().map(|m| s(&m["role"])).collect()
}

/// A tool message's content, the JSON the model saw.
fn seen(tool: &Value) -> Value {
    serde_json::from_str(s(&tool["content"])).unwrap_or_else(|e| panic!("{e}: {tool}"))
}

/// One finished run of scripts given in the prompts (`repl:script`), one sample per script list.
async fn run_scripts(e: &Env, code: Value, scripts: &[&str]) -> Vec<Value> {
    let ep = e.make_endpoint(&e.mock, "Mock").await;
    let list: Vec<String> = scripts.iter().map(|script| format!("repl:script\n{script}")).collect();
    let refs: Vec<&str> = list.iter().map(String::as_str).collect();
    let ps = prompts(e, &refs).await;
    let run = e.start_run(ep, ps, "mock-tools", 4, json!({"tools": {"mode": "code", "code": code}})).await;
    let rid = i(&run["id"]);
    let run = e.wait_for(rid, |x| x["status"] == "completed", 120.0).await;
    assert_eq!((i(&run["done"]), i(&run["failed"])), (scripts.len() as i64, 0), "{run}");
    samples(e, rid).await
}

/// A project folder for a template: one source file with a retry limit, and a script.
fn project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("src")).unwrap();
    std::fs::write(dir.path().join("src/retry.js"), "export const retryPolicy = { maxAttempts: 3, backoffMs: 200 };\n").unwrap();
    std::fs::write(dir.path().join("README.md"), "# Demo\n\nA small project.\n").unwrap();
    dir
}

fn path_text(path: &Path) -> String {
    path.to_str().unwrap().to_string()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_repl_run_with_a_shell_and_a_template_records_what_the_model_saw_and_what_ran() {
    if !shell_or_skip("a_repl_run_with_a_shell_and_a_template_records_what_the_model_saw_and_what_ran") {
        return;
    }
    let e = env_allowing_shell().await;
    let ep = e.make_endpoint(&e.mock, "Mock").await;
    let srv = mcp_server(&e, "mock").await;
    let template = project();
    let ps = prompts(
        &e,
        &[
            "tide tables repl:shell",
            "List it repl:nothrow",
            "Write and edit repl:edit",
            "Raise the retry limit repl:example",
            "Tide tables repl:tool",
            "Tides repl:loop",
            "Break it repl:throw",
            "Count repl:state",
            "Bad input badargs repl:shell",
        ],
    )
    .await;
    let params = json!({"tools": {"servers": [{"server_id": srv, "tools": ["lookup", "add", "fail"]}], "mode": "code",
        "code": {"format": "repl", "workspace_template": path_text(template.path())}}});
    let run = e.start_run(ep, ps, "mock-tools", 4, params).await;
    let rid = i(&run["id"]);

    // The snapshot: the one tool, its description for this run, and the methods' MCP tools.
    let snap = &run["tools"];
    assert_eq!(snap["mode"], "code");
    let defs = snap["definitions"].as_array().unwrap();
    assert_eq!(defs.len(), 1);
    let f = &defs[0]["function"];
    assert_eq!(f["name"], "REPL");
    assert_eq!(
        f["parameters"],
        json!({"type": "object", "properties": {"code": {"type": "string", "description": "The JavaScript to run"}},
               "required": ["code"], "additionalProperties": false})
    );
    let description = s(&f["description"]);
    assert!(description.starts_with("Run JavaScript in a REPL.\n\n`code` is a script."), "{description}");
    for part in ["Shell: $`command`", "Commands have no network.", "`await edit(path, oldText, newText)`", "It starts as a copy of a project folder.", "stopped after 60 seconds"] {
        assert!(description.contains(part), "{part}: {description}");
    }
    assert!(description.contains("\ndeclare const tools: {\n\t/**\n\t * Look up a term in the reference catalog and return what it says.\n\t * @param input.query - The term to look up.\n\t */\n\tmcp__mock__lookup: (input: "), "{description}");
    let code = &snap["code"];
    assert_eq!((code["tool_name"].clone(), code["format"].clone(), code["kind"].clone()), (json!("REPL"), json!("Stellarator REPL 1"), json!("repl")));
    assert_eq!(code["namespaces"][0]["name"], "tools");
    assert_eq!(code["namespaces"][0]["methods"][1], json!({"name": "mcp__mock__add", "server_id": srv, "server": "mock", "tool": "add"}));
    assert_eq!(snap["servers"][0]["tools"][0], json!({"name": "tools.mcp__mock__lookup", "server_tool": "lookup"}));
    assert_eq!(run["params"]["tools"]["code"]["tool_name"], "REPL");

    let run = e.wait_for(rid, |x| x["status"] == "completed", 120.0).await;
    assert_eq!((i(&run["done"]), i(&run["failed"]), i(&run["truncated"])), (9, 0, 0), "{run}");
    assert_counters_match(&run, &e.truth(rid).await);
    let all = samples(&e, rid).await;
    // One execution per script: the state sample has two.
    assert_eq!(i(&run["tool_calls"]), 10);
    let inner: i64 = all.iter().map(|x| i(&x["inner_tool_calls"])).sum();
    assert_eq!(i(&run["inner_tool_calls"]), inner);
    for x in &all {
        let trace = &x["trace"];
        assert_eq!(trace[0]["tool_calls"][0]["name"], "REPL");
        assert_eq!((trace[1]["name"].clone(), trace[1]["server"].clone()), (json!("REPL"), json!("")));
        assert!(s(&x["response"]).starts_with("Using the tool results: "), "{}", x["response"]);
        let counted: i64 = trace.as_array().unwrap().iter().filter_map(|m| m.get("code")).map(|c| c["calls"].as_array().unwrap().len() as i64).sum();
        assert_eq!(i(&x["inner_tool_calls"]), counted);
    }
    let tool = |k: usize| &all[k]["trace"][1];
    let code_of = |k: usize| &all[k]["trace"][1]["code"];

    // shell: a command's captured output is the result, and not in stdout.
    assert_eq!(seen(tool(0)), json!({"result": "tide tables", "stdout": "", "stderr": "", "toolsUsed": ["Bash"]}));
    assert_eq!(tool(0)["content"], r#"{"result":"tide tables","stdout":"","stderr":"","toolsUsed":["Bash"]}"#);
    let c = code_of(0);
    assert_eq!((c["status"].clone(), c["code"].clone()), (json!("ok"), json!("const out = await $`echo tide tables`.text();\nout.trim()")));
    let call = &c["calls"][0];
    assert_eq!((call["kind"].clone(), call["method"].clone(), call["tool"].clone(), call["server"].clone()), (json!("shell"), json!("$"), json!("Bash"), json!("")));
    assert_eq!(call["arguments"], json!({"command": "echo tide tables"}));
    assert_eq!(call["shell"], json!({"exit_code": 0, "stdout": "tide tables\n", "stderr": "", "timed_out": false}));
    assert_eq!((call["result"].clone(), call["is_error"].clone()), (json!("tide tables\n"), json!(false)));
    assert_eq!((c["stdout"].clone(), c["stderr"].clone(), c["result"].clone(), c["logs"].clone()), (json!(""), json!(""), json!("\"tide tables\""), json!([])));

    // nothrow: the failing command's exit code and stderr, as values.
    let v = seen(tool(1));
    assert!(v["result"]["exitCode"].as_i64().unwrap() > 0, "{v}");
    assert!(s(&v["result"]["stderr"]).contains("no-such-file.txt"), "{v}");
    assert_eq!((tool(1)["is_error"].clone(), code_of(1)["calls"][0]["is_error"].clone()), (json!(false), json!(true)));

    // edit: the three helpers, in the sample's workspace.
    assert_eq!(seen(tool(2)), json!({"result": "maxAttempts: 5", "stdout": "", "stderr": "", "toolsUsed": ["Write", "Edit", "Read"]}));
    let kinds: Vec<&str> = code_of(2)["calls"].as_array().unwrap().iter().map(|c| s(&c["kind"])).collect();
    assert_eq!(kinds, ["write", "edit", "read"]);
    assert_eq!(code_of(2)["calls"][1]["arguments"], json!({"path": "notes/retry.txt", "old_text": "maxAttempts: 3", "new_text": "maxAttempts: 5"}));

    // The page's example, on the template: a command finds the file, edit changes it, and the
    // promise in the returned object is resolved.
    let v = seen(tool(3));
    assert_eq!(v["result"], json!({"edited": "./src/retry.js", "check": {"stdout": "1\n", "stderr": "", "exitCode": 0}}), "{v}");
    assert_eq!((v["stdout"].clone(), v["toolsUsed"].clone()), (json!(""), json!(["Bash", "Edit"])));
    let calls = code_of(3)["calls"].as_array().unwrap();
    assert_eq!(calls[0]["arguments"], json!({"command": "grep -rl \"maxAttempts: 3\" ."}));
    assert_eq!(calls[2]["arguments"], json!({"command": "grep -c \"maxAttempts: 5\" ./src/retry.js"}));
    // The template itself is untouched: each sample edits its own copy.
    assert!(std::fs::read_to_string(template.path().join("src/retry.js")).unwrap().contains("maxAttempts: 3"));

    // tool and loop: the MCP tools under Claude Code's names.
    assert_eq!(seen(tool(4)), json!({"result": "Catalog entry for \"Tide tables\": filed under section 5, last reviewed in 2026.", "stdout": "", "stderr": "", "toolsUsed": ["mcp__mock__lookup"]}));
    let call = &code_of(4)["calls"][0];
    assert_eq!((call["method"].clone(), call["server"].clone(), call["tool"].clone(), call.get("kind")), (json!("tools.mcp__mock__lookup"), json!("mock"), json!("lookup"), None));
    let v = seen(tool(5));
    assert_eq!((v["result"].as_array().unwrap().len(), v["stdout"].clone()), (2, json!("looked up 2\n")));
    assert_eq!(code_of(5)["calls"].as_array().unwrap().len(), 2);

    // throw: the error, what was printed before it, and no result.
    assert_eq!(seen(tool(6)), json!({"stdout": "before the error\n", "stderr": "", "toolsUsed": [], "error": "Error: This script fails on purpose. (line 2)"}));
    assert_eq!((tool(6)["is_error"].clone(), code_of(6)["status"].clone()), (json!(true), json!("error")));

    // state: the second script uses what the first declared.
    let trace = &all[7]["trace"];
    assert_eq!(roles(trace), ["assistant", "tool", "assistant", "tool", "assistant"]);
    assert_eq!(seen(&trace[1])["result"], 41);
    assert_eq!(seen(&trace[3])["result"], json!({"counter": 42, "label": "kept"}));
    assert_eq!(i(&all[7]["tool_calls"]), 2);

    // Bad input: answered in the tool's own JSON, and nothing ran.
    let v = seen(tool(8));
    assert!(s(&v["error"]).starts_with("The input must be a JSON object with one string, `code`: the arguments are not valid JSON"), "{v}");
    assert!(tool(8).get("code").is_none());
    assert_eq!(tool(8)["is_error"], true);
}

async fn wait_until(check: impl Fn() -> bool, seconds: f64) -> bool {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs_f64(seconds);
    loop {
        if check() {
            return true;
        }
        if std::time::Instant::now() > deadline {
            return false;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_repl_run_without_a_shell_uses_the_helpers_and_the_tools() {
    // No command runs here: this test runs on every platform, in a server's default settings.
    let e = env().await;
    let ep = e.make_endpoint(&e.mock, "Mock").await;
    let srv = mcp_server(&e, "mock-docs").await;
    let ps = prompts(&e, &["Tide tables repl:tool", "Tides repl:loop", "Write and edit repl:edit", "Count repl:state", "Break it repl:throw", "repl:script\ntypeof $ + ' ' + typeof read"]).await;
    let params = json!({"tools": {"servers": [{"server_id": srv, "tools": ["lookup", "add"]}], "mode": "code",
        "code": {"format": "repl", "shell": false, "tool_name": "js"}}});
    let run = e.start_run(ep, ps, "mock-tools", 4, params).await;
    let rid = i(&run["id"]);
    let description = s(&run["tools"]["definitions"][0]["function"]["description"]);
    assert_eq!(run["tools"]["definitions"][0]["function"]["name"], "js");
    assert!(!description.contains("$`") && !description.contains("network") && description.contains("It starts empty. The file helpers cannot leave it."), "{description}");
    assert!(description.contains("\tmcp__mock_docs__lookup: (input: "), "{description}");
    assert_eq!(run["params"]["tools"]["code"]["shell"], false);
    let run = e.wait_for(rid, |x| x["status"] == "completed", 120.0).await;
    assert_eq!((i(&run["done"]), i(&run["failed"])), (6, 0), "{run}");
    assert_counters_match(&run, &e.truth(rid).await);
    let all = samples(&e, rid).await;
    let tool = |k: usize| &all[k]["trace"][1];
    assert_eq!(seen(tool(0))["toolsUsed"], json!(["mcp__mock_docs__lookup"]));
    assert_eq!(tool(0)["code"]["calls"][0]["tool"], "lookup");
    assert_eq!(seen(tool(1))["stdout"], "looked up 2\n");
    assert_eq!(seen(tool(2)), json!({"result": "maxAttempts: 5", "stdout": "", "stderr": "", "toolsUsed": ["Write", "Edit", "Read"]}));
    assert_eq!(seen(&all[3]["trace"][3])["result"], json!({"counter": 42, "label": "kept"}));
    assert_eq!(seen(tool(4))["error"], "Error: This script fails on purpose. (line 2)");
    assert_eq!(seen(tool(5))["result"], "undefined function");
    // Shell commands, file helper calls and MCP calls are counted together.
    assert_eq!(i(&all[2]["inner_tool_calls"]), 3);
    assert_eq!(i(&run["inner_tool_calls"]), 1 + 2 + 3);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_repl_run_needs_no_mcp_server() {
    let e = env().await;
    let all = run_scripts(
        &e,
        json!({"format": "repl", "shell": false}),
        &[
            "await write('a/b.txt', 'one\\n');\nawait edit('a/b.txt', 'one', 'two');\n[await read('a/b.txt'), typeof tools]",
            // What the helpers refuse, in the words a script reads.
            "await write('a/b.txt', 'one one');\nconst errors = [];\nconst attempts = [() => read('missing.txt'), () => read('../outside.txt'), () => edit('a/b.txt', 'zzz', 'y'), () => edit('a/b.txt', 'one', 'y'), () => write('big.txt', 'x'.repeat(1048577))];\nfor (const attempt of attempts) {\n  try { await attempt() } catch (e) { errors.push(e.message) }\n}\nerrors",
        ],
    )
    .await;
    assert_eq!(seen(&all[0]["trace"][1])["result"], json!(["two\n", "undefined"]));
    let errors = seen(&all[1]["trace"][1])["result"].clone();
    // The first is the operating system's sentence, without its error number.
    assert!(s(&errors[0]).starts_with("missing.txt: ") && !s(&errors[0]).contains("os error"), "{errors}");
    if cfg!(unix) {
        assert_eq!(errors[0], "missing.txt: No such file or directory");
    }
    assert_eq!(
        errors.as_array().unwrap()[1..],
        [
            json!("../outside.txt is outside the workspace"),
            json!("The text to replace was not found in a/b.txt"),
            json!("The text to replace is in a/b.txt 2 times; it must be there once"),
            json!("The content for big.txt is 1048577 bytes; the limit is 1048576"),
        ]
    );
    let run = e.run(i(&all[0]["run_id"])).await;
    assert_eq!((run["tools"]["servers"].clone(), run["tools"]["code"]["namespaces"].clone()), (json!([]), json!([])));
    assert!(!s(&run["tools"]["definitions"][0]["function"]["description"]).contains("`tools`"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn repl_runs_that_could_not_start_are_refused() {
    let e = env().await;
    let ep = e.make_endpoint(&e.mock, "Mock").await;
    let ps = prompts(&e, &["a"]).await;
    let create = |code: Value| json!({"endpoint_id": ep, "model": "mock-tools", "prompt_set_id": ps, "concurrency": 1, "params": {"tools": {"mode": "code", "code": code}}});
    // Server mode without the operator's opt-in: no shell, no template.
    let (status, body) = e.post("/api/runs", create(json!({"format": "repl"}))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    assert!(s(&body["detail"]).starts_with("Shell commands run on this machine, so the shell is off in server mode") && s(&body["detail"]).contains("STELLARATOR_ALLOW_SHELL=1"), "{body}");
    let template = project();
    let (status, body) = e.post("/api/runs", create(json!({"format": "repl", "shell": false, "workspace_template": path_text(template.path())}))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    assert!(s(&body["detail"]).starts_with("A workspace template is a folder of this machine"), "{body}");
    // Nothing to offer.
    let nothing = json!({"format": "repl", "shell": false, "helpers": {"read": false, "write": false, "edit": false}});
    let (status, body) = e.post("/api/runs", create(nothing)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(s(&body["fields"]["params.tools.code"]).starts_with("This run would give the model nothing to use"), "{body}");
    // Settings that are not usable.
    for (code, field, message) in [
        (json!({"format": "repl", "shell": false, "tool_pattern": "mcp__{server}"}), "params.tools.code.tool_pattern", "The pattern must contain {tool}, for example mcp__{server}__{tool}."),
        (json!({"format": "repl", "shell": false, "network": true}), "params.tools.code.network", "The network setting is for shell commands. Turn the shell on, or leave it out."),
        (json!({"format": "repl", "shell": false, "workspace_template": "relative/path"}), "params.tools.code.workspace_template", "Give the folder's full path, for example /srv/projects/demo."),
        (json!({"format": "repl", "shell": false, "namespaces": "codemode"}), "params.tools.code.namespaces", "The repl format puts every MCP tool under `tools`. Leave namespaces out."),
        (json!({"format": "code_tool", "shell": false}), "params.tools.code.shell", "The shell setting belongs to the repl format. Set format to \"repl\", or leave it out."),
        (json!({"format": "runtime", "helpers": {"edit": false}}), "params.tools.code.helpers", "The helpers setting belongs to the repl format. Set format to \"repl\", or leave it out."),
        (json!({"format": "code_tool", "workspace_template": "/srv/x"}), "params.tools.code.workspace_template", "A workspace template belongs to the repl format. Set format to \"repl\", or leave it out."),
    ] {
        let (status, body) = e.post("/api/runs", create(code.clone())).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{code}: {body}");
        assert_eq!(body["fields"][field], message, "{code}: {body}");
    }
    // A run in another format still needs a server.
    let (status, body) = e.post("/api/runs", create(json!({"format": "code_tool"}))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["fields"]["params.tools.servers"], "Pick at least one MCP server, or turn tools off.");

    // With the opt-in: a template that is not there, and the shell where it cannot run.
    let e = env_allowing_shell().await;
    let ep = e.make_endpoint(&e.mock, "Mock").await;
    let ps = prompts(&e, &["repl:script\n1 + 1"]).await;
    let create = |code: Value| json!({"endpoint_id": ep, "model": "mock-tools", "prompt_set_id": ps, "concurrency": 1, "params": {"tools": {"mode": "code", "code": code}}});
    let gone = template.path().join("not-there");
    let (status, body) = e.post("/api/runs", create(json!({"format": "repl", "shell": false, "workspace_template": path_text(&gone)}))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(s(&body["fields"]["params.tools.code.workspace_template"]).starts_with("This folder does not exist on the computer that runs Stellarator."), "{body}");
    let (status, body) = e.post("/api/runs", create(json!({"format": "repl"}))).await;
    let support = stellarator_shell::support();
    if support.available {
        assert_eq!(status, StatusCode::CREATED, "{body}");
        e.wait_for(i(&body["id"]), |x| x["status"] == "completed", 60.0).await;
    } else {
        // Where commands cannot run: the crate's reason, and the ways out.
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
        let message = s(&body["fields"]["params.tools.code.shell"]);
        assert!(message.starts_with("Shell commands cannot run on this computer: "), "{message}");
        assert!(message.contains(support.reason.as_deref().unwrap()), "{message}");
        assert!(message.ends_with("Turn the shell off (the file helpers and MCP tools still work), or run Stellarator on macOS, on Linux 6.2 or later, or in the Docker image on such a host."), "{message}");
        // Without the shell the same run is created, with its file helpers.
        let (status, body) = e.post("/api/runs", create(json!({"format": "repl", "shell": false}))).await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        e.wait_for(i(&body["id"]), |x| x["status"] == "completed", 60.0).await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_live_view_shows_a_running_command_and_limits_end_scripts() {
    if !shell_or_skip("the_live_view_shows_a_running_command_and_limits_end_scripts") {
        return;
    }
    let e = env_allowing_shell().await;
    let ep = e.make_endpoint(&e.mock, "Mock").await;
    let ps = prompts(&e, &["Wait repl:slow", "Spin repl:infinite", "Grow repl:memory", "repl:script\nawait $`sleep 30`;\n'never'", "Typo repl:syntax"]).await;
    let params = json!({"tools": {"mode": "code", "code": {"format": "repl", "timeout_s": 2, "memory_limit_mb": 16}}});
    let run = e.start_run(ep, ps, "mock-tools", 5, params).await;
    let rid = i(&run["id"]);
    let lv = e
        .wait_live(rid, |lv| lv["sequences"].as_array().unwrap().iter().any(|q| q["phase"] == "code" && q["code"]["running"] == json!(["$ sleep 1"])), 20.0)
        .await;
    let q = lv["sequences"].as_array().unwrap().iter().find(|q| q["code"]["running"] == json!(["$ sleep 1"])).unwrap();
    assert_eq!((q["tools"].clone(), q["code"]["calls"].clone()), (json!(["REPL"]), json!(1)));
    let run = e.wait_for(rid, |x| x["status"] == "completed", 60.0).await;
    assert_eq!((i(&run["done"]), i(&run["failed"])), (5, 0), "{run}");
    let all = samples(&e, rid).await;
    assert_eq!(seen(&all[0]["trace"][1])["result"], "waited");
    let spin = &all[1]["trace"][1];
    assert_eq!(seen(spin), json!({"stdout": "", "stderr": "", "toolsUsed": [], "error": "The script ran past its time limit of 2 seconds and was stopped."}));
    assert_eq!(spin["code"]["status"], "timeout");
    assert!(i(&spin["code"]["latency_ms"]) < 6000, "{spin}");
    let grow = &all[2]["trace"][1];
    assert_eq!((seen(grow)["error"].clone(), grow["code"]["status"].clone()), (json!("The script ran out of memory: the limit is 16 MB."), json!("memory_limit")));
    // A command still running when the script's time is up is killed with it.
    let sleeper = &all[3]["trace"][1];
    assert_eq!(seen(sleeper)["error"], "The script ran past its time limit of 2 seconds and was stopped.");
    let call = &sleeper["code"]["calls"][0];
    assert_eq!((call["shell"]["timed_out"].clone(), call["is_error"].clone()), (json!(true), json!(true)), "{call}");
    assert!(i(&sleeper["code"]["latency_ms"]) < 8000, "{sleeper}");
    let typo = &all[4]["trace"][1];
    assert_eq!((seen(typo)["error"].clone(), typo["code"]["status"].clone()), (json!("SyntaxError: Unexpected token (1:14)"), json!("syntax_error")));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn commands_stay_in_the_sandbox_and_the_host_name_stays_out_of_the_data() {
    if !shell_or_skip("commands_stay_in_the_sandbox_and_the_host_name_stays_out_of_the_data") {
        return;
    }
    let e = env_allowing_shell().await;
    // A template with a link that points outside it.
    let template = project();
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("secret.txt"), "outside the template\n").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(outside.path().join("secret.txt"), template.path().join("link.txt")).unwrap();
    let home = std::env::var("HOME").unwrap_or_else(|_| "/root".into());
    let port = e.mock.trim_end_matches("/v1").rsplit(':').next().unwrap().to_string();
    let scripts = [
        // 0: the host name, three ways.
        "const name = (await $`hostname`.text()).trim();\nconst all = await $`uname -n; hostname > h.txt; cat h.txt`.text();\n({ name, all, file: await read('h.txt') })".to_string(),
        // 1: reading outside the workspace.
        format!("const passwd = await $`cat /etc/passwd`.nothrow().quiet();\nconst home = await $`ls {home}`.nothrow().quiet();\nlet helper;\ntry {{ await read('/etc/passwd') }} catch (e) {{ helper = e.message }}\n({{ passwd: passwd.exitCode, passwdOut: passwd.stdout, home: home.exitCode, homeOut: home.stdout, helper }})"),
        // 2: the link of the template that points outside.
        "const viaShell = await $`cat link.txt`.nothrow().quiet();\nlet viaHelper;\ntry { await read('link.txt') } catch (e) { viaHelper = e.message }\n({ shell: viaShell.exitCode, out: viaShell.stdout, viaHelper, listed: (await $`ls`.text()).includes('link.txt') })".to_string(),
        // 3: a socket with the network off, to a port that listens (the mock's).
        format!("const r = await $`exec 3<>/dev/tcp/127.0.0.1/{port} && echo opened`.nothrow().quiet();\n({{ exitCode: r.exitCode, opened: r.stdout.includes('opened') }})"),
        // 4: background processes, then return.
        "await $`(sleep 300 &) ; nohup sleep 300 > /dev/null 2>&1 & echo started`;\n'returned'".to_string(),
        // 5: megabytes printed: capped for the script, cut for the model.
        "const big = await $`yes xxxxxxxxx | head -c 3000000`;\n({ length: big.stdout.length, marked: big.stdout.includes('bytes omitted') })".to_string(),
        // 6: writing outside the workspace.
        format!("const r = await $`echo x > {}/written.txt`.nothrow().quiet();\nlet helper;\ntry {{ await write('../escape.txt', 'x') }} catch (e) {{ helper = e.message }}\n({{ exitCode: r.exitCode, helper }})", outside.path().display()),
        // 7: what a command sees of itself.
        "(await $`pwd; echo $HOME; whoami 2>&1; echo $USER`.nothrow().text()).trim().split('\\n')".to_string(),
        // 8: text that is not ASCII, in the command line, in a value, in a file and in the output.
        "const word = 'wörld ☃';\nconst out = await $`echo 'héllo' ${word} 日本 | tee u.txt`.text();\n({ out, file: await read('u.txt'), listed: (await $`cat u.txt`.quiet()).stdout })".to_string(),
    ];
    let refs: Vec<&str> = scripts.iter().map(String::as_str).collect();
    let all = run_scripts(&e, json!({"format": "repl", "workspace_template": path_text(template.path())}), &refs).await;
    let result = |k: usize| seen(&all[k]["trace"][1])["result"].clone();

    // The host name is replaced before the script reads it, so nothing stored holds it.
    let real = std::process::Command::new("hostname").output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    let r = result(0);
    if !real.is_empty() && real != "localhost" {
        assert_eq!(r, json!({"name": "localhost", "all": "localhost\nlocalhost\n", "file": "localhost\n"}), "the host is {real}");
        let stored = all[0]["trace"].to_string();
        let short = real.split('.').next().unwrap();
        let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
        let leaked = stored.match_indices(short).any(|(at, _)| {
            let before = stored[..at].chars().next_back();
            let after = stored[at + short.len()..].chars().next();
            !before.is_some_and(is_word) && !after.is_some_and(is_word)
        });
        assert!(!leaked, "the host name {short} is in the stored trace: {stored}");
    }

    // The home folder is not readable, and the file helper refuses a path outside the workspace.
    let r = result(1);
    assert!(r["home"].as_i64().unwrap() != 0 && r["homeOut"] == "", "{r}");
    assert_eq!(r["helper"], "/etc/passwd is outside the workspace");
    if cfg!(target_os = "macos") {
        // macOS keeps system accounts only in /etc/passwd, and its sandbox lets a command read
        // the file: the user who runs Stellarator is not in it.
        let user = std::env::var("USER").unwrap_or_default();
        let listed = s(&r["passwdOut"]).lines().any(|line| !user.is_empty() && line.starts_with(&format!("{user}:")));
        assert!(!listed, "{r}");
    } else {
        // Linux: /etc/passwd holds the user's name and is not readable.
        assert!(r["passwd"].as_i64().unwrap() != 0 && r["passwdOut"] == "", "{r}");
    }

    // The link is copied as a link; neither a command nor a helper reads through it.
    let r = result(2);
    #[cfg(unix)]
    {
        assert!(r["shell"].as_i64().unwrap() != 0 && r["out"] == "" && r["listed"] == true, "{r}");
        assert_eq!(r["viaHelper"], "link.txt is outside the workspace");
    }

    // No socket with the network off.
    let r = result(3);
    assert!(r["opened"] == false && r["exitCode"].as_i64().unwrap() != 0, "{r}");

    // Background processes end with their command: the script returns, and nothing is left.
    let background = &all[4]["trace"][1];
    assert_eq!(seen(background)["result"], "returned");
    assert!(i(&background["code"]["latency_ms"]) < 10_000, "{background}");

    // Output past 1 MiB per stream loses its middle; the model gets its budget of it.
    let r = result(5);
    assert_eq!(r["marked"], true, "{r}");
    assert!(r["length"].as_i64().unwrap() < 1_100_000, "{r}");
    let big = &all[5]["trace"][1];
    assert_eq!(big["truncated"], true);
    assert!(s(&seen(big)["stdout"]).contains(" characters omitted ...]"), "{}", s(&big["content"]).len());
    assert!(s(&big["content"]).len() < 30_000, "{} {}", s(&big["content"]).len(), &s(&big["content"])[..300]);

    // Nothing is written outside.
    let r = result(6);
    assert!(r["exitCode"].as_i64().unwrap() != 0, "{r}");
    assert_eq!(r["helper"], "../escape.txt is outside the workspace");
    assert!(!outside.path().join("written.txt").exists() && !outside.path().join("escape.txt").exists());

    // The working directory has no user name in it, HOME is beside it, and the user is "user".
    let r = result(7);
    let lines: Vec<&str> = r.as_array().unwrap().iter().map(|l| s(l)).collect();
    assert!(lines[0].ends_with("/workspace") && lines[1].ends_with("/home") && lines[0].contains("stellarator"), "{lines:?}");
    assert_eq!(lines.last().copied(), Some("user"));

    // Text that is not ASCII reaches bash and comes back as it was written.
    let text = "héllo wörld ☃ 日本\n";
    assert_eq!(result(8), json!({"out": text, "file": text, "listed": text}));
    assert_eq!(all[8]["trace"][1]["code"]["calls"][0]["arguments"]["command"], "echo 'héllo' \"wörld ☃\" 日本 | tee u.txt");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_large_file_ends_at_the_sandboxes_limits() {
    if !shell_or_skip("a_large_file_ends_at_the_sandboxes_limits") {
        return;
    }
    let e = env_allowing_shell().await;
    // 300 MiB asked for: the file size limit of 256 MiB stops the write.
    let all = run_scripts(
        &e,
        json!({"format": "repl", "timeout_s": 60}),
        &["const r = await $`head -c 314572800 /dev/zero > big.bin`.nothrow().quiet();\nconst size = Number((await $`wc -c < big.bin`.text()).trim());\n({ exitCode: r.exitCode, size })"],
    )
    .await;
    let r = seen(&all[0]["trace"][1])["result"].clone();
    assert!(r["exitCode"].as_i64().unwrap() != 0, "{r}");
    assert_eq!(r["size"].as_i64().unwrap(), 256 << 20, "{r}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn samples_do_not_share_a_workspace_or_a_context() {
    if !shell_or_skip("samples_do_not_share_a_workspace_or_a_context") {
        return;
    }
    let e = env_allowing_shell().await;
    let script = "const before = (await $`ls`.text()).trim();\nawait $`echo mine > marker.txt`;\nconst seenBefore = typeof shared;\nshared = 1;\n({ before, seenBefore, dir: (await $`pwd`.text()).trim() })";
    let all = run_scripts(&e, json!({"format": "repl"}), &[script, script, script, script]).await;
    let mut dirs = Vec::new();
    for x in &all {
        let r = seen(&x["trace"][1])["result"].clone();
        assert_eq!((r["before"].clone(), r["seenBefore"].clone()), (json!(""), json!("undefined")), "{r}");
        dirs.push(s(&r["dir"]).to_string());
    }
    // The folders are deleted when their samples end.
    assert!(wait_until(|| dirs.iter().all(|d| !Path::new(d).exists()), 10.0).await, "{dirs:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn commands_can_use_the_network_when_the_run_turns_it_on() {
    if !shell_or_skip("commands_can_use_the_network_when_the_run_turns_it_on") {
        return;
    }
    let e = env_allowing_shell().await;
    // The mock listens on 127.0.0.1: reachable only with the network on.
    let port = e.mock.trim_end_matches("/v1").rsplit(':').next().unwrap().to_string();
    let script = format!("const r = await $`exec 3<>/dev/tcp/127.0.0.1/{port} && echo opened`.nothrow().quiet();\nr.stdout.trim()");
    let off = run_scripts(&e, json!({"format": "repl"}), &[&script]).await;
    assert_eq!(seen(&off[0]["trace"][1])["result"], "");
    let on = run_scripts(&e, json!({"format": "repl", "network": true}), &[&script]).await;
    assert_eq!(seen(&on[0]["trace"][1])["result"], "opened");
    let run = e.run(i(&on[0]["run_id"])).await;
    assert!(s(&run["tools"]["definitions"][0]["function"]["description"]).contains("Commands can use the network."));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_run_that_cannot_start_here_says_why() {
    // What a stored run meets when it starts or resumes: the reason it pauses with.
    let limits = || ReplLimits { timeout: std::time::Duration::from_secs(5), memory_bytes: 32 << 20, budget: None, store_chars: 1000 };
    let open = |code: Value, allow_shell: bool| async move {
        let options: CodeModeOptions = serde_json::from_value(code).unwrap();
        let built = code_tool(&[], &options).unwrap();
        ReplRun::open(&built.snapshot, &options, limits(), allow_shell).await.err()
    };
    // A template that is gone.
    let gone = open(json!({"format": "repl", "shell": false, "workspace_template": "/no/such/template/folder"}), true).await.unwrap();
    assert!(gone.starts_with("The template folder cannot be used: "), "{gone}");
    // The data folder moved to a server without the operator's opt-in.
    let template = open(json!({"format": "repl", "shell": false, "workspace_template": "/no/such/template/folder"}), false).await.unwrap();
    assert!(template.starts_with("A workspace template is a folder of this machine"), "{template}");
    let shell = open(json!({"format": "repl"}), false).await.unwrap();
    assert!(shell.starts_with("Shell commands run on this machine, so the shell is off in server mode"), "{shell}");
    // Allowed, on a computer without a sandbox: the sandbox's reason and the ways out.
    let support = stellarator_shell::support();
    match open(json!({"format": "repl"}), true).await {
        None => assert!(support.available),
        Some(reason) => {
            assert!(!support.available);
            assert!(reason.starts_with("Commands cannot run here: ") && reason.contains("Turn the shell off"), "{reason}");
        }
    }
    // File helpers alone need neither.
    assert_eq!(open(json!({"format": "repl", "shell": false}), false).await, None);
}
