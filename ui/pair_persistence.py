# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Both launchers, private desktop, isolated loopback. Never log PIN or request IDs."""
from pair_alias_probe import *
from desktop import post

def scenario(folder,a,b):
    primary='127.0.0.1:42401'
    alias='127.0.0.1:042401'
    other='127.0.0.1:42461'
    hosts={primary:{'name':'Alpha'},alias:{'name':'Bravo'},other:{'name':'Charlie'}}
    doc=dict(version=1,language='ko',activePane='A',panes=[dict(id='A',host=primary,app='Desktop')],layout={'pane':'A'},defaults={},registeredHosts=hosts,presets=[],customTest={'unchanged':True})
    file=folder/'work.json';file.write_text(json.dumps(doc))
    def trust():return len(list((folder/'identity').glob('*.cert')))
    def record(tag,visible=False):
        time.sleep(.25)
        code=read(v.grab())
        snap(v,tag)
        saved=v.doc()
        assert saved['registeredHosts']==hosts and saved['customTest']==doc['customTest']
        keys=saved.get('pairReviewHosts',[])
        assert set(keys)<=set((primary,other))
        log(tag,requests=len(a.req),pending=a.count(),otherRequests=len(b.req),otherPending=b.count(),trust=trust(),pinVisible=bool(code),guardA=primary in keys,guardB=other in keys)
        assert bool(code)==visible
        return code
    def blocked(tag):
        for i in range(5):v.key(116)
        for i in range(6):v.click(139,160,.005)
        record(tag)
        assert len(a.req)==1 and a.count()==1 and not trust()
        v.key(27)
        for i in range(5):v.click(139,160,.005)
        record(tag+'-button')
        v.click(596,412)
        assert len(a.req)==1 and a.count()==1 and not trust()
    v=Client(folder,mode)
    try:
        v.key(116);wait(lambda:len(a.req)==1)
        first=record('pending',True)
        if os.getenv('ML_ESC_CHECK'):
            v.key(27);record('escape-to-devices')
            assert len(a.req)==1 and a.count()==1
            v.click(165,208);assert first==record('escape-return',True)
            log('escape-verified',sameOnReturn=True,pending=a.count(),requests=len(a.req))
        v.key(116);v.click(139,160)
        assert first==record('repeat',True) and len(a.req)==1
        v.key(114);snap(v,"device-list");v.click(165,392);v.key(116)
        record('other-pending');assert not b.req
        v.click(855,234);assert first==record('return',True)
        v.click(875,234);record('cancelled')
        v.key(114);v.click(165,286)
        record('alias-before')
        blocked('alias-confirm')
        v.key(114);v.click(165,392)
        record('other-before')
        v.key(116);wait(lambda:len(b.req)==1);record('other-new',True)
        v.click(875,234);record('other-cancel')
    finally:v.close()
    v=Client(folder,mode)
    try:
        v.key(114);v.click(165,208)
        record('restart-before')
        blocked('restart-confirm')
        v.key(116);record('restart-return')
        assert len(a.req)==1 and a.count()==1 and not trust()
        if os.getenv('ML_STOP_BEFORE_APPROVAL'):return
        wait(lambda:a.count()==0 and b.count()==0,60)
        record('natural-expiry')
        assert len(a.req)==1 and len(b.req)==1 and not trust()
        v.click(670,413)
        wait(lambda:len(a.req)==2)
        fresh=record('restart-pending',True)
        assert a.count()==1 and not trust()
        v.key(116);v.click(139,160)
        assert fresh==read(v.grab()) and len(a.req)==2
        a.approve(fresh);wait(lambda:trust()==1)
        wait(lambda:v.doc().get('pairReviewHosts')==[other])
        record('approved')
        assert a.count()==0 and b.count()==0 and a.outcomes.count('enrolled')==1 and trust()==1
        log('final',approved=1,requests=len(a.req),pending=a.count(),trust=trust(),otherGuardPreserved=True,otherOutcomes=b.outcomes,primaryOutcomes=a.outcomes)
    finally:v.close()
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
                for port in (42401,42461):
                    for kind in (socket.SOCK_STREAM,socket.SOCK_DGRAM):
                        probe=probes.enter_context(socket.socket(socket.AF_INET,kind))
                        probe.setsockopt(socket.SOL_SOCKET,socket.SO_EXCLUSIVEADDRUSE,1)
                        probe.bind(('127.0.0.1',port))
            a=Host(42401,folder);stack.callback(a.close)
            
            b=Host(42461,folder);stack.callback(b.close);scenario(folder,a,b)
        log('complete')
    except Exception as exc:
        import traceback
        log('failure',kind=type(exc).__name__,stack=[(Path(f.filename).name,f.lineno) for f in traceback.extract_tb(exc.__traceback__)])
        sys.exit(1)



