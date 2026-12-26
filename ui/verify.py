# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
import os,sys,tempfile
os.environ.update(QT_QPA_PLATFORM="offscreen",QT_QUICK_BACKEND="software")
from types import SimpleNamespace
import main
from main import *
from PySide6.QtTest import QTest
from PySide6.QtCore import QPoint
base=root.parent
build=sys.argv[1]
out=base/"handoff/ui"/build
out.mkdir(exist_ok=True)
main.bin_dir=base/"builds"/build/"Moonlight"
if not main.bin_dir.exists():main.bin_dir=base/".cache/r03-bin"
app=QGuiApplication([])
QFontDatabase.addApplicationFont(str(root/"assets/font.ttf"))
v=QQuickView()
v.setResizeMode(QQuickView.SizeRootObjectToView)
tmp=tempfile.TemporaryDirectory()
b=Bridge(v,SimpleNamespace(profile=Path(tmp.name)/"test.json",identity_dir=None,mode="default"))
v.installEventFilter(b)
for k,x in dict(bridge=b,buildId=build,connectVisible=False,directMode=False,offline=True).items():v.rootContext().setContextProperty(k,x)
v.setSource(QUrl.fromLocalFile(str(root/"Main.qml")))
print([x.toString() for x in v.errors()]);r=v.rootObject()
v.resize(960,640)
v.show()
b.start()
def snap(name):
    QTest.qWait(210)
    print(name,r.property("page"),r.property("message"),flush=True)
    v.grabWindow().save(str(out/(name+".png")))
def click(x,y):
    QTest.mouseClick(v,Qt.LeftButton,Qt.NoModifier,QPoint(x,y))
    QTest.qWait(75)
snap("welcome")
click(480,387)
snap("address")
if r.property("page")==5:
    for key in "127.0.0.1":QTest.keyClick(v,ord(key))
    QTest.keyClick(v,Qt.Key_Return)
    snap("registered")
for i,name in enumerate(["studio","split","devices","layout","settings"]):
    r.setProperty("page",i)
    snap(name)
b.stop()
v.close()


