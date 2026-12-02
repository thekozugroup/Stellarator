#!/usr/bin/env python3
"""Write THIRD-PARTY-NOTICES.md: the licenses of the third-party code in what Stellarator ships.

    python3 tools/notices/notices.py           write THIRD-PARTY-NOTICES.md at the repository root
    python3 tools/notices/notices.py --check   exit 1 with a diff when the file is out of date (CI)
    python3 tools/notices/notices.py --list    print the packages of each artifact and target
    python3 tools/notices/notices.py --verify-runner app/.nsh/rust --target <triple>
        after `nsh package`: exit 1 when the runner nsh built links a crate the file does not list

The Cargo packages come from `cargo tree` and `cargo metadata`, run with --locked --offline on the
root workspace and on app/ (run `cargo fetch --locked` in both first). Their license texts are
read from the package sources cargo unpacked under ~/.cargo/registry. The other material that ships
(fonts, icons, JavaScript, the installers' own parts) is listed in OTHER below, with license files
kept in the repository.

Why a script and not cargo-about: the file needs things cargo-about's configuration and templates
do not express simply: the runner nsh generates (app/packaging/runner), the nested licenses of
bundled C code, two-face's syntax definitions (whose licenses are in a binary file), the material
outside Cargo, the arrangement the app parses (crates/server/src/notices.rs), and a check that runs
offline. This is one file of the Python 3 standard library, with nothing to install or pin.

The output depends only on the lock files, the package sources and the files named here: the same
on every machine with the same Rust toolchain. Everything is sorted; no path outside the repository
or the packages is printed.
"""

from __future__ import annotations

import argparse
import difflib
import json
import os
import re
import struct
import subprocess
import sys
import zlib
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
OUT = ROOT / "THIRD-PARTY-NOTICES.md"
RUNNER = "stellarator-runner"

# ------------------------------------------------------------------------------- what ships


@dataclass(frozen=True)
class Build:
    """A shipped binary: the packages that make it (built together), for one target."""

    artifact: str  # what the reader knows it as ("Docker image", "macOS app", ...)
    variant: str  # the architecture, when an artifact has several ("amd64", "Apple Silicon")
    workspace: str  # relative to the repository
    packages: tuple[str, ...]
    target: str


BUILDS = [
    # Dockerfile: `cargo build --release --locked -p stellarator-server -p stellarator-mock` on
    # linux/amd64 and linux/arm64 (the Dockerfile is multi-arch; docker-compose.yml builds it on
    # the machine it runs on, a DGX Spark or an Apple Silicon Mac included).
    Build("Docker image", "amd64", ".", ("stellarator-server", "stellarator-mock"), "x86_64-unknown-linux-gnu"),
    Build("Docker image", "arm64", ".", ("stellarator-server", "stellarator-mock"), "aarch64-unknown-linux-gnu"),
    # release-nsh.yml: `nsh package` for each desktop; app/packaging/runner declares the runner.
    Build("macOS app", "Apple Silicon", "app", (RUNNER,), "aarch64-apple-darwin"),
    Build("macOS app", "Intel", "app", (RUNNER,), "x86_64-apple-darwin"),
    Build("Windows app", "", "app", (RUNNER,), "x86_64-pc-windows-msvc"),
    Build("Linux app", "", "app", (RUNNER,), "x86_64-unknown-linux-gnu"),
    # `nsh package --target web`: the browser UI the server embeds and serves.
    Build("web UI", "", "app", (RUNNER,), "wasm32-unknown-unknown"),
]

ARTIFACT_ORDER = ["Docker image", "macOS app", "Windows app", "Linux app", "web UI"]
ARTIFACT_FILES = {
    "Docker image": "the two binaries in the image",
    "macOS app": "the app's executable in the `.dmg`",
    "Windows app": "the app's executable in the `-setup.exe` and the `.msi`",
    "Linux app": "the app's executable in the `.deb` and the AppImage",
    "web UI": "the WebAssembly module the server serves",
}

