# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Only isolated temporary registry, private desktop, no streaming or host calls."""
from desktop import *
mode=sys.argv[2]
with tempfile.TemporaryDirectory(dir=base/'.cache') as t:
    d=Path(t);w=d/'work.json'
    doc=dict(version=1,language='ko',configurationWarnings=False,activePane='A',panes=[dict(id=x,name=x) for x in 'ABCD'],layout={'pane':'A'},defaults={},presets=[],registeredHosts={'127.0.0.1:42401':{'name':'Local'}})
    w.write_text(json.dumps(doc));v=Client(d,mode)
    def leaves(node):
        return [node['pane']] if 'pane' in node else sum((leaves(child) for child in node['children']),[])
    def check(tag,order,ids='ABCD',preserve=None):
        time.sleep(.18);v.snap(tag)
        data=v.doc()
        entry=dict(stage=tag,layout=leaves(data['layout']),panes=[p['id'] for p in data['panes']],name=[p['name'] for p in data['panes']],sameBytes=w.read_bytes()==preserve if preserve is not None else None)
        with (out/(mode+'-layout.jsonl')).open('a') as f:print(json.dumps(entry),file=f)
        assert entry['layout']==list(order) and entry['panes']==list(ids) and entry['sameBytes'] is not False,entry
        assert data['registeredHosts']==doc['registeredHosts']
    def picker():
        v.click(390,99);v.click(280,261)
    def confirm():
        picker();v.click(407,443)
    try:
        v.click(568,36);picker();check('picker','A')
        v.click(338,252);check('restore','AC')
        v.click(587,602);check('undo','A')
        picker();v.click(338,252);check('restored','AC')
        picker();check('second-position','AC');v.key(27);snap=w.read_bytes();confirm();check('confirm','AC',preserve=snap)
        v.key(27);check('escape','AC',preserve=snap)
        confirm();v.click(565,423);check('cancel','AC',preserve=snap)
        confirm();v.click(673,423);check('deleted','AC','AC')
    finally:v.close()
    v=Client(d,mode)
    try:
        v.click(568,36);check('reopened','AC','AC')
    finally:v.close()
