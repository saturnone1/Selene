# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Phase 1A/1B invariants for ui/sharing.py. Fake engine, temp dirs, no real clipboard."""
import sys
import tempfile
from pathlib import Path
from unittest.mock import patch
sys.path.insert(0, str(Path(__file__).resolve().parent))
import plain_clipboard as clip
from sharing import Sharing, new_path


def session(pid, gen=1, ready=True):
    return dict(id=pid, generation=gen, ready=ready, finished=False)


A, B = dict(id="a", generation=1, label="01 A"), dict(id="b", generation=1, label="02 B")
SESSIONS = [session("a"), session("b")]


class Engine:
    """Records engine calls; the test decides how each transfer ends."""
    def __init__(self):
        self.calls, self.texts = [], {}
        self.final = {}

    def __call__(self, request):
        self.calls.append(request)
        if request["op"] == "transferText":
            return dict(ok=True, text=self.texts[request["jobId"]])
        return dict(ok=True)

    def state(self, share, status="done", **extra):
        job = share.current["meta"]
        return dict(ok=True, sessions=SESSIONS,
                    transfer=dict(jobId=job["jobId"], status=status, bytesDone=3, bytesTotal=3, message="", **extra))


def make(tmp):
    engine = Engine()
    return Sharing(engine, lambda: 1, base=tmp), engine


def drive(share, engine, sessions=SESSIONS, status="done", **extra):
    """Poll until the queue is empty, finishing every engine job with `status`."""
    for _ in range(20):
        state = dict(ok=True, sessions=sessions)
        if share.current:
            state = engine.state(share, status, **extra)
            job = share.current
            if job["action"] == "receiveText" and job["meta"]["stage"] == 1:
                engine.texts[job["meta"]["jobId"]] = "hello " + job["meta"]["jobId"][:4]
        share.poll(state)
        if not share.current and not any(j["meta"]["status"] == "queued" for j in share.jobs):
            return


def forbid_clipboard():
    def boom(*a, **k):
        raise AssertionError("local clipboard touched")
    return patch.multiple(clip, read=boom, publish=boom, sequence=boom)


