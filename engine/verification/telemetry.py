# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
import json, sys, os, ctypes as c, tempfile, time, contextlib, traceback, hashlib
from pathlib import Path
base=Path(__file__).resolve().parents[1]
qa=Path('E:/Moonlight-142-QA-b81f')
sys.path.insert(0,str(qa))
os.environ['PYTHONDONTWRITEBYTECODE']='1'
if len(sys.argv)==1:
    from motion_test import launch,api,k,H,D
    p=launch([sys.executable,'-B',__file__,'child'],base)
    result=api(k,'WaitForSingleObject',D,H,D)(p,150000)
    assert result==0,result
    print(*[row for row in (base/'target/telemetry.log').read_text().splitlines() if not row.startswith("b"+chr(39))],sep="\n")
    sys.exit(0 if (base/'target/telemetry.log').read_text().rstrip().endswith('PASS') else 1)
class Evidence:
    def __init__(self):
        self.file=open(base/'target/telemetry.log','w',buffering=1)
    def write(self,row):
        if not row.startswith('b'+chr(39)) and not row.startswith('b'+chr(34)):
            self.file.write(row)
    def flush(self): self.file.flush()
sys.stdout=sys.stderr=Evidence()
from four_hosts import Host
from PIL import Image
os.environ['PATH']=str(base/'bin')+os.pathsep+os.environ['PATH']
os.environ.update(MOONLIGHT_FFMPEG=str(base/'bin/ffmpeg.exe'),SUNSHINE_FFMPEG=str(base/'target/engine-capture.exe'))
for key in ('SUNSHINE_LAN_FIXTURE','SUNSHINE_SSH_FIXTURE'):os.environ.pop(key,None)
dll_dir=os.add_dll_directory(str(base/'bin'))
dll=c.CDLL(str(base/'bin/moon151.dll'))
dll.ml_call.restype=c.c_char_p
dll.ml_frame.argtypes=[c.c_uint32,c.c_void_p,c.c_void_p,c.c_void_p,c.c_void_p,c.c_size_t]
def call(op,fail=False,**args):
    v=json.loads(dll.ml_call(json.dumps(dict(op=op,**args)).encode()))
    assert v['ok']!=fail,(op,v)
    return v
def until(fn,seconds=20):
    end=time.monotonic()+seconds
    while time.monotonic()<end:
        s=call('state')
        if fn(s):return s
        time.sleep(.08)
    raise AssertionError(s)
def live(s):
    return len(s['sessions'])==4 and all(x['ready'] and x['frames']>5 for x in s['sessions'])
def pointer(path):
    p=path/'pointer.jsonl'
    return [json.loads(line) for line in p.read_text().splitlines()] if p.exists() else []
def readframe(s,label):
    seq=c.c_uint64();w=c.c_uint32();h=c.c_uint32()
    args=[s['slot'],c.byref(seq),c.byref(w),c.byref(h)]
    assert dll.ml_frame(*args,None,0)==-1
    data=(c.c_ubyte*(w.value*h.value*4))()
    assert dll.ml_frame(*args,data,len(data))==1
    im=Image.frombytes('RGB',(w.value,h.value),bytes(data),'raw','BGRX')
    assert max(im.getextrema()[0])>100
    im.save(base.parent/'handoff/engine/r05'/f'{label}.png')
    return hashlib.sha256(bytes(data)).hexdigest()

def snapshot(tag,s,expected):
    rows=s['sessions']
    assert len(rows)==2
    for row,(overlay,fps) in zip(rows,expected):
        assert row['overlay'] is overlay and row['fps']==fps and type(row['fps']) is int
        assert type(row['recoveries']) is int and row['recoveries']>=0
    keys=('id','generation','overlay','fps','frames','recoveries','ready','finished')
    print(tag,json.dumps([{k:r[k] for k in keys} for r in rows]))
    return rows
def running(s):
    return len(s['sessions'])==2 and all(r['ready'] and r['frames']>=6 and not r['finished'] for r in s['sessions'])
def counters():
    return {r['generation']:r for r in map(json.loads,stats.read_text().splitlines())}
