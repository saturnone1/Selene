# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Per-profile state derived exclusively from engine sessions."""
import json
import os
import tempfile
import time
from pathlib import Path


class SessionLog:
    def __init__(self, profile):
        self.path = Path(str(profile) + ".connections.json")
        self.seen = set()
        self.samples = {}
        self.history = {}
        self.error = None
        try:
            self.history = self.read()
        except (ValueError, OSError) as err:
            self.error = str(err)

    def read(self):
        if not self.path.exists():
            return {}
        items = json.loads(self.path.read_text(encoding="utf-8-sig"))
        if not isinstance(items, dict) or any(type(v) is not int or v < 0 for v in items.values()):
            raise ValueError("Invalid connection history")
        return items

    def record(self, updates):
        # Reload immediately before merging so unrelated entries survive an external update.
        merged = {**self.read(), **updates}
        with tempfile.NamedTemporaryFile(mode="w", encoding="utf8", dir=self.path.parent,
                                         delete=False) as f:
            tmp = Path(f.name)
            try:
                json.dump(merged, f, ensure_ascii=False)
                f.close()
                os.replace(tmp, self.path)
            finally:
                f.close()
                tmp.unlink(missing_ok=True)
        self.history = merged

    def update(self, sessions):
        now = time.monotonic()
        updates = {}
        current = {}
        for s in sessions:
            key = (s["id"], s["generation"])
            frames = s.get("frames")
            if s["finished"] or not s["ready"] or not frames:
                continue
            if key not in self.seen:
                self.seen.add(key)
                updates[s["address"]] = int(time.time())
            if s.get("overlay"):
                start, count, rate = self.samples.get(key, (now, frames, None))
                if now - start >= 1:
                    rate = round((frames - count) / (now - start), 1) if frames >= count else None
                    start, count = now, frames
                current[key] = (start, count, rate)
                s["decodedFps"] = rate
        self.samples = current
        if updates:
            try:
                self.record(updates)
            except (OSError, ValueError) as err:
                self.error = str(err)

