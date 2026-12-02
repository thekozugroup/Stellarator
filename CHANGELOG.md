# Changelog

Each version's section is copied into its GitHub release under "What's new".

## 0.5.0

### Tool use from MCP servers

- Runs can give the model tools from MCP servers. Stellarator runs each call on its server, sends
  the result back, and repeats until the model answers or a limit on rounds is reached. Each
  sample keeps its whole trace: every assistant turn with its thinking and tool calls, every tool
  result, and the final answer. See [docs/tools.md](docs/tools.md).
- MCP servers: add them by pasting the JSON from Claude Desktop, Cursor, Windsurf or VS Code, or
  one at a time; stdio and streamable HTTP. A check lists their tools. Env and header values are
  secrets, returned as hints only and kept when a server is edited.
- Per run: pick servers and tools, the number of rounds (default 8), a timeout per call (60 s), a
  limit on result length (20,000 characters) and `tool_choice` (`auto` or `required`). The exact
  tool definitions are stored with the run; two servers' tools of the same name become
  `<server>__<tool>`.
- Bad arguments, unknown tools, tool errors and timeouts go back to the model as the tool's result.
  A crashed MCP server is reconnected once. An endpoint without tool calling pauses the run with
  the flags to add. Samples out of rounds are truncated with finish reason `tool_rounds`.
- Exports: chat messages with `tool_calls`, `tool` messages and a `tools` column (TRL, Axolotl);
  ShareGPT with `function_call` and `observation` turns (LLaMA-Factory); raw with the trace; DPO
  and KTO with whole trajectories. Alpaca and prompt-completion are refused for runs with tools.
  Parquet marks tool arguments and definitions as JSON, so `datasets` reads them as objects.
- In server mode (Docker, `stellarator-server`), stdio MCP servers, which start commands, need
  `STELLARATOR_ALLOW_STDIO_MCP=1`. The desktop app allows them.
- The mock server serves an MCP server at `/mcp` and on stdio (`stellarator-mock mcp-stdio`), and
  tool-calling models (`mock-tools`, `mock-tools-loop`, `mock-no-tools`).

### Code mode