# Material outside Cargo. `files` are license files in this repository; `ships` names artifacts.
OTHER = [
    {
        "name": "Inter (font)",
        "license": "OFL-1.1",
        "where": "app/assets/fonts/Inter-*.ttf, InterDisplay-SemiBold.ttf",
        "source": "https://github.com/rsms/inter",
        "ships": ["macOS app", "Windows app", "Linux app", "web UI"],
        "files": ["app/assets/fonts/Inter-LICENSE.txt"],
    },
    {
        "name": "Roboto Mono (font)",
        "license": "OFL-1.1",
        "where": "app/assets/fonts/RobotoMono-Regular.ttf",
        "source": "https://github.com/googlefonts/robotomono",
        "ships": ["macOS app", "Windows app", "Linux app", "web UI"],
        "files": ["app/assets/fonts/RobotoMono-LICENSE.txt"],
    },
    {
        "name": "Lucide (icons)",
        "license": "ISC AND MIT",
        "where": "app/assets/icons/*.svg",
        "source": "https://github.com/lucide-icons/lucide",
        "ships": ["macOS app", "Windows app", "Linux app", "web UI"],
        "files": ["app/assets/icons/LICENSE.txt"],
    },
    {
        "name": "acorn 8.19.0 (JavaScript)",
        "license": "MIT",
        "where": "crates/codemode/js/acorn.js (see crates/codemode/js/NOTICE.md)",
        "source": "https://github.com/acornjs/acorn",
        "ships": ["Docker image", "macOS app", "Windows app", "Linux app"],
        "files": ["crates/codemode/js/LICENSE-acorn"],
    },
    {
        "name": "Cloudflare Code Mode 0.5.6 (JavaScript, modified)",
        "license": "MIT",
        "where": "crates/codemode/js/cloudflare-codemode.js, cloudflare-runtime.js (see crates/codemode/js/NOTICE.md)",
        "source": "https://github.com/cloudflare/agents",
        "ships": ["Docker image", "macOS app", "Windows app", "Linux app"],
        "files": ["crates/codemode/js/LICENSE-cloudflare"],
    },
    {
        "name": "V8 (JSON error messages, rewritten in JavaScript)",
        "license": "BSD-3-Clause",
        "where": "crates/codemode/js/v8-json.js (see crates/codemode/js/NOTICE.md)",
        "source": "https://v8.dev",
        "ships": ["Docker image", "macOS app", "Windows app", "Linux app"],
        "files": ["crates/codemode/js/LICENSE-v8"],
    },
    {
        "name": "OpenAI Codex CLI (Seatbelt profile, modified)",
        "license": "Apache-2.0",
        "where": "crates/shell/src/macos/profile.sbpl and the network rules in crates/shell/src/macos/mod.rs (see crates/shell/NOTICE.md)",
        "source": "https://github.com/openai/codex",
        "ships": ["macOS app"],
        "notice": "Codex's NOTICE file reads: \"OpenAI Codex, Copyright 2025 OpenAI\".",
        "files": ["crates/shell/LICENSE-codex"],
    },
    {
        "name": "AppImage runtime",
        "license": "MIT",
        "where": "the start of the AppImage file, added by appimagetool (app/packaging/linux/build-appimage.sh)",
        "source": "https://github.com/AppImage/type2-runtime",
        "ships": ["Linux AppImage"],
        "files": ["tools/notices/vendor/appimage/runtime-LICENSE"],
    },
    {
        "name": "musl libc (in the AppImage runtime)",
        "license": "MIT",
        "where": "linked statically into the AppImage runtime",
        "source": "https://musl.libc.org",
        "ships": ["Linux AppImage"],
        "files": ["tools/notices/vendor/appimage/musl-COPYRIGHT"],
    },
    {
        "name": "libfuse (in the AppImage runtime)",
        "license": "LGPL-2.1",
        "where": "linked statically into the AppImage runtime",
        "source": "https://github.com/libfuse/libfuse",
        "ships": ["Linux AppImage"],
        "notice": "The source code of libfuse is at https://github.com/libfuse/libfuse, and the source of the runtime that links it at https://github.com/AppImage/type2-runtime, so the runtime can be rebuilt with a changed libfuse.",
        "files": ["tools/notices/vendor/appimage/libfuse-LGPL2.txt"],
    },
    {
        "name": "squashfuse (in the AppImage runtime)",
        "license": "BSD-2-Clause",
        "where": "linked statically into the AppImage runtime",
        "source": "https://github.com/vasi/squashfuse",
        "ships": ["Linux AppImage"],
        "files": ["tools/notices/vendor/appimage/squashfuse-LICENSE"],
    },
    {
        "name": "zstd (in the AppImage runtime)",
        "license": "BSD-3-Clause",
        "where": "linked statically into the AppImage runtime",
        "source": "https://github.com/facebook/zstd",
        "ships": ["Linux AppImage"],
        "files": ["tools/notices/vendor/appimage/zstd-LICENSE"],
    },
    {
        "name": "zlib (in the AppImage runtime)",
        "license": "Zlib",
        "where": "linked statically into the AppImage runtime",
        "source": "https://zlib.net",
        "ships": ["Linux AppImage"],
        "files": ["tools/notices/vendor/appimage/zlib-LICENSE"],
    },
    {
        "name": "Inno Setup",
        "license": "Inno Setup License",
        "where": "the installer and uninstaller code in Stellarator_<version>_x64-setup.exe (`nsh package --target windows`)",
        "source": "https://jrsoftware.org/isinfo.php",
        "ships": ["Windows setup.exe"],
        "files": ["tools/notices/vendor/inno-setup-license.txt"],
    },
]

# License files in a package that are not part of what ships, and why. (package, path prefix).
LEFT_OUT = [
    ("libsqlite3-sys", "sqlcipher/", "SQLCipher is built only with the `bundled-sqlcipher` feature; Stellarator builds SQLite (`bundled`)."),
    ("rquickjs-sys", "vendor/wasi-libc/", "wasi-libc is built only for WebAssembly; QuickJS ships in the server, which is built for Linux, macOS and Windows."),
    ("zstd-sys", "zstd/COPYING", "zstd is dual-licensed, BSD or GPL-2.0; it is used under the BSD license (zstd/LICENSE)."),
]
# Directories whose files are not compiled into anything: tests, benchmarks, examples, fuzzing.
SKIP_DIR = re.compile(r"(^|[-_.])(tests?|testdata|benches|examples|fuzz)($|[-_.])|^\.github$|^\.git$|^target$", re.I)

# License texts a package needs and does not ship, from an upstream distribution (not a standard
# text). Matched by package name.
SUPPLIED = [
    (re.compile(r"^nsh-"), "tools/notices/vendor/nsh-LICENSE-APACHE",
     "nsh's crates ship no license file: this is LICENSE-APACHE of the nsh 0.6.1 distribution."),
]

# Text cut from a source file, for code whose notice is in its source only.
EXTRACTS = {
    "libsqlite3-sys": [
        ("sqlite3/sqlite3.c", r"\*\* The author disclaims copyright", r"\*\*    May you share freely"),
    ],
}

