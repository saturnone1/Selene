# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Isolated public entry tests. Hidden web targets are never navigated."""
from desktop import *
def report(mode,**fields):
    with (out/(mode+'-web.jsonl')).open('a') as f:print(json.dumps(fields),file=f)
def web(mode):
    with tempfile.TemporaryDirectory(dir=base/'.cache') as t:
        d=Path(t);w=d/'work.json'
        os.environ.update(LOCALAPPDATA=t,APPDATA=t,USERPROFILE=t)
        def write(p,obj):p.write_text(json.dumps(obj));return p.read_bytes()
        def read(p):return json.loads(p.read_text())
        doc=dict(version=1,language='ko',configurationWarnings=False,activePane='A',panes=[dict(id='A'),dict(id='W',target=dict(kind='web',url='file:///not-opened'))],layout={'pane':'A'},defaults={},presets=[],registeredHosts={'127.0.0.1:42401':{}})
        bad=write(w,doc)
        v=Client(d,mode)
        try:v.snap('invalid-v1')
        finally:v.close()
        assert w.read_bytes()==bad
        report(mode,case='invalid-v1',sourcePreserved=True)
        sibling=Path(str(w)+'.web-v2.json')
        if mode=='Direct':
            doc['version']=2;doc['panes'][1]['target']['url']='https://example.invalid/'
            write(sibling,doc)
        cmd=[os.environ['COMSPEC'],'/d','/c',binpath/(mode+'.cmd'),'--profile',w,'--identity-dir',d/'identity','--web-profile']
        h=m.launch(cmd,d)
        assert api(k,'WaitForSingleObject',D,H,D)(h,6000)==0
        code=D();api(k,'GetExitCodeProcess',I,H,c.POINTER(D))(h,c.byref(code))
        report(mode,case='flag-without-sibling' if mode=='Default' else 'direct-with-sibling',exit=code.value)
        assert code.value!=0
        if mode=='Direct':return
        doc['version']=2;doc['panes'][1]['target']['url']='https://example.invalid/'
        orig=write(sibling,doc)
        v=Client(d,mode,'--web-profile')
        try:
            v.resize(960,900);v.click(318,36);v.click(214,856);v.snap('v2-manage')
            dest=d/'copy.json';v.click(551,523);v.type(str(dest));v.click(213,581);v.snap('v2-export')
            copy=Path(str(dest)+'.web-v2.json')
            assert not dest.exists() and read(copy)['version']==2 and read(copy)['panes'][1]['target']==doc['panes'][1]['target']
            assert sibling.read_bytes()==orig and w.read_bytes()==bad
            report(mode,case='v2-mixed-export',version=2,hiddenWebPreserved=True,sourcePreserved=True)
            v.click(775,519);v.click(551,523);v.type(str(d/'legacy.json'));v.click(389,578)
            legacy=read(d/'legacy.json')
            assert legacy['version']==1 and not any('target' in p for p in legacy['panes'])
            assert sibling.read_bytes()==orig and w.read_bytes()==bad
            report(mode,case='v1-sanitized-export',version=1,sourcePreserved=True)
            v.resize(960,640);v.click(568,36);v.click(413,99);v.click(280,261);v.click(403,443);v.click(716,351);v.snap('clear-hidden-web')
            assert read(sibling)['version']==2 and len(read(sibling)['panes'])==1
            v.resize(960,900);v.click(318,36);v.click(214,856)
            dest=d/'stream-only.json';v.click(775,519);v.click(551,523);v.type(str(dest));v.click(213,581);v.snap('stream-only-export')
            copy=Path(str(dest)+'.web-v2.json')
            assert not dest.exists() and read(copy)['version']==2 and len(read(copy)['panes'])==1
            assert w.read_bytes()==bad
            report(mode,case='v2-export-after-web-removed',version=2,visibleCount=1,legacyUnchanged=True)
        finally:v.close()
if __name__=='__main__':web(sys.argv[2])
