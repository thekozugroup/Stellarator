//! The `repl` format's sandbox against a host with a fake shell, fake files and a few fake tools:
//! how a script runs, what stays between a sample's scripts, what the model receives and what the
//! trace records. Real commands (bash in the sandbox of crates/shell) and the comparison of `$`
//! with Bun are in crates/engine/tests.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use futures::future::BoxFuture;
use serde_json::{json, Map, Value};
use stellarator_api::{CodeModeOptions, CodeStatus, InnerCallKind, LiveCode, McpTool, McpTransport};
use stellarator_codemode::{
    code_tool, repl_setup, CallAnswer, Execution, FileOp, HostError, ReplHost, ReplLimits, ReplSession, ReplSetup, SelectedServer,
    ShellResult,
};

/// A host that runs no real command: `say <text>` prints the text, `fail <n>` exits with n,
/// `wait <seconds>` sleeps, `env <NAME>` prints a variable it was given. Files live in a map; a
/// write to a path that starts with `slow` takes 300 ms on a blocking thread, which goes on when
/// its future is dropped, as the engine's file helpers do.
#[derive(Default)]
struct Fake {
    files: Arc<Mutex<HashMap<String, String>>>,
    commands: Mutex<Vec<String>>,
}

fn text(t: impl Into<String>) -> CallAnswer {
    CallAnswer::Mcp(json!({"content": [{"type": "text", "text": t.into()}]}))
}

impl ReplHost for Fake {
    fn route(&self, method: &str) -> Option<(String, String)> {
        let tool = method.strip_prefix("mcp__mock__")?;
        ["add", "lookup", "fail", "slow", "gone"].contains(&tool).then(|| ("mock".to_string(), tool.to_string()))
    }

    fn tool(&self, method: String, arguments: Option<Map<String, Value>>) -> BoxFuture<'_, CallAnswer> {
        Box::pin(async move {
            let args = arguments.unwrap_or_default();
            let num = |k: &str| args.get(k).and_then(Value::as_f64).unwrap_or(0.0);
            match method.trim_start_matches("mcp__mock__") {
                "add" => text((num("a") + num("b")).to_string()),
                "lookup" => text(format!("Entry for {}", args.get("query").and_then(Value::as_str).unwrap_or("?"))),
                "fail" => CallAnswer::Mcp(json!({"content": [{"type": "text", "text": "The record is locked."}], "isError": true})),
                "slow" => {
                    tokio::time::sleep(Duration::from_secs_f64(num("seconds"))).await;
                    text("done")
                }
                _ => CallAnswer::Fatal("The MCP server \"mock\" stopped answering.".into()),
            }
        })
    }

    fn shell(&self, command: String, env: Vec<(String, String)>, time_left: Duration) -> BoxFuture<'_, Result<ShellResult, HostError>> {
        Box::pin(async move {
            self.commands.lock().unwrap().push(command.clone());
            let ok = |stdout: String| Ok(ShellResult { exit_code: Some(0), stdout, ..ShellResult::default() });
            // A command in another folder arrives as `cd './dir' || exit 1`, then the command on the next line.
            let body = if command.starts_with("cd ") { command.split_once('\n').map_or("", |(_, rest)| rest) } else { command.as_str() };
            let (name, rest) = body.split_once(' ').unwrap_or((body, ""));
            match name {
                "say" => ok(format!("{rest}\n")),
                "fail" => Ok(ShellResult {
                    exit_code: Some(rest.parse().unwrap_or(1)),
                    stdout: "partial\n".into(),
                    stderr: "fake: it failed\n".into(),
                    ..ShellResult::default()
                }),
                "wait" => {
                    let wanted = Duration::from_secs_f64(rest.parse().unwrap_or(0.0));
                    if wanted > time_left {
                        tokio::time::sleep(time_left).await;
                        return Ok(ShellResult { signal: Some(9), stdout: "started\n".into(), timed_out: true, ..ShellResult::default() });
                    }
                    tokio::time::sleep(wanted).await;
                    ok("waited\n".into())
                }
                "env" => ok(format!("{}\n", env.iter().find(|(k, _)| k == rest).map(|(_, v)| v.as_str()).unwrap_or(""))),
                "broken" => Err(HostError::Fatal("The sandbox could not be set up.".into())),
                _ => Ok(ShellResult { exit_code: Some(127), stderr: format!("bash: line 1: {name}: command not found\n"), ..ShellResult::default() }),
            }
        })
    }

    fn file(&self, op: FileOp) -> BoxFuture<'_, Result<String, HostError>> {
        Box::pin(async move {
            if let FileOp::Write { path, text } = &op {
                if path.starts_with("slow") {
                    let (files, path, text) = (self.files.clone(), path.clone(), text.clone());
                    let wrote = tokio::task::spawn_blocking(move || {
                        std::thread::sleep(Duration::from_millis(300));
                        files.lock().unwrap().insert(path, text);
                    });
                    wrote.await.unwrap();
                    return Ok(String::new());
                }
            }
            let mut files = self.files.lock().unwrap();
            match op {
                FileOp::Read { path } => files.get(&path).cloned().ok_or_else(|| HostError::Thrown(format!("{path}: No such file or directory"))),
                FileOp::Write { path, text } => {
                    files.insert(path, text);
                    Ok(String::new())
                }
                FileOp::Edit { path, old_text, new_text } => {
                    let Some(text) = files.get(&path).cloned() else {
                        return Err(HostError::Thrown(format!("{path}: No such file or directory")));
                    };
                    match text.matches(&old_text).count() {
                        0 => Err(HostError::Thrown(format!("The text to replace was not found in {path}"))),
                        1 => {
                            files.insert(path, text.replacen(&old_text, &new_text, 1));
                            Ok(String::new())
                        }
                        n => Err(HostError::Thrown(format!("The text to replace is in {path} {n} times; it must be there once"))),
                    }
                }
            }
        })
    }
}

fn limits() -> ReplLimits {
    ReplLimits { timeout: Duration::from_secs(5), memory_bytes: 64 << 20, budget: Some(24_000), store_chars: 20_000 }
}

fn setup(limits: ReplLimits) -> ReplSetup {
    ReplSetup {
        tool_name: "REPL".into(),
        shell: true,
        read: true,
        write: true,
        edit: true,
        methods: ["add", "lookup", "fail", "slow", "gone"].iter().map(|t| format!("mcp__mock__{t}")).collect(),
        limits,
    }
}

async fn session() -> ReplSession {
    ReplSession::start(setup(limits())).await.unwrap()
}

async fn run(session: &ReplSession, host: &Fake, code: &str) -> (Value, Execution) {
    let e = session.run(&json!({ "code": code }).to_string(), host, &|_: &LiveCode| {}).await.unwrap();
    (serde_json::from_str(&e.content).unwrap_or_else(|err| panic!("{err}: {}", e.content)), e)
}

/// One script in a fresh sample: the tool message as JSON.
async fn once(code: &str) -> Value {
    run(&session().await, &Fake::default(), code).await.0
}

