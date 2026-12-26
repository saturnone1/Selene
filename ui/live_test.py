# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
import sys,os,contextlib,tempfile,time,subprocess
from pathlib import Path
base=Path(__file__).resolve().parents[1]
qa=Path('E:/Moonlight-142-QA-b81f')
sys.path.append(str(qa))
build=sys.argv[1]
out=base/'handoff/ui'/build
out.mkdir(exist_ok=True)
if len(sys.argv)==2:
    from motion_test import launch,api,k,H,D
    p=launch([sys.executable,'-B',__file__,build,'child'],base)
    assert api(k,'WaitForSingleObject',D,H,D)(p,150000)==0
    log=(base/'.cache/live.log').read_text(encoding='utf8')
    print(log[-1100:])
    sys.exit(0 if log.rstrip().endswith('PASS') else 1)
sys.stdout=sys.stderr=open(base/'.cache/live.log','w',encoding='utf8',buffering=1)
from four_hosts import Host
os.environ.update(QT_QPA_PLATFORM='offscreen',QT_QUICK_BACKEND='software',SUNSHINE_FFMPEG=str(base/'engine/target/capture.exe'))
for k in ['SUNSHINE_LAN_FIXTURE','SUNSHINE_SSH_FIXTURE']:os.environ.pop(k,None)
from types import SimpleNamespace
import main
from main import *
from PySide6.QtTest import QTest
from PySide6.QtCore import QPoint
main.bin_dir=base/'builds'/build/'Moonlight'
app=QGuiApplication([])
QFontDatabase.addApplicationFont(str(main.bin_dir/'assets/font.ttf'))
v=QQuickView()
v.setResizeMode(QQuickView.SizeRootObjectToView)
def waitfor(fn):
    for i in range(250):
        QTest.qWait(70)
        s=b.call(dict(op="state"))
        if fn(s):return s
    print([f.read_text(errors='replace')[-500:] for f in path.glob('*.err')]);raise RuntimeError(str(s))
def snap(name):
    QTest.qWait(220)
    print(name,r.property("page"),r.property("message"))
    assert v.grabWindow().save(str(out/(name+'.png')))
def click(x,y):
    QTest.mouseClick(v,Qt.LeftButton,Qt.NoModifier,QPoint(x,y))
    QTest.qWait(160)
with tempfile.TemporaryDirectory() as tmp,contextlib.ExitStack() as stack:
    path=Path(tmp)
    b=Bridge(v,SimpleNamespace(profile=path/'test.json',identity_dir=None,mode='default'))
    v.installEventFilter(b)
    for k,x in dict(bridge=b,directMode=False,offline=True).items():v.rootContext().setContextProperty(k,x)
    v.setSource(QUrl.fromLocalFile(str(main.bin_dir/'Main.qml')))
    r=v.rootObject()
    v.resize(960,640)
    v.show()
    b.start()
    snap('first-960')
    v.resize(1280,840)
    snap('first-1280')
    v.resize(960,640)
    doc=b.call(dict(op='template',id=r.property('chosen'),count=4))['doc']
    doc.update(defaults={'resolution':'640x360','fps':'30','video-decoder':'software'},connectionTimeoutSeconds=12,registeredHosts={})
    for i,key in enumerate('ABCD'):
        os.environ['ML_FIXTURE_TITLE']='title=Fixture'+key
        p=path/key;p.mkdir()
        peer=Host('E:/MoonParity1e36/sunshine-host.exe',42401+60*i,p,p,[sys._base_executable,'-B',str(qa/'observe.py')])
        stack.callback(peer.close)
        addr=peer.address
        pin=b.call(dict(op='pair',address=addr))['pin']
        peer.approve((pin+'\n').encode())
        assert waitfor(lambda s:s['pair']['status']!='pending')['pair']['status']=='paired'
        doc['registeredHosts'][addr]={'name':'편집실 '+key}
        doc['panes'][i].update(host=addr,app='Desktop')
    stack.callback(b.stop)
    assert b.call(dict(op='save',doc=doc))['ok']
    b.completed.emit('init',json.dumps(dict(doc=doc,ok=True)))
    r.setProperty('page',1)
    snap('before')
    for pane in doc['panes']:
        print(b.call(dict(op='connect',id=pane['id'])))
    s=waitfor(lambda s:len(s['sessions'])==4 and all(x['ready'] and x['frames']>5 for x in s['sessions']))
    print('frame counters',[(x['id'],x['frames']) for x in s['sessions']])
    snap('four')
    click(660,170)
    snap('selected')
    click(660,600)
    snap('input')
    print('active',b.active);assert b.active==doc['panes'][1]['id']
    click(640,158)
    click(688,35);QTest.qWait(350);assert (path/'B/pointer.jsonl').exists();print('buttons',[json.loads(l)[1] for l in (path/'B/pointer.jsonl').read_text().splitlines()][-5:])
    snap('released-settings')
    assert not b.active
    for size in (960,1280):
        v.resize(size,640 if size==960 else 840)
        for i,name in enumerate(['studio','split','devices','layout','settings']):
            r.setProperty('page',i)
            snap(f'{name}-{size}')
    v.resize(960,640)
    frames=path/'frames'
    frames.mkdir()
    for i in range(72):
        if i in (0,12,24,36,48,60):click(*{0:(290,35),12:(395,35),24:(580,35),36:(180,240),48:(790,450),60:(650,600)}[i])
        QTest.qWait(60)
        v.grabWindow().save(str(frames/f'{i:03}.png'))
    subprocess.run([str(main.bin_dir/'ffmpeg.exe'),'-loglevel','error','-y','-framerate','12','-i',str(frames/'%03d.png'),'-pix_fmt','yuv420p',str(out/'interaction.mp4')],check=True)
    print('PASS')


