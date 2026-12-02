"""Runs in the repl format of code mode: the mock model `mock-tools` writes scripts for the `REPL`
tool, which run in a JavaScript context kept for each sample.

The contract server runs in server mode. Without STELLARATOR_ALLOW_SHELL=1 a run with the shell
or a workspace template is refused (403), and the tests of the shell are skipped; the run with
the file helpers and MCP tools alone works everywhere. To run the shell's tests, start the suite
with STELLARATOR_ALLOW_SHELL=1 in the environment on a machine whose sandbox works (macOS, or
Linux 6.2 or later). With the shell allowed, a sandbox that does not work fails the shell's test
in CI (`CI` set) and with STELLARATOR_REQUIRE_SANDBOX=1, and is skipped with its reason elsewhere.
A run whose commands have the network also needs STELLARATOR_ALLOW_SHELL_NETWORK=1."""

from __future__ import annotations

import json
import os
import time

import pytest

from shapes import RUN, SAMPLE, SAMPLE_SUMMARY, SETTINGS, TOOL_SNAPSHOT, ListOf, check, check_trace
from support import assert_error, list_samples, wait_run

SHELL_BLOCKED = "Shell commands run on this machine, so the shell is off in server mode"
TEMPLATE_BLOCKED = "A workspace template is a folder of this machine, so templates are off in server mode"
NETWORK_BLOCKED = "With the network on, a command can reach this machine's own services, Stellarator's API among them"


def sandbox_required() -> bool:
    """Whether a server that allows the shell but has no working sandbox fails the shell's test
    instead of skipping it: in CI and with STELLARATOR_REQUIRE_SANDBOX=1."""

    def on(name: str) -> bool:
        return os.environ.get(name, "").strip().lower() not in ("", "0", "false")

    return on("CI") or on("STELLARATOR_REQUIRE_SANDBOX")


@pytest.fixture
def make_mcp(api, trash):
    def make(**body):
        body.setdefault("name", f"mcp-{time.time_ns()}")
        r = api.post("/api/mcp-servers", json=body)
        assert r.status_code == 201, r.text
        server = r.json()
        trash.mcp_servers.append(server["id"])
        return server

    return make


@pytest.fixture
def shell(api) -> dict:
    """What the server says about the shell (`GET /api/settings`)."""
    settings = api.get("/api/settings").json()
    check(settings, SETTINGS)
    return settings["shell"]


def traces(api, run_id: int) -> dict[int, list[dict]]:
    """Every sample's trace, by prompt index."""
    out = {}
    summaries = list_samples(api, run_id)
    check(summaries, ListOf(SAMPLE_SUMMARY))
    for item in summaries:
        sample = api.get(f"/api/samples/{item['id']}").json()
        check(sample, SAMPLE)
        check_trace(sample["trace"])
        out[sample["prompt_idx"]] = sample["trace"]
    return out


def test_settings_report_the_shell(shell):
    assert isinstance(shell["available"], bool) and isinstance(shell["allowed"], bool)
    if shell["available"]:
        assert shell["mechanism"] in ("landlock", "seatbelt") and shell["reason"] is None
    else:
        assert shell["mechanism"] == "none" and shell["reason"]
    # The network of commands is a second switch, which needs the first.
    assert isinstance(shell["network_allowed"], bool)
    assert not shell["network_allowed"] or shell["allowed"]