#[tokio::test]
async fn the_last_expression_is_the_result() {
    let host = Fake::default();
    let s = session().await;
    let (v, e) = run(&s, &host, "const a = 2;\nconst b = await Promise.resolve(3);\na * b").await;
    assert_eq!(e.content, r#"{"result":6,"stdout":"","stderr":"","toolsUsed":[]}"#);
    assert!(!e.is_error && !e.truncated);
    let detail = e.detail.unwrap();
    assert_eq!((detail.status, detail.result.as_deref(), detail.error), (CodeStatus::Ok, Some("6"), None));
    // The trace keeps the script as the model wrote it.
    assert_eq!(detail.code, "const a = 2;\nconst b = await Promise.resolve(3);\na * b");
    assert_eq!((detail.stdout.as_deref(), detail.stderr.as_deref(), detail.logs.len()), (Some(""), Some(""), 0));
    assert_eq!(v["result"], 6);
    // A script that ends with a declaration, a loop or an `if` has no result.
    for code in ["const x = 5;", "for (let i = 0; i < 3; i++) { i * 2 }", "if (true) { 'yes' }", "1; var y = 2;", "", "// nothing"] {
        let (v, _) = run(&s, &host, code).await;
        assert_eq!(v, json!({"stdout": "", "stderr": "", "toolsUsed": []}), "{code}");
    }
    // Values as JSON.stringify writes them; undefined leaves the field out.
    assert_eq!(once("({ a: [1, 'two', null], b: undefined, c: new Date(0) })").await["result"], json!({"a": [1, "two", null], "c": "1970-01-01T00:00:00.000Z"}));
    assert_eq!(once("undefined").await.get("result"), None);
    assert_eq!(once("null").await["result"], Value::Null);
    assert_eq!(once("'use strict'").await["result"], "use strict");
    assert_eq!(once("10n ** 20n").await["result"], "100000000000000000000");
    assert_eq!(once("new Error('kept')").await["result"], json!({"name": "Error", "message": "kept"}));
    assert_eq!(once("(() => 1)").await.get("result"), None);
}

#[tokio::test]
async fn promises_in_the_result_are_resolved() {
    let v = once("({ a: Promise.resolve(1), list: [Promise.resolve('x'), { deep: Promise.resolve([Promise.resolve(2)]) }] })").await;
    assert_eq!(v["result"], json!({"a": 1, "list": ["x", {"deep": [2]}]}));
    assert_eq!(once("Promise.resolve(Promise.resolve(7))").await["result"], 7);
    // The page's example: a command's promise in the returned object, with .nothrow().
    let host = Fake::default();
    let (v, e) = run(&session().await, &host, "({ edited: 'src/retry.js', tests: $`fail 1`.nothrow() })").await;
    assert_eq!(v["result"], json!({"edited": "src/retry.js", "tests": {"stdout": "partial\n", "stderr": "fake: it failed\n", "exitCode": 1}}));
    // Its output is in the result, so it is not copied to stdout and stderr.
    assert_eq!((v["stdout"].clone(), v["stderr"].clone(), v["toolsUsed"].clone()), (json!(""), json!(""), json!(["Bash"])));
    assert!(!e.is_error);
    // A promise in the result that rejects fails the script.
    let v = once("({ a: Promise.reject(new Error('inner')) })").await;
    assert_eq!((v.get("result"), v["error"].as_str()), (None, Some("Error: inner (line 1)")));
    // A value that contains itself cannot be written.
    let v = once("const o = {}; o.self = o; o").await;
    assert!(v["error"].as_str().unwrap().starts_with("The result could not be written as JSON: "), "{v}");
}

#[tokio::test]
async fn top_level_declarations_stay_for_the_next_script() {
    let host = Fake::default();
    let s = session().await;
    run(&s, &host, "let count = 1;\nconst name = 'ada';\nvar total = 10;\nfunction twice(n) { return n * 2 }\nclass Box { constructor(v) { this.v = v } }\nplain = 'implicit';").await;
    let (v, _) = run(&s, &host, "[count, name, total, twice(4), new Box(3).v, plain]").await;
    assert_eq!(v["result"], json!([1, "ada", 10, 8, 3, "implicit"]));
    // Assignments reach the same variables.
    run(&s, &host, "count += 1; total = total * 2;").await;
    assert_eq!(run(&s, &host, "[count, total]").await.0["result"], json!([2, 20]));
    // A closure of one script sees what a later script assigns.
    run(&s, &host, "const peek = () => count;").await;
    assert_eq!(run(&s, &host, "count = 40; peek()").await.0["result"], 40);
    // Nothing is shared between samples.
    let other = session().await;
    let v = run(&other, &host, "typeof count + ' ' + typeof twice").await.0;
    assert_eq!(v["result"], "undefined undefined");
}

#[tokio::test]
async fn a_name_can_be_declared_again() {
    let host = Fake::default();
    let s = session().await;
    run(&s, &host, "let a = 1; const b = 2; class C { m() { return 'first' } } function f() { return 'first' }").await;
    let (v, e) = run(&s, &host, "let a = 10; const b = 20; class C { m() { return 'second' } } function f() { return 'second' }\n[a, b, new C().m(), f()]").await;
    assert_eq!(v["result"], json!([10, 20, "second", "second"]), "{}", e.content);
    // `let x;` resets a variable, as a fresh `let` does.
    assert_eq!(run(&s, &host, "let a; a === undefined").await.0["result"], true);
    // A `const` of an earlier script can be assigned: at the top level it is a `var`.
    assert_eq!(run(&s, &host, "b = 21; b").await.0["result"], 21);
    // So within its own script too, and a top-level name read before its declaration is undefined.
    assert_eq!(run(&s, &host, "const q = 1; q = 2; const r = [q, typeof early]; let early = 1; r").await.0["result"], json!([2, "undefined"]));
    // Inside one script the usual rule holds: nothing of it runs.
    let (v, e) = run(&s, &host, "marker = 'ran'; let z = 1; let z = 2;").await;
    assert_eq!(e.detail.unwrap().status, CodeStatus::SyntaxError);
    assert_eq!(v["error"], "SyntaxError: Identifier 'z' has already been declared (1:31)");
    assert_eq!(run(&s, &host, "typeof marker").await.0["result"], "undefined");
    // Declarations inside blocks and functions keep their own rules.
    let v = run(&s, &host, "{ const inner = 1; }\nfor (const i of [1]) {}\n[typeof inner, typeof i]").await.0;
    assert_eq!(v["result"], json!(["undefined", "undefined"]));
}

#[tokio::test]
async fn a_script_that_throws_midway_keeps_what_ran_before() {
    let host = Fake::default();
    let s = session().await;
    let (v, e) = run(&s, &host, "let before = 1;\nconsole.log('one');\nthrow new Error('midway');\nlet after = 2;").await;
    assert_eq!(v, json!({"stdout": "one\n", "stderr": "", "toolsUsed": [], "error": "Error: midway (line 3)"}));
    assert!(e.is_error);
    let detail = e.detail.unwrap();
    assert_eq!((detail.status, detail.result, detail.error.as_deref()), (CodeStatus::Error, None, Some("Error: midway (line 3)")));
    // What ran stays; what did not is undefined, and both can be declared again.
    assert_eq!(run(&s, &host, "[before, typeof after]").await.0["result"], json!([1, "undefined"]));
    assert_eq!(run(&s, &host, "let before = 5; let after = 6; before + after").await.0["result"], 11);
    // Errors of the engine are worded as V8 words them, with the script's line.
    assert_eq!(once("const o = undefined;\no.x").await["error"], "TypeError: Cannot read properties of undefined (reading 'x') (line 2)");
    assert_eq!(once("missing + 1").await["error"], "ReferenceError: missing is not defined (line 1)");
    assert_eq!(once("throw 'text'").await["error"], "Uncaught text");
    assert_eq!(once("throw { code: 3 }").await["error"], "Uncaught {\"code\":3}");
    assert_eq!(once("await Promise.reject(new TypeError('late'))").await["error"], "TypeError: late (line 1)");
    // Not JavaScript: nothing runs, and the parser says where.
    let (v, e) = run(&s, &host, "let q = 1;\nq +;").await;
    assert_eq!((v["error"].clone(), e.detail.unwrap().status), (json!("SyntaxError: Unexpected token (2:3)"), CodeStatus::SyntaxError));
    assert_eq!(once("return 5").await["error"], "SyntaxError: 'return' outside of function (1:0)");
    assert_eq!(once("const n: number = 1").await["error"], "SyntaxError: Unexpected token (1:7)");
}

#[tokio::test]
async fn a_timeout_midway_keeps_what_ran_before() {
    let host = Fake::default();
    let s = ReplSession::start(setup(ReplLimits { timeout: Duration::from_millis(600), ..limits() })).await.unwrap();
    // A loop that never yields.
    let started = Instant::now();
    let (v, e) = run(&s, &host, "let done = 'first';\nconsole.log('started');\nwhile (true) {}\nlet never = 1;").await;
    assert!(started.elapsed() < Duration::from_secs(4), "{:?}", started.elapsed());
    assert_eq!(v, json!({"stdout": "started\n", "stderr": "", "toolsUsed": [], "error": "The script ran past its time limit of 0.6 seconds and was stopped."}));
    assert_eq!(e.detail.unwrap().status, CodeStatus::Timeout);
    // The context goes on: what ran stays, the rest can be declared.
    assert_eq!(run(&s, &host, "let never = 2; [done, never]").await.0["result"], json!(["first", 2]));
    // Waiting for something that never comes.
    let (v, _) = run(&s, &host, "waited = 'no'; await new Promise(() => {}); waited = 'yes';").await;
    assert!(v["error"].as_str().unwrap().contains("time limit"));
    assert_eq!(run(&s, &host, "waited").await.0["result"], "no");
    // A command still running when the time is up: it is stopped, and what it printed is kept in the trace.
    let (v, e) = run(&s, &host, "const out = await $`wait 30`.text(); out").await;
    assert!(v["error"].as_str().unwrap().contains("time limit"), "{v}");
    let detail = e.detail.unwrap();
    let shell = detail.calls[0].shell.as_ref().unwrap();
    assert_eq!((shell.timed_out, shell.stdout.as_str(), detail.calls[0].is_error), (true, "started\n", true));
    // A timer that would fire later does not fire in a later script.
    run(&s, &host, "late = 'not yet'; setTimeout(() => { late = 'fired' }, 900); await new Promise(() => {})").await;
    assert_eq!(run(&s, &host, "await new Promise((r) => setTimeout(r, 500)); late").await.0["result"], "not yet");
}

#[tokio::test]
async fn what_a_script_did_not_wait_for_ends_with_it() {
    let host = Fake::default();
    let s = session().await;
    // The call is recorded as unfinished, and its continuation never runs.
    let (v, e) = run(&s, &host, "flag = 'unset'; tools.mcp__mock__slow({ seconds: 0.3 }).then(() => { flag = 'set' }); 'returned'").await;
    assert_eq!(v["result"], "returned");
    let call = &e.detail.unwrap().calls[0];
    assert_eq!((call.is_error, call.result.as_str()), (true, "The script ended before this call finished."));
    assert_eq!(run(&s, &host, "await new Promise((r) => setTimeout(r, 500)); flag").await.0["result"], "unset");
    // A command that is never awaited does not start (as in Bun).
    let before = host.commands.lock().unwrap().len();
    let (v, _) = run(&s, &host, "$`say never`; 1").await;
    assert_eq!((v["result"].clone(), v["toolsUsed"].clone()), (json!(1), json!([])));
    assert_eq!(host.commands.lock().unwrap().len(), before);
}

#[tokio::test]
async fn console_output_goes_to_stdout_and_stderr() {
    let v = once("console.log('a', 1, true, null, undefined, { k: [1, 2] }, [3], 5n);\nconsole.info('info');\nconsole.debug('debug');\nconsole.warn('careful');\nconsole.error(new RangeError('bad'), 'x');\nconsole.table([1]);").await;
    assert_eq!(v["stdout"], "a 1 true null undefined {\"k\":[1,2]} [3] 5n\ninfo\ndebug\n");
    assert_eq!(v["stderr"], "careful\nRangeError: bad x\n");
    assert_eq!(v.get("result"), None);
}

#[tokio::test]
async fn shell_commands_follow_buns_api() {
    let host = Fake::default();
    let s = session().await;
    // Awaited: the output object, and the output copied to stdout and stderr.
    let (v, e) = run(&s, &host, "const o = await $`say hello`;\n[o.stdout, o.stderr, o.exitCode, o.text(), typeof o.json]").await;
    assert_eq!(v["result"], json!(["hello\n", "", 0, "hello\n", "function"]));
    assert_eq!((v["stdout"].clone(), v["toolsUsed"].clone()), (json!("hello\n"), json!(["Bash"])));
    let call = &e.detail.unwrap().calls[0];
    assert_eq!((call.kind, call.method.as_str(), call.tool.as_str(), call.server.as_str()), (InnerCallKind::Shell, "$", "Bash", ""));
    assert_eq!((call.arguments.clone(), call.result.as_str(), call.is_error), (json!({"command": "say hello"}), "hello\n", false));
    assert_eq!(call.shell.as_ref().unwrap().exit_code, Some(0));
    // Captured or quiet: not copied.
    let (v, _) = run(&s, &host, "[await $`say a`.text(), await $`say [1]`.json(), (await $`say q`.quiet()).stdout]").await;
    assert_eq!((v["result"].clone(), v["stdout"].clone()), (json!(["a\n", [1], "q\n"]), json!("")));
    let v = run(&s, &host, "const lines = []; for await (const l of $`say x`.lines()) lines.push(l); lines").await.0;
    assert_eq!(v["result"], json!(["x", ""]));
    // A failing command throws an error with its code and output.
    let (v, e) = run(&s, &host, "let caught; try { await $`fail 3` } catch (e) { caught = e }\n[caught.name, caught.message, caught.exitCode, caught.stdout, caught.stderr, caught instanceof Error, caught instanceof $.ShellError]").await;
    assert_eq!(v["result"], json!(["ShellError", "Failed with exit code 3", 3, "partial\n", "fake: it failed\n", true, true]));
    assert_eq!(e.detail.unwrap().calls[0].is_error, true);
    // Uncaught: the error and its command. A captured command's stderr follows, since nothing else shows it.
    let v = run(&s, &host, "await $`fail 2`.text()").await.0;
    assert_eq!((v["error"].clone(), v["stderr"].clone()), (json!("ShellError: Failed with exit code 2: fail 2\nfake: it failed"), json!("")));
    let v = run(&s, &host, "await $`fail 2`").await.0;
    assert_eq!((v["error"].clone(), v["stderr"].clone(), v["stdout"].clone()), (json!("ShellError: Failed with exit code 2: fail 2"), json!("fake: it failed\n"), json!("partial\n")));
    // The error a script catches keeps Bun's message.
    assert_eq!(run(&s, &host, "await $`fail 2`.quiet().catch((e) => e.message)").await.0["result"], "Failed with exit code 2");
    // nothrow, throws, and the defaults on `$`.
    assert_eq!(run(&s, &host, "(await $`fail 4`.nothrow().quiet()).exitCode").await.0["result"], 4);
    assert_eq!(run(&s, &host, "(await $`fail 4`.throws(false).quiet()).exitCode").await.0["result"], 4);
    assert_eq!(run(&s, &host, "$.nothrow(); (await $`fail 5`.quiet()).exitCode").await.0["result"], 5);
    assert_eq!(run(&s, &host, "$.throws(true); await $`fail 6`.quiet().catch((e) => e.exitCode)").await.0["result"], 6);
    // A command that is running cannot be changed.
    assert_eq!(run(&s, &host, "const p = $`say x`.quiet(); p.then(() => {}); p.cwd('/tmp')").await.0["error"], "Error: Shell is already running (line 1)");
    // cwd and env.
    let v = run(&s, &host, "[await $`say in`.cwd('sub dir').text(), await $`env NAME`.env({ NAME: 'value', N: 5, GONE: undefined }).text()]").await.0;
    assert_eq!(v["result"], json!(["in\n", "value\n"]));
    assert!(host.commands.lock().unwrap().contains(&"cd './sub dir' || exit 1\nsay in".to_string()));
    assert_eq!(run(&s, &host, "$.env({ NAME: 'default' }); const t = await $`env NAME`.text(); $.env(undefined); [t, await $`env NAME`.text()]").await.0["result"], json!(["default\n", "\n"]));
    // `$` is a template tag.
    assert_eq!(once("$('say x')").await["error"], "Error: Please use '$' as a tagged template function: $`cmd arg1 arg2` (line 1)");
    // The sandbox could not run the command at all: the sample fails.
    let failed = s.run(&json!({"code": "await $`broken`"}).to_string(), &host, &|_: &LiveCode| {}).await;
    assert_eq!(failed.unwrap_err(), "The sandbox could not be set up.");
}

#[tokio::test]
async fn interpolated_values_are_single_arguments() {
    let host = Fake::default();
    let s = session().await;
    let command = |code: &str| {
        let (host, s) = (&host, &s);
        let code = code.to_string();
        async move {
            let (v, _) = run(s, host, &format!("await {code}.nothrow().quiet(); 0")).await;
            assert_eq!(v["result"], 0, "{v}");
            host.commands.lock().unwrap().last().cloned().unwrap()
        }
    };
    assert_eq!(command("$`say ${'plain'} ${'a b'} ${42} ${true} ${null}`").await, r#"say plain "a b" 42 true null"#);
    assert_eq!(command(r#"$`say ${'it\'s "q" $HOME `x` \\ *'}`"#).await, r#"say "it's \"q\" \$HOME \`x\` \\ *""#);
    assert_eq!(command("$`say a ${''} b`").await, r#"say a "" b"#);
    assert_eq!(command("$`say ${['x y', 'z', 3]} ${[]} ${['a', ['b']]}`").await, r#"say "x y" z 3  a b"#);
    assert_eq!(command("$`say ${{ raw: 'x y $HOME' }}`").await, "say x y $HOME");
    assert_eq!(command("$`say pre-${'a b'}-post`").await, r#"say pre-"a b"-post"#);
    // Inside quotes the value is escaped for those quotes.
    assert_eq!(command(r#"$`say "in ${'a "b" $c'} dq" 'in ${"it's"} sq'`"#).await, r#"say "in a \"b\" \$c dq" 'in it'\''s sq'"#);
    assert_eq!(command(r#"$`say "$(inner ${'a b'})" ${'after'}`"#).await, r#"say "$(inner "a b")" after"#);
    assert_eq!(command("$`say ${'a; rm -rf /'} # ${'not here'}`").await, r#"say "a; rm -rf /" # "not here""#);
    assert_eq!(command("$`${'if'} ${'-n'} ${'~/x'} ${'A=b'}`").await, r#""if" -n "~/x" "A=b""#);
    // The text between the values is passed as written, backslashes included.
    assert_eq!(command(r"$`say 'a\tb' c\ d`").await, r"say 'a\tb' c\ d");
    // What has no text form is refused, as in Bun.
    let v = run(&s, &host, "$`say ${{ a: 1 }}`").await.0;
    assert_eq!(v["error"], "Error: Invalid JS object used in shell: [object Object], you might need to call `.toString()` on it (line 1)");
    assert_eq!(run(&s, &host, r#"[$.escape('$(foo) `bar` "baz"'), $.escape('plain'), $.escape('a b'), $.escape('')]"#).await.0["result"], json!([r#""\$(foo) \`bar\` \"baz\"""#, "plain", r#""a b""#, r#""""#]));
}

#[tokio::test]
async fn file_helpers_read_write_and_edit() {
    let host = Fake::default();
    let s = session().await;
    let (v, e) = run(&s, &host, "await write('notes/a.txt', 'retries: 3\\n');\nawait edit('notes/a.txt', 'retries: 3', 'retries: 5');\nawait read('notes/a.txt')").await;
    assert_eq!(v, json!({"result": "retries: 5\n", "stdout": "", "stderr": "", "toolsUsed": ["Write", "Edit", "Read"]}));
    let calls = e.detail.unwrap().calls;
    assert_eq!(calls.iter().map(|c| (c.kind, c.method.as_str(), c.tool.as_str())).collect::<Vec<_>>(), [
        (InnerCallKind::Write, "write", "Write"),
        (InnerCallKind::Edit, "edit", "Edit"),
        (InnerCallKind::Read, "read", "Read"),
    ]);
    assert_eq!(calls[0].arguments, json!({"path": "notes/a.txt", "text": "retries: 3\n"}));
    assert_eq!(calls[1].arguments, json!({"path": "notes/a.txt", "old_text": "retries: 3", "new_text": "retries: 5"}));
    assert_eq!((calls[0].result.as_str(), calls[1].result.as_str(), calls[2].result.as_str()), ("Wrote notes/a.txt.", "Edited notes/a.txt.", "retries: 5\n"));
    // write and edit return nothing.
    assert_eq!(run(&s, &host, "[await write('b.txt', 'x x'), await edit('b.txt', 'x x', 'y y')]").await.0["result"], json!([null, null]));
    // No match, and several matches: the edit throws and the file stays.
    let v = run(&s, &host, "await write('c.txt', 'aa'); const out = [];\nfor (const old of ['zz', 'a']) { try { await edit('c.txt', old, 'b') } catch (e) { out.push(e.message) } }\n[out, await read('c.txt')]").await.0;
    assert_eq!(v["result"], json!([["The text to replace was not found in c.txt", "The text to replace is in c.txt 2 times; it must be there once"], "aa"]));
    let (v, e) = run(&s, &host, "await read('missing.txt')").await;
    assert_eq!(v["error"], "Error: missing.txt: No such file or directory");
    assert!(e.detail.unwrap().calls[0].is_error);
    assert_eq!(once("let m; try { await write('a.txt', 5) } catch (e) { m = e.message }\nm").await["result"], "write(path, text): text must be a string");
    // The helpers cannot be replaced by accident.
    assert_eq!(once("const read = 5").await["error"], "TypeError: read is the REPL's own and cannot be assigned (line 1)");
}

#[tokio::test]
async fn tools_are_called_as_in_the_other_formats() {
    let host = Fake::default();
    let s = session().await;
    let (v, e) = run(&s, &host, "const sum = await tools.mcp__mock__add({ a: 4, b: 5 });\nconst entry = await tools.mcp__mock__lookup({ query: 'tides' });\n({ sum, entry })").await;
    // The text "9" reaches the script as the number 9, as Cloudflare's unwrapping reads it.
    assert_eq!(v, json!({"result": {"sum": 9, "entry": "Entry for tides"}, "stdout": "", "stderr": "", "toolsUsed": ["mcp__mock__add", "mcp__mock__lookup"]}));
    let calls = e.detail.unwrap().calls;
    assert_eq!((calls[0].kind, calls[0].method.as_str(), calls[0].server.as_str(), calls[0].tool.as_str()), (InnerCallKind::Mcp, "tools.mcp__mock__add", "mock", "add"));
    assert_eq!((calls[0].arguments.clone(), calls[0].result.as_str(), calls[0].shell.is_none()), (json!({"a": 4, "b": 5}), "9", true));
    // A tool's error throws; an uncaught one fails the script.
    let v = run(&s, &host, "await tools.mcp__mock__fail({}).catch((e) => e.message)").await.0;
    assert_eq!(v["result"], "The record is locked.");
    assert_eq!(run(&s, &host, "await tools.mcp__mock__fail({})").await.0["error"], "Error: The record is locked.");
    // A name that is no tool, and arguments that are not an object.
    assert_eq!(run(&s, &host, "await tools.nope({}).catch((e) => e.message)").await.0["result"], "Tool \"nope\" not found");
    assert_eq!(run(&s, &host, "await tools.mcp__mock__add('4').catch((e) => e.message)").await.0["result"], "The arguments of tools.mcp__mock__add must be an object of the tool's parameters.");
    assert_eq!(run(&s, &host, "Object.keys(tools).length").await.0["result"], 5);
    // Used once, listed once; a loop and calls at the same time.
    let v = run(&s, &host, "let total = 0;\nfor (const n of [1, 2, 3]) total += await tools.mcp__mock__add({ a: n, b: 0 });\nconst both = await Promise.all([tools.mcp__mock__add({ a: 1, b: 1 }), $`say x`.text()]);\n[total, both]").await.0;
    assert_eq!((v["result"].clone(), v["toolsUsed"].clone()), (json!([6, [2, "x\n"]]), json!(["mcp__mock__add", "Bash"])));
    // The server is gone: the sample fails.
    let failed = s.run(&json!({"code": "await tools.mcp__mock__gone({})"}).to_string(), &host, &|_: &LiveCode| {}).await;
    assert_eq!(failed.unwrap_err(), "The MCP server \"mock\" stopped answering.");
}

#[tokio::test]
async fn only_what_is_on_exists() {
    let host = Fake::default();
    let bare = ReplSetup { shell: false, read: true, write: false, edit: false, methods: Vec::new(), ..setup(limits()) };
    let s = ReplSession::start(bare).await.unwrap();
    let v = run(&s, &host, "[typeof $, typeof read, typeof write, typeof edit, typeof tools, typeof fetch, typeof require, typeof process, typeof navigator]").await.0;
    assert_eq!(v["result"], json!(["undefined", "function", "undefined", "undefined", "undefined", "undefined", "undefined", "undefined", "undefined"]));
    assert_eq!(run(&s, &host, "await $`say x`").await.0["error"], "ReferenceError: $ is not defined (line 1)");
    // The globals the formats share are there, and `eval` works.
    let v = run(&s, &host, "[new URL('https://example.com/a?b=1').searchParams.get('b'), btoa('hi'), typeof structuredClone, typeof crypto.randomUUID(), eval('1 + 1'), new Function('return 3')()]").await.0;
    assert_eq!(v["result"], json!(["1", "aGk=", "function", "string", 2, 3]));
    let v = run(&s, &host, "await import('fs')").await.0;
    assert!(v["error"].as_str().unwrap().contains("the REPL has no modules"), "{v}");
}

#[tokio::test]
async fn long_output_is_cut_for_the_model_and_kept_in_the_trace() {
    let host = Fake::default();
    let s = ReplSession::start(setup(ReplLimits { budget: Some(1000), ..limits() })).await.unwrap();
    let (v, e) = run(&s, &host, "console.log('x'.repeat(5000)); 'y'.repeat(3000)").await;
    assert!(e.truncated);
    let shown = v["result"].as_str().unwrap();
    assert!(shown.starts_with(&"y".repeat(500)) && shown.ends_with(&"y".repeat(500)) && shown.contains("\n[... 2000 characters omitted ...]\n"), "{shown}");
    assert!(v["stdout"].as_str().unwrap().contains("\n[... 4001 characters omitted ...]\n"));
    let detail = e.detail.unwrap();
    assert_eq!((detail.result.unwrap().len(), detail.stdout.unwrap().len()), (3002, 5001));
    // A script that prints without end keeps the beginning and the end of what it printed.
    let (v, e) = run(&s, &host, "for (let i = 0; i < 300000; i++) console.log('line ' + i); 'done'").await;
    assert_eq!(v["result"], "done");
    let kept = e.detail.unwrap().stdout.unwrap();
    assert!(kept.starts_with("line 0\nline 1\n") && kept.ends_with("line 299999\n") && kept.contains(" characters omitted ...]\n"), "{}", kept.len());
    assert!(kept.len() < 1_100_000, "{}", kept.len());
}

#[tokio::test]
async fn the_memory_limit_ends_a_script_and_the_sample_goes_on() {
    let host = Fake::default();
    let s = ReplSession::start(setup(ReplLimits { memory_bytes: 16 << 20, ..limits() })).await.unwrap();
    run(&s, &host, "small = 'kept';").await;
    let (v, e) = run(&s, &host, "const parts = [];\nfor (;;) parts.push('x'.repeat(1 << 16) + parts.length);").await;
    assert_eq!(v["error"], "The script ran out of memory: the limit is 16 MB.");
    assert_eq!(e.detail.unwrap().status, CodeStatus::MemoryLimit);
    // What the failed script still holds counts; freeing it makes room again.
    assert_eq!(run(&s, &host, "parts = null; small").await.0["result"], "kept");
    assert_eq!(run(&s, &host, "'x'.repeat(1 << 20).length").await.0["result"], 1 << 20);
}

#[tokio::test]
async fn the_live_view_hears_what_runs() {
    let host = Fake::default();
    let s = session().await;
    let seen: Mutex<Vec<LiveCode>> = Mutex::new(Vec::new());
    let progress = |l: &LiveCode| seen.lock().unwrap().push(l.clone());
    let code = "await Promise.all([$`wait 0.2`.quiet(), tools.mcp__mock__slow({ seconds: 0.2 }), write('a.txt', 'x')]); 1";
    s.run(&json!({ "code": code }).to_string(), &host, &progress).await.unwrap();
    let seen = seen.into_inner().unwrap();
    // The tool call and the file helper start at once, the command when Promise.all reads it.
    assert!(seen.iter().any(|l| l.running == ["tools.mcp__mock__slow", "write a.txt"]), "{seen:?}");
    assert!(seen.iter().any(|l| l.running == ["tools.mcp__mock__slow", "$ wait 0.2"]), "{seen:?}");
    assert_eq!(seen.last().unwrap(), &LiveCode { calls: 3, running: vec![] });
}

#[tokio::test]
async fn invalid_input_is_answered_without_running_anything() {
    let s = session().await;
    let e = s.run("{\"code\": \"unterminated", &Fake::default(), &|_: &LiveCode| {}).await.unwrap();
    let v: Value = serde_json::from_str(&e.content).unwrap();
    assert!(v["error"].as_str().unwrap().starts_with("The input must be a JSON object with one string, `code`: the arguments are not valid JSON"), "{v}");
    assert!(e.is_error && e.detail.is_none());
}

fn tool(name: &str, description: &str, schema: Value) -> McpTool {
    serde_json::from_value(json!({"name": name, "description": description, "input_schema": schema})).unwrap()
}

fn servers() -> Vec<SelectedServer> {
    vec![
        SelectedServer {
            server_id: 1,
            name: "mock".into(),
            transport: McpTransport::Http,
            tools: vec![
                tool("lookup", "Look up a term.", json!({"type": "object", "properties": {"query": {"type": "string", "description": "The term."}}, "required": ["query"]})),
                tool("add", "Add two numbers.", json!({"type": "object", "properties": {"a": {"type": "number"}, "b": {"type": "number"}}, "required": ["a", "b"]})),
            ],
            instructions: None,
        },
        SelectedServer {
            server_id: 2,
            name: "issue-tracker".into(),
            transport: McpTransport::Http,
            tools: vec![tool("list-issues", "List issues.", json!({"type": "object", "properties": {"limit": {"type": "number"}}}))],
            instructions: None,
        },
    ]
}

#[test]
fn the_tool_declares_the_mcp_tools_under_their_claude_code_names() {
    let options: CodeModeOptions = serde_json::from_value(json!({"format": "repl"})).unwrap();
    let built = code_tool(&servers(), &options).unwrap();
    let f = &built.definition["function"];
    assert_eq!(f["name"], "REPL");
    assert_eq!(f["parameters"], json!({"type": "object", "properties": {"code": {"type": "string", "description": "The JavaScript to run"}}, "required": ["code"], "additionalProperties": false}));
    let description = f["description"].as_str().unwrap();
    assert!(description.starts_with("Run JavaScript in a REPL.\n\n`code` is a script."), "{description}");
    assert!(description.contains("\ndeclare const tools: {\n\t/**\n\t * Look up a term.\n\t * @param input.query - The term.\n\t */\n\tmcp__mock__lookup: (input: "), "{description}");
    assert!(description.contains("\tmcp__issue_tracker__list_issues: (input: "), "{description}");
    assert!(!description.contains("{{tools}}"));
    let snapshot = &built.snapshot;
    assert_eq!((snapshot.tool_name.as_str(), snapshot.format.as_str(), snapshot.kind), ("REPL", "Stellarator REPL 1", stellarator_api::CodeFormat::Repl));
    assert_eq!(snapshot.namespaces.len(), 1);
    assert_eq!(snapshot.namespaces[0].name, "tools");
    let methods: Vec<(&str, &str, &str)> = snapshot.namespaces[0].methods.iter().map(|m| (m.name.as_str(), m.server.as_str(), m.tool.as_str())).collect();
    assert_eq!(methods, [("mcp__mock__lookup", "mock", "lookup"), ("mcp__mock__add", "mock", "add"), ("mcp__issue_tracker__list_issues", "issue-tracker", "list-issues")]);
    assert_eq!(built.servers[1].tools[0].name, "tools.mcp__issue_tracker__list_issues");
    assert!(description.contains(&snapshot.types) && snapshot.types.starts_with("type "));
    let setup = repl_setup(snapshot, &options, limits());
    assert_eq!(setup.methods, ["mcp__mock__lookup", "mcp__mock__add", "mcp__issue_tracker__list_issues"]);
    assert!(setup.shell && setup.read && setup.write && setup.edit);

    // Another pattern, a run's own description, and names that would collide.
    let options: CodeModeOptions = serde_json::from_value(json!({"format": "repl", "tool_pattern": "{tool}", "tool_name": "js",
        "description": "Scripts.\n{{tools}}\nEnd."})).unwrap();
    let built = code_tool(&servers(), &options).unwrap();
    assert_eq!(built.definition["function"]["name"], "js");
    let description = built.definition["function"]["description"].as_str().unwrap();
    assert!(description.starts_with("Scripts.\ntype ") && description.ends_with("\n}\nEnd.") && description.contains("\tlist_issues: (input: "), "{description}");
    let mut twice = servers();
    twice[1].tools.push(tool("lookup", "Another lookup.", json!({"type": "object"})));
    let refused = code_tool(&twice, &options).unwrap_err();
    assert!(refused.contains("both become `tools.lookup`") && refused.contains("{server}"), "{refused}");

    // No MCP server: the shell and the helpers alone, and no word of `tools`.
    let options: CodeModeOptions = serde_json::from_value(json!({"format": "repl"})).unwrap();
    let built = code_tool(&[], &options).unwrap();
    assert!(built.snapshot.namespaces.is_empty() && built.snapshot.types.is_empty() && built.servers.is_empty());
    let description = built.definition["function"]["description"].as_str().unwrap();
    assert!(!description.contains("`tools`") && !description.contains("{{tools}}") && !description.contains("declare const"), "{description}");
    // Nothing to offer: refused.
    let nothing: CodeModeOptions = serde_json::from_value(json!({"format": "repl", "shell": false, "helpers": {"read": false, "write": false, "edit": false}})).unwrap();
    assert!(code_tool(&[], &nothing).unwrap_err().contains("nothing to use"));
}

#[test]
fn tools_whose_names_javascript_reads_its_own_way_are_refused() {
    let named = |names: &[&str]| {
        vec![SelectedServer {
            server_id: 1,
            name: "odd".into(),
            transport: McpTransport::Http,
            tools: names.iter().map(|n| tool(n, "A tool.", json!({"type": "object"}))).collect(),
            instructions: None,
        }]
    };
    let options: CodeModeOptions = serde_json::from_value(json!({"format": "repl", "tool_pattern": "{tool}"})).unwrap();
    let refused = code_tool(&named(&["__proto__", "then", "toJSON", "fine"]), &options).unwrap_err();
    for part in ["\"__proto__ of odd\" would be `tools.__proto__`", "\"then of odd\" would be `tools.then`", "\"toJSON of odd\" would be `tools.toJSON`", "mcp__{server}__{tool}"] {
        assert!(refused.contains(part), "{part}: {refused}");
    }
    assert!(!refused.contains("fine"), "{refused}");
    // With the default pattern the same tools are ordinary methods.
    let options: CodeModeOptions = serde_json::from_value(json!({"format": "repl"})).unwrap();
    let built = code_tool(&named(&["__proto__", "then", "toJSON"]), &options).unwrap();
    let names: Vec<&str> = built.snapshot.namespaces[0].methods.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, ["mcp__odd____proto__", "mcp__odd__then", "mcp__odd__toJSON"]);
}

/// A session with `limits` changed by `change`.
async fn session_with(change: impl FnOnce(&mut ReplLimits)) -> ReplSession {
    let mut l = limits();
    change(&mut l);
    ReplSession::start(setup(l)).await.unwrap()
}

/// `run`, bounded: a script that never ends fails the test instead of hanging it.
async fn bounded(session: &ReplSession, host: &Fake, code: &str, seconds: u64) -> (Value, Execution) {
    tokio::time::timeout(Duration::from_secs(seconds), run(session, host, code)).await.unwrap_or_else(|_| panic!("still running after {seconds} s: {code}"))
}

#[tokio::test]
async fn built_ins_a_script_replaced_do_not_stop_the_repl() {
    let host = Fake::default();
    let s = session_with(|l| l.timeout = Duration::from_secs(1)).await;
    // What the REPL's own bookkeeping would call, replaced by code that never returns.
    let (v, e) = bounded(&s, &host, "for (const name of ['clear', 'keys', 'forEach', 'get', 'set', 'delete']) Map.prototype[name] = function () { for (;;) {} };\nString.prototype.slice = function () { for (;;) {} };\n'patched'", 5).await;
    assert_eq!((v["result"].clone(), e.detail.unwrap().status), (json!("patched"), CodeStatus::Ok));
    let (v, _) = bounded(&s, &host, "console.log('out'); [await $`say x`.text(), await tools.mcp__mock__add({ a: 1, b: 2 })]", 5).await;
    assert_eq!((v["result"].clone(), v["stdout"].clone()), (json!(["x\n", 3]), json!("out\n")));
    // A result whose conversion never ends is the script's own: its time limit ends it.
    let started = Instant::now();
    let (v, e) = bounded(&s, &host, "Array.prototype.toJSON = function () { for (;;) {} };\n[1, 2]", 5).await;
    assert_eq!(e.detail.unwrap().status, CodeStatus::Timeout, "{v}");
    assert!(started.elapsed() < Duration::from_secs(3), "{:?}", started.elapsed());
    // A toJSON on every object that answers nothing: the script ends without a result.
    let (v, e) = bounded(&s, &host, "delete Array.prototype.toJSON; Object.prototype.toJSON = () => undefined;\nconsole.log('still here');\n({ a: 1 })", 5).await;
    assert_eq!((v.get("result"), v["stdout"].clone(), e.detail.unwrap().status), (None, json!("still here\n"), CodeStatus::Ok));
    assert_eq!(bounded(&s, &host, "delete Object.prototype.toJSON; [1, 2].length", 5).await.0["result"], 2);
}

#[tokio::test]
async fn what_a_script_does_to_the_built_ins_does_not_reach_the_repls_calls() {
    let host = Fake::default();
    let s = session().await;
    let patch = "Object.prototype.error = 'polluted';\n\
                 Promise.prototype.catch = function () { throw new Error('my own catch') };\n\
                 Function.prototype.call = function () { throw new Error('my own call') };\n\
                 Array.prototype.push = function () { return 0 };\n'patched'";
    let (v, _) = run(&s, &host, patch).await;
    assert_eq!(v["result"], "patched", "{v}");
    let (v, e) = run(&s, &host, "await write('z.txt', 'z');\n[await read('z.txt'), await $`say ${['a b', 'c']}`.text(), await tools.mcp__mock__add({ a: 1, b: 2 })]").await;
    assert_eq!(v["result"], json!(["z", "\"a b\" c\n", 3]), "{v}");
    assert_eq!(v["toolsUsed"], json!(["Write", "Read", "Bash", "mcp__mock__add"]));
    assert!(e.detail.unwrap().calls.iter().all(|c| !c.is_error));
    // A script that throws still ends with its error, and the sample goes on. (The error's stack,
    // and so its line, is built with the push this script replaced.)
    let (v, e) = run(&s, &host, "throw new Error('mine')").await;
    assert_eq!((v["error"].clone(), e.detail.unwrap().status), (json!("Error: mine"), CodeStatus::Error));
}

#[tokio::test]
async fn half_of_a_character_never_becomes_an_empty_call() {
    let host = Fake::default();
    let s = session().await;
    let lone = "const lone = '\u{1f600}'.slice(0, 1);\n";
    // A command with it is refused, as in Bun, and nothing runs.
    let (v, e) = run(&s, &host, &format!("{lone}await $`say ${{lone}}`.text().catch((e) => e.message)")).await;
    assert_eq!(v["result"], "Shell script string contains invalid UTF-16");
    assert!(e.detail.unwrap().calls.is_empty() && host.commands.lock().unwrap().is_empty());
    // In a variable's value it becomes U+FFFD, as in Bun.
    assert_eq!(run(&s, &host, &format!("{lone}await $`env NAME`.env({{ NAME: 'a' + lone }}).text()")).await.0["result"], "a\u{fffd}\n");
    // No file name can hold it.
    let (v, _) = run(&s, &host, &format!("{lone}await write('w' + lone, 'x').catch((e) => e.message)")).await;
    assert_eq!(v["result"], "write(path, text): path has half of a character (a lone UTF-16 surrogate), which no file name can hold");
    // In a text, a tool's argument or the output it is U+FFFD, and the call runs with all its arguments.
    let (v, e) = run(&s, &host, &format!("{lone}await write('t.txt', 'note ' + lone);\nconsole.log('out ' + lone);\n[await read('t.txt'), await tools.mcp__mock__lookup({{ query: 'q' + lone, [lone]: 1 }}), 'r' + lone]")).await;
    assert_eq!(v["result"], json!(["note \u{fffd}", "Entry for q\u{fffd}", "r\u{fffd}"]), "{v}");
    assert_eq!(v["stdout"], "out \u{fffd}\n");
    let calls = e.detail.unwrap().calls;
    assert_eq!(calls[2].arguments, json!({"query": "q\u{fffd}", "\u{fffd}": 1}));
    // A thrown error, and output cut in the middle of a pair, leave the sample going.
    assert_eq!(run(&s, &host, &format!("{lone}throw new Error('bad ' + lone)")).await.0["error"], "Error: bad \u{fffd} (line 2)");
    let (v, e) = run(&s, &host, "console.log('\u{1f600}'.repeat(600000)); 'done'").await;
    assert_eq!(v["result"], "done");
    let kept = e.detail.unwrap().stdout.unwrap();
    assert!(kept.starts_with('\u{1f600}') && kept.ends_with("\u{1f600}\n") && !kept.contains('\u{fffd}'), "{}", kept.len());
}

#[tokio::test]
async fn work_left_running_after_a_timeout_does_not_reach_the_next_script() {
    let host = Fake::default();
    let s = session_with(|l| l.timeout = Duration::from_secs(2)).await;
    let chains = "globalThis.ticks = 0;\nfor (let i = 0; i < 20000; i++) (async () => { for (;;) { await null; if (++ticks % 100000 === 0) { console.log('tick from script 1'); $`say from script 1`.quiet().catch(() => {}); } } })();\nawait new Promise(() => {});";
    let (v, e) = bounded(&s, &host, chains, 15).await;
    assert_eq!(e.detail.unwrap().status, CodeStatus::Timeout, "{v}");
    // Each interrupt ends one chain, and QuickJS checks for one only every 10,000 steps: most of
    // the chains outlive the second after the timeout, and a fresh context takes over.
    let error = v["error"].as_str().unwrap();
    assert!(error.starts_with("The script ran past its time limit of 2 seconds and was stopped. What the script left running could not be stopped, so the REPL was started again"), "{error}");
    let (v, e) = bounded(&s, &host, "console.log('second'); typeof ticks", 15).await;
    assert_eq!((v["stdout"].clone(), v["result"].clone(), e.detail.as_ref().unwrap().calls.len()), (json!("second\n"), json!("undefined"), 0), "{v}");
}

#[tokio::test]
async fn running_out_of_memory_while_taking_an_answer_ends_the_script_at_once() {
    let host = Fake::default();
    host.files.lock().unwrap().insert("big.txt".into(), "x".repeat(1 << 20));
    let s = session_with(|l| {
        l.memory_bytes = 8 << 20;
        l.timeout = Duration::from_secs(10);
    })
    .await;
    let started = Instant::now();
    let (v, e) = bounded(&s, &host, "globalThis.kept = [];\nfor (let i = 0; i < 50; i++) { console.log('before ' + i); kept.push(await read('big.txt')); }", 20).await;
    assert!(started.elapsed() < Duration::from_secs(5), "{:?}", started.elapsed());
    let detail = e.detail.unwrap();
    assert_eq!((detail.status, v["error"].as_str()), (CodeStatus::MemoryLimit, Some("The script ran out of memory: the limit is 8 MB.")), "{v}");
    // The read whose answer did not fit is not recorded as one the script got.
    let last = detail.calls.last().unwrap();
    assert!(last.is_error && last.result.contains("ran out of memory"), "{last:?}");
    // What the script keeps counts for the next one, and the model is told so.
    let (v, e) = run(&s, &host, "const more = []; for (let i = 0; i < 8; i++) more.push('y'.repeat(1 << 20)); more.length").await;
    assert_eq!(e.detail.unwrap().status, CodeStatus::MemoryLimit, "{v}");
    assert!(v["error"].as_str().unwrap().ends_with("What earlier scripts keep in variables counts toward it: set what is no longer needed to null."), "{v}");
    assert_eq!(run(&s, &host, "kept = null; more = null; [1, 2, 3].map((x) => x * 2)").await.0["result"], json!([2, 4, 6]));
}

#[tokio::test]
async fn a_memory_error_that_could_not_be_made_is_still_a_memory_error() {
    let host = Fake::default();
    let s = session_with(|l| l.memory_bytes = 16 << 20).await;
    // Small objects to the last byte: QuickJS cannot make its error, and throws null.
    let (v, e) = run(&s, &host, "let head = null;\nfor (;;) head = { next: head };").await;
    assert_eq!((v["error"].as_str(), e.detail.unwrap().status), (Some("The script ran out of memory: the limit is 16 MB."), CodeStatus::MemoryLimit));
    // The memory is still held: a script that needs a little more ends the same way, and says why.
    let (v, e) = run(&s, &host, "const many = []; for (let i = 0; i < 100000; i++) many.push({ i }); many.length").await;
    assert_eq!(e.detail.unwrap().status, CodeStatus::MemoryLimit, "{v}");
    assert!(v["error"].as_str().unwrap().contains("set what is no longer needed to null"), "{v}");
    let (v, _) = run(&s, &host, "head = null; many = null; [1, 2, 3].map((x) => x * 2)").await;
    assert_eq!(v["result"], json!([2, 4, 6]), "{v}");
    // A script that throws its own error with that text is not out of memory.
    let (v, e) = run(&s, &host, "throw new Error('out of memory')").await;
    assert_eq!((v["error"].as_str(), e.detail.unwrap().status), (Some("Error: out of memory (line 1)"), CodeStatus::Error));
}

#[tokio::test]
async fn calls_over_the_limit_are_counted_not_recorded() {
    let host = Fake::default();
    host.files.lock().unwrap().insert("a.txt".into(), "a".into());
    let s = session_with(|l| l.store_chars = 100).await;
    let (v, e) = run(&s, &host, "const all = [];\nfor (let i = 0; i < 1500; i++) all.push(read('a.txt').catch((e) => e.message));\n(await Promise.all(all)).filter((m) => m.startsWith('Too many')).length").await;
    assert_eq!(v["result"], 500);
    let calls = e.detail.unwrap().calls;
    assert_eq!(calls.len(), 1001);
    assert_eq!(calls[1000].result, "Too many calls in one script (the limit is 1000). This call and the 499 after it were refused.");
    // Long texts are stored cut, and say so: the path, a written text, a command.
    let long = "p".repeat(300);
    let (_, e) = run(&s, &host, &format!("await read('{long}').catch(() => {{}}); await write('w.txt', 'x'.repeat(500)); await $`say ${{'y'.repeat(500)}}`.quiet()")).await;
    let calls = e.detail.unwrap().calls;
    assert!(calls[0].arguments["path"].as_str().unwrap().len() < 200 && calls.iter().all(|c| c.truncated), "{calls:?}");
    assert_eq!(calls[1].result, "Wrote w.txt.");
}

#[tokio::test]
async fn a_write_still_running_when_its_script_ends_is_recorded_as_it_ended() {
    let host = Fake::default();
    let s = session().await;
    let (v, e) = run(&s, &host, "write('slow-x.txt', 'v2'); 'returned'").await;
    assert_eq!(v["result"], "returned");
    let call = &e.detail.unwrap().calls[0];
    assert_eq!((call.is_error, call.result.as_str()), (false, "Wrote slow-x.txt."));
    assert_eq!(run(&s, &host, "await read('slow-x.txt')").await.0["result"], "v2");
}

#[tokio::test]
async fn a_call_kept_from_an_ended_script_answers_at_once() {
    let host = Fake::default();
    let s = session().await;
    run(&s, &host, "globalThis.p = tools.mcp__mock__slow({ seconds: 5 }); globalThis.c = $`wait 5`.quiet(); c.run(); 'started'").await;
    let started = Instant::now();
    let (v, _) = run(&s, &host, "[await p.catch((e) => e.message), await c.catch((e) => e.message)]").await;
    let ended = "The script that made this call ended before the call finished.";
    assert_eq!(v["result"], json!([ended, ended]));
    assert!(started.elapsed() < Duration::from_millis(500), "{:?}", started.elapsed());
}

#[tokio::test]
async fn values_go_where_bash_reads_them_as_words_or_not_at_all() {
    let host = Fake::default();
    let s = session().await;
    let command = |code: String| {
        let (host, s) = (&host, &s);
        async move {
            let (v, _) = run(s, host, &format!("await {code}.nothrow().quiet(); 0")).await;
            assert_eq!(v["result"], 0, "{v}");
            host.commands.lock().unwrap().last().cloned().unwrap()
        }
    };
    let refused = |code: &'static str| {
        let (host, s) = (&host, &s);
        async move {
            let before = host.commands.lock().unwrap().len();
            let (v, _) = run(s, host, &format!("const v = 'x; touch pwned.txt';\nawait {code}.nothrow()")).await;
            assert_eq!(host.commands.lock().unwrap().len(), before, "{code}");
            v["error"].as_str().unwrap_or_else(|| panic!("{code}: {v}")).to_string()
        }
    };
    // After a here-document, values are words again, whatever its text holds.
    let after = command("$`cat > a.txt <<'EOF'\nIt's a \"readme\".\nEOF\nrm -f ${'my notes.txt'}`".into()).await;
    assert_eq!(after, "cat > a.txt <<'EOF'\nIt's a \"readme\".\nEOF\nrm -f \"my notes.txt\"");
    let tabs = command("$`cat <<-END && say ${'a b'}\n\tdon't\n\tEND\nsay ${'c d'}`".into()).await;
    assert_eq!(tabs, "cat <<-END && say \"a b\"\n\tdon't\n\tEND\nsay \"c d\"");
    // In a here-document's text or delimiter, or inside backticks: refused.
    let text = refused("$`cat > f <<'EOF'\n${v}\nEOF`").await;
    assert!(text.starts_with("Error: A value cannot go inside the text of a here-document (<<)") && text.contains("write(path, text)"), "{text}");
    assert!(refused("$`cat > f <<EOF\nnote: ${v}\nEOF`").await.contains("text of a here-document"));
    assert!(refused("$`cat <<${v}`").await.contains("the delimiter of a here-document"));
    assert!(refused("$`echo ${{ raw: '`' }}${v}`").await.contains("inside backticks"));
    // A comment: the value stays in it.
    assert_eq!(command("$`say build # ${'fixes #12\\nsay INJECTED #'}`".into()).await, "say build # \"fixes #12 say INJECTED #\"");
    let comment = command("$`\n# ${'Fix login'} isn't merged\nsay ${'main; say INJECTED'}\n`".into()).await;
    assert_eq!(comment, "\n# \"Fix login\" isn't merged\nsay \"main; say INJECTED\"\n");
    // A `case` or a comment inside $(...): where it ends is not known, so what follows is refused.
    assert!(refused("$`echo \"$(case x in x) echo ${v};; esac)\"`").await.contains("`case` inside $(...)"));
    assert!(refused("$`echo $(say a # )\n) ${v}`").await.contains("a comment inside $(...)"));
    // Arithmetic is neither a comment nor a here-document.
    assert_eq!(command("$`say $(( 16#ff << 1 )) ${'a b'}`".into()).await, "say $(( 16#ff << 1 )) \"a b\"");
    // A value never joins what stands before it into a parameter, a home folder or a brace expansion.
    assert_eq!(command("$`say $${'HOME'} \"$${'HOME'}\" ~${'root'}`".into()).await, r#"say \$HOME "\$HOME" ~"root""#);
    assert_eq!(command("$`say {a,${'b,c'}} {${'1..3'}} ${'../x'}`".into()).await, r#"say {a,"b,c"} {"1..3"} "../x""#);
    // A folder: `cd` on a line of its own, and a relative one never read as an option.
    host.commands.lock().unwrap().clear();
    run(&s, &host, "await $`say a; say b`.cwd('-P').nothrow(); await $``.cwd('/tmp').nothrow()").await;
    assert_eq!(*host.commands.lock().unwrap(), ["cd './-P' || exit 1\nsay a; say b", "cd '/tmp' || exit 1\n"]);
}
