// The cases of the comparison with Bun Shell's `$`: each is a function of `$` (and of `values`,
// below) that returns a value JSON can hold. `generate.mjs` runs each one in real Bun, in a process and an empty folder of its
// own, and records what it returned or threw and what the process printed. The Rust test
// (crates/engine/tests/repl_bun.rs) runs the same source through the `repl` format's `$`.
//
// What a case may use: `$` and the language. The commands are ones that Bun's own shell and bash
// run the same way (`printf`, `sh -c`, `cat`, `true`, `false`, pipes, `&&`, redirection to a
// file), since in Stellarator the command line goes to bash. A case reads `stdout` and `stderr`
// with `.toString()`: Bun gives Buffers there and Stellarator strings, and both have it.
//
// This file is ASCII, and generate.mjs refuses it otherwise. Bun transpiles a module before it
// runs it, and writes a character that is not ASCII as an escape: in a template's text the
// command would then hold `\u00E9`, six characters that GNU printf and bash 5 read as one and the
// bash 3.2 of macOS prints as they are. So a command that needs such bytes writes them as octal
// escapes for printf, and a JavaScript string writes its own escapes.

// Values several cases interpolate, given to each case as its second argument.
export const values = {
  s: "a b  c",
  special: `it's "q" $HOME \`x\` \\ *`,
};

