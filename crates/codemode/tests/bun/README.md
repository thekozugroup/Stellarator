# Bun fixtures for the `repl` format's `$`

The `repl` format's `$` follows the documented API of
[Bun Shell's `$`](https://bun.sh/docs/runtime/shell). This folder holds what real Bun does for a
corpus of `$` uses, and the script that writes it. A Rust test runs the same corpus through
Stellarator and compares. Nothing here runs in Stellarator itself, `node_modules` is not committed,
and no code of Bun is in the repository: `js/repl.js` was written from Bun's documentation and from
these recorded answers.

## What is here

| File | What it holds | Written by | Read by |
| --- | --- | --- | --- |
| `corpus.mjs` | 176 cases: each a function of `$` that returns a value | by hand | `case.mjs`, `generate.mjs` |
| `case.mjs` | Runs one case in Bun and writes what it returned or threw | by hand | `generate.mjs` |
| `generate.mjs` | Runs every case in a Bun process and an empty folder of its own, and writes `fixtures.json` | by hand | you |
| `fixtures.json` | Per case: its source, what it returned or threw, and what the process printed to stdout and stderr | `generate.mjs` | `crates/engine/tests/repl_bun.rs` |
| `known-differences.json` | The cases where Stellarator's answer differs, grouped by cause, with one reason per cause | by hand | `crates/engine/tests/repl_bun.rs` |

## Versions

Pinned in `package.json` and `package-lock.json`; `fixtures.json` repeats it under `source`.

| Package | Version |
| --- | --- |
| `bun` (npm) | 1.4.5 |

## What the corpus covers

| Group | Cases | What |
| --- | --- | --- |
| `output/` | 23 | `.text()`, `.json()`, `.lines()`, the awaited object and its methods, `then` and `finally`, several commands at once |
| `syntax/` | 13 | Pipes, `&&` and `||`, `$(...)`, redirection to a file, a variable before a command, backslashes in the template |
| `error/` | 24 | Exit codes, the error's fields and methods, `.nothrow()`, `.throws()`, `$.nothrow()` and `$.throws()` |
| `start/` | 5 | A command starts when it is awaited; one that is running cannot be changed; `$` called without a template |
| `echo/` | 12 | What is printed to stdout and stderr, and what `.quiet()`, `.text()`, `.json()` and `.lines()` keep back |
| `interp/` | 66 | Interpolated strings with every kind of special character, numbers, arrays, `{ raw }`, values inside quotes and inside `$(...)`, after a `$` or a `~`, inside braces and in a comment, half of a character, values that are refused |
| `cwd/`, `env/` | 17 | `.cwd()` (a missing folder, one named like an option, an empty command), `.env()` (half of a character in a value, `HOME` that stays), `$.cwd()`, `$.env()` |
| `escape/` | 9 | `$.escape`, each ASCII character included |
| `buffer/`, `missing/` | 7 | Where Bun's values are Buffers, and what the sandbox does not have |

The commands are ones that Bun's own shell and bash run the same way (`printf`, `sh -c`, `cat`,
pipes, redirection to a file): in Stellarator the command line goes to `bash -c`, so a case that
depended on Bun's shell parser would compare the two shells, not the two `$`. They are also ones
that bash 5 with GNU tools (Linux) and bash 3.2 with BSD tools (macOS) run the same way: CI runs
the test on both. A case reads `stdout` and `stderr` with `.toString()`, which Bun's Buffers and
Stellarator's strings both have.

`corpus.mjs` is ASCII, and `generate.mjs` refuses it otherwise. Bun transpiles a module before it
runs it and writes a character that is not ASCII as an escape. In a template's text the escape is
part of the command: `` $`printf 'é'` `` runs as `` $`printf '\u00E9'` ``, which GNU printf and
bash 5 print as `é` and bash 3.2 prints as six characters. So a command that needs such bytes
writes them as octal escapes for `printf` (`'\303\251'`), and a JavaScript string writes its own
escapes (`"\xE9"`). `fixtures.json` holds each case as Bun ran it (`toString()` of the function).
A command with such a character in its own text is checked in `crates/engine/tests/repl.rs`.

## Write the fixtures again

Needs Node (for npm) on Linux or macOS. From this folder:

```bash
npm ci
```

```bash
./node_modules/.bin/bun generate.mjs
```

A run takes about 10 seconds and gives the same file every time. `--check` compares with
`fixtures.json` and writes nothing; `--only=<text>` prints the cases whose id contains the text.

Each case runs with the environment a command has in Stellarator's sandbox (`PATH`, `LANG`, `TZ`,
`TERM` and a `HOME` beside the working folder), so nothing of the machine that writes the fixtures
gets into them.

## The test

```bash
cargo test -p stellarator-engine --test repl_bun -- --nocapture
```

It runs every case in a sample's REPL (a workspace of its own, bash in the sandbox of
`crates/shell`) and compares what the case returned or threw and what was printed, byte for byte.
It prints the counts and fails when:

- a case differs and is not in `known-differences.json`;
- a case in `known-differences.json` matches (the list is out of date);
- the list names a case that does not exist.

`BUN_ONLY=<text>` runs the cases whose id contains the text. The test needs the sandbox: on a
computer without one (Windows, Linux before 6.2) it prints `SKIPPED ...` and returns.

With Bun 1.4.5: 176 cases, 162 the same, 14 different.

## Known differences

`known-differences.json` is edited by hand: `causes[]` with `id`, `title`, `reason` and `cases`. A
difference belongs there only when the sandbox cannot match it; the table in `docs/tools.md` (The
`$` of the REPL and Bun's) is written from this list.

| Cause | Cases | Bun | Stellarator |
| --- | --- | --- | --- |
| `stdout` and `stderr` are strings | 5 | Buffers: `typeof` is `object`, the JSON form is a list of bytes, `length` counts bytes, `text("base64")` encodes, bytes that are not UTF-8 are kept | Strings: `.toString()` and interpolation work the same; bytes that are not UTF-8 become U+FFFD |
| bash runs the command line | 3 | A missing command exits with 1 and `bun: command not found`; `.cwd()` of a missing folder, or of `-P`, throws `No such file or directory` | bash's exit code 127 and message; `cd './dir' \|\| exit 1` before the command, so bash's `cd` fails, nothing of the command runs, and the command's error is a `ShellError` |
| `.env()` adds to the environment | 2 | `.env(vars)` replaces the whole environment, `HOME` included | The sandbox's fixed variables stay; `vars` are added; `HOME`, `TMPDIR` and `PWD` keep their values |
| `JSON.parse`'s message | 1 | JavaScriptCore's wording | V8's wording, as in every code mode format |
| `$.escape` of a backspace | 1 | Closes and reopens the quotes after the character | Leaves the text as it is; bash reads both the same |
| Not in the sandbox | 2 | `blob()`, `$.braces` | Not defined |

## Moving to a new release of Bun

1. Change the version in `package.json` and run `npm install`.
2. `./node_modules/.bin/bun generate.mjs`, then read the diff of `fixtures.json`.
3. Run the test. Fix what can match in `js/repl.js`; list what cannot.
4. Update the counts here and in `docs/tools.md`.
