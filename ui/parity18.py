# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
from desktop import *
mode=sys.argv[2]
with tempfile.TemporaryDirectory(dir=base/'.cache') as t:
    d=Path(t)
    w=d/'work.json'
    doc=dict(version=1,language='ko',activePane='A',panes=[dict(id=x,name=x) for x in 'ABCD'],layout={'pane':'A'},defaults={},presets=[],registeredHosts={'127.0.0.1:42401':{},'127.0.0.1:42461':{}})
    w.write_text(json.dumps(doc))
    v=Client(d,mode)
    try:
        def snap(tag):
            time.sleep(.3);v.snap(tag)
            with (out/(mode+'-check.jsonl')).open('a') as log:
                data=v.doc()
                print(json.dumps(dict(tag=tag,ids=[p['id'] for p in data['panes']],layout=data['layout'],saved=(d/'new.json').exists())),file=log)
        v.click(493,36);snap('devices')
        v.click(568,36);snap('layout')
        v.click(413,99);snap('tools')
        v.click(280,261);snap('hidden')
        v.click(338,252);snap('restore')
        v.click(413,99);v.click(280,261);v.click(403,443);snap('delete-confirm')
        v.key(27);snap('cancel')
        v.click(413,99);v.click(280,261);v.click(403,443);v.click(716,351);snap('clear')
        v.resize(960,900);v.click(318,36);v.click(214,856);snap('manage')
        v.click(551,523);v.type(str(d/'new.json'));v.click(96,635);snap('path')
        v.key(27);snap('cancel-path');assert not (d/'new.json').exists();v.click(96,635);v.click(704,517);snap('saved')
        old=w.read_bytes()
        v.click(568,36);v.click(44,101);snap('resave')
        new=json.loads((d/'new.json').read_text())
        assert old==w.read_bytes() and len(v.doc()['layout']['children'])==2 and len(new['panes'])==2 and 'pane' in new['layout']
        with (out/(mode+'-check.jsonl')).open('a') as log:
            print(json.dumps(dict(tag='verified',oldUnchanged=True,currentIds=[p['id'] for p in new['panes']],currentLayout=new['layout'])),file=log)
    finally:v.close()