# The bundled syntax definitions of two-face: their licenses are in a binary file of the crate.
TWO_FACE_ACKS = "generated/acknowledgements_full.bin"

LICENSE_NAME = re.compile(r"(^|[._-])(licen[cs]es?|copying|notices?|copyright|unlicense)([._-]|$)", re.I)
NOT_A_TEXT = {
    ".rs", ".c", ".h", ".cc", ".cpp", ".hpp", ".py", ".js", ".mjs", ".ts", ".json", ".toml", ".yml",
    ".yaml", ".html", ".htm", ".css", ".sh", ".go", ".java", ".rb", ".pl", ".bin", ".png", ".svg",
    ".xml", ".in", ".orig", ".sbpl", ".gz", ".zst",
}
# Standard texts for packages that ship none (tools/notices/licenses/<id>.txt), in order of preference
# when a package offers a choice.
PREFERENCE = ["MIT", "Apache-2.0", "BSD-3-Clause", "BSD-2-Clause", "ISC", "Zlib", "Unicode-3.0", "BSL-1.0",
              "Unlicense", "CC0-1.0", "MIT-0", "0BSD", "MPL-2.0"]
COPYLEFT = re.compile(r"\b(MPL|LGPL|GPL|EPL|CDDL)-")

# ------------------------------------------------------------------------------------ helpers


def die(message: str) -> None:
    sys.stderr.write(f"notices.py: {message}\n")
    sys.exit(2)


def cargo(args: list[str], cwd: Path) -> str:
    env = dict(os.environ)
    for name in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "CARGO_BUILD_RUSTFLAGS", "CARGO_BUILD_TARGET"):
        env.pop(name, None)
    env["CARGO_TERM_COLOR"] = "never"
    result = subprocess.run(["cargo", *args], cwd=cwd, env=env, capture_output=True, text=True, encoding="utf-8")
    if result.returncode != 0:
        die(f"`cargo {' '.join(args)}` failed in {cwd}:\n{result.stderr.strip()}\n"
            "Run `cargo fetch --locked` in the repository root and in app/ first.")
    return result.stdout


def tree(workspace: Path, packages: tuple[str, ...], target: str, locked: bool = True) -> set[tuple[str, str]]:
    """The third-party packages compiled into `packages` for `target`: normal dependencies only,
    without procedural macros (they run in the compiler) and without path packages (Stellarator's).
    `locked`: the lock file as it is, offline (this repository's); otherwise as cargo finds it
    (nsh's generated workspace, after `nsh package`)."""
    args = ["tree", "--edges", "normal,no-proc-macro", "--target", target, "--prefix", "none", "--format", "{p}"]
    if locked:
        args += ["--locked", "--offline"]
    for p in packages:
        args += ["-p", p]
    found = set()
    for line in cargo(args, workspace).splitlines():
        line = line.strip().removesuffix("(*)").strip()
        if not line:
            continue
        m = re.fullmatch(r"(\S+) v(\S+)(?: \((.*)\))?", line)
        if not m:
            die(f"unexpected line from cargo tree: {line!r}")
        name, version, source = m.groups()
        if source is None:
            found.add((name, version))
        elif "://" in source or source.startswith("registry"):  # git or another registry; else a path
            die(f"{name} {version} comes from {source}: only crates.io and path packages are handled")
    return found


def metadata(workspace: Path) -> dict[tuple[str, str], dict]:
    data = json.loads(cargo(["metadata", "--format-version", "1", "--locked", "--offline"], workspace))
    return {(p["name"], p["version"]): p for p in data["packages"]}


def read_text(path: Path) -> str:
    raw = path.read_bytes()
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError:
        text = raw.decode("cp1252", errors="replace")
    return clean(text)


def clean(text: str) -> str:
    text = text.lstrip("﻿").replace("\r\n", "\n").replace("\r", "\n")
    text = re.sub(r"[\x00-\x08\x0b-\x1f\x7f]", "", text)
    lines = [line.rstrip() for line in text.split("\n")]
    out: list[str] = []
    for line in lines:
        if line == "" and len(out) >= 2 and out[-1] == "" and out[-2] == "":
            continue
        out.append(line)
    return "\n".join(out).strip("\n")


def squash(text: str) -> str:
    return re.sub(r"\s+", " ", text).strip()


TEMPLATE = re.compile(r"\[yyyy\]|\{yyyy\}|<year>|\[year\]|<copyright holders?>|\[name of copyright owner\]|"
                      r"\{name of copyright owner\}|<owner>|\[fullname\]|<name of author>", re.I)
# "(c)" and "©" start a copyright line only before a year: "(c) You must retain" is Apache's 4(c).
COPYRIGHT_START = re.compile(r"^(?:portions\s+)?(?:copyright\b|\(c\)\s*\d|©\s*\d|spdx-filecopyrighttext:)", re.I)
NOT_A_HOLDER = re.compile(r"^copyright[\s:]+(notices?|holders?|owners?|ownership|licen[cs]es?|laws?|statements?|"
                          r"protection|interests?|act|assignments?|infringement|claims?|rights|status|terms|"
                          r"information|files?|years?|dates?|headers?|text|lines?|disclaimers?|polic(y|ies)|"
                          r"and|or|to|of|is|in|for|on|with|from|at|as|under|but|if|that|this|these|which|are|was|"
                          r"were|has|have|may|must|shall|will|can|the above|by)\b|^copyright\s*[.,;]?$", re.I)


