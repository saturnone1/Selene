# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Isolated public launcher pairing. Never persist secret digits, hashes or raw host output."""
import os,sys,subprocess as sp,threading,time,json,tempfile,queue,socket,contextlib
from pathlib import Path
from desktop import m,base,binpath,out,Client,post,build
mode=sys.argv[2]
def path(name):return out/(mode+'-'+name)
def log(step,**fields):
    with path('pair.jsonl').open('a') as f:
        print(json.dumps(dict(at=time.time_ns()//1000000,step=step,mode=mode,build=build,**fields)),file=f)
def wait(fn,limit=6):
    end=time.monotonic()+limit
    while not fn():
        if time.monotonic()>end:raise AssertionError('deadline')
        time.sleep(.08)
class Host:
    def __init__(self,port,folder):
        self.port=port;self.req=[];self.answers=queue.Queue();self.ready=False;self.outcomes=[]
        d=folder/str(port);d.mkdir()
        self.p=sp.Popen(['E:/MoonParity1e36/sunshine-host.exe',str(d),str(port),sys.executable,'--target',str(d)],cwd=folder,stdin=sp.PIPE,stdout=sp.PIPE,stderr=sp.DEVNULL,creationflags=sp.CREATE_NO_WINDOW)
        def listen():
            for line in self.p.stdout:
                if line.startswith(b'ready '):self.ready=True
                if line.startswith(b'pending '):
                    self.req.append(line.split()[1])
                    log('host-request',port=port,n=len(self.req))
                if line.startswith(b'requests '):self.answers.put(int(line.split()[1]))
                if line.startswith(b'pair '):
                    for word in ['expired','declined','enrolled','rejected','invalid registration']:
                        if word.encode() in line:
                            self.outcomes.append(word);log('host-event',port=port,kind=word)
        threading.Thread(target=listen,daemon=True).start()
        wait(lambda:self.ready)
        log('host-ready',port=port,pid=self.p.pid)
    def send(self,value):
        self.p.stdin.write(value+b'\n');self.p.stdin.flush()
    def count(self):
        self.send(b'pending');return self.answers.get(timeout=4)
    def close(self):
        self.send(b'quit');assert self.p.wait(10)==0
    def decline(self):
        self.send(b'cancel '+self.req[-1]);time.sleep(.4)
    def approve(self,code):
        self.send(b'pin '+self.req[-1]+b' '+code);time.sleep(.7)

def templates():
    from PySide6.QtGui import QGuiApplication,QFontDatabase
    from PySide6.QtQuick import QQuickView
    from PySide6.QtQml import QQmlComponent
    from PySide6.QtCore import QUrl
    from PySide6.QtTest import QTest
    app=QGuiApplication([]);QFontDatabase.addApplicationFont(str(binpath/'assets/font.ttf'))
    w=QQuickView();component=QQmlComponent(w.engine())
    component.setData(b"""import QtQuick
Rectangle{width:240;height:44;color:"#242729";Row{Repeater{model:10;Text{width:24;height:44;text:index;color:"#bcfa52";font.family:"Pretendard Variable";font.pixelSize:28;font.weight:650;horizontalAlignment:Text.AlignHCenter;verticalAlignment:Text.AlignVCenter;renderType:Text.QtRendering}}}}""",QUrl())
    item=component.create();w.setContent(QUrl(),component,item);w.show();QTest.qWait(120)
    image=w.grabWindow()
    answer=[[image.pixelColor(24*i+x,y).green() for y in range(44) for x in range(24)] for i in range(10)]
    w.close();return app,answer

def read(im):
    result=bytearray()
    for i in range(4):
        data=[im.getpixel((40+24*i+x,214+y))[1] for y in range(44) for x in range(24)]
        errors=sorted((sum(abs(x-y) for x,y in zip(data,t)),n) for n,t in enumerate(ref))
        if os.getenv("ML_PREVIEW"):log("mask-check",ink=any(z>105 for z in data),refInk=any(z>105 for z in ref[0]),similar=errors[0][0]<4500,unique=errors[0][0]*2<errors[1][0])
        if errors[0][0]>4500 or errors[0][0]*2>=errors[1][0]:return None
        result.append(errors[0][1]+48)
    return bytes(result)
def snap(v,tag):
    im=v.grab()
    # Only the isolated synthetic profile at fixed 960x640, Korean, 100% DPI.
    # Never save the secret region. Non-pending guidance uses that space for text.
    assert im.size==(960,640)
    if tag in ('pending','restart-pending') or read(im) or any(g>200 and b<130 and g>r+20 for r,g,b in im.convert("RGB").crop((36,205,140,268)).get_flattened_data()):
        im.paste((15,17,19),(36,205,140,268))
    im.save(path(tag+'.png'))
def retryScenario(v,a,b,trust,first):
    def still(stage):
        time.sleep(.22)
        n=a.count()
        hidden=not read(v.grab())
        log(stage,requests=len(a.req),hostPending=n,otherRequests=len(b.req),trust=trust(),hidden=hidden)
        assert n==1 and len(a.req)==1 and not b.req and not trust() and hidden
    def burst(k):
        post(v.h,256,k,1)
        for _ in range(12):post(v.h,256,k,0x40000001)
        post(v.h,257,k,0xc0000001)
        time.sleep(.3)
    v.key(116);time.sleep(.3)
    snap(v,'retry')
    still('retry-confirmation')
    if os.getenv('ML_RETRY_PREVIEW'):return
    burst(116)
    for _ in range(4):v.key(116)
    still('retry-f5')
    v.key(27);still('escape');snap(v,'after-escape')
    for _ in range(6):v.click(139,160,.004)
    still('retry-clicks')
    snap(v,'retry-clicks')
    v.click(600,413)
    still('dismiss');snap(v,'after-dismiss')
    burst(13)
    still('enter-repeat')
    v.key(27);still('back')
    v.key(114);v.click(165,286)
    still('other-after-cancel');snap(v,'other-after-cancel')
    v.key(114);v.click(165,208)
    v.key(116);time.sleep(.3)
    still('return-after-cancel')
    a.decline();wait(lambda:a.count()==0)
    log('host-cleanup',requests=len(a.req),pending=a.count(),trust=trust())
    assert len(a.req)==1 and trust()==0
    v.click(665,413)
    wait(lambda:len(a.req)==2);time.sleep(.35)
    fresh=read(v.grab())
    assert fresh and a.count()==1 and trust()==0
    snap(v,'restart-pending')
    burst(116);v.click(139,160)
    assert read(v.grab())==fresh and len(a.req)==2
    log('before-approval',sameOnRepeat=True,newRequest=a.req[-1]!=a.req[-2],differentFromCancelled=first!=fresh,requests=len(a.req),pending=a.count(),trust=trust())
    a.approve(fresh);wait(lambda:trust()==1)
    time.sleep(.4);snap(v,'approved')
    assert not read(v.grab()) and a.count()==0 and a.outcomes.count('enrolled')==1 and not b.req
    log('approved-after-cleanup',requests=len(a.req),approvals=1,enrolled=a.outcomes.count('enrolled'),pending=a.count(),otherRequests=len(b.req),trust=trust())

def scenario(folder,a,b):
    hosts={f'127.0.0.1:{p}':{'name':name} for p,name in [(42401,'Alpha'),(42461,'Bravo')]}
    doc=dict(version=1,language='ko',activePane='A',panes=[dict(id='A',host=next(iter(hosts)),app='Desktop')],layout={'pane':'A'},defaults={},registeredHosts=hosts,presets=[])
    (folder/'work.json').write_text(json.dumps(doc))
    trust=lambda:len(list((folder/'identity').glob('*.cert')))
    v=Client(folder,mode)
    try:
        v.key(116);wait(lambda:len(a.req)==1);time.sleep(.35)
        snap(v,'pending')
        first=read(v.grab())
        log('first',readable=bool(first),pending=a.count())
        if os.getenv('ML_PREVIEW'):return
        assert first
        for _ in range(5):
            post(v.h,256,116,1)
            for j in range(3):post(v.h,256,116,0x40000001)
            post(v.h,257,116,0xc0000001)
        time.sleep(.3)
        same=first==read(v.grab())
        log('F5-repeat',same=same,requests=len(a.req),pending=a.count());assert same and len(a.req)==1
        for _ in range(6):v.click(139,160,.003)
        same=first==read(v.grab())
        log('button-repeat',same=same,requests=len(a.req),pending=a.count());assert same and len(a.req)==1
        v.key(114);v.click(165,286);v.key(116);v.click(139,160)
        snap(v,'other');hidden=not read(v.grab())
        log('other',hidden=hidden,requests=len(b.req),pending=a.count());assert hidden and not b.req
        v.click(855,234)
        same=first==read(v.grab())
        log('return',same=same,requests=len(a.req));assert same and len(a.req)==1
        v.click(875,234)
        snap(v,'cancelled');assert not read(v.grab())
        log('local-cancel',hostPending=a.count(),trust=trust())
        assert trust()==0 and a.count()==1
        if os.getenv('ML_OTHER_FIRST'):
            v.key(114);v.click(165,286);assert not read(v.grab())
            v.click(139,160);wait(lambda:len(b.req)==1);time.sleep(.2)
            other=read(v.grab());assert other and a.count()==1 and b.count()==1 and trust()==0
            log('second-pc-first',distinctFromFirst=other!=first,aPending=a.count(),bPending=b.count(),trust=trust())
            snap(v,'restart-pending')
            b.decline();time.sleep(.5)
            assert not read(v.grab()) and b.count()==0
            v.key(116);wait(lambda:len(b.req)==2)
            assert read(v.grab()) and b.count()==1
            log('second-pc-after-decline',aPending=a.count(),bPending=b.count(),trust=trust(),requestsB=len(b.req))
            b.decline();time.sleep(.4)
            v.key(114);v.click(165,208);v.key(116);time.sleep(.4)
            assert len(a.req)==1 and a.count()==1 and not read(v.grab())
            log('first-still-guarded',aPending=a.count(),bPending=b.count(),trust=trust(),requestsA=len(a.req))
            snap(v,'return-guard')
            a.decline()
            assert a.count()==b.count()==trust()==0
            return
        if os.getenv('ML_RETRY_CHECK') or build=='151-r12':
            retryScenario(v,a,b,trust,first)
            return
        a.decline();wait(lambda:a.count()==0)
        v.click(139,160);wait(lambda:len(a.req)==2)
        assert read(v.grab())
        a.decline();time.sleep(.65)
        snap(v,'not-completed')
        assert not read(v.grab()) and trust()==0
        log('declined',trust=trust(),hostPending=a.count())
        v.key(116);wait(lambda:len(a.req)==3);assert read(v.grab())
        v.close();v=None
        log('close',hostPending=a.count(),trust=trust())
        assert a.count()==1 and trust()==0
        wait(lambda:a.count()==0,65)
        log('host-expiration',trust=trust(),hostPending=a.count())
        v=Client(folder,mode)
        v.key(116);wait(lambda:len(a.req)==4);time.sleep(.35)
        expiring=read(v.grab());assert expiring
        wait(lambda:a.count()==0,60)
        wait(lambda:not read(v.grab()),20)
        time.sleep(.5);snap(v,'expired')
        log('expired-open',hidden=True,trust=trust(),requests=len(a.req),hostPending=a.count())
        assert trust()==0
        v.click(139,160);wait(lambda:len(a.req)==5);time.sleep(.35)
        fresh=read(v.grab());assert fresh
        v.click(139,160);assert fresh==read(v.grab()) and len(a.req)==5
        log('new-explicit-approval',request=len(a.req),sameOnRepeat=True,differentFromExpired=fresh!=expiring,distinctRequest=a.req[-1]!=a.req[-2])
        a.approve(fresh)
        wait(lambda:trust()>0)
        time.sleep(.4);snap(v,'approved')
        assert not read(v.grab())
        log('paired',trust=trust(),requests=len(a.req),pending=a.count(),otherRequests=len(b.req))
    finally:
        if v:v.close()
if __name__!='__main__':pass
elif len(sys.argv)==3:
    with tempfile.TemporaryDirectory(dir=base/'.cache',prefix='r11-') as temp:
        d=Path(temp)
        for key in ['LOCALAPPDATA','APPDATA','USERPROFILE','HOME','TMP','TEMP']:os.environ[key]=temp
        os.environ.update(QT_SCALE_FACTOR='1',QT_QPA_PLATFORM='offscreen',QT_QUICK_BACKEND='software')
        h=m.launch([sys.executable,'-B',__file__,build,mode,d],d)
        assert m.api(m.k,'WaitForSingleObject',m.D,m.H,m.D)(h,145000)==0
        print(path('pair.jsonl').read_text().splitlines()[-1])
        assert json.loads(path('pair.jsonl').read_text().splitlines()[-1])['step']=='complete'
else:
    try:
        with contextlib.ExitStack() as stack:
            folder=Path(sys.argv[3])
            del os.environ['QT_QPA_PLATFORM']
            app,ref=templates()
            with contextlib.ExitStack() as probes:
                for port in (42401,42461):
                    for kind in (socket.SOCK_STREAM,socket.SOCK_DGRAM):
                        probe=probes.enter_context(socket.socket(socket.AF_INET,kind))
                        probe.setsockopt(socket.SOL_SOCKET,socket.SO_EXCLUSIVEADDRUSE,1)
                        probe.bind(('127.0.0.1',port))
            a=Host(42401,folder);stack.callback(a.close)
            b=Host(42461,folder);stack.callback(b.close)
            scenario(folder,a,b)
        log('complete')
    except Exception as exc:
        import traceback
        log('failure',kind=type(exc).__name__,stack=[(Path(f.filename).name,f.lineno) for f in traceback.extract_tb(exc.__traceback__)])
        sys.exit(1)


