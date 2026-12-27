# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Mr-Aurevo-X
"""Every app shown in the grid must be complete and point at its own release."""
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CATALOG = json.loads((ROOT / "resources" / "catalog.json").read_text(encoding="utf-8"))
APPS = {a["id"]: a for a in CATALOG["apps"]}
GRID = [h for h in CATALOG["hubs"] if h.get("visible_in_commander", True) and h["id"] != "commander"]
URL = re.compile(r"^https://github\.com/(Mr-Aurevo-X|MrAurevo)/([A-Za-z0-9_-]+)/releases/download/([^/]+)/([^/]+\.flatpak)$")


def test_grid_entries_resolve_to_an_app_with_icon():
    ids = [h["id"] for h in CATALOG["hubs"]]
    assert len(ids) == len(set(ids))
    for hub in GRID:
        app = APPS[hub["primary_app"]]
        assert app["hub"] == hub["id"]
        assert app["launch"] == f"flatpak run {app['id']}"
        assert (ROOT / "ui" / "icons" / f"{hub['id']}.svg").is_file(), hub["id"]


def test_release_urls_use_the_app_own_repo():
    for app in APPS.values():
        match = URL.match(app["flatpak_url"])
        assert match, app["flatpak_url"]
        assert app["release_repo"] == f"{match.group(1)}/{match.group(2)}"
        assert app["version"] in match.group(3)
        assert "-Linux-Releases" not in app["flatpak_url"]
        if match.group(2) == "linux-flatpak-releases":
            # Only exception: Crypto Tracker, whose code repo is private.
            assert app["id"] == "org.mraurevox.CryptoTracker"


def test_expected_apps_are_listed_and_retired_ones_are_not():
    names = {a["name"] for a in APPS.values()}
    for name in ["Dashboard", "Forge", "Relay", "Vault", "Slagbin", "Runspill", "Patchroll",
                 "Primer", "Diskloom", "CryptoView", "GamingView", "PluriView", "Crypto Tracker"]:
        assert name in names
    text = json.dumps(CATALOG)
    for gone in ["Deckweave", "Modloom", "Snaproll", "Lounge", "linux-flatpak-releases/releases/download/v"]:
        assert gone not in text