def copyright_line(line: str) -> str | None:
    """`line` as a copyright line (without comment marks), or None when it is not one."""
    s = line.strip().lstrip("#/*;!%>-").strip()
    if len(s) > 300 or not COPYRIGHT_START.match(s) or NOT_A_HOLDER.match(s) or TEMPLATE.search(s):
        return None
    return re.sub(r"\s+", " ", s)


def is_template_copyright(line: str) -> bool:
    s = line.strip().lstrip("#/*;!%>-").strip()
    return bool(COPYRIGHT_START.match(s) and TEMPLATE.search(s))


def strip_copyright(text: str) -> str:
    """The text without its copyright lines (filled in or template)."""
    kept: list[str] = []
    for line in text.split("\n"):
        if copyright_line(line) is not None or is_template_copyright(line):
            continue
        if line == "" and kept and kept[-1] == "":
            continue  # the blank line before a removed one is enough
        kept.append(line)
    return clean("\n".join(kept))


# Which licenses a text is, by phrases of each.
SIGNATURES = [
    ("Apache-2.0", [r"Apache License", r"Version 2\.0", r"TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION"]),
    ("MPL-2.0", [r"Mozilla Public License,? [Vv]ersion 2\.0"]),
    ("LGPL-2.1", [r"GNU LESSER GENERAL PUBLIC LICENSE", r"Version 2\.1, February 1999"]),
    ("BSL-1.0", [r"Boost Software License"]),
    ("Unlicense", [r"This is free and unencumbered software released into the public domain"]),
    ("CC0-1.0", [r"CC0 1\.0 Universal"]),
    ("Unicode-3.0", [r"UNICODE LICENSE V3|Unicode License v3|UNICODE, INC\. LICENSE AGREEMENT|Unicode Data Files"]),
    ("CDLA-Permissive-2.0", [r"Community Data License Agreement\s*-\s*Permissive\s*-\s*Version 2\.0"]),
    ("OFL-1.1", [r"SIL OPEN FONT LICENSE Version 1\.1"]),
    ("Zlib", [r"provided 'as-is', without any express or implied", r"Permission is granted to anyone to use this software"]),
    ("BSD-3-Clause", [r"Redistribution and use in source and binary forms", r"(Neither the name|name of the copyright holder nor)"]),
    ("BSD-2-Clause", [r"Redistribution and use in source and binary forms"]),
    ("ISC", [r"Permission to use, copy, modify, and(/or)? distribute this software for any\s+purpose with or without fee is hereby granted, provided that the above copyright notice"]),
    ("0BSD", [r"Permission to use, copy, modify, and(/or)? distribute this software for any\s+purpose with or without fee is hereby granted\.\s+THE SOFTWARE"]),
    ("MIT", [r"Permission is hereby granted, free of charge, to any person obtaining", r"above copyright notice and this permission notice"]),
    ("MIT-0", [r"Permission is hereby granted, free of charge, to any person obtaining a copy of this\s+software"]),
    ("Inno Setup License", [r"Inno Setup License"]),
]
TITLES = {
    "Apache-2.0": "Apache License 2.0", "MPL-2.0": "Mozilla Public License 2.0",
    "LGPL-2.1": "GNU Lesser General Public License 2.1", "BSL-1.0": "Boost Software License 1.0",
    "Unlicense": "The Unlicense", "CC0-1.0": "CC0 1.0 Universal", "Unicode-3.0": "Unicode License v3",
    "CDLA-Permissive-2.0": "Community Data License Agreement Permissive 2.0", "OFL-1.1": "SIL Open Font License 1.1",
    "Zlib": "zlib License", "BSD-3-Clause": "BSD 3-Clause License", "BSD-2-Clause": "BSD 2-Clause License",
    "ISC": "ISC License", "0BSD": "BSD Zero Clause License", "MIT": "MIT License", "MIT-0": "MIT No Attribution", "Inno Setup License": "Inno Setup License",
}


def detect(text: str) -> list[str]:
    # Without comment marks: some packages ship their license as a commented source header.
    s = squash("\n".join(re.sub(r"^\s*(//+|#+|\*+|;+|--)", "", line) for line in text.split("\n")))
    found = []
    for lid, phrases in SIGNATURES:
        if all(re.search(p, s, re.I) for p in phrases):
            if lid == "BSD-2-Clause" and "BSD-3-Clause" in found:
                continue
            if lid == "MIT-0" and "MIT" in found:
                continue
            found.append(lid)
    if "ISC" in found:
        found = [x for x in found if x != "MIT-0"]
    return found


# --------------------------------------------------------------------------- SPDX expressions


def parse_expression(expr: str):
    """('or'|'and', [children]) or ('id', name) for a license expression; `/` reads as OR."""
    tokens = re.findall(r"\(|\)|[^\s()]+", expr.replace("/", " OR "))
    pos = 0

    def peek():
        return tokens[pos] if pos < len(tokens) else None

    def take():
        nonlocal pos
        pos += 1
        return tokens[pos - 1]

    def disjunction():
        items = [conjunction()]
        while peek() and peek().upper() == "OR":
            take()
            items.append(conjunction())
        return items[0] if len(items) == 1 else ("or", items)

    def conjunction():
        items = [atom()]
        while peek() and peek().upper() == "AND":
            take()
            items.append(atom())
        return items[0] if len(items) == 1 else ("and", items)

    def atom():
        if peek() == "(":
            take()
            node = disjunction()
            if take() != ")":
                die(f"cannot read the license expression {expr!r}")
            return node
        name = take()
        if peek() and peek().upper() == "WITH":
            take()
            take()
        return ("id", name.removesuffix("+"))

    node = disjunction()
    if pos != len(tokens):
        die(f"cannot read the license expression {expr!r}")
    return node


