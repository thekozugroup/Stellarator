#!/usr/bin/env python3
"""Put THIRD-PARTY-NOTICES.md (the repository root) into what `nsh package` made, beside the app.

nsh 0.6.1 ships the files of a crate's assets/ folder, but has no way to add another file to a
package (no nsh.json key, no `nsh package` flag), so the packaging jobs add it after `nsh package`:

    add-notices.py app/.nsh/out/Stellarator.app       macOS: Contents/Resources/
    add-notices.py app/.nsh/out/Stellarator           Windows, Linux: the app's folder
    add-notices.py app/.nsh/out/Stellarator.zip       an update archive: beside Stellarator.exe
    add-notices.py app/.nsh/out/Stellarator.tar.gz    an update archive: beside Stellarator

An update archive holds one folder, Stellarator/, with the executable in it (nsh-updater installs
nothing else); the file goes into that folder, and the script fails if the archive would then hold
anything beside it.

Then the installers made from those (the .dmg, the Inno Setup and WiX installers, the update
archives) have it too. release-nsh.yml runs it; the .deb and the AppImage take the file in
app/packaging/linux/.
"""

import io
import shutil
import sys
import tarfile
import zipfile
from pathlib import Path

NAME = "THIRD-PARTY-NOTICES.md"
SOURCE = Path(__file__).resolve().parents[2] / NAME
EXECUTABLES = ("Stellarator", "Stellarator.exe")


def beside_executable(entries: list[tuple[str, bool]]) -> str:
    """The folder (with its trailing slash, or "") of the app's executable among archive entries,
    (name, is a regular file) pairs. nsh's archives hold one folder, `Stellarator`, the name of the
    executable too: a folder entry is never the executable."""
    for name, is_file in entries:
        folder, _, base = name.rpartition("/")
        if is_file and base in EXECUTABLES:
            return folder + "/" if folder else ""
    sys.exit(f"add-notices.py: no {' or '.join(EXECUTABLES)} file in the archive")


def top_level(names: list[str]) -> set[str]:
    """The first path components of archive names."""
    out = set()
    for name in names:
        name = name.removeprefix("./")
        if name not in ("", "."):
            out.add(name.split("/", 1)[0])
    return out


def check_one_folder(names: list[str], target: Path) -> None:
    """nsh-updater installs an archive that holds one folder, the app, and nothing beside it."""
    top = top_level(names)
    if len(top) != 1:
        sys.exit(f"add-notices.py: {target} must hold one folder, the app; it holds {', '.join(sorted(top))}")


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    target = Path(sys.argv[1])
    data = SOURCE.read_bytes()
    if target.is_dir():
        folder = target / "Contents" / "Resources" if target.suffix == ".app" else target
        if not folder.is_dir():
            sys.exit(f"add-notices.py: {folder} is not a folder")
        shutil.copyfile(SOURCE, folder / NAME)
        print(f"{folder / NAME}")
    elif target.name.endswith(".zip"):
        with zipfile.ZipFile(target) as z:
            infos = z.infolist()
        names = [i.filename for i in infos]
        path = beside_executable([(i.filename, not i.is_dir()) for i in infos]) + NAME
        if path in names:
            sys.exit(f"add-notices.py: {target} already has {path}")
        check_one_folder(names + [path], target)
        with zipfile.ZipFile(target, "a", compression=zipfile.ZIP_DEFLATED) as z:
            z.writestr(path, data)
        print(f"{target}: {path}")
    elif target.name.endswith(".tar.gz"):
        with tarfile.open(target, "r:gz") as old:
            members = [(m, old.extractfile(m).read() if m.isfile() else None) for m in old.getmembers()]
        path = beside_executable([(m.name, m.isfile()) for m, _ in members]) + NAME
        if any(m.name == path for m, _ in members):
            sys.exit(f"add-notices.py: {target} already has {path}")
        check_one_folder([m.name for m, _ in members] + [path], target)
        new = target.with_name(target.name + ".new")
        with tarfile.open(new, "w:gz") as out:
            for member, content in members:
                out.addfile(member, io.BytesIO(content) if content is not None else None)
            info = tarfile.TarInfo(path)
            info.size = len(data)
            info.mode = 0o644
            info.mtime = members[0][0].mtime if members else 0
            out.addfile(info, io.BytesIO(data))
        new.replace(target)
        print(f"{target}: {path}")
    else:
        sys.exit(f"add-notices.py: {target} is not an app folder, a .zip or a .tar.gz")


if __name__ == "__main__":
    main()
