//! What bash makes of the command text `$` builds: each test runs scripts whose commands go to
//! the computer's own bash, in a folder of their own, and checks what the commands did. These are
//! the cases where a value could otherwise end a here-document or a comment, join a parameter, or
//! run as a command (docs/tools.md, Shell commands). The commands are the tests' own and run
//! without the sandbox; crates/engine/tests/repl.rs runs scripts in the sandbox.
//!
//! Where the computer has no bash (Windows), the tests print SKIPPED and return.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use futures::future::BoxFuture;
use serde_json::{json, Map, Value};
use stellarator_api::{CodeStatus, LiveCode};
use stellarator_codemode::{CallAnswer, Execution, FileOp, HostError, ReplHost, ReplLimits, ReplSession, ReplSetup, ShellResult};

/// Runs commands with `bash -c` in `dir`, with a short environment of its own.
struct Bash {
    dir: PathBuf,
}

impl Drop for Bash {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

impl ReplHost for Bash {
    fn route(&self, _method: &str) -> Option<(String, String)> {
        None
    }
    fn tool(&self, method: String, _arguments: Option<Map<String, Value>>) -> BoxFuture<'_, CallAnswer> {
        Box::pin(async move { CallAnswer::Thrown(format!("Tool \"{method}\" not found")) })
    }
    fn shell(&self, command: String, env: Vec<(String, String)>, time_left: Duration) -> BoxFuture<'_, Result<ShellResult, HostError>> {
        Box::pin(async move {
            let child = tokio::process::Command::new("bash")
                .arg("-c")
                .arg(&command)
                .current_dir(&self.dir)
                .env_clear()
                .env("PATH", "/usr/local/bin:/usr/bin:/bin")
                .env("HOME", self.dir.join("home"))
                .env("LANG", "C.UTF-8")
                .envs(env)
                .kill_on_drop(true)
                .output();
            let out = tokio::time::timeout(time_left, child).await.map_err(|_| HostError::Thrown("timed out".into()))?.map_err(|e| HostError::Fatal(e.to_string()))?;
            Ok(ShellResult {
                exit_code: out.status.code(),
                stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
                stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
                ..ShellResult::default()
            })
        })
    }
    fn file(&self, op: FileOp) -> BoxFuture<'_, Result<String, HostError>> {
        Box::pin(async move {
            match op {
                FileOp::Write { path, text } => std::fs::write(self.dir.join(path), text).map(|()| String::new()).map_err(|e| HostError::Thrown(e.to_string())),
                FileOp::Read { path } => std::fs::read_to_string(self.dir.join(path)).map_err(|e| HostError::Thrown(e.to_string())),
                FileOp::Edit { .. } => Err(HostError::Thrown("no edit here".into())),
            }
        })
    }
}

