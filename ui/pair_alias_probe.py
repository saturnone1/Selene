# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Private pairing alias check. No host decisions. Only masked evidence."""
import pair_live as p
from pair_live import Host,Client,path,log,m,base,mode,build,wait,snap,read
import tempfile,os,sys,contextlib,socket,json,time
from pathlib import Path

def scenario(folder,a):
    hosts={'127.0.0.1:42401':{'name':'Alpha'},'127.0.0.1:042401':{'name':'Bravo'}}
    doc=dict(version=1,language='ko',activePane='A',panes=[dict(id='A',host=next(iter(hosts)),app='Desktop')],layout={'pane':'A'},defaults={},registeredHosts=hosts,presets=[])
    (folder/'work.json').write_text(json.dumps(doc))
    def record(tag):
        time.sleep(.35)
        code=read(v.grab())
        snap(v,tag)
        trust=len(list((folder/'identity').glob('*.cert')))
        log(tag,requests=len(a.req),pending=a.count(),trust=trust,pinVisible=bool(code))
        assert not trust
        return code
    v=Client(folder,mode)
    try:
        v.key(116);wait(lambda:len(a.req)==1)
        first=record('pending');assert first
        v.key(114);v.click(165,286);v.key(116)
        assert not record('other-pending') and len(a.req)==1
        v.click(855,234);assert first==record('return')
        v.click(875,234);assert not record('cancelled')
        v.key(116);assert not record('same-key-confirm') and len(a.req)==1
        v.key(27);v.key(114);v.click(165,286)
        assert not record('alias-before')
        v.key(116)
        if record('alias-retry'):v.click(875,234)
    finally:v.close()
    v=Client(folder,mode)
    try:
        v.key(114);v.click(165,208)
        assert not record('restart-before')
        v.key(116)
        if record('restart-pending'):v.click(875,234)
    finally:v.close()
    wait(lambda:a.count()==0,65)
    log('expired',requests=len(a.req),pending=a.count(),trust=len(list((folder/'identity').glob('*.cert'))),outcomes=a.outcomes)
if __name__!='__main__':pass
elif len(sys.argv)==3:
    with tempfile.TemporaryDirectory(dir=base/'.cache',prefix='r13-') as temp:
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
            app,p.ref=p.templates()
            with contextlib.ExitStack() as probes:
                for port in (42401,):
                    for kind in (socket.SOCK_STREAM,socket.SOCK_DGRAM):
                        probe=probes.enter_context(socket.socket(socket.AF_INET,kind))
                        probe.setsockopt(socket.SOL_SOCKET,socket.SO_EXCLUSIVEADDRUSE,1)
                        probe.bind(('127.0.0.1',port))
            a=Host(42401,folder);stack.callback(a.close)
            
            scenario(folder,a)
        log('complete')
    except Exception as exc:
        import traceback
        log('failure',kind=type(exc).__name__,stack=[(Path(f.filename).name,f.lineno) for f in traceback.extract_tb(exc.__traceback__)])
        sys.exit(1)