def satisfied(node, covered: set[str]) -> bool:
    kind, value = node
    if kind == "id":
        return value in covered or (value in ("LGPL-2.1-or-later", "LGPL-2.1-only") and "LGPL-2.1" in covered)
    results = [satisfied(child, covered) for child in value]
    return all(results) if kind == "and" else any(results)


def needed(node, covered: set[str]) -> list[str]:
    """The licenses to add so that `node` is satisfied, preferring PREFERENCE's order."""
    if satisfied(node, covered):
        return []
    kind, value = node
    if kind == "id":
        return [value]
    if kind == "and":
        return [x for child in value for x in needed(child, covered)]
    options = [needed(child, covered) for child in value]

    def rank(ids):
        return (len(ids), [PREFERENCE.index(i) if i in PREFERENCE else len(PREFERENCE) for i in ids])

    return min(options, key=rank)


# ---------------------------------------------------------------------------------- the model


@dataclass
class TextFile:
    label: str  # the file, as the reader finds it ("LICENSE-MIT", "sqlite3/sqlite3.c: notice")
    text: str
    notice: bool = False  # a NOTICE file: printed whole, never merged
    standard: str = ""  # the standard text of this license, used because the package has none


@dataclass
class Entry:
    kind: str  # "package" or "other"
    name: str
    version: str
    license: str
    ships: list[str]
    files: list[TextFile] = field(default_factory=list)
    authors: list[str] = field(default_factory=list)
    copyright: list[str] = field(default_factory=list)
    source: str = ""
    where: str = ""
    note: str = ""
    fallback: str = ""  # why a standard or supplied text is used
    refs: list[tuple[int, str]] = field(default_factory=list)

    @property
    def title(self) -> str:
        return f"{self.name} {self.version}" if self.kind == "package" else self.name


def package_files(pkg: dict, left_out: list[str]) -> list[TextFile]:
    root = Path(pkg["manifest_path"]).parent
    name = pkg["name"]
    paths: set[Path] = set()
    for dirpath, dirnames, filenames in os.walk(root):
        rel_dir = Path(dirpath).relative_to(root)
        dirnames[:] = sorted(d for d in dirnames if not SKIP_DIR.search(d))
        for f in filenames:
            in_licenses_dir = rel_dir.name.upper() == "LICENSES"
            if (LICENSE_NAME.search(f) and Path(f).suffix.lower() not in NOT_A_TEXT) or in_licenses_dir:
                paths.add(rel_dir / f)
    if pkg.get("license_file"):
        lf = (root / pkg["license_file"]).resolve()
        if lf.is_file() and root.resolve() in lf.parents:
            paths.add(lf.relative_to(root.resolve()))
    files = []
    for rel in sorted(paths, key=lambda p: p.as_posix()):
        label = rel.as_posix()
        skip = next((why for pkg_name, prefix, why in LEFT_OUT if pkg_name == name and label.startswith(prefix)), None)
        if skip:
            left_out.append(f"`{name}` {pkg['version']}: `{label}`. {skip}")
            continue
        text = read_text(root / rel)
        if not text:
            continue
        files.append(TextFile(label, text, notice=bool(re.search(r"notice", rel.name, re.I))))
    for path, start, end in EXTRACTS.get(name, []):
        lines = read_text(root / path).split("\n")
        i = next(n for n, line in enumerate(lines) if re.search(start, line))
        j = next(n for n, line in enumerate(lines) if n >= i and re.search(end, line))
        body = "\n".join(re.sub(r"^\*\*\s?", "", line) for line in lines[i:j + 1])
        files.append(TextFile(f"{path}: notice", clean(body), notice=True))
    if name == "two-face":
        files += two_face_syntaxes(root)
    return files


def two_face_syntaxes(root: Path) -> list[TextFile]:
    """The licenses of the syntax definitions two-face embeds (nsh-base uses its syntaxes, not its
    themes). The file is syntect's dump format: zlib, then bincode (u64 lengths, u32 tags)."""
    data = zlib.decompress((root / TWO_FACE_ACKS).read_bytes())
    pos = 0

    def u64():
        nonlocal pos
        pos += 8
        return struct.unpack_from("<Q", data, pos - 8)[0]

    def string():
        nonlocal pos
        n = u64()
        pos += n
        return data[pos - n:pos].decode("utf-8")

    out = []
    for _ in range(u64()):
        pos += 4  # the license type
        text = string()
        path = string()
        out.append(TextFile(f"{TWO_FACE_ACKS}: {path}", clean(text)))
    return out


def ships_label(builds: set[Build]) -> list[str]:
    labels = []
    for artifact in ARTIFACT_ORDER:
        variants = sorted(b.variant for b in builds if b.artifact == artifact)
        all_variants = sorted(b.variant for b in BUILDS if b.artifact == artifact)
        if not variants:
            continue
        if variants == all_variants:
            labels.append(artifact)
        else:
            labels.append(f"{artifact} ({', '.join(variants)})")
    return labels


