"""GET /api/notices and GET /api/notices/texts/{id}: the licenses the About page shows, which are
THIRD-PARTY-NOTICES.md of this repository as the server embeds it."""

from __future__ import annotations

import re
from pathlib import Path

import pytest

from shapes import NOTICE_TEXT, NOTICES, check
from support import assert_error

pytestmark = pytest.mark.v2


def test_notices_index(api):
    r = api.get("/api/notices")
    assert r.status_code == 200
    body = r.json()
    check(body, NOTICES)
    assert body["license"] == "MIT"
    assert "Permission is hereby granted" in body["license_text"]
    assert body["version"] == api.get("/api/health").json()["version"]
    assert {e["kind"] for e in body["entries"]} == {"package", "other"}
    ids = {t["id"] for t in body["texts"]}
    for entry in body["entries"]:
        assert entry["license"] and entry["ships_in"] and entry["texts"], entry["name"]
        assert {t["id"] for t in entry["texts"]} <= ids, entry["name"]
    names = {e["name"] for e in body["entries"] if e["kind"] == "package"}
    assert {"axum", "serde", "tokio"} <= names


REPO = Path(__file__).resolve().parents[2]


def _section(text: str, heading: str) -> str:
    """A section of the file. "License texts" is the last, and its texts may hold `## ` lines."""
    rest = text.split(f"\n## {heading}\n", 1)[1]
    return rest if heading == "License texts" else rest.split("\n## ", 1)[0]


def test_notices_are_the_repository_file(api):
    """Every item and text of THIRD-PARTY-NOTICES.md, in its order, and a text's body as printed."""
    text = (REPO / "THIRD-PARTY-NOTICES.md").read_text(encoding="utf-8")
    packages = re.findall(r"^### (.+)$", _section(text, "Packages"), re.M)
    others = re.findall(r"^### (.+)$", _section(text, "Other third-party material"), re.M)
    texts = [(int(n), t) for n, t in re.findall(r"^### Text (\d+): (.+)$", _section(text, "License texts"), re.M)]
    assert len(packages) > 300 and others and texts
    body = api.get("/api/notices").json()
    assert [f"{e['name']} {e['version']}" for e in body["entries"] if e["kind"] == "package"] == packages
    assert [e["name"] for e in body["entries"] if e["kind"] == "other"] == others
    assert [(t["id"], t["title"]) for t in body["texts"]] == texts
    first = re.search(r"^### Text 1: [^\n]*\n\nUsed by: [^\n]*\n\n(`{4,})text\n(.*?)\n\1$",
                      _section(text, "License texts"), re.S | re.M)
    assert first, "Text 1 in the file"
    assert api.get("/api/notices/texts/1").json()["body"] == first.group(2)


def test_notices_text(api):
    first = api.get("/api/notices").json()["texts"][0]
    r = api.get(f"/api/notices/texts/{first['id']}")
    assert r.status_code == 200
    body = r.json()
    check(body, NOTICE_TEXT)
    assert body["id"] == first["id"] and body["title"] == first["title"]
    assert body["body"].strip()


def test_notices_text_unknown(api):
    assert_error(api.get("/api/notices/texts/999999"), 404)
    assert_error(api.get("/api/notices/texts/x"), 422)
