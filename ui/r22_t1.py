# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""r22 test 1: boot, first run -> four web panes, stage geometry probe. usage: r22_t1.py BUILD OUT PROFILE [W H]"""
import sys, json
from r22_lib import *
build, out, prof = sys.argv[1:4]
size = (int(sys.argv[4]), int(sys.argv[5])) if len(sys.argv) > 5 else (960, 640)
out = Path(out); out.mkdir(parents=True, exist_ok=True)
c = Ctx(build, prof, size)
print("welcome", c.prop("welcome"), "page", c.prop("page"), "stage", c.prop("stage"))
c.snap(out / "t1-welcome.png")
c.call("startEmpty")
c.wait(500)
print("after start page", c.prop("page"), "stage", c.prop("stage"))
c.call("template", 4)
c.wait(500)
d = c.doc()
ids = [p["id"] for p in d["panes"]]
print("panes", ids, "dpr", c.prop("dpr"), "size", c.r.property("width"), c.r.property("height"))
for pid, u in zip(ids, URLS):
    ok = c.call("assignWeb", pid, u)
    c.wait(200)
c.call("select", ids[0])
c.wait(4500)
img = c.snap(out / "t1-four.png", 500)
cells = c.prop("stageCells")
print("cells", json.dumps(cells))
print("sample", [px(img, x, y) for x, y in ((100, 100), (800, 100), (100, 500), (800, 500))])
c.close()
