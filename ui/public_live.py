# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Run only on a fresh desktop. The four hosts capture their own test windows by title."""
import os,sys,json,time,contextlib,tempfile,subprocess,threading
from pathlib import Path
from desktop import base,binpath,build,out,Client,m,post
qa=Path('E:/Moonlight-142-QA-b81f')
if len(sys.argv)>2:
    directory=Path(sys.argv[2])
    sys.stdout=sys.stderr=open(directory/'fixture.log','w',buffering=1)
    from four_hosts import Host
    import ctypes as c
    os.environ['SUNSHINE_FFMPEG']=str(base/('.cache/r09-capture.exe' if os.getenv('ML_RECOVERY_TEST') else 'engine/target/capture.exe'))
    os.environ['ML_CAPTURE_OUTPUT']=str(directory/'sender.log')
    if os.getenv('ML_RECOVERY_TEST'):
        os.chdir(directory)
        os.environ['ML_CAPTURE_CWD']=str(directory)
        os.environ['TEMP']=os.environ['TMP']=str(directory)
        os.environ['LOCALAPPDATA']=os.environ['APPDATA']=str(directory)

    for key in ['SUNSHINE_LAN_FIXTURE','SUNSHINE_SSH_FIXTURE']:os.environ.pop(key,None)
    os.environ['PYTHONPATH']=str(qa)
    os.environ['PATH']=str(binpath)+os.pathsep+os.environ['PATH']
    dll_dir=os.add_dll_directory(str(binpath))
    dll=c.CDLL(str(binpath/'moon151.dll'))
    dll.ml_call.restype=c.c_char_p
    def call(op,**params):
        r=json.loads(dll.ml_call(json.dumps(dict(op=op,**params)).encode()))
        assert r['ok'],r
        return r
    with contextlib.ExitStack() as stack:
        doc=call('init',profile=str(directory/'work.json'),identity=str(directory/'identity'),mode='default')['doc']
        doc.update(systemKeys=os.environ.get('ML_TEST_KEYS','local'),panes=[],layout=dict(direction='vertical',children=[dict(direction='horizontal',children=[dict(pane=k) for k in line]) for line in ['AB','CD']]),defaults={'resolution':'640x360','fps':'30','video-decoder':'software'},registeredHosts={},connectionTimeoutSeconds=12,absoluteMouseMode=True)
        script=(qa/'observe.py').read_text(encoding='utf8')
        script=script.replace("bg='#112639'","bg='#fffbed'").replace("fill='#29445b'","fill='#bfbfbf'").replace("fill='white'","fill='#192746'").replace("#79dfdb","#007577")
        script=script.replace('def draw():',"""stripe=[grid.create_rectangle(i*24,0,i*24+18,62,fill='#fff000',outline='') for i in range(28)]
def draw():
 for i,item in enumerate(stripe):
  grid.itemconfig(item,fill=['#ffffff','#ffb81d','#1ca2bb','#ffffff','#c5dcf8'][(i+int(time.time()*5))%5])""")
        if os.getenv("ML_GEOMETRY"):
            script=script.replace("draw()\nf=open", "draw()\ngrid.create_rectangle(0,0,640,360,outline='#ffffff',width=20)\nf=open")
        (directory/'bright.py').write_text(script,encoding='utf8')
        swap=os.environ.get("ML_TEST_APPS")
        if swap:
            script=script.replace("root=tk.Tk()", "open(sys.argv[-1]+'/pid','w').write(str(os.getpid())+' '+os.environ.get('SUNSHINE_APP_NAME','unknown'))\nroot=tk.Tk()")
            (directory/'bright.py').write_text(script,encoding='utf8')
        for i,key in enumerate('A' if swap else 'ABCD'):
            os.environ['ML_FIXTURE_TITLE']='title=Fixture'+key
            p=directory/key;p.mkdir()
            binary='E:/MoonParity1e36/sunshine-host.exe'
            command=[sys._base_executable,str(directory/'bright.py')]
            if swap:
                if swap=='auth401':binary=str(base/'engine/target/start08/host-rust/target/debug/sunshine-401.exe')
                elif swap=='denied':binary=str(base/'engine/target/start08/host-rust/target/debug/sunshine-host.exe')
                elif swap!='shipped':binary=str(base/'engine/target/status-fixture/host-rust/target/debug/sunshine-host.exe')
                if os.getenv('ML_FEATURE16') in ('loss-on','loss-off'):
                    binary=str(base/'engine/target/status-fixture/host-rust/target/debug/sunshine-loss.exe')
                    os.environ['MOON151_DROP_ONCE']=str(directory/'drop-one')
                Host(binary,42401,p,p,command).close()
                entries={i:dict(name=name,directory='',cover='',command=command+['--target',str(p)]) for i,name in [(1,'Desktop'),(2,'Second')]}
                (p/'web-apps.json').write_text(json.dumps(dict(entries=entries,revision=1,next=3)))
                doc['layout']={'pane':'A'}
            peer=Host(binary,42401+60*i,p,p,command)
            stack.callback(peer.close)
            if os.getenv("ML_RECOVERY_TEST"):
                import hashlib
                def sha(p):
                    with open(p,'rb') as f:return hashlib.file_digest(f,'sha256').hexdigest().upper()
                fixture=dict(control=42401,peer=swap,pid=peer.process.pid,cwd=str(Path.cwd()),path=binary,senderLog=os.environ['ML_CAPTURE_OUTPUT'],at=time.time_ns()//1000000,hostHash=sha(binary),captureHash=sha(os.environ['SUNSHINE_FFMPEG']))
                (out/(os.environ['ML_TEST_MODE']+'-fixture.json')).write_text(json.dumps(fixture,indent=1))

            addr=peer.address
            if i==0 and os.environ.get('ML_TEST_CLI'):
                import secrets
                mode=os.environ.get('ML_TEST_MODE','Default')
                launcher=str(binpath/(mode+'.cmd'))
                prefix=[os.environ['COMSPEC'],'/d','/c',launcher]
                pair=subprocess.Popen([*prefix,'--pair',addr,str(directory/'cli-test')],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE,creationflags=subprocess.CREATE_NO_WINDOW)
                if os.getenv('ML_TEST_STREAM'):
                    import win32api,win32process
                    ps=f"(Get-CimInstance Win32_Process -Filter \"ParentProcessId={pair.pid} AND Name='moon151-cli.exe'\").ProcessId"
                    time.sleep(.25)
                    child=int(subprocess.check_output(['powershell.exe','-NoProfile','-Command',ps],creationflags=subprocess.CREATE_NO_WINDOW,timeout=8))
                    handle=win32api.OpenProcess(0x410,False,child)
                    paths=[Path(win32process.GetModuleFileNameEx(handle,h)) for h in win32process.EnumProcessModules(handle)]
                    relevant=[q for q in paths if any(x in q.name.lower() for x in ('crt','ssl','crypto','moon151'))]
                    (out/(mode+'-cli-modules.txt')).write_text('\n'.join(map(str,relevant)),encoding='utf8')
                    assert all(q.parent.samefile(binpath) for q in relevant if 'crypto-3' in q.name.lower() or 'ssl-3' in q.name.lower())
                secret=(str(1000+secrets.randbelow(9000))+'\n').encode()
                pair.stdin.write(secret);pair.stdin.close()
                peer.approve(secret)
                assert pair.wait(12)==0
                assert subprocess.run([*prefix,'--probe-local','42401'],capture_output=True,timeout=12).returncode==0
                (out/(mode+'-pair.txt')).write_text('Pair via private stdin and loopback probe completed, exit 0')
            pin=call('pair',address=addr)['pin']
            peer.approve((pin+'\n').encode())
            for _ in range(100):
                if call('state')['pair']['status']!='pending':break
                time.sleep(.08)
            assert call('paired',address=addr)['paired']
            doc['registeredHosts'][addr]={'name':'편집실 '+key}
            doc['panes'].append(dict(id=key,host=addr,app='Desktop'))
        if os.environ.get('ML_TEST_FAULT'):
            doc['panes'][2]['overrides']={'video-codec':'AV1'}
        if len(doc['panes'])>=2:
            doc['panes'][1]['overrides']={'performance-overlay':'true'}
        if os.getenv('ML_GEOMETRY'):
            assert swap=='shipped' and os.getenv('ML_RECOVERY_TEST')
            doc.update(activePane='B',panes=[dict(id='A'),dict(id='B',host=addr,app='Desktop'),dict(id='C'),dict(id='D')],layout=dict(direction='vertical',children=[dict(direction='horizontal',children=[dict(pane=k) for k in line]) for line in ['AB','CD']]))
            doc['defaults']['video-fit']=os.environ['ML_GEOMETRY']
            if os.getenv('ML_NEW_PANE'):doc['panes'][2].update(host=addr,app='Desktop')
        if feature:=os.getenv('ML_FEATURE16'):
            doc.update(language='ko',absoluteMouseMode=feature!='raw',connectionWarnings=feature!='loss-off',configurationWarnings=feature!='loss-off',detectBlockedConnections=feature!='loss-off')
            if feature in ('raw','absolute'):doc['panes'][2].update(host=addr,app='Desktop')
        if os.getenv('ML_FEATURE16')=='ja18':
            doc.update(language='ja',absoluteMouseMode=False,focusFollowsMouse=True)
            doc['registeredHosts']['127.0.0.1:42461']={'name':'確認用'}
            doc['defaults'].update({'vsync':'true','frame-pacing':'true'})
        call('save',doc=doc)
        (directory/'work.json.connections.json').write_text(json.dumps({'192.0.2.9:47989':30}))
        if not swap:call('shutdown')
        (directory/'ready').touch()
        for _ in range(1600):
            if (directory/'stop').exists():break
            if os.getenv('ML_DROP_LINK') and (directory/'drop').exists():
                assert swap=='shipped' and os.getenv('ML_GEOMETRY') and os.getenv('ML_RECOVERY_TEST')
                (directory/'drop').unlink()
                old=peer.process.pid
                peer.close()
                (directory/'dropped').write_text(str(old))
            if os.getenv('ML_DROP_LINK') and (directory/'restart').exists():
                (directory/'restart').unlink()
                assert peer.process.poll() is not None
                (directory/'A.err').rename(directory/'A-first.err')
                peer=Host(binary,42401,p,p,command)
                stack.callback(peer.close)
                fixture.update(pid=peer.process.pid,at=time.time_ns()//1000000)
                file=out/(os.environ['ML_TEST_MODE']+'-fixture.json')
                file.rename(out/(os.environ['ML_TEST_MODE']+'-initial-fixture.json'))
                file.write_text(json.dumps(fixture,indent=1))
                (directory/'restarted').write_text(str(peer.process.pid))
            if swap and (directory/'check').exists():
                (directory/'check').unlink()
                status=call('apps',address=addr)
                (directory/'observed.tmp').write_text(json.dumps(status))
                (directory/'observed.tmp').rename(directory/'observed')
        
            time.sleep(.1)
        if swap:call('shutdown')
    sys.exit(0)

with tempfile.TemporaryDirectory(dir=base/'.cache' if os.getenv('ML_RECOVERY_TEST') else None,prefix='ui09-') as tmp:
    folder=Path(tmp)
    mode=os.environ.get('ML_TEST_MODE','Default')
    bindings=None
    if os.getenv("ML_RECOVERY_TEST"):
        from switch_bindings import CaptureLog
        bindings=CaptureLog(out,mode,build)
        os.environ.update(MOONLIGHT_FRAME_TRACE='1',MOONLIGHT_TEST_COUNTERS=str(out/(mode+'-frames.jsonl')))
    proc=m.launch([sys.executable,'-B',__file__,build,folder],folder)
    try:
        for _ in range(200):
            if (folder/'ready').exists():break
            time.sleep(.1)
        assert (folder/'ready').exists()
        with (out/(mode+('-app-cli.txt' if os.environ.get('ML_TEST_APPS') else '-cli.txt'))).open('w') as report:
            for i,params in enumerate([] if os.environ.get('ML_TEST_APPS') else [['--applist'],['--describe-app','1'],['--capture-app','1',str(folder/'art')],['--describe-app','invalid']]):
                command=[os.environ['COMSPEC'],'/d','/c',str(binpath/(mode+'.cmd')),params[0],'127.0.0.1:42401',str(folder/'identity'),*params[1:]]
                result=subprocess.run(command,capture_output=True,creationflags=subprocess.CREATE_NO_WINDOW,timeout=20)
                print(params[0],result.returncode,len(result.stdout),len(result.stderr),file=report)
        if os.getenv('ML_HELD_LOCAL'):
            from disconnect_local import inspect
            inspect(folder,mode,bindings)
            sys.exit(0)
        if os.getenv('ML_SWITCH_RACE'):
            subprocess.run([sys.executable,'-B',str(base/'ui/switch_race.py'),build,str(folder)],check=True)
            sys.exit(0)
        stream=os.getenv("ML_TEST_STREAM")
        original=(folder/'work.json').read_bytes()
        v=Client(folder,mode,*(['stream','127.0.0.1:42401','Desktop'] if stream else []))
        def state():
            return json.loads(v.trace.read_text().splitlines()[-1])
        def until(n):
            for _ in range(120):
                if sum(s[2] and not s[3] for s in state()['sessions'])==n:return
                time.sleep(.15)
            raise AssertionError(state())
        frames=folder/'frames';frames.mkdir()
        done=threading.Event()
        def capture():
            i=0
            while not done.is_set():
                start=time.monotonic()
                t=time.time_ns()//1000000
                shot=v.grab()
                iconic=m.api(m.u,'IsIconic',m.I,m.H)(v.h)
                with (out/(mode+'-recorder.csv')).open('a') as timing:
                    print(i,t,time.time_ns()//1000000,iconic,int(shot.getbbox() is None),sep=',',file=timing)
                shot.save(frames/f'{i:04}.png')
                i+=1
                done.wait(max(0,.1-(time.monotonic()-start)))
        recorder=threading.Thread(target=capture)
        try:
            if os.getenv('ML_GEOMETRY'):
                if os.getenv('ML_FEATURE16'):from feature_live import run
                elif os.getenv('ML_DROP_LINK'):from disconnect_live import run
                else:from geometry_live import run
                run(v,folder,state,until,bindings)
                sys.exit(0)
            if stream:
                until(1)
                time.sleep(1)
                v.snap('stream')
                live=state()
                v.close()
                assert original==(folder/'work.json').read_bytes()
                (out/(mode+'-stream.txt')).write_text('stream 127.0.0.1:42401 Desktop; profile bytes unchanged; '+json.dumps(live))
                sys.exit(0)
            if os.environ.get("ML_TEST_APPS"):
                recovery=os.getenv('ML_RECOVERY_TEST')
                def ports(label):bindings.sample(label,state()["sessions"])
                def videoReady():
                    for i in range(140):
                        sessions=state()['sessions']
                        if sessions and sessions[0][2] and not sessions[0][3]:
                            prefix='0/'+str(sessions[0][1])+'/'
                            rows=Path(str(v.trace)+'.render').read_text().splitlines()
                            if any(part.startswith(prefix) and int(part.split('/')[-1])>=6 for row in rows for part in row.split()[1:]):return
                        if sessions and sessions[0][3]:break
                        time.sleep(.1)
                    raise AssertionError(('no six decoded frames on current generation',state()))
                def finishRecording():
                    done.set()
                    recorder.join()
                    subprocess.run([str(binpath/'ffmpeg.exe'),'-loglevel','error','-y','-framerate','10','-i',str(frames/'%04d.png'),'-pix_fmt','yuv420p',str(out/(mode+'-switch.mp4'))],check=True)
                if recovery:recorder.start()
                if os.getenv('ML_FIRST_APP'):
                    assert not (folder/'A/pid').exists()
                    v.key(114);v.click(332,211);v.click(234,159,.9)
                    v.snap("first-app-list")
                    if os.getenv('ML_UNCERTAIN'):
                        import hashlib
                        def cold(label):
                            pane=v.doc()['panes'][0]
                            record=dict(step=label,mode=mode,assignment=pane.get('target') or [pane.get('host'),pane.get('app')],live=state()['sessions'],pidExists=(folder/'A/pid').exists(),sha=hashlib.sha256(v.path.read_bytes()).hexdigest())
                            v.snap(label)
                            with (out/(mode+'-cold.jsonl')).open('a') as f:print(json.dumps(record),file=f)
                            record.pop('step')
                            return record
                        idle=cold('idle')
                        assert not idle['live'] and not idle['pidExists']
                        v.click(902,399,.85)
                        assert idle==cold('uncertain')
                        v.key(27)
                        assert idle==cold('dismissed')
                    v.click(905,330,.9)
                else:v.key(119)
                until(1)
                if recovery:videoReady();ports("first-launch")
                v.snap("first-launch")
                v.click(493,35)
                v.click(332,211)
                v.click(234,159,1)
                v.snap("apps")
                import hashlib,ctypes
                originalPid=int((folder/'A/pid').read_text().split()[0])
                def alive(pid):
                    h=ctypes.windll.kernel32.OpenProcess(0x100000,False,pid)
                    if not h:return False
                    try:return ctypes.windll.kernel32.WaitForSingleObject(h,0)==258
                    finally:ctypes.windll.kernel32.CloseHandle(h)
                def replacementState(label):
                    current=None
                    if (folder/'identity').exists() and not label.startswith('failed'):
                        (folder/'check').touch()
                        for i in range(120):
                            if (folder/'observed').exists():break
                            time.sleep(.05)
                        current=json.loads((folder/'observed').read_text())['current']
                        (folder/'observed').unlink()
                    pane=v.doc()['panes'][0]
                    e=dict(step=label,build=build,mode=mode,assignment=pane.get('target') or [pane.get('host'),pane.get('app')],sessions=state()['sessions'],pid=(folder/'A/pid').read_text())
                    e.update(hostCurrent=current,profileSHA256=hashlib.sha256(v.path.read_bytes()).hexdigest(),originalAlive=alive(originalPid),currentAlive=alive(int(e['pid'].split()[0])),at=time.time_ns()//1000)
                    with (out/(mode+'-app-state.jsonl')).open('a') as f:print(json.dumps(e),file=f)
                    return e['assignment'],e['sessions'],e['pid'],e['profileSHA256'],e['originalAlive']
                before=replacementState('before')
                original=(folder/'A/pid').read_text()
                print("active app",original)
                if os.getenv("ML_FIRST_APP"):
                    v.click(907,330,.9)
                    v.snap("same-app")
                    assert replacementState("same")==before
                    v.key(114);v.click(332,211)
                    v.snap("cached-list")
                    v.click(850,400,.35);v.snap("assign-confirm")
                    assert replacementState("assign-prompt")==before
                    v.key(27)
                    assert replacementState("assign-cancel")==before
                
                v.click(890,402,.9)
                v.snap("confirm")
                checked=replacementState("confirm")
                if checked!=before:
                    print("Premature change or profile mutation",before,checked,flush=True)
                    raise AssertionError('changed before approval')
                v.key(27)
                v.snap("cancel-app")
                assert replacementState("cancel")==before
                assert (folder/'A/pid').read_text()==original
                print("cancelled",original)
                v.click(890,402,.8)
                if recovery:
                    v.click(657,447,.45)
                    v.snap("button-cancel")
                    assert replacementState("button-cancel")==before
                    v.click(900,398,.6)
                    v.snap("before-approval")
                    assert replacementState("before-approval")==before
                identity=folder/'identity'
                identity.rename(folder/'unavailable-for-test')
                try:
                    v.click(714,448,1.1) if recovery else v.click(680,398,1.1)
                    v.snap("replace-failed")
                    assert replacementState("failed")==before
                    assert (folder/'A/pid').read_text()==original
                    assert any(s[2] for s in state()['sessions'])
                    print("failure retained",original)
                    if recovery:
                        v.click(245,449,.4);v.snap("failure-details")
                        v.key(27);time.sleep(.25);v.snap("failure-return")
                        v.click(715,448,.6);v.snap("failure-recheck")
                        assert replacementState("failed-recheck")==before
                finally:
                    if identity.exists():identity.rename(folder/'new-empty')
                    (folder/'unavailable-for-test').rename(identity)
                if recovery:
                    v.click(715,448,.9);v.snap("verified")
                    assert replacementState("verified")==before
                    v.click(715,448,.9);v.snap("retry")
                    assert replacementState("retry-pending")==before
                    v.click(715,448,1.65)
                    if os.environ.get("ML_TEST_APPS") in ("denied","auth401"):
                        v.snap("denied");assert replacementState("denied")==before
                        v.click(245,449,.4);v.snap("denied-details");v.key(27);time.sleep(.25)
                        v.click(715,448,.9);v.snap("denied-verified")
                        assert replacementState("denied-verified")==before
                        v.key(27);v.snap("denied-dismissed")
                        assert replacementState("denied-dismissed")==before
                        videoReady();ports("denied");finishRecording()
                        sys.exit(0)
                    videoReady();ports("replaced")
                    finishRecording()
                else:
                    v.click(890,402,.8)
                    v.click(680,398,2.4)
                v.snap("replaced")
                after=replacementState("success")
                assert after[0]!=before[0] and after[1][0][1]!=before[1][0][1]
                now=(folder/'A/pid').read_text()
                assert now!=original and now.endswith("Second") and not after[-1] and alive(int(now.split()[0]))
                assert any(s[2] for s in state()['sessions'])
                print("replacement",now)
                (out/(mode+'-replacement.txt')).write_text(f'{build} {mode}\nInitial, cancelled and failed quit: {original}\nConfirmed: {now}\n')
                sys.exit(0)
            if os.environ.get('ML_TEST_FAULT'):
                v.click(391,36)
                v.click(152,399)
                v.key(119)
                time.sleep(8.5)
                assert any(t[0]=='C' and t[3] for t in state()['sessions']),state()
                v.snap('av1-failed')
                v.click(328,441)
                v.snap('av1-choices')
                v.key(27)
                v.click(210,439)
                assert v.doc()['panes'][2]['overrides']['video-codec']=='auto'
                assert 'video-codec' not in v.doc()['defaults']
                until(1)
                time.sleep(1.25)
                v.snap('av1-recovered')
                v.key(120)
                time.sleep(.5)
                v.snap('F9-result')
                assert state()['active']=='C'
                v.snap('F9')
                v.key(27)
                v.key(118)
                until(0)
                v.snap('F7')
                print('fault recovered and F7 F9 passed')
                sys.exit(0)
            if os.getenv('ML_TEST_SWITCH'):
                v.click(219,594)
                v.click(83,153)
                v.click(320,36)
                until(4)
                time.sleep(1.4)
                v.snap('switch-A')
                assert state()['selected']=='A'
                for i,(x,expected) in enumerate([(325,'B'),(101,'A'),(325,'B')]):
                    v.click(x,511,.07)
                    v.snap('switch-'+str(i)+'-'+expected)
                    assert state()['selected']==expected
                v.key(118)
                until(3)
                v.snap('switch-cleared')
                assert all(t[0]!='B' for t in state()['sessions'])
                v.key(119)
                until(4)
                time.sleep(1.2)
                v.snap('switch-restored')
                assert next(t[1] for t in state()['sessions'] if t[0]=='B')>4
                sys.exit(0)
            v.snap('before')
            v.click(219,594)
            v.snap('manage')
            v.click(83,153)
            v.click(395,32)
            until(4)
            time.sleep(.5)
            v.snap('split')
            (out/(mode+'-recorder.csv')).write_text('index,start_ms,end_ms,minimized,black\\n'.replace('\\n',chr(10)))
            recorder.start()
            v.click(660,180)
            v.snap('selected')
            v.click(689,594)
            v.snap('input')
            if os.environ.get('ML_TEST_KEYS')=='remote' and state()['active']!='B':
                assert state()['systemCapture']==False
                v.snap('remote-foreground-denied')
                print('remote declined, inactive desktop')
                sys.exit(0)
            assert state()['active']=='B',state()
            v.click(130,420)
            v.snap('split-active')
            print('selected C active B, capture/focus',state()['systemCapture'],state()['focused'])
            assert state()['active']=='B' and state()['selected']=='C',state()
            v.click(626,180)
            v.click(663,38)
            v.snap('settings-release')
            assert not state()['active']
            v.click(392,38)
            v.click(664,160)
            v.click(689,594)
            assert state()['active']=='B'
            v.key(27)
            v.snap('esc-release')
            assert not state()['active']
            v.click(484,594)
            until(3)
            v.snap('three')
            v.click(484,594)
            until(4)
            time.sleep(1.4)
            v.snap('four-return')
            if build=='151-r04':
                history=None
            else:
                history=json.loads((folder/'work.json.connections.json').read_text())
            print(history)
            if history:assert history['192.0.2.9:47989']==30 and history['127.0.0.1:42461']>history['127.0.0.1:42401']
            if history:(out/(mode+'-history.json')).write_text(json.dumps(history))
            v.click(320,36)
            v.snap('studio')
            v.key(122)
            time.sleep(.4)
            v.snap('fullscreen')
            print('fullscreen policy',state()['fullscreen'],state()['systemCapture'])
            v.key(120)
            time.sleep(.4)
            m.api(m.u,"ShowWindowAsync",m.I,m.H,m.I)(v.h,6)
            time.sleep(.4)
            print('minimized',state()['active'],state()['focused'],state()['systemCapture'])
            assert not state()["active"] and not state()["systemCapture"]
            m.api(m.u,"ShowWindowAsync",m.I,m.H,m.I)(v.h,9)
            time.sleep(.5)
            v.key(27)
            v.key(122)
            time.sleep(.4)
            done.set();recorder.join()
            v.resize(1280,840)
            v.snap('studio-1280')
            v.click(545,34)
            v.snap('split-1280')
            v.click(658,35)
            v.snap('hosts-1280')
            v.click(754,35)
            v.snap('layout-1280')
            v.click(836,35)
            v.snap('settings-1280')
            v.close()
            v=Client(folder,mode)
            v.key(114)
            v.snap('recent-reopen')
            def events(key):
                path=folder/key/'pointer.jsonl'
                return [json.loads(s)[1] for s in path.read_text().splitlines()] if path.exists() else []
            received={k:events(k) for k in 'ABCD'}
            print(received)
            (out/(mode+'-pointer.json')).write_text(json.dumps(received))
            assert not any(received[key] for key in 'ACD')
            assert 513 in received['B'] and 514 in received['B']
            subprocess.run([str(binpath/'ffmpeg.exe'),'-loglevel','error','-y','-framerate','10','-i',str(frames/'%04d.png'),'-pix_fmt','yuv420p',str(out/(mode+'-live.mp4'))],check=True)
        finally:
            done.set()
            if recorder.is_alive():recorder.join()
            if not stream:v.close()
    finally:
        (folder/'stop').touch()
        m.api(m.k,'WaitForSingleObject',m.D,m.H,m.D)(proc,15000)
        if bindings:bindings.close()
        if os.getenv('ML_TEST_APPS') and (folder/'A.err').exists():
            import re
            raw=(folder/'A.err').read_text(errors='replace')
            kinds=re.findall(r'TEST_AUTH_CANCEL_(?:DENIED|401)|os error [0-9]+|[Tt]imeout|[Tt]imed out|[Nn]o such file|[Cc]onnection reset|[Aa]ddress already in use|[Cc]apture failed|[Ww]indow not found',raw)
            (out/(mode+'-host-errors.json')).write_text(json.dumps(kinds))
            markers=re.findall(r'TEST_AUTH_CANCEL_(?:DENIED|401) unix_ms=\d+ host_pid=\d+ current=\d+',raw)
            if os.getenv('ML_RECOVERY_TEST'):
                (out/(mode+'-denials.txt')).write_text('\n'.join(markers))
                if (folder/'sender.log').exists():
                    sender=(folder/'sender.log').read_text(errors='replace')
                    (out/(mode+'-sender.txt')).write_text('\n'.join(t for t in sender.splitlines() if t.startswith('CAPTURE_') or 'bind failed' in t))
                if os.getenv('ML_TEST_APPS') in ('denied','auth401'):assert len(markers)==1,markers
        if not (folder/'ready').exists():print((folder/'fixture.log').read_text()[-450:],[p.read_text(errors='replace')[-350:] for p in folder.glob('*.err')])

