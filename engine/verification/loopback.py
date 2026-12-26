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
    print(*[row for row in (base/'target/test.log').read_text().splitlines() if not row.startswith("b"+chr(39))],sep="\n")
    sys.exit(0 if (base/'target/test.log').read_text().rstrip().endswith('PASS') else 1)
class Evidence:
    def __init__(self):
        self.file=open(base/'target/test.log','w',buffering=1)
    def write(self,row):
        if not row.startswith('b'+chr(39)) and not row.startswith('b'+chr(34)):
            self.file.write(row)
    def flush(self): self.file.flush()
sys.stdout=sys.stderr=Evidence()
from four_hosts import Host
from PIL import Image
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
    im.save(base.parent/'handoff/engine/r03'/f'{label}.png')
    return hashlib.sha256(bytes(data)).hexdigest()
with tempfile.TemporaryDirectory() as tmp,contextlib.ExitStack() as stack:
    root=Path(tmp)
    args=dict(profile=str(root/'work.json'),identity=str(root/'identity'),mode='direct')
    doc=call('init',**args)['doc']
    doc.update(layout=dict(direction='horizontal',children=[dict(pane=i) for i in 'ABCD']),panes=[],defaults={'resolution':'640x360','fps':'30','video-decoder':'software'},connectionTimeoutSeconds=12,customUnknown={'한글':123})
    for i,key in enumerate('ABCD'):
        os.environ['ML_FIXTURE_TITLE']='title=Fixture'+key
        p=root/key;p.mkdir()
        peer=Host('E:/MoonParity1e36/sunshine-host.exe',42101+60*i,p,p,[sys.executable,str(qa/'observe.py')])
        stack.callback(peer.close)
        a=peer.address
        pin=call('pair',address=a)['pin']
        peer.approve((pin+'\n').encode())
        assert until(lambda s:s['pair']['status']!='pending')['pair']['status']=='paired'
        assert call('paired',address=a)['paired']
        print('paired',key,call('apps',address=a))
        doc['panes'].append(dict(id=key,host=a,app='Desktop'))
    stack.callback(call,'shutdown')
    call('save',doc=doc)
    for key in 'ABCD':call('connect',id=key)
    s=until(live); print('live',s)
    call('select',id='B')
    gen=s['sessions'][1]['generation']
    call('activate',id='B',generation=gen)
    def click(down,fail=False):
        call('input',id='B',kind='button',code=1,down=down,generation=gen,fail=fail)
    call('input',id='A',kind='key',code=65,down=True,fail=True)
    call('select',id='C')
    selected=call('state')
    print('selection',selected['selected'],'active',selected['active'])
    assert (selected['selected'],selected['active'])==('C','B')
    call('input',id='C',kind='key',code=65,down=True,generation=3,fail=True)
    call('input',id='B',kind='position',x=16000,y=16000,generation=gen)
    click(True);time.sleep(.35);call('focus',focused=False);time.sleep(.4)
    call('focus',focused=True);click(True,True)
    received=pointer(root/'B');print('received',received)
    assert [x[1] for x in received][-2:]==[513,514],received
    assert all(not pointer(root/key) for key in 'ACD')
    print('release',until(lambda s:not s['releasing'])['release'])
    assert call('state')['release']['status']=='dispatched'
    print('four frame hashes',[readframe(x,x['id']+'-live') for x in call('state')['sessions']])
    h=readframe(s['sessions'][1],'B-first')
    time.sleep(1.2)
    assert h!=readframe(s['sessions'][1],'B-later')
    call('select',id='B')
    call('activate',id='B',generation=gen)
    call('swap',id='B',other='A');click(True,True)
    call('reconnect',id='B')
    call('activate',id='B',generation=gen,fail=True)
    s=until(live);print('reconnected',s)
    assert s['active']=='' and s['sessions'][1]['generation']!=gen
    assert received==pointer(root/'B') and all(not pointer(root/key) for key in 'ACD')
    print('other pointer counts', [len(pointer(root/key)) for key in 'ACD'])
    assert all(x['audio']>0 for x in s['sessions'])
    assert [x['generation'] for x in s['sessions']]==[1,5,3,4]
    doc['panes'][0]['overrides']={'bitrate':'6000'}
    changes=call('apply',doc=doc)
    assert changes['restarts']==[{'id':'A','error':None}]
    state=until(live)
    print('apply',changes['restarts'],[x['generation'] for x in state['sessions']])
    assert [x['generation'] for x in state['sessions']]==[6,5,3,4]
    del doc['panes'][0]['overrides']
    call('shutdown')
    args.update(mode='default')
    assert call('init',**args)['doc']==doc
    for key in 'ABCD':call('connect',id=key)
    s=until(live)
    print('default live',s)
    gen=s['sessions'][1]['generation']
    call('select',id='B')
    call('activate',id='B',generation=gen)
    call('select',id='C')
    call('input',id='B',kind='position',x=21000,y=25000,generation=gen)
    click(True);time.sleep(.3);call('release');time.sleep(.3)
    assert call('state')['release']['status']=='dispatched'
    more=pointer(root/'B')[len(received):]
    print('default receiver',more)
    assert [x[1] for x in more][-2:]==[513,514]
    assert all(not pointer(root/key) for key in 'ACD')
    print('PASS')