def test_repl_run_without_a_shell(api, make_endpoint, make_prompt_set, make_run, make_mcp, mock_root):
    """File helpers and MCP tools need no sandbox and no opt-in."""
    ep = make_endpoint()
    server = make_mcp(name="issue-tracker", transport="http", url=f"{mock_root}/tracker/mcp")
    ps = make_prompt_set(text="list them repl:tool\nWrite and edit repl:edit\nCount repl:state\nBreak it repl:throw", mapping={"split_mode": "line"})
    tools = {"servers": [{"server_id": server["id"], "tools": ["list-issues", "get_issue"]}], "mode": "code",
             "code": {"format": "repl", "shell": False}}
    run = make_run(ep["id"], ps["id"], "mock-tools", tools=tools)
    check(run, RUN)
    options = run["params"]["tools"]["code"]
    # The tool's name follows the format; the repl settings at their defaults are left out.
    assert options["format"] == "repl" and options["tool_name"] == "REPL" and options["shell"] is False
    assert not {"network", "workspace_template", "template_vcs", "helpers", "tool_pattern"} & set(options)
    snap = run["tools"]
    check(snap, TOOL_SNAPSHOT)
    function = snap["definitions"][0]["function"]
    assert [d["function"]["name"] for d in snap["definitions"]] == ["REPL"]
    assert function["parameters"] == {"type": "object", "properties": {"code": {"type": "string", "description": "The JavaScript to run"}},
                                      "required": ["code"], "additionalProperties": False}
    description = function["description"]
    assert description.startswith("Run JavaScript in a REPL.\n\n`code` is a script.")
    # Only what this run's scripts have: no shell, so no word of `$`.
    assert "$`" not in description and "`await edit(path, oldText, newText)`" in description
    assert "\tmcp__issue_tracker__list_issues: (input: " in description
    code = snap["code"]
    assert code["kind"] == "repl" and code["format"] == "Stellarator REPL 1" and code["tool_name"] == "REPL"
    assert [n["name"] for n in code["namespaces"]] == ["tools"]
    assert [(m["name"], m["tool"]) for m in code["namespaces"][0]["methods"]] == [
        ("mcp__issue_tracker__list_issues", "list-issues"), ("mcp__issue_tracker__get_issue", "get_issue")]
    assert snap["servers"][0]["tools"][0] == {"name": "tools.mcp__issue_tracker__list_issues", "server_tool": "list-issues"}

    done = wait_run(api, run["id"])
    # One script per sample, two for the sample that keeps state.
    assert done["done"] == 4 and done["failed"] == 0 and done["tool_calls"] == 5
    by_prompt = traces(api, run["id"])
    seen = {k: json.loads(trace[1]["content"]) for k, trace in by_prompt.items()}
    # A tool call: the result's fields are Claude Code's documented names.
    assert set(seen[0]) == {"result", "stdout", "stderr", "toolsUsed"}
    assert seen[0]["toolsUsed"] == ["mcp__issue_tracker__list_issues"] and seen[0]["result"]["total"] == 333
    call = by_prompt[0][1]["code"]["calls"][0]
    assert call["method"] == "tools.mcp__issue_tracker__list_issues" and call["server"] == "issue-tracker" and "kind" not in call
    # The file helpers, in the sample's workspace.
    assert seen[1] == {"result": "maxAttempts: 5", "stdout": "", "stderr": "", "toolsUsed": ["Write", "Edit", "Read"]}
    assert [c["kind"] for c in by_prompt[1][1]["code"]["calls"]] == ["write", "edit", "read"]
    # State: the second script uses what the first declared.
    assert [m["role"] for m in by_prompt[2]] == ["assistant", "tool", "assistant", "tool", "assistant"]
    assert json.loads(by_prompt[2][3]["content"])["result"] == {"counter": 42, "label": "kept"}
    # A script that throws: `error`, what it printed before, and no result.
    assert seen[3] == {"stdout": "before the error\n", "stderr": "", "toolsUsed": [], "error": "Error: This script fails on purpose. (line 2)"}
    assert by_prompt[3][1]["is_error"] is True and by_prompt[3][1]["code"]["status"] == "error"
    # Shell commands, file helper calls and MCP calls are counted together.
    assert done["inner_tool_calls"] == 1 + 3

    # Exports hold what the model saw: the REPL tool, each script, each result as sent.
    r = api.get(f"/api/runs/{run['id']}/export", params={"format": "messages", "reasoning": "omit"})
    assert r.status_code == 200
    records = [json.loads(line) for line in r.text.splitlines()]
    rec = next(x for x in records if "repl:edit" in x["messages"][0]["content"])
    assert rec["tools"] == snap["definitions"]
    call = rec["messages"][1]["tool_calls"][0]
    assert call["function"]["name"] == "REPL" and set(call["function"]["arguments"]) == {"code"}
    assert rec["messages"][2] == {"role": "tool", "tool_call_id": call["id"], "name": "REPL", "content": by_prompt[1][1]["content"]}
    assert "code" not in rec["messages"][2]
    raw = [json.loads(line) for line in api.get(f"/api/runs/{run['id']}/export", params={"format": "raw"}).text.splitlines()]
    raw_edit = next(x for x in raw if "repl:edit" in x["messages"][0]["content"])
    assert [c["kind"] for c in raw_edit["trace"][1]["code"]["calls"]] == ["write", "edit", "read"]
    assert raw_edit["trace"][1]["code"]["code"].startswith('await write("notes/retry.txt"')


