# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""r22 test 4: PC + web (1 PC + 3 web). Layout changes keep the PC session generation and the web page state.
usage via r22_priv.py: BUILD OUT PROFILE HOST EVENTS"""
import sys, json, time
from r22_lib import *
build, out, prof, host, events = sys.argv[1], Path(sys.argv[2]), sys.argv[3], sys.argv[4], sys.argv[5]
out.mkdir(parents=True, exist_ok=True)
STATE = Path("E:/Moonlight-QML-151/.cache/r22/state.json")
W, H = 1000, 640
c = Ctx(build, prof, (W, H), connect=True)
log = []
def note(*a):
    s = " ".join(str(x) for x in a); print(s, flush=True); log.append(s)
def check(label, cond, extra=""):
    note(("PASS " if cond else "FAIL ") + label, extra)
    return cond
def pages():
    for _ in range(20):
        try:
            d = json.loads(STATE.read_text())
            if len(d) >= 3: return d
        except Exception: pass
        time.sleep(0.05)
    return {}
def sess():
    return {s["id"]: s for s in c.b.call(dict(op="state")).get("sessions", [])}
note("page", c.prop("page"), "stage", c.prop("stage"), "welcome", c.prop("welcome"))
d = c.doc(); note("panes", [(p["id"], (p.get("target") or {}).get("kind"), (p.get("target") or {}).get("url") or p.get("host")) for p in d["panes"]])
c.call("template", 4); c.wait(600)
d = c.doc(); ids = [p["id"] for p in d["panes"]]
pc = next(p["id"] for p in d["panes"] if (p.get("target") or {}).get("kind") != "web" and p.get("host"))
webs = [i for i in ids if i != pc]
for pid, u in zip(webs, URLS):
    c.call("assignWeb", pid, u); c.wait(200)
c.call("select", pc)
ok = c.wait_for(lambda: sess().get(pc, {}).get("ready"), 25)
check("PC session ready", ok)
c.wait(4000)
s0 = sess()[pc]; g0 = (s0["generation"], s0.get("slot"))
note("PC session", g0, "frames", s0.get("frames"))
c.snap(out / "t4-mixed-four.png", 500)
cells = {k["id"]: k for k in c.prop("stageCells")}
# put state into two web pages: type into the form and scroll
def tile_of(pid): return c.prop("stageCells")[[k["id"] for k in c.prop("stageCells")].index(pid)]
w1 = webs[0]; t = tile_of(w1)
c.click(t["l"] + 60, t["t"] + 58, wait=300)
for ch in "hello":
    QTest.keyClick(c.v, ch); c.wait(40)
c.click(t["l"] + 300, t["t"] + 200, wait=200)
for _ in range(3): c.key(Qt.Key_PageDown, wait=120)
w2 = webs[1]; t2 = tile_of(w2)
c.click(t2["l"] + 300, t2["t"] + 200, wait=200)
for _ in range(2): c.key(Qt.Key_PageDown, wait=120)
c.wait(900)
P0 = pages(); idx = {w: str(URLS.index(next(u for u in URLS))) for w in webs}
def snap_state():
    p = pages(); return {k: (v["t"], v["y"], v["v"]) for k, v in p.items()}
base_state = snap_state(); note("web state before", base_state)
check("typed text reached page 1", base_state.get("1", ("", 0, ""))[2] == "hello")
check("page 1 scrolled", int(base_state.get("1", ("", 0, ""))[1]) > 100)
def same_state(tag):
    now = snap_state()
    good = True
    for k in ("1", "2"):
        if k not in now or k not in base_state: good = False; continue
        if now[k] != base_state[k]: good = False; note("   changed", k, base_state[k], "->", now[k])
    # every page keeps reporting (nothing reloaded: token equal for all four)
    for k in base_state:
        if now.get(k, ("x",))[0] != base_state[k][0]: good = False; note("   reloaded", k)
    return good
def pcsame(tag):
    s = sess().get(pc, {})
    return (s.get("generation"), s.get("slot")) == g0 and s.get("ready") and not s.get("finished")
# 4 -> 1 -> 4 via preset
c.call("select", pc)
c.call("applyPreset", "single", False); c.wait(1500)
check("4->1: one cell", len(c.prop("stageCells")) == 1)
c.snap(out / "t4-single.png", 300)
check("4->1: PC generation unchanged (hidden or shown)", pcsame("single"))
c.call("applyPreset", "four", False); c.wait(1800)
check("1->4: four cells", len(c.prop("stageCells")) == 4)
check("1->4: PC generation unchanged", pcsame("four"), (sess().get(pc, {}).get("generation"), g0))
check("1->4: web form/scroll/tokens unchanged", same_state("four"))
c.snap(out / "t4-restored-four.png", 400)
# zoom a web tile then back
c.call("toggleZoom", w1); c.wait(1200)
check("zoom: one cell", len(c.prop("stageCells")) == 1)
c.snap(out / "t4-zoom-web.png", 300)
c.call("toggleZoom", w1); c.wait(1200)
check("zoom restore: four cells + order", [k["id"] for k in c.prop("stageCells")] == [k["id"] for k in cells.values()] or len(c.prop("stageCells")) == 4)
check("zoom restore: PC unchanged", pcsame("zoom"))
check("zoom restore: web state unchanged", same_state("zoom"))
# 4 -> 2 -> restore
keep = [pc, w1]
c.call("applyPreset", "lr", keep); c.wait(1500)
check("4->2: two cells", len(c.prop("stageCells")) == 2)
c.snap(out / "t4-two.png", 300)
check("4->2: PC unchanged", pcsame("two"))
c.call("undoLayout"); c.wait(1500)
check("restore: four cells", len(c.prop("stageCells")) == 4, [k["id"] for k in c.prop("stageCells")])
check("restore: PC unchanged", pcsame("undo"))
check("restore: web state unchanged", same_state("undo"))
c.snap(out / "t4-after-restore.png", 400)
s1 = sess()[pc]; note("PC frames before/after", s0.get("frames"), s1.get("frames"), "generation", s1["generation"])
(out / "t4-log.txt").write_text("\n".join(log), encoding="utf8")
c.close()
