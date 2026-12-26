# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
from qt_probe import *
from layout_preview import cases,fixture
try:
    QTest.qWait(250)
    for case in cases:
        r.setProperty('page',1)
        result=b.call(dict(op='save',doc=fixture(case)))
        assert result['ok']
        b.completed.emit('init',json.dumps(result));b.poll()
        r.setProperty('page',3);QTest.qWait(200)
        click(160,255);click(480,460)
        tree=snapshot(probe_mode+'-'+case)
        names=[t['name'] for t in tree if t['role']=='Button' and t['name'].startswith('현재 칸 ')]
        print(names[:4])
        assert len(names)==8 and names[:4]==names[4:]
        for i,name in enumerate(names[:4],1):
            assert name.startswith(f'현재 칸 {i:02}')
            if i in (1,4):
                assert f'{5-i:02} → {i:02}' in name
                if case=='same':assert all(x in name for x in ('192.0.2.1:47989','192.0.2.2:47989'))
            else:assert '→' not in name and '예정' not in name
        click(655,600)
finally:
    b.stop();v.close()
