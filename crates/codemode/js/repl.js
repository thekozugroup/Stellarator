// The `repl` format: what a script has, set up once in a sample's QuickJS context and kept for
// every script of that sample. This file is Stellarator's. It is the last part of the prelude
// function, after cloudflare-runtime.js (for `unwrapMcpResult`, so that an MCP tool's result reaches
// a script as it reaches code in Cloudflare's formats), v8-json.js and workers-globals.js (the
// globals the formats share: URL, TextEncoder, atob, structuredClone, crypto, V8's wording of the
// engine's errors; with `host.config.repl` it leaves out what only a Worker has).
//
// A script gets:
// - `console`: log, info and debug write to the script's stdout, warn and error to its stderr;
// - timers (setTimeout, setInterval, setImmediate and their clear functions);
// - `$`, a shell template after the documented API of Bun Shell's `$` (bun.sh/docs/runtime/shell),
//   written from that documentation and from what Bun 1.4.5 returns (tests/bun); no code of Bun
//   is used. The command itself runs with bash, on Stellarator's side;
// - `read`, `write` and `edit`, the file helpers;
// - `tools`, one async method per MCP tool.
// Each exists only when the run turned it on.
//
// `host` is Stellarator's: call(id, kind, name, payloadJson), timer(id, ms), clearTimer(id),
// url(...), random(n), now(), and `config`: {repl: true, shell, read, write, edit, methods: [name]}.
// The object returned at the end is kept by Stellarator, outside a script's reach.

const stringify = JSON.stringify;
const parseJson = JSON.parse;
const NativePromise = Promise;
const promiseThen = Promise.prototype.then;
const isArray = Array.isArray;
const ownKeys = Object.keys;
const getPrototypeOf = Object.getPrototypeOf;
const objectPrototype = Object.prototype;
const hasOwn = (object, key) => objectPrototype.hasOwnProperty.call(object, key);
const config = host.config;

// ------------------------------------------------------------------ stdout and stderr
// What a script wrote. Each stream keeps its first and its last KEEP characters; a script that
// writes more loses the middle, and the text says how much.
const KEEP = 500000;
const omittedLine = (count, unit) => `\n[... ${count} ${unit} omitted ...]\n`;
class Stream {
  constructor() {
    this.clear();
  }
  clear() {
    this.head = "";
    this.tail = "";
    this.omitted = 0;
  }
  write(text) {
    if (text === "") return;
    if (this.tail === "" && this.omitted === 0 && this.head.length + text.length <= KEEP) {
      this.head += text;
      return;
    }
    if (this.head.length < KEEP) {
      const room = KEEP - this.head.length;
      this.head += text.slice(0, room);
      text = text.slice(room);
    }
    this.tail += text;
    if (this.tail.length > KEEP * 2) {
      this.omitted += this.tail.length - KEEP;
      this.tail = this.tail.slice(-KEEP);
    }
  }
  text() {
    if (this.tail === "") return this.head;
    let tail = this.tail;
    let omitted = this.omitted;
    if (tail.length > KEEP) {
      omitted += tail.length - KEEP;
      tail = tail.slice(-KEEP);
    }
    return omitted > 0 ? this.head + omittedLine(omitted, "characters") + tail : this.head + tail;
  }
}
const stdout = new Stream();
const stderr = new Stream();