def test_repl_run_needs_no_mcp_server(api, make_endpoint, make_prompt_set, make_run):
    ep = make_endpoint()
    ps = make_prompt_set(text="Write and edit repl:edit", mapping={"split_mode": "line"})
    run = make_run(ep["id"], ps["id"], "mock-tools", tools={"mode": "code", "code": {"format": "repl", "shell": False, "tool_name": "js"}})
    assert run["tools"]["servers"] == [] and run["tools"]["code"]["namespaces"] == []
    assert run["tools"]["definitions"][0]["function"]["name"] == "js"
    done = wait_run(api, run["id"])
    assert done["done"] == 1 and done["inner_tool_calls"] == 3


def test_repl_settings_validation(api, make_endpoint, make_prompt_set):
    ep = make_endpoint()
    ps = make_prompt_set(1)

    def post(code):
        return api.post("/api/runs", json={"endpoint_id": ep["id"], "prompt_set_id": ps["id"], "model": "mock-tools",
                                           "params": {"tools": {"mode": "code", "code": code}}})

    nothing = {"format": "repl", "shell": False, "helpers": {"read": False, "write": False, "edit": False}}
    assert_error(post(nothing), 422, field="params.tools.code", contains="nothing to use")
    assert_error(post({"format": "repl", "shell": False, "tool_pattern": "mcp__{server}"}), 422, field="params.tools.code.tool_pattern")
    assert_error(post({"format": "repl", "shell": False, "network": True}), 422, field="params.tools.code.network")
    assert_error(post({"format": "repl", "shell": False, "workspace_template": "relative"}), 422, field="params.tools.code.workspace_template")
    # The repl format's settings belong to it alone, and the other formats still need a server.
    assert_error(post({"format": "code_tool", "shell": False}), 422, field="params.tools.code.shell")
    assert_error(post({"format": "runtime", "helpers": {"edit": False}}), 422, field="params.tools.code.helpers")
    assert_error(post({"format": "code_tool"}), 422, field="params.tools.servers")


def test_repl_shell_refused_or_unavailable(api, shell, make_endpoint, make_prompt_set):
    """Where a run with the shell cannot start, creating it says why."""
    if shell["allowed"] and shell["available"]:
        pytest.skip("this server allows the shell and has a sandbox: nothing is refused here")
    ep = make_endpoint()
    ps = make_prompt_set(1)

    def post(code):
        return api.post("/api/runs", json={"endpoint_id": ep["id"], "prompt_set_id": ps["id"], "model": "mock-tools",
                                           "params": {"tools": {"mode": "code", "code": code}}})

    if not shell["allowed"]:
        # Server mode without the operator's opt-in, as stdio MCP servers are refused.
        body = assert_error(post({"format": "repl"}), 403)
        assert body["detail"].startswith(SHELL_BLOCKED) and "STELLARATOR_ALLOW_SHELL=1" in body["detail"]
        body = assert_error(post({"format": "repl", "shell": False, "workspace_template": "/srv/projects/demo"}), 403)
        assert body["detail"].startswith(TEMPLATE_BLOCKED)
        # The preview of a run's tools answers the same.
        r = api.post("/api/runs/tool-snapshot", json={"params": {"tools": {"mode": "code", "code": {"format": "repl"}}}})
        assert r.status_code == 403 and r.json()["detail"].startswith(SHELL_BLOCKED)
    else:
        # Allowed, but this computer has no sandbox (Windows, Linux before 6.2).
        body = assert_error(post({"format": "repl"}), 422, field="params.tools.code.shell")
        message = body["fields"]["params.tools.code.shell"]
        # The sandbox's reason is a sentence of its own, then the ways out.
        assert shell["reason"] in message and ". Turn the shell off" in message


