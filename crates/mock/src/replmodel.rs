//! The tool model's REPL: when the request's only tool is Stellarator's `REPL` tool (one `code`
//! parameter, and a description that says it runs JavaScript in a REPL), `mock-tools` writes
//! scripts for it, one per request, then answers from their results.
//!
//! The script's shape follows the prompt, and the description says what a script may use (`$`
//! when it has a shell, the file helpers that are on, the methods of `tools`):
//!
//! | In the prompt | The script |
//! | --- | --- |
//! | `repl:shell` | a command's output with `.text()` |
//! | `repl:nothrow` | a failing command with `.nothrow()`, its exit code and stderr returned |
//! | `repl:edit` | `write`, then `edit`, then `read` of one file |
//! | `repl:example` | the example of Claude Code's page: find a file with a command, edit it, return the path and a command's promise |
//! | `repl:tool` | one tool call |
//! | `repl:loop` | a loop over tool calls, with a `console.log` |
//! | `repl:throw` | output, then an uncaught error |
//! | `repl:state` | two scripts: the first declares variables, the second uses them |
//! | `repl:slow` | a command (or the `slow` tool) that takes a second, for the live view |
//! | `repl:syntax`, `repl:infinite`, `repl:memory` | invalid JavaScript, `while (true) {}`, allocation without end |
//! | `repl:script` | the rest of the prompt as the script; lines of `---` separate the scripts of successive requests |
//!
//! Without one, a hash of the prompt picks among the shapes the description allows.

use serde_json::Value;

use crate::codemodel::declared_methods;

/// True when `tools` is the one `REPL` tool.
pub fn is_repl_tool(tools: &[(String, Value, String)]) -> bool {
    tools.len() == 1
        && tools[0].1.pointer("/properties/code/type").and_then(Value::as_str) == Some("string")
        && (tools[0].0 == "REPL" || tools[0].2.contains("in a REPL"))
}

/// What a description says a script has.
struct Offered {
    shell: bool,
    read: bool,
    write: bool,
    edit: bool,
    /// The methods of `tools`.
    tools: Vec<String>,
}

fn offered(description: &str) -> Offered {
    Offered {
        shell: description.contains("$`"),
        read: description.contains("read(path)"),
        write: description.contains("write(path, text)"),
        edit: description.contains("edit(path, oldText, newText)"),
        tools: declared_methods(description).into_iter().find(|(name, _)| name == "tools").map(|(_, methods)| methods).unwrap_or_default(),
    }
}

/// The scripts of a `repl:script` prompt: what follows the marker, split at lines of `---`.
fn written_scripts(prompt: &str) -> Option<Vec<String>> {
    let (_, rest) = prompt.split_once("repl:script")?;
    let mut scripts = vec![String::new()];
    for line in rest.trim_start_matches([' ', '\t']).trim_start_matches('\n').lines() {
        if line.trim() == "---" {
            scripts.push(String::new());
        } else if let Some(last) = scripts.last_mut() {
            if !last.is_empty() {
                last.push('\n');
            }
            last.push_str(line);
        }
    }
    Some(scripts)
}

