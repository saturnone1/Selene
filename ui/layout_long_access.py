# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Real QML controls, QTest hover/Tab, packaged profile and QAccessible names."""
from qt_probe import *
from layout_long import longcase
try:
    QTest.qWait(220)
    for width,height in [(960,640),(1280,840)]:
        v.resize(width,height)
        for case in ['hosts','ports']:
            r.setProperty('page',1)
            d=longcase(case)
            addrs=list(d['registeredHosts'])
            res=b.call(dict(op='save',doc=d));assert res['ok']
            b.completed.emit('init',json.dumps(res));b.poll();r.setProperty('page',3);QTest.qWait(180)
            tag=f'{probe_mode}-{case}-{width}'
            QTest.mouseMove(v,QPoint(width-150,215));QTest.qWait(500)
            tree=snapshot(tag+'-hover')
            print('hover',[(x['role'],x['name']) for x in tree if addrs[1] in x['name'] and x['role']!='Button'])
            QTest.mouseMove(v,QPoint(20,20));QTest.qWait(100)
            for i in range(80):
                QTest.keyClick(v,Qt.Key_Tab);QTest.qWait(30)
                focus=v.activeFocusItem()
                if focus and focus.objectName().startswith("현재 칸 01") and focus.width()==230:break
            else:raise AssertionError("tab")
            tree=snapshot(tag+'-tab')
            assert any(t['focused'] and addrs[1] in t['name'] for t in tree)
            QTest.keyClick(v,Qt.Key_Return);QTest.qWait(100);click(width-150,426)
            tree=snapshot(tag+'-draft')
            moved=[x for x in tree if x['role']=='Button' and x['name'].startswith('현재 칸 ') and '→' in x['name']]
            assert len(moved)==4 and all(all(addr in x['name'] for addr in addrs) for x in moved)
            click(width-305,height-40)
finally:b.stop();v.close()