def collect() -> tuple[list[Entry], dict, list[str]]:
    sets: dict[Build, set[tuple[str, str]]] = {}
    meta: dict[tuple[str, str], dict] = {}
    for ws in sorted({b.workspace for b in BUILDS}):
        meta.update(metadata(ROOT / ws))
    for b in BUILDS:
        sets[b] = tree(ROOT / b.workspace, b.packages, b.target)
    where: dict[tuple[str, str], set[Build]] = {}
    for b, s in sets.items():
        for key in s:
            where.setdefault(key, set()).add(b)
    left_out: list[str] = []
    entries = []
    for key in sorted(where):
        pkg = meta[key]
        files = package_files(pkg, left_out)
        e = Entry("package", key[0], key[1], (pkg.get("license") or "").strip(), ships_label(where[key]), files,
                  authors=[squash(a) for a in pkg.get("authors") or []])
        if not e.license:
            die(f"{key[0]} {key[1]} declares no license in its Cargo.toml: add it to SUPPLIED or EXTRACTS")
        entries.append(e)
    for o in OTHER:
        files = [TextFile(Path(f).name, read_text(ROOT / f)) for f in o["files"]]
        entries.append(Entry("other", o["name"], "", o["license"], list(o["ships"]), files, source=o["source"],
                             where=o["where"], note=o.get("notice", "")))
    return entries, sets, left_out


def complete(entries: list[Entry]) -> None:
    """Give each package the texts its license needs: supplied ones, else standard ones."""
    for e in entries:
        if e.kind != "package":
            continue
        expression = parse_expression(e.license)
        covered = {lid for f in e.files for lid in detect(f.text)}
        supplied = next(((path, why) for pattern, path, why in SUPPLIED if pattern.search(e.name)), None)
        if supplied and needed(expression, covered):
            e.files.append(TextFile(Path(supplied[0]).name, read_text(ROOT / supplied[0])))
            e.fallback = supplied[1]
            covered |= set(detect(e.files[-1].text))
        missing = needed(expression, covered)
        if missing:
            for lid in missing:
                path = HERE / "licenses" / f"{lid}.txt"
                if not path.is_file():
                    die(f"{e.title} ({e.license}) ships no {lid} text: add tools/notices/licenses/{lid}.txt")
                e.files.append(TextFile(f"standard {lid} text", read_text(path), standard=lid))
            which = ", ".join(missing)
            e.fallback = (e.fallback + " " if e.fallback else "") + (
                f"No {which} text in the package: the standard text, with "
                + ("its authors" if e.authors else "its name") + " as the copyright holder.")
        if COPYLEFT.search(e.license) and not e.source:
            e.source = f"https://crates.io/crates/{e.name}/{e.version}"
            e.note = (f"Source code: https://static.crates.io/crates/{e.name}/{e.name}-{e.version}.crate "
                      f"(the package as published), listed at {e.source}.")


APACHE_TERMS = re.compile(r"TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION (.*?) END OF TERMS AND CONDITIONS")
APACHE_HEAD = re.compile(r"Apache License,? Version 2\.0,? January 2004( <?https?://www\.apache\.org/licenses/?(LICENSE-2\.0)?>?)?")


def merge_key(text: str) -> str:
    """What two texts must share to be printed once. Apache License 2.0 copies count as the same
    when their terms are (the part from TERMS AND CONDITIONS to END OF TERMS AND CONDITIONS, with
    http and https alike), and nothing else is in them but the title and the appendix on how to
    apply the license. Any other text must be the same but for white space."""
    s = squash(text)
    m = APACHE_TERMS.search(s)
    if m:
        before, after = s[:m.start()].strip(), s[m.end():].strip()
        if APACHE_HEAD.fullmatch(before) and (after == "" or after.startswith("APPENDIX: How to apply the Apache License")):
            return "Apache-2.0 terms: " + m.group(1).replace("https://", "http://")
    return s


def arrange(entries: list[Entry]) -> list[dict]:
    """Merge identical texts. A text that several files share is printed once without its copyright
    lines, which go to each package; a text only one file has is printed as it is. NOTICE files are
    printed whole."""
    def key_of(f: TextFile) -> str:
        return "notice: " + squash(f.text) if f.notice else merge_key(strip_copyright(f.text))

    count: dict[str, int] = {}
    for e in entries:
        for f in e.files:
            count[key_of(f)] = count.get(key_of(f), 0) + 1
    canonical_apache = read_text(HERE / "licenses" / "Apache-2.0.txt")
    groups: dict[str, dict] = {}
    for e in entries:
        lines: list[str] = []
        for f in e.files:
            for line in f.text.split("\n"):
                c = copyright_line(line)
                if c and c not in lines:
                    lines.append(c)
            k = key_of(f)
            if k not in groups:
                if f.notice or count[k] == 1:
                    body = f.text
                elif k == merge_key(canonical_apache):
                    body = canonical_apache
                else:
                    body = strip_copyright(f.text)
                groups[k] = {"body": body, "users": [], "files": [], "notice": f.notice, "ids": detect(body)}
            g = groups[k]
            g["users"].append(e)
            g["files"].append((e, f))
        if e.kind == "package" and not lines and e.fallback and any(f.standard for f in e.files):
            holder = ", ".join(e.authors) if e.authors else f"the {e.name} authors"
            lines.append(f"Copyright (c) {holder}")
        e.copyright = lines
    ordered = sorted(groups.values(), key=lambda g: (title_of(g), g["files"][0][0].title.lower(), g["files"][0][1].label))
    for n, g in enumerate(ordered, 1):
        g["id"] = n
        g["title"] = title_of(g)
        for e, f in g["files"]:
            e.refs.append((n, f.label))
    return ordered