/// The next script for the `REPL` tool, and what the reasoning says about it; None when the work
/// is done and the answer is due. `results` counts the tool messages since the question;
/// `keep_going` is the model that never answers.
pub fn write_script(description: &str, prompt: &str, results: usize, hash: u64, keep_going: bool) -> Option<(String, String)> {
    if let Some(scripts) = written_scripts(prompt) {
        let at = if keep_going { results.min(scripts.len() - 1) } else { results };
        let script = scripts.get(at)?.clone();
        return Some((script, format!("I'll run script {} of {} in the REPL.", at + 1, scripts.len())));
    }
    let has = offered(description);
    let find = |name: &str| has.tools.iter().find(|m| *m == name || m.ends_with(&format!("__{name}"))).cloned();
    let first_tool = find("lookup").or_else(|| has.tools.first().cloned());
    let words: String = prompt
        .split_whitespace()
        .filter(|w| !w.starts_with("repl:") && !w.starts_with("tool:") && *w != "badargs")
        .take(4)
        .collect::<Vec<_>>()
        .join(" ")
        .replace(['"', '\\', '`', '$'], "'");
    let nums: Vec<f64> = prompt
        .split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .filter_map(|w| w.trim_matches('.').parse::<f64>().ok())
        .collect();
    let args_for = |method: &str| -> String {
        let (a, b) = (nums.first().copied().unwrap_or(2.0), nums.get(1).copied().unwrap_or(3.0));
        let name = method.rsplit("__").next().unwrap_or(method);
        match name {
            "lookup" => format!("{{ query: \"{words}\" }}"),
            "add" => format!("{{ a: {a}, b: {b} }}"),
            "fail" => "{ reason: \"checking\" }".to_string(),
            "slow" => "{ seconds: 1 }".to_string(),
            "repeat" => "{ text: \"ab\", times: 3 }".to_string(),
            _ => "{}".to_string(),
        }
    };
    // The shapes this description allows, for a prompt that names none.
    let mut allowed: Vec<&str> = Vec::new();
    if has.shell {
        allowed.extend(["shell", "nothrow"]);
    }
    if has.read && has.write && has.edit {
        allowed.push("edit");
    }
    if first_tool.is_some() {
        allowed.extend(["tool", "loop"]);
    }
    let named = ["shell", "nothrow", "edit", "example", "tool", "loop", "throw", "state", "slow", "syntax", "infinite", "memory"]
        .into_iter()
        .find(|s| prompt.contains(&format!("repl:{s}")));
    let shape = named.or_else(|| (!allowed.is_empty()).then(|| allowed[(hash % allowed.len() as u64) as usize])).unwrap_or("state");
    // A shape that needs a tool, in a run without tools: the scripts that need nothing.
    let shape = if matches!(shape, "tool" | "loop") && first_tool.is_none() { "state" } else { shape };
    let scripts: Vec<String> = match shape {
        "shell" => vec![format!("const out = await $`echo {}`.text();\nout.trim()", if words.is_empty() { "hello".into() } else { words.clone() })],
        "nothrow" => vec!["const listed = await $`ls no-such-file.txt`.nothrow().quiet();\n({ exitCode: listed.exitCode, stderr: listed.stderr.trim() })".to_string()],
        "edit" => vec![
            "await write(\"notes/retry.txt\", \"maxAttempts: 3\\n\");\nawait edit(\"notes/retry.txt\", \"maxAttempts: 3\", \"maxAttempts: 5\");\n(await read(\"notes/retry.txt\")).trim()"
                .to_string(),
        ],
        "example" => vec![
            "const files = await $`grep -rl \"maxAttempts: 3\" .`.text();\nconst target = files.trim().split(\"\\n\")[0];\nawait edit(target, \"maxAttempts: 3\", \"maxAttempts: 5\");\n({ edited: target, check: $`grep -c \"maxAttempts: 5\" ${target}`.nothrow() });"
                .to_string(),
        ],
        "tool" => {
            let tool = first_tool.clone().unwrap_or_default();
            vec![format!("const result = await tools.{tool}({});\nresult", args_for(&tool))]
        }
        "loop" => {
            let tool = first_tool.clone().unwrap_or_default();
            let call = if tool.rsplit("__").next() == Some("lookup") { format!("tools.{tool}({{ query }})") } else { format!("tools.{tool}({})", args_for(&tool)) };
            vec![format!(
                "const results = [];\nfor (const query of [\"{words}\", \"{words} history\"]) {{\n  results.push(await {call});\n}}\nconsole.log(\"looked up\", results.length);\nresults"
            )]
        }
        "throw" => vec!["console.log(\"before the error\");\nthrow new Error(\"This script fails on purpose.\");".to_string()],
        "slow" => match find("slow") {
            Some(tool) if !has.shell => vec![format!("await tools.{tool}({{ seconds: 1 }})")],
            _ => vec!["await $`sleep 1`;\n\"waited\"".to_string()],
        },
        "syntax" => vec!["const value = ;\nvalue +".to_string()],
        "infinite" => vec!["let n = 0;\nwhile (true) {\n  n++;\n}".to_string()],
        "memory" => vec!["const parts = [];\nfor (;;) parts.push(\"x\".repeat(1 << 16) + parts.length);".to_string()],
        // Two scripts: what the first declares is there in the second.
        _ => vec!["let counter = 41;\nconst label = \"kept\";\ncounter".to_string(), "counter += 1;\n({ counter, label })".to_string()],
    };
    let at = if keep_going { results.min(scripts.len() - 1) } else { results };
    let script = scripts.get(at)?.clone();
    let reasoning = if at == 0 {
        format!("I'll write a script for the REPL ({shape}).")
    } else {
        "The first script's variables are still defined. I'll use them in a second script.".to_string()
    };
    Some((script, reasoning))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const DESCRIPTION: &str = "Run JavaScript in a REPL.\n\nShell: $`command` runs the command with bash.\n\nFiles:\n- `await read(path)` gives the \
        file's text.\n- `await write(path, text)` creates the file.\n- `await edit(path, oldText, newText)` replaces.\n\nTools:\ntype \
        Mcp__mock__lookupInput = {\n    query: string;\n}\n\ndeclare const tools: {\n\t/**\n\t * Look up.\n\t */\n\tmcp__mock__lookup: (input: \
        Mcp__mock__lookupInput) => Promise<unknown>;\n\n\t/**\n\t * Add.\n\t */\n\tmcp__mock__add: (input: AddInput) => Promise<unknown>;\n}";

    fn tool(name: &str, description: &str) -> Vec<(String, Value, String)> {
        vec![(name.to_string(), json!({"type": "object", "properties": {"code": {"type": "string"}}}), description.to_string())]
    }

    #[test]
    fn the_repl_tool_is_told_from_the_code_mode_tools() {
        assert!(is_repl_tool(&tool("REPL", "Anything.")));
        assert!(is_repl_tool(&tool("js", DESCRIPTION)));
        assert!(!is_repl_tool(&tool("codemode", "Execute code to achieve a goal.\n\ndeclare const mock: {\n}")));
        assert!(!is_repl_tool(&[("REPL".to_string(), json!({"type": "object", "properties": {"query": {"type": "string"}}}), String::new())]));
    }

    #[test]
    fn scripts_follow_the_prompt_and_the_description() {
        let script = |prompt: &str, results: usize| write_script(DESCRIPTION, prompt, results, 0, false).map(|(s, _)| s);
        assert_eq!(script("tide tables repl:shell", 0).unwrap(), "const out = await $`echo tide tables`.text();\nout.trim()");
        assert_eq!(script("tide tables repl:shell", 1), None);
        assert!(script("x repl:nothrow", 0).unwrap().contains(".nothrow().quiet()"));
        assert!(script("x repl:edit", 0).unwrap().contains("await edit(\"notes/retry.txt\", \"maxAttempts: 3\", \"maxAttempts: 5\")"));
        assert_eq!(script("tides repl:tool", 0).unwrap(), "const result = await tools.mcp__mock__lookup({ query: \"tides\" });\nresult");
        assert!(script("tides repl:loop", 0).unwrap().contains("results.push(await tools.mcp__mock__lookup({ query }));"));
        // State: two scripts, then the answer.
        assert_eq!(script("x repl:state", 0).unwrap(), "let counter = 41;\nconst label = \"kept\";\ncounter");
        assert_eq!(script("x repl:state", 1).unwrap(), "counter += 1;\n({ counter, label })");
        assert_eq!(script("x repl:state", 2), None);
        // The model that never answers repeats its last script.
        assert!(write_script(DESCRIPTION, "x repl:state", 5, 0, true).unwrap().0.starts_with("counter += 1"));
        // Without a shape: one the description allows.
        let only_files = "Run JavaScript in a REPL.\n- `await read(path)`\n- `await write(path, text)`\n- `await edit(path, oldText, newText)`";
        assert!(write_script(only_files, "no shape", 0, 7, false).unwrap().0.starts_with("await write("));
        // A description that offers nothing known: the scripts that need nothing.
        assert!(write_script("Run JavaScript in a REPL.", "no shape", 0, 0, false).unwrap().0.starts_with("let counter = 41;"));
    }

    #[test]
    fn a_prompt_can_carry_its_scripts() {
        let prompt = "Do this repl:script\nconst a = 1;\na + 1\n---\na + 2";
        assert_eq!(write_script("", prompt, 0, 0, false).unwrap().0, "const a = 1;\na + 1");
        assert_eq!(write_script("", prompt, 1, 0, false).unwrap().0, "a + 2");
        assert_eq!(write_script("", prompt, 2, 0, false), None);
        assert_eq!(write_script("", "repl:script 1 + 1", 0, 0, false).unwrap().0, "1 + 1");
    }
}
