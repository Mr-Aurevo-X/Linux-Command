# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Mr-Aurevo-X
"""The GitHub Latest check is opt-in: off in the UI until the user enables it."""
from __future__ import annotations

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def test_checkbox_unchecked_in_markup() -> None:
    html = (ROOT / "ui" / "index.html").read_text(encoding="utf-8")
    tag = re.search(r'<input[^>]*id="chkGithubUpdates"[^>]*>', html).group(0)
    assert "checked" not in tag


def test_ui_fallback_setting_is_off() -> None:
    js = (ROOT / "ui" / "app.js").read_text(encoding="utf-8")
    assert "checkGithubUpdates: false" in js


def test_rust_default_is_off() -> None:
    rs = (ROOT / "src-tauri" / "src" / "suite_settings.rs").read_text(encoding="utf-8")
    body = re.search(r"fn default_check_github_updates\(\) -> bool \{\s*(\w+)\s*\}", rs).group(1)
    assert body == "false"
