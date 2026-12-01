// Writes fixtures.json: what Bun Shell's `$` returns, throws and prints for every case of
// corpus.mjs. Run it with the Bun this folder pins (package.json):
//
//   npm ci
//   ./node_modules/.bin/bun generate.mjs            # all cases
//   ./node_modules/.bin/bun generate.mjs --check    # compare with fixtures.json, write nothing
//
// Each case runs in a Bun process of its own (case.mjs), in an empty folder, with the short
// environment a command has in Stellarator's sandbox (PATH, LANG, TZ, TERM, and a HOME beside the
// folder), so that nothing of the machine that writes the fixtures gets into them.
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { cases, values } from "./corpus.mjs";

const here = dirname(fileURLToPath(import.meta.url));
// Bun runs, and `toString()` gives, a case as transpiled: a character that is not ASCII becomes an
// escape, which in a template's text is part of the command (corpus.mjs says more).
const corpus = readFileSync(join(here, "corpus.mjs"), "utf8");
const line = corpus.split("\n").findIndex((l) => /[^\x00-\x7F]/.test(l));
if (line !== -1) {
  console.error(`corpus.mjs line ${line + 1} has a character that is not ASCII. Write it as an escape.`);
  process.exit(1);
}
const check = process.argv.includes("--check");
const only = process.argv.find((a) => a.startsWith("--only="))?.slice(7);
const out = [];
for (const [id, run] of Object.entries(cases)) {
  if (only && !id.includes(only)) continue;
  const root = mkdtempSync(join(tmpdir(), "bun-case-"));
  const cwd = join(root, "workspace");
  const home = join(root, "home");
  mkdirSync(cwd);
  mkdirSync(home);
  const result = join(root, "result.json");
  const child = Bun.spawnSync([process.execPath, join(here, "case.mjs"), id], {
    cwd,
    env: {
      PATH: "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin",
      HOME: home,
      LANG: "C.UTF-8",
      TZ: "UTC",
      TERM: "dumb",
      CASE_RESULT: result,
    },
    stdout: "pipe",
    stderr: "pipe",
  });
  let outcome;
  try {
    outcome = JSON.parse(readFileSync(result, "utf8"));
  } catch (e) {
    outcome = { crashed: `the case wrote no result (exit ${child.exitCode}): ${child.stderr.toString().slice(0, 300)}` };
  }
  out.push({ id, code: run.toString(), bun: { ...outcome, stdout: child.stdout.toString(), stderr: child.stderr.toString() } });
  rmSync(root, { recursive: true, force: true });
}
const fixtures = {
  source: { bun: Bun.version, note: "written by generate.mjs; do not edit by hand" },
  values,
  cases: out,
};
const text = JSON.stringify(fixtures, null, 1) + "\n";
const path = join(here, "fixtures.json");
if (check) {
  const same = readFileSync(path, "utf8") === text;
  console.log(same ? `fixtures.json matches Bun ${Bun.version} (${out.length} cases)` : "fixtures.json differs from what this Bun returns");
  process.exit(same ? 0 : 1);
}
if (!only) writeFileSync(path, text);
else console.log(text);
console.log(`${out.length} cases with Bun ${Bun.version}`);
