# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Exercise the mapping panel through private launcher windows and Qt accessibility."""
import os,sys,json,time,tempfile
from pathlib import Path
from layout_preview import fixture,ids
def longcase(case):
    d=fixture('same')
    addrs=['192.0.2.155:47989','198.51.100.155:47989' if case=='hosts' else '192.0.2.155:47999']
    d['registeredHosts']={a:dict(name='편집 작업실 Desktop') for a in addrs}
    d['panes']=[dict(id=k) for k in 'ABCD']
    for i,addr in zip([0,3],addrs):d['panes'][i].update(host=addr,app='Desktop')
    for row,keys in zip(d['layout']['children'],['DC','BA']):row['children']=[dict(pane=k) for k in keys]
    return d
def test(mode,case,w):
    from desktop import Client,out,post
    tag=f'{case}-{w}'
    os.environ['ML_TEST_TRACE_SUFFIX']='-'+tag
    with tempfile.TemporaryDirectory() as temp:
        folder=Path(temp)
        doc=longcase(case)
        (folder/'work.json').write_text(json.dumps(doc))
        v=Client(folder,mode)
        try:
            h=640 if w==960 else 840
            v.resize(w,h)
            initial=v.path.read_bytes()
            def check(step,expected='DCBA',unchanged=True):
                v.snap(tag+'-'+step)
                saved=v.doc()
                actual=ids(saved['layout'])
                same=initial==v.path.read_bytes()
                with (out/(mode+'-'+tag+'.jsonl')).open('a') as f:
                    print(json.dumps(dict(step=step,order=actual,originalBytes=same,addresses=[p.get('host') for p in saved['panes']])),file=f)
                assert actual==expected and (same or not unchanged)
                assert [p.get('host') for p in saved['panes']]==[p.get('host') for p in doc['panes']]
            v.click(580 if w==960 else 744,34)
            check('start')
            v.click(160,255);v.click(w-480,h-180)
            check('draft')
            v.click(w-305,h-40)
            check('cancel')
            x=w-150
            post(v.h,512,0,x|(215<<16));time.sleep(.65)
            check('hover')
            v.click(x,215);v.click(x,426)
            post(v.h,512,0,24|(595<<16));time.sleep(.18)
            check('list')
            v.click(w-220,h-40)
            check('applied','ACBD',False)
            v.click(w-374,h-40)
            check('undo','DCBA',False)
            print(mode,tag,'ok',flush=True)
        finally:v.close()
if __name__=='__main__':
    for mode in ('Default','Direct'):
        for width in (960,1280):
            for case in ('hosts','ports'):test(mode,case,width)

