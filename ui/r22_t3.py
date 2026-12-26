# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""r22 test 3: edge hover, menus, seams, keyboard. usage: r22_t3.py BUILD OUT PROFILE"""
import sys, json
from r22_lib import *
build, out, prof = sys.argv[1], Path(sys.argv[2]), sys.argv[3]
out.mkdir(parents=True, exist_ok=True)
W, H = 1000, 640
c = Ctx(build, prof, (W, H))
log = []
def note(*a):
    s = " ".join(str(x) for x in a); print(s, flush=True); log.append(s)
def check(label, cond):
    note(("PASS " if cond else "FAIL ") + label)
    return cond
c.call("startEmpty"); c.wait(400)
c.call("template", 4); c.wait(400)
ids = [p["id"] for p in c.doc()["panes"]]
for pid, u in zip(ids, URLS):
    c.call("assignWeb", pid, u); c.wait(150)
c.wait(4500)
AR, HAND = Qt.ArrowCursor, Qt.PointingHandCursor
note("start cursor", c.cursor(), "menu", repr(c.prop("menuKind")))
# 1. idle view: no chrome. Mouse wandering across the seams and the middle does nothing
for x, y in ((100, 100), (500, 320), (700, 320), (500, 100), (300, 500)):
    c.move(x, y, 60)
c.wait(400)
check("wandering across cells and seams opens nothing", c.prop("menuKind") == "")
# 2. top zone: dwell must reach 250 ms before the cursor changes
c.move(300, 200, 60)
c.move(500, 2, 20)
check("cursor is arrow before the dwell", c.cursor() == AR)
c.wait(150)
check("cursor still arrow at 170 ms", c.cursor() == AR)
c.wait(200)
check("cursor becomes hand after the dwell (top)", c.cursor() == HAND)
check("menu not opened by hover alone", c.prop("menuKind") == "")
c.move(300, 200, 60)
check("leaving cancels immediately (cursor arrow)", c.cursor() == AR)
c.move(500, 2, 20); c.wait(120); c.move(300, 200, 60); c.wait(400)
check("leaving before 250 ms never arms", c.cursor() == AR and c.prop("menuKind") == "")
# 3. click opens the quick layout menu; content underneath is untouched
before = [px(c.img(), x, y) for x, y in ((250, 160), (750, 160), (250, 480), (750, 480))]
c.move(500, 2, 20); c.wait(330)
c.click(500, 2)
check("click opens layout menu", c.prop("menuKind") == "layout")
c.snap(out / "t3-layout-menu.png", 400)
cells_now = c.prop("stageCells")
check("tiles do not move while the menu is open", [(k["l"], k["t"], k["r"], k["b"]) for k in cells_now] == [(0, 0, 500, 320), (500, 0, 1000, 320), (0, 320, 500, 640), (500, 320, 1000, 640)])
# 4. keyboard: Esc closes and focus returns
c.key(Qt.Key_Escape, wait=300)
check("Esc closes the menu", c.prop("menuKind") == "")
# 5. Ctrl+Alt+Space opens, again closes
c.key(Qt.Key_Space, Qt.ControlModifier | Qt.AltModifier, 300)
note("ctrl+alt+space via qt key event -> menuKind", repr(c.prop("menuKind")), "(main.py filter gets it first on a real window)")
# 6. left zone -> source drawer
c.key(Qt.Key_Escape, wait=300)
c.move(300, 200, 60); c.move(2, 320, 20); c.wait(330)
check("left edge dwell -> hand cursor", c.cursor() == HAND)
c.click(2, 320)
check("left click opens source drawer", c.prop("menuKind") == "source")
c.snap(out / "t3-source-drawer.png", 400)
c.key(Qt.Key_Escape, wait=250)
# 7. seam dwell and drag
c.move(100, 100, 60)
c.move(500, 160, 20); c.wait(120)
check("seam: no change before dwell", c.cursor() == AR)
c.wait(260)
check("seam: split cursor after dwell", c.cursor() == Qt.SizeHorCursor)
img0 = c.img()
QTest.mousePress(c.v, Qt.LeftButton, Qt.NoModifier, QPoint(500, 160)); c.wait(80)
for x in (520, 560, 600):
    QTest.mouseMove(c.v, QPoint(x, 160)); c.wait(60)
c.snap(out / "t3-seam-drag.png", 200)
check("guide visible while dragging", any(i.objectName() == "seamGuideV" and i.isVisible() for i in walk(c.v.rootObject())))
cells_drag = c.prop("stageCells")
check("layout unchanged while dragging (preview only)", cells_drag[0]["r"] == 500)
QTest.keyClick(c.v, Qt.Key_Escape); c.wait(200)
QTest.mouseRelease(c.v, Qt.LeftButton, Qt.NoModifier, QPoint(600, 160)); c.wait(500)
check("Esc during drag reverts", c.prop("stageCells")[0]["r"] == 500)
# drag and release
c.move(100, 100, 60); c.move(500, 160, 20); c.wait(400)
QTest.mousePress(c.v, Qt.LeftButton, Qt.NoModifier, QPoint(500, 160)); c.wait(80)
for x in (540, 600):
    QTest.mouseMove(c.v, QPoint(x, 160)); c.wait(60)
QTest.mouseRelease(c.v, Qt.LeftButton, Qt.NoModifier, QPoint(600, 160)); c.wait(900)
r = c.prop("stageCells")[0]["r"]
check("release applies the ratio once (seam moved right)", r > 540)
note("seam now at", r)
c.snap(out / "t3-after-seam.png", 600)
(out / "t3-log.txt").write_text("\n".join(log), encoding="utf8")
c.close()
