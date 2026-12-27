# SPDX-License-Identifier: GPL-3.0-only
"""Serial share jobs. Only metadata crosses the state/trace boundary."""
from pathlib import Path
from uuid import uuid4
import msvcrt
import shutil
import tempfile

import plain_clipboard as clipboard


def new_path(path):
    path = Path(path)
    if not path.is_absolute():
        raise ValueError("Choose an absolute destination")
    candidate = path
    n = 1
    while candidate.exists() or candidate.is_symlink():
        candidate = path.with_name(f"{path.stem} ({n}){path.suffix}")
        n += 1
    return candidate


class RelayStore:
    """One disposable directory per process. Don't reap a live peer's files."""
    def __init__(self, base):
        self.base = Path(base) / "Moonlight-Relay-v1"
        self.base.mkdir(parents=True, exist_ok=True)
        if self.base.is_symlink() or self.base.is_junction():
            raise ValueError("Invalid relay directory")
        for folder in self.base.glob("job-*"):
            if folder.is_symlink() or folder.is_junction() or not folder.is_dir():
                continue
            try:
                with (folder / ".lock").open("r+b") as guard:
                    msvcrt.locking(guard.fileno(), msvcrt.LK_NBLCK, 1)
                    (folder / "payload").unlink(missing_ok=True)
                shutil.rmtree(folder)
            except OSError:
                pass  # Another process holds the lock, or cleanup must wait.
        self.folder = None

    def allocate(self):
        self.folder = Path(tempfile.mkdtemp(prefix="job-", dir=self.base))
        self.guard = (self.folder / ".lock").open("x+b")
        msvcrt.locking(self.guard.fileno(), msvcrt.LK_NBLCK, 1)
        return str(self.folder / "payload")

    def clear(self):
        if self.folder:
            self.guard.close()
            shutil.rmtree(self.folder, ignore_errors=True)
            self.folder = None


def connected(ref, sessions):
    return any(s["id"] == ref["id"] and s["generation"] == ref["generation"]
               and s.get("ready") and not s.get("finished") for s in sessions)