def test_repl_network_needs_its_own_switch(api, shell, make_endpoint, make_prompt_set):
    """A command with the network reaches this machine's services, this API among them: in server
    mode it needs STELLARATOR_ALLOW_SHELL_NETWORK=1 besides STELLARATOR_ALLOW_SHELL=1."""
    if not shell["allowed"]:
        pytest.skip("the shell is off on this server: a run with commands is refused before their network")
    if shell["network_allowed"]:
        pytest.skip("this server allows commands the network")
    ep = make_endpoint()
    ps = make_prompt_set(1)
    code = {"format": "repl", "network": True}
    r = api.post("/api/runs", json={"endpoint_id": ep["id"], "prompt_set_id": ps["id"], "model": "mock-tools",
                                    "params": {"tools": {"mode": "code", "code": code}}})
    body = assert_error(r, 403)
    assert body["detail"].startswith(NETWORK_BLOCKED) and "STELLARATOR_ALLOW_SHELL_NETWORK=1" in body["detail"]
    r = api.post("/api/runs/tool-snapshot", json={"params": {"tools": {"mode": "code", "code": code}}})
    assert r.status_code == 403 and r.json()["detail"].startswith(NETWORK_BLOCKED)


def test_repl_run_with_a_shell(api, shell, make_endpoint, make_prompt_set, make_run, tmp_path):
    if not shell["allowed"]:
        pytest.skip("the operator has not allowed the shell on this server: start the suite with STELLARATOR_ALLOW_SHELL=1")
    if not shell["available"]:
        # Allowed, so this run is meant to prove the shell: a missing sandbox is a failure in CI.
        message = f"the shell is allowed, but this server has no working sandbox: {shell['reason']}"
        if sandbox_required():
            pytest.fail(message + " (CI or STELLARATOR_REQUIRE_SANDBOX=1 needs it)")
        pytest.skip(message)
    template = tmp_path / "project"
    (template / "src").mkdir(parents=True)
    (template / "src" / "retry.js").write_text("export const retryPolicy = { maxAttempts: 3 };\n")
    ep = make_endpoint()
    ps = make_prompt_set(text="tide tables repl:shell\nList it repl:nothrow\nRaise the limit repl:example", mapping={"split_mode": "line"})
    tools = {"mode": "code", "code": {"format": "repl", "workspace_template": str(template)}}
    run = make_run(ep["id"], ps["id"], "mock-tools", tools=tools)
    check(run["tools"], TOOL_SNAPSHOT)
    description = run["tools"]["definitions"][0]["function"]["description"]
    assert "Shell: $`command`" in description and "Commands have no network." in description
    assert "It starts as a copy of a project folder." in description
    done = wait_run(api, run["id"])
    assert done["done"] == 3 and done["failed"] == 0
    by_prompt = traces(api, run["id"])
    seen = {k: json.loads(trace[1]["content"]) for k, trace in by_prompt.items()}
    # A captured command's output is the result, and not in stdout; `$` counts as Bash.
    assert seen[0] == {"result": "tide tables", "stdout": "", "stderr": "", "toolsUsed": ["Bash"]}
    call = by_prompt[0][1]["code"]["calls"][0]
    assert call["kind"] == "shell" and call["tool"] == "Bash" and call["arguments"] == {"command": "echo tide tables"}
    assert call["shell"] == {"exit_code": 0, "stdout": "tide tables\n", "stderr": "", "timed_out": False}
    # A failing command with .nothrow(): its exit code is a value.
    assert seen[1]["result"]["exitCode"] != 0 and "no-such-file.txt" in seen[1]["result"]["stderr"]
    # The example of Claude Code's page, on the template.
    assert seen[2]["result"] == {"edited": "./src/retry.js", "check": {"stdout": "1\n", "stderr": "", "exitCode": 0}}
    assert seen[2]["toolsUsed"] == ["Bash", "Edit"]
    assert "maxAttempts: 3" in (template / "src" / "retry.js").read_text()
    # A raw record carries the template's name, not its path.
    raw = json.loads(api.get(f"/api/runs/{run['id']}/export", params={"format": "raw"}).text.splitlines()[0])
    assert raw["params"]["tools"]["code"]["workspace_template"] == "project"