- A run with tools can use Code Mode as Cloudflare's `@cloudflare/codemode` 0.5.6 defines it
  (`params.tools.mode: "code"`). The model gets one tool, `codemode`, whose description holds
  TypeScript declarations of the MCP tools (one namespace per server, or all under `codemode`). It
  writes a JavaScript async arrow function that calls them; the code runs in a QuickJS sandbox in
  Stellarator, and only its result and console output go back to the model, in the format
  Cloudflare's Code Mode sends through the AI SDK. See
  [docs/tools.md](docs/tools.md#code-mode).
- Cloudflare's own JavaScript generates the types, normalizes the code (with acorn) and truncates
  results (6,000 tokens by default), run as published in QuickJS; tests compare them with the
  package's output.
- A second format, `params.tools.code.format: "runtime"`, reproduces the setup Cloudflare's
  documentation leads with: the durable runtime, `createCodemodeRuntime(...).tool()` with one
  `McpConnector` per MCP server. The tool's description lists the connectors and declares no
  types; the model finds methods with `codemode.search` and `codemode.describe`, then calls them;
  results come back as `{"status": "completed", "executionId": ..., "result": ..., "logs": [...]}`
  or `{"status": "error", ...}`, not shrunk unless the run sets a budget. `connector_hints` adds a
  hint per connector, and `codemode.describe` of a connector shows the MCP server's instructions
  (`server_instructions`). Approvals, saved snippets and rollback are not simulated: a run behaves
  as a runtime with none configured. The default format is unchanged (`code_tool`).
- Code mode is checked against the real package. A reference harness
  (`crates/codemode/tests/golden`) runs `@cloudflare/codemode` 0.5.6 on workerd through the AI SDK
  for both setups and records what a model server receives; a conformance test runs the same 661
  and 749 conversations through Stellarator and compares them byte for byte. 528 and 618 are the
  same; the rest are listed by cause (QuickJS's syntax error and some engine error messages,
  Workers globals and `Intl` the sandbox does not define, and a few more) in
  [docs/tools.md](docs/tools.md#how-close-it-is-to-cloudflares).
- To get there, the sandbox now loads the module Cloudflare's executor builds and defines the
  Workers globals that behave the same: `URL`, `URLSearchParams`, `TextEncoder`, `TextDecoder`,
  `atob`, `btoa`, `crypto.randomUUID`, `structuredClone`, `performance.now`, `setImmediate`, and a
  `fetch` that is refused as in a Worker without outbound access. Engine errors with a fixed V8
  wording read as V8's (`Cannot read properties of undefined (reading 'x')`), and so do
  `JSON.parse` errors. Code that does not parse answers as workerd does
  (`Error: Failed to start Worker:\nUncaught SyntaxError: ...`), where it answered
  `SyntaxError: ...`. Console output inside an error is no longer shortened.
- Between rounds, a code mode run sends the assistant message back as the AI SDK does: `content`
  is `null` when there was no text, and the call's arguments are `{"code": ...}` written again
  with `JSON.stringify`. The trace keeps what the model wrote.
- `params.tools.code.max_result_tokens` can be null, the default, which means the format's own:
  6,000 for `code_tool`, no truncation for `runtime`. Stored runs read as before.
- Per run: the tool's name and description template, the namespaces, the execution timeout (60 s),
  the result budget and a memory limit (128 MB). Executions have no network or file access. The
  sandbox's allocator keeps the memory limit and records when it refused memory, so code that hit
  the limit ends with `out of memory` and status `memory_limit` whatever QuickJS then threw (when
  it cannot even make its error it throws `null`).
- The trace keeps, for each execution, the code as run, every MCP call it made (arguments, result,
  errors, latency), the console output and the error. The live view shows running code and the
  tool calls in progress. Samples and runs count these inner calls (`inner_tool_calls`).
- Exports carry what the model saw: messages and ShareGPT hold the code tool's definition, the
  calls with their code and the results; raw also holds the inner calls.
- In the app, New run's Tools group has a Mode switch (Direct tools, Code mode) and the code mode
  settings, including Customize… for the description; Run again copies them. A code mode run shows
  a "Code mode · N tools" chip with the declarations the model was given, and Code runs and Tool
  calls tiles. The sample viewer shows each execution as a card: the code as the model wrote it
  (with the normalized code that ran below it), the calls it made, its console output, and the
  result the model saw.
- The app works with both formats. In New run, Setup under the Mode picks Code tool or Durable
  runtime, with one line on what the model does in each. The runtime setup has a hint per picked
  server and a switch for the servers' instructions, and no namespaces setting. Its Customize…
  starts from the description the runtime writes for the picked servers, which the app reads from
  the server. The result limit is empty by default and shows the setup's own limit (6,000 tokens,
  or none); an empty limit is stored as null. Run again copies the setup, the hints and the switch.
- A code mode run's chip names its setup ("Code mode · Durable runtime · 5 tools"). Its popover
  shows the methods, the types and the description the model was given; for the runtime, each
  connector with its hint and its server's instructions, and the types a connector at a time, as
  `codemode.describe` returns them.
- The sample viewer shows a runtime execution in the same parts as a code tool one: the result or
  the error the model saw, the console output, and the calls it made. The exact tool message, with
  the runtime's status and execution id, is in a row that opens and has a copy button. An
  execution that only looks tools up says "search" or "describe" where another says how many tool
  calls it made. Preference cards and the export's note follow the setup.
- `POST /api/runs/tool-snapshot` answers with the tool definitions a run with the given
  `params.tools` would send, without creating the run.
- MCP tool lists keep each tool's output schema, which code mode turns into the method's result type.
- The mock tool model writes JavaScript when it is given a Code Mode tool (`code:loop`,
  `code:catch`, `code:fence` and more in the prompt pick the shape). Given the runtime format's
  tool it searches, describes and then calls, one execution per request. The mock serves a second
  MCP server, an issue tracker at `/tracker/mcp`, with instructions and an output schema.

### The REPL format

- A third code mode format, `params.tools.code.format: "repl"`. The model gets one tool, `REPL`,
  and writes a JavaScript script with top-level `await`. The script runs shell commands with a `$`
  template, reads and edits files with `read`, `write` and `edit`, and calls the run's MCP tools as
  `tools.mcp__<server>__<tool>(args)`. The value of its last expression is the result. See
  [docs/tools.md](docs/tools.md#the-repl-format).
- The format is Stellarator's own, modeled on Claude Code's experimental Code Mode. Claude Code
  documents the tool's name and input, one example script and the result's field names; the format
  follows those. Its tool description and the text of its results are not public, so the
  description, the result's text, the way scripts call MCP tools, `read` and `write`, and the
  keeping of variables are Stellarator's. A dataset in this format is not in Claude Code's format,
  and the dataset card says so.
- Each sample has one JavaScript context, kept across its `REPL` calls: what a script declares at
  the top level is there in the next one, a name can be declared again, and a script that fails
  keeps what ran before it. Nothing is shared between samples.
- Each sample has a workspace folder of its own, empty or a copy of the run's
  `workspace_template`, deleted when the sample ends. Shell commands run with bash in it, inside
  the operating system's sandbox (`crates/shell`: Landlock and seccomp on Linux, Seatbelt on
  macOS), with no network unless the run sets `network`. There is no unsandboxed mode.
- `$` follows the documented API of Bun Shell's `$`: `.text()`, `.json()`, `.lines()`, `.quiet()`,
  `.nothrow()`, `.throws()`, `.cwd()`, `.env()`, an error with `exitCode`, `stdout` and `stderr`
  for a failing command, and interpolated values passed as single arguments. It is compared with
  Bun 1.4.5 over 176 recorded cases (`crates/codemode/tests/bun`): 162 are the same byte for byte,
  and the 14 that differ are listed by cause (strings where Bun has Buffers, bash running the
  command line, and a few more), each with the outcome Stellarator gives, which the test checks.
- `$` quotes each value for where bash reads it, here-documents, comments and arithmetic included,
  so no value runs as a command or changes the command's structure. Where quoting cannot keep a
  value one argument, `$` throws instead of running the command: in the text or the delimiter of a
  here-document, inside backticks, and after a `case` or a comment inside `$(...)`. `.cwd(dir)`
  runs `cd './dir' || exit 1` on a line of its own before the command, so all of the command runs
  in the folder, and none of it when the folder is missing.
- A script cannot stall its sample: the REPL's own handling of calls, output and a script's end
  uses the built-ins as they were before any script ran, and keeps the time limit on. Work a
  script leaves running that cannot be stopped makes the REPL start a fresh context and say so. A
  call that is still waiting when its script ends rejects at once in a later script; a file
  helper's call that already started is waited for and recorded as it ended. A script that runs
  out of memory, even while it takes a call's answer, ends with the memory error at once.
- The tool's result is JSON with Claude Code's documented field names: `result`, `stdout`,
  `stderr`, `toolsUsed` (`Bash` for `$`, `Edit`, `Read`, `Write`, and each MCP tool's name), and
  `error` in place of `result` for a script that failed, timed out or ran out of memory. Each of
  `result`, `stdout` and `stderr` over the budget (6,000 tokens by default) is cut in the middle.
- Per run: `shell`, `network`, `workspace_template`, the `helpers` that are on, `tool_pattern`
  (how MCP tools are named), and the tool's name, description template, script timeout (60 s),
  result budget and memory limit. A `repl` run needs no MCP server; it is refused only when it
  would offer the model nothing.
- A run with the shell is refused where commands cannot run (Windows, Linux before 6.2), with the
  sandbox's reason and the ways out. In server mode (Docker, `stellarator-server`) the shell and
  workspace templates need `STELLARATOR_ALLOW_SHELL=1`; the desktop app allows them.
  `GET /api/settings` returns `shell`: whether this computer has a sandbox, why not, and whether
  runs may use it. A sandbox that did not pass its startup check is reported as `mechanism: none`.
- Commands with the network (`network: true`) reach every address the machine reaches: its own
  services on loopback (in server mode Stellarator's API, which has no sign-in), the local
  network, link-local and cloud metadata addresses. In server mode such a run needs
  `STELLARATOR_ALLOW_SHELL_NETWORK=1` besides `STELLARATOR_ALLOW_SHELL=1`, and is refused with 403
  without it; `GET /api/settings` reports `shell.network_allowed`. docs/tools.md lists what such a
  command reaches; an API token for server mode, which would close the gap for Stellarator's own
  API, is not built yet.
- Shell commands of all runs share a cap on how many run at once: 2 per processor (at least 4)
  per run, and 4 per processor (at least 8) in the whole Stellarator, which
  `STELLARATOR_MAX_COMMANDS` sets. A command waits for a free slot within the script's time.
- `stellarator-server shell-check` prints which sandbox the machine has, runs two commands through
  it, and exits 0 only if they ran. A new workflow builds the Docker image and runs it inside: the
  sandbox works in a container with Docker's default settings on a host with Linux 6.2 or later
  ([docs/docker.md](docs/docker.md#the-shell-of-repl-runs)).
- In what a command prints and in what `read` returns, before a script gets it, the computer's
  host name (and on macOS its computer name and local host name) becomes `localhost`, the user's
  login name `user` and the user's full name `User`. A name is replaced where it is a whole word,
  also right after an escape such as `\t`, `%20`, `^I` or an ANSI color code; a name shorter than
  3 characters only where it is a whole path component or a whole line. This is best effort: a
  name split across output, encoded, or inside a longer word stays. `write` and `edit` put a
  file's own names back where the script left the text as `read` gave it. A raw export writes a
  template's folder name, not its path.
- A template's `.git`, `.hg` and `.svn` folders are left out of each sample's copy, since they
  hold names, emails and remote URLs; `template_vcs: true` keeps them.
- A sample's file helper calls run one at a time, in the order the script made them, and a call
  that has started runs to its end: parallel edits of one file all apply, and the trace records
  what each call did. The run's side refuses a command or a helper call that the run's settings
  turned off, whatever the script sends.
- The trace keeps, for each script, every call it made with its kind: a shell command (the command
  line, exit code, output, whether the script's time ran out or a limit stopped it), `edit`,
  `read`, `write` (the path and the texts), or an MCP tool call. `inner_tool_calls` counts all of
  them. The live view shows the commands and calls in progress. Exports carry what the model saw;
  raw also holds the inner calls.
- The mock tool model writes scripts when it is given the `REPL` tool (`repl:shell`,
  `repl:nothrow`, `repl:edit`, `repl:tool`, `repl:loop`, `repl:throw`, `repl:state` and more in the
  prompt pick the script; `repl:script` takes the script from the prompt).
- The Docker image installs the nsh release the app accepts (0.6.1); it had installed the newest,
  which the app's `nsh.json` refuses since nsh 0.7.
- When Stellarator is killed on Linux, a helper process (`stellarator-shell-reaper` in `ps`,
  started with the first command) kills what the commands left running and deletes their folders
  at once. In the AppImage and on macOS that happens when Stellarator next starts.
- On macOS a command is stopped, with `limit: "open_files"`, when its processes together hold
  more than a sixteenth of the files the computer may have open (`kern.maxfiles`), so that one
  command cannot keep every program on the Mac from opening files.
- Inside the sandbox, `/etc/hosts` and `/etc/resolv.conf` are readable only with the network on,
  and `pip.conf`, `npmrc`, `krb5.conf` and ssh's settings not at all. `tini`, `dumb-init` and
  `ulimit -s unlimited` fail there. A command line too long to start fails with exit code 126
  ("Argument list too long"), which `$` throws as an error the script can catch.
- The app has no control for the format yet: set it in the API. Run again of a run in this
  format keeps all its settings.

### Third-party notices

- `THIRD-PARTY-NOTICES.md` lists the third-party code in everything Stellarator ships, with the
  license texts: the 519 Rust packages compiled into the Docker image (amd64, arm64), the app
  (macOS, Windows, Linux) and the web UI, and 18 other items (the Rust standard library, fonts,
  icons, code mode's JavaScript, the macOS sandbox profile, KaTeX's data and mhchem in the math
  renderer, the AppImage runtime and the six libraries it links, Inno Setup).
  `tools/notices/notices.py` writes it from the lock files; CI fails when a dependency changes and
  the file does not, or when a font, icon or script that ships is not in it.
- The AppImage starts with a pinned AppImage runtime (type2-runtime 20251108, checked by its
  sha256 and in the built AppImage), and each release carries the source of that runtime and of
  libfuse, which it links (LGPL-2.1), beside the AppImage.
- Settings > About > Licenses shows it in the app and the web UI: Stellarator's own license, the
  packages grouped by license or found by a search, and each one's license texts.
- The installers put it beside the app (macOS `Contents/Resources`, the Windows install folder,
  `/usr/share/doc/stellarator` for the `.deb` and the AppImage); the Docker image has it in
  `/usr/share/doc/stellarator`, and `stellarator-server notices` prints it.
- `app/Cargo.lock` now pins the crates of the runner `nsh package` builds (`app/packaging/runner`),
  which nsh used to resolve anew at each build.

### Fixes

- The live view lists requests in flight oldest first also when several start at the same moment.

## 0.4.0

### A native app

- The desktop app is rewritten in Rust on nsh (Native Shell). Its window is drawn with each
  system's own toolkit (AppKit on macOS, Win32 on Windows, GTK 4 on Linux) instead of a web page
  in the system's web view, and the server runs inside the same process with no network port.
  Every screen, dialog and export works as in 0.3, with the same design.
- The browser UI that Docker and `stellarator-server` serve is the same code compiled to
  WebAssembly. Each screen has its own address (`/runs/4`, `/prompts/import`, `/preferences/1`):
  back and forward move through the app, and a link opens the screen it names.

### Smaller in memory

- One process and no web view. Idle on the Runs screen, measured in CI: a 16 MiB footprint on
  macOS 26 and 21 MiB of private memory on Windows. 0.3 also ran the system web view's processes;
  on Linux those held about 240 MB more.
- The installers are larger, because the app carries its own fonts and drawing code instead of
  using the system's web view: the Apple Silicon `.dmg` is 32.2 MB (16.0 MB in 0.3.1), the
  Windows `-setup.exe` 19.6 MB (10.5 MB). The AppImage is smaller, 28.0 MB instead of 93.5 MB, as
  it no longer bundles WebKitGTK.

### New installers

- macOS 14 or later, Apple Silicon and Intel. Windows 10 or 11: the `-setup.exe` and the `.msi`
  both install for your account, without administrator rights, with a Start menu shortcut. Linux
  with GTK 4.14 or later (Ubuntu 24.04+, Debian 13+, Fedora 40+): the `.deb` and an AppImage.
  macOS 12 and 13, Ubuntu 22.04 and Debian 12 are no longer supported.
- No WebView2 or WebKitGTK is needed.

### Desktop behavior

- One copy per data folder. Opening the app again brings its window forward, and a second
  process on the same data folder (another copy, or `stellarator-server` started on it) says
  "Stellarator is already open" and quits, so two processes never write one database.
- The window opens where you left it: size, position, and maximized or full screen. It shows once
  it is ready, with its final corners.
- The macOS menu bar has Settings… (⌘,) in the app menu and Back (⌘[) in View; the Window menu
  lists the window and macOS's tiling items.
- Updates are signed with new keys and read `nsh-latest.json`.

### Fixes

- Stopping an import that finishes before the stop reaches the server keeps the prompt set: the
  server now refuses to delete a set whose import is done (`POST /api/prompt-sets/{id}/stop`).

### Coming from 0.3

- 0.3's updater cannot install 0.4.0: download it by hand from this release. Quit 0.3 first.
- Your runs, prompt sets, endpoints and settings are in the same data folder and open as they are.
  The window's size and the theme start from their defaults.
- On Windows, uninstall 0.3 from Settings > Apps: the new installers do not remove it. On macOS,
  dragging the app to Applications replaces 0.3; on Linux the `.deb` installs over it.

## 0.3.1

### Fixes

- Windows: the app opens its database again. The data folder's full path (`\\?\C:\...`) was read
  as a database URL, so the `?` started a query and the server stopped at launch with "unknown
  query parameter". The server now opens the database file by its path.

## 0.3.0

### A new look

- A new design system (DESIGN.md): Inter for text and Roboto Mono for data, an ink near-black,
  neutral grays, a periwinkle accent on data, coral for attention and green for success, and cards
  set apart by tone instead of borders.
- Detail screens open with a large title, a row of chips (status, model, endpoint, prompt set) and
  the facts as tiles; the toolbar shows where you are ("Runs / Distill gsm8k").
- Frosted, tinted materials on the chrome that floats over content: the toolbar once you scroll,
  menus, dialogs, sheets, toasts, the phone tab bar, and the action bars of New run, Import and
  preference review, which now float above the content.
- A run's chart counts back from now, cuts out paused time, and flags the change in tokens per
  second after you change seqs. The sequences in flight read like a log.
- Endpoints and prompt sets get a small pixel-field tile.

### Corners that fit the window

- On macOS 26 the window now has the larger corners of macOS 26 apps with a toolbar (26 pt
  instead of 16 pt), and the traffic lights sit where macOS puts them. The sidebar, dialogs,
  sheets and everything inside them are concentric with those corners. On macOS 15 and earlier,
  Windows and Linux the sidebar runs flush with the window's edge.

### New mark and app icon

- A simpler, monochrome mark, and an app icon styled like a stock macOS app: a two-color gradient
  with the mark in frosted glass.

## 0.2.1

### Looks and feels like a Mac app

- A floating sidebar and a toolbar at the top of each page (title, back, actions), as in macOS 26.
  The toolbar frosts once content scrolls under it.
- Menus, popovers, tooltips, dialogs, sheets and toasts use a frosted blur that stays legible over
  anything behind it. It turns solid with Increase Contrast or Reduce Transparency.
- macOS sizes for mouse and trackpad (13 px text, 28 px controls), iOS sizes on touch (44 pt
  targets). The system font on Apple devices.
- Lists in the macOS table style; New run and Settings laid out like System Settings.
- On phones: a floating tab bar, large titles, and "+" and "…" in the top bar.
- The macOS window has no separate title bar: the sidebar runs to the top with the traffic lights.

### New app icon

- Two white glass coils over a plasma gradient. On macOS 26 the system draws it in Liquid Glass and
  follows the Dock's dark, tinted and clear styles.

### Importing prompts

- Simple mode (the default): paste a Hugging Face link or name and it loads by itself, picks the
  prompt and system prompt columns, the split, and the first user turn of conversations, removes
  duplicates, and lists what it picked and what it left out.
- Advanced mode shows every setting. Every field has an info button that explains it.
- A dataset without a split called "train" uses the first one named like it (such as train_sft).

### Updates

- In-app updates from GitHub Releases: a check at start and every 6 hours, a dialog to install and
  restart, and Check for Updates… in the macOS app menu. On in builds made with the signing key;
  see docs/desktop.md.

### Fixes

- An equation on its own line (`$$ … $$`) renders as display math instead of small inline math.

## 0.2.0

- The first release: the desktop app for macOS, Windows and Linux.
