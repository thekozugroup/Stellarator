// Runs one case of corpus.mjs in real Bun and writes what it returned or threw, as JSON, to the
// file named by CASE_RESULT. What the case's commands print goes to this process's stdout and
// stderr, which generate.mjs captures: that is what Bun echoes for a command that is not quiet.
//
//   bun case.mjs <case id>
import { $ } from "bun";
import { writeFileSync } from "node:fs";
import { cases, values } from "./corpus.mjs";

const run = cases[process.argv[2]];
if (!run) {
  console.error(`no case named ${process.argv[2]}`);
  process.exit(2);
}
let outcome;
try {
  outcome = { value: await run($, values) };
} catch (e) {
  // What a script can read of an error; `toString()` is on Bun's Buffers and on strings alike.
  outcome = {
    error: {
      name: e?.name,
      message: e?.message,
      exitCode: e?.exitCode,
      stdout: e?.stdout?.toString(),
      stderr: e?.stderr?.toString(),
    },
  };
}
writeFileSync(process.env.CASE_RESULT, JSON.stringify(outcome));
