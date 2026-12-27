import argparse
import plain_clipboard
from workspace import SessionLog
import tempfile
import time
import cli
import hostos
from hdr import HdrWindows
import portable
try:
    from PySide6.QtWebEngineQuick import QtWebEngineQuick
except ImportError:
    QtWebEngineQuick = None  # Qt publishes no WebEngine for Windows on ARM.
import ctypes as c
import json
import os
from pathlib import Path
import sys
from concurrent.futures import ThreadPoolExecutor
from PySide6.QtCore import QObject, Property, Signal, Slot, QSize, QUrl, QTimer, QEvent, Qt
from PySide6.QtGui import QFontDatabase, QGuiApplication, QImage, QFontInfo, QIcon, QEventPoint
from PySide6.QtQuick import QQuickView, QQuickImageProvider, QQuickItem
from PySide6 import QtQml

frozen = getattr(sys, "frozen", False)
root = Path(sys.executable if frozen else __file__).resolve().parent
bin_dir = root if frozen else root.parent / "engine/bin"
version = (root / "build-id.txt").read_text().strip() if frozen else "dev"
U32, U64, ptr = c.c_uint32, c.c_uint64, c.POINTER


class WebPressScope(QQuickItem):
    pressedHere = Signal()

    def __init__(self, parent=None):
        super().__init__(parent)
        self.setFiltersChildMouseEvents(True)

    def childMouseEventFilter(self, item, event):
        # Observe the actual recipient before Chromium accepts the click.
        if event.type() in (QEvent.MouseButtonPress, QEvent.MouseButtonDblClick, QEvent.TouchBegin):
            self.pressedHere.emit()
        return False


QtQml.qmlRegisterType(WebPressScope, "Moonlight.Input", 1, 0, "WebPressScope")


class TouchSurface(QQuickItem):
    touchPacket = Signal(str)
    touchCanceled = Signal()

    def __init__(self, parent=None):
        super().__init__(parent)
        self.setAcceptTouchEvents(True)
        self.setAcceptedMouseButtons(Qt.NoButton)

    def _emit_points(self, event, force_phase=None):
        w = max(1.0, float(self.width()))
        h = max(1.0, float(self.height()))
        span = max(w, h)
        for pt in event.points():
            state = pt.state()
            if force_phase:
                phase = force_phase
            elif state == QEventPoint.State.Pressed:
                phase = "begin"
            elif state == QEventPoint.State.Updated:
                phase = "move"
            elif state == QEventPoint.State.Released:
                phase = "end"
            else:
                continue
            pos = pt.position()
            nx = min(1.0, max(0.0, pos.x() / w))
            ny = min(1.0, max(0.0, pos.y() / h))
            dia = pt.ellipseDiameters()
            ew = max(0.0, float(dia.width())) if dia.isValid() else 0.0
            eh = max(0.0, float(dia.height())) if dia.isValid() else 0.0
            pressure = min(1.0, max(0.0, float(pt.pressure())))
            msg = dict(
                kind="touch",
                finger=int(pt.id()) & 0xffffffff,
                phase=phase,
                x=round(pos.x()),
                y=round(pos.y()),
                width=round(w),
                height=round(h),
                nx=nx,
                ny=ny,
                pressure=pressure,
                major=min(1.0, max(ew, eh) / span),
                minor=min(1.0, min(ew, eh) / span),
            )
            rot = float(pt.rotation())
            if 0.0 <= rot <= 360.0 and rot != 0.0:
                msg["rotation"] = round(rot)
            self.touchPacket.emit(json.dumps(msg))

    def touchEvent(self, event):
        if not self.isEnabled():
            event.ignore()
            return
        if event.type() == QEvent.TouchCancel:
            self._emit_points(event, "cancel")
            self.touchCanceled.emit()
        else:
            self._emit_points(event)
        event.accept()


QtQml.qmlRegisterType(TouchSurface, "Moonlight.Input", 1, 0, "TouchSurface")


class Frames(QQuickImageProvider):
    def __init__(self):
        super().__init__(QQuickImageProvider.Image)
        self.data = {}

    def requestImage(self, key, size, requested):
        image = self.data.get(key.rsplit("/",1)[0], QImage())
        size.setWidth(image.width())
        size.setHeight(image.height())
        return image


