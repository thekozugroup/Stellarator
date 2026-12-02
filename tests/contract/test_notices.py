"""GET /api/notices and GET /api/notices/texts/{id}: the licenses the About page shows."""

from __future__ import annotations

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
