# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Mr-Aurevo-X
"""One license everywhere: GPL-3.0-or-later (PolyForm only as history)."""
from __future__ import annotations

import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SPDX = "GPL-3.0-or-later"
LEGAL_FILES = (
    "LICENSE",
    "LICENSE.fr.md",
    "NOTICE",
    "PRIVACY.md",
    "SECURITY.md",
    "TERMS.md",
    "THIRD_PARTY_NOTICES.md",
    "TRADEMARK.md",
)


def _tracked(*patterns: str) -> list[Path]:
    out = subprocess.run(
        ["git", "ls-files", *patterns], cwd=ROOT, capture_output=True, text=True, check=True
    ).stdout
    return [ROOT / line for line in out.split()]


def test_legal_files_present() -> None:
    for name in LEGAL_FILES:
        assert (ROOT / name).is_file(), name
    assert not (ROOT / "LEGAL.md").exists()


def test_license_is_gpl3_text() -> None:
    text = (ROOT / "LICENSE").read_text(encoding="utf-8")
    assert "GNU GENERAL PUBLIC LICENSE" in text
    assert "Version 3, 29 June 2007" in text
    assert "PolyForm" not in text


def test_cargo_and_metainfo_license() -> None:
    cargo = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    assert re.search(r'^license = "([^"]+)"', cargo, re.M).group(1) == SPDX
    meta = (ROOT / "packaging/flatpak/org.mraurevox.LinuxCommand.metainfo.xml").read_text(
        encoding="utf-8"
    )
    assert f"<project_license>{SPDX}</project_license>" in meta


def test_source_headers() -> None:
    for path in _tracked("*.rs", "*.js", "*.py", "*.sh", "*.css"):
        head = "".join(path.read_text(encoding="utf-8").splitlines(keepends=True)[:4])
        assert f"SPDX-License-Identifier: {SPDX}" in head, path
        assert "All rights reserved" not in head, path


def test_polyform_only_as_history() -> None:
    allowed = {"AUDIT.md"}
    for path in _tracked("*.md", "*.js", "*.html", "*.json", "*.toml", "*.xml", "NOTICE"):
        text = path.read_text(encoding="utf-8")
        if path.name in allowed:
            continue
        if "PolyForm" in text:
            # Only the "releases up to 0.2.7 stay under PolyForm" history note.
            assert "0.2.7" in text, path
        assert "usage non commercial" not in text.lower(), path
        assert "non-commercial purposes" not in text.lower(), path
