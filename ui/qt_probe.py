# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Local Qt accessibility inspection on the packaged QML and engine, no OS preference changes."""
import os,sys,tempfile,json
os.environ.update(QT_QPA_PLATFORM="offscreen",QT_QUICK_BACKEND="software",QT_ACCESSIBILITY="1")
from types import SimpleNamespace
import main
from main import *
from PySide6.QtTest import QTest
from PySide6.QtCore import QPoint
from PySide6.QtGui import QAccessible
base=root.parent
build=sys.argv[1]
out=base/"handoff/ui"/os.getenv("ML_TEST_OUTPUT",build)
out.mkdir(exist_ok=True)
main.bin_dir=base/os.getenv("ML_TEST_DIR","builds")/build/"Moonlight"
main.root=main.bin_dir
app=QGuiApplication([])
QFontDatabase.addApplicationFont(str(main.bin_dir/"assets/font.ttf"))
QFontDatabase.addApplicationFont("C:/Windows/Fonts/arial.ttf")
v=QQuickView()
v.setResizeMode(QQuickView.SizeRootObjectToView)
tmp=tempfile.TemporaryDirectory()
probe_mode=os.getenv("ML_PROBE_MODE","default")
b=Bridge(v,SimpleNamespace(profile=Path(tmp.name)/"test.json",identity_dir=None,mode=probe_mode))
v.installEventFilter(b)
for k,x in dict(bridge=b,directMode=probe_mode=="direct",offline=True,connectVisible=False,buildId=build).items():v.rootContext().setContextProperty(k,x)
v.setSource(QUrl.fromLocalFile(str(main.bin_dir/"Shell.qml")))
r=v.rootObject().findChild(QObject,"workspace")
v.resize(960,640)
v.show()
b.start()
def snapshot(name):
    QTest.qWait(240)
    assert v.grabWindow().save(str(out/('ui-'+name+'.png')))
    tree=[]
    def walk(q):
        if not q or not q.isValid() or q.state().invisible:return
        bounds=q.rect()
        tree.append(dict(role=q.role().name,name=q.text(QAccessible.Name),description=q.text(QAccessible.Description),expanded=bool(q.state().expanded),pressed=bool(q.state().pressed),selected=bool(q.state().selected),focused=bool(q.state().focused),x=bounds.x(),y=bounds.y(),w=bounds.width(),h=bounds.height()))
        for i in range(q.childCount()):walk(q.child(i))
    walk(QAccessible.queryAccessibleInterface(v))
    (out/('tree-'+name+'.json')).write_text(json.dumps(tree,ensure_ascii=False,indent=1),encoding='utf8')
    print(name,len(tree),len([t for t in tree if t['role']=='Graphic']),[t['name'] for t in tree if t['focused']])
    return tree
def click(x,y):
    QTest.mouseClick(v,Qt.LeftButton,Qt.NoModifier,QPoint(x,y))
    QTest.qWait(65)
def type_text(s):
    for ch in s:QTest.keyClick(v,ord(ch))


