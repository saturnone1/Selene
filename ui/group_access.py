# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Inspect actual rendered labels, hit focus, tooltips and registration controls."""
from qt_probe import *
from layout_group import make,cases
from PySide6.QtCore import QPointF
from layout_preview import ids

def walk(o):
    if o.isVisible():
        yield o
        for child in o.childItems():yield from walk(child)
def load(d):
    r.setProperty('page',1)
    res=b.call(dict(op='save',doc=d));assert res['ok']
    b.completed.emit('init',json.dumps(res));b.poll()
def record(tag,**data):
    with (out/(probe_mode+'-checks.jsonl')).open('a',encoding='utf8') as f:print(json.dumps(dict(tag=tag,**data),ensure_ascii=False),file=f)
def visual(tag,order):
    QTest.qWait(180)
    items=list(walk(r))
    groups=[]
    for key in ('layoutEndpoint','layoutRow'):
        labels=[x for x in items if x.objectName()==key]
        assert all(not x.property('truncated') and x.implicitWidth()<=x.width()+1 for x in labels),key
        groups.append([x.property('text') for x in labels if x.property('text')!='빈 화면'])
    assert len(set(groups[0]))==len(groups[0])>=3 and sorted(groups[0])==sorted(groups[1]),groups
    record(tag,order=order,mapLabels=groups[0],rowLabels=groups[1])
    return groups[0]
def menu():
    v.resize(960,640)
    for lang in ('ja','zh_cn'):
        for theme in ('light','dark'):
            addr='127.0.0.1:42401'
            load(dict(version=1,language=lang,activePane='A',panes=[dict(id='A',host=addr,app='Desktop')],layout={'pane':'A'},defaults={},presets=[],appearance={'fontSize':18,'theme':theme},registeredHosts={addr:{'name':'Studio'}}))
            r.openHost(addr)
            for page in (6,8):
                r.setProperty('page',page)
                tag=f'{probe_mode}-{lang}-{theme}-{page}'
                tree=snapshot(tag)
                controls=[x for x in tree if x['role']=='Button' and x['y']>80]
                labels=[x['name'] for x in controls]
                assert len(controls)>=6 and all(x['x']>=0 and x['x']+x['w']<=964 and x['h']>=44 for x in controls),controls
                assert not any(any(k in label for k in ('Status','Apps','Pane ','Assign','Manage','Check host','Show hidden','Favorite','Clear input')) for label in labels)
                cut=[x.property('text') for x in walk(r) if x.property('truncated') and x.property('text')]
                record(tag,controls=labels,cut=cut)
                assert not cut,cut
def layout():
    for w,h in [(960,640),(1280,840)]:
        v.resize(w,h)
        for case in cases:
            d=make(case);load(d);r.setProperty('page',3)
            tag=f'{probe_mode}-{case}-{w}'
            order=ids(d['layout'])
            initial=visual(tag+'-start',order)
            QTest.mouseMove(v,QPoint(w-150,285));QTest.qWait(450)
            tree=snapshot(tag+'-hover')
            for a in d['registeredHosts']:
                assert sum(a in x['name'] for x in tree if x['role']=='Button')==2
            QTest.mouseMove(v,QPoint(10,10))
            for _ in range(70):
                QTest.keyClick(v,Qt.Key_Tab);QTest.qWait(18)
                focus=v.activeFocusItem()
                if focus and focus.objectName().startswith('현재 칸 02') and focus.width()==230:break
            else:raise AssertionError('Tab')
            tree=snapshot(tag+'-tab')
            addr=d['panes'][ord(order[1])-65]['host']
            assert any(x['focused'] and addr in x['name'] for x in tree)
            QTest.keyClick(v,Qt.Key_Return);click(w-150,426)
            moved=visual(tag+'-draft',order[0]+order[3]+order[2]+order[1])
            assert sorted(moved)==sorted(initial)
            tree=snapshot(tag+'-draft')
            assert sum(x['role']=='Button' and '→' in x['name'] and addr in x['name'] for x in tree)==4
            click(w-305,h-40)
try:
    QTest.qWait(180)
    menu()
    if not os.getenv('ML_MENU_ONLY'):layout()
    d=make('three')
    north=d['panes'][3]['host'];del d['registeredHosts'][north]
    d['activePane']='D';d['panes'][3]={'id':'D'}
    load(d);r.setProperty('page',3)
    QTest.qWait(200)
    snapshot(probe_mode+'-before-add')
    r.select('D');r.add(north,'Studio');assert r.assign(north,'Desktop')
    r.setProperty('page',3)
    assert sorted(visual(probe_mode+'-after-add','DCBA'))==['eleven','north','twelve']
    snapshot(probe_mode+'-after-add')
finally:b.stop();v.close()
