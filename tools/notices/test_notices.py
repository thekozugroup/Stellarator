"""Tests of the parts of notices.py that decide what the file says: which lines are copyright
lines, which licenses a text is, what a license expression needs, which texts count as one.

    python3 -m unittest discover -s tools/notices -p "test_*.py"
"""

import sys
import unittest
from pathlib import Path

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


if __name__ == "__main__":
    unittest.main()
