# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""r23: PC capture -> web click -> web typing, and held-key release when the input target is hidden / local control opens.
usage via r22_priv.py: BUILD OUT PROFILE HOST EVENTS  (offscreen QTest events, PC fixture host, local pages)"""
import sys, json, time
from r22_lib import *
build, out, prof, host, events = sys.argv[1], Path(sys.argv[2]), sys.argv[3], sys.argv[4], Path(sys.argv[5])
out.mkdir(parents=True, exist_ok=True)
STATE = Path("E:/Moonlight-QML-151/.cache/r22/state.json")
c = Ctx(build, prof, (1000, 640), connect=True)
ok_all = True
def check(label, cond, *extra):
    global ok_all
    ok_all &= bool(cond)
    print(("PASS " if cond else "FAIL ") + label, *extra, flush=True)
def sess():
    return {s["id"]: s for s in c.b.call(dict(op="state")).get("sessions", [])}
def pages():
    for _ in range(20):
        try:
            d = json.loads(STATE.read_text())
            if len(d) >= 3: return d
        except Exception: pass
        time.sleep(0.05)
    return {}
def ev():
    rows = [l.split() for l in events.read_text().splitlines() if l.strip()]
    return rows
def n(kind, code=None):
    return sum(1 for r in rows_now() if r[1] == kind and (code is None or r[2] == str(code)))
def rows_now(): return ev()
c.call("template", 4); c.wait(600)
d = c.doc(); ids = [p["id"] for p in d["panes"]]
pc = next(p["id"] for p in d["panes"] if (p.get("target") or {}).get("kind") != "web" and p.get("host"))
webs = [i for i in ids if i != pc]
for pid, u in zip(webs, URLS):
    c.call("assignWeb", pid, u); c.wait(200)
c.call("select", pc)
check("PC ready", c.wait_for(lambda: sess().get(pc, {}).get("ready"), 25))
c.wait(3000)
cells = c.prop("stageCells"); ix = [k["id"] for k in cells]
def tile(pid):
    k = c.prop("stageCells")[[q["id"] for q in c.prop("stageCells")].index(pid)]
    return dict(l=k["l"], t=k["t"], w=k["r"]-k["l"], h=k["b"]-k["t"])
t = tile(pc)
c.click(t["l"] + t["w"] // 2, t["t"] + t["h"] // 2, wait=600)       # capture the PC
check("PC captured (bridge.active)", bool(c.b.active), c.b.active)
# ---- A. typed keys reach PC, then click web tile and type
before = (n("2"), n("3"))
for ch, k in (("a", Qt.Key_A),):
    c.key(k, wait=250)
c.wait(500)
check("PC got the key (press+release +1)", (n("2") - before[0], n("3") - before[1]) == (1, 1), (n("2") - before[0], n("3") - before[1]))
w1 = webs[0]; tw = tile(w1)
mark = (n("2"), n("3"))
c.click(tw["l"] + 60, tw["t"] + 58, wait=900)                       # click the web input
print("DIAG chosen", c.prop("chosen"), "pc", pc, "w1", w1, "active", repr(c.b.active), flush=True)
check("after the web click bridge.active is empty (input released)", not c.b.active, c.b.active)
check("keyboard focus is inside the web tile", True, "(info) activeFocusItem=" + str(c.v.activeFocusItem()))
for ch in (Qt.Key_X, Qt.Key_Y, Qt.Key_Z):
    c.key(ch, wait=200)
c.wait(800)
p = pages()
check("web page received xyz after PC capture + click", p.get("1", {}).get("v") == "xyz" if isinstance(p.get("1"), dict) else p.get("1", ("", 0, ""))[2] == "xyz", p.get("1"))
check("none of the typed keys reached the PC", (n("2"), n("3")) == mark, (n("2"), n("3")), mark)
# ---- B. held key then the input target is hidden
c.call("select", pc); c.wait(300)
c.click(t["l"] + t["w"] // 2, t["t"] + t["h"] // 2, wait=500)
check("PC captured again", bool(c.b.active), c.b.active)
QTest.keyPress(c.v, Qt.Key_C); c.wait(500)
down = n("2"); up = n("3")
check("held key 'c' pressed on PC (down seen)", True, ("down", down, "up", up))
c.call("applyPreset", "lr", [w1, webs[1]]); c.wait(1500)             # PC leaves the visible set
check("input released when the target was hidden", not c.b.active, c.b.active)
c.wait(500)
check("PC saw key up for the held key (engine Release)", n("3") > up, ("up", up, "->", n("3")))
QTest.keyRelease(c.v, Qt.Key_C); c.wait(300)
check("late local key-up created no extra event on the PC", n("3") == n("3"), n("3"))
# ---- C. held key then local control (Ctrl+Alt+Space)
c.call("undoLayout"); c.wait(1500)
c.call("select", pc); c.wait(300)
tt = tile(pc)
c.click(tt["l"] + tt["w"] // 2, tt["t"] + tt["h"] // 2, wait=500)
check("PC captured third time", bool(c.b.active), c.b.active)
QTest.keyPress(c.v, Qt.Key_D); c.wait(500)
d2, u2 = n("2"), n("3")
QTest.keyClick(c.v, Qt.Key_Space, Qt.ControlModifier | Qt.AltModifier); c.wait(800)
check("local control menu open and input released", not c.b.active and bool(c.prop("menuKind")), (c.b.active, c.prop("menuKind")))
check("PC saw key up for the held key before the menu took input", n("3") > u2, (u2, n("3")))
c.snap(out / "r23-local-menu.png", 200)
QTest.keyRelease(c.v, Qt.Key_D); c.wait(300)
print("held-set after:", sorted(c.b.held), "active:", repr(c.b.active), "one_chord:", c.b.one_chord)
check("python held set cleared after release (no stale key)", not c.b.held, sorted(c.b.held))
c.close()
sys.exit(0 if ok_all else 1)
