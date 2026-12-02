#!/usr/bin/env python3
"""Check that an AppImage starts with the AppImage runtime it was given: the same bytes, but for the
ELF sections appimagetool fills in the runtime (.digest_md5, .upd_info, .sha256_sig, .sig_key). Then
THIRD-PARTY-NOTICES.md, which lists what that runtime links, describes the file that ships.

    check-runtime.py <the .AppImage> <the runtime file>
"""

import struct
import sys
from pathlib import Path

# Sections of the runtime that appimagetool writes: the MD5 digest of the image, the update
# information, the signature and its key.
FILLED = {b".digest_md5", b".upd_info", b".sha256_sig", b".sig_key"}


def sections(elf: bytes) -> list[tuple[bytes, int, int]]:
    """(name, offset, size) of each section of a 64-bit little-endian ELF file."""
    if elf[:4] != b"\x7fELF" or elf[4] != 2 or elf[5] != 1:
        sys.exit("check-runtime.py: the runtime is not a 64-bit little-endian ELF file")
    (shoff,) = struct.unpack_from("<Q", elf, 0x28)
    shentsize, shnum, shstrndx = struct.unpack_from("<HHH", elf, 0x3A)

    def header(i: int) -> tuple:
        return struct.unpack_from("<IIQQQQIIQQ", elf, shoff + i * shentsize)

    strings = header(shstrndx)[4]
    out = []
    for i in range(shnum):
        name, _, _, _, offset, size, *_ = header(i)
        start = strings + name
        out.append((elf[start:elf.index(b"\0", start)], offset, size))
    return out


def main() -> None:
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    image, runtime = Path(sys.argv[1]).read_bytes(), Path(sys.argv[2]).read_bytes()
    head = bytearray(image[:len(runtime)])
    expected = bytearray(runtime)
    if len(head) != len(expected):
        sys.exit(f"check-runtime.py: {sys.argv[1]} is shorter than the runtime")
    for name, offset, size in sections(runtime):
        if name in FILLED:
            head[offset:offset + size] = expected[offset:offset + size] = bytes(size)
    if head != expected:
        first = next(i for i in range(len(head)) if head[i] != expected[i])
        sys.exit(f"check-runtime.py: the first {len(runtime)} bytes of {sys.argv[1]} are not the runtime "
                 f"(they differ from byte {first} on, outside the sections appimagetool fills)")
    print(f"{sys.argv[1]} starts with the runtime {sys.argv[2]} ({len(runtime)} bytes).")


if __name__ == "__main__":
    main()