// ------------------------------------------------------------------ console
const messageOf = (error) => {
  try {
    return error instanceof Error ? String(error.message) : String(error);
  } catch (failure) {
    return "(an error without a message)";
  }
};
/** An Error as JSON: its name and message, then its own properties. */
const errorFields = (error) => {
  const fields = { name: String(error.name), message: String(error.message) };
  for (const key of ownKeys(error)) if (!(key in fields)) fields[key] = error[key];
  return fields;
};
/** JSON.stringify for output: an Error keeps its name and message, a BigInt is written in digits. */
const jsonReplacer = function (key, value) {
  if (typeof value === "bigint") return value.toString();
  if (value instanceof Error) return errorFields(value);
  return value;
};
/** One console argument as text: a string as it is, an object as JSON. */
const show = (value) => {
  switch (typeof value) {
    case "string":
      return value;
    case "undefined":
      return "undefined";
    case "bigint":
      return `${value}n`;
    case "symbol":
      return value.toString();
    case "function":
      return value.name ? `[Function: ${value.name}]` : "[Function (anonymous)]";
    case "object": {
      if (value === null) return "null";
      if (value instanceof Error) {
        const name = String(value.name);
        const message = messageOf(value);
        return message ? `${name}: ${message}` : name;
      }
      try {
        const json = stringify(value, jsonReplacer);
        if (typeof json === "string") return json;
      } catch (failure) {
        // A value that contains itself: its string form, below.
      }
      try {
        return String(value);
      } catch (failure) {
        return "[object]";
      }
    }
    default:
      return String(value);
  }
};
{
  const line = (args) => {
    let text = "";
    for (let i = 0; i < args.length; i++) text += (i ? " " : "") + show(args[i]);
    return text + "\n";
  };
  const toStdout = (...args) => stdout.write(line(args));
  const toStderr = (...args) => stderr.write(line(args));
  const console = G.console;
  define(console, "log", function log(...args) { toStdout(...args); });
  define(console, "info", function info(...args) { toStdout(...args); });
  define(console, "debug", function debug(...args) { toStdout(...args); });
  define(console, "warn", function warn(...args) { toStderr(...args); });
  define(console, "error", function error(...args) { toStderr(...args); });
}

// ------------------------------------------------------------------ timers
const timers = new Map();
let nextTimer = 1;
const immediates = new WeakMap();
class Immediate {}
{
  const delayOf = (ms) => {
    const n = Number(ms);
    return Number.isFinite(n) && n > 0 ? n : 0;
  };
  const schedule = (name, repeat) =>
    ({
      [name]: function (fn, ms, ...args) {
        if (typeof fn !== "function") throw new TypeError(`${name}: the first argument must be a function`);
        const immediate = name === "setImmediate";
        const id = nextTimer++;
        const delay = immediate ? 0 : delayOf(ms);
        timers.set(id, { fn, args: immediate ? [ms, ...args].slice(0, arguments.length - 1) : args, repeat, delay });
        host.timer(id, delay);
        if (!immediate) return id;
        const handle = new Immediate();
        immediates.set(handle, id);
        return handle;
      },
    })[name];
  const clear = (name) =>
    ({
      [name]: function (handle) {
        const id = typeof handle === "object" && handle !== null ? immediates.get(handle) : Number(handle);
        if (timers.delete(id)) host.clearTimer(id);
      },
    })[name];
  define(G, "setTimeout", schedule("setTimeout", false));
  define(G, "setInterval", schedule("setInterval", true));
  define(G, "setImmediate", schedule("setImmediate", false));
  define(G, "clearTimeout", clear("clearTimeout"));
  define(G, "clearInterval", clear("clearInterval"));
  define(G, "clearImmediate", clear("clearImmediate"));
  if (typeof G.queueMicrotask !== "function") {
    define(G, "queueMicrotask", function queueMicrotask(fn) {
      promiseThen.call(NativePromise.resolve(), fn);
    });
  }
}

// ------------------------------------------------------------------ calls to Stellarator
const pending = new Map();
let nextCall = 1;
/** Ask Stellarator for one call; resolves with its reply, parsed. Never rejects. */
const ask = (kind, name, payload) =>
  new NativePromise((resolve) => {
    const id = nextCall++;
    pending.set(id, resolve);
    host.call(id, kind, name, payload);
  });
/** The tools a script used, in the order of their first use. */
let used = [];
const use = (name) => {
  if (!used.includes(name)) used.push(name);
};
/** A helper or `$` as a global a script cannot replace by accident: assigning to it throws. */
const provide = (name, value) => {
  Object.defineProperty(G, name, {
    get: () => value,
    set() {
      throw new TypeError(`${name} is the REPL's own and cannot be assigned`);
    },
    enumerable: false,
    configurable: false,
  });
};