def title_of(group: dict) -> str:
    first_entry, first_file = group["files"][0]
    if group["notice"]:
        if first_file.label.endswith(": notice"):
            return f"Notice in the source of {first_entry.name}"
        return f"NOTICE of {first_entry.name}"
    ids = group["ids"]
    if len(ids) == 1:
        return TITLES[ids[0]]
    if len(ids) > 1:
        return "Several licenses: " + ", ".join(TITLES[i] for i in ids)
    return f"{first_file.label.rsplit('/', 1)[-1]} of {first_entry.name}"


# -------------------------------------------------------------------------------------- output

MD_SPECIAL = re.compile(r"([\\`*_\[\]<>|#])")


def esc(s: str) -> str:
    return MD_SPECIAL.sub(r"\\\1", s)


def slug(heading: str) -> str:
    """The anchor GitHub gives a heading."""
    s = heading.strip().lower()
    s = re.sub(r"[^\w\- ]", "", s)
    return s.replace(" ", "-")


def fence_for(body: str) -> str:
    longest = max((len(m) for m in re.findall(r"`+", body)), default=0)
    return "`" * max(4, longest + 1)


def render(entries: list[Entry], groups: list[dict], sets: dict, left_out: list[str]) -> str:
    version = re.search(r'^\[workspace\.package\][^\[]*?^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(),
                        re.M | re.S).group(1)
    packages = [e for e in entries if e.kind == "package"]
    others = [e for e in entries if e.kind == "other"]
    by_id = {g["id"]: g for g in groups}
    out: list[str] = []
    w = out.append
    w("# Third-party notices")
    w("")
    w("<!-- Written by tools/notices/notices.py. Do not edit: run `python3 tools/notices/notices.py`. -->")
    w("")
    w(f"Stellarator {version} includes code and data that others wrote. This file lists them with their "
      "licenses: the Rust packages (crates) compiled into each thing Stellarator ships, and the other "
      "files that ship (fonts, icons, JavaScript, parts of the installers). Stellarator itself is under "
      "the MIT license (`LICENSE`).")
    w("")
    w("The desktop app shows this file in Settings > About > Third-party notices, and the web UI does "
      "the same. `stellarator-server notices` prints it. The Docker image has it at "
      "`/usr/share/doc/stellarator/THIRD-PARTY-NOTICES.md`; the installers put it next to the app "
      "(docs/desktop.md, \"Third-party notices\").")
    w("")
    w("## How this file is made")
    w("")
    w("- `tools/notices/notices.py` writes it from `Cargo.lock`, `app/Cargo.lock` and the files it "
      "names; CI fails when it is out of date. After a dependency change, run "
      "`python3 tools/notices/notices.py` and commit the result.")
    w("- The Cargo packages of each build below are those `cargo tree --edges normal,no-proc-macro "
      "--target <target>` lists. Build dependencies and procedural macros run only while the code "
      "compiles: they do not end up in a binary and are not listed. Stellarator's own crates are not "
      "listed.")
    w("- The desktop app's executable is the runner `nsh package` builds around `app/` (nsh 0.6.1). "
      "`app/packaging/runner` declares the same dependencies, so `app/Cargo.lock` pins them; the "
      "packaging jobs check the runner nsh built against this file.")
    w("- For each package: the license in its `Cargo.toml`, its authors, the copyright lines found in "
      "its license and notice files, and its license texts. The texts are every LICENSE, LICENCE, "
      "COPYING, NOTICE and COPYRIGHT file in the package, including those of the C code some packages "
      "bundle (QuickJS in `rquickjs-sys`, AWS-LC in `aws-lc-sys`, Oniguruma in `onig_sys`, zstd in "
      "`zstd-sys`, BoringSSL-derived code in `ring`), SQLite's notice from `libsqlite3-sys`, and the "
      "licenses of the syntax definitions `two-face` embeds. Files in tests, examples and benchmarks "
      "are not read; \"Files left out\" lists the others that are not.")
    w("- Each license text is printed once, under \"License texts\", with the packages that use it. A "
      "text that several files share is printed without its copyright lines; those lines are listed "
      "with each package. Apache-2.0 NOTICE files are printed whole.")
    w("- A package that ships no text of its license gets the standard text of that license, with its "
      "authors as the copyright holder; \"Standard and supplied texts\" lists those packages.")
    w("- Each Cargo package's source is at `https://crates.io/crates/<name>/<version>`.")
    w("- The Docker image is built on `debian:bookworm-slim`. The Debian packages in it keep their "
      "own notices in `/usr/share/doc/<package>/copyright`.")
    w("")
    w("## What ships")
    w("")
    w("| Artifact | Binary | Cargo packages it is built from | Target | Third-party Cargo packages |")
    w("| --- | --- | --- | --- | --- |")
    for b in BUILDS:
        name = b.artifact + (f" ({b.variant})" if b.variant else "")
        built_from = ", ".join(f"`{p}`" for p in b.packages)
        w(f"| {name} | {ARTIFACT_FILES[b.artifact]} | {built_from} | `{b.target}` | {len(sets[b])} |")
    w("")
    w(f"{len(packages)} Cargo packages in all, and {len(others)} other items.")
    w("")

    def entry_lines(e: Entry) -> None:
        w(f"### {e.title}")
        w("")
        w(f"- License: {esc(e.license)}")
        w(f"- Ships in: {', '.join(e.ships)}")
        if e.where:
            w(f"- Where: {esc(e.where)}")
        if e.source:
            w(f"- Source: <{e.source}>")
        if e.authors:
            w(f"- Authors: {esc(', '.join(e.authors))}")
        if e.copyright:
            w("- Copyright:")
            for line in e.copyright:
                w(f"  - {esc(line)}")
        if e.note:
            w(f"- Note: {esc(e.note)}")
        refs = []
        for n, label in sorted(e.refs, key=lambda r: (r[0], r[1])):
            anchor = slug(f"Text {n}: " + by_id[n]["title"])
            refs.append(f"[Text {n}](#{anchor}) (`{label}`)")
        w(f"- Texts: {', '.join(refs)}")
        w("")

    w("## Packages")
    w("")
    for e in packages:
        entry_lines(e)
    w("## Other third-party material")
    w("")
    for e in others:
        entry_lines(e)
    w("## Standard and supplied texts")
    w("")
    w("These packages ship no license text, or none for part of their license. The texts used for them:")
    w("")
    w("| Package | License | Text used |")
    w("| --- | --- | --- |")
    for e in packages:
        if e.fallback:
            w(f"| {e.title} | {esc(e.license)} | {esc(e.fallback)} |")
    w("")
    w("## Files left out")
    w("")
    w("License files in packages that are not part of what ships:")
    w("")
    for line in sorted(set(left_out)):
        w(f"- {line}")
    w("")
    w("## License texts")
    w("")
    for g in groups:
        w(f"### Text {g['id']}: {g['title']}")
        w("")
        users = []
        for e in g["users"]:
            if e.title not in users:
                users.append(e.title)
        w(f"Used by: {', '.join(esc(u) for u in users)}")
        w("")
        fence = fence_for(g["body"])
        w(fence + "text")
        w(g["body"])
        w(fence)
        w("")
    return "\n".join(out).rstrip("\n") + "\n"


