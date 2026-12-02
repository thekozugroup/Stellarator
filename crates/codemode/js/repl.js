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
const isArray = Array.isArray;
const ownKeys = Object.keys;
const getPrototypeOf = Object.getPrototypeOf;
const objectCreate = Object.create;
const objectPrototype = Object.prototype;
const apply = Reflect.apply;
// A script can replace the methods of the built-ins, and what it replaces stays for the sample.
// What the REPL does with a call's answer, with a script's output and at a script's end uses the
// originals, taken here before any script runs: `uncurry(f)(self, ...args)` is
// `f.call(self, ...args)`, with nothing looked up when it runs.
const uncurry = (fn) => Function.prototype.call.bind(fn);
const hasOwn = uncurry(objectPrototype.hasOwnProperty);
const promiseThen = uncurry(Promise.prototype.then);
const mapGet = uncurry(Map.prototype.get);
const mapSet = uncurry(Map.prototype.set);
const mapDelete = uncurry(Map.prototype.delete);
const mapClear = uncurry(Map.prototype.clear);
const mapForEach = uncurry(Map.prototype.forEach);
const arrayPush = uncurry(Array.prototype.push);
const arrayIncludes = uncurry(Array.prototype.includes);
const stringSlice = uncurry(String.prototype.slice);
const charCodeAt = uncurry(String.prototype.charCodeAt);
const isWellFormed = uncurry(String.prototype.isWellFormed);
const toWellFormed = uncurry(String.prototype.toWellFormed);
const config = host.config;

// ------------------------------------------------------------------ stdout and stderr
// What a script wrote. Each stream keeps its first and its last KEEP characters; a script that
// writes more loses the middle, and the text says how much. A cut never splits a character that
// takes two UTF-16 units.
const KEEP = 500000;
const omittedLine = (count, unit) => `\n[... ${count} ${unit} omitted ...]\n`;
const isHigh = (unit) => unit >= 0xd800 && unit <= 0xdbff;
const isLow = (unit) => unit >= 0xdc00 && unit <= 0xdfff;
/** The first `n` UTF-16 units of `text`, or one fewer when the last would be half of a pair. */
const headOf = (text, n) => {
  if (n >= text.length) return text;
  if (n > 0 && isHigh(charCodeAt(text, n - 1)) && isLow(charCodeAt(text, n))) n--;
  return stringSlice(text, 0, n);
};
/** The last `n` UTF-16 units of `text`, or one fewer when the first would be half of a pair. */
const tailOf = (text, n) => {
  if (n >= text.length) return text;
  let start = text.length - n;
  if (isLow(charCodeAt(text, start)) && isHigh(charCodeAt(text, start - 1))) start++;
  return stringSlice(text, start);
};
class Stream {
  constructor() {
    this.clear();
  }
  clear() {
    this.head = "";
    this.tail = "";
    this.full = false;
    this.omitted = 0;
  }
  write(text) {
    if (text === "") return;
    if (!this.full) {
      if (this.head.length + text.length <= KEEP) {
        this.head += text;
        return;
      }
      const kept = headOf(text, KEEP - this.head.length);
      this.head += kept;
      text = stringSlice(text, kept.length);
      this.full = true;
    }
    this.tail += text;
    if (this.tail.length > KEEP * 2) {
      const kept = tailOf(this.tail, KEEP);
      this.omitted += this.tail.length - kept.length;
      this.tail = kept;
    }
  }
  text() {
    if (!this.full) return this.head;
    let tail = this.tail;
    let omitted = this.omitted;
    if (tail.length > KEEP) {
      const kept = tailOf(tail, KEEP);
      omitted += tail.length - kept.length;
      tail = kept;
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
        mapSet(timers, id, { fn, args: immediate ? [ms, ...args].slice(0, arguments.length - 1) : args, repeat, delay });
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
        if (mapDelete(timers, id)) host.clearTimer(id);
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
      promiseThen(NativePromise.resolve(), fn);
    });
  }
}

// ------------------------------------------------------------------ calls to Stellarator
const pending = new Map();
let nextCall = 1;
/**
 * A reply of Stellarator as an object without a prototype: what a script added to
 * Object.prototype is not read as part of it, and it is not a thenable.
 */
