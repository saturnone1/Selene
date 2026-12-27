# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Refresh engine/assets/gamecontrollerdb.txt from SDL_GameControllerDB.

    python scripts/update-gamepad-mappings.py COMMIT

Give a full commit hash, so the source of the file stays known. Only the Windows entries are kept.
Selene never downloads mappings by itself.
"""
import re
import sys
import urllib.request
from pathlib import Path

REPOSITORY = "https://github.com/mdqinc/SDL_GameControllerDB"
TARGET = Path(__file__).resolve().parents[1] / "engine/assets/gamecontrollerdb.txt"


def windows_entries(text):
    """The Windows mappings in order. Anything that does not look like a mapping is refused."""
    entries = []
    for line in text.splitlines():
        line = line.strip()
        if not line or line.startswith("#") or "platform:Windows" not in line:
            continue
        if not re.fullmatch(r"(?:[0-9a-f]{32}|xinput),[^,\x00-\x1f]+,(?:[-+~\w.]+:[-+~\w.]+,)+", line):
            raise ValueError(f"Not a mapping: {line[:80]!r}")
        entries.append(line)
    if len(entries) < 500:
        raise ValueError(f"Only {len(entries)} Windows mappings")
    return entries


def main():
    commit = sys.argv[1] if len(sys.argv) == 2 else ""
    if not re.fullmatch(r"[0-9a-f]{40}", commit):
        sys.exit(__doc__)
    url = REPOSITORY.replace("github.com", "raw.githubusercontent.com") + f"/{commit}/gamecontrollerdb.txt"
    with urllib.request.urlopen(url, timeout=30) as reply:
        entries = windows_entries(reply.read(8 << 20).decode("utf8"))
    head = ["# Changed copy of SDL_GameControllerDB: Windows entries only. Zlib license, see",
            "# licenses/third-party/SDL_GameControllerDB-3fcd764_LICENSE", f"# Source: {REPOSITORY} at {commit}"]
    TARGET.write_text("\n".join(head + entries) + "\n", encoding="utf8", newline="\n")
    print(len(entries), "mappings")


if __name__ == "__main__":
    main()
