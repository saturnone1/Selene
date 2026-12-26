# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Verify both input channels against the actual QML and DLL in each build."""
from qt_probe import *

def state():
    return [r.property(k) for k in ('chosen','sourceId','destId','resizeMode')]

def actions():
    rows=[]
    def visit(obj):
        if not obj or not obj.isValid() or obj.state().invisible:return
        a=obj.actionInterface()
        if a and obj.text(QAccessible.Name).startswith("현재 칸 "):
            p=obj.rect()
            rows.append((obj.text(QAccessible.Name),p.x(),p.y(),p.width(),p.height(),a))
        for i in range(obj.childCount()):visit(obj.child(i))
    visit(QAccessible.queryAccessibleInterface(v))
    return rows

report=(out/'edges.jsonl').open('w',encoding='utf8')
for width,height in [(960,640),(1280,840)]:
    for value,idx in [(10,0),(90,1)]:
        tag=f'edge-{width}-{value}'
        v.resize(width,height)
        r.setProperty('page',1)
        doc=dict(version=1,language='한국어',activePane='A',presets=[],registeredHosts={'192.0.2.100:47989':{'name':'Desk'}},defaults={},panes=[dict(id=k) for k in 'ABCDEFGHI'],layout=dict(direction='vertical',children=[dict(direction='horizontal',children=[dict(pane=k) for k in row]) for row in ['ABC','DEF','GHI']]))
        result=b.call(dict(op='save',doc=doc))
        assert result['ok'],result
        b.completed.emit('init',json.dumps(result))
        b.poll()
        r.setProperty('page',3)
        QTest.qWait(150)
        click(82,150)
        tree=snapshot(tag+'-grips')
        grip=next(t for t in tree if '분할 비율 조절 1' in t['name'])
        click(grip['x']+20,grip['y']+20)
        QTest.keyClick(v,Qt.Key_A,Qt.ControlModifier)
        type_text(str(value))
        QTest.keyClick(v,Qt.Key_Return)
        snapshot(tag+'-editing')
        original=state()
        assert original[3]
        assert not actions(),[(a[:5]) for a in actions()]
        click(width-160,216+70*idx)
        click(45 if idx==0 else int((width-284)*.62),220)
        assert state()==original
        print(json.dumps(dict(tag=tag,editing=True,actions=0,before=original,after=state())),file=report,flush=True)
        click(82,150)
        snapshot(tag+'-finished')
        target='현재 칸 0'+str(idx+1)
        for route in ['tile','list']:
            row=next(a for a in actions() if a[0].startswith(target) and (a[1]>width-270)==(route=='list'))
            before=state()
            assert row[3]>=44 and row[4]>=44,row
            row[5].doAction('Press')
            QTest.qWait(150)
            after=state()
            assert after[1]=='AB'[idx] and after[2]=='',after
            QTest.keyClick(v,Qt.Key_Escape)
            QTest.qWait(80)
            assert state()[1]==''
            click(row[1]+12,row[2]+20)
            assert state()==after
            QTest.keyClick(v,Qt.Key_Escape)
            QTest.qWait(80)
            print(json.dumps(dict(tag=tag,route=route,rect=row[1:5],before=before,press=after,click=after)),file=report,flush=True)
        # Re-enter resize mode after obtaining an accessibility reference,
        # then replay its Press as an assistive client with cached data might do.
        cached=[a for a in actions() if a[0].startswith(target)]
        assert len(cached)==2
        click(82,150)
        original=state()
        assert original[3] and not actions()
        with (out/'cached-actions.jsonl').open('a') as trace:
            for row in cached:
                row[5].doAction('Press')
                QTest.qWait(80)
                after=state()
                assert after==original
                click(row[1]+10,row[2]+16)
                assert state()==original
                print(json.dumps(dict(tag=tag,rect=row[1:5],before=original,afterPress=after,afterClick=state())),file=trace)
        click(82,150)
        r.setProperty('page',1)
        tree=snapshot(tag+'-split')
        assert any(t['name'].startswith(target) and t['w']>=44 for t in tree)
report.close()
b.stop()
v.close()