const replyOf = (parsed) => {
  const reply = objectCreate(null);
  const keys = ownKeys(parsed);
  for (let i = 0; i < keys.length; i++) reply[keys[i]] = parsed[keys[i]];
  return reply;
};
/** What a call answers when the script that made it ends first. */
const ENDED = "The script that made this call ended before the call finished.";
/**
 * Ask Stellarator for one call; resolves with its reply. Never rejects: a call that is still
 * waiting when its script ends resolves with an error reply.
 */
const ask = (kind, name, payload) =>
  new NativePromise((resolve) => {
    const id = nextCall++;
    mapSet(pending, id, resolve);
    host.call(id, kind, name, payload);
  });
/** The tools a script used, in the order of their first use. */
let used = [];
const use = (name) => {
  if (!arrayIncludes(used, name)) arrayPush(used, name);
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
/** What an MCP result gives a script, as in the other formats; its top level is read as the result's own fields. */
const unwrapReply = (raw) => {
  if (raw === null || typeof raw !== "object" || isArray(raw)) return unwrapMcpResult(raw);
  const top = replyOf(raw);
  const value = unwrapMcpResult(top);
  return value === top ? raw : value;
};
if (config.methods.length > 0) {
  const methods = {};
  for (const name of config.methods) {
    methods[name] = {
      [name]: async function (args) {
        use(name);
        const reply = await ask("tool", name, stringify(args) ?? "null");
        if (reply.error !== undefined) throw new Error(reply.error);
        return unwrapReply(reply.raw);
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
  // A file name is UTF-8 text: half of a character (a lone surrogate) has no form there.
  const pathOf = (helper, value) => {
    text(helper, "path", value);
    if (!isWellFormed(value)) throw new TypeError(`${helper}: path has half of a character (a lone UTF-16 surrogate), which no file name can hold`);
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
      return call("read", "Read", { __proto__: null, path: pathOf("read(path)", path) });
    });
  }
  if (config.write) {
    provide("write", async function write(path, contents) {
      const helper = "write(path, text)";
      await call("write", "Write", { __proto__: null, path: pathOf(helper, path), text: text(helper, "text", contents) });
    });
  }
  if (config.edit) {
    provide("edit", async function edit(path, oldText, newText) {
      const helper = "edit(path, oldText, newText)";
      await call("edit", "Edit", { __proto__: null, path: pathOf(helper, path), old_text: text(helper, "oldText", oldText), new_text: text(helper, "newText", newText) });
    });
  }
}

// ------------------------------------------------------------------ $
// What a command's promise needs to mark its output as captured (see settle, below), and what
// the REPL knows of a failed command's error: {command, echoed}.
let captureOutput = () => {};
let failedCommand = () => undefined;
if (config.shell) {
  /**
   * A value as bash reads one word: as it is when it has no character bash treats specially,
   * else in double quotes. `,` and `..` are quoted too, so that a value inside `{...}` in the
   * command adds no alternatives or sequence to bash's brace expansion; `force` quotes any value.
   */
  const RESERVED = ["if", "then", "else", "elif", "fi", "case", "esac", "for", "select", "while", "until", "do", "done", "in", "function", "time", "coproc"];
  const inDoubleQuotes = (text) => text.replace(/[\\"$`]/g, "\\$&");
  const word = (text, force) =>
    !force && /^[A-Za-z0-9_@%+:.\/-]+$/.test(text) && !text.includes("..") && !RESERVED.includes(text) ? text : `"${inDoubleQuotes(text)}"`;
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
      for (let i = 0; i < value.length; i++) wordsOf(value[i], into);
      return into;
    }
    if (typeof value === "object" && value !== null) {
      if (hasOwn(value, "raw")) {
        arrayPush(into, { text: String(value.raw), raw: true });
        return into;
      }
      const text = String(value);
      if (text.startsWith("[object ")) throw new Error(`Invalid JS object used in shell: ${text}, you might need to call \`.toString()\` on it`);
      arrayPush(into, { text, raw: false });
      return into;
    }
    // As Bun: a symbol has no text form here (String(symbol) would give one).
    if (typeof value === "symbol") throw new TypeError("Cannot convert a symbol to a string");
    arrayPush(into, { text: String(value), raw: false });
    return into;
  };

  /** Where a value cannot be quoted: the error, and what to write instead. */
  const instead = () =>
    config.write
      ? "Write the text with write(path, text), or pass the value as an argument, such as printf '%s\\n' ${value} > file."
      : "Pass the value as an argument instead, such as printf '%s\\n' ${value} > file.";
  const HERE_TEXT = () => `A value cannot go inside the text of a here-document (<<): bash reads that text as it stands, so the value would not stay one argument. ${instead()}`;
  const HERE_DELIMITER = () => `A value cannot be the delimiter of a here-document (<<). ${instead()}`;
  const IN_BACKTICKS = "A value cannot go inside backticks: write the command substitution as $(...) instead.";
  const UNSURE = (what) =>
    `A value cannot come after ${what}: the REPL cannot tell where the substitution ends there, so it cannot quote the value for its place. Pass the value with .env({ NAME: value }) and write "$NAME" in the command instead.`;
  // bash's metacharacters: a word ends at one, and a `#` after one starts a comment.
  const META = " \t\n;&|()<>";
  const isMeta = (c) => c !== undefined && c !== "" && META.includes(c);
  /** `text` ends with `c` that no backslash escapes. */
  const endsWithBare = (text, c) => {
    if (text === "" || text[text.length - 1] !== c) return false;
    let slashes = 0;
    for (let i = text.length - 2; i >= 0 && text[i] === "\\"; i--) slashes++;
    return slashes % 2 === 0;
  };

  /**
   * The command bash gets for a template: the text between the values as written, each value
   * quoted for where it stands (outside quotes, in "..." or in '...'), so that it is one argument
   * whatever it holds. The scanner follows bash's syntax far enough to know where a value stands:
   * quotes, backslashes, `$(...)`, arithmetic, backticks, comments and here-documents. Where it
   * cannot quote a value for its place, `$` throws instead of running something else: in the text
   * or the delimiter of a here-document, inside backticks, and after a `case` or a comment inside
   * `$(...)`. In a comment a value stays in the comment: its line breaks become spaces.
   */
  const build = (strings, values) => {
    // Frames, innermost last, each {mode, depth}:
    //   n: shell words (depth > 0: inside $(...), counting its parentheses)
    //   x: an arithmetic expression, $((...)) or ((...)): parentheses counted, no comments
    //   s: '...'   a: $'...'   d: "..."   b: `...`   c: a comment, to the end of its line
    const stack = [{ mode: "n", depth: 0 }];
    let wordStart = true;
    // The word after `<<` while it is read: {text, quote, started, strip}.
    let delimiter = null;
    // Here-documents whose text starts on the next line, and the one whose text is being read.
    const heredocs = [];
    let body = null;
    // What makes the rest of the command impossible to follow (values there are refused).
    let unsure = null;
    const inSubstitution = () => {
      for (let k = 0; k < stack.length; k++) if (stack[k].mode === "b" || (stack[k].mode === "n" && stack[k].depth > 0)) return true;
      return false;
    };
    const scan = (text) => {
      for (let i = 0; i < text.length; i++) {
        const c = text[i];
        if (body !== null) {
          // The text of a here-document, line by line, until a line that is its delimiter.
          if (c !== "\n") body.line += c;
          else if ((body.strip ? body.line.replace(/^\t+/, "") : body.line) === body.delimiter) {
            body = heredocs.length > 0 ? { ...heredocs.shift(), line: "" } : null;
            wordStart = true;
          } else body.line = "";
          continue;
        }
        if (delimiter !== null) {
          // The delimiter's word; bash removes its quotes.
          if (delimiter.quote !== null) {
            if (c === delimiter.quote) delimiter.quote = null;
            else delimiter.text += c;
            continue;
          }
          if (!delimiter.started && (c === " " || c === "\t")) continue;
          if (!isMeta(c)) {
            delimiter.started = true;
            if (c === "'" || c === '"') delimiter.quote = c;
            else if (c === "\\") delimiter.text += text[++i] ?? "";
            else delimiter.text += c;
            continue;
          }
          arrayPush(heredocs, { delimiter: delimiter.text, strip: delimiter.strip });
          delimiter = null;
          // The character after the word is read as usual, below.
        }
        const top = stack[stack.length - 1];
        const next = text[i + 1];
        if (top.mode === "s") {
          if (c === "'") stack.pop();
          continue;
        }
        if (top.mode === "a") {
          if (c === "\\") i++;
          else if (c === "'") stack.pop();
          continue;
        }
        if (top.mode === "c") {
          // The newline that ends a comment is read again by the frame around it.
          if (c === "\n") {
            stack.pop();
            i--;
          }
          continue;
        }
        if (c === "\\") {
          // A backslash and a newline join two lines: the word boundary stays as it was.
          if (next !== "\n") wordStart = false;
          i++;
          continue;
        }
        if (top.mode === "d") {
          if (c === '"') stack.pop();
          else if (c === "$" && next === "(") {
            i += open(text, i);
            wordStart = true;
          } else if (c === "`") {
            arrayPush(stack, { mode: "b", depth: 0 });
            wordStart = true;
          }
          continue;
        }
        // n, x or b
        if (c === "'" || c === '"') {
          arrayPush(stack, { mode: c === "'" ? "s" : "d", depth: 0 });
          wordStart = false;
          continue;
        }
        if (c === "$" && next === "'") {
          arrayPush(stack, { mode: "a", depth: 0 });
          wordStart = false;
          i++;
          continue;
        }
        if (c === "$" && next === "(") {
          i += open(text, i);
          wordStart = true;
          continue;
        }
        if (c === "`") {
          if (top.mode === "b") stack.pop();
          else arrayPush(stack, { mode: "b", depth: 0 });
          wordStart = top.mode !== "b";
          continue;
        }
        if (top.mode === "x") {
          if (c === "(") top.depth++;
          else if (c === ")" && --top.depth === 0) stack.pop();
          continue;
        }
        if (c === "(") {
          if (wordStart && next === "(") {
            arrayPush(stack, { mode: "x", depth: 2 });
            i++;
          } else if (top.depth > 0) top.depth++;
          wordStart = true;
          continue;
        }
        if (c === ")") {
          if (top.depth > 0 && --top.depth === 0) stack.pop();
          wordStart = true;
          continue;
        }
        if (c === "#" && wordStart) {
          // bash 3.2 can end a substitution at a `)` in a comment: what follows cannot be known.
          if (unsure === null && inSubstitution()) unsure = "a comment inside $(...)";
          arrayPush(stack, { mode: "c", depth: 0 });
          continue;
        }
        if (c === "<" && next === "<") {
          if (text[i + 2] === "<") {
            // A here-string: a word follows.
            i += 2;
            wordStart = true;
            continue;
          }
          const strip = text[i + 2] === "-";
          delimiter = { text: "", quote: null, started: false, strip };
          i += strip ? 2 : 1;
          continue;
        }
        if (c === "\n" && heredocs.length > 0) {
          body = { ...heredocs.shift(), line: "" };
          continue;
        }
        // A pattern of `case` ends with a `)` that does not end the substitution around it.
        if (wordStart && top.depth > 0 && unsure === null && stringSlice(text, i, i + 4) === "case" && isMeta(text[i + 4])) unsure = "`case` inside $(...)";
        wordStart = isMeta(c);
      }
    };
    // `$(` at text[i]: an arithmetic expression for `$((`, else a substitution. Returns how many
    // more characters it took.
    const open = (text, i) => {
      if (text[i + 2] === "(") {
        arrayPush(stack, { mode: "x", depth: 2 });
        return 2;
      }
      arrayPush(stack, { mode: "n", depth: 1 });
      return 1;
    };
    let command = "";
    /** One word of a value, quoted for where the scanner stands. */
    const place = (text) => {
      if (body !== null) throw new Error(HERE_TEXT());
      if (delimiter !== null) throw new Error(HERE_DELIMITER());
      if (unsure !== null) throw new Error(UNSURE(unsure));
      for (let k = 0; k < stack.length; k++) if (stack[k].mode === "b") throw new Error(IN_BACKTICKS);
      const mode = stack[stack.length - 1].mode;
      if (mode === "s") return inSingleQuotes(text);
      if (mode === "a") return text.replace(/[\\']/g, "\\$&");
      // bash ignores a comment to the end of its line: without line breaks, all of it stays there.
      if (mode === "c") return word(text.replace(/\n/g, " "), false);
      // A `$` right before the value would make the two a parameter ($HOME): it stays a `$`.
      if (endsWithBare(command, "$")) command = stringSlice(command, 0, -1) + "\\$";
      if (mode === "d") return inDoubleQuotes(text);
      // A `~` right before it would make the two a user's home folder (~root): the value is quoted.
      return word(text, mode === "n" && endsWithBare(command, "~"));
    };
    for (let i = 0; i < strings.length; i++) {
      command += strings[i];
      scan(strings[i]);
      if (i >= values.length) break;
      const words = wordsOf(values[i], []);
      for (let w = 0; w < words.length; w++) {
        if (w > 0) {
          command += " ";
          scan(" ");
        }
        if (words[w].raw) {
          // Written as it is: it is part of the command's syntax, so the scanner reads it.
          command += words[w].text;
          scan(words[w].text);
        } else {
          const quoted = place(words[w].text);
          command += quoted;
          wordStart = false;
        }
      }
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
  // As Bun: half of a character (a lone surrogate) in a variable's value becomes U+FFFD.
  const envOf = (vars) => {
    if (vars === undefined || vars === null) return undefined;
    if (typeof vars !== "object") throw new TypeError("env: pass an object of variables, such as { NAME: \"value\" }");
    const out = objectCreate(null);
    for (const key of ownKeys(vars)) if (vars[key] !== undefined && vars[key] !== null) out[key] = toWellFormed(String(vars[key]));
    return out;
  };
  const cwdOf = (dir) => (dir === undefined || dir === null ? undefined : toWellFormed(String(dir)));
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
    // Half of a character (a lone surrogate) cannot be written to bash: as Bun, the command fails.
    if (!isWellFormed(state.command)) {
      state.reject(new Error("Shell script string contains invalid UTF-16"));
      return;
    }
    use("Bash");
    // In another folder, `cd` runs on a line of its own first, so that all of the command runs
    // there, and none of it when the folder cannot be entered. A relative folder is written with
    // `./`, so that cd never reads it as an option.
    const folder = state.cwd === undefined ? undefined : state.cwd[0] === "/" ? state.cwd : `./${state.cwd}`;
    const command = folder === undefined ? state.command : `cd ${singleQuoted(folder)} || exit 1\n${state.command}`;
    promiseThen(ask("shell", "$", stringify({ __proto__: null, command, env: state.env ?? null })), (reply) => {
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
  if (!(thrown instanceof Error)) return `Uncaught ${show(thrown)}`;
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
  return text;
};
/** JSON text of a string, as JSON.stringify writes it (a string has no toJSON to call). */
const jsonText = (text) => stringify(String(text));

return {
  /** Stellarator's reply to call `id`, as JSON. A reply to a call of an earlier script is dropped. */
  deliver(id, json) {
    const resolve = mapGet(pending, id);
    mapDelete(pending, id);
    if (resolve) resolve(replyOf(parseJson(json)));
  },
  fire(id) {
    const t = mapGet(timers, id);
    if (!t) return;
    if (t.repeat) host.timer(id, t.delay);
    else mapDelete(timers, id);
    apply(t.fn, undefined, t.args);
  },
  /**
   * The outcome of a script, for the promise its evaluation returned: a promise of JSON,
   * {resultJson} (null when the script has no result) or {error}.
   */
  finish(evaluation, hasResult) {
    const done = promiseThen(evaluation, async (completion) => {
      const value = await settle(hasResult ? completion.value : undefined, 0, new Set());
      let json;
      try {
        json = stringify(value, jsonReplacer);
      } catch (failure) {
        return `{"error":${jsonText(`The result could not be written as JSON: ${messageOf(failure)}`)}}`;
      }
      return `{"resultJson":${json === undefined ? "null" : jsonText(json)}}`;
    });
    return promiseThen(done, undefined, (thrown) => {
      try {
        return `{"error":${jsonText(describeThrown(thrown))}}`;
      } catch (failure) {
        return `{"error":"The script failed, and what it threw could not be read."}`;
      }
    });
  },
  /**
   * The calls of a script that ended and that have no answer yet: each answers that its script
   * ended (a command's promise rejects, a tool's or a helper's call throws), so that a later
   * script that awaits one is not left waiting.
   */
  abandon() {
    const waiting = [];
    mapForEach(pending, (resolve) => arrayPush(waiting, resolve));
    mapClear(pending);
    for (let i = 0; i < waiting.length; i++) {
      const reply = objectCreate(null);
      reply.error = ENDED;
      waiting[i](reply);
    }
  },
  /**
   * Ends a script: returns what it wrote and used, as JSON {stdout, stderr, toolsUsed}, and
   * clears what belonged to it. Its timers are cancelled and its unanswered calls are forgotten,
   * so nothing of it runs during a later script. No code of the script runs here.
   */
  collect() {
    let tools = "";
    for (let i = 0; i < used.length; i++) tools += (i > 0 ? "," : "") + jsonText(used[i]);
    const out = `{"stdout":${jsonText(stdout.text())},"stderr":${jsonText(stderr.text())},"toolsUsed":[${tools}]}`;
    stdout.clear();
    stderr.clear();
    used = [];
    mapClear(timers);
    mapClear(pending);
    return out;
  },
};
