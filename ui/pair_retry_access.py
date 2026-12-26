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
    record(**result)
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
    if os.getenv('ML_RESTART_GUARD'):doc['pairReviewHosts']=[addresses[0]]
    if large:doc['appearance']={'fontSize':18,'theme':'light'}
    result=b.call(dict(op='save',doc=doc));assert result['ok']
    b.completed.emit('init',json.dumps(result));b.poll();r.setProperty('page',1);QTest.qWait(180)
def record(**fields):
    with (out/(probe_mode+'-access.jsonl')).open('a',encoding='utf8') as stream:
        print(json.dumps(dict(mode=probe_mode,large=large,**fields),ensure_ascii=False),file=stream)
def verifyPopup(lang):
    item=lambda name:r.findChild(QObject,name)
    dlg=item('pairRetry')
    assert dlg.property('opened')
    cancel=item('retryDismiss');confirm=item('retryStart');body=item('retryExplanation')
    assert cancel.property('keyFocused')
    names=[]
    def walk(q):
        if not q or not q.isValid() or q.state().invisible:return
        names.append((q.role().name,q.text(QAccessible.Name)))
        for i in range(q.childCount()):walk(q.child(i))
    walk(QAccessible.queryAccessibleInterface(v))
    assert not any(n.startswith('PIN ') for _,n in names)
    heading=dlg.property('heading')
    description=dlg.property('explanation')
    buttons=[n for role,n in names if role=='Button']
    ok=all(a.property('label') in buttons for a in [cancel,confirm])
    q=body.mapToScene(QPointF(0,body.height())).y()
    first=cancel.mapToScene(QPointF()).y()
    record(stage='dialog',lang=lang,heading=heading,explanation=description,buttonsExposed=ok,hasTitle=any(n==heading for role,n in names),hasDescription=any(n==description for role,n in names),minWidth=min(cancel.width(),confirm.width()),height=confirm.height(),clearance=first-q,initialFocus='cancel',pairCalls=calls.count('pair'))
    assert ok and any(n==heading for role,n in names) and any(n==description for role,n in names)
    assert not body.property('truncated') and q<first and min(cancel.width(),confirm.width(),confirm.height())>=44
    assert v.grabWindow().save(str(out/f'{probe_mode}-{lang}-{int(large)}.png'))
    QTest.keyClick(v,Qt.Key_Tab);QTest.qWait(70)
    assert confirm.property('keyFocused')
    QTest.keyClick(v,Qt.Key_Tab,Qt.ShiftModifier);QTest.qWait(70)
    assert cancel.property('keyFocused')
    QTest.keyClick(v,Qt.Key_Escape);QTest.qWait(230)
    assert not dlg.property('visible') and item('pairAction').property('keyFocused')
folder=Path(tmp.name)
for k in ('USERPROFILE','HOME','APPDATA','LOCALAPPDATA','TEMP','TMP'):os.environ[k]=str(folder)
if os.getenv('ML_RESTART_GUARD'):
    try:
        QTest.qWait(300)
        calls=[]
        original=b.call
        def observe(obj):
            calls.append(obj['op'])
            assert obj['op']!='pair'
            return original(obj)
        b.call=observe
        for large in (False,True):
            for lang in ('ko','English','he','ckb','ja','zh_cn'):
                load(lang)
                QTest.keyClick(v,Qt.Key_F5);QTest.qWait(250)
                verifyPopup(lang)
                if os.getenv('ML_GUIDANCE'):
                    r.notePair('127.0.0.1:42401','failed')
                    QTest.qWait(150)
                    inspect('failed',False)
                    tree=snapshot(f'{probe_mode}-{lang}-{int(large)}-failed')
                    label=r.findChild(QObject,'pairStatus').property('text')
                    assert any(x['name']==label for x in tree)
                    assert r.property('rtl')==(lang in ('he','ckb'))
                    if lang!='English':assert 'If you already' not in label
                    record(stage='failed-copy',lang=lang,text=label,rtl=r.property('rtl'),accessible=True)
                    QTest.keyClick(v,Qt.Key_Escape);QTest.qWait(120)
                    assert r.property('page')==2
                assert not r.property('pin') and 'pair' not in calls
    finally:
        b.stop();v.close()
    sys.exit(0)
peer=Host(42401,folder)
try:
    QTest.qWait(300)
    original=b.call
    calls=[]
    def count(obj):
        calls.append(obj['op'])
        return original(obj)
    b.call=count
    for large in (False,True):
        for lang in ('ko','English','he','ckb','ja','zh_cn'):
            calls.clear()
            load(lang)
            QTest.keyClick(v,Qt.Key_F5);QTest.qWait(280)
            first=inspect('pending',True)
            for _ in range(4):
                QTest.keyClick(v,Qt.Key_F5);tap('pairAction')
            assert first==inspect('again',True)
            assert calls.count('pair')==1 and peer.count()==1
            r.openHost('127.0.0.1:42461');QTest.qWait(110)
            inspect('other',False)
            tap('pairReturn')
            assert first==inspect('returned',True)
            tap('pairCancel');QTest.qWait(150)
            inspect('cancelled',False)
            assert calls.count('cancelPair')==1 and peer.count()==1
            QTest.keyClick(v,Qt.Key_F5);QTest.qWait(250)
            verifyPopup(lang)
            assert calls.count('pair')==1 and peer.count()==1
            peer.decline()
            tap('pairAction');QTest.qWait(180)
            assert calls.count('pair')==1 and peer.count()==0
            tap('retryStart');QTest.qWait(180)
            inspect('restart',True)
            assert calls.count('pair')==2 and peer.count()==1
            peer.decline();QTest.qWait(220)
            inspect('declined',False)
finally:
    b.stop();v.close();peer.close()
