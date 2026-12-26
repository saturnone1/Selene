# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
import sys, ctypes as c, ctypes.wintypes as w
from r22_lib import *
build, out, prof = sys.argv[1], Path(sys.argv[2]), sys.argv[3]
out.mkdir(parents=True, exist_ok=True)
u = c.windll.user32
post = u.PostMessageW; post.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
cx = Ctx(build, prof, (1000, 640))
cx.call("startEmpty"); cx.wait(400); cx.call("template", 4); cx.wait(400)
class F(QObject):
    n = {}
    def eventFilter(self, o, e):
        t = e.type(); F.n[str(t).split(".")[-1]] = F.n.get(str(t).split(".")[-1], 0) + 1
        return False
flt = F(); cx.v.installEventFilter(flt)
hw = int(cx.v.winId()); print("platform", QGuiApplication.platformName(), "hwnd", hw, flush=True)
ez = [i for i in walk(cx.v.rootObject()) if i.objectName() == "edgeZones"][0]
def P(msg, x, y, wp=0):
    r = post(hw, msg, wp, (int(y) << 16) | (int(x) & 0xFFFF))
    if not r: print('post failed', c.GetLastError(), flush=True)
def st(tag): print(tag, "armed", repr(ez.property("armed")), "zone", repr(ez.property("zone")), "cursor", cx.cursor(), "menu", repr(cx.prop("menuKind")), flush=True)
cx.wait(500); st("start"); print("visible", cx.v.isVisible(), "exposed", cx.v.isExposed(), "active", cx.v.isActive(), "size", cx.v.width(), cx.v.height(), "IsWindow", u.IsWindow(hw), "visible32", u.IsWindowVisible(hw), flush=True)
for x, y in ((500, 200), (500, 100), (500, 20), (500, 3)):
    P(512, x, y); cx.wait(40)
print("events", {k: v for k, v in F.n.items() if "Mouse" in k or "Hover" in k or "Enter" in k or "Leave" in k}); st("after moves"); cx.wait(400); st("after dwell")
P(513, 500, 3, 1); cx.wait(40); P(514, 500, 3); cx.wait(300); st("after click")
print("final events", F.n, flush=True)
cx.close()
