"""Tests of the parts of notices.py that decide what the file says: which lines are copyright
lines, which licenses a text is, what a license expression needs, which texts count as one, which
holder a standard text gets; and of its checks: the runner nsh built, the web package, the files
that ship from the repository, the AppImage runtime's pin.

    python3 -m unittest discover -s tools/notices -p "test_*.py"
"""

import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))

import notices  # noqa: E402


class CopyrightLines(unittest.TestCase):
    def test_holders_are_copyright_lines(self):
        for line in [
            "Copyright (c) 2015 Andrew Gallant",
            "// Copyright 2015-2016 Brian Smith.",
            " * Copyright (C) 2017 - 2025, Stephan Mueller <smueller@chronox.de>.",
            "(C) 1995-2026 Jean-loup Gailly and Mark Adler",
            "Copyright © 2005-2020 Rich Felker, et al.",
            "Portions Copyright (C) 2000-2026 Martijn Laan. All rights reserved.",
            "Copyright The Go Authors",
        ]:
            self.assertIsNotNone(notices.copyright_line(line), line)

    def test_license_wording_is_not(self):
        for line in [
            "          (c) You must retain, in the Source form of any Derivative Works",
            "copyright notice and this permission notice appear in all copies.",
            "copyright owner or by an individual or Legal Entity authorized to submit on behalf of",
            "Copyright [yyyy] [name of copyright owner]",
            "Copyright (c) <year> <copyright holders>",
            "copyright assignment is required to contribute to the Rand project.",
            "Copyright and Related Rights",
        ]:
            self.assertIsNone(notices.copyright_line(line), line)

    def test_a_title_before_the_copyright_line(self):
        self.assertEqual(notices.copyright_line("MIT License Copyright (c) 2025 Cloudflare, Inc."),
                         "Copyright (c) 2025 Cloudflare, Inc.")
        self.assertIsNone(notices.copyright_line("the above copyright notice and this permission notice"))

    def test_a_statement_over_two_lines_is_one(self):
        text = ("The MIT License (MIT)\n\nCopyright (c) 2015-2020 the fiat-crypto authors (see\n"
                "https://github.com/mit-plv/fiat-crypto/blob/master/AUTHORS).\n\nPermission is hereby granted")
        self.assertEqual(notices.copyright_lines(text), [
            "Copyright (c) 2015-2020 the fiat-crypto authors (see https://github.com/mit-plv/fiat-crypto/blob/master/AUTHORS)."])
        self.assertEqual(notices.strip_copyright(text), "The MIT License (MIT)\n\nPermission is hereby granted")

    def test_stripping_keeps_the_terms(self):
        text = "MIT License\n\nCopyright (c) 2020 A\n\nPermission is hereby granted.\n          (c) You must retain"
        self.assertEqual(notices.strip_copyright(text), "MIT License\n\nPermission is hereby granted.\n          (c) You must retain")


class Detection(unittest.TestCase):
    def test_standard_texts(self):
        here = notices.HERE / "licenses"
        self.assertEqual(notices.detect(notices.read_text(here / "Apache-2.0.txt")), ["Apache-2.0"])
        self.assertEqual(notices.detect(notices.read_text(here / "MIT.txt")), ["MIT"])
        self.assertEqual(notices.detect(notices.read_text(here / "BSD-3-Clause.txt")), ["BSD-3-Clause"])
        self.assertEqual(notices.detect(notices.read_text(here / "CC0-1.0.txt")), ["CC0-1.0"])

    def test_a_license_as_a_comment(self):
        text = "// Permission to use, copy, modify, and/or distribute this software for any\n" \
               "// purpose with or without fee is hereby granted, provided that the above\n// copyright notice"
        self.assertEqual(notices.detect(text), ["ISC"])

    def test_a_statement_is_not_a_license(self):
        self.assertEqual(notices.detect("Licensed under the Apache License, Version 2.0 or the MIT license."), [])


