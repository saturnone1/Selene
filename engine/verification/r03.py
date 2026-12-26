# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Integration checks with fresh Sunshine operator grants on a noninteractive desktop."""
import os,sys,ctypes as c,json,time,threading,queue,subprocess as sp,tempfile,contextlib,hashlib,socket,re
from pathlib import Path
base=Path(__file__).resolve().parents[1]
qa=Path("E:/Moonlight-142-QA-b81f")
sys.path.insert(0,str(qa))
os.environ["PYTHONDONTWRITEBYTECODE"]="1"
mode=os.environ.get('MOON151_SUITE','grants')
log=base/f'target/r03-{mode}.log'
binary='E:/MoonParity1e36/sunshine-host.exe' if mode=='grants' else str(base/'target/status-fixture/host-rust/target/debug/sunshine-host.exe')
os.environ['PATH']=str(base/'bin')+os.pathsep+os.environ['PATH']
if mode=='clipboard' and len(sys.argv)==1:
    from station import launch,uuid
    name='Moon151Private'+uuid.uuid4().hex
    os.environ['MOON151_PRIVATE_STATION']=name
    launch(__file__,name)
    result=log.read_text(encoding='utf8')
    print(result)
    sys.exit(0 if result.rstrip().endswith('PASS') else 1)

if len(sys.argv)==1:
    from motion_test import launch,api,k,H,D
    p=launch([sys.executable,'-B',__file__,'child'],base)
    assert api(k,'WaitForSingleObject',D,H,D)(p,180000)==0
    result=log.read_text(encoding='utf8')
    print(result)
    sys.exit(0 if result.rstrip().endswith('PASS') else 1)
sys.stdout=sys.stderr=log.open('w',encoding='utf8',buffering=1)
if mode=='clipboard':
    from station import current
    assert current()==sys.argv[2]==os.environ['MOON151_PRIVATE_STATION'] and current().startswith('Moon151Private')
    print('QA-106 client on separate noninteractive window station')
from discover import call,verify
from PIL import Image
os.environ.update(MOONLIGHT_FFMPEG=str(base/'bin/ffmpeg.exe'),SUNSHINE_FFMPEG=str(base/'target/engine-capture.exe'),ML_FIXTURE_TITLE='title=FixtureA')
for k in ('SUNSHINE_LAN_FIXTURE','SUNSHINE_SSH_FIXTURE'):
    os.environ.pop(k,None)
address='127.0.0.1:42101'
class Peer:
    def __init__(self,root):
        self.pin=queue.Queue()
        self.session=queue.Queue()
        self.granted=queue.Queue()
        self.process=sp.Popen([binary,str(root),'42101',sys.executable,str(qa/'observe.py'),'--target',str(root)],stdin=sp.PIPE,stdout=sp.PIPE,stderr=sp.PIPE,creationflags=sp.CREATE_NO_WINDOW)
        def watch():
            for line in self.process.stdout:
                if line.startswith(b'PLAY session '):print(line.decode().strip())
                if line.startswith(b'pending '):self.pin.put(line.split()[1])
                if line.startswith(b'transfer-session '):self.session.put(line.split()[1])
                if line.startswith(b'transfer-grant '):self.granted.put(line.split()[1]==b'true')
        threading.Thread(target=watch,daemon=True).start()
        for _ in range(100):
            try:
                with socket.create_connection(('127.0.0.1',42101),timeout=.2):return
            except OSError:
                if self.process.poll() is not None:raise RuntimeError(self.process.stderr.read()[:280])
                time.sleep(.05)
        self.close()
        raise RuntimeError('No fixture')
    def send(self,cmd):
        self.process.stdin.write(cmd+b'\n')
        self.process.stdin.flush()
    def grant(self,kind,path):
        self.send(b'grant-'+kind.encode()+b' '+self.handle+b' '+str(path).encode())
        assert self.granted.get(timeout=5),kind
    def close(self):
        if self.process.poll() is None:
            self.send(b'quit')
            self.process.wait(timeout=15)
def wait(pred,timeout=18):
    end=time.monotonic()+timeout
    while time.monotonic()<end:
        s=call('state')
        if pred(s):return s
        if pred==ready and s['sessions'] and s['sessions'][0]['finished'] and not s['sessions'][0]['retry']:raise RuntimeError(s['sessions'][0]['status'])
        time.sleep(.05)
    raise AssertionError(s)
def ready(s):
    return s['sessions'] and s['sessions'][0]['ready'] and s['sessions'][0]['frames']>3