export const cases = {
  // ---------------------------------------------------------------- reading output
  "output/text": async ($, v) => await $`echo hello`.text(),
  "output/text-no-newline": async ($, v) => await $`printf 'no newline'`.text(),
  "output/text-empty": async ($, v) => await $`true`.text(),
  "output/text-multiline": async ($, v) => await $`printf 'one\ntwo\nthree\n'`.text(),
  "output/json-object": async ($, v) => await $`echo '{"a": [1, 2], "b": null}'`.json(),
  "output/json-array": async ($, v) => await $`echo '[1, "two", false]'`.json(),
  "output/json-number": async ($, v) => await $`echo 42`.json(),
  "output/lines": async ($, v) => {
    const out = [];
    for await (const line of $`printf 'a\nb\n\nc\n'`.lines()) out.push(line);
    return out;
  },
  "output/lines-no-trailing-newline": async ($, v) => {
    const out = [];
    for await (const line of $`printf 'a\nb'`.lines()) out.push(line);
    return out;
  },
  "output/lines-empty": async ($, v) => {
    const out = [];
    for await (const line of $`true`.lines()) out.push(line);
    return out;
  },
  "output/lines-crlf": async ($, v) => {
    const out = [];
    for await (const line of $`printf 'a\r\nb\r\n'`.lines()) out.push(line);
    return out;
  },
  "output/await-fields": async ($, v) => {
    const o = await $`echo hello`.quiet();
    return { keys: Object.keys(o), stdout: o.stdout.toString(), stderr: o.stderr.toString(), exitCode: o.exitCode };
  },
  "output/await-methods": async ($, v) => {
    const o = await $`echo '[1, 2]'`.quiet();
    return { text: o.text(), again: o.text(), json: o.json(), bytes: Array.from(o.bytes()).slice(0, 3) };
  },
  "output/stdout-and-stderr": async ($, v) => {
    const o = await $`sh -c 'echo 1; echo 2 >&2; echo 3'`.quiet();
    return [o.stdout.toString(), o.stderr.toString(), o.exitCode];
  },
  "output/stderr-with-exit-0": async ($, v) => {
    const o = await $`sh -c 'echo warn >&2'`.quiet();
    return [o.exitCode, o.stderr.toString(), o.stdout.toString()];
  },
  "output/template-of-stdout": async ($, v) => {
    const o = await $`echo s`.quiet();
    return [String(o.stdout), `${o.stdout}`, o.stdout.toString()];
  },
  "output/large": async ($, v) => (await $`sh -c 'i=0; while [ $i -lt 2000 ]; do echo 0123456789; i=$((i+1)); done'`.text()).length,
  // The UTF-8 bytes of "h(e acute)llo w(o umlaut)rld (snowman) (two kanji)", read as text.
  "output/unicode": async ($, v) => await $`printf 'h\303\251llo w\303\266rld \342\230\203 \346\227\245\346\234\254\n'`.text(),
  "output/promise-all": async ($, v) => (await Promise.all([$`echo 1`.text(), $`echo 2`.text(), $`echo 3`.text()])).join(""),
  "output/then-chain": async ($, v) => await $`echo chained`.quiet().then((o) => o.stdout.toString().trim().toUpperCase()),
  "output/finally": async ($, v) => {
    let ran = 0;
    await $`true`.quiet().finally(() => {
      ran = 1;
    });
    return ran;
  },
  "output/quiet-then-text": async ($, v) => await $`echo qt`.quiet().text(),
  "output/instanceof": async ($, v) => {
    const p = $`true`.quiet();
    const seen = [p instanceof Promise, p instanceof $.ShellPromise, typeof p.then, typeof p.catch, typeof p.finally];
    await p;
    return seen;
  },

  // ---------------------------------------------------------------- shell syntax both shells share
  "syntax/pipe": async ($, v) => await $`echo hello | tr a-z A-Z`.text(),
  "syntax/and-or": async ($, v) => await $`false || echo recovered`.text(),
  "syntax/and": async ($, v) => await $`true && echo both`.text(),
  "syntax/substitution": async ($, v) => await $`echo $(echo inner)`.text(),
  "syntax/two-lines": async ($, v) => await $`echo a
echo b`.text(),
  "syntax/redirect-to-file": async ($, v) => {
    await $`echo data > r.txt`.quiet();
    return await $`cat r.txt`.text();
  },
  "syntax/append-to-file": async ($, v) => {
    await $`echo one > r.txt`.quiet();
    await $`echo two >> r.txt`.quiet();
    return await $`cat r.txt`.text();
  },
  "syntax/variable-prefix": async ($, v) => await $`FOO=bar sh -c 'printf %s "$FOO"'`.text(),
  "syntax/raw-backslash-in-quotes": async ($, v) => await $`printf '%s' 'a\tb'`.text(),
  "syntax/backslash-space": async ($, v) => await $`printf '%s|' a\ b`.text(),
  "syntax/stdin-is-empty": async ($, v) => await $`cat`.text(),
  "syntax/empty-command": async ($, v) => await $``.text(),
  "syntax/files-stay-between-commands": async ($, v) => {
    await $`mkdir -p d/e`.quiet();
    await $`touch d/e/f.txt`.quiet();
    return await $`ls d/e`.text();
  },

  // ---------------------------------------------------------------- errors
  "error/exit-code": async ($, v) => {
    try {
      await $`sh -c 'echo out; echo err >&2; exit 3'`.quiet();
      return "no error";
    } catch (e) {
      return { name: e.name, message: e.message, exitCode: e.exitCode, stdout: e.stdout.toString(), stderr: e.stderr.toString(), keys: Object.keys(e) };
    }
  },
  "error/uncaught": async ($, v) => await $`sh -c 'echo out; echo err >&2; exit 3'`.quiet(),
  "error/text-throws": async ($, v) => await $`sh -c 'echo out; exit 3'`.text(),
  "error/json-throws": async ($, v) => await $`sh -c 'echo "[1]"; exit 2'`.json(),
  "error/lines-throw": async ($, v) => {
    const out = [];
    for await (const line of $`sh -c 'echo x; exit 2'`.lines()) out.push(line);
    return out;
  },
  "error/false": async ($, v) => await $`false`.quiet(),
  "error/exit-255": async ($, v) => (await $`sh -c 'exit 255'`.nothrow().quiet()).exitCode,
  "error/killed-by-signal": async ($, v) => (await $`sh -c 'kill -9 $$'`.nothrow().quiet()).exitCode,
  "error/is-an-error": async ($, v) => {
    try {
      await $`false`.quiet();
    } catch (e) {
      return [e instanceof Error, e instanceof $.ShellError, String(e), typeof e.text, typeof e.json, e.text()];
    }
  },
  "error/methods": async ($, v) => {
    try {
      await $`sh -c 'echo "[7]"; exit 1'`.quiet();
    } catch (e) {
      return [e.text(), e.json()];
    }
  },
  "error/catch": async ($, v) => await $`sh -c 'exit 9'`.quiet().catch((e) => `caught ${e.exitCode}`),
  "error/nothrow": async ($, v) => {
    const o = await $`sh -c 'echo out; echo err >&2; exit 3'`.nothrow().quiet();
    return { stdout: o.stdout.toString(), stderr: o.stderr.toString(), exitCode: o.exitCode };
  },
  "error/nothrow-text": async ($, v) => await $`sh -c 'echo out; exit 3'`.nothrow().text(),
  "error/nothrow-lines": async ($, v) => {
    const out = [];
    for await (const line of $`sh -c 'echo x; exit 2'`.nothrow().lines()) out.push(line);
    return out;
  },
  "error/throws-false": async ($, v) => (await $`sh -c 'exit 4'`.throws(false).quiet()).exitCode,
  "error/throws-true-after-nothrow": async ($, v) => await $`sh -c 'exit 4'`.nothrow().throws(true).quiet(),
  "error/nothrow-after-throws": async ($, v) => (await $`sh -c 'exit 4'`.throws(true).nothrow().quiet()).exitCode,
  "error/global-nothrow": async ($, v) => {
    $.nothrow();
    const o = await $`sh -c 'exit 5'`.quiet();
    $.throws(true);
    return o.exitCode;
  },
  "error/global-throws-false": async ($, v) => {
    $.throws(false);
    const o = await $`sh -c 'exit 6'`.quiet();
    $.throws(true);
    return o.exitCode;
  },
  "error/global-throws-restored": async ($, v) => {
    $.nothrow();
    $.throws(true);
    return await $`sh -c 'exit 7'`.quiet();
  },
  "error/throws-overrides-global": async ($, v) => {
    $.nothrow();
    try {
      return await $`sh -c 'exit 8'`.throws(true).quiet();
    } finally {
      $.throws(true);
    }
  },
  "error/json-of-invalid-output": async ($, v) => {
    try {
      await $`echo nope`.json();
      return "parsed";
    } catch (e) {
      return [e.name, e instanceof SyntaxError];
    }
  },
  "error/json-message": async ($, v) => await $`echo nope`.json(),
  "error/command-not-found": async ($, v) => {
    const o = await $`no-such-command-xyz`.nothrow().quiet();
    return { exitCode: o.exitCode, stderr: o.stderr.toString() };
  },

  // ---------------------------------------------------------------- how a command starts
  "start/changing-a-running-command": async ($, v) => {
    const p = $`echo x`.quiet();
    p.then(() => {});
    try {
      p.cwd("/tmp");
      return "no error";
    } catch (e) {
      return e.message;
    } finally {
      await p;
    }
  },
  "start/not-awaited-does-not-run": async ($, v) => {
    $`touch unawaited.txt`;
    await new Promise((resolve) => setTimeout(resolve, 300));
    return await $`sh -c 'test -e unawaited.txt && echo ran || echo did-not-run'`.text();
  },
  "start/run-starts-it": async ($, v) => {
    const p = $`touch started.txt`.quiet().run();
    await new Promise((resolve) => setTimeout(resolve, 300));
    const seen = await $`sh -c 'test -e started.txt && echo ran || echo did-not-run'`.text();
    await p;
    return seen;
  },
  "start/plain-call": async ($, v) => {
    try {
      $("echo not a template");
      return "no error";
    } catch (e) {
      return [e.name, e.message];
    }
  },
  "start/quiet-argument": async ($, v) => (await $`echo q`.quiet(true)).stdout.toString(),

  // ---------------------------------------------------------------- what is printed
  "echo/awaited": async ($, v) => (await $`echo printed`).exitCode,
  "echo/awaited-stderr": async ($, v) => (await $`sh -c 'echo to-stderr >&2'`).exitCode,
  "echo/both-streams": async ($, v) => (await $`sh -c 'echo out; echo err >&2'`).exitCode,
  "echo/quiet": async ($, v) => (await $`sh -c 'echo out; echo err >&2'`.quiet()).exitCode,
  "echo/text": async ($, v) => (await $`sh -c 'echo out; echo err >&2'`.text()).length,
  "echo/json": async ($, v) => await $`sh -c 'echo "[1]"; echo err >&2'`.json(),
  "echo/lines": async ($, v) => {
    let count = 0;
    for await (const line of $`sh -c 'echo out; echo err >&2'`.lines()) count += line.length;
    return count;
  },
  "echo/nothrow": async ($, v) => (await $`sh -c 'echo out; echo err >&2; exit 1'`.nothrow()).exitCode,
  "echo/failing": async ($, v) => {
    try {
      await $`sh -c 'echo out; echo err >&2; exit 1'`;
    } catch (e) {
      return e.exitCode;
    }
  },
  "echo/two-commands-in-order": async ($, v) => {
    await $`echo first`;
    await $`echo second`;
    return null;
  },
  "echo/quiet-false": async ($, v) => (await $`echo shown`.quiet(false)).exitCode,
  "echo/then": async ($, v) => await $`echo via-then`.then((o) => o.exitCode),

  // ---------------------------------------------------------------- interpolation
  "interp/spaces": async ($, v) => await $`printf '%s|' ${v.s}`.text(),
  "interp/special-characters": async ($, v) => await $`printf '%s|' ${v.special}`.text(),
  "interp/empty-string": async ($, v) => await $`printf '%s|' a ${""} b`.text(),
  "interp/numbers-and-booleans": async ($, v) => await $`printf '%s|' ${42} ${1.5} ${-5} ${0} ${true} ${false}`.text(),
  "interp/null-undefined-nan": async ($, v) => await $`printf '%s|' ${null} ${undefined} ${NaN}`.text(),
  "interp/bigint": async ($, v) => await $`printf '%s|' ${10n}`.text(),
  "interp/newline": async ($, v) => await $`printf '%s|' ${"l1\nl2"}`.text(),
  "interp/tab-and-cr": async ($, v) => await $`printf '%s|' ${"a\tb"} ${"c\rd"}`.text(),
  "interp/glob-characters": async ($, v) => await $`printf '%s|' ${"*"} ${"file?.txt"} ${"[abc]"} ${"{a,b}"}`.text(),
  "interp/leading-dash": async ($, v) => await $`printf '%s|' x ${"-n"} ${"--flag=1"}`.text(),
  "interp/tilde": async ($, v) => await $`printf '%s|' ${"~/x"} ${"~"}`.text(),
  "interp/equals": async ($, v) => await $`printf '%s|' ${"A=b c"}`.text(),
  "interp/hash": async ($, v) => await $`printf '%s|' ${"#not a comment"}`.text(),
  "interp/bang": async ($, v) => await $`printf '%s|' ${"hello!"} ${"!x"}`.text(),
  "interp/injection-semicolon": async ($, v) => await $`printf '%s|' ${"a; echo INJECTED"}`.text(),
  "interp/injection-substitution": async ($, v) => await $`printf '%s|' ${"$(echo INJECTED)"}`.text(),
  "interp/injection-backticks": async ($, v) => await $`printf '%s|' ${"`echo INJECTED`"}`.text(),
  "interp/injection-pipe": async ($, v) => await $`printf '%s|' ${"a | cat"} ${"a && b"} ${"a || b"}`.text(),
  "interp/injection-redirect": async ($, v) => {
    const out = await $`printf '%s|' ${"> injected.txt"} ${"< x"}`.text();
    const made = await $`sh -c 'test -e injected.txt && echo made || echo not-made'`.text();
    return [out, made];
  },
  "interp/injection-variable": async ($, v) => await $`FOO=secret sh -c 'printf "%s|" "$@"' sh ${"$FOO"} ${"${FOO}"}`.text(),
  "interp/quotes": async ($, v) => await $`printf '%s|' ${"'"} ${'"'} ${"'\"'"} ${'a"b\'c'}`.text(),
  "interp/backslashes": async ($, v) => await $`printf '%s|' ${"trail\\"} ${"\\"} ${"a\\nb"}`.text(),
  "interp/unicode": async ($, v) => await $`printf '%s|' ${"h\xE9llo w\xF6rld \u2603"} ${"\u65E5\u672C\u8A9E"} ${"\uD83D\uDE00"}`.text(),
  "interp/long": async ($, v) => (await $`printf '%s' ${"x".repeat(50000)}`.text()).length,
  "interp/adjacent-text": async ($, v) => await $`printf '%s|' pre-${v.s}-post`.text(),
  "interp/two-adjacent": async ($, v) => await $`printf '%s|' ${"a b"}${"c d"}`.text(),
  "interp/empty-adjacent": async ($, v) => await $`printf '%s|' pre${""}post`.text(),
  "interp/in-double-quotes": async ($, v) => await $`printf '%s|' "in ${v.s} dq"`.text(),
  "interp/in-single-quotes": async ($, v) => await $`printf '%s|' 'in ${v.s} sq'`.text(),
  "interp/special-in-double-quotes": async ($, v) => await $`printf '%s|' "x ${v.special} y"`.text(),
  "interp/dollar-in-double-quotes": async ($, v) => await $`printf '%s|' "${"$HOME"}" "${"`id`"}"`.text(),
  "interp/quote-in-double-quotes": async ($, v) => await $`printf '%s|' "${'say "hi"'}"`.text(),
  "interp/quote-in-single-quotes": async ($, v) => await $`printf '%s|' '${"it's"}'`.text(),
  "interp/in-substitution": async ($, v) => await $`echo $(printf '%s|' ${"a b"})`.text(),
  "interp/in-quoted-substitution": async ($, v) => await $`echo "$(printf '%s|' ${"a b"})"`.text(),
  "interp/redirect-target": async ($, v) => {
    await $`echo to-file > ${"out file.txt"}`.quiet();
    return await $`cat ${"out file.txt"}`.text();
  },
  "interp/variable-assignment": async ($, v) => await $`X=${"a b"} sh -c 'printf "%s|" "$X"'`.text(),
  "interp/command-name": async ($, v) => await $`${"printf"} '%s|' ok`.text(),
  "interp/array": async ($, v) => await $`printf '%s|' ${["x y", "z", 3]}`.text(),
  "interp/array-nested": async ($, v) => await $`printf '%s|' ${["a", ["b", ["c d"]]]}`.text(),
  "interp/array-empty": async ($, v) => await $`printf '%s|' a ${[]} b`.text(),
  "interp/array-single": async ($, v) => await $`printf '%s|' ${["only one"]}`.text(),
  "interp/array-empty-string": async ($, v) => await $`printf '%s|' ${["", "x"]}`.text(),
  "interp/array-of-values": async ($, v) => await $`printf '%s|' ${["a", null, undefined, 1, true]}`.text(),
  "interp/array-adjacent": async ($, v) => await $`printf '%s|' pre${["a", "b"]}post`.text(),
  "interp/array-empty-adjacent": async ($, v) => await $`printf '%s|' pre${[]}post`.text(),
  "interp/array-in-double-quotes": async ($, v) => await $`printf '%s|' "${["a b", "c"]}"`.text(),
  "interp/array-in-single-quotes": async ($, v) => await $`printf '%s|' '${["a b", "c"]}'`.text(),
  "interp/raw": async ($, v) => await $`printf '%s|' ${{ raw: "x y z" }}`.text(),
  "interp/raw-with-syntax": async ($, v) => await $`printf '%s|' ${{ raw: "a && printf '%s|' b" }}`.text(),
  "interp/raw-number": async ($, v) => await $`printf '%s|' ${{ raw: 5 }}`.text(),
  "interp/raw-in-array": async ($, v) => await $`printf '%s|' ${["a", { raw: "b c" }]}`.text(),
  "interp/raw-of-escape": async ($, v) => await $`printf '%s|' ${{ raw: $.escape("a b $HOME") }}`.text(),
  "interp/object-with-tostring": async ($, v) =>
    await $`printf '%s|' ${{
      toString() {
        return "custom text";
      },
    }}`.text(),
  "interp/function": async ($, v) => await $`printf '%s|' ${() => 1}`.text(),
  "interp/plain-object": async ($, v) => {
    try {
      $`printf '%s|' ${{ a: 1 }}`;
      return "no error";
    } catch (e) {
      return [e.name, e.message];
    }
  },
  "interp/plain-object-in-array": async ($, v) => {
    try {
      $`printf '%s|' ${[{ a: 1 }]}`;
      return "no error";
    } catch (e) {
      return [e.name, e.message];
    }
  },
  "interp/output-object": async ($, v) => {
    const o = await $`echo from-output`.quiet();
    try {
      $`printf '%s|' ${o}`;
      return "no error";
    } catch (e) {
      return [e.name, e.message];
    }
  },
  "interp/symbol": async ($, v) => {
    try {
      $`printf '%s|' ${Symbol("s")}`;
      return "no error";
    } catch (e) {
      return [e.name, e.message];
    }
  },
  "interp/date": async ($, v) => await $`printf '%s|' ${new Date(0)}`.text(),
  // A value right after `$` or `~`, or inside braces, stays itself: no parameter, home folder,
  // brace alternative or sequence comes of it.
  "interp/after-a-dollar": async ($, v) => [await $`printf '%s|' $${"HOME"} "$${"HOME"}"`.text(), await $`echo Total: $${42}`.text()],
  "interp/after-a-tilde": async ($, v) => await $`printf '%s|' ~${"root"}`.text(),
  "interp/inside-braces": async ($, v) => [await $`printf '%s|' {a,${"b,c"}}`.text(), await $`printf '<%s>' {${"1..3"}}`.text()],
  "interp/dots-and-commas": async ($, v) => await $`printf '%s|' ${"../x"} ${"a..b"} ${"a,b"}`.text(),
  // A value in a comment stays in the comment, line breaks and all.
  "interp/in-a-comment": async ($, v) => await $`printf '%s|' a # ${"x\nprintf '%s|' INJECTED"}`.text(),
  // Half of a character (a lone surrogate) cannot be written to the shell.
  "interp/lone-surrogate": async ($, v) => await $`printf '%s|' ${"a\uD83D"}`.text(),

  // ---------------------------------------------------------------- cwd and env
  "cwd/relative": async ($, v) => {
    await $`mkdir -p sub/dir`.quiet();
    return await $`sh -c 'basename "$PWD"'`.cwd("sub/dir").text();
  },
  "cwd/with-a-space": async ($, v) => {
    await $`mkdir -p ${"my folder"}`.quiet();
    return await $`sh -c 'basename "$PWD"'`.cwd("my folder").text();
  },
  "cwd/last-wins": async ($, v) => {
    await $`mkdir -p one two`.quiet();
    return await $`sh -c 'basename "$PWD"'`.cwd("one").cwd("two").text();
  },
  "cwd/files-there": async ($, v) => {
    await $`mkdir -p sub`.quiet();
    await $`touch made-here.txt`.cwd("sub").quiet();
    return await $`ls sub`.text();
  },
  "cwd/global": async ($, v) => {
    await $`mkdir -p sub`.quiet();
    $.cwd("sub");
    const inside = await $`sh -c 'basename "$PWD"'`.text();
    $.cwd(undefined);
    const outside = await $`sh -c 'test -d sub && echo back'`.text();
    return [inside, outside];
  },
  "cwd/missing": async ($, v) => await $`echo unreachable`.cwd("no-such-folder").text(),
  // Nothing of a command runs when its folder is missing, whatever follows a `;`.
  "cwd/missing-then-more": async ($, v) => {
    await $`touch keep.txt`.quiet();
    try {
      await $`echo start; rm -f keep.txt; echo after`.cwd("no-such-folder").quiet();
    } catch (e) {
      // Bun and bash fail differently (known-differences.json): what counts is that keep.txt stays.
    }
    return await $`ls`.text();
  },
  "cwd/named-like-an-option": async ($, v) => await $`pwd`.cwd("-P").text(),
  "cwd/empty-command": async ($, v) => await $``.cwd(".").text(),
  "env/variable": async ($, v) => await $`/bin/sh -c 'printf %s "$FOO"'`.env({ FOO: "bar baz" }).text(),
  "env/number-and-undefined": async ($, v) => await $`/bin/sh -c 'printf "[%s][%s]" "$A" "$B"'`.env({ A: 5, B: undefined }).text(),
  "env/last-wins": async ($, v) => await $`/bin/sh -c 'printf "[%s][%s]" "$A" "$B"'`.env({ A: "1" }).env({ B: "2" }).text(),
  "env/expanded-by-the-shell": async ($, v) => await $`/bin/echo $FOO`.env({ FOO: "from-env" }).text(),
  "env/global": async ($, v) => {
    $.env({ FOO: "global" });
    const set = await $`/bin/sh -c 'printf %s "$FOO"'`.text();
    $.env(undefined);
    return set;
  },
  "env/replaces-the-environment": async ($, v) => await $`/bin/sh -c 'test -n "$TERM" && printf set || printf unset'`.env({ FOO: "x" }).text(),
  // Half of a character (a lone surrogate) in a value becomes U+FFFD.
  "env/lone-surrogate": async ($, v) => await $`/bin/sh -c 'printf "[%s]" "$X"'`.env({ X: "a\uD83D" }).text(),
  // HOME, TMPDIR and PWD are the sandbox's: a value for them is left out.
  "env/home-is-fixed": async ($, v) =>
    await $`/bin/sh -c 'test "$HOME" = /elsewhere && printf changed || printf kept'`.env({ HOME: "/elsewhere" }).text(),

  // ---------------------------------------------------------------- $.escape
  "escape/documented": async ($, v) => $.escape('$(foo) `bar` "baz"'),
  "escape/plain": async ($, v) => [$.escape("plain"), $.escape("path/to/file.txt"), $.escape("a-b_c.d"), $.escape("\xE9"), $.escape("\u65E5\u672C")],
  "escape/quoted": async ($, v) => [$.escape("a b"), $.escape("it's"), $.escape(""), $.escape("a\nb"), $.escape("*?[x]"), $.escape("~"), $.escape("a;b|c&d"), $.escape("x>y<z"), $.escape("#c"), $.escape("{a,b}"), $.escape("a=b"), $.escape("a,b"), $.escape("(a)")],
  "escape/escaped": async ($, v) => [$.escape('a"b'), $.escape("a$b"), $.escape("a\\b"), $.escape("a`b"), $.escape("\\"), $.escape("a'b\"c")],
  "escape/digits": async ($, v) => [$.escape("abc1"), $.escape("42"), $.escape("v1.2.3")],
  "escape/each-ascii-character": async ($, v) => {
    const out = {};
    for (let code = 32; code < 127; code++) {
      const c = String.fromCharCode(code);
      out[c] = $.escape(`a${c}b`);
    }
    return out;
  },
  "escape/round-trip": async ($, v) => {
    const values = ["a b", 'say "hi"', "$HOME", "`x`", "back\\slash", "it's", "semi;colon", "new\nline", "*", ""];
    const out = [];
    for (const value of values) out.push((await $`printf '%s' ${{ raw: $.escape(value) }}`.text()) === value);
    return out;
  },
  "escape/non-string": async ($, v) => [$.escape(42), $.escape(true)],
  "escape/backspace": async ($, v) => $.escape("a\bb"),

  // ---------------------------------------------------------------- where Bun's values are Buffers
  "buffer/typeof-stdout": async ($, v) => typeof (await $`echo x`.quiet()).stdout,
  "buffer/json-of-output": async ($, v) => JSON.stringify(await $`echo x`.quiet()),
  // One character in two bytes (e acute).
  "buffer/length-of-non-ascii": async ($, v) => (await $`printf '\303\251'`.quiet()).stdout.length,
  "buffer/text-with-encoding": async ($, v) => (await $`echo hi`.quiet()).text("base64"),
  "buffer/bytes-that-are-not-text": async ($, v) => Array.from((await $`printf '\377\376ok'`.quiet()).bytes()),

  // ---------------------------------------------------------------- what the sandbox does not have
  "missing/blob": async ($, v) => typeof $`true`.quiet().blob,
  "missing/braces": async ($, v) => typeof $.braces,
};
