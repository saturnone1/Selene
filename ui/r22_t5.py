# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""r22 test 5: detach to independent windows and merge back (PC and web). usage via r22_priv.py"""
import sys, json, time
from r22_lib import *
from PySide6.QtQuick import QQuickWindow
build, out, prof, host, events = sys.argv[1], Path(sys.argv[2]), sys.argv[3], sys.argv[4], sys.argv[5]
out.mkdir(parents=True, exist_ok=True)
STATE = Path("E:/Moonlight-QML-151/.cache/r22/state.json")
c = Ctx(build, prof, (1000, 640), connect=True)
log = []
def note(*a):
    s = " ".join(str(x) for x in a); print(s, flush=True); log.append(s)
def check(label, cond, extra=""):
    note(("PASS " if cond else "FAIL ") + label, extra); return cond
def pages():
    for _ in range(20):
        try:
            d = json.loads(STATE.read_text())
            if len(d) >= 3: return d
        except Exception: pass
        time.sleep(0.05)
    return {}
def sess(): return {s["id"]: s for s in c.b.call(dict(op="state")).get("sessions", [])}
c.call("template", 4); c.wait(600)
d = c.doc(); ids = [p["id"] for p in d["panes"]]
pc = next(p["id"] for p in d["panes"] if (p.get("target") or {}).get("kind") != "web" and p.get("host"))
webs = [i for i in ids if i != pc]
for pid, u in zip(webs, URLS): c.call("assignWeb", pid, u); c.wait(200)
c.wait_for(lambda: sess().get(pc, {}).get("ready"), 25); c.wait(4000)
g0 = sess()[pc]["generation"]
w1 = webs[0]
t = c.prop("stageCells")[[k["id"] for k in c.prop("stageCells")].index(w1)]
c.click(t["l"] + 60, t["t"] + 58, wait=300)
for ch in "moon": QTest.keyClick(c.v, ch); c.wait(40)
c.click(t["l"] + 300, t["t"] + 200, wait=200)
for _ in range(3): c.key(Qt.Key_PageDown, wait=120)
c.wait(900)
before = {k: (v["t"], v["y"], v["v"]) for k, v in pages().items()}
note("web before", before)
def detached_windows():
    return [w for w in QGuiApplication.allWindows() if w.objectName().startswith("detached:")]
c.call("detachPane", w1); c.wait(1500)
wins = detached_windows(); note("detached windows", [w.objectName() for w in wins])
check("web window opened", any(w.objectName() == "detached:" + w1 for w in wins))
c.wait(1200)
win = next(w for w in wins if w.objectName() == "detached:" + w1)
img = win.grabWindow(); img.save(str(out / "t5-web-window.png"))
note("window size", win.width(), win.height(), "icon null", win.icon().isNull())
check("web window shows its page (red, not blank)", near(px(img, win.width() // 2, win.height() // 2), COLORS[1], 30), px(img, win.width() // 2, win.height() // 2))
st = {k: (v["t"], v["y"], v["v"]) for k, v in pages().items()}
check("web page not reloaded when detached (token, scroll, form kept)", st.get("1") == before.get("1"), (before.get("1"), st.get("1")))
c.snap(out / "t5-main-while-detached.png", 300)
check("main tile shows a note instead of a second copy", any(i.objectName() == "detachedNote" and i.isVisible() for i in walk(c.v.rootObject())))
# PC detach
c.call("detachPane", pc); c.wait(2500)
wins = detached_windows(); check("PC window opened", any(w.objectName() == "detached:" + pc for w in wins))
pwin = next(w for w in wins if w.objectName() == "detached:" + pc)
pimg = pwin.grabWindow(); pimg.save(str(out / "t5-pc-window.png"))
bright = 0
for y in range(0, pwin.height(), 6):
    for x in range(0, pwin.width(), 6):
        if near(px(pimg, x, y), (255, 251, 237), 40): bright += 1
check("PC window shows live frames (fixture page visible)", bright > 50, bright)
check("PC session not reconnected", sess()[pc]["generation"] == g0 and sess()[pc]["ready"], (sess()[pc]["generation"], g0))
# merge by closing the windows
pwin.close(); c.wait(1200)
check("closing PC window merges it", pc not in c.prop("detachItems") and not any(w.objectName() == "detached:" + pc for w in detached_windows()))
check("PC still same generation after merge", sess()[pc]["generation"] == g0)
win.close(); c.wait(1500)
check("closing web window merges it", w1 not in c.prop("detachItems"))
after = {k: (v["t"], v["y"], v["v"]) for k, v in pages().items()}
check("web state identical after merge", after.get("1") == before.get("1"), (before.get("1"), after.get("1")))
c.snap(out / "t5-merged.png", 700)
img = c.img(); cells = {k["id"]: k for k in c.prop("stageCells")}
cc = cells[w1]
check("merged web tile renders again", near(px(img, int(cc["l"]) + 400, int(cc["t"]) + 150), COLORS[1], 30))
(out / "t5-log.txt").write_text("\n".join(log), encoding="utf8")
c.close()
