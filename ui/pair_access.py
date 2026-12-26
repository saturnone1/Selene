# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Check real Qt accessible PIN visibility and call count without printing its value."""
from qt_probe import *
from PySide6.QtCore import QPointF
import time
from pair_live import Host
def inspect(label,checkPin):
    item=lambda name:r.findChild(QObject,name)
    a=item('pairAction')
    focus=v.activeFocusItem()
    digits=item('pairDigits')
    status=item('pairStatus')
    name=[]
    def walk(q):
        if not q or not q.isValid() or q.state().invisible:return
        n=q.text(QAccessible.Name)
        if n.startswith('PIN '):name.append(n)
        for i in range(q.childCount()):walk(q.child(i))
    walk(QAccessible.queryAccessibleInterface(v))
    pin=r.property('pin')
    result=dict(stage=label,lang=r.property('languageCode'),visible=digits.isVisible(),accessible=len(name),pairCalls=calls.count('pair'),cancelCalls=calls.count('cancelPair'),focusOnPair=focus.parentItem()==a,truncated=status.property('truncated'),contentFits=status.implicitHeight()<=status.height()+1,appWidth=v.width())
    print(json.dumps(result),flush=True)
    assert result['visible']==checkPin and not result['truncated']
    if checkPin:assert len(name)==1 and name[0].replace(' ','')=='PIN'+pin
    else:assert not name and not pin
    return pin
def tap(name):
    a=r.findChild(QObject,name)
    p=a.mapToScene(QPointF(a.width()/2,a.height()/2)).toPoint()
    click(p.x(),p.y())
def load(lang):
    addresses=['127.0.0.1:42401','127.0.0.1:42461']
    doc=dict(version=1,language=lang,activePane='A',panes=[dict(id='A',host=addresses[0],app='Desktop')],layout={'pane':'A'},presets=[],defaults={},registeredHosts={a:{} for a in addresses})
    result=b.call(dict(op='save',doc=doc));assert result['ok']
    b.completed.emit('init',json.dumps(result));b.poll();r.setProperty('page',1);QTest.qWait(180)
folder=Path(tmp.name)
for k in ('USERPROFILE','HOME','APPDATA','LOCALAPPDATA','TEMP','TMP'):os.environ[k]=str(folder)
peer=Host(42401,folder)
try:
    QTest.qWait(300)
    original=b.call
    calls=[]
    def count(obj):
        calls.append(obj['op'])
        return original(obj)
    b.call=count
    for i,lang in enumerate(('ko','English','he','ckb','ja','zh_cn')):
        calls.clear()
        load(lang)
        QTest.keyClick(v,Qt.Key_F5);QTest.qWait(280)
        first=inspect('pending',True)
        for _ in range(4):
            QTest.keyClick(v,Qt.Key_F5);tap('pairAction')
        assert first==inspect('again',True)
        assert calls.count('pair')==1 and len(peer.req)==i+1
        r.openHost('127.0.0.1:42461');QTest.qWait(110)
        inspect('other',False)
        tap('pairReturn')
        assert first==inspect('returned',True)
        tap('pairCancel');QTest.qWait(150)
        inspect('cancelled',False)
        assert calls.count('cancelPair')==1 and peer.count()==1
        peer.decline()
finally:
    b.stop();v.close();peer.close()