def tx(action,path,remote=None,expected='done',cancel=False):
    call('transfer',action=action,path=str(path),remote=remote,id='A',generation=gen,confirmed=True)
    if cancel:call('cancelTransfer')
    t=wait(lambda s:s['transfer']['status']!='running')['transfer']
    print('transfer',action,t['status'],t['message'][:110])
    assert t['status']==expected,t
def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
def press():
    call('activate',id='A',generation=gen)
def blur(enabled):
    s=call('focus',focused=False)
    assert s['active']=='' and s['backgroundController']==('A' if enabled else ''),s
    wait(lambda s:not s['releasing'])
    assert call('gamepad')['forwarding']==enabled
    try:call('input',id='A',kind='key',generation=gen,code=65,down=True)
    except AssertionError as exc:assert 'inactive' in str(exc)
    else:raise AssertionError('Background key leak')
def unblur():
    s=call('focus',focused=True)
    assert not s['active'] and not s['backgroundController']
    wait(lambda s:not s['releasing'])
with tempfile.TemporaryDirectory() as folder,contextlib.ExitStack() as stack:
    root=Path(folder)
    host=root/'host';host.mkdir()
    dest=root/'receive';dest.mkdir()
    client=root/'client';client.mkdir()
    Peer(host).close()
    Image.new('RGB',(72,72),'navy').save(host/'test.png')
    observed=host/'observer.py'
    observed.write_text((qa/'observe.py').read_text(encoding='utf8').replace('root=tk.Tk()',"""sys.path.insert(0,'E:/Moonlight-142-QA-b81f')
open(sys.argv[-1]+'/pid','w').write(str(os.getpid())+' '+os.environ.get('SUNSHINE_APP_NAME','unknown'))
root=tk.Tk()"""),encoding='utf8')
    entries={i:dict(name=name,directory='',cover=str(host/'test.png'),command=[sys.executable,str(observed),'--target',str(host)]) for i,name in [(1,'Desktop'),(2,'Second')]}
    (host/'web-apps.json').write_text(json.dumps(dict(entries=entries,revision=1,next=3)))
    peer=Peer(host);stack.callback(peer.close)
    doc=call('init',profile=str(client/'work.json'),identity=str(client/'identity'),mode='direct')['doc']
    stack.callback(call,'shutdown')
    doc.update(discoveryTimeoutMs=2500,controllerInput=True,forceGamepad=True,backgroundGamepad=False,connectionTimeoutSeconds=5,defaults={'resolution':'640x360','fps':'30','video-decoder':'software'},panes=[dict(id='A',host=address,app='Desktop'),dict(id='B')],layout=dict(direction='horizontal',children=[dict(pane='A'),dict(pane='B')]))
    call('apply',doc=doc)
    pin=call('pair',address=address)['pin']
    peer.send(b'pin '+peer.pin.get(timeout=8)+b' '+pin.encode())
    assert wait(lambda s:s['pair']['status']!='pending')['pair']['status']=='paired'
    print('QA-025',call('apps',address=address))
    call('connect',id='A')
    state=wait(ready)
    gen=state['sessions'][0]['generation']
    print('live',state['sessions'][0],(host/'pid').read_text())
    if mode in ('grants','status'):
        try:call('activate',id='A',generation=gen,hwnd=0,fullscreen=True)
        except AssertionError as err:assert 'Invalid Qt HWND' in str(err)
        else:raise AssertionError('null HWND accepted')
        assert not call('state')['systemCapture'] and not call('state')['active']
        print('QA-062 invalid HWND rejected before capture PASS')
    if mode=='clipboard':
        for text in ('Moon151 한글 1','Second value 한글 2'):
            for action in ['sendText','receiveText']:
                call('transfer',action=action,text=text if action=='sendText' else None,id='A',generation=gen,confirmed=True)
                t=wait(lambda s:s['transfer']['status']!='running')['transfer']
                print('QA-106',action,t['status'],t['message'][:100])
                assert t['status']=='done'
            assert call('transferText')['text']==text
            try:call('transferText')
            except AssertionError as exc:assert 'No received text' in str(exc)
            else:raise AssertionError('clipboard replay')
        print('QA-106 two Unicode roundtrips, single-consumption PASS')
        print('PASS')
        sys.exit(0)
    if mode=='status':
        from ctypes import wintypes as w
        kernel=c.WinDLL('kernel32')
        kernel.OpenProcess.restype=w.HANDLE
        def watch_pid():
            pid=int((host/'pid').read_text().split()[0])
            handle=kernel.OpenProcess(0x100000,False,pid)
            assert handle
            stack.callback(kernel.CloseHandle,w.HANDLE(handle))
            return lambda ms:kernel.WaitForSingleObject(w.HANDLE(handle),ms)==0
        exited=watch_pid()
        assert call('apps',address=address)['current']==1
        try:call('quitApp',address=address,appId=2)
        except AssertionError as exc:assert 'no longer running' in str(exc)
        else:raise AssertionError('stale quit accepted')
        assert not exited(200)
        print('QA-030/031 unapproved replacement and stale ID retained running app 1')
        call('quitApp',address=address,appId=1)
        assert exited(4000) and call('apps',address=address)['current']==0
        print('QA-031 confirmed quit, PID exited, current 1 -> 0')
        call('disconnect',id='A')
        doc['panes'][0]['app']='Second'
        doc['quitAppAfter']=True
        call('apply',doc=doc)
        call('connect',id='A')
        s=wait(ready)
        assert s['sessions'][0]['appId']==2 and call('apps',address=address)['current']==2
        print('QA-030 replacement active', (host/'pid').read_text())
        exited=watch_pid()
        call('disconnect',id='A')
        assert exited(6000) and call('apps',address=address)['current']==0
        print('QA-032 quitAppAfter PID exited, current 2 -> 0')
        print('PASS')
        sys.exit(0)
    peer.handle=peer.session.get(timeout=3)
    original=client/'sample.bin';original.write_bytes(os.urandom(160000))
    tx('send',original,expected='failed')
    assert not (dest/original.name).exists()
    peer.grant('destination',dest)
    tx('send',original)
    copy=dest/original.name
    assert digest(original)==digest(copy)
    tx('send',original,expected='failed')
    peer.grant('source',copy)
    tx('receive',client/'local.bin',copy.name)
    assert digest(original)==digest(client/'local.bin')
    print('QA-107 verified',digest(original))
    source=host/'move.bin';source.write_bytes(original.read_bytes())
    peer.grant('move-source',source)
    tx('moveFrom',client/'moved.bin',source.name)
    assert not source.exists() and digest(client/'moved.bin')==digest(original)
    tx('moveTo',original,expected='failed')
    assert original.exists()
    print('QA-108 Windows removable GET and durable PUT denial PASS')
    large=client/'large.bin';large.write_bytes(os.urandom(4*1024*1024))
    tx('send',large,expected='failed',cancel=True)
    assert large.exists() and not (dest/large.name).exists()
    large.write_bytes(original.read_bytes())
    tx('send',large)
    assert digest(large)==digest(dest/large.name)
    print('QA-109 cancellation and retry PASS')
    assert all(c.windll.xinput1_4.XInputGetState(i,c.create_string_buffer(32))!=0 for i in range(4)), 'Physical controller present, skip authorized fixture polling'
    press();blur(False);unblur()
    doc['backgroundGamepad']=True
    call('apply',doc=doc)
    press();blur(True);call('release');unblur()
    press();blur(True);call('select',id='B');assert not call('state')['backgroundController'];unblur()
    call('select',id='A');press();blur(True);unblur()
    press();call('select',id='B');blur(False);unblur()
    print('QA-070 enabled, disabled, mismatch, switch, explicit release and focus return PASS')
    print('QA-026',digest(Path(call('cover',address=address,appId=1)['path']))==digest(host/'test.png'))
    print('QA-030 current while live',call('apps',address=address)['current'])
    try:call('quitApp',address=address,appId=2)
    except AssertionError as exc:print('QA-031 rejected stale ID',exc)
    else:raise AssertionError('Unexpected quit')
    call('disconnect',id='A')
    time.sleep(.7)
    doc['panes'][0]['app']='Second'
    doc['autoReconnect']=True
    doc['reconnectDelaySeconds']=2
    call('apply',doc=doc);call('connect',id='A')
    state=wait(ready);gen=state['sessions'][0]['generation']
    print('QA-030 explicit second launch',state['sessions'][0]['app'],(host/'pid').read_text())
    assert state['sessions'][0]['app']=='Second'
    peer.close()
    stopped=wait(lambda s:s['sessions'][0]['finished'])
    start=time.monotonic()
    print('QA-049 lost',stopped['sessions'][0]['status'])
    peer=Peer(host);stack.callback(peer.close)
    state=wait(ready)
    elapsed=time.monotonic()-start
    assert state['sessions'][0]['generation']>gen and elapsed>1.8 and not state['active']
    print('QA-049 recovered generation',state['sessions'][0]['generation'],'seconds',round(elapsed,2))
    call('disconnect',id='A')
    time.sleep(2.2)
    assert not call('state')['sessions']
    print('QA-049 manual stop suppresses retry PASS')
    verify()
    call('ready',address=address)
    print('QA-013 advertised host probe PASS')
    print('PASS')






