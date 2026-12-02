#!/usr/bin/env python3
"""Write THIRD-PARTY-NOTICES.md: the licenses of the third-party code in what Stellarator ships.

    python3 tools/notices/notices.py           write THIRD-PARTY-NOTICES.md at the repository root
    python3 tools/notices/notices.py --check   exit 1 with a diff when the file is out of date (CI)
    python3 tools/notices/notices.py --list    print the packages of each artifact and target
    python3 tools/notices/notices.py --verify-runner app/.nsh/rust --target <triple> [--web-package DIR]
        after `nsh package`: exit 1 when the runner nsh built links other crates than app/Cargo.lock
        gives that target (app/packaging/runner), or when the web package nsh wrote holds a file
        WEB_PACKAGE does not name

The Cargo packages come from `cargo tree` and `cargo metadata`, run with --locked --offline on the
root workspace and on app/ (run `cargo fetch --locked` in both first). Their license texts are
read from the package sources cargo unpacked under ~/.cargo/registry. The other material that ships
(fonts, icons, JavaScript, the Rust standard library, the installers' own parts) is listed in OTHER
below, with license files kept in the repository. A write and --check also fail when a file that
ships from this repository (SHIPPED) is neither in an OTHER entry's `paths` nor in OWN.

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

# The AppImage runtime appimagetool puts at the start of the AppImage: type2-runtime's
# runtime-x86_64 of this release, pinned by build-appimage.sh (runtime_tag, runtime_sha256), which
# check_pins() compares with these. The libraries OTHER lists for it, and their versions, were read
# from the build files at this commit (src/runtime/Makefile `LIBS`, scripts/common/
# install-dependencies.sh, scripts/docker/Dockerfile: Alpine 3.21) and from the binary's strings;
# tools/notices/vendor/README.md says how. Another runtime means reading them again.
APPIMAGE_RUNTIME = {
    "tag": "20251108",
    "commit": "dd6cebedcbddde9c82f89b011e8e1d40b6e43868",
    "sha256": "2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d",
}
BUILD_APPIMAGE = "app/packaging/linux/build-appimage.sh"
# The source of the runtime and of libfuse (LGPL-2.1, linked statically into it), which
# release-nsh.yml attaches to each release beside the AppImage (LGPL-2.1 section 6).
RUNTIME_SOURCE = "Stellarator_<version>_AppImage-runtime-source.tar.gz"

# Material outside Cargo. `files` are license files in this repository (`notices`: printed whole,
# as NOTICE files are); `ships` names artifacts, or `ships_with` a Cargo package whose artifacts
# it shares; `paths` are the repository files it covers (globs; SHIPPED); `copyright`, when given,
# replaces the lines found in the files.
ALL_ARTIFACTS = ["Docker image", "macOS app", "Windows app", "Linux app", "web UI"]
OTHER = [
    {
        "name": "Rust standard library",
        "license": "(Apache-2.0 OR MIT) AND Unicode-3.0",
        "where": "std, core, alloc and the crates they link, compiled into every Rust program: the server, the mock, the app's executable and the WebAssembly module",
        "source": "https://github.com/rust-lang/rust/tree/master/library",
        "ships": ALL_ARTIFACTS,
        "notice": "The Rust toolchain that builds each binary keeps the full notice in share/doc/rust/COPYRIGHT-library.html; the code from LLVM in it is under Apache-2.0 WITH LLVM-exception, which asks for no notice in compiled programs.",
        "copyright": [
            "Copyright (c) The Rust Project Developers (see https://thanks.rust-lang.org)",
            "Copyright 1991-2024 Unicode, Inc (library/core/src/unicode)",
            "Copyright 2014 Alex Crichton (library/backtrace)",
            "Copyright 2019 The Crossbeam Project Developers (library/std/src/sync/mpmc)",
            "Copyright 2003-2019 University of Illinois at Urbana-Champaign (code from LLVM)",
            "Copyright (c) 2016-2018 The gimli Developers (addr2line)",
            "Copyright (C) Jonas Schievink <jonasschievink@gmail.com> (adler2)",
            "Copyright (c) 2014 Alex Crichton (cfg-if, dlmalloc, rustc-demangle)",
            "Copyright (c) 2015 The Rust Project Developers (gimli)",
            "Copyright (c) 2016 Amanieu d'Antras (hashbrown)",
            "Copyright (c) 2015 Andrew Gallant (memchr)",
            "Copyright 2013-2014 RAD Game Tools and Valve Software (miniz_oxide)",
            "Copyright 2010-2014 Rich Geldreich and Tenacious Software LLC (miniz_oxide)",
            "Copyright (c) 2017 Frommi (miniz_oxide)",
            "Copyright (c) 2017-2024 oyvindln (miniz_oxide)",
            "Copyright (c) 2015 The Gimli Developers (object)",
        ],
        "notices": ["tools/notices/vendor/rust/library-COPYRIGHT.txt"],
        "files": ["tools/notices/licenses/MIT.txt", "tools/notices/licenses/Apache-2.0.txt",
                  "tools/notices/licenses/Unicode-3.0.txt"],
    },
    {
        "name": "Inter (font)",
        "license": "OFL-1.1",
        "where": "app/assets/fonts/Inter-*.ttf, InterDisplay-SemiBold.ttf",
        "paths": ["app/assets/fonts/Inter-*.ttf", "app/assets/fonts/InterDisplay-*.ttf"],
        "source": "https://github.com/rsms/inter",
        "ships": ["macOS app", "Windows app", "Linux app", "web UI"],
        "files": ["app/assets/fonts/Inter-LICENSE.txt"],
    },
    {
        "name": "Roboto Mono (font)",
        "license": "OFL-1.1",
        "where": "app/assets/fonts/RobotoMono-Regular.ttf",
        "paths": ["app/assets/fonts/RobotoMono-*.ttf"],
        "source": "https://github.com/googlefonts/robotomono",
        "ships": ["macOS app", "Windows app", "Linux app", "web UI"],
        "files": ["app/assets/fonts/RobotoMono-LICENSE.txt"],
    },
    {
        "name": "Lucide (icons)",
        "license": "ISC AND MIT",
        "where": "app/assets/icons/*.svg",
        "paths": ["app/assets/icons/*.svg"],
        "source": "https://github.com/lucide-icons/lucide",
        "ships": ["macOS app", "Windows app", "Linux app", "web UI"],
        "files": ["app/assets/icons/LICENSE.txt"],
    },
    {
        "name": "acorn 8.19.0 (JavaScript)",
        "license": "MIT",
        "where": "crates/codemode/js/acorn.js (see crates/codemode/js/NOTICE.md)",
        "paths": ["crates/codemode/js/acorn.js"],
        "source": "https://github.com/acornjs/acorn",
        "ships": ["Docker image", "macOS app", "Windows app", "Linux app"],
        "files": ["crates/codemode/js/LICENSE-acorn"],
    },
    {
        "name": "Cloudflare Code Mode 0.5.6 (JavaScript, modified)",
        "license": "MIT",
        "where": "crates/codemode/js/cloudflare-codemode.js, cloudflare-runtime.js (see crates/codemode/js/NOTICE.md)",
        "paths": ["crates/codemode/js/cloudflare-codemode.js", "crates/codemode/js/cloudflare-runtime.js"],
        "source": "https://github.com/cloudflare/agents",
        "ships": ["Docker image", "macOS app", "Windows app", "Linux app"],
        "files": ["crates/codemode/js/LICENSE-cloudflare"],
    },
    {
        "name": "V8 (JSON error messages, rewritten in JavaScript)",
        "license": "BSD-3-Clause",
        "where": "crates/codemode/js/v8-json.js (see crates/codemode/js/NOTICE.md)",
        "paths": ["crates/codemode/js/v8-json.js"],
        "source": "https://v8.dev",
        "ships": ["Docker image", "macOS app", "Windows app", "Linux app"],
        "files": ["crates/codemode/js/LICENSE-v8"],
    },
    {
        "name": "OpenAI Codex CLI (Seatbelt profile, modified)",
        "license": "Apache-2.0",
        "where": "crates/shell/src/macos/profile.sbpl and the network rules in crates/shell/src/macos/mod.rs (see crates/shell/NOTICE.md)",
        "paths": ["crates/shell/src/macos/profile.sbpl"],
        "source": "https://github.com/openai/codex",
        "ships": ["macOS app"],
        "notice": "Codex's NOTICE file reads: \"OpenAI Codex, Copyright 2025 OpenAI\".",
        "files": ["crates/shell/LICENSE-codex"],
    },
    {
        "name": "KaTeX font metrics and symbols (in ratex-font)",
        "license": "MIT",
        "where": "ratex-font's src/data/metrics_data.rs and symbols_data.rs, generated from KaTeX's fontMetricsData.js and symbols.ts",
        "source": "https://github.com/KaTeX/KaTeX",
        "ships_with": "ratex-font",
        "files": ["tools/notices/vendor/katex/KaTeX-LICENSE"],
    },
    {
        "name": "mhchem 3.3.0 (in ratex-parser)",
        "license": "Apache-2.0 AND MIT",
        "where": "ratex-parser's src/mhchem (the `\\ce` and `\\pu` commands): a port to Rust of KaTeX's mhchem (contrib/mhchem/mhchem.js), with data/machines.json and data/patterns_regex.json generated from it",
        "source": "https://github.com/KaTeX/KaTeX",
        "ships_with": "ratex-parser",
        "copyright": [
            "Copyright (c) 2011-2015 The MathJax Consortium",
            "Copyright (c) 2015-2018 Martin Hensel",
            "Copyright (c) 2013-2020 Khan Academy and other contributors (KaTeX's changes, MIT)",
        ],
        "notices": ["tools/notices/vendor/katex/mhchem-NOTICE.txt"],
        "files": ["tools/notices/licenses/Apache-2.0.txt", "tools/notices/vendor/katex/KaTeX-LICENSE"],
    },
    {
        "name": f"AppImage runtime (type2-runtime {APPIMAGE_RUNTIME['tag']})",
        "license": "MIT",
        "where": f"the start of the AppImage file: runtime-x86_64 of type2-runtime's release {APPIMAGE_RUNTIME['tag']} (commit {APPIMAGE_RUNTIME['commit'][:7]}), which {BUILD_APPIMAGE} downloads, checks and gives appimagetool",
        "source": f"https://github.com/AppImage/type2-runtime/tree/{APPIMAGE_RUNTIME['tag']}",
        "ships": ["Linux AppImage"],
        "files": ["tools/notices/vendor/appimage/runtime-LICENSE"],
    },
    {
        "name": "musl libc 1.2.5 (in the AppImage runtime)",
        "license": "MIT",
        "where": "linked statically into the AppImage runtime (Alpine 3.21's musl)",
        "source": "https://musl.libc.org",
        "ships": ["Linux AppImage"],
        "files": ["tools/notices/vendor/appimage/musl-COPYRIGHT"],
    },
    {
        "name": "libfuse 3.15.0 (in the AppImage runtime, modified)",
        "license": "LGPL-2.1",
        "where": "linked statically into the AppImage runtime: built from fuse-3.15.0.tar.xz with type2-runtime's patch patches/libfuse/mount.c.diff",
        "source": "https://github.com/libfuse/libfuse/releases/tag/fuse-3.15.0",
        "ships": ["Linux AppImage"],
        "copyright": [
            "Copyright (C) 2001-2007 Miklos Szeredi <miklos@szeredi.hu>",
            "Copyright (C) 2001-2008 Miklos Szeredi <miklos@szeredi.hu>",
            "Copyright (C) 2007 Miklos Szeredi <miklos@szeredi.hu>",
            "Copyright (C) 2010 Miklos Szeredi <miklos@szeredi.hu>",
            "Copyright (C) 2008-2009 SUSE Linux Products GmbH",
            "Copyright (C) 2008-2009 Tejun Heo <tj@kernel.org>",
            "Copyright (C) 2019 Red Hat, Inc.",
            "Copyright (C) 2023 Giulio Benetti <giulio.benetti@benettiengineering.com>",
        ],
        "notice": (f"Each release of Stellarator on GitHub carries, beside the AppImage, {RUNTIME_SOURCE}: "
                   "the source of libfuse 3.15.0 (fuse-3.15.0.tar.xz as published) and the source of the "
                   f"runtime at type2-runtime's tag {APPIMAGE_RUNTIME['tag']} (commit {APPIMAGE_RUNTIME['commit']}), "
                   "whose scripts apply the patch and build the runtime again, with a changed libfuse if you "
                   "like. The copyright lines are those of libfuse's lib/ and include/ files."),
        "files": ["tools/notices/vendor/appimage/libfuse-LGPL2.txt"],
    },
    {
        "name": "squashfuse 0.5.2 (in the AppImage runtime)",
        "license": "BSD-2-Clause",
        "where": "linked statically into the AppImage runtime",
        "source": "https://github.com/vasi/squashfuse",
        "ships": ["Linux AppImage"],
        "files": ["tools/notices/vendor/appimage/squashfuse-LICENSE"],
    },
    {
        "name": "zstd 1.5.6 (in the AppImage runtime)",
        "license": "BSD-3-Clause",
        "where": "linked statically into the AppImage runtime (Alpine 3.21's zstd-static)",
        "source": "https://github.com/facebook/zstd",
        "ships": ["Linux AppImage"],
        "files": ["tools/notices/vendor/appimage/zstd-LICENSE"],
    },
    {
        "name": "zlib 1.3.1 (in the AppImage runtime)",
        "license": "Zlib",
        "where": "linked statically into the AppImage runtime (Alpine 3.21's zlib-static)",
        "source": "https://zlib.net",
        "ships": ["Linux AppImage"],
        "files": ["tools/notices/vendor/appimage/zlib-LICENSE"],
    },
    {
        "name": "mimalloc 2.1.7 (in the AppImage runtime)",
        "license": "MIT",
        "where": "linked statically into the AppImage runtime (Alpine 3.21's mimalloc2)",
        "source": "https://github.com/microsoft/mimalloc",
        "ships": ["Linux AppImage"],
        "files": ["tools/notices/vendor/appimage/mimalloc-LICENSE"],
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

# Files that ship from this repository outside Cargo's packages: each must be in an OTHER entry's
# `paths` or in OWN, so a new font, icon set or script cannot ship without a notice. SHIPPED adds
# the targets of include_str!/include_bytes! in the shipped crates' sources (`include_targets`).
SHIPPED = ["app/assets/**", "crates/*/js/**"]
SHIPPED_SOURCES = ["crates/*/src/**/*.rs", "app/src/**/*.rs"]
# Stellarator's own files, and the license and notice files themselves.
OWN = [
    "app/assets/mark.svg", "app/assets/icon-192.png", "app/theme.json", "LICENSE",
    "app/assets/fonts/*-LICENSE.txt", "app/assets/icons/LICENSE.txt",
    "crates/codemode/js/LICENSE-*", "crates/codemode/js/NOTICE.md",
    # Written for Stellarator (crates/codemode/js/NOTICE.md says so for each).
    "crates/codemode/js/stellarator.js", "crates/codemode/js/sandbox.js", "crates/codemode/js/repl.js",
    "crates/codemode/js/workers-globals.js",
]

# The files `nsh package --target web` writes (nsh 0.6.1), with the content hash in their names
# left out (`nsh.1a2b3c4d5e.js` is `nsh.js`), and whose they are. --verify-runner --web-package
# fails on a file none of these names.
WEB_PACKAGE = [
    ("index.html", "Stellarator's page, written by nsh from app/nsh.json"),
    ("manifest.webmanifest", "Stellarator's web app manifest, written by nsh"),
    ("icons/*.png", "Stellarator's icon (app/icons/icon.png) in four sizes"),
    ("nsh.wasm", "the WebAssembly module: the Cargo packages of the web UI"),
    ("nsh.js", "nsh-platform-web"),
    ("nsh-start.js", "nsh-platform-web"),
    ("nsh-prefetch.js", "nsh-platform-web"),
    ("nsh-page.css", "nsh-platform-web"),
    ("browser/*.js", "nsh-platform-web, with buffer, base64-js, ieee754 and path-browserify (browser/LICENSES.txt)"),
    ("browser/LICENSES.txt", "nsh-platform-web"),
    ("nsh-emoji.bin", "nsh-base (emojibase-data and CLDR, in nsh-base's emoji.LICENSE.txt)"),
    ("nsh-syntaxes.bin", "two-face (its syntax definitions)"),
    ("assets/@stellarator-app/*", "app/assets (SHIPPED)"),
    ("assets/@stellarator-app/**/*", "app/assets (SHIPPED)"),
]

# Packages that ship in more artifacts than cargo tree shows: (package, with, artifact, why).
EXTRA_SHIPS = [
    ("two-face", "nsh-base", "web UI",
     "nsh-base loads two-face's syntax definitions in the browser from nsh-syntaxes.bin, a copy of "
     "two-face's dump that `nsh package --target web` puts beside the WebAssembly module"),
]

# License files in a package that are not part of what ships, and why. (package, path prefix).
LEFT_OUT = [
    ("libsqlite3-sys", "sqlcipher/", "SQLCipher is built only with the `bundled-sqlcipher` feature; Stellarator builds SQLite (`bundled`)."),
    ("rquickjs-sys", "vendor/wasi-libc/", "wasi-libc is built only for WebAssembly; QuickJS ships in the server, which is built for Linux, macOS and Windows."),
    ("zstd-sys", "zstd/COPYING", "zstd is dual-licensed, BSD or GPL-2.0; it is used under the BSD license (zstd/LICENSE)."),
]
# Directories whose files are not compiled into anything: tests, benchmarks, examples, fuzzing.
SKIP_DIR = re.compile(r"(^|[-_.])(tests?|testdata|benches|examples|fuzz)($|[-_.])|^\.github$|^\.git$|^target$", re.I)

# License files a package needs and does not ship, from its upstream: the repository it names, at
# the commit it was published from (`.cargo_vcs_info.json` in the package; complete() fails when
# another version of the package comes from another commit), copied unmodified into
# tools/notices/vendor/crates/ (README.md there lists them). Matched by package name; a NOTICE file
# is printed whole. (pattern, files, repository, commit, which files)
UPSTREAM = [
    (r"alloc-stdlib", ["crates/alloc-stdlib/LICENSE"], "github.com/dropbox/rust-alloc-no-stdlib", "ae42d22", "LICENSE"),
    (r"objc2", ["crates/objc2/LICENSE.md"], "github.com/madsmtm/objc2", "d7d2fa2", "LICENSE.md"),
    (r"objc2-encode", ["crates/objc2/LICENSE.md"], "github.com/madsmtm/objc2", "8d214f5", "LICENSE.md"),
    (r"block2", ["crates/objc2/LICENSE.md"], "github.com/madsmtm/objc2", "b4167b5", "LICENSE.md"),
    (r"dispatch2", ["crates/objc2/LICENSE.md"], "github.com/madsmtm/objc2", "8852b42", "LICENSE.md"),
    (r"objc2-[a-z-]+", ["crates/objc2/LICENSE.md"], "github.com/madsmtm/objc2", "7b1abfd", "LICENSE.md"),
    (r"gpu-descriptor", ["crates/gpu-descriptor/COPYING", "crates/gpu-descriptor/license-MIT"],
     "github.com/zakarumych/gpu-descriptor", "bb28b4e", "COPYING and license/MIT"),
    (r"gpu-descriptor-types", ["crates/gpu-descriptor/COPYING", "crates/gpu-descriptor/license-MIT"],
     "github.com/zakarumych/gpu-descriptor", "9f2fb95", "COPYING and license/MIT"),
    (r"profiling", ["crates/profiling/LICENSE-MIT"], "github.com/aclysma/profiling", "8271551", "LICENSE-MIT"),
    (r"ratex-[a-z]+", ["crates/ratex/LICENSE"], "github.com/erweixin/RaTeX", "9085bdd", "LICENSE"),
    (r"rquickjs-(core|sys)", ["crates/rquickjs/LICENSE"], "github.com/DelSkayn/rquickjs", "d7ef5ee", "LICENSE"),
    (r"rust-i18n-support", ["crates/rust-i18n/LICENSE"], "github.com/longbridge/rust-i18n", "5f3ea5b", "LICENSE"),
    (r"taffy", ["crates/taffy/LICENSE"], "github.com/DioxusLabs/taffy", "0064bd5", "LICENSE"),
    (r"thrift", ["crates/thrift/NOTICE"], "github.com/apache/thrift", "60655d2", "NOTICE"),
    (r"wuff", ["crates/wuff/LICENSE"], "github.com/nicoburns/wuff", "0bb77cb", "LICENSE"),
]
# (pattern, files, why, commit the package must come from or None)
SUPPLIED = [
    (re.compile(r"^nsh-"), ["tools/notices/vendor/nsh-LICENSE-APACHE"],
     "nsh's crates ship no license file: this is LICENSE-APACHE of the nsh 0.6.1 distribution.", None),
    *[(re.compile(f"^{pattern}$"), [f"tools/notices/vendor/{f}" for f in files],
       f"No license file of its own in the package: {which} of {repo} at commit {commit}, which it was "
       "published from.", commit)
      for pattern, files, repo, commit, which in UPSTREAM],
]
# Licenses that ask for no copyright notice: a standard text of one is printed without a holder.
NO_NOTICE = {"CC0-1.0", "Unlicense", "MIT-0", "0BSD"}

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


def tree(workspace: Path, packages: tuple[str, ...], target: str, locked: bool = True,
         offline: bool = True) -> set[tuple[str, str]]:
    """The third-party packages compiled into `packages` for `target`: normal dependencies only,
    without procedural macros (they run in the compiler) and without path packages (Stellarator's).
    `locked`: the lock file as it is (this repository's), offline unless `offline` is False;
    otherwise as cargo finds it (nsh's generated workspace, after `nsh package`)."""
    args = ["tree", "--edges", "normal,no-proc-macro", "--target", target, "--prefix", "none", "--format", "{p}"]
    if locked:
        args += ["--locked"] + (["--offline"] if offline else [])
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


# A license's title before its copyright line, on one line: "MIT License Copyright (c) 2025 ...".
TITLE_THEN_COPYRIGHT = re.compile(r"^(?:the\s+)?[\w.-]+(?:\s+[\w.-]+){0,3}\s+licen[cs]e\s+(?=copyright\s*(?:\(c\)|©)\s*\d)", re.I)


def copyright_line(line: str) -> str | None:
    """`line` as a copyright line (without comment marks), or None when it is not one."""
    s = line.strip().lstrip("#/*;!%>-").strip()
    s = TITLE_THEN_COPYRIGHT.sub("", s, count=1)
    if len(s) > 300 or not COPYRIGHT_START.match(s) or NOT_A_HOLDER.match(s) or TEMPLATE.search(s):
        return None
    return re.sub(r"\s+", " ", s)


def copyright_spans(text: str) -> list[tuple[int, int, str]]:
    """The copyright lines of a text as (first line, last line, the statement): a statement whose
    parenthesis is still open goes on over the next lines (up to three, never past a blank one),
    as "Copyright (c) 2015-2020 the fiat-crypto authors (see" does."""
    lines = text.split("\n")
    spans = []
    i = 0
    while i < len(lines):
        c = copyright_line(lines[i])
        if c is None:
            i += 1
            continue
        j = i
        while c.count("(") > c.count(")") and j + 1 < len(lines) and j - i < 3:
            more = lines[j + 1].strip().lstrip("#/*;!%>-").strip()
            if not more:
                break
            c = f"{c} {more}"
            j += 1
        spans.append((i, j, re.sub(r"\s+", " ", c)))
        i = j + 1
    return spans


def copyright_lines(text: str) -> list[str]:
    return [c for _, _, c in copyright_spans(text)]


def is_template_copyright(line: str) -> bool:
    s = line.strip().lstrip("#/*;!%>-").strip()
    return bool(COPYRIGHT_START.match(s) and TEMPLATE.search(s))


def strip_copyright(text: str) -> str:
    """The text without its copyright lines (filled in or template)."""
    drop = {n for start, end, _ in copyright_spans(text) for n in range(start, end + 1)}
    kept: list[str] = []
    for n, line in enumerate(text.split("\n")):
        if n in drop or is_template_copyright(line):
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
    own: bool = True  # the package's own license: at its top, in LICENSES/, or its `license-file`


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
    fixed_copyright: list[str] | None = None  # OTHER's `copyright`: instead of the files' lines
    holders: list[str] = field(default_factory=list)  # for a standard text, when no file names one
    root: Path | None = None  # a package's unpacked source
    repository: str = ""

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
    license_file = Path(pkg["license_file"]).as_posix() if pkg.get("license_file") else None
    for rel in sorted(paths, key=lambda p: p.as_posix()):
        label = rel.as_posix()
        skip = next((why for pkg_name, prefix, why in LEFT_OUT if pkg_name == name and label.startswith(prefix)), None)
        if skip:
            left_out.append(f"`{name}` {pkg['version']}: `{label}`. {skip}")
            continue
        text = read_text(root / rel)
        if not text:
            continue
        # A license file deeper in the package is that of code it bundles (QuickJS in
        # rquickjs-sys), not the package's own.
        own = len(rel.parts) == 1 or rel.parts[0].upper() == "LICENSES" or label == license_file
        files.append(TextFile(label, text, notice=bool(re.search(r"notice", rel.name, re.I)), own=own))
    for path, start, end in EXTRACTS.get(name, []):
        lines = read_text(root / path).split("\n")
        i = next(n for n, line in enumerate(lines) if re.search(start, line))
        j = next(n for n, line in enumerate(lines) if n >= i and re.search(end, line))
        body = "\n".join(re.sub(r"^\*\*\s?", "", line) for line in lines[i:j + 1])
        files.append(TextFile(f"{path}: notice", clean(body), notice=True, own=False))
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
        out.append(TextFile(f"{TWO_FACE_ACKS}: {path}", clean(text), own=False))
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
    extra_notes: dict[tuple[str, str], str] = {}
    for name, with_, artifact, why in EXTRA_SHIPS:
        builds = {b for key, bs in where.items() if key[0] == with_ for b in bs if b.artifact == artifact}
        for key in where:
            if key[0] == name and builds - where[key]:
                where[key] |= builds
                extra_notes[key] = f"Also in the {artifact}, which cargo tree does not show: {why}."
    left_out: list[str] = []
    entries = []
    for key in sorted(where):
        pkg = meta[key]
        files = package_files(pkg, left_out)
        e = Entry("package", key[0], key[1], (pkg.get("license") or "").strip(), ships_label(where[key]), files,
                  authors=[squash(a) for a in pkg.get("authors") or []], note=extra_notes.get(key, ""),
                  root=Path(pkg["manifest_path"]).parent, repository=(pkg.get("repository") or "").strip())
        if not e.license:
            die(f"{key[0]} {key[1]} declares no license in its Cargo.toml: add it to SUPPLIED or EXTRACTS")
        entries.append(e)
    for o in OTHER:
        files = [TextFile(Path(f).name, read_text(ROOT / f), notice=True) for f in o.get("notices", [])]
        for f in o["files"]:
            path = ROOT / f
            standard = path.parent == HERE / "licenses"
            files.append(TextFile(f"standard {path.stem} text" if standard else path.name, read_text(path),
                                  standard=path.stem if standard else ""))
        if "ships_with" in o:
            builds = {b for key, bs in where.items() if key[0] == o["ships_with"] for b in bs}
            if not builds:
                die(f"OTHER {o['name']!r}: ships_with names {o['ships_with']}, which no build has")
            ships = ships_label(builds)
        else:
            ships = list(o["ships"])
        entries.append(Entry("other", o["name"], "", o["license"], ships, files, source=o["source"],
                             where=o["where"], note=o.get("notice", ""), fixed_copyright=o.get("copyright")))
    return entries, sets, left_out


def source_copyright(root: Path | None, limit: int = 8) -> list[str]:
    """The copyright lines in the comments at the top of a package's Rust sources (src/)."""
    found: list[str] = []
    if root is None or not (root / "src").is_dir():
        return found
    for path in sorted((root / "src").rglob("*.rs")):
        try:
            head = read_text(path).split("\n")[:30]
        except OSError:
            continue
        comments = "\n".join(line for line in head if re.match(r"\s*(//|/\*|\*)", line))
        for c in copyright_lines(comments):
            if c not in found:
                found.append(c)
        if len(found) >= limit:
            break
    return found[:limit]


def complete(entries: list[Entry]) -> None:
    """Give each package the texts its license needs: the package's own license files count; then
    supplied ones (its upstream's); then the standard texts, with a copyright holder found in this
    order: the copyright lines of its own and supplied files, of its source files' headers, its
    authors, its repository. None for a license that asks for no notice (NO_NOTICE)."""
    for e in entries:
        if e.kind != "package":
            continue
        expression = parse_expression(e.license)
        covered = {lid for f in e.files if f.own for lid in detect(f.text)}
        supplied = next(((paths, why, commit) for pattern, paths, why, commit in SUPPLIED if pattern.search(e.name)), None)
        notes: list[str] = []
        if supplied and needed(expression, covered):
            vcs = (e.root / ".cargo_vcs_info.json") if e.root else None
            if supplied[2] and vcs and vcs.is_file():
                sha = json.loads(vcs.read_text())["git"]["sha1"]
                if not sha.startswith(supplied[2]):
                    die(f"{e.title} was published from commit {sha[:7]} of its repository, not {supplied[2]}: "
                        "read its license files there and update UPSTREAM in tools/notices/notices.py")
            for path in supplied[0]:
                name = Path(path).name
                e.files.append(TextFile(name, read_text(ROOT / path), notice=bool(re.search(r"notice", name, re.I))))
                covered |= set(detect(e.files[-1].text))
            notes.append(supplied[1])
        missing = needed(expression, covered)
        if missing:
            for lid in missing:
                path = HERE / "licenses" / f"{lid}.txt"
                if not path.is_file():
                    die(f"{e.title} ({e.license}) ships no {lid} text: add tools/notices/licenses/{lid}.txt")
                e.files.append(TextFile(f"standard {lid} text", read_text(path), standard=lid))
            which = ", ".join(missing)
            head = f"No {which} text in the package: the standard text"
            own_lines = [c for f in e.files if f.own for c in copyright_lines(f.text)]
            if all(lid in NO_NOTICE for lid in missing) and not own_lines:
                notes.append(f"{head}; the license asks for no copyright notice.")
            elif own_lines:
                notes.append(f"{head}, with the copyright lines of {'those files' if supplied else 'its license files'}.")
            elif headers := source_copyright(e.root):
                e.holders = headers
                notes.append(f"{head}, with the copyright lines of its source files' headers.")
            elif e.authors:
                e.holders = [f"Copyright (c) {', '.join(e.authors)}"]
                notes.append(f"{head}, with its authors (Cargo.toml) as the copyright holder: neither the package "
                             "nor its source files name one.")
            else:
                repo = re.sub(r"^https?://|\.git$|/$", "", e.repository)
                e.holders = [f"Copyright (c) the authors of {repo or e.name}"]
                notes.append(f"{head}, with the authors of its {'repository' if repo else 'package'} as the copyright "
                             "holder: neither the package, its source files nor its Cargo.toml name one.")
        e.fallback = " ".join(notes)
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
            for c in copyright_lines(f.text) if e.fixed_copyright is None else []:
                if c not in lines:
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
        if e.fixed_copyright is not None:
            lines = list(e.fixed_copyright)
        elif not lines:
            lines = list(e.holders)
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
      "licenses: the Rust packages (crates) compiled into each thing Stellarator ships, the Rust standard "
      "library, and the other files that ship (fonts, icons, JavaScript, parts of the installers). "
      "Stellarator itself is under the MIT license (`LICENSE`).")
    w("")
    w("The desktop app shows this file in Settings > About > Licenses, and the web UI does "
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
      "packaging jobs check that the runner nsh built links the same crates.")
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
    w("- A package that ships no text of its license gets the license files of its repository at the "
      "commit it was published from, where they exist (kept in `tools/notices/vendor/crates`), and "
      "otherwise the standard text of that license. The copyright holder printed with a standard text "
      "comes from the package's license files, else from its source files' headers, else from its "
      "authors, else its repository; none for a license that asks for no notice (CC0-1.0, Unlicense, "
      "MIT-0, 0BSD). \"Standard and supplied texts\" lists those packages and says which.")
    w("- Each Cargo package's source is at `https://crates.io/crates/<name>/<version>`.")
    w("- The AppImage starts with the AppImage runtime, pinned to one release of type2-runtime; "
      "\"Other third-party material\" lists it and the libraries it links, which were read from its "
      "build files and its binary. Each release carries the source of the runtime and of libfuse "
      f"beside the AppImage ({RUNTIME_SOURCE}).")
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
    w("The server in the Docker image embeds the web UI (the WebAssembly module and the files of "
      "the web package), so the web UI's packages and files are in the image too.")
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
    check_pins()
    entries, sets, left_out = collect()
    complete(entries)
    groups = arrange(entries)
    return render(entries, groups, sets, left_out), sets


# ---------------------------------------------------------------------------------- commands


def glob_match(path: str, pattern: str) -> bool:
    """`path` (relative, with /) matches `pattern`: `*` within a name, `**` across folders."""
    out = ""
    i = 0
    while i < len(pattern):
        if pattern.startswith("**/", i):
            out, i = out + "(?:.*/)?", i + 3
        elif pattern.startswith("**", i):
            out, i = out + ".*", i + 2
        elif pattern[i] == "*":
            out, i = out + "[^/]*", i + 1
        elif pattern[i] == "?":
            out, i = out + "[^/]", i + 1
        else:
            out, i = out + re.escape(pattern[i]), i + 1
    return re.fullmatch(out, path) is not None


def check_pins() -> None:
    """The AppImage runtime build-appimage.sh downloads is the one OTHER describes."""
    script = (ROOT / BUILD_APPIMAGE).read_text()
    pinned = {key: (m.group(1) if (m := re.search(rf"^runtime_{key}=(\S+)$", script, re.M)) else None)
              for key in ("tag", "sha256")}
    if pinned != {"tag": APPIMAGE_RUNTIME["tag"], "sha256": APPIMAGE_RUNTIME["sha256"]}:
        die(f"{BUILD_APPIMAGE} pins the AppImage runtime {pinned['tag']} ({pinned['sha256']}), and notices.py "
            f"describes {APPIMAGE_RUNTIME['tag']} ({APPIMAGE_RUNTIME['sha256']}). Read what the new runtime links "
            "(tools/notices/vendor/README.md), update APPIMAGE_RUNTIME and OTHER, and write the file again.")


INCLUDE = re.compile(r'include_(?:str|bytes)!\(\s*"([^"]+)"\s*\)')


def tracked_files() -> list[str]:
    """The repository's files (git's list; every file under ROOT without git)."""
    try:
        out = subprocess.run(["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"], cwd=ROOT,
                             capture_output=True, check=True).stdout
        return [f for f in out.decode("utf-8").split("\0") if f]
    except (OSError, subprocess.CalledProcessError):
        return [p.relative_to(ROOT).as_posix() for p in ROOT.rglob("*") if p.is_file() and ".git" not in p.parts]


def unlisted_shipped_files() -> list[str]:
    """Files that ship from this repository (SHIPPED, and what the shipped sources include) that no
    OTHER entry's `paths` and no OWN pattern covers."""
    files = tracked_files()
    shipped = {f for f in files if any(glob_match(f, g) for g in SHIPPED)}
    root = ROOT.resolve()
    for src in (f for f in files if any(glob_match(f, g) for g in SHIPPED_SOURCES)):
        for m in INCLUDE.finditer((ROOT / src).read_text(encoding="utf-8", errors="replace")):
            target = ((ROOT / src).parent / m.group(1)).resolve()
            if target.is_file() and root in target.parents:
                shipped.add(target.relative_to(root).as_posix())
    covered = OWN + [g for o in OTHER for g in o.get("paths", []) + o["files"] + o.get("notices", [])]
    return sorted(f for f in shipped if not any(glob_match(f, g) for g in covered))


WEB_HASH = re.compile(r"\.[0-9a-f]{10}(?=[./]|$)")


def unknown_web_files(package: Path) -> list[str]:
    """Files of the web package that WEB_PACKAGE does not name, and app files that are not in
    app/assets."""
    unknown = []
    for path in sorted(p for p in package.rglob("*") if p.is_file()):
        rel = path.relative_to(package).as_posix()
        name = WEB_HASH.sub("", re.sub(r"\.(br|gz)$", "", rel))
        if not any(glob_match(name, pattern) for pattern, _ in WEB_PACKAGE):
            unknown.append(f"{rel} (read as {name}): not in WEB_PACKAGE")
        elif name.startswith("assets/@stellarator-app/") and not (ROOT / "app/assets" / name.split("/", 2)[2]).is_file():
            unknown.append(f"{rel}: no app/assets/{name.split('/', 2)[2]} in the repository")
    return unknown


def verify_runner(runner_dir: Path, target: str, web_package: Path | None = None) -> int:
    kind = ("rust-linux" if "linux" in target else "rust-macos" if "apple" in target
            else "rust-windows" if "windows" in target else "rust-web" if "wasm32" in target else None)
    if not kind:
        die(f"no nsh runner for {target}")
    manifest = runner_dir / kind / "Cargo.toml"
    if not manifest.is_file():
        die(f"{manifest} does not exist: run `nsh package` first")
    name = re.search(r'^name = "([^"]+)"', manifest.read_text(), re.M).group(1)
    built = tree(runner_dir, (name,), target, locked=False)
    # What THIRD-PARTY-NOTICES.md lists for this target: app/packaging/runner, from app/Cargo.lock
    # (CI's `notices` job checks the file against the lock file).
    expected = tree(ROOT / "app", (RUNNER,), target, offline=False)
    print(f"The runner nsh built ({name}, {target}) links {len(built)} third-party crates; app/packaging/runner "
          f"links {len(expected)} with app/Cargo.lock.")
    failed = False
    extra, gone = sorted(built - expected), sorted(expected - built)
    if extra or gone:
        failed = True
        print(f"::error::The runner nsh built for {target} and app/packaging/runner differ, so the \"Ships in\" "
              "lines of THIRD-PARTY-NOTICES.md are wrong for it:")
        for n, v in extra:
            print(f"  built, not in app/packaging/runner: {n} {v}")
        for n, v in gone:
            print(f"  in app/packaging/runner, not built: {n} {v}")
        print("The runner nsh generated (app/.nsh/rust) differs from app/packaging/runner/Cargo.toml, or "
              "nsh did not start from app/Cargo.lock. Copy the dependency lines of "
              f"app/.nsh/rust/{kind}/Cargo.toml into app/packaging/runner/Cargo.toml, then run "
              "`python3 tools/notices/notices.py` and commit both.")
    else:
        print("They are the same crates.")
    if web_package is not None:
        unknown = unknown_web_files(web_package)
        if unknown:
            failed = True
            print(f"::error::The web package holds files THIRD-PARTY-NOTICES.md does not account for:")
            for line in unknown:
                print(f"  {line}")
            print("Find whose each file is, add it to WEB_PACKAGE in tools/notices/notices.py (and its "
                  "license to OTHER if it is new), then write the file again.")
        else:
            print(f"Every file of the web package ({web_package}) is in WEB_PACKAGE.")
    return 1 if failed else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--check", action="store_true", help="fail when THIRD-PARTY-NOTICES.md is out of date")
    parser.add_argument("--list", action="store_true", help="print the packages of each build")
    parser.add_argument("--verify-runner", type=Path, metavar="DIR", help="nsh's generated workspace (app/.nsh/rust)")
    parser.add_argument("--target", help="with --verify-runner: the target nsh built for")
    parser.add_argument("--web-package", type=Path, metavar="DIR",
                        help="with --verify-runner for wasm32: the web package nsh wrote (app/.nsh/out/Stellarator)")
    args = parser.parse_args()
    if args.verify_runner:
        if not args.target:
            die("--verify-runner needs --target")
        return verify_runner(args.verify_runner, args.target, args.web_package)
    text, sets = generate()
    if args.list:
        for b, s in sets.items():
            print(f"{b.artifact} {b.variant} {b.target}: {len(s)}")
            for n, v in sorted(s):
                print(f"  {n} {v}")
        return 0
    unlisted = unlisted_shipped_files()
    if unlisted:
        print("::error::These files ship from the repository, and no entry of OTHER (`paths`) or OWN in "
              "tools/notices/notices.py covers them:")
        for f in unlisted:
            print(f"  {f}")
        print("Add each to the entry of the third-party work it comes from (with its license file), or to "
              "OWN if it is Stellarator's, then write the file again.")
        return 1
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
