# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Mr-Aurevo-X
"""Every place that states the app version must agree with VERSION."""
from __future__ import annotations

import json
import re
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
VERSION = (ROOT / "VERSION").read_text(encoding="utf-8").strip()


def test_version_file_is_semver() -> None:
    assert re.fullmatch(r"\d+\.\d+\.\d+", VERSION), VERSION


def test_cargo_workspace_version() -> None:
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    assert re.search(r'^version = "([^"]+)"', text, re.M).group(1) == VERSION


def test_cargo_lock_versions() -> None:
    text = (ROOT / "Cargo.lock").read_text(encoding="utf-8")
    for name in ("linux-command", "linux-command-core"):
        m = re.search(rf'name = "{name}"\nversion = "([^"]+)"', text)
        assert m and m.group(1) == VERSION, name


def test_tauri_conf_version() -> None:
    conf = json.loads((ROOT / "src-tauri" / "tauri.conf.json").read_text(encoding="utf-8"))
    assert conf["version"] == VERSION


def test_metainfo_latest_release() -> None:
    tree = ET.parse(ROOT / "packaging" / "flatpak" / "org.mraurevox.LinuxCommand.metainfo.xml")
    releases = tree.getroot().find("releases")
    assert releases is not None
    assert releases[0].get("version") == VERSION


def test_catalog_commander_version() -> None:
    for rel in ("resources/catalog.json", "crates/linux-command-core/resources/catalog.fixture.json"):
        catalog = json.loads((ROOT / rel).read_text(encoding="utf-8"))
        app = next(a for a in catalog["apps"] if a["id"] == "org.mraurevox.LinuxCommand")
        assert app["version"] == VERSION, rel
        assert f"/v{VERSION}/" in app["flatpak_url"], rel


def test_ui_fallback_version() -> None:
    text = (ROOT / "ui" / "app.js").read_text(encoding="utf-8")
    assert f'version: "{VERSION}"' in text


def test_readme_version_and_install_links() -> None:
    text = (ROOT / "README.md").read_text(encoding="utf-8")
    assert f"**{VERSION}**" in text
    links = re.findall(r"releases/download/v([\d.]+)/", text)
    assert links and set(links) == {VERSION}


def test_title_bar_is_name_then_live_version() -> None:
    html = (ROOT / "ui" / "index.html").read_text(encoding="utf-8")
    assert "<title>Linux Command</title>" in html
    assert not re.search(r"Linux Command \d", html)
    assert "Mr-Aurevo-X Linux Platform" not in html
    assert "`Linux Command ${state.version}`" in (ROOT / "ui" / "app.js").read_text(encoding="utf-8")
