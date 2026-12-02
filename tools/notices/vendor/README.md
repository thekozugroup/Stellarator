# License files of material outside Cargo

`tools/notices/notices.py` prints these in THIRD-PARTY-NOTICES.md. They are the license files of
things that ship but whose license is not in this repository's source or in the crates cargo
unpacks: parts the installers add, the Rust standard library, data that crates took from other
projects, and the license files of crates that publish none. Copied unmodified, on 2026-12-01 and
2026-12-02, except the two files marked "extract".

| File | What ships | From |
| --- | --- | --- |
| `nsh-LICENSE-APACHE` | nsh's crates (`nsh-*`), in the app and the web UI | `LICENSE-APACHE` of the nsh 0.6.1 distribution (`~/.nsh` after `curl -fsSL https://nsh.dev/install.sh \| sh`) |
| `appimage/runtime-LICENSE` | The AppImage runtime, at the start of the AppImage | type2-runtime at tag `20251108`, `LICENSE` |
| `appimage/musl-COPYRIGHT` | musl libc 1.2.5, linked statically into that runtime | musl's `COPYRIGHT` at tag `v1.2.5` (git.musl-libc.org/cgit/musl, mirrored at github.com/kraj/musl) |
| `appimage/libfuse-LGPL2.txt` | libfuse 3.15.0, linked statically into that runtime | `LGPL2.txt` of fuse-3.15.0.tar.xz |
| `appimage/squashfuse-LICENSE` | squashfuse 0.5.2, linked statically into that runtime | github.com/vasi/squashfuse at tag `0.5.2`, `LICENSE` |
| `appimage/zstd-LICENSE` | zstd 1.5.6, linked statically into that runtime | github.com/facebook/zstd at tag `v1.5.6`, `LICENSE` |
| `appimage/zlib-LICENSE` | zlib 1.3.1, linked statically into that runtime | github.com/madler/zlib at tag `v1.3.1`, `LICENSE` |
| `appimage/mimalloc-LICENSE` | mimalloc 2.1.7, linked statically into that runtime | github.com/microsoft/mimalloc at tag `v2.1.7`, `LICENSE` |
| `inno-setup-license.txt` | Inno Setup's installer and uninstaller code in the `-setup.exe` | github.com/jrsoftware/issrc, `license.txt` |
| `rust/library-COPYRIGHT.txt` (extract) | The Rust standard library, in every binary | Rust 1.100.0: `share/doc/rust/COPYRIGHT-library.html` of the toolchain (the in-tree part), and `library/Cargo.lock` at tag `1.100.0` of github.com/rust-lang/rust for the crates it links, with the copyright lines of their license files (from static.crates.io) |
| `katex/KaTeX-LICENSE` | KaTeX's font metrics and symbol tables in `ratex-font`, KaTeX's changes to mhchem in `ratex-parser` | github.com/KaTeX/KaTeX at tag `v0.16.25`, `LICENSE` |
| `katex/mhchem-NOTICE.txt` (extract) | mhchem 3.3.0, ported to Rust in `ratex-parser` | The comment at the top of `contrib/mhchem/mhchem.js` of KaTeX `v0.16.25`, as text |
| `crates/<name>/...` | Crates that publish no license file of their own | The repository each crate names, at the commit it was published from (its `.cargo_vcs_info.json`); `UPSTREAM` in `notices.py` names each file, repository and commit |

## The AppImage runtime

`app/packaging/linux/build-appimage.sh` gives appimagetool one runtime: `runtime-x86_64` of
type2-runtime's release `20251108` (commit `dd6cebedcbddde9c82f89b011e8e1d40b6e43868`), sha256
`2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d`. It checks the hash before the
build and, after it, that the AppImage starts with that runtime (`check-runtime.py`; appimagetool
fills only the runtime's `.digest_md5`, `.upd_info`, `.sha256_sig` and `.sig_key` sections).
`notices.py` fails when the pin there differs from `APPIMAGE_RUNTIME`.

Until 0.4.0 the script let appimagetool download type2-runtime's `continuous` build, which is
rebuilt on each push to type2-runtime with Alpine's packages of that day (between `20251108` and
the October 2026 build, zlib went from 1.3.1 to 1.3.2), so what shipped could change with no change
here. The `continuous` build of October 2026 (commit `fedfad5`) also creates its extraction folders
with mode 0700 instead of 0755 (with `APPIMAGE_EXTRACT_AND_RUN`); move to the first dated release
after it when there is one.

What the runtime links, and how it was read (do the same for another release):

| Library | How it is in the runtime | Version, and where it was read |
| --- | --- | --- |
| musl libc | Alpine's static C library (`-static-pie`) | 1.2.5: Alpine 3.21's `musl-dev` (`scripts/docker/Dockerfile`, `FROM alpine:3.21`) |
| libfuse | `-lfuse3` | 3.15.0: built from `fuse-3.15.0.tar.xz` with `patches/libfuse/mount.c.diff` (`scripts/common/install-dependencies.sh`); the string `3.15.0` |
| squashfuse | `-lsquashfuse -lsquashfuse_ll` | 0.5.2: built from its tarball (`install-dependencies.sh`); the string `squashfuse 0.5.2` |
| zstd | `-lzstd` | 1.5.6: Alpine's `zstd-static`; the string `1.5.6` |
| zlib | `-lz` | 1.3.1: Alpine's `zlib-static`; the string `inflate 1.3.1 Copyright 1995-2024 Mark Adler` |
| mimalloc | `-lmimalloc` | 2.1.7: Alpine 3.21's `mimalloc2-dev` (which provides `mimalloc-dev`); the strings `mimalloc: warning: ` and `mimalloc_%s` |

The libraries are `LIBS` in `src/runtime/Makefile`; the versions are in the binary's strings
(`strings -a runtime-x86_64`). The runtime's own `LICENSE` lists the libraries too, but not
mimalloc.

Each release carries `Stellarator_<version>_AppImage-runtime-source.tar.gz` beside the AppImage:
type2-runtime at the tag (its scripts build libfuse with the patch, then the runtime) and
`fuse-3.15.0.tar.xz`, the corresponding source LGPL-2.1 section 6 asks for with a statically linked
libfuse. `build-appimage.sh` writes it when given a third argument.

## Standard texts

`../licenses/` holds the standard texts used for packages that ship none: Apache-2.0 is the text
from apache.org as the `regex` crate ships it; MIT, BSD-3-Clause and CC0-1.0 are SPDX's
(github.com/spdx/license-list-data, `text/`), and Unicode-3.0 is `LICENSE-UNICODE` of
`unicode-ident` 1.0.27; all without their copyright lines (each package's own lines are printed
with it).