/// A sample: a folder of its own, and a context. None where there is no bash to run commands.
async fn sample(test: &str) -> Option<(Bash, ReplSession)> {
    static N: AtomicUsize = AtomicUsize::new(0);
    let bash = std::process::Command::new("bash").args(["-c", "exit 0"]).status();
    if cfg!(windows) || !bash.is_ok_and(|s| s.success()) {
        println!("SKIPPED {test}: no bash on this computer");
        return None;
    }
    let dir = std::env::temp_dir().join(format!("repl-bash-{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
    std::fs::create_dir_all(dir.join("home")).unwrap();
    let limits = ReplLimits { timeout: Duration::from_secs(10), memory_bytes: 64 << 20, budget: None, store_chars: 20_000 };
    let setup = ReplSetup { tool_name: "REPL".into(), shell: true, read: true, write: true, edit: false, methods: Vec::new(), limits };
    Some((Bash { dir }, ReplSession::start(setup).await.unwrap()))
}

async fn run(session: &ReplSession, host: &Bash, code: &str) -> (Value, Execution) {
    let e = session.run(&json!({ "code": code }).to_string(), host, &|_: &LiveCode| {}).await.unwrap();
    (serde_json::from_str(&e.content).unwrap(), e)
}

/// The files in the sample's folder.
fn files(host: &Bash) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(&host.dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

#[tokio::test]
async fn values_around_here_documents_stay_values() {
    let Some((host, s)) = sample("values_around_here_documents_stay_values").await else { return };
    // An apostrophe in a here-document's text leaves the value after it one argument.
    run(&s, &host, "await write('my', 'an unrelated file\\n'); await write('my notes.txt', 'the file to delete\\n')").await;
    let script = "const file = 'my notes.txt';\nconst r = await $`cat > README.md <<'EOF'\nIt's a readme.\nEOF\nrm -f ${file}`.nothrow();\nr.exitCode";
    let (v, _) = run(&s, &host, script).await;
    assert_eq!(v["result"], 0, "{v}");
    assert_eq!(files(&host), ["README.md", "home", "my"]);
    assert_eq!(std::fs::read_to_string(host.dir.join("README.md")).unwrap(), "It's a readme.\n");
    let script = "await $`cat > a.txt <<'EOF'\ndon't panic\nEOF\nprintf '%s|' ${'x; touch pwned.txt'}`.text()";
    assert_eq!(run(&s, &host, script).await.0["result"], "x; touch pwned.txt|");
    // A value inside the text, quoted or not, is refused: nothing runs, nothing is written.
    for script in [
        "await $`cat > cfg.json <<'EOF'\n${'{\"cost\": \"$5\"}'}\nEOF`",
        "await $`cat > note.txt <<'EOF'\n${'line one\\nEOF\\ntouch pwned.txt'}\nEOF`",
        "await $`cat > NOTES.md <<EOF\nDon't close: ${'$(touch pwned.txt)'}\nEOF`",
    ] {
        let (v, e) = run(&s, &host, script).await;
        assert!(v["error"].as_str().unwrap().starts_with("Error: A value cannot go inside the text of a here-document (<<)"), "{v}");
        assert!(e.detail.unwrap().calls.is_empty());
    }
    assert_eq!(files(&host), ["README.md", "a.txt", "home", "my"]);
    // What the error suggests works.
    let script = "await write('cfg.json', '{\"cost\": \"$5\"}\\n');\nawait $`printf '%s\\n' ${'line one\\nEOF'} > note.txt`;\n[await read('cfg.json'), await read('note.txt')]";
    assert_eq!(run(&s, &host, script).await.0["result"], json!(["{\"cost\": \"$5\"}\n", "line one\nEOF\n"]));
}

#[tokio::test]
async fn a_value_in_a_comment_stays_in_the_comment() {
    let Some((host, s)) = sample("a_value_in_a_comment_stays_in_the_comment").await else { return };
    let script = "const fromTool = 'fixes #12\\ntouch pwned-1.txt #';\nawait $`echo build # ${fromTool}`.text()";
    assert_eq!(run(&s, &host, script).await.0["result"], "build\n");
    let script = "await $`\n# ${'Fix login'} isn't merged yet\necho ${'main; touch pwned-2.txt'}\n`.text()";
    assert_eq!(run(&s, &host, script).await.0["result"], "main; touch pwned-2.txt\n");
    // After a `case` inside $(...) the end of the substitution is not known: refused.
    let script = "await $`echo \"$(case x in x) echo ${'b; touch pwned-3.txt'};; esac)\"`.text()";
    let (v, _) = run(&s, &host, script).await;
    assert!(v["error"].as_str().unwrap().contains("`case` inside $(...)"), "{v}");
    assert_eq!(files(&host), ["home"]);
}

#[tokio::test]
async fn a_value_does_not_join_what_stands_before_it() {
    let Some((host, s)) = sample("a_value_does_not_join_what_stands_before_it").await else { return };
    let script = "[await $`printf '%s|' $${'HOME'} \"$${'HOME'}\" ~${'root'}`.text(), await $`echo Total: $${42}`.text(),\n\
                  await $`printf '%s|' {a,${'b,c'}} {${'1..3'}} ${'../x'}`.text()]";
    assert_eq!(run(&s, &host, script).await.0["result"], json!(["$HOME|$HOME|~root|", "Total: $42\n", "a|b,c|{1..3}|../x|"]));
}

#[tokio::test]
async fn a_command_in_another_folder_runs_there_or_not_at_all() {
    let Some((host, s)) = sample("a_command_in_another_folder_runs_there_or_not_at_all").await else { return };
    run(&s, &host, "await write('important.txt', 'keep'); await $`mkdir sub`").await;
    // A folder that is not there: nothing of the command runs, and it fails.
    let (v, e) = run(&s, &host, "await $`echo start; rm -f important.txt; echo removed`.cwd('subb')").await;
    assert_eq!(e.detail.unwrap().status, CodeStatus::Error);
    assert!(v["error"].as_str().unwrap().starts_with("ShellError: Failed with exit code 1"), "{v}");
    assert_eq!(files(&host), ["home", "important.txt", "sub"]);
    // All of the command runs in the folder, including after `;`, `&` and a line break.
    let (v, _) = run(&s, &host, "await $`pwd; sleep 0 & pwd\nbasename \"$PWD\"`.cwd('sub').text()").await;
    let lines: Vec<&str> = v["result"].as_str().unwrap().lines().collect();
    assert!(lines.len() == 3 && lines[0].ends_with("/sub") && lines[1].ends_with("/sub") && lines[2] == "sub", "{v}");
    // A folder named like an option is a folder, and an empty command only enters it.
    let (v, _) = run(&s, &host, "[await $`pwd`.cwd('-P').nothrow().then((o) => o.exitCode), await $``.cwd('sub').text()]").await;
    assert_eq!(v["result"], json!([1, ""]));
}
