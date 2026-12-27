# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Refresh engine/assets/gamecontrollerdb*.txt from SDL_GameControllerDB.

    python scripts/update-gamepad-mappings.py COMMIT

Give a full commit hash, so the source of the file stays known. Each file keeps the entries of one system.
Selene never downloads mappings by itself.
"""
import re
import sys
import urllib.request
from pathlib import Path

REPOSITORY = "https://github.com/mdqinc/SDL_GameControllerDB"
ASSETS = Path(__file__).resolve().parents[1] / "engine/assets"
# File, platform name in the database, and the fewest entries that still look right.
TARGETS = [("gamecontrollerdb.txt", "Windows", 500), ("gamecontrollerdb-linux.txt", "Linux", 500),
           ("gamecontrollerdb-macos.txt", "Mac OS X", 300)]


def platform_entries(text, platform, least):
    """The mappings of one system in order. Anything that does not look like a mapping is refused."""
    entries = []
    for line in text.splitlines():
        line = line.strip()
        if not line or line.startswith("#") or f"platform:{platform}," not in line:
            continue
        if not re.fullmatch(r"(?:[0-9a-f]{32}|xinput),[^,\x00-\x1f]+,(?:[-+~\w.]+:[-+~\w.]+,)+", line.replace("Mac OS X", "macOS")):
            raise ValueError(f"Not a mapping: {line[:80]!r}")
        entries.append(line)
    if len(entries) < least:
        raise ValueError(f"Only {len(entries)} {platform} mappings")
    return entries


def main():
    commit = sys.argv[1] if len(sys.argv) == 2 else ""
    if not re.fullmatch(r"[0-9a-f]{40}", commit):
        sys.exit(__doc__)
    url = REPOSITORY.replace("github.com", "raw.githubusercontent.com") + f"/{commit}/gamecontrollerdb.txt"
    with urllib.request.urlopen(url, timeout=30) as reply:
        text = reply.read(8 << 20).decode("utf8")
    for name, platform, least in TARGETS:
        entries = platform_entries(text, platform, least)
        head = [f"# Changed copy of SDL_GameControllerDB: {platform} entries only. Zlib license, see",
                "# licenses/third-party/SDL_GameControllerDB-3fcd764_LICENSE", f"# Source: {REPOSITORY} at {commit}"]
        (ASSETS / name).write_text("\n".join(head + entries) + "\n", encoding="utf8", newline="\n")
        print(name, len(entries), "mappings")


if __name__ == "__main__":
    main()
