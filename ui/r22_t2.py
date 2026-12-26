# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""r22 test 2: boundary pixels. Four solid-colour web panes, every preset, single and split, odd sizes.
usage: r22_t2.py BUILD OUT PROFILE W H   (QT_SCALE_FACTOR selects the scale)"""
import sys, json
from r22_lib import *
build, out, prof, W, H = sys.argv[1], Path(sys.argv[2]), sys.argv[3], int(sys.argv[4]), int(sys.argv[5])
out.mkdir(parents=True, exist_ok=True)
c = Ctx(build, prof, (W, H))
c.call("startEmpty"); c.wait(400)
c.call("template", 4); c.wait(400)
ids = [p["id"] for p in c.doc()["panes"]]
color = dict(zip(ids, COLORS.values()))
for pid, u in zip(ids, URLS):
    c.call("assignWeb", pid, u); c.wait(150)
c.wait(5000)
dpr = c.prop("dpr")
tag = f"{W}x{H}@{dpr}"
results = []

def check(label):
    img = c.snap(out / f"t2-{tag}-{label}.png", 700)
    cells = c.prop("stageCells")
    iw, ih = img.width(), img.height()
    bad = 0; uncovered = 0; overlap = 0
    cellmap = {cl['id']: cl for cl in cells}
    owner = [[None] * iw for _ in range(ih)]
    for cell in cells:
        for y in range(int(cell["t"]), min(ih, int(cell["b"]))):
            row = owner[y]
            for x in range(int(cell["l"]), min(iw, int(cell["r"]))):
                if row[x] is not None: overlap += 1
                row[x] = cell["id"]
    for y in range(ih):
        for x in range(iw):
            o = owner[y][x]
            if o is None: uncovered += 1; continue
            cl = cellmap[o]
            if cl["l"] + 36 * dpr <= x < cl["l"] + 290 * dpr and cl["t"] + 36 * dpr <= y < cl["t"] + 84 * dpr: continue
            col = px(img, x, y)
            if not near(col, color[o], 10): bad += 1
    edges = sorted({(int(cl["l"]), int(cl["t"]), int(cl["r"]), int(cl["b"])) for cl in cells})
    rec = dict(label=label, image=[iw, ih], expected=[-(-W * dpr // 1), -(-H * dpr // 1)], cells=len(cells), overlap=overlap, uncovered=uncovered, wrongColor=bad, rects=edges)
    results.append(rec); print(json.dumps(rec), flush=True)

for kind in ("four", "big", "lr", "tb", "single", "four"):
    n = {"four": 4, "big": 3, "lr": 2, "tb": 2, "single": 1}[kind]
    cur = [x["id"] for x in c.prop("stageCells")]
    c.call("applyPreset", kind, cur[:n] if len(cur) > n and n > 1 else False)
    c.wait(900)
    check(kind + str(len(results)))
    if kind == "four" and not results[1:]:
        c.call("toggleZoom", ids[1]); c.wait(700)
        check("zoom")
        c.call("toggleZoom", ids[1]); c.wait(500)
(out / f"t2-{tag}.json").write_text(json.dumps(results, indent=1))
c.close()
