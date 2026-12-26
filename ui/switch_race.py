# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Live QML/DLL race checks. External changes are introduced only on a loopback fixture."""
import os,sys,json,hashlib
from pathlib import Path
from types import SimpleNamespace
os.environ.update(QT_QPA_PLATFORM="offscreen",QT_QUICK_BACKEND="software")
import main
from main import Bridge,QQuickView,QGuiApplication,QFontDatabase,QUrl,QObject
from PySide6.QtCore import Qt,QPoint
from PySide6.QtTest import QTest
base=Path(__file__).resolve().parents[1]
build=sys.argv[1];folder=Path(sys.argv[2])
mode=os.environ['ML_TEST_MODE']
out=base/'handoff/ui'/os.environ['ML_TEST_OUTPUT']
main.root=main.bin_dir=base/os.getenv('ML_TEST_DIR','builds')/build/'Moonlight'
app=QGuiApplication([])
QFontDatabase.addApplicationFont(str(main.bin_dir/'assets/font.ttf'))
v=QQuickView();v.setResizeMode(QQuickView.SizeRootObjectToView)
path=folder/'work.json'
b=Bridge(v,SimpleNamespace(profile=path,identity_dir=folder/'identity',mode=mode.lower()))
v.installEventFilter(b)
for k,x in dict(bridge=b,directMode=mode=='Direct',offline=True,connectVisible=False,buildId=build).items():v.rootContext().setContextProperty(k,x)
v.setSource(QUrl.fromLocalFile(str(main.bin_dir/'Shell.qml')))
r=v.rootObject().findChild(QObject,'workspace')
v.resize(960,640);v.show();b.start()
wait=QTest.qWait
def click(x,y):
 QTest.mouseClick(v,Qt.LeftButton,Qt.NoModifier,QPoint(x,y));wait(450)
def state():
 sessions=b.call(dict(op='state'))['sessions']
 return [dict((k,t[k]) for k in ('id','appId','address','app','generation','ready','finished')) for t in sessions]
def ready():
 for _ in range(120):
  ss=state()
  if ss and ss[0]['ready'] and not ss[0]['finished']:return
  wait(100)
 raise AssertionError(state())
def snapshot(event):
 row=dict(mode=mode,event=event,sessions=state(),pid=(folder/'A/pid').read_text(),sha=hashlib.sha256(path.read_bytes()).hexdigest(),viewAddress=r.property('address'))
 with (out/(mode+'-race.jsonl')).open('a') as f:print(json.dumps(row),file=f)
 assert v.grabWindow().save(str(out/(mode+'-'+event+'.png')))
 row.pop('event')
 return row
try:
 wait(450)
 assert b.call(dict(op='connect',id='A'))['ok'];ready()
 QTest.keyClick(v,Qt.Key_F3);wait(220);click(332,211);click(234,159);wait(400)
 for case in ['address','generation']:
  click(900,400);wait(300)
  assert r.property('waitingLaunch').toVariant()
  orig=snapshot(case+'-pending')
  if case=='address':r.setProperty('address','127.0.0.1:42461')
  else:
   assert b.call(dict(op='reconnect',id='A'))['ok'];ready()
   assert orig['sessions'][0]['generation']!=state()[0]['generation']
  modified=snapshot(case+'-changed')
  click(715,448) if build=="151-r09" else click(683,398);wait(900)
  assert r.property('waitingLaunch') is None
  assert modified==snapshot(case+'-rejected')
  assert modified['sha']==orig['sha'] and modified['pid'].endswith('Desktop')
  r.setProperty('address',orig['viewAddress'])
finally:b.stop();v.close()