class Expressions(unittest.TestCase):
    def test_what_an_expression_needs(self):
        e = notices.parse_expression
        self.assertEqual(notices.needed(e("MIT OR Apache-2.0"), {"Apache-2.0"}), [])
        self.assertEqual(notices.needed(e("MIT OR Apache-2.0"), set()), ["MIT"])
        self.assertEqual(notices.needed(e("Zlib OR Apache-2.0 OR MIT"), set()), ["MIT"])
        self.assertEqual(notices.needed(e("(MIT OR Apache-2.0) AND Unicode-3.0"), {"MIT"}), ["Unicode-3.0"])
        self.assertEqual(notices.needed(e("MIT/Apache-2.0"), {"MIT"}), [])
        self.assertEqual(notices.needed(e("Apache-2.0 WITH LLVM-exception OR MIT"), {"Apache-2.0"}), [])


class Merging(unittest.TestCase):
    def test_apache_copies_with_the_same_terms_are_one_text(self):
        canonical = notices.read_text(notices.HERE / "licenses" / "Apache-2.0.txt")
        without_appendix = canonical.split("APPENDIX")[0].replace("http://", "https://")
        self.assertEqual(notices.merge_key(canonical), notices.merge_key(without_appendix))
        changed = canonical.replace("(c) You must retain", "(c) You may drop")
        self.assertNotEqual(notices.merge_key(canonical), notices.merge_key(changed))

    def test_other_texts_must_match_but_for_white_space(self):
        self.assertEqual(notices.merge_key("a  b\nc"), notices.merge_key("a b c"))
        self.assertNotEqual(notices.merge_key("a b"), notices.merge_key("a c"))


class Fences(unittest.TestCase):
    def test_a_fence_is_longer_than_any_backticks_inside(self):
        self.assertEqual(notices.fence_for("plain"), "````")
        self.assertEqual(notices.fence_for("```\ncode\n```` x"), "`````")


MIT_TEXT = notices.read_text(notices.HERE / "licenses" / "MIT.txt")


def package(name: str, license: str, files: list, authors=(), root=None) -> "notices.Entry":
    return notices.Entry("package", name, "1.0.0", license, ["Linux app"], list(files), authors=list(authors), root=root)


class Holders(unittest.TestCase):
    def holder(self, e):
        notices.complete([e])
        notices.arrange([e])
        return e.copyright

    def test_a_license_that_asks_for_no_notice_gets_no_holder(self):
        e = package("waiver", "CC0-1.0", [], authors=["A <a@example.com>"])
        self.assertEqual(self.holder(e), [])
        self.assertIn("asks for no copyright notice", e.fallback)

    def test_a_bundled_library_license_is_not_the_packages_own(self):
        bundled = notices.TextFile("vendor-lib/LICENSE", "Copyright (c) 2017 Someone Else\n\n" + MIT_TEXT, own=False)
        e = package("thing-sys", "MIT", [bundled], authors=["The Binding Author"])
        self.assertEqual([f.label for f in e.files if f.standard], [])
        notices.complete([e])
        self.assertEqual([f.label for f in e.files if f.standard], ["standard MIT text"])

    def test_source_headers_come_before_the_authors(self):
        with tempfile.TemporaryDirectory() as tmp:
            (Path(tmp) / "src").mkdir()
            (Path(tmp) / "src" / "lib.rs").write_text("// Copyright 2018 Google Inc. All rights reserved.\n//\nfn f() {}\n")
            e = package("generated", "MIT", [], authors=["Someone Who Published It"], root=Path(tmp))
            self.assertEqual(self.holder(e), ["Copyright 2018 Google Inc. All rights reserved."])
            self.assertIn("source files' headers", e.fallback)

    def test_the_authors_then_the_repository(self):
        self.assertEqual(self.holder(package("a", "MIT", [], authors=["A B"])), ["Copyright (c) A B"])
        e = package("b", "MIT", [])
        e.repository = "https://github.com/example/b.git"
        self.assertEqual(self.holder(e), ["Copyright (c) the authors of github.com/example/b"])