print('DLL',hashlib.sha256((base/'bin/moon151.dll').read_bytes()).hexdigest())
with tempfile.TemporaryDirectory() as tmp,contextlib.ExitStack() as stack:
    root=Path(tmp)
    marker=root/'drop'
    stats=root/'stats.jsonl'
    os.environ['MOONLIGHT_TEST_COUNTERS']=str(stats)
    args=dict(profile=str(root/'workspace.json'),identity=str(root/'identity'),mode='direct')
    doc=call('init',**args)['doc']
    assert call('state')['sessions']==[]
    doc.update(layout=dict(direction='horizontal',children=[dict(pane=i) for i in 'AB']),panes=[],defaults={'resolution':'640x360','fps':'30','performance-overlay':'false','video-decoder':'software'},connectionTimeoutSeconds=8)
    for i,key in enumerate('AB'):
        os.environ['ML_FIXTURE_TITLE']='title=Fixture'+key
        p=root/key;p.mkdir()
        if i==0:
            os.environ['MOON151_DROP_ONCE']=str(marker)
            exe=str(base/'target/status-fixture/host-rust/target/debug/sunshine-loss.exe')
        else:
            os.environ.pop('MOON151_DROP_ONCE',None)
            exe='E:/MoonParity1e36/sunshine-host.exe'
        peer=Host(exe,42101+60*i,p,p,[sys.executable,str(qa/'observe.py')])
        stack.callback(peer.close)
        a=peer.address
        pin=call('pair',address=a)['pin']
        peer.approve((pin+'\n').encode())
        assert until(lambda s:s['pair']['status']!='pending')['pair']['status']=='paired'
        doc['panes'].append(dict(id=key,host=a,app='Desktop'))
    stack.callback(call,'shutdown')
    doc['panes'][0]['overrides']={'fps':24,'performance-overlay':True}
    expected=[(True,24),(False,30)]
    call('save',doc=doc)
    for k in 'AB':call('connect',id=k)
    snapshot('pending',call('state'),expected)
    a,b=snapshot('live',until(running),expected)
    assert a['recoveries']==b['recoveries']==0
    for row in (a,b):print('BGRA',row['id'],readframe(row,row['id']+'-first'))
    marker.touch()
    changed=until(lambda s:running(s) and s['sessions'][0]['recoveries']>0)
    x,y=snapshot('one-fragment-lost-A',changed,expected)
    assert x['generation']==a['generation'] and y['generation']==b['generation'] and y['recoveries']==0
    assert x['frames']>a['frames'] and y['frames']>b['frames']
    call('reconnect',id='A')
    snapshot('new-A',call('state'),expected)
    newer=until(running)
    x,y=snapshot('reconnected',newer,expected)
    assert x['generation']!=a['generation'] and x['recoveries']==0
    assert y['generation']==b['generation'] and y['frames']>b['frames']
    until(lambda s:stats.exists() and a['generation'] in counters())
    assert counters()[a['generation']]['recovery_requests']==changed['sessions'][0]['recoveries']
    print('Previous A counter cross-check PASS')
    doc['panes'][1]['overrides']={'fps':'60','performance-overlay':'true'}
    expected[1]=(True,60)
    res=call('apply',doc=doc)
    assert res['restarts']==[dict(id='B',error=None)]
    n,m=snapshot('updated-B',until(running),expected)
    assert n['generation']==x['generation'] and m['generation']!=y['generation']
    doc['panes'][0]['overrides']={'fps':999}
    expected[0]=(False,30)
    res=call('apply',doc=doc)
    assert res['restarts']==[dict(id='A',error=None)]
    v,w=snapshot('overlay-off-A-invalid-fps',until(running),expected)
    assert v['generation']!=n['generation'] and w['generation']==m['generation']
    call('shutdown')
    time.sleep(.5)
    args['mode']='default'
    call('init',**args)
    for k in 'AB':call('connect',id=k)
    snapshot('default-saved-config',until(running),[(True,24),(False,30)])
    call('disconnect',id='A')
    assert [x['id'] for x in call('state')['sessions']]==['B']
    print('PASS')