with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
    root = Path(tmp)

    # P0: a receive path is always fresh; an existing file is neither replaced nor accepted.
    existing = root / "report.txt"
    existing.write_text("keep")
    assert new_path(existing).name == "report (1).txt"
    (root / "report (1).txt").write_text("keep too")
    assert new_path(existing).name == "report (2).txt"
    share, engine = make(root / "relay")
    r = share.command(dict(op="transfer", id="a", generation=1, action="receive", path=str(existing),
                           remote="report.txt", confirmed=True), SESSIONS)
    assert not r["ok"] and "exists" in r["error"], r
    assert existing.read_text() == "keep" and not share.jobs
    r = share.command(dict(op="transfer", id="a", generation=1, action="receive", path=str(new_path(existing)),
                           remote="report.txt", confirmed=True), SESSIONS)
    assert r["ok"], r
    print("receive: fresh path accepted, existing file rejected and preserved")

    # P0: unread text is never overwritten by later transfers; read/copy/delete are separate.
    share, engine = make(root / "relay2")
    for _ in range(2):
        assert share.command(dict(op="share", action="receiveText", source=A, targets=[None], confirmed=True),
                             SESSIONS)["ok"]
        drive(share, engine)
    assert len(share.inbox) == 2 and all(v["unread"] for v in share.inbox.values())
    first, second = list(share.inbox)
    assert share.command(dict(op="transferText", jobId=first), SESSIONS)["text"].startswith("hello")
    assert not share.inbox[first]["unread"] and share.inbox[second]["unread"]
    with patch.multiple(clip, sequence=lambda: 5, publish=lambda h, s, t: engine.calls.append(("pub", t))):
        assert share.command(dict(op="copyReceived", jobId=second), SESSIONS)["ok"]
    assert ("pub", share.inbox[second]["text"]) in engine.calls
    assert share.command(dict(op="deleteReceived", jobId=first), SESSIONS)["ok"] and first not in share.inbox
    assert second in share.inbox
    print("inbox: unread text kept across transfers; read/copy/delete are separate")

    # A -> B text relay never reads, writes or even samples the local clipboard.
    share, engine = make(root / "relay3")
    with forbid_clipboard():
        r = share.command(dict(op="share", action="receiveText", source=A, targets=[B], confirmed=True), SESSIONS)
        assert r["ok"], r
        drive(share, engine)
    sent = [c for c in engine.calls if c.get("action") == "sendText"]
    assert sent and sent[0]["id"] == "b" and sent[0]["text"].startswith("hello"), engine.calls
    assert not share.inbox
    print("relay: A -> B text relayed, local clipboard untouched")

    # Generation mismatch (reconnect) is rejected before anything runs, and in-flight too.
    share, engine = make(root / "relay4")
    stale = dict(B, generation=0)
    r = share.command(dict(op="share", action="receiveText", source=A, targets=[stale], confirmed=True), SESSIONS)
    assert not r["ok"] and not share.jobs, r
    assert share.command(dict(op="share", action="receiveText", source=A, targets=[B]), SESSIONS)["ok"] is False
    assert share.command(dict(op="share", action="receiveText", source=A, targets=[B], confirmed=True), SESSIONS)["ok"]
    drive(share, engine, sessions=[session("a"), session("b", gen=2)])
    assert share.jobs[0]["meta"]["status"] == "stale", share.jobs[0]["meta"]
    assert not [c for c in engine.calls if c.get("action") == "sendText"]
    print("generation: mismatched/reconnected target blocked")

    # File queue: one job per file x target under one groupId, serial, cancelable, failed-only retry.
    files = []
    for n in range(2):
        f = root / f"f{n}.bin"
        f.write_bytes(b"x" * 3)
        files.append(str(f))
    share, engine = make(root / "relay5")
    r = share.command(dict(op="share", action="send", source=None, targets=[A, B], paths=files, confirmed=True),
                      SESSIONS)
    assert r["ok"] and len(share.jobs) == 4
    assert len({j["meta"]["groupId"] for j in share.jobs}) == 1 and len({j["meta"]["jobId"] for j in share.jobs}) == 4
    share.poll(dict(ok=True, sessions=SESSIONS))
    assert [j["meta"]["status"] for j in share.jobs].count("running") == 1  # serial
    queued = [j for j in share.jobs if j["meta"]["status"] == "queued"][0]["meta"]["jobId"]
    assert share.command(dict(op="cancelTransfer", jobId=queued), SESSIONS)["ok"]
    assert [j for j in share.jobs if j["meta"]["jobId"] == queued][0]["meta"]["status"] == "canceled"
    drive(share, engine, status="failed")
    statuses = [j["meta"]["status"] for j in share.jobs]
    assert statuses.count("failed") == 3 and statuses.count("canceled") == 1, statuses
    group = share.jobs[0]["meta"]["groupId"]
    assert share.command(dict(op="retryGroup", groupId=group), SESSIONS)["ok"]
    assert [j["meta"]["status"] for j in share.jobs].count("queued") == 3
    drive(share, engine)
    final = [j["meta"]["status"] for j in share.jobs]
    assert final.count("done") == 3 and final.count("canceled") == 1, final
    print("queue: serial, per-file/target, cancel, retry only failed targets")

    # A -> local temp -> B file relay: temp is dedicated, source untouched, cleaned on every exit path.
    share, engine = make(root / "relay6")
    base = share.store.base
    assert share.command(dict(op="share", action="receive", source=A, targets=[B], paths=[""], remote="a.bin",
                              confirmed=True), SESSIONS)["ok"]
    share.poll(dict(ok=True, sessions=SESSIONS))
    stage1 = engine.calls[-1]
    assert stage1["action"] == "receive" and Path(stage1["path"]).parent.parent == base, stage1
    assert Path(stage1["path"]).parent.exists()
    Path(stage1["path"]).write_bytes(b"abc")
    share.poll(engine.state(share, "done", verified="sha"))
    stage2 = engine.calls[-1]
    assert stage2["action"] == "forward" and stage2["id"] == "b" and stage2["path"] == stage1["path"], stage2
    share.poll(engine.state(share, "done"))
    assert share.jobs[-1]["meta"]["status"] == "done"
    assert list(base.glob("job-*")) == [], "temp left after completion"

    assert share.command(dict(op="share", action="receive", source=A, targets=[B], paths=[""], remote="a.bin",
                              confirmed=True), SESSIONS)["ok"]
    share.poll(dict(ok=True, sessions=SESSIONS))
    assert list(base.glob("job-*"))
    share.command(dict(op="cancelTransfer"), SESSIONS)
    share.poll(engine.state(share, "done"))
    assert list(base.glob("job-*")) == [] and share.jobs[-1]["meta"]["status"] == "canceled"

    assert share.command(dict(op="share", action="receive", source=A, targets=[B], paths=[""], remote="a.bin",
                              confirmed=True), SESSIONS)["ok"]
    share.poll(dict(ok=True, sessions=SESSIONS))
    leftover = list(base.glob("job-*"))[0]
    share.store.guard.close()  # simulate a crashed process: the lock is gone, the folder remains
    reaper = Sharing(Engine(), lambda: 1, base=root / "relay6")
    assert not leftover.exists(), "restart did not reap stale relay folder"
    print("relay file: temp cleaned on done, cancel and restart; source never touched")
print("sharing checks passed")
