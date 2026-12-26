# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
import sys
from PySide6.QtGui import QGuiApplication, QImage, QPainter
from PySide6.QtSvg import QSvgRenderer
from PySide6.QtCore import Qt
app=QGuiApplication([])
def render(svg,n):
    r=QSvgRenderer(svg); im=QImage(n,n,QImage.Format_ARGB32); im.fill(0)
    p=QPainter(im); p.setRenderHints(QPainter.Antialiasing|QPainter.SmoothPixmapTransform); r.render(p); p.end(); return im
if __name__=="__main__":
    svg,out,n=sys.argv[1],sys.argv[2],int(sys.argv[3]); render(svg,n).save(out)