class Bridge(QObject):
    changed = Signal(str)
    closeRequested = Signal()
    command = Signal(str)
    completed = Signal(str, str)
    frame = Signal(str, str, int, int)
    failed = Signal(str)
    released = Signal()
    textScaleChanged = Signal(float)
    motionChanged = Signal(bool)
    topEdgeTouch = Signal(QObject)
    hdrChanged = Signal()

    def __init__(self, view, args):
        super().__init__(view)
        self.view = view
        self.provider = Frames()
        view.engine().addImageProvider("stream", self.provider)
        self.buffers = {}
        self.sessions = []
        self.active = ""
        self.pool = ThreadPoolExecutor(2)
        self.timer = QTimer(self)
        self.timer.timeout.connect(self.poll)
        self.refresh = QTimer(self)
        self.refresh.setTimerType(Qt.PreciseTimer)
        self.refresh.timeout.connect(self.frames)
        self.args = args
        self.dll = None
        self.last = ""
        self.next_scale_check = 0
        self.current_scale = 1.0
        self.motion_off = None
        self.background = ""
        self.held = set()
        self.released_keys = set()
        self.one_chord = False
        self.generation = 0
        self.mouse_motion = False
        self.edge_touch_windows = set()
        self.edge_bar_windows = set()
        self.edge_menu_windows = set()
        self.trace = os.environ.get("MOON151_TRACE")
        self.last_trace = None
        self.clip_request = None
        self.video_surfaces = {}
        self.hdr = HdrWindows(self.call, self.hdrChanged.emit, self.unlock)
        self.hdr.add(view)
        self.next_hdr_check = 0
        view.frameSwapped.connect(self.rendered)
        self.defer_close = False
        self.bindings = {}
        self.host_key = Qt.Key_F12
        self.host_held = False
        self.consumed = set()
        self.log = None
        self.input_window = view
        self.icon = QIcon()
        for n in (16, 24, 32, 48, 64, 128, 256):
            f = root / f"assets/icon/moonlight-{n}.png"
            if f.exists():
                self.icon.addFile(str(f))
        ico = root / "assets/icon/moonlight.ico"
        if self.icon.isNull() and ico.exists():
            self.icon = QIcon(str(ico))

    @Property(str, constant=True)
    def portable(self):
        return str(getattr(self.args, "portable", None) or "")

    @Property(bool, constant=True)
    def portableNotice(self):
        return bool(self.portable) and not getattr(self.args, "stream", None) and portable.Notice(self.args.portable).due()

    @Slot()
    def portableNoticeShown(self):
        portable.Notice(self.args.portable).shown()

    @Slot(QObject)
    def watch(self, win):
        # A detached window shares the engine session: its keys go through the same filter and carry its own icon.
        if win is None:
            return
        win.installEventFilter(self)
        win.setIcon(self.icon)
        self.hdr.add(win)

    @Slot(QObject, result="QVariantMap")
    def hdrState(self, win):
        return self.hdr.state(win)

    @Slot(QObject)
    def useWindow(self, win):
        self.input_window = win if win is not None else self.view

    @Slot(bool)
    def recover(self, fresh):
        if self.timer.isActive():
            return
        if fresh:
            base = Path(self.args.profile).resolve().parent
            recovery = Path(tempfile.mkdtemp(dir=base,prefix="recovery-"))
            self.args.profile = str(recovery / "workspace.json")
            self.args.identity_dir = str(recovery / "identity")
            self.view.setTitle(f"Moonlight · {version} / {self.args.mode} · {recovery.name}")
        self.start()

    def load_runtime(self):
        if self.dll:
            return
        self.dll, self.libraries = hostos.load_engine(bin_dir)
        self.dll.ml_call.argtypes = [c.c_char_p]
        self.dll.ml_call.restype = c.c_char_p
        self.dll.ml_frame.argtypes = [U32, ptr(U64), ptr(U32), ptr(U32), c.c_void_p, c.c_size_t]

    def import_workspace(self):
        dest = Path(self.args.profile).resolve()
        if dest.exists() or Path(str(dest)+".web-v2.json").exists():
            raise ValueError("Import requires a new destination profile")
        self.load_runtime()
        with tempfile.TemporaryDirectory(prefix="Moonlight151-import-") as tmp:
            result = self.call(dict(op="init", profile=str(Path(tmp)/"scratch.json"),
                                    identity=str(Path(tmp)/"identity"), mode=self.args.mode))
            if not result.get("ok"):
                raise ValueError(result["error"])
            try:
                dest.parent.mkdir(parents=True, exist_ok=True)
                result = self.call(dict(op="import", path=str(Path(self.args.source).resolve()), dest=str(dest),
                                        hosts=str(Path(self.args.qt_hosts).resolve()) if self.args.qt_hosts else None))
                if not result.get("ok"):
                    raise ValueError(result["error"])
            finally:
                self.call(dict(op="shutdown"))

    def start(self):
        try:
            self.load_runtime()
            p = Path(self.args.profile).resolve()
            p.parent.mkdir(parents=True, exist_ok=True)
            self.log = SessionLog(p)
            identity = Path(self.args.identity_dir or p.parent / "identity").resolve()
            identity.mkdir(parents=True, exist_ok=True)
            result = self.call(dict(op="init", profile=str(p), identity=str(identity), mode=self.args.mode))
            if result.get("ok"):
                self.timer.start(100)
                if getattr(self.args, "stream", None):
                    address, title = self.args.stream
                    doc = dict(result["doc"], **self.args.stream_doc)
                    pane = doc["panes"][0]
                    pane.update(host=address, app=title)
                    result = self.call(dict(op="apply", doc=doc))
                    if result.get("ok"):
                        self.completed.emit("init", json.dumps(result))
                        resp = self.call(dict(op="connect", id=pane["id"]))
                        if not resp.get("ok"):
                            self.failed.emit(resp["error"])
                        self.poll()
                        return
                if self.args.layout:
                    loaded = self.call(dict(op="preset", id=result["doc"].get("activePane") or result["doc"]["panes"][0]["id"],
                                            presetId=self.args.layout))
                    if loaded.get("ok"):
                        loaded = self.call(dict(op="save", doc=loaded["doc"]))
                    if loaded.get("ok"):
                        result = dict(ok=True, doc=loaded.get("doc", result["doc"]))
                    else:
                        self.args.message = loaded["error"]
                self.poll()
            self.completed.emit("init", json.dumps(result))
            if self.args.message:
                self.failed.emit(self.args.message)
        except Exception as exc:
            self.completed.emit("init",json.dumps({"ok":False,"error":str(exc)}))

    def call(self, obj):
        return json.loads(self.dll.ml_call(json.dumps(obj, ensure_ascii=False).encode()))

    @Slot(result=str)
    def translations(self):
        tables = json.loads((root / "assets/legacy_locales.json").read_text(encoding="utf8"))
        tables["en"] = json.loads((root / "assets/en.json").read_text(encoding="utf8"))
        return json.dumps(tables, ensure_ascii=False)

    activation_attempts = 0
    foreground_rejected = False

    @Slot(str, result=str)
    def send(self, raw):
        obj = json.loads(raw)
        if obj["op"] == "activate":
            obj.update(hostos.capture_target(self.input_window or self.view) or {})
            before = hostos.foreground()
        if obj["op"] == "saveAs":
            dest = Path(obj.get("path", ""))
            if not dest.is_absolute():
                return json.dumps(dict(ok=False,error="An absolute destination path is required"))
            obj["path"] = str(dest.resolve())
        if obj["op"] in ("hostStatus", "probe", "scan", "apps", "quitApp", "ready", "resolve", "cover"):
            def work():
                try:
                    if obj["op"] == "hostStatus":
                        resolved = self.call(dict(op="resolve", address=obj["address"]))
                        result = self.call(dict(op="ready", address=resolved["address"])) if resolved.get("ok") else resolved
                        result["address"] = obj["address"]
                    else:
                        result = self.call(obj)
                except Exception as exc:
                    result = dict(ok=False, error=str(exc))
                result.setdefault("address", obj.get("address", ""))
                result["appId"] = obj.get("appId", 0)
                result["requestId"] = obj.get("requestId", 0)
                self.completed.emit(obj["op"], json.dumps(result))
            self.pool.submit(work)
            return "{}"
        clip = None
        if obj["op"] == "transfer" and obj.pop("clipboard", False):
            if obj.get("confirmed") is not True or obj.get("action") not in ("sendText","receiveText"):
                return json.dumps(dict(ok=False,error="Confirm clipboard transfer"))
            try:
                if obj["action"] == "sendText":
                    obj["text"] = plain_clipboard.read(int(self.view.winId()))
                else:
                    seq = plain_clipboard.sequence()
                    if not seq:
                        raise ValueError("Cannot verify clipboard sequence")
                    clip = (obj["id"],obj["generation"],seq)
            except (OSError, ValueError):
                return json.dumps(dict(ok=False,error="Clipboard unavailable. Check plain Unicode text and the 64 KiB limit."))
        result = self.call(obj)
        if result.get("ok") and obj["op"] in ("transfer","cancelTransfer"):
            self.clip_request = clip
        if obj["op"] == "saveAs" and result.get("ok"):
            self.args.profile = result["path"]
            self.log = SessionLog(Path(self.args.profile))
        if obj["op"] == "activate":
            self.activation_attempts += 1
            # The DLL shares this error between several checks. Require an
            # observed foreground mismatch on both sides of this request.
            self.foreground_rejected = (
                "hwnd" in obj and not result.get("ok")
                and result.get("error") == "Relative mouse requires the focused Qt window on its owner thread"
                and before != obj["hwnd"] and hostos.foreground() != obj["hwnd"]
            )
            if self.foreground_rejected:
                result["foregroundRejected"] = True
            if result.get("ok"):
                self.generation = obj["generation"]
            else:
                self.one_chord = False
        self.poll()
        return json.dumps(result)

    @Slot(result=float)
    def textScale(self):
        font_scale = QFontInfo(QGuiApplication.font()).pixelSize()/16.0
        return min(2.25,max(1.0,font_scale,hostos.text_scale()))

    @staticmethod
    def systemMotionOff():
        return hostos.motion_off()

    def poll(self):
        if time.monotonic() > self.next_scale_check:
            self.next_scale_check = time.monotonic()+1
            scale = self.textScale()
            if scale != self.current_scale:
                self.current_scale = scale
                self.textScaleChanged.emit(scale)
            off = self.systemMotionOff()
            if off != self.motion_off:
                self.motion_off = off
                self.motionChanged.emit(off)
        state = self.call(dict(op="state"))
        job = state.get("transfer") or {}
        if self.clip_request and job.get("status") != "running":
            pane,gen,seq = self.clip_request
            self.clip_request = None
            if job.get("status") == "done":
                received = self.call(dict(op="transferText"))
                valid = any(s["id"] == pane and s["generation"] == gen and s["ready"] and not s["finished"]
                            for s in state.get("sessions", []))
                if valid and (job.get("id"),job.get("generation")) == (pane,gen) and received.get("ok"):
                    try:
                        plain_clipboard.publish(int(self.view.winId()),seq,received["text"])
                    except (ValueError,OSError):
                        self.failed.emit("Local clipboard changed or unavailable. Received text discarded.")
                else:
                    self.failed.emit("Session changed or no text received. Clipboard unchanged.")
        if self.log:
            self.log.update(state.get("sessions", []))
            state["history"] = self.log.history
            if self.log.error:
                self.failed.emit(self.log.error)
                self.log.error = None
        if time.monotonic() >= self.next_hdr_check:
            self.next_hdr_check = time.monotonic() + 1
            self.hdr.poll(any(s.get("hdr") and s["ready"] and not s["finished"] for s in state.get("sessions", [])))
        raw = json.dumps(state)
        if raw == self.last and not self.trace:
            return
        self.last = raw
        self.background = state.get("backgroundController", "")
        self.active = state.get("active", "")
        if not self.active:
            # The engine releases held keys on the departing PC.
            self.released_keys.update(self.held)
            self.held.clear()
        self.sessions = state.get("sessions", [])
        if self.sessions and not self.refresh.isActive():
            self.refresh.start(8)
        if not self.sessions:
            self.refresh.stop()
        if self.trace:
            event = dict(selected=state.get("selected"), active=self.active, releasing=state.get("releasing"),
                         focused=self.view.isActive(), fullscreen=self.view.visibility()==QQuickView.FullScreen,
                         systemCapture=state.get("systemCapture"), backgroundController=self.background,
                         activationAttempts=self.activation_attempts, lastForegroundRejected=self.foreground_rejected,
                         rawMouse=bool(state.get("rawMouse")),
                         probeStatus=(state.get("hardwareProbe") or {}).get("status"),
                         probeWarning=bool((state.get("hardwareProbe") or {}).get("warning")),
                         presentation=[[s["id"],s["generation"],s.get("vsync"),s.get("framePacing"),s.get("pacedFrames"),s.get("compositorFlushes")] for s in self.sessions],
                         quality=[[s["id"],s["generation"],s.get("recoveries"),bool(s.get("qualityWarning"))] for s in self.sessions],
                         releaseStatus=(state.get("release") or {}).get("status"),
                         decoders=[[s["id"], s.get("decoder")] for s in self.sessions],
                         sessions=[[s["id"], s["generation"], s["ready"], s["finished"]] for s in self.sessions])
            if event != self.last_trace:
                self.last_trace = event
                with open(self.trace, "a", encoding="utf8") as f:
                    print(json.dumps(dict(build=version, at=time.time_ns()//1000000, **event)), file=f)
        self.changed.emit(raw)

    def frames(self):
        if self.active or self.background:
            self.call(dict(op="gamepad"))
        keep = set()
        for s in self.sessions:
            if not s["ready"] or s["finished"]:
                continue
            key = str(s["slot"])
            keep.add(key)
            tag = (s["id"], s["generation"])
            if key not in self.buffers or self.buffers[key][0] != tag:
                self.buffers[key] = [tag, U64(), bytearray()]
            _, seq, data = self.buffers[key]
            w, h = U32(), U32()
            for _ in range(2):
                dest = (c.c_ubyte * len(data)).from_buffer(data)
                status = self.dll.ml_frame(s["slot"], c.byref(seq), c.byref(w), c.byref(h), dest, len(data))
                del dest
                n = w.value * h.value * 4
                if status == -1 and 0 < n <= 134217728:
                    data = self.buffers[key][2] = bytearray(n)
                    continue
                if status in (1, 2) and 0 < n <= len(data):
                    # 2: packed 10-bit words. This format reaches the GPU without any conversion.
                    form = QImage.Format_RGBA8888_Premultiplied if status == 2 else QImage.Format_RGB32
                    self.provider.data[f"{key}/{s['generation']}"] = QImage(data, w.value, h.value, w.value*4, form).copy()
                    self.frame.emit(s["id"], f"image://stream/{key}/{s['generation']}/{seq.value}{'pq' if status == 2 else ''}", w.value, h.value)
                break
        for k in self.buffers.keys() - keep:
            del self.buffers[k]
        for image_key in list(self.provider.data):
            k, generation = image_key.split("/")
            if k not in keep or str(self.buffers[k][0][1]) != generation:
                self.provider.data.pop(image_key, None)

    @Slot(str, result=bool)
    def copyEndpoint(self, address):
        # Only called from an explicit device action. Never inspect existing contents.
        if not address:
            return False
        QGuiApplication.clipboard().setText(address)
        return QGuiApplication.clipboard().ownsClipboard()

    @Slot(int, str)
    def surface(self, token, stream):
        if stream:
            self.video_surfaces[token] = stream
        else:
            self.video_surfaces.pop(token, None)

    @Slot()
    def rendered(self):
        if not self.timer.isActive():
            return
        if self.video_surfaces and self.view.isExposed() and self.view.visibility() != QQuickView.Minimized:
            visible = set(self.video_surfaces.values())
            frames = [dict(id=s["id"], generation=s["generation"]) for s in self.sessions
                      if s.get("vsync") and s["ready"] and not s["finished"]
                      and f"{s['slot']}/{s['generation']}" in visible]
            if frames:
                self.call(dict(op="presented", frames=frames))
        if not self.trace:
            return
        # Timing only. Never copy a host image into the trace.
        with open(self.trace+".render", "a", encoding="ascii") as f:
            print(time.time_ns()//1000000, *(f"{s['slot']}/{s['generation']}/{s['frames']}" for s in self.sessions if s["ready"] and not s["finished"]), file=f)

    @Slot(result=str)
    def systemLocale(self):
        return hostos.ui_language()

    @Slot(str)
    def configureKeys(self, raw):
        d = json.loads(raw)
        host = str(d.get("hostKey") or "F12")
        self.host_key = Qt.Key_F1 + int(host[1:]) - 1 if host in [f"F{i}" for i in range(1,25)] else 0
        self.host_held = False
        self.bindings.clear()
        for name in ("menuShortcut", "fullscreenShortcut"):
            if d.get(name):
                r = self.call(dict(op="shortcut", text=d[name]))
                if r.get("ok"):
                    self.bindings.setdefault((r["key"], r["mods"]), name)

    @Slot(bool)
    def holdClose(self, defer):
        self.defer_close = defer

    @Slot()
    def finishClose(self):
        self.defer_close = False
        QTimer.singleShot(0, self.view.close)

    @Slot()
    def menuEscape(self):
        # Closing the menu restores focus before the key is physically released.
        self.consumed.add(Qt.Key_Escape)

    def management(self, ev):
        key = ev.key()
        up = ev.type() == QEvent.KeyRelease
        override = ev.type() == QEvent.ShortcutOverride
        if ev.isAutoRepeat() and key in self.consumed:
            return True
        if up and key in self.consumed:
            if not ev.isAutoRepeat():
                self.consumed.discard(key)
                if key == self.host_key:
                    self.host_held = False
            return True
        if up:
            return False
        if hostos.virtual_key(ev) == 0xE5:
            return False  # IME composition owns the key; local shortcuts never steal it
        mods = ev.modifiers()
        mask = (1 if mods & Qt.ControlModifier else 0) | (2 if mods & Qt.AltModifier else 0) | (4 if mods & Qt.ShiftModifier else 0)
        code = key - Qt.Key_F1 + 112 if Qt.Key_F1 <= key <= Qt.Key_F24 else key
        action = self.bindings.get((code,mask))
        if key == Qt.Key_Space and mask == 3:
            action = "localMenu"  # reserved: Ctrl+Alt+Space enters local control
        if self.host_held:
            if key in (Qt.Key_M, Qt.Key_F):
                action = "menuShortcut" if key == Qt.Key_M else "fullscreenShortcut"
            elif Qt.Key_1 <= key <= Qt.Key_9 and not self.active:
                action = str(key-Qt.Key_1)
        if not mask and key == self.host_key:
            action = "hold"
        if not action:
            return False
        ev.accept()
        if override or ev.isAutoRepeat() or key in self.consumed:
            return True
        self.consumed.add(key)
        if action == "hold":
            self.host_held = True
        else:
            self.unlock()
            self.command.emit(action)
        return True

    @Slot(result=bool)
    def mouseMotion(self):
        return self.mouse_motion

    @Slot(QObject, bool, bool)
    def topEdgeState(self, win, visible, shown):
        if win is None:
            return
        if visible:
            self.edge_bar_windows.add(win)
        else:
            self.edge_bar_windows.discard(win)
        if visible and shown:
            self.edge_menu_windows.add(win)
        else:
            self.edge_menu_windows.discard(win)

    def eventFilter(self, obj, ev):
        if ev.type() in (QEvent.TouchBegin, QEvent.TouchUpdate, QEvent.TouchEnd, QEvent.TouchCancel):
            if (ev.type() == QEvent.TouchBegin and obj in self.edge_bar_windows
                    and obj not in self.edge_menu_windows
                    and any(0 <= pt.position().y() <= 22 for pt in ev.points())):
                self.edge_touch_windows.add(obj)
            if obj in self.edge_touch_windows:
                if ev.type() == QEvent.TouchEnd:
                    self.edge_touch_windows.discard(obj)
                    self.topEdgeTouch.emit(obj)
                elif ev.type() == QEvent.TouchCancel:
                    self.edge_touch_windows.discard(obj)
                ev.accept()
                return True
        # MouseArea can emit positionChanged for a button transition with no
        # actual motion. Do not retarget an old release to a new generation.
        if ev.type() in (QEvent.MouseMove, QEvent.MouseButtonPress, QEvent.MouseButtonRelease, QEvent.MouseButtonDblClick):
            self.mouse_motion = ev.type() == QEvent.MouseMove
        if ev.type() == QEvent.Close and self.defer_close and obj is self.view:
            ev.ignore()
            self.unlock()
            self.closeRequested.emit()
            return True
        if ev.type() == QEvent.Close:
            self.edge_touch_windows.discard(obj)
            self.edge_bar_windows.discard(obj)
            self.edge_menu_windows.discard(obj)
        if ev.type() in (QEvent.ShortcutOverride, QEvent.KeyPress, QEvent.KeyRelease):
            vk = hostos.virtual_key(ev)
            if vk in self.released_keys:
                if ev.isAutoRepeat():
                    return True
                if ev.type() == QEvent.KeyRelease:
                    self.released_keys.discard(vk)
                    return True
                if ev.type() == QEvent.KeyPress:
                    self.released_keys.discard(vk)  # previous up lost outside the window
            if self.management(ev):
                return True
        if ev.type() in (QEvent.WindowActivate, QEvent.WindowDeactivate) and self.timer.isActive():
            focused = ev.type() == QEvent.WindowActivate
            if not focused:
                self.host_held = False
                self.consumed.clear()
            self.call(dict(op="focus", focused=focused))
            self.poll()
        if not self.active:
            return False
        if ev.type() in (QEvent.KeyPress, QEvent.KeyRelease):
            code = hostos.virtual_key(ev)
            if ev.type() == QEvent.KeyPress and ev.key() in (Qt.Key_Escape, Qt.Key_F9, Qt.Key_F11):
                self.consumed.add(ev.key())
            if ev.key() in (Qt.Key_Escape, Qt.Key_F9):
                self.one_chord = False
                self.unlock()
            elif ev.key() == Qt.Key_F11:
                self.unlock()
                self.window("windowed" if self.view.visibility()==QQuickView.FullScreen else "fullscreen")
            elif code and not ev.isAutoRepeat():
                down = ev.type() == QEvent.KeyPress
                if down:
                    self.held.add(code)
                else:
                    self.held.discard(code)
                self.input(json.dumps(dict(kind="key", code=code, down=down)))
                if self.one_chord and not self.held:
                    self.unlock()
            return True
        return False

    @Slot(str)
    def window(self, mode):
        self.unlock()
        if mode == "fullscreen" and self.view.visibility() != QQuickView.FullScreen:
            self.before_full = (self.view.flags(), self.view.visibility())
            self.view.showFullScreen()
            return
        if mode == "windowed" and self.view.visibility() == QQuickView.FullScreen and hasattr(self, "before_full"):
            flags, previous = self.before_full
            self.view.setFlags(flags)
            (self.view.showMaximized if previous == QQuickView.Maximized else self.view.showNormal)()
            return
        actions = dict(fullscreen=self.view.showFullScreen, windowed=self.view.showNormal,
                       maximized=self.view.showMaximized)
        if mode == "borderless":
            self.view.setFlag(Qt.FramelessWindowHint, True)
            self.view.showMaximized()
        elif mode in actions:
            self.view.setFlag(Qt.FramelessWindowHint, False)
            actions[mode]()

    @Slot(bool)
    def chord(self, value):
        self.one_chord = value

    @Slot(result=bool)
    def holding(self):
        return bool(self.held)

    @Slot()
    def unlock(self):
        self.one_chord = False
        if self.active or self.background:
            self.call(dict(op="release"))
            self.active = ""
            self.poll()
            self.released.emit()

    @Slot(str)
    def input(self, raw):
        if self.active:
            result = self.call(dict(op="input", id=self.active, generation=self.generation, **json.loads(raw)))
            if not result.get("ok"):
                self.unlock()
                self.failed.emit(result.get("error", "입력 전달 실패"))

    def stop(self):
        self.timer.stop()
        self.refresh.stop()
        self.unlock()
        self.pool.shutdown(wait=True, cancel_futures=True)
        if self.dll and hasattr(self.dll,"ml_call"):
            self.call(dict(op="shutdown"))


class PrivatePointerTrace:
    """Opt-in diagnostics for an isolated Win32 desktop without cursor access."""
    @staticmethod
    def attach(app, view, profile):
        from ctypes import wintypes as wt
        from PySide6.QtCore import QAbstractNativeEventFilter, QPointF
        from PySide6.QtGui import QMouseEvent

        user = c.windll.user32
        desktop = c.create_unicode_buffer(256)
        user.GetThreadDesktop.restype = wt.HANDLE
        handle = user.GetThreadDesktop(c.windll.kernel32.GetCurrentThreadId())
        if not user.GetUserObjectInformationW(wt.HANDLE(handle), 2, desktop, c.sizeof(desktop), None):
            return None
        if not desktop.value.startswith("MoonlightFixture"):
            return None

        stream = (Path(profile).parent / f"pointer-{os.getpid()}.jsonl").open("x", encoding="utf8")
        hwnd = int(view.winId())

        class Observer(QAbstractNativeEventFilter):
            def nativeEventFilter(self, kind, address):
                msg = wt.MSG.from_address(int(address))
                if msg.hWnd != hwnd or msg.message not in (512, 513, 514):
                    return False
                x, y = c.c_short(msg.lParam).value, c.c_short(msg.lParam >> 16).value
                pos = QPointF(x, y) / view.devicePixelRatio()
                record = dict(time=time.perf_counter(), msg=int(msg.message), buttons=int(msg.wParam),
                              pid=os.getpid(), hwnd=hwnd, x=x, y=y)
                # Without an input desktop Windows cannot supply the screen pointer to Qt.
                # Translate only unpressed client moves, using their original coordinates.
                translate = msg.message == 512 and not msg.wParam and not user.GetCursorPos(c.byref(wt.POINT()))
                record["translated"] = translate
                if translate:
                    app.postEvent(view, QMouseEvent(QEvent.MouseMove, pos, pos, view.mapToGlobal(pos),
                                                    Qt.NoButton, Qt.NoButton, Qt.NoModifier))
                def sample():
                    if not view.rootObject():
                        return
                    record["sample"] = time.perf_counter()
                    record["cursor"] = view.cursor().shape().name
                    record["items"] = []
                    stack = [view.rootObject()]
                    while stack:
                        item = stack.pop()
                        stack.extend(item.childItems())
                        name = item.objectName()
                        if (name in ("topGrab", "leftGrab", "addGrab", "seamGrab") or name.startswith("move-")) and item.isVisible():
                            record["items"].append([name, item.property("containsMouse"), item.property("pressed"),
                                                    item.cursor().shape().name, item.property("hot")])
                    print(json.dumps(record), file=stream, flush=True)
                QTimer.singleShot(12, sample)
                return (True, 0) if translate else False
        observer = Observer()
        app.installNativeEventFilter(observer)
        return observer


def run():
    # Before argparse, which prints its own messages. A plain start stays silent.
    readable = hostos.console() if len(sys.argv) > 1 else True
    parser = argparse.ArgumentParser(prog="Selene", allow_abbrev=False, formatter_class=argparse.RawDescriptionHelpFormatter,
                                     epilog=cli.parser().format_help())
    parser.add_argument("--profile")
    parser.add_argument("--identity-dir")
    parser.add_argument("--web-profile",action="store_true")
    parser.add_argument("--mode", choices=["default", "direct"], default="default")
    parser.add_argument("--offline-start", action="store_true")
    parser.add_argument("--connect-visible",action="store_true")
    parser.add_argument("--import", dest="source")
    parser.add_argument("--qt-hosts")
    parser.add_argument("command", nargs=argparse.REMAINDER, help="see below")
    args = parser.parse_args()
    args.portable = None if args.profile else portable.data_folder()
    if args.portable:
        portable.enter(args.portable)
    args.profile = args.profile or str(args.portable / "workspace.json" if args.portable
                                       else hostos.data_dir() / "Moonlight151/workspace.json")
    args.stream = args.stream_doc = args.layout = args.message = None
    if args.web_profile and (args.mode != "default" or args.source or args.command
                             or not Path(args.profile + ".web-v2.json").is_file()):
        parser.error("--web-profile requires Default and an existing v2 sibling without import or stream")
    if args.qt_hosts and not args.source:
        parser.error("--qt-hosts requires --import")
    if args.command and args.source:
        parser.error("a command and --import cannot share a profile")
    if args.command:
        profile = Path(args.profile).resolve()
        code, plan, error = cli.run(args.command, lambda: cli.Engine(
            bin_dir, profile, Path(args.identity_dir or profile.parent / "identity").resolve(), args.mode))
        if code is not None and (readable or not (plan or {}).get("window")):
            return code
        plan = plan or {}
        args.stream, args.stream_doc, args.layout, args.message = plan.get("stream"), plan.get("doc"), plan.get("layout"), error
        args.connect_visible = args.connect_visible or plan.get("connect", False)
    if args.stream:
        temporary = tempfile.TemporaryDirectory(prefix="Moonlight151-")
        if not args.identity_dir:
            args.identity_dir = str(Path(args.profile).resolve().parent / "identity")
        args.profile = str(Path(temporary.name) / "stream.json")
    if QtWebEngineQuick:
        QtWebEngineQuick.initialize()
    app = QGuiApplication([sys.argv[0]])
    app.setApplicationName("Moonlight")
    QFontDatabase.addApplicationFont(str(root / "assets/font.ttf"))
    view = QQuickView()
    view.setTitle(f"Moonlight   ·   {version}   /   {args.mode}")
    view.setResizeMode(QQuickView.SizeRootObjectToView)
    bridge = Bridge(view, args)
    if not bridge.icon.isNull():
        app.setWindowIcon(bridge.icon)
        view.setIcon(bridge.icon)
    if args.source:
        try:
            bridge.import_workspace()
        except (OSError, ValueError) as err:
            if sys.stderr:
                print(err, file=sys.stderr)
            return 1
    view.installEventFilter(bridge)
    ctx = view.rootContext()
    ctx.setContextProperty("bridge", bridge)
    ctx.setContextProperty("directMode", args.mode == "direct")
    ctx.setContextProperty("offline", args.offline_start and not args.connect_visible)
    ctx.setContextProperty("connectVisible", args.connect_visible)
    ctx.setContextProperty("buildId",version)
    ctx.setContextProperty("webView", "Web.qml" if QtWebEngineQuick else "WebLink.qml")
    view.setSource(QUrl.fromLocalFile(str(root / "Shell.qml")))
    if not view.rootObject():
        return 1
    view.setMinimumSize(QSize(960, 640))
    if os.environ.get("ML_PRIVATE_POINTER_TRACE") == "1":
        pointer_trace = PrivatePointerTrace.attach(app, view, args.profile)
    view.show()
    view.resize(min(1280, max(960, app.primaryScreen().availableSize().width()-36)),
                min(840, max(640, app.primaryScreen().availableSize().height()-80)))
    QTimer.singleShot(0, bridge.start)
    app.aboutToQuit.connect(bridge.stop)
    return app.exec()


if __name__ == "__main__":
    sys.exit(run())
