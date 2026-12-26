# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Operate only the application window on our newly created, noninteractive desktop."""
import os, sys, time, ctypes as c, tempfile, json, subprocess
from pathlib import Path
sys.path.insert(0,'E:/Moonlight-142-QA-b81f')
import motion_test as m
from motion_test import k,H,D,api,u,w,I
base=Path(__file__).resolve().parents[1]
build=sys.argv[1]
binpath=base/os.getenv('ML_TEST_DIR','builds')/build/'Moonlight'
out=base/'handoff/ui'/os.getenv('ML_TEST_OUTPUT',build)
out.mkdir(exist_ok=True)
m.iced=True
post=api(u,'PostMessageW',I,H,w.UINT,w.WPARAM,w.LPARAM)
class Client:
    def __init__(self,folder,mode,*extra):
        self.mode=mode
        self.path=folder/'work.json'
        self.trace=out/(mode+os.getenv('ML_TEST_TRACE_SUFFIX','')+'-trace.jsonl')
        os.environ.update(LOCALAPPDATA=str(folder),APPDATA=str(folder),QT_QUICK_BACKEND='software',QML_DISABLE_DISK_CACHE='1',MOON151_TRACE=str(self.trace))
        cmd=[os.environ['COMSPEC'],'/d','/c',binpath/(mode+'.cmd'),'--profile',self.path,'--identity-dir',folder/'identity',*extra]
        self.proc=m.launch(cmd,folder)
        for _ in range(100):
            handles=m.windows()
            if handles:
                self.h=handles[0]
                break
            time.sleep(.1)
        time.sleep(.6)
        self.resize(960,640)
        import win32api,win32process
        _,pid=win32process.GetWindowThreadProcessId(self.h)
        handle=win32api.OpenProcess(0x410,False,pid)
        modules=[Path(win32process.GetModuleFileNameEx(handle,h)) for h in win32process.EnumProcessModules(handle)]
        (out/(mode+'-runtime.txt')).write_text('\n'.join(str(q) for q in modules if any(token in q.name.lower() for token in ('crypto','ssl','crt','moon151'))),encoding='utf8')
        libs=[q for q in modules if q.name.lower() in ('libcrypto-3-x64.dll','libssl-3-x64.dll','moon151.dll')]
        (out/(mode+'-modules.txt')).write_text('\n'.join(str(q) for q in libs),encoding='utf8')
        assert len(libs)==3 and all(q.parent.samefile(binpath) for q in libs),libs

    def resize(self,width,height):
        a,b=w.RECT(),w.RECT()
        api(u,'GetClientRect',I,H,c.POINTER(w.RECT))(self.h,c.byref(a))
        api(u,'GetWindowRect',I,H,c.POINTER(w.RECT))(self.h,c.byref(b))
        self.width,self.height=width,height
        api(u,'SetWindowPos',I,H,H,I,I,I,I,D)(self.h,None,0,0,width+b.right-b.left-a.right,height+b.bottom-b.top-a.bottom,4)
        time.sleep(.28)
        p=w.POINT()
        api(u,'ClientToScreen',I,H,c.POINTER(w.POINT))(self.h,c.byref(p))
        self.offset=(p.x,p.y)

    def grab(self):
        x,y=self.offset
        return m.shot(self.h,None).crop((x,y,x+self.width,y+self.height))

    def snap(self,name):
        self.grab().save(out/(self.mode+'-'+name+'.png'))

    def click(self,x,y,delay=.28):
        for msg,flag in [(512,0),(513,1),(514,0)]:
            assert post(self.h,msg,flag,x|(y<<16))
            time.sleep(.018)
        time.sleep(delay)

    def key(self,code):
        post(self.h,256,code,1)
        post(self.h,257,code,0xc0000001)
        time.sleep(.15)

    def type(self,text):
        for ch in text:post(self.h,258,ord(ch),1)
        time.sleep(.1)

    def close(self):
        post(self.h,16,0,0)
        assert api(k,'WaitForSingleObject',D,H,D)(self.proc,5000)==0
        code=D()
        api(k,'GetExitCodeProcess',I,H,c.POINTER(D))(self.proc,c.byref(code))
        assert code.value==0

    def doc(self):
        return json.loads(self.path.read_text(encoding="utf8"))

def smoke(mode):
    with tempfile.TemporaryDirectory() as temp:
        folder=Path(temp)
        doc=dict(version=1,panes=[dict(id=k) for k in 'ABCD'],defaults={},layout=dict(direction='vertical',children=[dict(direction='horizontal',children=[dict(pane=i) for i in row]) for row in ['AB','CD']]),registeredHosts={'127.0.0.1:47989':{}},presets=[],customTest={'unchanged':True})
        (folder/'work.json').write_text(json.dumps(doc))
        v=Client(folder,mode)
        try:
            v.click(580,34)
            v.snap('layout-before')
            v.click(160,255)
            v.click(480,460)
            v.snap('draft')
            v.click(740,600)
            v.snap('applied')
            assert v.doc()['layout']!=doc['layout']
            v.click(391,36)
            v.click(650,195)
            v.click(490,40)
            v.click(870,102)
            v.type('studio.local')
            v.key(13)
            v.snap('later-host')
            assert len(v.doc()['registeredHosts'])==2
            v.click(330,156)
            v.snap('assigned')
            assert any(p.get('host')=='studio.local:47989' for p in v.doc()['panes'])
            v.click(665,36)
            v.click(740,183)
            v.snap('options')
            v.key(40);v.key(40);v.key(40);v.key(13)
            v.snap('QHD')
            v.click(125,375)
            v.click(785,248)
            v.key(40);v.key(13)
            v.snap('reduce')
            previous=v.doc()
            assert previous['defaults']['resolution']=='2560x1440' and previous['reducedMotion']
            v.click(585,36)
            v.click(590,601)
            v.snap('undo')
            current=v.doc()
            assert current['layout']==doc['layout']
            previous['layout']=doc['layout']
            assert previous==current
        finally:v.close()
        v=Client(folder,mode)
        try:
            v.snap('restart')
            assert v.doc()==current
            print(mode,'undo persisted, unrelated fields unchanged')
        finally:v.close()
if __name__=='__main__':
    for mode in ('Default','Direct'):smoke(mode)
