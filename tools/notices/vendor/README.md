# License files of material outside Cargo

`tools/notices/notices.py` prints these in THIRD-PARTY-NOTICES.md. They are the license files of
things that ship but are not in this repository's source: parts the installers add, and the license
of nsh's crates (which publish none). Copied unmodified, on 2026-12-01.

| File | What ships | From |
| --- | --- | --- |
| `nsh-LICENSE-APACHE` | nsh's crates (`nsh-*`), in the app and the web UI | `LICENSE-APACHE` of the nsh 0.6.1 distribution (`~/.nsh` after `curl -fsSL https://nsh.dev/install.sh \| sh`) |
| `appimage/runtime-LICENSE` | The AppImage runtime, which appimagetool puts at the start of the AppImage | github.com/AppImage/type2-runtime, `LICENSE` |
| `appimage/musl-COPYRIGHT` | musl libc, linked statically into that runtime | musl's `COPYRIGHT` (git.musl-libc.org/cgit/musl, mirrored at github.com/kraj/musl) |
| `appimage/libfuse-LGPL2.txt` | libfuse, linked statically into that runtime | github.com/libfuse/libfuse, `LGPL2.txt` |
| `appimage/squashfuse-LICENSE` | squashfuse, linked statically into that runtime | github.com/vasi/squashfuse, `LICENSE` |
| `appimage/zstd-LICENSE` | zstd, linked statically into that runtime | github.com/facebook/zstd, `LICENSE` |
| `appimage/zlib-LICENSE` | zlib, linked statically into that runtime | github.com/madler/zlib, `LICENSE` |
| `inno-setup-license.txt` | Inno Setup's installer and uninstaller code in the `-setup.exe` | github.com/jrsoftware/issrc, `license.txt` |

The AppImage runtime's own `LICENSE` names the libraries it links statically; when
`app/packaging/linux/build-appimage.sh` moves to another runtime, update this list.

`../licenses/` holds the standard texts used for packages that ship no license text: Apache-2.0 is
the text from apache.org as the `regex` crate ships it; MIT, BSD-3-Clause and CC0-1.0 are SPDX's
(github.com/spdx/license-list-data, `text/`), without the template copyright line (each package's
own copyright line is printed with it).
