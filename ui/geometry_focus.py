# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
from qt_probe import *
from PySide6.QtGui import QWheelEvent
from PySide6.QtCore import QPointF
def snap(tag):
    tree=snapshot(tag)
    focus=v.activeFocusItem()
    p=focus.mapToScene(QPointF())
    print(tag,focus.objectName(),p,flush=True)
    return focus.objectName(),p.y()

def key(code,mod=Qt.NoModifier):
    QTest.keyClick(v,code,mod)
    QTest.qWait(200)

def theme(name):
    addr='192.0.2.44:47989'
    doc=dict(version=1,language='ko',activePane='A',panes=[dict(id='A')],layout={'pane':'A'},presets=[],defaults={},registeredHosts={addr:{}},appearance={'theme':name})
    result=b.call(dict(op='save',doc=doc));assert result['ok']
    b.completed.emit('init',json.dumps(result));b.poll()
    r.setProperty('page',2);QTest.qWait(200)
    pos=QPoint(300,216)
    QTest.mouseMove(v,pos);QTest.mousePress(v,Qt.LeftButton,Qt.NoModifier,pos)
    snap(name+'-pressed')
    QTest.mouseRelease(v,Qt.LeftButton,Qt.NoModifier,QPoint(300,129))
try:
    QTest.qWait(220)
    for name in ['light','dark']:theme(name)
    r.setProperty('page',4);QTest.qWait(220)
    click(820,186);key(Qt.Key_Down);key(Qt.Key_Return)
    snap('initial')
    for action in ['rail','wheel']:
        if action=='rail':
            QTest.mousePress(v,Qt.LeftButton,Qt.NoModifier,QPoint(933,184))
            for y in range(194,386,10):QTest.mouseMove(v,QPoint(933,y),12)
            QTest.mouseRelease(v,Qt.LeftButton,Qt.NoModifier,QPoint(933,386))
        else:
            for _ in range(int(os.getenv("ML_WHEEL_STEPS",4))):
                pos=QPointF(700,360)
                ev=QWheelEvent(pos,pos,QPoint(),QPoint(0,120),Qt.NoButton,Qt.NoModifier,Qt.NoScrollPhase,False)
                app.sendEvent(v,ev);QTest.qWait(140)
        QTest.qWait(380)
        snap(action)
        for k,mod,label in [(Qt.Key_Return,Qt.NoModifier,'enter'),(Qt.Key_Escape,Qt.NoModifier,'esc'),(Qt.Key_Tab,Qt.NoModifier,'tab'),(Qt.Key_Tab,Qt.ShiftModifier,'back')]:
            key(k,mod);snap(action+'-'+label)
finally:b.stop();v.close()

