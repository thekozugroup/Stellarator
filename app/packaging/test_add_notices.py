"""Tests of add-notices.py on archives laid out as nsh 0.6.1 makes them: the folder entry first
(`Stellarator/` in the zip, `Stellarator` in the tar), then the app's files inside it.

    python3 -m unittest discover -s app/packaging -p "test_*.py"
"""

import importlib.util
import io
import sys
import tarfile
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("add_notices", HERE / "add-notices.py")
add_notices = importlib.util.module_from_spec(spec)
spec.loader.exec_module(add_notices)

NAME = "THIRD-PARTY-NOTICES.md"


def run(path: Path) -> None:
    with mock.patch.object(sys, "argv", ["add-notices.py", str(path)]), mock.patch("builtins.print"):
        add_notices.main()


class Archives(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.tmp = Path(self.dir.name)

    def tearDown(self):
        self.dir.cleanup()

    def test_zip_gets_the_file_inside_the_app_folder(self):
        path = self.tmp / "Stellarator.zip"
        with zipfile.ZipFile(path, "w") as z:
            z.writestr("Stellarator/", "")
            z.writestr("Stellarator/Stellarator.exe", b"MZ")
            z.writestr("Stellarator/nsh/", "")
            z.writestr("Stellarator/nsh/app.json", "{}")
        run(path)
        with zipfile.ZipFile(path) as z:
            names = z.namelist()
            self.assertIn(f"Stellarator/{NAME}", names)
            self.assertNotIn(NAME, names)
            self.assertEqual(add_notices.top_level(names), {"Stellarator"})
            self.assertEqual(z.read(f"Stellarator/{NAME}"), add_notices.SOURCE.read_bytes())

    def test_tar_gets_the_file_inside_the_app_folder(self):
        path = self.tmp / "Stellarator.tar.gz"
        with tarfile.open(path, "w:gz") as t:
            folder = tarfile.TarInfo("Stellarator")
            folder.type = tarfile.DIRTYPE
            folder.mode = 0o755
            t.addfile(folder)
            for name, data in [("Stellarator/Stellarator", b"\x7fELF"), ("Stellarator/nsh/app.json", b"{}")]:
                info = tarfile.TarInfo(name)
                info.size = len(data)
                t.addfile(info, io.BytesIO(data))
        run(path)
        with tarfile.open(path, "r:gz") as t:
            names = t.getnames()
            self.assertIn(f"Stellarator/{NAME}", names)
            self.assertNotIn(NAME, names)
            self.assertEqual(add_notices.top_level(names), {"Stellarator"})
            self.assertTrue(t.getmember("Stellarator").isdir())

    def test_a_folder_named_like_the_executable_is_not_it(self):
        entries = [("Stellarator/", False), ("Stellarator/Stellarator.exe", True)]
        self.assertEqual(add_notices.beside_executable(entries), "Stellarator/")
        entries = [("Stellarator", False), ("Stellarator/Stellarator", True)]
        self.assertEqual(add_notices.beside_executable(entries), "Stellarator/")

    def test_an_archive_with_more_than_the_app_folder_fails(self):
        path = self.tmp / "Stellarator.zip"
        with zipfile.ZipFile(path, "w") as z:
            z.writestr("Stellarator.exe", b"MZ")
            z.writestr("Stellarator/nsh/app.json", "{}")
        with self.assertRaises(SystemExit):
            run(path)


if __name__ == "__main__":
    unittest.main()
