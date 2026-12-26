# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Measure F4 hit recipients without writing into the frozen baseline evidence."""
import os,sys
if sys.argv[1]=='151-r06':
 os.environ.setdefault('ML_TEST_OUTPUT','151-r07/before')
from qt_probe import *
from PySide6.QtCore import QPointF
def walk(o):
 if o.isVisible():
  yield o
  for c in o.childItems():yield from walk(c)
def rect(o):
 return [round(x) for x in (*o.mapToScene(QPointF()).toTuple(),o.width(),o.height())]
def obj(k):return next(o for o in walk(r) if o.objectName()==k)
def key(k):QTest.keyClick(v,k);QTest.qWait(170)
def load(lang):
 addr='192.0.2.45:47989'
 doc=dict(version=1,language=lang,activePane='A',panes=[dict(id='A',host=addr,app='Desktop')],layout={'pane':'A'},presets=[],defaults={},registeredHosts={addr:{'name':'Alpha 이름'}})
 result=b.call(dict(op='save',doc=doc));assert result['ok']
 b.completed.emit('init',json.dumps(result));b.poll()
 r.setProperty('page',1);QTest.qWait(150)
try:
 QTest.qWait(180)
 for lang in ['he','ckb','English']:
  load(lang)
  key(Qt.Key_F4)
  for w,h in [(960,640),(1280,840)]:
   v.resize(w,h);QTest.qWait(190)
   tag=f'rail-{lang}-{w}'
   scroller=next(o for o in walk(r) if o.property("contentY")!=None and o.height()>500);scroller.setProperty("contentY",0);QTest.qWait(80);snapshot(tag)
   before=build=='151-r06'
   rail=next(o for o in walk(r) if 'Rail' in o.metaObject().className() or o.objectName()=='managementRail')
   button=obj('Help' if before else obj('helpTrigger').property('label'))
   x,y,width,height=rect(button)
   print(tag,rect(rail),rect(button),flush=True)
   pressed=[]
   for xx in range(x-1,x+width+2):
    QTest.mouseMove(v,QPoint(xx,y+22));QTest.qWait(3)
    QTest.mousePress(v,Qt.LeftButton,Qt.NoModifier,QPoint(xx,y+22))

    if v.mouseGrabberItem()==button:pressed.append(xx)
    QTest.mouseRelease(v,Qt.LeftButton,Qt.NoModifier,QPoint(w//2,y+22))
   assert pressed, (rect(button),v.mouseGrabberItem())
   textboxes=[o for o in walk(r) if o.metaObject().className().startswith('QQuickTextInput')]
   fields=sorted([rect(o) for o in textboxes],key=lambda a:(a[1],a[0]))[:3]
   data=dict(button=rect(button),rail=rect(rail),fields=fields,pressed=pressed)
   if not before:
    content=obj('managementContent')
    assert not [o for o in content.childItems() if o.isVisible() and o.width()>content.width()]
    data['content']=rect(content)
    assert len(pressed)>=44 and pressed==list(range(min(pressed),max(pressed)+1))
    assert not r.findChild(QObject,'managementHelp').property('visible')
   (out/(tag+'.json')).write_text(json.dumps(data))
  v.resize(960,640)
  for page in [2,5,6,8]:
   r.setProperty('address','192.0.2.45:47989');r.setProperty('page',page);snapshot(f'loc-{lang}-{page}')
finally:b.stop();v.close()



