# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Private launcher checks. No network calls, no pending requests."""
import os,sys,json,time,tempfile,subprocess
from pathlib import Path
from layout_preview import fixture,ids
cases=['three','reordered','ports','mixed']
def make(case):
    d=fixture('same')
    root='studio-floor-two-room-'
    a=root+'eleven.example.test:47989'
    hosts=[a,'north.example.test:47989',root+'twelve.example.test:47989']
    if case=='ports':hosts=[a[:-5]+str(i) for i in (47989,47988,47999)]
    if case=='mixed':hosts.append(a[:-5]+'47999')
    d['registeredHosts']={addr:{'name':'Studio'} for addr in (hosts[::-1] if case=='reordered' else hosts)}
    d['panes']=[dict(id=k) for k in 'ABCD']
    for i,addr in zip([0,3,2,1],hosts):d['panes'][i].update(host=addr,app='Desktop')
    seq='DACB' if case=='mixed' else 'BACD' if case=='reordered' else 'DCBA'
    if case=='reordered':seq='DABC'
    for row,keys in zip(d['layout']['children'],[seq[:2],seq[2:]]):row['children']=[dict(pane=k) for k in keys]
    return d
def test(mode,case,w):
    from desktop import Client,out,post
    tag=f'{case}-{w}'
    os.environ['ML_TEST_TRACE_SUFFIX']='-'+tag
    with tempfile.TemporaryDirectory() as temp:
        folder=Path(temp);doc=make(case)
        (folder/'work.json').write_text(json.dumps(doc))
        v=Client(folder,mode)
        try:
            h=640 if w==960 else 840
            v.resize(w,h)
            initial=v.path.read_bytes()
            order=ids(doc['layout'])
            def check(step):
                v.snap(tag+'-'+step)
                saved=v.doc()
                actual=ids(saved['layout'])
                same=initial==v.path.read_bytes()
                with (out/(mode+'-'+tag+'.jsonl')).open('a') as f:
                    print(json.dumps(dict(step=step,order=actual,originalBytes=same,addresses=[p.get('host') for p in saved['panes']])),file=f)
                assert actual==(order[0]+order[3]+order[2]+order[1] if step=='applied' else order)
                assert same or step in ['applied','undo']
                assert [p.get('host') for p in saved['panes']]==[p.get('host') for p in doc['panes']]
            v.click(580 if w==960 else 744,34)
            check('start')
            v.click(w-480,255);v.click(w-480,h-180)
            check('draft')
            v.click(w-305,h-40);check('cancel')
            v.click(w-150,285);v.click(w-150,426)
            post(v.h,512,0,24|(550<<16));time.sleep(.15)
            check('list')
            v.click(w-220,h-40);check('applied')
            v.click(w-374,h-40);check('undo')
            print(mode,tag,'ok',flush=True)
        finally:v.close()
if __name__=='__main__':
    if len(sys.argv)>2:
        for w in (960,1280):
            for case in cases:test(sys.argv[2],case,w)
    else:
        jobs=[subprocess.Popen([sys.executable,'-B',__file__,sys.argv[1],mode],creationflags=subprocess.CREATE_NO_WINDOW) for mode in ['Default','Direct']]
        assert [j.wait(220) for j in jobs]==[0,0]