class Globs(unittest.TestCase):
    def test_globs(self):
        self.assertTrue(notices.glob_match("app/assets/fonts/Inter-Regular.ttf", "app/assets/**"))
        self.assertTrue(notices.glob_match("app/assets/mark.svg", "app/assets/*.svg"))
        self.assertFalse(notices.glob_match("app/assets/icons/x.svg", "app/assets/*.svg"))
        self.assertTrue(notices.glob_match("crates/codemode/js/acorn.js", "crates/*/js/**"))
        self.assertTrue(notices.glob_match("assets/@stellarator-app/icons/x.svg", "assets/@stellarator-app/**/*"))


class ShippedFiles(unittest.TestCase):
    def test_every_file_that_ships_from_the_repository_is_accounted_for(self):
        self.assertEqual(notices.unlisted_shipped_files(), [])

    def test_a_new_font_is_not(self):
        files = notices.tracked_files() + ["app/assets/fonts/New-Regular.ttf"]
        with mock.patch.object(notices, "tracked_files", return_value=files):
            self.assertEqual(notices.unlisted_shipped_files(), ["app/assets/fonts/New-Regular.ttf"])


class WebPackage(unittest.TestCase):
    def test_names_without_their_hashes(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for name in ["index.html", "nsh.0123456789.js", "nsh.0123456789.wasm", "browser.abcdef0123/buffer.js",
                         "browser.abcdef0123/LICENSES.txt.br", "nsh-syntaxes.ea0da56d04.bin",
                         "assets/@stellarator-app/fonts/Inter-Regular.0123456789.ttf", "nsh-new.0123456789.js",
                         "assets/@stellarator-app/fonts/Missing.0123456789.ttf"]:
                (root / name).parent.mkdir(parents=True, exist_ok=True)
                (root / name).write_text("x")
            unknown = notices.unknown_web_files(root)
            self.assertEqual(len(unknown), 2, unknown)
            self.assertTrue(unknown[0].startswith("assets/@stellarator-app/fonts/Missing"))
            self.assertTrue(unknown[1].startswith("nsh-new.0123456789.js (read as nsh-new.js)"))


class VerifyRunner(unittest.TestCase):
    def run_with(self, built, expected):
        with tempfile.TemporaryDirectory() as tmp:
            (Path(tmp) / "rust-linux").mkdir()
            (Path(tmp) / "rust-linux" / "Cargo.toml").write_text('[package]\nname = "nsh-app-runner"\n')
            sets = iter([set(built), set(expected)])
            with mock.patch.object(notices, "tree", side_effect=lambda *a, **k: next(sets)), \
                    mock.patch("builtins.print") as printed:
                code = notices.verify_runner(Path(tmp), "x86_64-unknown-linux-gnu")
            return code, "\n".join(str(c.args[0]) for c in printed.call_args_list if c.args)

    def test_the_same_crates_pass(self):
        self.assertEqual(self.run_with({("a", "1")}, {("a", "1")})[0], 0)

    def test_a_crate_more_or_less_fails(self):
        code, out = self.run_with({("a", "1"), ("b", "2")}, {("a", "1"), ("c", "3")})
        self.assertEqual(code, 1)
        self.assertIn("built, not in app/packaging/runner: b 2", out)
        self.assertIn("in app/packaging/runner, not built: c 3", out)


class Pins(unittest.TestCase):
    def test_the_runtime_build_appimage_sh_pins_is_the_one_described(self):
        notices.check_pins()
        with mock.patch.dict(notices.APPIMAGE_RUNTIME, {"tag": "continuous"}), mock.patch.object(sys, "stderr"):
            with self.assertRaises(SystemExit):
                notices.check_pins()


if __name__ == "__main__":
    unittest.main()
