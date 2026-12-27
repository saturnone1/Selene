# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""HDR output of the workspace windows.

Qt Quick draws a window into an 8-bit sRGB swap chain. While an HDR stream runs and a window is on a
monitor in HDR mode, that window gets an scRGB (16-bit float) swap chain instead, and Main.qml and
Shell.qml turn the finished scene, pictures and controls together, into scRGB with the shaders in
assets/hdr. Qt picks the swap chain format when it creates one, so the window is hidden and shown
once; its handle stays the same.
"""
from PySide6.QtCore import Q_ARG, QMetaObject, QTimer, Qt
from PySide6.QtGui import QGuiApplication, QRhiSwapChain, QWindow
from PySide6.QtQuick import QSGRendererInterface
from shiboken6 import isValid

# linear: the swap chain is scRGB. on: its monitor is in HDR mode. The rest is in nits: SDR white and
# peak for the picture shader, SDR white for the window shader.
SDR = dict(linear=False, on=False, white=203.0, display=203.0, output=80.0)


SCRGB = QRhiSwapChain.Format.HDRExtendedSrgbLinear


def takes_scrgb(window):
    chain = window.swapChain()
    return bool(chain) and chain.isFormatSupported(SCRGB)


def is_scrgb(window):
    chain = window.swapChain()
    return bool(chain) and chain.format() == SCRGB


class HdrWindows:
    def __init__(self, call, changed, prepare):
        self.call, self.changed, self.prepare = call, changed, prepare
        self.windows = []
        self.states = {}
        self.refused = {}
        self.busy = False
        self.output = False

    def add(self, window):
        self.windows = [w for w in self.windows if isValid(w)]
        self.states = {w: s for w, s in self.states.items() if isValid(w)}
        self.refused = {w: s for w, s in self.refused.items() if isValid(w)}
        if window not in self.windows:
            self.windows.append(window)

    def state(self, window):
        return self.states.get(window, SDR)

    @staticmethod
    def supported(window):
        return (QGuiApplication.platformName() == "windows"
                and window.rendererInterface().graphicsApi() == QSGRendererInterface.Direct3D11)

    def poll(self, streaming):
        """Follow the monitors. `streaming`: a session sends HDR pictures now."""
        if self.busy or not (streaming or self.states or self.output):
            return
        self.add(self.windows[0])
        for window in self.windows:
            if not window.isExposed() or window.visibility() == QWindow.Minimized or not self.supported(window):
                continue
            display = self.call(dict(op="display", hwnd=int(window.winId())))
            hdr = bool(display.get("hdr"))
            if window in self.states:
                self.update(window, display if hdr else None)
            elif not hdr:
                self.refused.pop(window, None)
            elif (streaming and not self.refused.get(window) and takes_scrgb(window)
                  and QGuiApplication.mouseButtons() == Qt.NoButton):
                self.convert(window, display)
                break  # one window at a time
        self.publish(streaming)

    def publish(self, streaming):
        # Every window can show the packed pictures; without an HDR one the engine tone maps.
        output = streaming and any(s["on"] for s in self.states.values())
        if output != self.output:
            self.output = output
            self.call(dict(op="hdrOutput", on=output))

    def update(self, window, display):
        if display:
            white = min(1000.0, max(80.0, display.get("white") or 80.0))
            peak = display.get("peak") or 0
            # Some monitors report nothing useful; leave the highlights to those.
            state = dict(linear=True, on=True, white=white, display=float(peak) if peak >= 200 else 10000.0, output=white)
        else:
            # The scRGB swap chain stays: on an SDR monitor its 1.0 is SDR white.
            state = dict(SDR, linear=True)
        if self.states.get(window) != state:
            self.states[window] = state
            self.changed()

    def convert(self, window, display):
        """Give the window an scRGB swap chain."""
        self.busy = True
        self.prepare()
        active = window.isActive()
        keep = window.isPersistentGraphics(), window.isPersistentSceneGraph()
        window.setPersistentGraphics(False)
        window.setPersistentSceneGraph(False)
        # A str: Qt would not get a QByteArray out of Python bytes.
        window.setProperty("_qt_sg_hdr_format", "scrgb")
        # Hiding waits for the render thread, which may need the Python lock. The event loop calls
        # these without holding it; calling hide() from here can deadlock.
        QMetaObject.invokeMethod(window, "hide", Qt.QueuedConnection)
        QMetaObject.invokeMethod(window, "setVisible", Qt.QueuedConnection, Q_ARG(bool, True))

        def finish(tries):
            if not isValid(window):
                self.busy = False
                return
            if tries and not (window.isExposed() and window.swapChain()):
                QTimer.singleShot(200, lambda: finish(tries - 1))
                return
            self.busy = False
            window.setPersistentGraphics(keep[0])
            window.setPersistentSceneGraph(keep[1])
            if active:
                window.requestActivate()
            if is_scrgb(window):
                self.update(window, display)
                self.publish(True)
            else:
                window.setProperty("_qt_sg_hdr_format", None)
                self.refused[window] = True

        QTimer.singleShot(400, lambda: finish(15))