class Sharing:
    def __init__(self, call, hwnd, base=None):
        self.call, self.hwnd = call, hwnd
        self.store = RelayStore(base or tempfile.gettempdir())
        self.jobs = []
        self.inbox = {}
        self.current = None

    def command(self, request, sessions):
        try:
            return self._command(request, sessions)
        except (ValueError, KeyError, OSError, StopIteration, TypeError) as error:
            return dict(ok=False, error=str(error) or "Transfer no longer available")

    def _command(self, r, sessions):
        op = r["op"]
        if op in ("transfer", "share"):
            if r.get("confirmed") is not True:
                raise ValueError("Confirmation required")
            if op == "transfer":  # Management page, including durable moves.
                peer = dict(id=r["id"], generation=r["generation"], label=r.get("label", r["id"]))
                incoming = r["action"] in ("receive", "moveFrom", "receiveText")
                r = dict(r, source=peer if incoming else None, targets=[None if incoming else peer],
                         paths=[r.get("path", "")])
            src, targets = r.get("source"), r["targets"]
            action = r["action"]
            text = action in ("sendText", "receiveText", "text")
            paths = [""] if text else r["paths"]
            if not targets or not paths or len(paths)*len(targets) > 256:
                raise ValueError("Choose 1–256 transfers")
            for dst in targets:
                if (not src and not dst) or (src and dst and src["id"] == dst["id"]):
                    raise ValueError("Choose different endpoints")
                if not all(connected(x, sessions) for x in (src, dst) if x):
                    raise ValueError("Session changed")
            body, seq = None, None
            if text and not src:
                body = clipboard.read(self.hwnd()) if r.get("clipboard") else clipboard.validate(r["text"])
            if text and src and None in targets and r.get("clipboard"):
                seq = clipboard.sequence()
                if not seq:
                    raise ValueError("Clipboard unavailable")
            group = uuid4().hex
            pending = []
            for path in paths:
                for dst in targets:
                    relay = bool(src and dst)
                    remote = r.get("remote", "")
                    if not text:
                        if src and not remote:
                            raise ValueError("Remote filename required")
                        if not src and not Path(path).is_file():
                            raise ValueError(f"Not a file: {path}")
                        if not dst and new_path(path) != Path(path):
                            raise ValueError("Destination already exists")
                    kind = ("receiveText" if src else "sendText") if text else (
                        action if action in ("moveFrom", "moveTo") else ("receive" if src else "send"))
                    label = lambda ref: ref.get("label", ref["id"]) if ref else "Local"
                    meta = dict(jobId=uuid4().hex, groupId=group, status="queued", stage=1, action=kind,
                                stages=2 if relay else 1, bytesDone=0, bytesTotal=0,
                                route=f"{label(src)} → {label(dst)}", name="Text" if text else remote or Path(path).name,
                                path="" if relay else path, message="")
                    pending.append(dict(meta=meta, src=src, dst=dst, action=kind, path=path,
                                        remote=remote, body=body, seq=seq))
            self.jobs.extend(pending)
            return dict(ok=True, groupId=group)
        if op in ("transferText", "copyReceived", "deleteReceived"):
            key = r["jobId"]
            item = self.inbox[key]
            if op == "deleteReceived":
                del self.inbox[key]
                return dict(ok=True)
            if op == "copyReceived":
                seq = clipboard.sequence()
                if not seq:
                    raise ValueError("Clipboard unavailable")
                clipboard.publish(self.hwnd(), seq, item["text"])
            item["unread"] = False
            return dict(ok=True, text=item["text"] if op == "transferText" else "")
        if op == "retryGroup":
            failed = [job for job in self.jobs if job["meta"]["groupId"] == r["groupId"]
                      and job["meta"]["status"] == "failed" and job["meta"]["retryable"]]
            if not failed:
                raise ValueError("No failed files to retry")
            for job in failed:
                job["meta"].update(status="queued", stage=1, bytesDone=0, bytesTotal=0, message="")
            return dict(ok=True)
        if op == "cancelTransfer":
            key = r.get("jobId")
            job = next(j for j in self.jobs if (j["meta"]["jobId"] == key if key else j is self.current))
            if job is self.current:
                result = self.call(dict(op=op, jobId=key or job["meta"]["jobId"]))
                if result.get("ok"):
                    job["meta"]["status"] = "canceling"
                return result
            if job["meta"]["status"] != "queued":
                raise ValueError("Job already finished")
            job["meta"]["status"] = "canceled"
            job["body"] = None
            return dict(ok=True)
        raise ValueError("Unknown sharing command")

    def finish(self, status, message):
        job = self.current
        meta = job["meta"]
        meta.update(status=status, message=message,
                    retryable=status == "failed" and job["action"] in ("send", "receive"))
        job["body"] = None
        self.store.clear()
        self.current = None

    def start(self, sessions):
        job = self.current
        meta = job["meta"]
        src, dst = job["src"], job["dst"]
        if not all(connected(x, sessions) for x in (src, dst) if x):
            self.finish("stale", "Session changed")
            return
        second = meta["stage"] == 2
        ref = dst if second else src or dst
        action = job["action"]
        path = job["path"]
        if second:
            action = "sendText" if action == "receiveText" else "forward"
        if src and dst and action in ("receive", "forward"):
            path = str(self.store.folder / "payload") if second else self.store.allocate()
        result = self.call(dict(op="transfer", action=action, confirmed=True, jobId=meta["jobId"],
                                id=ref["id"], generation=ref["generation"], remote=job["remote"],
                                path=path, text=job["body"] or "", verified=job.get("verified")))
        if not result.get("ok"):
            self.finish("failed", result.get("error", "Transfer rejected"))
            return
        job["body"] = None
        meta.update(status="running", bytesDone=0, bytesTotal=0, message="")

    def advance(self, state):
        sessions = state.get("sessions", [])
        raw = state.get("transfer") or {}
        if self.current:
            job = self.current
            m = job["meta"]
            if raw.get("jobId") != m["jobId"]:
                self.finish("unconfirmed", "Transfer identity changed")
                return
            m.update(bytesDone=raw.get("bytesDone", 0), bytesTotal=raw.get("bytesTotal", 0),
                     message=raw.get("message", ""))
            if raw["status"] == "running":
                return
            text = None
            if job["action"] == "receiveText" and m["stage"] == 1:
                request = dict(op="transferText", jobId=m["jobId"])
                result = self.call(request)
                if result.get("ok"):
                    text = result["text"]
                    self.call(dict(request, op="deleteTransferText"))
            if raw.get("unconfirmed") or raw.get("sourceRetained"):
                self.finish("unconfirmed" if raw.get("unconfirmed") else "retained", m["message"])
            elif raw["status"] != "done":
                self.finish(raw["status"], m["message"])
            elif m["status"] == "canceling" and m["stage"] < m["stages"]:
                self.finish("canceled", "Relay canceled")
            elif job["action"] == "receiveText" and m["stage"] == 1 and text is None:
                self.finish("failed", "No received text")
            elif m["stage"] < m["stages"]:
                m["stage"] = 2
                job["verified"] = raw.get("verified")
                job["body"] = text
                self.start(sessions)
            else:
                if text is not None:
                    self.inbox[m["jobId"]] = dict(text=text, unread=True, route=m["route"])
                    if job["seq"]:
                        if not connected(job["src"], sessions):
                            self.finish("stale", "Session changed. Text kept in inbox.")
                            return
                        try:
                            clipboard.publish(self.hwnd(), job["seq"], text)
                        except (ValueError, OSError):
                            self.finish("conflict", "Clipboard changed. Text kept in inbox.")
                            return
                self.finish("done", m["message"])
        if not self.current:
            self.current = next((j for j in self.jobs if j["meta"]["status"] == "queued"), None)
            if self.current:
                self.start(sessions)

    def poll(self, state):
        if not state.get("ok"):
            return
        try:
            self.advance(state)
        except (OSError, ValueError) as error:
            if self.current:
                self.finish("failed", str(error))
        state["sharing"] = [j["meta"] for j in self.jobs]
        state["inbox"] = [dict(jobId=k, route=v["route"], unread=v["unread"])
                          for k, v in self.inbox.items()]
        if self.current:
            state["transfer"] = dict(self.current["meta"], status="running")
        elif self.jobs:
            state["transfer"] = self.jobs[-1]["meta"]