def generate() -> tuple[str, dict]:
    entries, sets, left_out = collect()
    complete(entries)
    groups = arrange(entries)
    return render(entries, groups, sets, left_out), sets


# ---------------------------------------------------------------------------------- commands


def listed_packages(text: str) -> set[tuple[str, str]]:
    section = text.split("\n## Packages\n", 1)[1].split("\n## ", 1)[0]
    return {tuple(m.groups()) for m in re.finditer(r"^### (\S+) (\S+)$", section, re.M)}


def verify_runner(runner_dir: Path, target: str) -> int:
    kind = ("rust-linux" if "linux" in target else "rust-macos" if "apple" in target
            else "rust-windows" if "windows" in target else "rust-web" if "wasm32" in target else None)
    if not kind:
        die(f"no nsh runner for {target}")
    manifest = runner_dir / kind / "Cargo.toml"
    if not manifest.is_file():
        die(f"{manifest} does not exist: run `nsh package` first")
    name = re.search(r'^name = "([^"]+)"', manifest.read_text(), re.M).group(1)
    built = tree(runner_dir, (name,), target, locked=False)
    listed = listed_packages(OUT.read_text(encoding="utf-8"))
    missing = sorted(built - listed)
    print(f"The runner nsh built ({name}, {target}) links {len(built)} third-party crates.")
    if missing:
        print(f"::error::{len(missing)} of them are not in THIRD-PARTY-NOTICES.md:")
        for n, v in missing:
            print(f"  {n} {v}")
        print("The runner nsh generated (app/.nsh/rust) differs from app/packaging/runner/Cargo.toml, or "
              "nsh did not start from app/Cargo.lock. Copy the dependency lines of "
              f"app/.nsh/rust/{kind}/Cargo.toml into app/packaging/runner/Cargo.toml, then run "
              "`python3 tools/notices/notices.py` and commit both.")
        return 1
    print("All of them are in THIRD-PARTY-NOTICES.md.")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--check", action="store_true", help="fail when THIRD-PARTY-NOTICES.md is out of date")
    parser.add_argument("--list", action="store_true", help="print the packages of each build")
    parser.add_argument("--verify-runner", type=Path, metavar="DIR", help="nsh's generated workspace (app/.nsh/rust)")
    parser.add_argument("--target", help="with --verify-runner: the target nsh built for")
    args = parser.parse_args()
    if args.verify_runner:
        if not args.target:
            die("--verify-runner needs --target")
        return verify_runner(args.verify_runner, args.target)
    text, sets = generate()
    if args.list:
        for b, s in sets.items():
            print(f"{b.artifact} {b.variant} {b.target}: {len(s)}")
            for n, v in sorted(s):
                print(f"  {n} {v}")
        return 0
    if args.check:
        current = OUT.read_text(encoding="utf-8") if OUT.exists() else ""
        if current == text:
            print("THIRD-PARTY-NOTICES.md is up to date.")
            return 0
        diff = list(difflib.unified_diff(current.split("\n"), text.split("\n"), "THIRD-PARTY-NOTICES.md (committed)",
                                         "THIRD-PARTY-NOTICES.md (from the lock files)", lineterm="", n=1))
        print("::error file=THIRD-PARTY-NOTICES.md::THIRD-PARTY-NOTICES.md is out of date: the dependencies "
              "changed. Run `python3 tools/notices/notices.py` and commit THIRD-PARTY-NOTICES.md.")
        print("\n".join(diff[:200]))
        if len(diff) > 200:
            print(f"... {len(diff) - 200} more lines of difference")
        return 1
    OUT.write_text(text, encoding="utf-8", newline="\n")
    print(f"Wrote {OUT.relative_to(ROOT)}: {len(text.encode()):,} bytes.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