// ------------------------------------------------------------------ tools
if (config.methods.length > 0) {
  const methods = {};
  for (const name of config.methods) {
    methods[name] = {
      [name]: async function (args) {
        use(name);
        const reply = await ask("tool", name, stringify(args) ?? "null");
        if (reply.error !== undefined) throw new Error(reply.error);
        return unwrapMcpResult(reply.raw);
      },
    }[name];
  }
  Object.freeze(methods);
  // A name that is no tool answers as the other formats' namespaces do.
  const tools = new Proxy(methods, {
    get(target, key, receiver) {
      if (typeof key !== "string" || key in target || key === "then" || key === "toJSON") return Reflect.get(target, key, receiver);
      return async () => {
        throw new Error(`Tool "${key}" not found`);
      };
    },
  });
  provide("tools", tools);
}

// ------------------------------------------------------------------ file helpers
{
  const text = (helper, name, value) => {
    if (typeof value !== "string") throw new TypeError(`${helper}: ${name} must be a string`);
    return value;
  };
  const call = async (helper, used, payload) => {
    use(used);
    const reply = await ask("file", helper, stringify(payload));
    if (reply.error !== undefined) throw new Error(reply.error);
    return reply.text;
  };
  if (config.read) {
    provide("read", async function read(path) {
      return call("read", "Read", { path: text("read(path)", "path", path) });
    });
  }
  if (config.write) {
    provide("write", async function write(path, contents) {
      await call("write", "Write", { path: text("write(path, text)", "path", path), text: text("write(path, text)", "text", contents) });
    });
  }
  if (config.edit) {
    provide("edit", async function edit(path, oldText, newText) {
      const helper = "edit(path, oldText, newText)";
      await call("edit", "Edit", { path: text(helper, "path", path), old_text: text(helper, "oldText", oldText), new_text: text(helper, "newText", newText) });
    });
  }
}

