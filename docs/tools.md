# Tools: MCP servers in runs

A run can give the model tools from MCP (Model Context Protocol) servers. The model calls them,
Stellarator runs each call on its MCP server, sends the result back, and the model continues until
it answers. Every step is stored with the sample and exported in the formats trainers read.

- [Why record tool use](#why-record-tool-use)
- [Add MCP servers](#add-mcp-servers)
- [Use tools in a run](#use-tools-in-a-run)
- [What happens during a run](#what-happens-during-a-run)
- [Endpoint requirements](#endpoint-requirements)
- [Exports](#exports)
- [Code mode](#code-mode)
- [The REPL format](#the-repl-format)
- [The shell in server mode](#the-shell-in-server-mode)
- [Tools run for real](#tools-run-for-real)
- [Stdio servers in server mode](#stdio-servers-in-server-mode)
- [Try it with the mock](#try-it-with-the-mock)
- [API](#api)

## Why record tool use

A model learns to use tools from examples of tool use. To learn when to call a tool, which
arguments to pass and how to use the result, a student model needs the teacher's actual calls and
the actual results in its training data. Stellarator therefore runs the tools during generation
(nothing is simulated) and keeps the whole exchange for each sample:

- every assistant turn: its thinking trace, its text and its tool calls;
- every tool result, as sent back to the model, including errors;
- the final answer.

The sample's `reasoning` and `response` are the final answer's, so screens and exports that only
know those two fields keep working.

## Add MCP servers

Open **MCP servers** and paste the configuration you already use in another app. Stellarator reads
these shapes:

| Source | Shape |
| --- | --- |
| Claude Desktop, Claude Code, Cursor, Windsurf, Cline | `{"mcpServers": {"name": {...}}}` |
| VS Code (`mcp.json`, or `settings.json` under `"mcp"`) | `{"servers": {"name": {...}}}` |
| One server | `{"command": ...}` or `{"url": ...}`, named by its `name` field or its package or host |
| The inner part only | `{"name": {...}, ...}`, also without the outer braces |

Each entry may have `type` (`stdio`, `http`, `streamable-http` or `sse`), `command`, `args`,
`env`, `url` (Windsurf's `serverUrl` works too) and `headers`. Without `type`, a `command` means a
stdio server and a `url` an HTTP server. `disabled: true` saves the server turned off. Comments and
trailing commas are allowed. For example:

```json
{
  "mcpServers": {
    "github": {
      "command": "docker",
      "args": ["run", "-i", "--rm", "-e", "GITHUB_PERSONAL_ACCESS_TOKEN", "ghcr.io/github/github-mcp-server"],
      "env": {"GITHUB_PERSONAL_ACCESS_TOKEN": "ghp_..."}
    },
    "docs": {"type": "http", "url": "https://docs.example.com/mcp", "headers": {"Authorization": "Bearer ..."}}
  }
}
```

The import reports, per entry, what it saved and what it could not:

- A name already in use gets a suffix: `github` becomes `github-2`.
- Names may only use letters, digits, `_` and `-`; other characters become `-`.
- `"type": "sse"` is saved as streamable HTTP. Stellarator does not speak the legacy SSE transport
  (the official Rust SDK it uses dropped it). Most servers that offer `/sse` also offer streamable
  HTTP, usually at `/mcp`; if the check fails, change the URL.
- Values such as `${input:token}` (VS Code) are placeholders: edit the server and enter the real
  value.

Then **Check** each server. A check starts or reaches the server, completes the MCP handshake,
lists its tools and saves the list, with the server's name and version. A failed check says why,
including the end of a stdio server's error output.

**Secrets.** Environment variables (stdio) and headers (HTTP) are treated as secrets: the API
returns their names and the last four characters only, like endpoint API keys. They are stored
unencrypted in the data folder. When you edit a server, names you leave unchanged keep their saved
values; enter a new value to replace one.

**Transports.**

| Transport | How Stellarator reaches it |
| --- | --- |
| `stdio` | Starts `command` with `args` and talks over stdin and stdout. The command is looked up on `PATH`, so `npx` and `uvx` work, also as `npx.cmd` on Windows. The server gets the server's `env` plus a short list of Stellarator's own variables: `PATH`, `HOME`, `USER`, `SHELL`, `TERM`, locale and temp folder, Windows' profile and system folders, and proxy and certificate settings. Other variables, such as `HF_TOKEN` or API keys, are not passed: add what a server needs under its `env`. |
| `http` | Streamable HTTP at `url`, with `headers` on every request. |

## Use tools in a run

In **New run**, turn on **Tools** and pick servers. For each server, offer all of its tools or pick
some. These settings belong to the run:

| Setting | Default | Range | Meaning |
| --- | --- | --- | --- |
| Servers and tools | none | at least one server | All tools of a server, or the ones picked |
| `max_rounds` | 8 | 1 to 32 | Rounds of tool calls per sample. The model gets at most `max_rounds + 1` requests |
| `tool_timeout_s` | 60 | 1 to 3600 | Seconds one call may take; a slower call returns an error result to the model |
| `max_result_chars` | 20,000 | 1,000 to 1,000,000 | Longer results are cut and end with `[truncated: N more characters]` |
| `tool_choice` | `auto` | `auto`, `required` | `required`: the first request of each sample must call a tool; later requests use `auto`, so the model can answer |

When the run is created, Stellarator checks each selected server and stores the exact tool
definitions the run sends (OpenAI function format) and the servers they come from. The run screen
shows them. **Run again** copies the selection, not the old definitions: a new run takes the tools
the servers offer at that moment.

**Tool names.** Each tool keeps its own name. When two selected servers have a tool with the same
name, both are sent as `<server>__<tool>` (for example `github__search` and `docs__search`). Names
must match `^[a-zA-Z0-9_-]{1,64}$`, which OpenAI and most servers require; a run whose names cannot
fit is refused, with the names to leave out.

## What happens during a run

For each sample:

1. Stellarator sends the prompt with `tools` and `tool_choice`.
2. If the answer calls tools, it runs them on their servers, in parallel (up to 8 at a time).
3. It sends the assistant message (its text and its tool calls, without its thinking trace) and one
   `tool` message per call, then the next request.
4. This repeats until an answer has no tool calls, or `max_rounds` rounds have run.

Rules:

| Situation | What happens |
| --- | --- |
| The arguments are not a JSON object, or the tool does not exist | The error text goes back to the model as the tool's result (`is_error`). This is part of the trace, not a failure. |
| The tool reports an error (`isError`) or times out | The same: the error text is the result. |
| The answer after the last round still calls tools | The sample ends as truncated, with finish reason `tool_rounds`; those calls do not run. |
| The answer stops at `max_tokens` | Finish reason `length`, truncated; its calls do not run. |
| An MCP server's connection fails (it crashed or went down) | Stellarator reconnects once (a stdio server is started again) and repeats the call. If that fails too, the sample fails with the server's name; **Retry failed** runs it again later. A call that was waiting for its answer when an HTTP server went away is handled the same way after about 3.5 seconds: the client first tries three times to resume the answer's stream. |
| The endpoint refuses the tool definitions (a 400 naming tools or `tool_choice`) | The run pauses and says the endpoint must support tool calling. No sample fails. |

- Earlier thinking traces are not sent back to the model; they are kept in the trace.
- Text parts of a result are joined with newlines. Images, audio and binary resources become a
  short placeholder, such as `[image: image/png, 12 KB]`: the model gets text only.
- Token usage (prompt, completion and reasoning tokens) is the sum over the sample's requests.
- The run holds one session per server, shared by all its samples. Sessions open when the run
  starts or resumes and close when it pauses, finishes or is deleted. A stdio server runs as one
  process per run.
- While tools run, the in-flight list shows the sample as `tool` with the tools' names, and which
  request of the sample it is on.

## Endpoint requirements

The endpoint must return tool calls as `tool_calls` in its answers, which needs tool calling turned
on in the server and a model trained for it.

| Server | What to do |
| --- | --- |
| vLLM | Start with `--enable-auto-tool-choice --tool-call-parser <parser>`. The parser follows the model: `hermes` for Qwen2.5, QwQ and Qwen3, `qwen3_xml` for Qwen3-Coder, `llama3_json` for Llama 3.1 to 4, `mistral` for Mistral, `deepseek_v3` or `deepseek_v31` for DeepSeek, `openai` for gpt-oss, `granite` or `granite4` for Granite, `glm45` for GLM-4.5 and 4.6, `kimi_k2` for Kimi K2. The full list is in vLLM's [tool calling docs](https://docs.vllm.ai/en/latest/features/tool_calling.html). Add `--reasoning-parser` as usual to keep the thinking trace separate. `tool_choice: required` needs vLLM 0.8.3 or later. |
| SGLang | Start with `--tool-call-parser` for the model (for example `qwen25`, `llama3`, `mistral`, `deepseekv3`, `gpt-oss`). |
| Ollama | Use a model with tool support (its library page lists "tools"). Others answer 400 "does not support tools". |
| LM Studio | Use a model with tool support; LM Studio's OpenAI-compatible API takes `tools`. |
| llama.cpp `llama-server` | Start with `--jinja` so the model's chat template handles tools. |
| OpenRouter | Pick a model that lists tools among its supported parameters. Add `{"provider": {"require_parameters": true}}` to the run's extra body so requests only go to providers that support them. |
| Hosted OpenAI-compatible APIs | Most support `tools`; check the model's page. |

A server without tool calling usually answers 400. Stellarator then pauses the run with a message
naming the vLLM flags and this page; resume after restarting the server with tool calling. A server
that accepts `tools` but writes the calls as text (no parser) returns no `tool_calls`: the text is
stored as the answer and no tool runs. If samples finish without tool calls, look at their
responses for text like `<tool_call>`.

## Exports

For runs with tools, the exports carry the whole trace and the tool definitions.

| Format | Record | Read by |
| --- | --- | --- |
| Chat messages | `{"messages": [...], "tools": [...]}`: the prompt, each assistant turn with `tool_calls` (OpenAI shape, arguments as a JSON object), a `{"role": "tool", "tool_call_id", "name", "content"}` message per result, the final answer | TRL `SFTTrainer`, Axolotl (`type: chat_template`), Hugging Face chat templates |
| ShareGPT | `conversations` with `function_call` and `observation` turns, `tools` as a JSON string | LLaMA-Factory |
| Raw | Every field, plus `tool_calls`, the stored `trace` and `tools` | your own pipeline |
| DPO, KTO (conversational) | `chosen`, `rejected` and `completion` are the whole trajectories (assistant turns, tool messages, final answer), plus `tools` | TRL `DPOTrainer`, `KTOTrainer` |
| Alpaca, prompt-completion, text DPO and KTO | Refused for runs with tools | |

Alpaca and plain-text records have no place for tool calls and results. Prompt-completion records
would put the tool results in the completion, where a trainer learns to write them; use chat
messages with assistant-only loss instead. The export dialog answers these with a message that
names the format to use.

**The reasoning placement** applies to every assistant turn: think tags around each turn's
thinking (including turns that only call tools), a `reasoning_content` or `thinking` field on each
assistant message, or left out. In ShareGPT, thinking goes in think tags before the call;
`reasoning_content` and `thinking` keep only the final answer's thinking in the record's
`reasoning` field, which LLaMA-Factory does not read.

A chat messages record (JSONL, think tags, shortened):

```json
{"messages": [
  {"role": "user", "content": "What are the tide times in Brest, and what is 4 + 5?"},
  {"role": "assistant", "content": "<think>\nI need the tide table and a sum.\n</think>\n\n",
   "tool_calls": [{"id": "call_1", "type": "function", "function": {"name": "lookup", "arguments": {"query": "tides Brest"}}},
                  {"id": "call_2", "type": "function", "function": {"name": "add", "arguments": {"a": 4, "b": 5}}}]},
  {"role": "tool", "tool_call_id": "call_1", "name": "lookup", "content": "High tide 06:12, low tide 12:31."},
  {"role": "tool", "tool_call_id": "call_2", "name": "add", "content": "9"},
  {"role": "assistant", "content": "<think>\nBoth results are in.\n</think>\n\nHigh tide is at 06:12; 4 + 5 = 9."}
 ],
 "tools": [{"type": "function", "function": {"name": "lookup", "description": "...", "parameters": {...}}}, ...]}
```

**TRL.** `SFTTrainer` passes the `tools` column to the tokenizer's chat template, as a list or as a
JSON string. Use `assistant_only_loss=True` (with a chat template that marks assistant turns) so
the model learns the calls and answers, not the tool results. DPO and KTO take the conversational
records with their `tools` column. Loading JSONL with arbitrary tool arguments needs `datasets` 4.7
or later (its `Json()` type); with an older version, export Parquet.

**Axolotl.** Use `type: chat_template` with the default `field_messages: messages`; the `tools`
column is read by default (`field_tools: tools`). Check that your chat template supports tools and
which role it expects for results (`tool` for most templates).

**LLaMA-Factory.** Register the ShareGPT export with the tools column:

```json
"my_tool_traces": {
  "file_name": "my-run-sharegpt.jsonl",
  "formatting": "sharegpt",
  "columns": {"messages": "conversations", "tools": "tools"}
}
```

Parallel calls are one `function_call` turn holding a JSON list, and their results one
`observation` turn, joined with `</tool_response><tool_response>` as LLaMA-Factory's own converter
joins them. Text an assistant wrote next to its tool calls is left out of the `function_call` turn,
because LLaMA-Factory reads that turn as JSON.

**Parquet and CSV.** A Parquet column has one type, and tool arguments and definitions differ from
tool to tool. Stellarator writes them as JSON text in columns marked with Arrow's `arrow.json`
type: `datasets` 4.7 and later read them back as objects, older readers as strings (TRL accepts a
`tools` string). Arguments the model wrote as invalid JSON are kept as a JSON string. In CSV, nested
values are JSON text, as for other formats.

The Hugging Face push and the export preview use the same records. The dataset card lists the
tools and their servers.

## Code mode

In code mode the model gets one tool instead of one per MCP tool. It writes JavaScript;
Stellarator runs the code in a sandbox and sends back only what the code returns and prints. A run
uses one of three formats.

Two are Code Mode as Cloudflare defines it in
[`@cloudflare/codemode`](https://developers.cloudflare.com/agents/tools/codemode/) 0.5.6
(github.com/cloudflare/agents, commit `4116a8bdf97660c8e79a923b6aec140256282a5d`), in either of the
two setups its documentation describes: the code calls the MCP tools. The traces reproduce what a
model sees and writes there, so a student trained on them works in that setup. Every message is
compared with the real package running on workerd;
[How close it is to Cloudflare's](#how-close-it-is-to-cloudflares) has the numbers and what
differs.

The third, `repl`, is Stellarator's own, after Claude Code's Code Mode: a `REPL` tool whose
script also runs shell commands and edits files, in a context kept for the whole sample. It has a
section of its own, [The REPL format](#the-repl-format). The rest of this section is about
Cloudflare's two formats, except where a table names `repl`.

### When it helps

| Situation | Why code mode helps |
| --- | --- |
| Many tools (dozens of MCP tools) | The model reads the tools as TypeScript declarations, or looks up only the ones it needs |
| Large intermediate results | A listing the code filters or counts stays in the sandbox; only the code's result reaches the model |
| Chained calls (look up, then act on the result) | One execution makes every call; the model does not pay a request per round |
| Loops and retries | The code loops over inputs or catches a failing call itself |

For a run where each sample makes one or two small calls, direct mode is as good and simpler.

### Three formats

`params.tools.code.format` picks the format: one of Cloudflare's two setups, or Stellarator's REPL.

| | `code_tool` (the default) | `runtime` | `repl` |
| --- | --- | --- | --- |
| Whose format | Cloudflare's: `createCodeTool({ tools, executor })`, one tool provider per MCP server | Cloudflare's: `createCodemodeRuntime({ ctx, executor, connectors }).tool()`, one `McpConnector` per MCP server | Stellarator's, modeled on the documented parts of Claude Code's Code Mode |
| The page it follows | [AI SDK integration](https://developers.cloudflare.com/agents/tools/codemode/ai-sdk/): "Create a stateless Code Mode tool", "Organize tools with providers" | [Durable runtime](https://developers.cloudflare.com/agents/tools/codemode/durable-runtime/) and [Use MCP tools with Code Mode](https://developers.cloudflare.com/agents/tools/codemode/mcp/); the overview lists this setup first | [Code Mode](https://code.claude.com/docs/en/code-mode), which documents the tool's name and input, one script and the result's field names |
| The tool | `codemode` | `codemode` | `REPL` |
| The tool's description | Every tool as TypeScript declarations | A workflow, rules and the connectors' names; no declarations | What a script has in this run: `$`, the file helpers, and the MCP tools as TypeScript declarations |
| What the model writes | An async arrow function | An async arrow function | A script with top-level `await`; its last expression is the result |
| What the code can do | Call the MCP tools | Find, describe and call the MCP tools | Run shell commands in a sandboxed workspace, read and edit files there, call the MCP tools |
| How the model learns a tool's input | It reads the description | It runs `codemode.search("...")` and `codemode.describe("connector.method")` first | It reads the description |
| What stays between executions | Nothing | Nothing | The sample's JavaScript context and its workspace folder |
| The tool's result | `{"result": ..., "logs": [...]}`, or an error as text | `{"status": "completed", "executionId": ..., "result": ..., "logs": [...]}`, or `{"status": "error", ...}` | `{"result": ..., "stdout": ..., "stderr": ..., "toolsUsed": [...]}`, with `error` in place of `result` for a script that failed |
| Result size | Shrunk to `max_result_tokens` (6,000 by default) | Not shrunk by default, as the runtime; console output is shrunk at 6,000 tokens | Each of `result`, `stdout` and `stderr` cut in the middle at `max_result_tokens` (6,000 by default) |
| Prompt size | Grows with the number of tools | Stays the same; finding tools takes extra rounds | Grows with the number of tools |
| A sample's rounds | Often one execution | Often three: search, describe, call | One or several scripts that build on each other |
| MCP servers | At least one | At least one | None needed: the shell or a file helper is enough |
| Where it runs | Everywhere | Everywhere | The shell needs a sandbox: macOS, or Linux 6.2 or later. Without the shell, everywhere |
| Checked against | The package on workerd, byte for byte | The package on workerd, byte for byte | Its `$` against Bun 1.4.5; the rest is Stellarator's own |

Pick `runtime` when the student will run behind `createCodemodeRuntime`, when the servers offer
many tools, or when you want the setup Cloudflare's MCP page builds. Pick `code_tool` when the
student will run behind `createCodeTool`, or when the tools are few and one execution per answer
matters more than prompt size. A student trained on one format does not know the other: the
description, the way tools are found and the result shape all differ.

### Turn it on

In **New run** turn on **Tools**, pick servers, and choose code mode. **Setup**, under the mode,
picks the format: **Code tool** (`code_tool`) or **Durable runtime** (`runtime`). The settings
below are in **Tool settings**; a result limit left empty is sent as null. In the API, set
`params.tools.mode` to `"code"`. The other tool settings keep their meaning: `max_rounds` counts
rounds of code tool calls, `tool_timeout_s` limits each MCP call the code makes, `tool_choice`
applies to the code tool, and `max_result_chars` only caps the copy of each MCP result stored in
the trace (the code always gets the whole result). The `runtime` format needs more rounds than
`code_tool`; the default `max_rounds` of 8 leaves room for the three-step workflow.

The code mode settings, `params.tools.code`:

| Setting | Default | Range | Meaning |
| --- | --- | --- | --- |
| `format` | `code_tool` | `code_tool`, `runtime`, `repl` | The format, as above. The `repl` format's settings are listed under [The REPL format](#settings-of-the-repl-format) |
| `tool_name` | `codemode`; `REPL` in the `repl` format | 1 to 64 letters, digits, `_`, `-` | The tool's name (Cloudflare's docs register both setups' tools as `tools: { codemode }`). Left out or empty: the format's default |
| `description` | null: Cloudflare's | up to 100,000 characters | `code_tool`: the description template; the first `{{types}}` is replaced by the generated declarations. `runtime`: the whole description, as the `description` option of `runtime.tool()` |
| `namespaces` | `servers` | `servers`, `codemode` | `code_tool` only. `servers`: one global per server, named after it (`github.list_issues(...)`). `codemode`: every tool under `codemode` (`codemode.list_issues(...)`); tools of the same name on two servers become `<server>__<tool>`. The `runtime` format always has one connector per server |
| `timeout_s` | 60 | 1 to 3600 | Seconds one execution may take, its MCP calls included |
| `max_result_tokens` | null | null, 0, or 100 to 1,000,000 | The budget of the result the model sees, at 4 characters per token; a result over it is shrunk as Cloudflare's `truncateResult` does it. 0: no truncation. Null is the format's default: 6,000 for `code_tool` (console output gets the same budget), no truncation for `runtime` |
| `max_result_chars` | null | 1,000 to 4,000,000 | The same budget in characters; overrides `max_result_tokens * 4` |
| `memory_limit_mb` | 128 | 8 to 1024 | Memory one execution may use (a Workers isolate's limit is 128 MB) |
| `connector_hints` | none | up to 2,000 characters each, one line | `runtime` only: a hint per server, shown next to its connector in the description (`` - `github` — Issues and pull requests. ``), as the `connectorHints` option of `runtime.tool()`. Keys are server names |
| `server_instructions` | true | true, false | `runtime` only: whether `codemode.describe("<connector>")` starts with the `instructions` the MCP server sent. True is what `McpConnector` does when the connection has instructions, which the Agents SDK's connections do |

Two defaults are Stellarator's and not Cloudflare's. `createCodeTool` never shrinks a result; set
`max_result_tokens` to 0 in the `code_tool` format to send results whole as it does. And Cloudflare
sets no memory limit itself; Workers gives an isolate 128 MB.

Names become JavaScript identifiers with Cloudflare's `sanitizeToolName`: `my-server` becomes
`my_server`, `3d-render` becomes `_3d_render`, `delete` becomes `delete_`. A run is refused, with the
names to change, when two servers or two tools of a server would get the same name, or when a
server's name would hide a global the sandbox needs (`console`, `Promise`, `Object` and a few
more); in the `code_tool` format `namespaces: "codemode"` avoids both. In the `runtime` format a
server cannot be named `codemode`, which is the runtime's own global.

The run stores the code tool as sent (`RunOut.tools.definitions`, one definition) and, in
`RunOut.tools.code`, the format (`kind`), the generated types and which MCP tool each method calls.
For the `runtime` format it also stores `connectors`: each connector's name, hint, instructions and
tools with their schemas, which is what `codemode.search` and `codemode.describe` answer from.

### What the model sees: `code_tool`

The request's `tools` holds one function, as the AI SDK sends `createCodeTool`'s tool:

```json
{"type": "function", "function": {
  "name": "codemode",
  "description": "Execute code to achieve a goal.\n\nAvailable:\ntype LookupInput = {\n    /** The term to look up. */\n    query: string;\n}\ntype LookupOutput = unknown\ntype AddInput = {\n    a: number;\n    b: number;\n}\ntype AddOutput = unknown\n\ndeclare const mock: {\n\t/**\n\t * Look up a term in the reference catalog and return what it says.\n\t * @param input.query - The term to look up.\n\t */\n\tlookup: (input: LookupInput) => Promise<LookupOutput>;\n\n\t/**\n\t * Add two numbers.\n\t */\n\tadd: (input: AddInput) => Promise<AddOutput>;\n}\n\nWrite an async arrow function in JavaScript that returns the result.\nDo NOT use TypeScript syntax — no type annotations, interfaces, or generics.\nDo NOT define named functions then call them — just write the arrow function body directly.\n\nExample: async () => { const r = await codemode.searchWeb({ query: \"test\" }); return r; }",
  "parameters": {"$schema": "http://json-schema.org/draft-07/schema#", "type": "object",
                 "properties": {"code": {"type": "string", "description": "JavaScript async arrow function to execute"}},
                 "required": ["code"], "additionalProperties": false}}}
```

The types come from each tool's JSON Schema, by Cloudflare's `jsonSchemaToType`: property
descriptions become `/** ... */` comments, optional properties get `?`, enums become unions of
literals, arrays `T[]`, nested objects nested types, and schemas it does not handle `unknown`. A tool
whose server declares an output schema gets a typed result instead of `unknown`. Each namespace is
one block, in the order the servers were picked.

The model calls the tool with its code, for example
`{"code": "async () => {\n  const s = await mock.add({ a: 4, b: 5 });\n  console.log(\"sum\", s);\n  return s;\n}"}`.
Before it runs, Cloudflare's `normalizeCode` strips a markdown fence and wraps code that is not one
arrow function: `` ```js\nconst x = 1;\nx\n``` `` runs as `async () => {\nconst x = 1;\nreturn (x)\n}`.

The tool message the model gets back, as `createCodeTool` returns it and the AI SDK sends it:

| Outcome | Tool message content |
| --- | --- |
| The code returned | `{"result":9,"logs":["sum 9"]}`: `JSON.stringify` of `{result, logs}`; `logs` is left out when nothing was logged, and an undefined result leaves `{}` |
| The code threw (also an MCP error it did not catch, or a ReferenceError) | `Error: Code execution failed: <message>`, then `\n\nConsole output:\n` and the logs when there are any |
| Over the timeout | `Error: Code execution failed: Execution timed out` |
| Over the memory limit | `Error: Code execution failed: out of memory` |
| Not valid JavaScript | `Error: Failed to start Worker:\nUncaught SyntaxError: <message>\n  at executor.js:<line>:<column>`, as workerd reports a module that does not load |
| The input is not `{"code": string}` | The AI SDK's error, such as `AI_InvalidToolInputError: Invalid input for tool codemode: AI_TypeValidationError: Type validation failed: ...` |
| The model called another tool | `AI_NoSuchToolError: Model tried to call unavailable tool 'x'. Available tools: codemode.` |

`console.log` lines are the arguments joined with spaces (`String(arg)`), `console.warn` lines
start with `[warn] `, `console.error` lines with `[error] `; other console methods write nothing,
as in Cloudflare's executor. A result over the budget is shrunk structurally (the largest values
first, with `--- TRUNCATED ---` markers, still valid JSON), and a long text ends with
`--- TRUNCATED ---\nResponse was ~N tokens (limit: 6,000). Narrow the request to reduce response size.`
The console output inside an error text is never shortened, as in Cloudflare's.

### What the model sees: `runtime`

The request's `tools` holds one function, as the AI SDK sends the tool of `runtime.tool()`. Its
parameters are `{"type": "object", "properties": {"code": {"type": "string"}}, "required": ["code"], "additionalProperties": false}`.
Its description, for a run with the servers `mock` and `tracker`:

```text
Execute JavaScript in a sandbox with access to connector SDKs.

## Workflow

1. `const matches = await codemode.search("short intent phrase");`
2. `const docs = await codemode.describe(matches.results[0].path);`
3. Call the method: `await <connector>.<method>(args);`

## Rules

- The ONLY globals are `mock`, `tracker` and `codemode` (plus standard JavaScript). There is no `host`, `fs`, `require`, `process`, or Node.js API — all I/O goes through the connectors below.
- Never guess method names. If you have not used a connector in this conversation, run a discovery pass first: `codemode.search(query)` returns ranked matches across connector methods and saved snippets.
- `codemode.describe("connector.method")` returns TypeScript type declarations.
- `codemode.step(name, fn)` wraps side-effectful or nondeterministic work (raw fetch, random, time) so it runs once and is replayed on resume. Use it for anything that isn't a connector call.
- Some methods require approval. The run pauses until the user approves, then resumes automatically. Write code as if the call returns normally.
- A result with `status: "paused"` means the run is awaiting human approval. Tell the user what is pending and wait — do NOT re-issue the code; the run resumes on its own once approved.
- All code outside connector calls and `codemode.step` must be deterministic so resume can replay it.
- Do not use `fetch` — use connector SDKs.

## Snippets

Snippets are saved scripts you can reuse.
- `codemode.run("name", input)` runs a saved snippet. Snippets appear in `codemode.search` results.
- If a script may be saved as a snippet later, write it as `async (input) => { ... }` so it can take input.

## Available connectors

- `mock`
- `tracker`
```

The text is the package's own (`buildDescription`), so it mentions approvals and snippets even
though a run has none; a deployment with no approvals and no snippets sends the same text. With
`connector_hints`, a line reads `` - `tracker` — Issues of the project. ``

What the code can call, and what comes back, recorded from the package:

| Call | Returns |
| --- | --- |
| `codemode.search("issue")` | `{"results":[{"path":"tracker.create_issue","connector":"tracker","method":"create_issue","description":"Create an issue.","kind":"method","score":295}, ...],"total":5,"truncated":false}`: the methods whose path, connector, method name or description match the query's words, best first, at most 50. A query of one or two words must match in full; a longer one needs 60% of its words. No match: `{"results":[],"total":0,"truncated":false}` |
| `codemode.describe("mock.add")` | `{"path":"mock.add","description":"Add two numbers.","types":"type AddInput = {\n    a: number;\n    b: number;\n}\ntype AddOutput = unknown","kind":"method"}` |
| `codemode.describe("tracker")` | `{"path":"tracker","description":"<the server's instructions>","types":"<the instructions>\n\n<every input and output type>\n\ndeclare const tracker: {...}","kind":"connector"}`; without instructions, `description` is left out and `types` starts with the types |
| `codemode.describe("github.nope")` | `{"path":"github.nope","types":"\"github.nope\" not found.","kind":"method"}` |
| `tracker.list_issues({ limit: 2 })` | What `McpConnector` returns: the same unwrapped MCP result as in the `code_tool` format |
| `codemode.step("name", fn)` | What `fn` returns. It runs once; nothing pauses a run, so nothing is replayed |
| `codemode.run("name")` | `{"error":"Snippet \"name\" not found."}`: a run has no saved snippets |

The tool message the model gets back, as the runtime's tool returns it through the AI SDK:

| Outcome | Tool message content |
| --- | --- |
| The code returned | `{"status":"completed","executionId":"exec_0001795544688032_22ce4512-9ab8-40af-9a59-d2b20cbc05b8","result":9,"logs":["sum 9"]}`; `logs` is left out when nothing was logged, `result` when the code returned undefined |
| The code threw (also an MCP error it did not catch) | `{"status":"error","executionId":"...","error":"Code execution failed: <message>"}`; with console output, the error text continues with `\n\nConsole output:\n` and the logs |
| A global that does not exist | `...,"error":"Code execution failed: fs is not defined (the only globals available in the sandbox are: mock, tracker, codemode)"}` |
| A method the connector does not have | `...,"error":"Code execution failed: Tool \"nope\" not found on mock"}` |
| Over the timeout | `...,"error":"Code execution failed: Execution timed out"}` |
| Not valid JavaScript | `...,"error":"Failed to start Worker:\nUncaught SyntaxError: <message>\n  at executor.js:<line>:<column>"}` |
| A tool's result or arguments over 1,000,000 bytes | `...,"error":"The result of mock.repeat is too large to record durably (1000002 bytes > 1000000 byte limit). Write large data to a file or workspace instead and pass/return a small reference (such as a path)."}` |
| The input is not `{"code": string}`, or the model called another tool | The AI SDK's errors, as in the `code_tool` format |

An execution id is `exec_`, the time in milliseconds padded to 16 digits, `_` and a UUID; every
execution gets a new one. A training example therefore holds ids that nothing later refers to,
which is also what a model in production sees.

A sample in this format, as exported to chat messages (reasoning left out, results shortened):

```json
{"messages": [
  {"role": "user", "content": "list issues"},
  {"role": "assistant", "content": "", "tool_calls": [{"id": "call_1", "type": "function", "function": {"name": "codemode",
    "arguments": {"code": "async () => codemode.search(\"list issues\")"}}}]},
  {"role": "tool", "tool_call_id": "call_1", "name": "codemode",
   "content": "{\"status\":\"completed\",\"executionId\":\"exec_0001795545777819_5f2740a0-d27c-44dd-ac5f-5da44369e40f\",\"result\":{\"results\":[{\"path\":\"tracker.list_issues\", ...}],\"total\":5,\"truncated\":false}}"},
  {"role": "assistant", "content": "", "tool_calls": [{"id": "call_2", "type": "function", "function": {"name": "codemode",
    "arguments": {"code": "async () => codemode.describe(\"tracker.list_issues\")"}}}]},
  {"role": "tool", "tool_call_id": "call_2", "name": "codemode",
   "content": "{\"status\":\"completed\",\"executionId\":\"exec_0001795545777963_a458b248-5c96-4c61-bb2b-b480344d391a\",\"result\":{\"path\":\"tracker.list_issues\",\"description\":\"List issues, newest first. Filter by state or label.\",\"types\":\"type ListIssuesInput = {...}\",\"kind\":\"method\"}}"},
  {"role": "assistant", "content": "", "tool_calls": [{"id": "call_3", "type": "function", "function": {"name": "codemode",
    "arguments": {"code": "async () => {\n  const result = await tracker.list_issues({ limit: 3 });\n  return result;\n}"}}}]},
  {"role": "tool", "tool_call_id": "call_3", "name": "codemode",
   "content": "{\"status\":\"completed\",\"executionId\":\"exec_0001795545778145_59468324-de34-4f0d-8ebf-b66486c9b38f\",\"result\":{\"issues\":[...],\"total\":333}}"},
  {"role": "assistant", "content": "There are 333 open issues. The newest three are ..."}
 ],
 "tools": [{"type": "function", "function": {"name": "codemode", "description": "Execute JavaScript in a sandbox with access to connector SDKs. ...", "parameters": {...}}}]}
```

What the durable runtime adds for a deployment, and a run does not simulate:

| Feature of the runtime | In a run |
| --- | --- |
| Approvals (`requiresApproval` on a method pauses the execution; the result has `status: "paused"`) | No method requires approval, so nothing pauses and no result is `paused` |
| Replay after a pause | Nothing pauses, so each execution runs once |
| Saved snippets (`codemode.run`, snippets in search results) | None are saved; `codemode.run` answers that the snippet was not found |
| Rollback (`rollbackExecution`, a connector's `revert`) | Not called |
| The execution log kept in the Durable Object | The trace keeps each execution instead |

This is how the real runtime behaves with none of them configured, which is what the reference run
records.

### What runs

Each execution gets a fresh QuickJS context on its own thread: nothing is shared between
executions or samples, and samples run their code at the same time. The sandbox loads the same
`executor.js` module that Cloudflare's `DynamicWorkerExecutor` builds for the code (its console
capture, its proxies and its timeout), as an ES module. The code sees:

- one global per namespace or connector, with one async method per MCP tool. A call sends the
  first argument as the tool's arguments and returns what Cloudflare's `McpConnector` returns: the
  result's `structuredContent` when it has one; for text results, the text parsed as JSON when it
  is JSON, otherwise the text; for images and other content, the whole MCP result object.
- errors as exceptions the code can catch: a tool's error result throws `Error` with the error
  text; a method that does not exist throws `Tool "name" not found` (`... not found on <connector>`
  in the `runtime` format); an MCP protocol error throws `MCP error <code>: <message>` and a call
  over `tool_timeout_s` `MCP error -32001: Request timed out`, as the MCP TypeScript SDK words them.
- the globals of a Worker that could be made to behave the same, listed below. There is no network,
  file system or other host access.

| Global | In the sandbox |
| --- | --- |
| `console` | `log`, `warn` and `error` are captured; the other methods exist and write nothing |
| `setTimeout`, `setInterval`, `setImmediate`, their `clear` functions, `queueMicrotask`, `scheduler.wait` | As in Workers |
| `URL`, `URLSearchParams` | The WHATWG URL Standard, as in Workers |
| `TextEncoder`, `TextDecoder` | UTF-8, UTF-16LE, UTF-16BE and windows-1252 (`latin1`, `ascii`); other encodings throw |
| `atob`, `btoa`, `structuredClone`, `DOMException` | As in Workers, with its error names and messages |
| `crypto.randomUUID()`, `crypto.getRandomValues()` | As in Workers; `crypto.subtle` is not defined |
| `fetch` | Defined and refused, as in a Dynamic Worker without outbound access: the promise rejects with `This worker is not permitted to access the internet via global functions like fetch(). It must use capabilities (such as bindings in 'env') to talk to the outside world.` An invalid URL rejects with `TypeError: Invalid URL: <url>` |
| `eval`, `new Function` | Throw `EvalError: Code generation from strings disallowed for this context`, as in Workers |
| `Date` | UTC, with V8's string forms; `toLocaleString()` and the like without arguments write en-US |
| `Number.prototype.toLocaleString()`, `localeCompare` | Without a locale: en-US grouping, and the default collation order |
| `performance.now()`, `navigator`, `self`, `process` (`env`, `nextTick`, `platform`) | As a Worker with `nodejs_compat` has them |
| `JSON.parse`, `JSON.stringify` | QuickJS's, with V8's error messages (`Unexpected token 'o', "not json" is not valid JSON`) |

Not defined, so code that uses one fails with a `ReferenceError` where Workers would run it:
`Intl`, `Request`, `Response`, `Headers`, `FormData`, `Blob`, `File`, the streams,
`AbortController`, `AbortSignal`, `Event`, `EventTarget`, `WebSocket`, `EventSource`, `URLPattern`,
`Buffer`, `WebAssembly`, `caches`, `crypto.subtle` and the `node:` modules. Each would need an
implementation large enough that its answers could not be kept the same as Workers', and a global
that works in part makes code run differently instead of failing. `require` is not defined in
either.

Errors the engine itself throws are worded as V8 words them where V8's wording is fixed
(`Cannot read properties of undefined (reading 'x')`, `x is not defined`, `Invalid array length`,
`Invalid time value`), for an uncaught error and for `e.message` in the code alike. Messages V8
builds from the source text stay QuickJS's; the table under
[How close it is to Cloudflare's](#how-close-it-is-to-cloudflares) lists them.

At most 8 MCP calls of one execution run at once, and one execution makes at most 1,000. A call
the code did not wait for is cancelled when the execution ends. When an MCP server cannot be
reached even after a reconnect, the sample fails as in direct mode and **Retry failed** runs it again.

Between rounds, the assistant message goes back to the model the way the AI SDK sends it:
`content` is `null` when the answer had no text, and each call's `arguments` are the parsed input
written again with `JSON.stringify` (`{"code":"..."}` alone for a call the tool accepted, whatever
other keys or spacing the model wrote). The trace keeps the arguments as the model wrote them.

### The trace

The model's call is an ordinary tool call to `codemode` with `{"code": ...}`, and its tool message
holds exactly what the model saw. For viewing and audit, the tool message also has `code`
(`TraceTool.code`): the code as it ran (after `normalizeCode`), the status (`ok`, `error`,
`syntax_error`, `timeout`, `memory_limit`), every MCP call the code made (`method` as the code called
it, server, tool, arguments, result, `is_error`, latency), all console output, the returned value as
JSON before truncation, and the error. `tool_calls` counts the code tool's calls;
`inner_tool_calls` counts the MCP calls inside them, per sample and per run. `codemode.search`,
`codemode.describe`, `codemode.step` and `codemode.run` are the runtime's own and are not MCP
calls: they are not listed or counted, and their answers show in the execution's result. While code
runs, the in-flight list shows the sample as `code`, with the number of MCP calls made and the ones
in progress.

### Exports in code mode

The exports carry what the model saw, nothing from inside the sandbox, in both formats:

| Format | In code mode |
| --- | --- |
| Chat messages | `tools` holds the code tool's definition; assistant turns call `codemode` with `{"code": ...}` as the arguments object; `tool` messages hold the results as sent |
| ShareGPT | `function_call` turns with the code, `observation` turns with the results, `tools` with the code tool |
| DPO, KTO (conversational) | Trajectories of code tool calls and results |
| Raw | Everything above, plus `trace[].code` with the inner calls, logs and errors |

A chat messages record in the `code_tool` format (think tags, shortened); the `runtime` format's
is under [What the model sees: `runtime`](#what-the-model-sees-runtime):

```json
{"messages": [
  {"role": "user", "content": "What is 4 + 5?"},
  {"role": "assistant", "content": "<think>\nI'll add them in code.\n</think>\n\n",
   "tool_calls": [{"id": "call_1", "type": "function", "function": {"name": "codemode",
     "arguments": {"code": "async () => {\n  const s = await mock.add({ a: 4, b: 5 });\n  console.log(\"sum\", s);\n  return s;\n}"}}}]},
  {"role": "tool", "tool_call_id": "call_1", "name": "codemode", "content": "{\"result\":9,\"logs\":[\"sum 9\"]}"},
  {"role": "assistant", "content": "<think>\nThe code returned 9.\n</think>\n\n4 + 5 = 9."}
 ],
 "tools": [{"type": "function", "function": {"name": "codemode", "description": "Execute code to achieve a goal. ...", "parameters": {...}}}]}
```

The dataset card names the setup: `Code Mode (@cloudflare/codemode 0.5.6)` or
`Code Mode (@cloudflare/codemode 0.5.6, durable runtime)`.

### At inference

A student trained on these traces expects Cloudflare's Code Mode: the same tool, the same
description, and a runtime that runs its JavaScript and answers in the same format. Match the
run's settings.

For the `code_tool` format, use `createCodeTool` from `@cloudflare/codemode/ai` with an executor
(`DynamicWorkerExecutor` on Workers, or any implementation of its `Executor` interface):

- the same tool name and description (the AI SDK's `tools: { codemode }`, Cloudflare's default
  description unless the run changed it);
- the same namespaces: one provider per server, named as the run named it
  (`{ name: "github", tools: githubTools }`; the run's `tools.code.namespaces` lists them), or all
  tools in one tool set for `namespaces: "codemode"`;
- tools that take the MCP tool's JSON Schema as their input schema and return the MCP result
  unwrapped as `McpConnector` does (structured content, JSON text parsed, errors thrown), which is
  what the traces show the code getting;
- with the default budget, a wrapper around the tool's `execute` that passes the result and the
  logs through `truncateResult` (`createCodeTool` does not); with `max_result_tokens: 0`, nothing.

For the `runtime` format, use `createCodemodeRuntime({ ctx, executor, connectors })` in an Agent,
with one `McpConnector` per MCP server, and pass `runtime.tool()` as `tools: { codemode }`:

- each connector's `name()` is the run's connector name (`tools.code.connectors` lists them);
- `connectorHints` as the run's `connector_hints`, and no `transformResult` unless the run set a
  result budget (then `transformResult: (r) => truncateResult(r, { maxTokens })`);
- no approvals and no snippets, or the student meets `paused` results and snippet matches it has
  never seen.

Cloudflare's MCP page also shows `createCodeTool({ tools: this.mcp.getAITools(), executor })`. That
is a third shape, which neither format reproduces: the tools are named
`tool_<server id>_<tool name>` under `codemode` (the id is random unless `addMcpServer` is given
one), their types gain `[key: string]: unknown`, the code gets the raw MCP result
(`{content: [...], isError: false}`) and arguments are checked by zod before the call.
`crates/codemode/tests/golden/fixtures/ai_tools.json` records it.

Code mode does not train a model for other code-calling formats:

| Format | How it differs |
| --- | --- |
| [goose's Code Mode extension](https://goose-docs.ai/docs/mcp/code-mode-mcp) | Also JavaScript, but the model gets three tools: `list_functions`, `get_function_details` and `execute_javascript`. The code has an `async function run()` entry point and calls tools with `tools.call("extension__tool", {...})`. It runs in Boa. Not reproduced |
| [Claude Code's Code Mode](https://code.claude.com/docs/en/code-mode) (experimental) | A `REPL` tool that takes `code`: JavaScript with a `$` shell template and helpers such as `edit()` that call Claude Code's own tools. Its result holds `result`, `stdout`, `stderr` and `toolsUsed`. Its description and its result's text are not public, so it is not reproduced: the `repl` format follows its documented parts ([The REPL format](#the-repl-format)) |
| Anthropic's programmatic tool calling | The model writes Python that runs in the `code_execution` tool's container. The code calls the tools marked as callable from code; their results go back to the code instead of the model's context, and the code's output returns to the model. Python, not JavaScript, in the Messages API's own blocks. Not reproduced |

The tool's name and description can be changed per run, but the code's format (an async arrow
function in JavaScript), the declarations, the discovery calls and the result format stay
Cloudflare's.

### How close it is to Cloudflare's

`crates/codemode/tests/golden` holds a reference harness: the published package on workerd
1.20261124.1, driven through AI SDK 7.0.181 and its OpenAI-compatible provider against a scripted
model endpoint, with real MCP servers over streamable HTTP. It records what a model server
receives for 661 conversations in the `code_tool` setup and 749 in the `runtime` setup: results of
every type, console output, thrown and engine errors, syntax errors, TypeScript, code shapes that
`normalizeCode` rewrites, tool errors, timers and timeouts, truncation, the globals models reach
for, invalid inputs, and several executions in one conversation. The conformance test
(`crates/engine/tests/conformance.rs`) runs the same calls through Stellarator and compares the
`tools` array, each `tool` message and each assistant message sent back, byte for byte.

| | `code_tool` | `runtime` |
| --- | --- | --- |
| Conversations | 661 | 749 |
| The same byte for byte | 528 | 618 |
| Different | 133 | 131 |
| `tools` arrays (description and schema) | 11 of 11 the same | 15 of 15 the same |

Every difference is listed with its cause in
`crates/codemode/tests/golden/known-differences.json`; the test fails on a difference that is not
listed and on a listed case that matches. The causes:

| Cause | `code_tool` | `runtime` | Cloudflare | Stellarator |
| --- | --- | --- | --- | --- |
| Code that does not parse | 51 | 52 | `Uncaught SyntaxError: Unexpected identifier 'returns'` | The same frame and position rules, with QuickJS's message: `Uncaught SyntaxError: expecting ';'`. For some errors the line or column differs too. TypeScript syntax is a syntax error in both |
| Engine errors whose message quotes the code or a value | 28 | 28 | `api.v1.list is not a function`, `5 is not iterable`, `Assignment to constant variable.`, `Cannot destructure property 'a' of 'undefined' as it is undefined.` | QuickJS's message: `not a function`, `value is not iterable`, `'a' is read-only`, `Cannot convert undefined or null to object` |
| Workers globals the sandbox does not define | 20 | 20 | `crypto.subtle.digest(...)` returns the hash; `new Response(...)` and `Buffer.from(...)` work | `Cannot read properties of undefined (reading 'digest')`; `Response is not defined`, `Buffer is not defined` |
| `Intl` and locales | 15 | 15 | `(1234567.891).toLocaleString("de-DE")` is `1.234.567,891` | `Intl` is not defined; `toLocaleString` with a locale or options throws a `TypeError` that says so; without arguments it writes en-US as V8 does |
| `Error.stack` | 5 | 5 | `at executor.js:80:57`, and `stack` is the error's own property | V8's form with QuickJS's columns (`at executor.js:80:52`); `stack` is read through `Error.prototype` |
| A result the AI SDK cannot serialize | 3 | 0 | A returned BigInt or cycle makes `generateText` throw: the request fails and the model gets no tool message | `Error: Code execution failed: Do not know how to serialize a BigInt`. The `runtime` format answers these itself and matches |
| A tool called with something that is not an object | 3 | 3 | `mock.lookup("tides")` sends the string as the arguments; the answer is the MCP server's | `The arguments of mock.lookup must be an object of the tool's parameters.` |
| Earlier reasoning in the next request | 3 | 3 | The AI SDK sends an assistant turn's reasoning back as `reasoning_content` | Earlier reasoning is not sent back, in any mode |
| Behavior of the engine itself | 3 | 3 | A returned `Proxy` sends nothing; `new Date("Q1 2025")` is invalid | The proxy's properties are sent; QuickJS reads the date |
| Code that never yields (`while (true) {}`) | 2 | 2 | The executor's timeout is a timer and cannot fire. workerd alone never answers; on Cloudflare's network the CPU limit ends the Worker | Interrupted 250 ms after the timeout: `Execution timed out` |

What the comparison cannot show:

| Where | Cloudflare | Stellarator |
| --- | --- | --- |
| Memory | Workers ends an isolate over 128 MB; standalone workerd sets no limit, so this was not recorded | QuickJS's `out of memory`, as an execution error |
| The clock | On Cloudflare's network `Date.now()` does not advance while code runs | It advances, as on standalone workerd |
| Unawaited calls | Answered "late"; the host-side call still runs | Cancelled when the execution ends; the model-visible text is the same |
| Calls per execution | No limit | At most 1,000, 8 at a time |
| Approvals, snippets, rollback | Part of the durable runtime | Not simulated: a run behaves as a runtime with none configured |
| Execution ids | New for every execution | New for every execution; the comparison masks them |

Cloudflare's own JavaScript does the work wherever it is pure, run as published in QuickJS:
`normalizeCode` (with acorn), the type generation, `sanitizeToolName`, `truncateResult`, both
descriptions, the executor's module text, `codemode.search`, `codemode.describe`, the MCP result
unwrapping and the result's final shape (`crates/codemode/js/NOTICE.md` lists the files and what
was changed in them).

## The REPL format

`params.tools.code.format: "repl"` gives the model one tool, `REPL`. The model writes a JavaScript
script; the script runs shell commands in a sandboxed workspace of the sample, reads and edits
files there, and calls the run's MCP tools. One JavaScript context is kept for each sample, so a
later script uses what an earlier one declared.

The format is Stellarator's own, modeled on Claude Code's experimental
[Code Mode](https://code.claude.com/docs/en/code-mode). Claude Code publishes the tool's name and
input, one example of a script and the field names of the result. It does not publish the tool's
description, the text of the result the model receives, or how a script calls MCP tools. A dataset
in this format is therefore not in Claude Code's format: it follows the documented parts, and the
rest is Stellarator's. [What is Claude Code's and what is Stellarator's](#what-is-claude-codes-and-what-is-stellarators)
lists both.

- [What the model sees](#what-the-model-sees-repl)
- [What is Claude Code's and what is Stellarator's](#what-is-claude-codes-and-what-is-stellarators)
- [Settings](#settings-of-the-repl-format)
- [How a script runs](#how-a-script-runs)
- [Shell commands: `$`](#shell-commands-)
- [File helpers](#file-helpers)
- [MCP tools](#mcp-tools-in-a-script)
- [The result](#the-result)
- [Where the shell runs](#where-the-shell-runs)
- [What a script cannot do](#what-a-script-cannot-do)
- [The trace and the counts](#the-trace-and-the-counts)
- [Exports](#exports-in-the-repl-format)
- [At inference](#at-inference-with-the-repl-format)
- [The `$` of the REPL and Bun's](#the--of-the-repl-and-buns)

### What the model sees: `repl`

The request's `tools` holds one function. Its parameters are
`{"type": "object", "properties": {"code": {"type": "string", "description": "The JavaScript to run"}}, "required": ["code"], "additionalProperties": false}`.
Its description, for a run with the shell, the three file helpers, a workspace template and the
tools `lookup` and `add` of a server named `mock`:

```text
Run JavaScript in a REPL.

`code` is a script. It may use `await` at the top level. When its last statement is an expression, the value of that expression is the result, and promises in it are awaited. Do not use `return` at the top level. Variables, functions and classes declared at the top level stay defined for the next script of this conversation.

The answer is JSON: `result` (left out when the script has none), `stdout` and `stderr` (what the script wrote with `console.log` and `console.error`), `toolsUsed`, and, when the script failed or was stopped, `error` in place of `result`. A `result`, `stdout` or `stderr` longer than 24,000 characters is cut in the middle.

Shell: $`command` runs the command with bash in the working directory.
- `await $`ls src`` gives `{ stdout, stderr, exitCode }` and copies the command's output to `stdout` and `stderr`.
- `.text()` gives the standard output as a string, `.json()` parses it, `.lines()` iterates over its lines. With these, and with `.quiet()`, the output is not copied to `stdout` and `stderr`.
- An exit code other than 0 throws an error with `exitCode`, `stdout` and `stderr`. `.nothrow()` gives the output instead.
- `${value}` in the command is passed as one argument, whatever characters it has. An array is passed as one argument per element. A value cannot go in the text of a here-document (`<<`): write such a file with `write`.
- Builtins that evaluate a value (`test -v`, `printf -v`, `read`, `let`, `declare -i`, `[[ ... -eq ]]`) can run code in it: pass values to other commands, as plain arguments.
- `.cwd(dir)` runs the command in another folder. `.env({ NAME: "value" })` adds environment variables; `HOME`, `TMPDIR` and `PWD` cannot be set.
- Every command starts a new shell: a `cd` or a variable set in one command is gone in the next, and a process left in the background ends with its command.
- Commands have no network.

Files, with paths relative to the working directory:
- `await read(path)` gives the file's text.
- `await write(path, text)` creates the file or replaces all of it.
- `await edit(path, oldText, newText)` replaces `oldText` with `newText`. `oldText` must be in the file exactly once; otherwise it throws and the file stays as it was.

Tools: each is an async method of `tools`. It takes one object and returns the tool's result. A tool's error throws.
type Mcp_Mock_LookupInput = {
    /** The term to look up. */
    query: string;
}
type Mcp_Mock_LookupOutput = unknown
type Mcp_Mock_AddInput = {
    a: number;
    b: number;
}
type Mcp_Mock_AddOutput = unknown

declare const tools: {
	/**
	 * Look up a term in the reference catalog and return what it says.
	 * @param input.query - The term to look up.
	 */
	mcp__mock__lookup: (input: Mcp_Mock_LookupInput) => Promise<Mcp_Mock_LookupOutput>;

	/**
	 * Add two numbers.
	 */
	mcp__mock__add: (input: Mcp_Mock_AddInput) => Promise<Mcp_Mock_AddOutput>;
}

The working directory is a folder made for this conversation. It starts as a copy of a project folder. Commands can read the system's programs, and write only in the folder of this conversation that holds the working directory, `~` and `$TMPDIR`. The file helpers cannot leave the working directory.

Not available: `fetch`, `require`, `import`, `process` and Node.js modules. A script is stopped after 60 seconds.
```

The description states only what is true for the run:

| Part | In the description when |
| --- | --- |
| The script, its result, what stays between scripts, the answer's fields | always |
| "A `result`, `stdout` or `stderr` longer than N characters is cut in the middle." | the run has a result budget (the default: 24,000 characters) |
| Shell | `shell` is on. Its last line is "Commands have no network." or "Commands can use the network." |
| Files, one line per helper | at least one helper is on |
| Tools, with the declarations | the run has at least one MCP tool |
| The working directory: "It starts empty." or "It starts as a copy of a project folder." | the shell or a helper is on |
| What is not available, and the time limit (`timeout_s`) | always |

The declarations are written by the generator of the `code_tool` format, with `tools` as the
namespace. A run can replace the text with `description`; the first `{{tools}}` in it is replaced
by the declarations.

The model calls the tool with a script. This one is the example of Claude Code's page, with a tool
call added:

```javascript
const files = await $`grep -rl "maxAttempts: 3" src`.text();
const target = files.trim().split("\n")[0];
await edit(target, "maxAttempts: 3", "maxAttempts: 5");
const entry = await tools.mcp__mock__lookup({ query: "retry policy" });
console.log("edited", target);
({ edited: target, entry, check: $`grep -c "maxAttempts: 5" ${target}`.nothrow() })
```

The tool message the model gets back, copied from a run:

```json
{"result":{"edited":"src/retry.js","entry":"Catalog entry for \"retry policy\": filed under section 6, last reviewed in 2026.","check":{"stdout":"1\n","stderr":"","exitCode":0}},"stdout":"edited src/retry.js\n","stderr":"","toolsUsed":["Bash","Edit","mcp__mock__lookup"]}
```

A script that fails, and its tool message:

```javascript
console.log("looking");
const found = await $`grep -rl "no such text" src`.text();
found.trim()
```

```json
{"stdout":"looking\n","stderr":"","toolsUsed":["Bash"],"error":"ShellError: Failed with exit code 1: grep -rl \"no such text\" src"}
```

### What is Claude Code's and what is Stellarator's

Claude Code's page is the only public source. This table lists everything it documents about the
tool and how the format follows it.

| Documented by Claude Code | In the `repl` format |
| --- | --- |
| The tool is named `REPL` and its input field is `code` | The same; `tool_name` can change the name |
| "Claude writes JavaScript", with `await` at the top level of the example | A script with top-level `await` |
| `` $`command` `` with `.text()` and `.nothrow()` | The same, with the rest of Bun Shell's documented API |
| `edit(path, old, new)` | The same |
| "The last line returns the file's path and the test output": the last expression is the result, and a promise inside the returned object is resolved | The same |
| The response has fields "such as" `code`, `result`, `stdout`, `stderr`, `toolsUsed`, and `error` "only when the code failed or was stopped"; `result` can be missing or null | The tool message has `result`, `stdout`, `stderr`, `toolsUsed` and `error`. `code` is kept in the trace and not sent back |
| In the example, `` $`cat notes.txt`.text() `` gives `"toolsUsed": ["Bash"]` and an empty `stdout` | `$` counts as `Bash`; output a script captured is not in `stdout` |
| "Your sandbox settings apply to the shell commands that code runs. The JavaScript itself and its file, web, and MCP tool calls run outside the sandbox." | Commands run in the operating system's sandbox. The JavaScript runs in QuickJS with no file or network access of its own; file helpers and MCP calls run in Stellarator |
| A command in a folder named `app` can reach a hook as `cd 'app' && git push` | `.cwd(dir)` runs `cd './dir' \|\| exit 1` on a line of its own, then the command, so that all of the command runs in the folder |
| Code stops after ten minutes | `timeout_s`, 60 seconds by default, up to 3600 |

Not published by Claude Code, so Stellarator's choice:

| Part | Stellarator's choice |
| --- | --- |
| The tool's description | The text above |
| The text of the result the model receives | `JSON.stringify` of the fields, in the order of the page's example |
| How a script calls MCP tools | `tools.<name>(args)`, named `mcp__<server>__<tool>` as Claude Code names MCP tools elsewhere |
| Helpers other than `$` and `edit` | `read(path)` and `write(path, text)`; a run can turn each off |
| What `edit` returns, and what it does without a match | Nothing; it throws. The rules of one match are those Claude Code documents for its Edit tool |
| Whether variables stay between scripts | They stay, for the sample |
| The methods of `$` beyond `.text()` and `.nothrow()` | Bun Shell's documented API, since the page's example is written in it |
| The JavaScript engine | QuickJS; engine errors are worded as V8 words them |
| What is cut, and how | Each of `result`, `stdout` and `stderr`, in the middle |

### Settings of the `repl` format

In the API, set `params.tools.mode` to `"code"` and `params.tools.code.format` to `"repl"`. The
app has no control for this format yet; **Run again** of a run in this format keeps all of its
settings. `params.tools.servers` may be empty: a run needs at least one of the shell, a file
helper or an MCP tool, and is refused when it has none.

| Setting | Default | Range | Meaning |
| --- | --- | --- | --- |
| `tool_name` | `REPL` | 1 to 64 letters, digits, `_`, `-` | The tool's name |
| `description` | null: the text above | up to 100,000 characters | The description template; the first `{{tools}}` is replaced by the declarations |
| `shell` | true | true, false | Scripts have `$`. Needs a sandbox on the computer ([Where the shell runs](#where-the-shell-runs)) |
| `network` | false | true, false | Commands may use the network (IPv4 and IPv6). False: a command has no socket at all. True also reaches this machine's own services ([What a command with the network reaches](#what-a-command-with-the-network-reaches)); in server mode it needs `STELLARATOR_ALLOW_SHELL_NETWORK=1` |
| `workspace_template` | null | the full path of a folder on the computer that runs Stellarator | Copied into each sample's workspace before its first script. Null: the workspace starts empty |
| `template_vcs` | false | true, false; only with a `workspace_template` | Keep the template's version-control folders (`.git`, `.hg`, `.svn`, at any depth) in the copy. False: they are left out, because they hold author names, emails, remote URLs with any token in them, and the path the template was cloned from, which a command would print into the data. Nothing else is left out |
| `helpers` | all three | `{"read": bool, "write": bool, "edit": bool}` | The file helpers scripts have |
| `tool_pattern` | `mcp__{server}__{tool}` | up to 200 characters, with `{tool}` in it | How an MCP tool is named as a method of `tools` |
| `timeout_s` | 60 | 1 to 3600 | Seconds one script may take, its commands and calls included |
| `max_result_tokens` | null: 6,000 | null, 0, or 100 to 1,000,000 | The budget of each of `result`, `stdout` and `stderr`, at 4 characters per token. 0: nothing is cut |
| `max_result_chars` | null | 1,000 to 4,000,000 | The same budget in characters; overrides `max_result_tokens * 4` |
| `memory_limit_mb` | 128 | 8 to 1024 | Memory of the sample's JavaScript context, which keeps what scripts declared |

`namespaces`, `connector_hints` and `server_instructions` belong to the other formats and are
refused here. The settings of the `tools` section keep their meaning: `max_rounds` counts rounds
of `REPL` calls, `tool_timeout_s` limits each MCP call a script makes, `tool_choice` applies to
the `REPL` tool, and `max_result_chars` caps the texts stored for each inner call in the trace.
`shell`, `network`, `workspace_template`, `template_vcs`, `helpers` and `tool_pattern` are left
out of a stored run when they have their defaults. A blank `tool_name` is the default, as an
empty one is.

What a run's settings turn off is refused twice: the script has no `$` or helper of that name,
and the run's side refuses a command or a helper call that its settings do not allow, whatever
the script sends (`This run has no shell.`, `This run has no write helper.`).

### How a script runs

Each sample gets a QuickJS context on a thread of its own at its first `REPL` call, and keeps it
until the sample ends. Nothing is shared between samples. When the model calls `REPL` several
times in one answer, the scripts run one after the other, in the order written.

A script is global code with `await` allowed at the top level.

| Rule | Detail |
| --- | --- |
| The result | The value of the last statement, when that statement is an expression. A script that ends with a declaration, a loop, an `if` or a `try` has no result |
| `return` at the top level | A syntax error: `SyntaxError: 'return' outside of function (1:0)` |
| Promises in the result | Awaited, at any depth of arrays and plain objects. One that rejects fails the script |
| What stays for the next script | Top-level `let`, `const`, `var`, functions and classes, and assignments to names never declared |
| Declaring a name again | Allowed: the new declaration replaces the old value |
| A top-level `const` | Can be assigned, in its own script and in later ones: at the top level it is stored as a `var` |
| A top-level name read before its declaration | `undefined`, as a `var` is; `new` of a top-level class before its declaration throws `TypeError: not a function` |
| A script that throws or times out midway | What ran before stays. Names declared after that point are `undefined` and can be declared again |
| Inside one script | JavaScript's own rules apart from the two rows above: `let z = 1; let z = 2;` is a syntax error, and nothing of the script runs |
| Blocks and functions | Their `let` and `const` keep their own scope and do not stay |

The context keeps top-level declarations because the script is evaluated as global code (QuickJS's
evaluation with top-level `await`). As written, `let`, `const` and `class` would break a REPL: a
name could not be declared twice, and a name that a failed script did not reach could never be
used again. So before a script runs, its top-level `let` and `const` become `var`, `let x;`
becomes `var x = undefined;`, and `class A {}` becomes `var A = class A {};`. Nothing else in the
script is changed, and lines keep their numbers.

What a script has besides `$`, the file helpers and `tools`:

| Global | In the REPL |
| --- | --- |
| `console` | `log`, `info` and `debug` write to `stdout`; `warn` and `error` write to `stderr`. Arguments are joined with spaces: a string as it is, an object as JSON, an Error as `Name: message`. The other methods write nothing |
| `setTimeout`, `setInterval`, `setImmediate`, their `clear` functions, `queueMicrotask` | As usual. A script's timers are cancelled when it ends |
| `URL`, `URLSearchParams`, `TextEncoder`, `TextDecoder`, `atob`, `btoa`, `structuredClone`, `crypto.randomUUID()`, `crypto.getRandomValues()`, `performance.now()` | The same as in the other formats' sandbox |
| `eval`, `new Function` | Work |
| `fetch`, `require`, `process`, `Buffer`, `navigator`, `Intl` | Not defined: using one is a `ReferenceError` |
| `import("x")` | Rejects with `Cannot find module 'x': the REPL has no modules.` |

When a script ends, what it did not wait for ends with it:

| Left by the script | What happens |
| --- | --- |
| A timer | Cancelled |
| A command still running | Killed, and recorded as unfinished |
| A tool call still running | Abandoned, and recorded as unfinished |
| A file helper call | Runs to its end once it has started, so the trace never records as unfinished a write or an edit that took place: a call that started is recorded with its outcome, and one that had not started when the script ended (one past the 8 that run at once, for example) does not run and is recorded as unfinished |
| The promise of any of these | Rejects with `The script that made this call ended before the call finished.`, so that a later script that awaits it gets that error at once. Its `catch` and `then` handlers run as the script ends, for up to 1 second |
| Promise jobs that keep queueing more | Run for up to 1 second after a timeout. When they still run after that, the REPL starts a fresh context, and the script's `error` (or its `stderr`) ends with `What the script left running could not be stopped, so the REPL was started again: the variables, functions and classes of earlier scripts are gone. Files are kept.` |

A `$` command that is never awaited does not start, as in Bun.

A script may replace the built-ins' methods (`Object.prototype`, `Promise.prototype.then`,
`Array.prototype.push`, `JSON.stringify` and the like); that stays for the sample, as any global
does. The REPL's own handling of calls, of output and of a script's end uses the built-ins as
they were before the first script, so what a script replaces changes only its own code: answers
of calls are read without `Object.prototype`, and no code of a script runs while the REPL reads
what it wrote.

### Shell commands: `$`

`$` follows the documented API of [Bun Shell's `$`](https://bun.sh/docs/runtime/shell). The
command line itself runs with `bash -c` (`sh` where there is no bash) in the sample's workspace,
inside the sandbox, so the shell syntax is bash's, not that of Bun's own shell.

The bash and the programs are the computer's own, so the same script can answer differently on
two computers. macOS has bash 3.2 and BSD tools; a Linux distribution has bash 5 and GNU tools.
For example `` $`printf '\u00E9'` `` prints `é` with bash 5 and the six characters `\u00E9` with
bash 3.2, and `wc -l` pads its number with spaces on macOS. Run a dataset's samples on one kind
of computer, or in the Docker image.

| Use | Result |
| --- | --- |
| `` await $`command` `` | An object with `stdout`, `stderr` (strings) and `exitCode`, and the methods `text()`, `json()`, `bytes()` and `arrayBuffer()`. The command's output is also copied to the script's `stdout` and `stderr` |
| `.text()`, `.json()`, `.lines()`, `.bytes()`, `.arrayBuffer()` on the promise | The standard output as a string, parsed as JSON, as an async iterator of its lines, or as bytes. The output is not copied |
| `.quiet()` | The output is not copied to `stdout` and `stderr` |
| `.nothrow()`, `.throws(false)` | An exit code other than 0 does not throw |
| `.cwd(dir)` | Runs `cd './dir' \|\| exit 1` (an absolute folder as it is), then the command on the next line: all of the command runs in the folder, and when the folder cannot be entered none of it runs and the command fails with exit code 1 |
| `.env({ NAME: "value" })` | Adds the variables to the command's environment. `HOME`, `TMPDIR` and `PWD` keep the sandbox's values: a value for them is left out |
| `$.nothrow()`, `$.throws(bool)`, `$.cwd(dir)`, `$.env(vars)` | The same as defaults for later commands of the sample |
| `$.escape(text)` | The text as one shell word, written as Bun writes it |

| Rule | Detail |
| --- | --- |
| A non-zero exit code | Throws a `ShellError` with `exitCode`, `stdout` and `stderr`, and the message `Failed with exit code N` |
| `${value}` | One argument, whatever characters it holds. The value is quoted for where it stands: outside quotes, inside `"..."`, `'...'` or `$'...'`, inside `$(...)`, after a here-document. A value right after a `$` or a `~` of the command, or inside `{...}`, stays itself: `$${"HOME"}` is the text `$HOME`, `~${"root"}` is `~root`, and a `,` or `..` in a value adds no brace alternative or sequence |
| `${value}` in a comment | Stays in the comment: its line breaks become spaces |
| `${value}` in the text or the delimiter of a here-document (`<<`), inside backticks, or after a `case` or a comment inside `$(...)` | Refused: `$` throws (`A value cannot go inside the text of a here-document (<<): ...`, with what to write instead) and nothing runs. bash reads a here-document's text as it stands, so no quoting keeps a value one argument there; after a `case` or a comment inside `$(...)` the scanner cannot tell where the substitution ends. Write such a file with `write`, or pass the value as an argument (`printf '%s\n' ${value} > file`) or in `.env()` |
| Half of a character (a lone UTF-16 surrogate, as `"\u{1F600}".slice(0, 1)` gives) | In the command: the command fails with Bun's `Shell script string contains invalid UTF-16`, and nothing runs. In an `.env()` value: replaced by U+FFFD, as Bun does |
| A command that evaluates its argument | `$` never runs a value, but the command it is passed to can. `eval`, `bash -c` and `sh -c` run it; bash's builtins that read a variable name or an arithmetic expression (`test -v`, `[ -v ]`, `[[ -v ]]`, `printf -v`, `read`, `let`, `declare -i`, `(( ))`, `$(( ))`, and `[[ $n -eq ... ]]` with a variable that holds the value) evaluate an array subscript in it, and `$(...)` in that subscript runs: `` $`test -v ${"a[$(touch ran)]"}` `` creates `ran`. Pass such a value to them only when it is a plain name or number |
| `${array}` | One argument per element; nested arrays are flattened; an empty array adds nothing |
| `${{ raw: text }}` | The text as written, not quoted; the scanner reads it as part of the command |
| A plain object, or a symbol | Refused, with Bun's messages |
| The text between values | Passed to bash as written, backslashes included |
| When a command starts | When its promise is awaited or `.run()` is called. After that, `.cwd()` and the others throw `Shell is already running` |
| A promise of `$` in the script's result | Awaited by the REPL, and counted as captured: its output is in the result and not in `stdout` |
| A signal ends the shell | `exitCode` is 128 plus the signal's number (137 after a kill) |

Every command starts a new bash: a `cd`, a variable or a background process of one command is gone
in the next. A command gets the fixed environment of the sandbox (`PATH`, `HOME`, `TMPDIR`, `USER`,
`SHELL`, `LANG`, `TERM`, `TZ`, `PWD`) and an empty standard input; nothing of Stellarator's own
environment reaches it. `.env()` adds to that environment and can replace `PATH`, `USER` and the
others, but not `HOME`, `TMPDIR` and `PWD`: a value the script gives one of these three is left
out without an error (Bun sets it), and the trace still records the value the script gave.
[The shell sandbox](shell-sandbox.md) says what a command can and cannot do, per platform.

| Limit of a command | Value |
| --- | --- |
| Time | What is left of the script's `timeout_s` |
| Commands at once | 8 per script; 2 per processor and at least 4 per run; 4 per processor and at least 8 in the whole Stellarator (`STELLARATOR_MAX_COMMANDS`, 1 to 4096, sets this one). A command waits for a free slot, and the wait counts toward the script's time. Each command may start 256 processes, so these keep all runs together under the user's process limit |
| Output a script gets, per stream | 1 MiB: the first and the last half, around `[... N bytes omitted ...]` |
| File size | 256 MiB: a larger write fails with "File too large" |
| The sample's folder | 1 GiB, checked twice a second: a command that is still running while the folder is past this and growing is stopped (`exitCode` 137), and its `stderr` ends with `[stopped: the working directory grew past its limit of 1073741824 bytes]`. A command that ends within half a second can leave more; the files stay, and later commands run |
| Processes, memory per process, processor time, open files | 256, 4 GiB, 240 s, 1024 (the sandbox's defaults) |

### File helpers

The helpers read and write the sample's workspace through `crates/shell`'s file helpers, which
resolve every path beneath the workspace's open folder.

| Helper | What it does | Returns |
| --- | --- | --- |
| `read(path)` | Reads a file of UTF-8 text, at most 1 MiB | The text |
| `write(path, text)` | Creates the file or replaces all of it, creating the folders above it; at most 1 MiB | Nothing |
| `edit(path, oldText, newText)` | Replaces `oldText` with `newText`. `oldText` must be in the file exactly once | Nothing |

| Situation | The helper throws an Error with |
| --- | --- |
| `edit`: the text is not in the file | `The text to replace was not found in <path>` |
| `edit`: the text is there several times | `The text to replace is in <path> N times; it must be there once` |
| A path outside the workspace: `..` that leaves it, an absolute path elsewhere, a symlink that leads outside | `<path> is outside the workspace` |
| A file that is not there | `<path>: No such file or directory` |
| A file that is not UTF-8 text (`read`, `edit`) | `<path> is not UTF-8 text` |
| A file or a text over 1 MiB | `<what> is N bytes; the limit is 1048576` |
| An argument that is not a string | `write(path, text): text must be a string` |
| A path with half of a character (a lone UTF-16 surrogate) | `write(path, text): path has half of a character (a lone UTF-16 surrogate), which no file name can hold` |

In a text to write or to replace, half of a character becomes U+FFFD, as `TextEncoder` writes it;
the same holds for a tool's arguments and for what a script prints or returns.

The rule of one exact match is the one Claude Code documents for its Edit tool (`old_string` "must
appear in the file exactly as written" and "exactly once"). The Edit tool's `replace_all` and its
read-before-edit check have no counterpart here.

A sample's helper calls run one at a time, in the order the script made them, also when the
script starts several at once (`Promise.all`): two edits of one file both apply, and a `read`
made beside a `write` reads the whole file, never half of one.

`read` gives a file's text with the names of [What stays out of the data](#what-stays-out-of-the-data)
replaced, as a command's output has them. So that a script can write back what it read, `write`
and `edit` put the file's own names back where the script left the text as `read` gave it:

| Helper | What is written |
| --- | --- |
| `edit(path, oldText, newText)` | `oldText` is looked for in the text as `read` gives it, and must be there once. The part that `newText` changes is replaced in the file; the text `oldText` and `newText` share at their start and their end keeps the file's own bytes. A replaced name that the change cuts into is written as the script saw it. When `oldText` is not in the text as read, it is looked for in the file as it is |
| `write(path, text)` over a file of text | Each line of `text` that equals a line which `read` gives with a name replaced is written as that line is in the file. A line the script changed is written as the script wrote it |
| `write` of a new file, or over a file that is not text | `text` as it is |

For example, on a computer named `ubuntu`, `read("Dockerfile")` gives `FROM localhost:24.04`; a
script that writes the file back with another line changed leaves `FROM ubuntu:24.04` in it, and
`edit("Dockerfile", "FROM localhost:24.04", "FROM localhost:22.04")` makes it `FROM ubuntu:22.04`.
A line that the script changes and that holds a replaced name is written with `localhost`.

A helper cannot be replaced by accident: assigning to `read`, `write`, `edit`, `$` or `tools`
throws `read is the REPL's own and cannot be assigned`.

### MCP tools in a script

`tools` has one async method per MCP tool of the run. This calling convention is Stellarator's.

| Part | Rule |
| --- | --- |
| The method's name | `tool_pattern` with the server's and the tool's names, then made a JavaScript identifier with the rules of the other formats (`sanitizeToolName`): `list-issues` of `issue-tracker` is `tools.mcp__issue_tracker__list_issues` |
| Two tools with the same method name | The run is refused, with the names. A pattern without `{server}` makes this likely |
| A method name `then`, `toJSON` or `__proto__`, or none | The run is refused, with the names: JavaScript gives these names a meaning of their own (`then` would make `tools` a promise). Only a pattern without a prefix, such as `{tool}`, can give them |
| The argument | One object, the tool's arguments. Anything else throws `The arguments of tools.<name> must be an object of the tool's parameters.` |
| What the call returns | What the other formats return to code: `structuredContent` when the result has one; for text results, the text parsed as JSON when it is JSON, otherwise the text; for other content, the whole MCP result |
| Errors | A tool's error result throws an `Error` with the error text; a protocol error throws `MCP error <code>: <message>`; a call over `tool_timeout_s` throws `MCP error -32001: Request timed out` |
| A name that is no tool | `tools.nope()` rejects with `Tool "nope" not found` |
| Calls per script | At most 1,000 commands, helper calls and tool calls together, 8 at a time. Helper calls run one at a time among them, and commands also wait for a slot of the run and of Stellarator ([Shell commands](#shell-commands-)). Each call over 1,000 throws `Too many calls in one script (the limit is 1000).`; the trace records the first of them only, with how many there were |

When an MCP server cannot be reached even after a reconnect, the sample fails as in the other
modes, and **Retry failed** runs it again.

### The result

The tool message is JSON, written as `JSON.stringify` writes it, with the fields in the order of
Claude Code's example.

| Field | Holds |
| --- | --- |
| `result` | The script's result. Left out when the script has none, and when it failed |
| `stdout` | What the script wrote with `console.log`, `console.info` and `console.debug`, and the standard output of commands that was not captured |
| `stderr` | The same for `console.warn`, `console.error` and the commands' standard error |
| `toolsUsed` | `Bash` for `$`, `Edit`, `Read`, `Write`, and each MCP tool's method name, in the order of first use, each once |
| `error` | Only for a script that failed, timed out or ran out of memory. `stdout` and `stderr` then hold what was written before |

| Outcome | Tool message content |
| --- | --- |
| The script has a result | `{"result":41,"stdout":"","stderr":"","toolsUsed":[]}` |
| The script has no result | `{"stdout":"hi\n","stderr":"","toolsUsed":[]}` |
| The script threw | `{"stdout":"before the error\n","stderr":"","toolsUsed":[],"error":"Error: This script fails on purpose. (line 2)"}` |
| It threw a value that is no Error | `"error":"Uncaught text"` |
| A command failed and the script did not catch it | `"error":"ShellError: Failed with exit code 1: grep -rl \"no such text\" src"`. When the script captured the command's output (`.text()`, `.quiet()`), the command's `stderr` follows on the next lines |
| Not JavaScript | `"error":"SyntaxError: Unexpected token (2:3)"`, with the line and column; nothing ran |
| Over `timeout_s` | `"error":"The script ran past its time limit of 60 seconds and was stopped."` |
| Over `memory_limit_mb` | `"error":"The script ran out of memory: the limit is 128 MB."`, also when the memory ran out while the script took a call's answer (the call is then recorded with `is_error` and `The script ran out of memory as it took this call's answer, so it did not get it.`). When earlier scripts held more than half of the limit as the script started, the error goes on: `What earlier scripts keep in variables counts toward it: set what is no longer needed to null.` |
| The result cannot be written as JSON (it contains itself) | `"error":"The result could not be written as JSON: ..."` |
| The input is not `{"code": string}` | `{"stdout":"","stderr":"","toolsUsed":[],"error":"The input must be a JSON object with one string, `code`: ..."}` |
| The model called another tool | `There is no tool named "x". The tools are: REPL.` |

How the result is written: `undefined` and functions are left out, a `Date` is its ISO text, a
BigInt is its digits as a string, and an Error is `{"name", "message"}` plus its own properties (a
`ShellError` has `exitCode`, `stdout` and `stderr`). The awaited object of a command is
`{"stdout", "stderr", "exitCode"}`.

Each of `result`, `stdout`, `stderr` and `error` longer than the budget keeps its first and its
last half, around the line `[... N characters omitted ...]`. A result that is not a text and whose
JSON is over the budget is replaced by that JSON text, cut the same way. The trace keeps the
whole values (`TraceTool.code`), except that a script's `stdout` and `stderr` each keep at most
their first and last 500,000 characters.

After a timeout or a memory error the sample's context goes on: the next script finds what earlier
scripts left. Memory is the context's, so what a failed script still holds counts until the model
drops it. A script that starts in a context within 64 KiB of its limit gets 64 KiB more until its
first `await`, enough to be compiled and to set what earlier scripts keep to `null`.

The memory limit is kept by the allocator of the context, which records when it refused memory: a
script that hit the limit and failed ends with the memory error whatever QuickJS threw (when it
cannot make its own `out of memory` error, it throws `null`). A script that throws its own error
with that text is an ordinary error. Between rounds the assistant message goes back to the model as
in direct mode: the call's arguments as the model wrote them.

### Where the shell runs

Commands run only inside the operating system's sandbox ([The shell sandbox](shell-sandbox.md)).
There is no unsandboxed mode.

| Where | `shell: true` |
| --- | --- |
| macOS | Works (Seatbelt) |
| Linux 6.2 or later, x86-64 or arm64, with Landlock | Works (Landlock, seccomp) |
| Linux before 6.2, or without Landlock | Refused: 422 on `params.tools.code.shell` |
| Windows | Refused: 422 on `params.tools.code.shell` |
| The Docker image on a Linux host as above | Works with Docker's default settings ([Docker](docker.md#the-shell-of-repl-runs)) |

A refused run answers with the sandbox's own reason and the ways out, for example on Windows:

```text
Shell commands cannot run on this computer: Windows has no sandbox in Stellarator yet. Commands would need a low-privilege AppContainer with a job object, and a bash that runs inside one; neither is in place (docs/shell-sandbox.md). Turn the shell off (the file helpers and MCP tools still work), or run Stellarator on macOS, on Linux 6.2 or later, or in the Docker image on such a host.
```

With `shell: false` a run works on every platform: the file helpers and MCP tools need no sandbox.

**Server mode.** The Docker image and `stellarator-server` have no sign-in and listen on the
network, so in server mode the shell and workspace templates need the operator's opt-in, as stdio
MCP servers do:

```sh
STELLARATOR_ALLOW_SHELL=1
```

Without it, creating a run with `shell: true` or with a `workspace_template` answers 403 with an
explanation; a run with `shell: false` and no template is created. A run whose commands have the
network (`network: true`) needs a second opt-in besides the first, because such a command reaches
Stellarator's own API ([below](#what-a-command-with-the-network-reaches)):

```sh
STELLARATOR_ALLOW_SHELL=1 STELLARATOR_ALLOW_SHELL_NETWORK=1
```

Without it, creating such a run answers 403 with the reason. The desktop app allows all three: it
opens no port. A run stored with the shell (or its network) that is resumed where it is not
allowed, or cannot run, pauses with the same reason.

`GET /api/settings` returns `shell`:

| Field | Meaning |
| --- | --- |
| `available` | This computer has a sandbox, and a command ran through it at startup |
| `mechanism` | `landlock`, `seatbelt`, or `none` (also for a sandbox that did not pass its startup check) |
| `reason` | Why commands cannot run here; null when they can |
| `notes` | Limits of the sandbox on this computer |
| `allowed` | Runs may use the shell and templates: the desktop app, or `STELLARATOR_ALLOW_SHELL=1` |
| `network_allowed` | Runs may also give commands the network: the desktop app, or `STELLARATOR_ALLOW_SHELL_NETWORK=1` with `STELLARATOR_ALLOW_SHELL=1` |

`stellarator-server shell-check` prints the same, runs two commands through the sandbox in a
workspace, and exits 0 only if they ran.

#### What a command with the network reaches

The sandbox has no filter on where a command connects: with `network: true` a command reaches
every address the computer that runs Stellarator reaches. What it reads there goes into the
script's output, the trace and the exports.

| Address | What is there |
| --- | --- |
| Loopback (`127.0.0.1`, `::1`, `localhost`) | Every service of this computer that listens there: databases, caches, development servers, model servers. In server mode also Stellarator's own API, which has no sign-in: a command can read the settings and every run's samples (which then go into this run's data) and call the endpoints that change things. The desktop app's server listens on no port, so there the API is out of reach and the other services are not |
| The local network | Other computers and devices of the network: routers, printers, file shares, internal services |
| Link-local and cloud metadata addresses (`169.254.0.0/16`, `fe80::/10`; `169.254.169.254`, `fd00:ec2::254`) | On a cloud machine, its metadata service, which can hand out the machine's credentials |
| The internet | As any program of the computer reaches it |
| In the Docker image | The container's own loopback (Stellarator's API on port 8080), the host through `host.docker.internal` and the bridge's gateway, and the rest as above ([Docker](docker.md#the-shell-of-repl-runs)) |

Give commands the network only where all of this may end up in a dataset. What would close the
gap for Stellarator's own API is a token that the API asks for in server mode; Stellarator does not
have one yet.

**The workspace.** Each sample's commands and helpers work in a folder of the sample,
`/var/tmp/stellarator/<n>/workspace` on Linux and `/private/tmp/stellarator/<n>/workspace` on
macOS, where `<n>` is the lowest free number. Where another user of the computer owns
`/var/tmp/stellarator` (or `/private/tmp/stellarator`), the folder is
`/var/tmp/stellarator-<uid>/<n>/workspace`, with the number of the user who runs Stellarator, and
that number is then in `pwd`, `$HOME` and every path a command prints. The folder is made at the
sample's first `REPL` call, as a copy of `workspace_template` when the run has one (without its
`.git`, `.hg` and `.svn` unless the run sets `template_vcs`), and deleted when the sample ends. A
sample that is retried starts from the template again. A template over 1 GiB or with more than
200,000 files and folders (its version-control folders left out unless the run keeps them: they
are neither copied nor counted), or one that is gone when the run starts, pauses the run with the
reason.

#### What stays out of the data

| What | How |
| --- | --- |
| The user's login name | Not in the workspace's path (except the user's number where the folder falls back to `stellarator-<uid>`, above); `HOME` and `TMPDIR` are beside the workspace; `USER` is `user`; owner names are not readable. Where it is printed all the same (a template's files, a command with the network), it is replaced by `user` |
| The user's full name | Replaced by `User`. Linux: the name field of the user's passwd entry, up to its first comma. macOS: the account's full name |
| The computer's names | Replaced by `localhost`: the host name and its first label (`alices-mac` of `alices-mac.local`), and on macOS the computer name ("Alice's MacBook Pro", with either apostrophe) and the local host name, read outside the sandbox |
| How a name is found | Whatever its letters' case (ASCII letters), where it is a whole word: the characters around it are not letters (of any script), digits, `_` or `-`. A name right after an escape that ends in a letter or a digit is a word of its own: `\t`, `\n` and the other backslash escapes, `\u0009`, `\x09`, `\011`, `%20`, `^I`, and ANSI color codes (`ESC[32m`, also written `\x1b[`, `\u001b[`, `\033[`, `\e[`, `^[[`). A name shorter than 3 characters is replaced only where it is a whole path component (`/home/vm/`, `/srv/vm`) or a whole line (the output of `hostname`), since a host named `vm` or a user named `a` would otherwise change `node:vm` or every lone `a` |
| Names that are not replaced | As a login or full name, the accounts of the system, of images, cloud machines and CI (`root`, `admin`, `user`, `nobody`, `test`, `dev`, `build`, `ubuntu`, `ec2-user`, `runner`, `jenkins`, `docker`, `node`, `www-data`, `stellarator` and more: `GENERIC_ACCOUNTS` in `crates/engine/src/repl.rs`). As any name, the words of the workspaces' path (`var`, `tmp`, `private`, `stellarator`, `workspace`, `home`). They name no one, and replacing them would change ordinary text and every path |
| What this does not catch | A name split across lines or output chunks, written in another form (base64, URL-encoded letters, reversed, spaced out), or inside a longer word. A computer or a user named with an ordinary word has that word replaced wherever a command prints it; `write` and `edit` put it back in files ([File helpers](#file-helpers)) |
| Where it applies | What a command prints and what `read` returns, before the script gets it, so the model, the trace and the exports agree. Not what the script itself writes, the model's own text, or MCP tools' results |
| The template's version-control folders | `.git`, `.hg` and `.svn`, at any depth, are left out of each sample's copy: they hold author names and emails, the cloning user's name, the path the template was cloned from and remote URLs with any token in them. `template_vcs: true` keeps them, and then all of that can reach the data |
| The network's names in the system's settings | Linux: `/etc/hosts` (other computers' names, this computer's full name) and `/etc/resolv.conf` (the network's search domain) are not readable with the network off, and `/etc/pip.conf`, `/etc/npmrc` (registry tokens), `/etc/krb5.conf` and ssh's settings never ([shell-sandbox.md](shell-sandbox.md#what-is-not-enforced)). With `network: true` the first two are readable, as name lookups need them, and what they hold can reach the data |
| The template's path | Stored with the run. A raw export writes the folder's name only |
| Links in a template | Copied as links. A link's target path is visible to commands (`ls -l`); nothing can be read through a link that leaves the workspace |

### What a script cannot do

| A script that | Ends this way |
| --- | --- |
| Loops forever | Stopped at `timeout_s`; `error` says so, and `stdout` and `stderr` hold what it wrote before |
| Waits for something that never comes (`await new Promise(() => {})`) | The same |
| Starts background processes and returns | The processes are killed when their command ends, and none is left running; the script's result is returned |
| Writes a very large file | The write fails at 256 MiB ("File too large"); a command still running while the folder is over 1 GiB and growing is stopped |
| Prints megabytes | A command's output is kept up to 1 MiB per stream; the model gets the budget's share of it, cut in the middle |
| Reads `/etc/passwd` | Linux: "Permission denied". macOS: the file is readable and holds system accounts only. `read("/etc/passwd")` throws: the path is outside the workspace |
| Reads the home folder | "Permission denied". `~` in a command is the sample's own empty `home` folder |
| Opens a socket with `network: false` | "Operation not permitted" |
| Prints the host name | The script gets `localhost` |
| Reads through a template's link that points outside | "Permission denied" for a command; `read` throws: the path is outside the workspace |
| Allocates without end | Stopped at `memory_limit_mb`; the context goes on |
| Replaces built-ins the REPL would use (`Map.prototype.clear`, `Function.prototype.call`, `Object.prototype.toJSON`) | Changes its own code only; the sample goes on |
| Leaves promise jobs that keep queueing more | Stopped at `timeout_s`; when they still run a second later, the REPL starts a fresh context and says so |

`crates/engine/tests/repl.rs` runs each of these with a real run, except the folder's limit of 1
GiB, which `crates/shell` tests with a smaller limit, and the last two, which
`crates/codemode/tests/repl.rs` runs. For the background processes it looks for them by their
command lines after the run and fails if one is left.

### The trace and the counts

The model's call is an ordinary tool call to `REPL` with `{"code": ...}`, and its tool message
holds exactly what the model saw. For viewing and audit, the tool message also has `code`
(`TraceTool.code`):

| Field | Holds |
| --- | --- |
| `code` | The script as the model wrote it |
| `status` | `ok`, `error`, `syntax_error`, `timeout` or `memory_limit` |
| `calls` | Every call the script made, in order |
| `result`, `stdout`, `stderr` | The result as JSON text and what the script wrote, before anything was cut for the model |
| `error` | The `error` the model saw |
| `logs` | Empty in this format |

Each entry of `calls` has a `kind`:

| `kind` | `method`, `tool` | `arguments` | `result` | More |
| --- | --- | --- | --- | --- |
| `shell` | `$`, `Bash` | `{"command": ...}` as bash got it, with `env` when the script set one | The standard output | `shell`: `exit_code`, `stdout`, `stderr`, `timed_out`, and `limit` (`workspace_size`, `workspace_entries`, `memory`, `processes` or `open_files`) when one stopped the command. `is_error` is true for an exit code other than 0 |
| `edit` | `edit`, `Edit` | `{"path", "old_text", "new_text"}` | `Edited <path>.` | `is_error` and the message when it threw |
| `read` | `read`, `Read` | `{"path"}` | The text | |
| `write` | `write`, `Write` | `{"path", "text"}` | `Wrote <path>.` | |
| left out | `tools.<name>`, the MCP tool | The tool's arguments | What the script got | `server`; as in the other formats |

Texts stored for a call (the command, `env` values, paths, file texts, output, results) are cut to
the run's `max_result_chars`, and a call with any text cut has `truncated: true`. A command still
running when the script's time ran out has `timed_out: true` and the output it had printed. Of the
calls over the limit of 1,000, the trace keeps the first, whose `result` says how many were
refused.

`tool_calls` counts the scripts run. `inner_tool_calls` counts the calls scripts made: shell
commands, file helper calls and MCP tool calls together, per sample and per run. While a script
runs, the in-flight list shows the sample as `code` with the number of calls so far and the ones
in progress: `$ <command>` (its first 80 characters), `edit <path>`, `read <path>`,
`write <path>` or `tools.<name>`.

### Exports in the `repl` format

The exports carry what the model saw, as in the other formats:

| Format | In the `repl` format |
| --- | --- |
| Chat messages | `tools` holds the `REPL` tool's definition; assistant turns call `REPL` with `{"code": ...}` as the arguments object; `tool` messages hold the results as sent |
| ShareGPT | `function_call` turns with the script, `observation` turns with the results, `tools` with the `REPL` tool |
| DPO, KTO (conversational) | Trajectories of `REPL` calls and results |
| Raw | Everything above, plus `trace[].code` with the script, every inner call by kind, and the whole output |

The dataset card names the format as Stellarator's:

```text
Tools: REPL (Stellarator's, after Claude Code's Code Mode): one tool, `REPL`, whose JavaScript runs shell commands in a sandboxed workspace (no network), uses the file helpers read, write, edit and calls tools.mcp__mock__lookup, tools.mcp__mock__add (MCP servers: mock). The format is Stellarator's own, modeled on the documented parts of Claude Code's Code Mode; it is not Claude Code's format
```

### At inference with the `repl` format

A student trained on these traces expects this tool: the same name, the same description, a
runtime that runs its scripts by the rules above, and results in the same JSON. No published
runtime takes this exact format. Claude Code's Code Mode has the same tool name, script style and
result fields, but its description and its result's text are not public, so a student trained
here may meet a different description there, and MCP tools may be called another way.

To serve such a student, give it the run's tool definition (`RunOut.tools.definitions`) and a
runtime with the same behavior: scripts kept in one context per conversation, `$` with Bun
Shell's API over bash in a workspace, the file helpers that were on, `tools` with the run's method
names, and the result fields above.

### The `$` of the REPL and Bun's

`crates/codemode/tests/bun` holds a corpus of 176 uses of `$` and what Bun 1.4.5 returns, throws
and prints for each (`fixtures.json`, written by `generate.mjs`). The cases use commands that Bun's
own shell and bash run the same way, on Linux and on macOS. A test
(`crates/engine/tests/repl_bun.rs`) runs the same source in a sample's REPL and compares the
returned value or the error (its name, message, exit code, `stdout` and `stderr`) and what was
printed, byte for byte. CI runs it on Linux (bash 5) and on macOS (bash 3.2).

| | Cases |
| --- | --- |
| In the corpus | 176 |
| The same byte for byte | 162 |
| Different | 14 |

Every difference is listed with its cause in `crates/codemode/tests/bun/known-differences.json`,
with what Stellarator gives for the case (`stellarator`; a text written `{"contains": "..."}`
stands for bash's wording, which differs between bash 3.2 and bash 5). The test fails on a
difference that is not listed, on a listed case that matches, and on a listed case that differs
in another way than recorded.

| Cause | Cases | Bun | Stellarator |
| --- | --- | --- | --- |
| `stdout` and `stderr` are strings | 5 | Buffers: `typeof` is `object`, the JSON form is a list of bytes, `length` counts bytes, `text("base64")` encodes, bytes that are not UTF-8 are kept | Strings, so that a result is readable JSON. `.toString()` and interpolation work on both. Bytes that are not UTF-8 become U+FFFD |
| bash runs the command line | 3 | A missing command exits with 1 and `bun: command not found`; `.cwd()` of a missing folder, or of `-P`, throws `No such file or directory` | bash's exit code 127 and message; `cd './dir' \|\| exit 1` before the command, so bash's `cd` fails, nothing of the command runs, and the error is a `ShellError` with exit code 1 |
| `.env()` adds to the environment | 2 | `.env(vars)` replaces the whole environment, `HOME` included | The sandbox's fixed variables stay; `vars` are added. `HOME`, `TMPDIR` and `PWD` keep the sandbox's values whatever `vars` says |
| `JSON.parse`'s message | 1 | JavaScriptCore's wording | V8's wording, as in every code mode format |
| `$.escape` of a backspace character | 1 | Closes and reopens the quotes after the character | Leaves the text as it is; bash reads both the same |
| Not in the sandbox | 2 | `blob()`, `$.braces` | Not defined |

What the comparison does not cover: Bun's own shell (its built-in commands, its parser, redirection
to and from JavaScript objects such as `Response` and `Buffer`), which the REPL does not have; and
Claude Code's `$`, which is not public beyond the page's example. It also does not cover a
character that is not ASCII written in a command's own text (`` $`echo 'é'` ``): Bun transpiles a
script and runs it with the character as an escape, so the corpus is ASCII, and
`crates/engine/tests/repl.rs` checks that such a command reaches bash as written. Bun's shell has
no here-documents, and it reads comments its own way, so values in and after here-documents and
after a `case` or a comment inside `$(...)` are checked against bash itself
(`crates/codemode/tests/repl_bash.rs`).

## Tools run for real

Every call is a real call, made for every sample:

- A run of 1,000 prompts with 4 samples per prompt makes thousands of calls. Mind rate limits and
  costs of the APIs behind your tools.
- **Retry failed** runs a sample again from the start, tools included. So does a sample that was
  cut off by a restart or a delete, or that was waiting to retry when the run paused.
- Tools that change things (write files, send messages, create issues) do so each time. Use
  read-only tools, a test account or a sandbox.
- Tool arguments and results are stored in the data folder with the samples, and exported.
- In the `repl` format, commands and file edits are real too, in a workspace folder that is made
  for each sample and deleted with it. They change nothing outside that folder, except through
  the network when the run turns it on ([What a command with the network reaches](#what-a-command-with-the-network-reaches));
  MCP tools called from a script change what they change.

## Stdio servers in server mode

A stdio server is a command that Stellarator starts. The Docker image and `stellarator-server` have
no sign-in and listen on the network, so anyone who reaches the port could make Stellarator run a
command. In server mode, stdio servers are therefore refused: adding, checking and running them
answers 403 with an explanation, and imported stdio entries are listed as errors. HTTP servers work
everywhere.

The operator can allow stdio servers by starting Stellarator with:

```sh
STELLARATOR_ALLOW_STDIO_MCP=1
```

Do this only on a trusted network. In Docker, the command runs inside the container, which has no
Node.js, Python or Docker: build an image that adds them, or run the MCP server outside and add it
over HTTP. The desktop app allows stdio servers: it opens no port.

`GET /api/settings` returns `stdio_mcp_allowed`.

## The shell in server mode

A run in the `repl` format can run shell commands, which Stellarator starts on its own machine,
and can copy a template folder of that machine. Both need `STELLARATOR_ALLOW_SHELL=1` in server
mode, for the reason stdio servers need their own switch; the desktop app allows them. Commands
with the network also need `STELLARATOR_ALLOW_SHELL_NETWORK=1`: they reach the machine's own
services, Stellarator's API among them.
[Where the shell runs](#where-the-shell-runs) has the details, and
[docker.md](docker.md#the-shell-of-repl-runs) what holds in a container.

`GET /api/settings` returns `shell`: whether this computer has a sandbox, and whether runs may
use it (`allowed`) and give its commands the network (`network_allowed`).

## Try it with the mock

The mock model server (`stellarator-mock`, or `docker compose --profile mock up -d`) also serves
two small MCP servers:

| Server | Address | Tools |
| --- | --- | --- |
| The catalog | `http://localhost:9100/mcp` (`http://mock:9100/mcp` from the Docker container), or over stdio with `stellarator-mock mcp-stdio` | `lookup` (a short text about the query), `add`, `fail` (always an error result), `slow` (waits, default 2 s), `chart` (a text and an image part), `repeat` (long results) and, over stdio, `crash` and `getenv` |
| The issue tracker | `http://localhost:9100/tracker/mcp` | `list-issues` (500 generated issues; it declares an output schema and answers with structured content), `get_issue` (JSON as text), `create_issue`, `search` (a JSON array as text) and `delete`. The server sends `instructions`, which the `runtime` format shows in `codemode.describe` |

The tracker's names exercise code mode's naming: `list-issues` becomes `list_issues`, `delete`
becomes `delete_`. The models `mock-tools` (calls tools, then answers with the results),
`mock-tools-loop` (always calls tools) and `mock-no-tools` (refuses `tools` like vLLM without a
parser) exercise the loop. Writing `tool:<name>` in a prompt makes `mock-tools` call that tool, and
`both` makes it call two tools in parallel.

In code mode, `mock-tools` writes JavaScript for the code tool, calling the methods its description
declares. `code:plain`, `code:fence` (in a markdown fence, ending in an expression), `code:loop`,
`code:catch` (a try/catch around `fail`), `code:parallel` (`Promise.all`), `code:throw`,
`code:slow`, `code:syntax`, `code:infinite` and `code:memory` in the prompt pick the code; without
one, a hash of the prompt picks among the first five.

Given the `runtime` format's tool, `mock-tools` works as its description says, one execution per
request: `codemode.search` with up to three words of the prompt (numbers and words such as "the"
left out), `codemode.describe` of the best match (of the first connector when nothing matched), a
call of that method with arguments read from the described types, then the answer. A prompt such
as `list issues` finds `tracker.list_issues`, and `add 4 and 5` finds `mock.add`. `code:discover`
searches and describes in one execution; `code:catch`, `code:throw`, `code:step`
(`codemode.step`), `code:slow`, `code:syntax`, `code:infinite` and `code:memory` shape the call.
`mock-tools-loop` repeats the call and never answers.

Given the `REPL` tool, `mock-tools` writes scripts for it, one per request, then answers from
their results. `repl:` in the prompt picks the script; without one, a hash of the prompt picks
among the shapes the tool's description allows.

| In the prompt | The script |
| --- | --- |
| `repl:shell` | A command's output with `.text()` |
| `repl:nothrow` | A failing command with `.nothrow()`; its exit code and `stderr` are the result |
| `repl:edit` | `write`, then `edit`, then `read` of one file |
| `repl:example` | The example of Claude Code's page: a command finds a file with `maxAttempts: 3`, `edit` changes it, and the result holds a command's promise. Needs a template with such a file |
| `repl:tool` | One tool call |
| `repl:loop` | A loop over tool calls, with a `console.log` |
| `repl:throw` | Output, then an uncaught error |
| `repl:state` | Two scripts: the first declares variables, the second uses them |
| `repl:slow` | A command that takes a second (the `slow` tool in a run without a shell) |
| `repl:syntax`, `repl:infinite`, `repl:memory` | Invalid JavaScript, `while (true) {}`, allocation without end |
| `repl:script` | The rest of the prompt is the script; lines of `---` separate the scripts of successive requests |

## API

| Route | Body | Answer |
| --- | --- | --- |
| `GET /api/mcp-servers` | | `[McpServerOut]` |
| `POST /api/mcp-servers` | `McpServerIn` | 201 `McpServerOut` |
| `POST /api/mcp-servers/import` | `{"text": "<pasted JSON>", "check": false}` | `{"created", "errors", "notes"}` |
| `GET /api/mcp-servers/{id}` | | `McpServerOut` |
| `PATCH /api/mcp-servers/{id}` | `McpServerPatch` (`env` and `headers`: a value replaces, `null` keeps, a name left out is removed) | `McpServerOut` |
| `DELETE /api/mcp-servers/{id}` | | 204; 409 while a running run uses it |
| `POST /api/mcp-servers/{id}/check` | | `McpServerOut` with `status` `ok` or `error` |
| `POST /api/runs/tool-snapshot` | `{"params": {"tools": RunTools}}`, as in `POST /api/runs` | `ToolSnapshot`: what a run created now with these tools would send (`RunOut.tools`). No run is created. The servers are checked as for a run, and errors name the same fields (`params.tools...`) |

A run's tools are `params.tools` in `POST /api/runs` (`mode` and `code` for code mode, `code.format`
for its three formats); `RunOut.tools` holds the definitions sent, and in code mode
`RunOut.tools.code` the format (`kind`), the namespaces and, for the `runtime` format, the
connectors. A
sample's `trace` (in `GET /api/samples/{id}`) lists the messages after the prompt, `tool_calls`
counts the calls run and `inner_tool_calls` the calls made by code (MCP calls; in the `repl`
format also shell commands and file helper calls). `GET /api/settings` returns `stdio_mcp_allowed`
and `shell`. The types are in [`crates/api`](../crates/api/src/lib.rs).
