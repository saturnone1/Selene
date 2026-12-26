# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Offline ABI regression tests. Uses temporary directories only."""
import ctypes as c, os, json, tempfile, csv
from pathlib import Path
base=Path(__file__).resolve().parents[1]
out=base.parent/'handoff/engine'
handle=os.add_dll_directory(str(base/'bin'))
dll=c.CDLL(str(base/'bin/moon151.dll'))
dll.ml_call.restype=c.c_char_p
def call(op,fail=False,**args):
    v=json.loads(dll.ml_call(json.dumps(dict(op=op,**args),ensure_ascii=False).encode()))
    assert v['ok']!=fail,(op,v)
    return v
with tempfile.TemporaryDirectory() as tmp:
    root=Path(tmp)/'한글 work'
    path=root/'workspace.json'
    for mode in ('default','direct'):
        args=dict(profile=str(path),identity=str(root/'identity'),mode=mode)
        doc=call('init',**args)['doc']
        assert not call('state')['sessions']
        assert not json.loads(dll.ml_call(b'\xff'))['ok']
        call('invalid',fail=True)
        call('activate',id='A',generation=0,fail=True)
        call('input',id='A',kind='key',code=65,down=True,generation=0,fail=True)
        call('save',doc={'version':1},fail=True)
        call('template',count=4,id='A')
        draft=call('edit',id='A',command='P')['doc']
        call('preset',id='A',presetId=draft['presets'][0]['id'])
        call('shutdown')
        assert call('init',**args)['doc']==doc
        options=call('options')
        assert len(options['options'])==18 and len(options['behavior'])==28 and len(options['numeric'])==4
        with (out/'settings.csv').open('w',encoding='utf-8-sig',newline='') as f:
            w=csv.writer(f);w.writerow(['scope','key','label','values or range'])
            for scope in ('options','behavior','numeric'):
                for k,label,*v in options[scope]:
                    w.writerow([scope,k,label,json.dumps(v,ensure_ascii=False)])
                    if scope=='options':
                        draft['defaults'][k]=v[0][0]
                    else:
                        val=v[0][0] if scope=='behavior' else label
                        draft[k]={'true':True,'false':False}.get(val,val)
        draft['unknown']={'값':123}
        call('apply',doc=draft)
        call('save',doc=draft)
        call('shutdown')
        assert call('init',**args)['doc']==draft
        call('export',path=str(root/f'{mode}.json'))
        call('export',path=str(root/f'{mode}.json'),fail=True)
        assert call('import',path=str(root/f'{mode}.json'),dest=str(root/f'{mode}2.json'))['doc']==draft
        call('shutdown')
        print(mode,'PASS offline init, invalid input, unsaved edits, template/preset, 50 settings and unknown field roundtrip, export collision and import')
    original=path.read_bytes()
    args['mode']='default'
    doc=call('init',**args)['doc']
    doc['panes'][0]['target']=dict(kind='web',url='https://example.org/')
    call('save',doc=doc)
    call('shutdown')
    assert original==path.read_bytes()
    assert call('init',**args)['doc']==doc
    call('shutdown')
    args['mode']='direct'
    assert call('init',**args)['doc']==draft
    call('save',doc=doc,fail=True)
    call('shutdown')
    print('PASS web promotion and Direct isolation')