// ------------------------------------------------------------------ $
// What a command's promise needs to mark its output as captured (see settle, below), and what
// the REPL knows of a failed command's error: {command, echoed}.
let captureOutput = () => {};
let failedCommand = () => undefined;
if (config.shell) {
  /** A value as bash reads one word: as it is when it has no special character, else in double quotes. */
  const RESERVED = ["if", "then", "else", "elif", "fi", "case", "esac", "for", "select", "while", "until", "do", "done", "in", "function", "time", "coproc"];
  const inDoubleQuotes = (text) => text.replace(/[\\"$`]/g, "\\$&");
  const word = (text) => (/^[A-Za-z0-9_@%+:,.\/-]+$/.test(text) && !RESERVED.includes(text) ? text : `"${inDoubleQuotes(text)}"`);
  const inSingleQuotes = (text) => text.replace(/'/g, "'\\''");
  const singleQuoted = (text) => `'${inSingleQuotes(text)}'`;
  /**
   * `$.escape`, as Bun 1.4.5 writes it: text with none of the characters Bun quotes for stays as
   * it is; anything else goes in double quotes with `\`, `"`, `$` and `` ` `` escaped.
   */
  const escape = (text) => {
    text = String(text);
    return text !== "" && !/[\t\n\r #&'()*,0-9;<=>?\[\]{|}~\\"$`]/.test(text) ? text : `"${inDoubleQuotes(text)}"`;
  };

  /** The words of one interpolated value: [{text, raw}] (an array gives one per element). */
  const wordsOf = (value, into) => {
    if (isArray(value)) {
      for (const item of value) wordsOf(item, into);
      return into;
    }
    if (typeof value === "object" && value !== null) {
      if (hasOwn(value, "raw")) {
        into.push({ text: String(value.raw), raw: true });
        return into;
      }
      const text = String(value);
      if (text.startsWith("[object ")) throw new Error(`Invalid JS object used in shell: ${text}, you might need to call \`.toString()\` on it`);
      into.push({ text, raw: false });
      return into;
    }
    // As Bun: a symbol has no text form here (String(symbol) would give one).
    if (typeof value === "symbol") throw new TypeError("Cannot convert a symbol to a string");
    into.push({ text: String(value), raw: false });
    return into;
  };

  /**
   * The command bash gets for a template: the text between the values as written, each value
   * quoted for where it stands (outside quotes, in "..." or in '...'), so that it is one argument
   * whatever it holds. The scanner follows bash's quoting far enough to know where a value stands:
   * quotes, backslashes, `$(...)`, backticks and comments.
   */
  const build = (strings, values) => {
    const stack = [{ mode: "n", depth: 0 }];
    let wordStart = true;
    const scan = (text) => {
      for (let i = 0; i < text.length; i++) {
        const c = text[i];
        const top = stack[stack.length - 1];
        if (top.mode === "s") {
          if (c === "'") stack.pop();
        } else if (top.mode === "a") {
          if (c === "\\") i++;
          else if (c === "'") stack.pop();
        } else if (top.mode === "d") {
          if (c === "\\") i++;
          else if (c === '"') stack.pop();
          else if (c === "$" && text[i + 1] === "(") {
            stack.push({ mode: "n", depth: 1 });
            i++;
          } else if (c === "`") stack.push({ mode: "b", depth: 0 });
        } else {
          if (c === "\\") i++;
          else if (c === "'") stack.push({ mode: "s", depth: 0 });
          else if (c === '"') stack.push({ mode: "d", depth: 0 });
          else if (c === "$" && text[i + 1] === "'") {
            stack.push({ mode: "a", depth: 0 });
            i++;
          } else if (c === "$" && text[i + 1] === "(") {
            stack.push({ mode: "n", depth: 1 });
            i++;
          } else if (c === "(" && top.depth > 0) top.depth++;
          else if (c === ")" && top.depth > 0) {
            if (--top.depth === 0) stack.pop();
          } else if (c === "`") {
            if (top.mode === "b") stack.pop();
            else stack.push({ mode: "b", depth: 0 });
          } else if (c === "#" && wordStart) {
            const end = text.indexOf("\n", i);
            i = end < 0 ? text.length : end;
          }
          wordStart = c === " " || c === "\t" || c === "\n" || c === ";" || c === "&" || c === "|" || c === "(";
          continue;
        }
        wordStart = false;
      }
    };
    let command = "";
    for (let i = 0; i < strings.length; i++) {
      command += strings[i];
      scan(strings[i]);
      if (i >= values.length) break;
      const mode = stack[stack.length - 1].mode;
      const words = wordsOf(values[i], []);
      const quote = mode === "d" ? inDoubleQuotes : mode === "s" ? inSingleQuotes : mode === "a" ? (text) => text.replace(/[\\']/g, "\\$&") : word;
      command += words.map((w) => (w.raw ? w.text : quote(w.text))).join(" ");
      if (words.length > 0) wordStart = false;
    }
    return command;
  };

  class ShellOutput {
    constructor(stdoutText, stderrText, exitCode) {
      this.stdout = stdoutText;
      this.stderr = stderrText;
      this.exitCode = exitCode;
    }
    text() {
      return this.stdout;
    }
    json() {
      return parseJson(this.stdout);
    }
    bytes() {
      return new TextEncoder().encode(this.stdout);
    }
    arrayBuffer() {
      return this.bytes().buffer;
    }
  }
  /** A failed command's error: its command line, and whether its output reached the script's stdout and stderr. */
  const failures = new WeakMap();
  class ShellError extends Error {
    constructor(output) {
      super(output ? `Failed with exit code ${output.exitCode}` : "");
      if (output) {
        this.exitCode = output.exitCode;
        this.stdout = output.stdout;
        this.stderr = output.stderr;
        this.name = "ShellError";
      }
    }
    text() {
      return this.stdout;
    }
    json() {
      return parseJson(this.stdout);
    }
    bytes() {
      return new TextEncoder().encode(this.stdout);
    }
    arrayBuffer() {
      return this.bytes().buffer;
    }
  }
  failedCommand = (error) => (error instanceof ShellError ? failures.get(error) : undefined);

  const defaults = { throws: true, cwd: undefined, env: undefined };
  const envOf = (vars) => {
    if (vars === undefined || vars === null) return undefined;
    if (typeof vars !== "object") throw new TypeError("env: pass an object of variables, such as { NAME: \"value\" }");
    const out = {};
    for (const key of ownKeys(vars)) if (vars[key] !== undefined && vars[key] !== null) out[key] = String(vars[key]);
    return out;
  };
  const cwdOf = (dir) => (dir === undefined || dir === null ? undefined : String(dir));
  const states = new WeakMap();
  class ShellPromise extends NativePromise {
    constructor(command) {
      let resolve;
      let reject;
      super((res, rej) => {
        resolve = res;
        reject = rej;
      });
      states.set(this, { command, started: false, quiet: false, throws: defaults.throws, cwd: defaults.cwd, env: defaults.env, resolve, reject });
    }
    // then() and the methods built on it make plain promises.
    static get [Symbol.species]() {
      return NativePromise;
    }
    cwd(dir) {
      setting(this).cwd = cwdOf(dir);
      return this;
    }
    env(vars) {
      setting(this).env = envOf(vars);
      return this;
    }
    quiet(on = true) {
      setting(this).quiet = Boolean(on);
      return this;
    }
    nothrow() {
      setting(this).throws = false;
      return this;
    }
    throws(on = true) {
      setting(this).throws = Boolean(on);
      return this;
    }
    run() {
      start(this);
      return this;
    }
    then(onFulfilled, onRejected) {
      start(this);
      return super.then(onFulfilled, onRejected);
    }
    text() {
      return captured(this).then((output) => output.stdout);
    }
    json() {
      return captured(this).then((output) => parseJson(output.stdout));
    }
    bytes() {
      return captured(this).then((output) => output.bytes());
    }
    arrayBuffer() {
      return captured(this).then((output) => output.arrayBuffer());
    }
    async *lines() {
      const output = await captured(this);
      for (const line of output.stdout.split("\n")) yield line;
    }
  }
  /** The state of a command that has not started, for a method that changes how it runs. */
  const setting = (promise) => {
    const state = states.get(promise);
    if (state.started) throw new Error("Shell is already running");
    return state;
  };
  /** The command with its output kept out of the script's stdout and stderr. */
  const captured = (promise) => {
    const state = states.get(promise);
    if (!state.started) state.quiet = true;
    return promise;
  };
  captureOutput = (value) => {
    if (value instanceof ShellPromise) captured(value);
  };
  const start = (promise) => {
    const state = states.get(promise);
    if (state.started) return;
    state.started = true;
    use("Bash");
    // Claude Code's page shows a command in a folder as `cd 'app' && git push`.
    const command = state.cwd === undefined ? state.command : `cd ${singleQuoted(state.cwd)} && ${state.command}`;
    promiseThen.call(ask("shell", "$", stringify({ command, env: state.env ?? null })), (reply) => {
      if (reply.error !== undefined) {
        state.reject(new Error(reply.error));
        return;
      }
      const output = new ShellOutput(reply.stdout, reply.stderr, reply.exitCode);
      if (!state.quiet) {
        stdout.write(output.stdout);
        stderr.write(output.stderr);
      }
      if (state.throws && output.exitCode !== 0) {
        const error = new ShellError(output);
        failures.set(error, { command, echoed: !state.quiet });
        state.reject(error);
      } else {
        state.resolve(output);
      }
    });
  };

  const $ = function $(strings, ...values) {
    if (!isArray(strings) || !isArray(strings.raw)) throw new Error("Please use '$' as a tagged template function: $`cmd arg1 arg2`");
    return new ShellPromise(build(strings.raw, values));
  };
  define($, "escape", function escapeText(text) {
    return escape(text);
  });
  define($, "nothrow", function nothrow() {
    defaults.throws = false;
    return $;
  });
  define($, "throws", function throws(on = true) {
    defaults.throws = Boolean(on);
    return $;
  });
  define($, "cwd", function cwd(dir) {
    defaults.cwd = cwdOf(dir);
    return $;
  });
  define($, "env", function env(vars) {
    defaults.env = envOf(vars);
    return $;
  });
  define($, "ShellPromise", ShellPromise);
  define($, "ShellError", ShellError);
  provide("$", $);
}

// ------------------------------------------------------------------ the result
/**
 * The value a script ends with, ready to be written: promises in it awaited, at any depth of its
 * arrays and plain objects. A command's promise found here counts as captured: its output is in
 * the result, so it is not copied to stdout and stderr.
 */
const MAX_DEPTH = 64;
const settle = async (value, depth, seen) => {
  if (value === null || (typeof value !== "object" && typeof value !== "function")) return value;
  if (typeof value.then === "function") {
    captureOutput(value);
    return settle(await value, depth, seen);
  }
  if (depth >= MAX_DEPTH || seen.has(value)) return value;
  if (isArray(value)) {
    seen.add(value);
    const items = await NativePromise.all(value.map((item) => settle(item, depth + 1, seen)));
    seen.delete(value);
    return items;
  }
  const proto = getPrototypeOf(value);
  if (proto !== objectPrototype && proto !== null) return value;
  seen.add(value);
  const keys = ownKeys(value);
  const settled = await NativePromise.all(keys.map((key) => settle(value[key], depth + 1, seen)));
  seen.delete(value);
  const out = {};
  for (let i = 0; i < keys.length; i++) out[keys[i]] = settled[i];
  return out;
};

/** The line of the script an error came from, when its stack names one. */
const lineOf = (error) => {
  try {
    const found = /(?:^|[\s(])repl:(\d+):\d+/m.exec(String(error.stack));
    return found ? Number(found[1]) : null;
  } catch (failure) {
    return null;
  }
};
/** What the model reads for a value a script threw. */
const describeThrown = (thrown) => {
  if (!(thrown instanceof Error)) return { text: `Uncaught ${show(thrown)}`, memory: false };
  let text = show(thrown);
  const line = lineOf(thrown);
  if (line !== null) text += ` (line ${line})`;
  // A failed command: which one, and, when the script captured its output, its stderr (the
  // reason is there, and nothing else shows it).
  const failed = failedCommand(thrown);
  if (failed) {
    text += `: ${failed.command.length > 200 ? `${failed.command.slice(0, 200)}...` : failed.command}`;
    if (!failed.echoed && typeof thrown.stderr === "string" && thrown.stderr.trim() !== "") text += `\n${thrown.stderr.trimEnd()}`;
  }
  return { text, memory: thrown.message === "out of memory" };
};

return {
  /** Stellarator's reply to call `id`, as JSON. A reply to a call of an earlier script is dropped. */
  deliver(id, json) {
    const resolve = pending.get(id);
    pending.delete(id);
    if (resolve) resolve(parseJson(json));
  },
  fire(id) {
    const t = timers.get(id);
    if (!t) return;
    if (t.repeat) host.timer(id, t.delay);
    else timers.delete(id);
    t.fn(...t.args);
  },
  /**
   * The outcome of a script, for the promise its evaluation returned: a promise of JSON,
   * {resultJson} (null when the script has no result) or {error, memory}.
   */
  finish(evaluation, hasResult) {
    return promiseThen
      .call(evaluation, async (completion) => {
        const value = await settle(hasResult ? completion.value : undefined, 0, new Set());
        let json;
        try {
          json = stringify(value, jsonReplacer);
        } catch (failure) {
          return stringify({ error: `The result could not be written as JSON: ${messageOf(failure)}`, memory: false });
        }
        return stringify({ resultJson: json === undefined ? null : json });
      })
      .catch((thrown) => {
        const described = describeThrown(thrown);
        return stringify({ error: described.text, memory: described.memory });
      });
  },
  /**
   * Ends a script: returns what it wrote and used, as JSON {stdout, stderr, toolsUsed}, and
   * clears what belonged to it. Its timers are cancelled and its unanswered calls are forgotten,
   * so nothing of it runs during a later script.
   */
  collect() {
    const out = stringify({ stdout: stdout.text(), stderr: stderr.text(), toolsUsed: used });
    stdout.clear();
    stderr.clear();
    used = [];
    for (const id of timers.keys()) host.clearTimer(id);
    timers.clear();
    pending.clear();
    return out;
  },
};
