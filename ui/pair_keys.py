# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Offline checks on the packaged QML and bridge with a synthetic profile."""
from qt_probe import *
try:
    QTest.qWait(250)
    a='127.0.0.1:42401'
    addresses=[a,'127.0.0.1:042401','127.0.0.1:42461','127.0.0.2:42401']
    d=dict(version=1,language='ko',activePane='A',panes=[dict(id='A',host=a,app='Desktop')],layout={'pane':'A'},presets=[],defaults={},registeredHosts={i:{} for i in addresses},customTest={'preserve':True})
    res=b.call(dict(op='save',doc=d));assert res['ok']
    b.completed.emit('init',json.dumps(res));b.poll()
    QTest.qWait(200)
    for key,value in [('EXAMPLE.com','example.com:47989'),('PC:00047989','pc:47989'),('[::1]:00080','[::1]:80'),('::1','::1'),('[::1]','[::1]:47989'),('host:0','host:0'),('pc:065536','pc:065536')]:
        assert r.pairKey(key)==value
    assert r.markReview(a,True)
    assert [r.needsReview(i) for i in addresses]==[True,True,False,False]
    assert r.markReview(addresses[2],True)
    assert r.markReview(addresses[1],False)
    saved=json.loads((Path(tmp.name)/'test.json').read_text())
    assert saved['pairReviewHosts']==[addresses[2]] and saved['customTest']==d['customTest']
    assert saved['registeredHosts']==d['registeredHosts']
    first=Path(tmp.name)/'test.json'
    second=first.with_name('second.json')
    second.write_text(json.dumps(d))
    def switch(profile):
        b.call(dict(op='shutdown'))
        loaded=b.call(dict(op='init',profile=str(profile),identity=str(profile.parent/'identity'),mode=probe_mode))
        assert loaded['ok']
        b.completed.emit('init',json.dumps(loaded));b.poll()
    first_bytes=first.read_bytes()
    switch(second)
    assert not any(r.needsReview(i) for i in addresses)
    assert r.markReview(a,True) and first.read_bytes()==first_bytes
    second_bytes=second.read_bytes()
    switch(first)
    assert [r.needsReview(i) for i in addresses]==[False,False,True,False]
    assert r.markReview(addresses[2],False) and second.read_bytes()==second_bytes
    print(probe_mode,'two profiles isolated, independent guards after shutdown/init')
    print(probe_mode,'keys=7 matching=2 distinct=2 other-guard-and-profile-preserved')
finally:b.stop();v.close()
