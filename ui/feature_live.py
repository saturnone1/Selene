# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Controlled UI fixture on private desktop, no system mouse movement."""
from desktop import *
import json,time,os,subprocess,sys
def run(v,folder,state,until,bindings):
    feature=os.environ['ML_FEATURE16'];mode=v.mode
    scale=float(os.environ['QT_SCALE_FACTOR'])
    def record(stage,**kw):
        with (out/(mode+'-observed.jsonl')).open('a') as f:print(json.dumps(dict(at=time.time_ns()//1000,stage=stage,state=state(),**kw)),file=f)
    def wait(predicate,limit=7):
        end=time.monotonic()+limit
        while not predicate() and time.monotonic()<end:time.sleep(.06)
        return predicate()
    def events():
        p=folder/'A/pointer.jsonl'
        return [json.loads(s) for s in p.read_text().splitlines()] if p.exists() else []
    def mouse(x,y,msg=512,flags=0):
        assert post(v.h,msg,flags,x|(y<<16));time.sleep(.032)
    if feature=='loss-on':
        for op,params in [('--probe-local',['42401']),('--pair',['127.0.0.1:42401',str(folder/'unused')])]:
            proc=subprocess.run([os.environ['COMSPEC'],'/d','/c',str(binpath/(mode+'.cmd')),op,*params],input=b'',capture_output=True,creationflags=subprocess.CREATE_NO_WINDOW,timeout=10)
            assert proc.returncode==(0 if op=='--probe-local' else 1)
            assert b'PASS loopback' in proc.stdout if not proc.returncode else b'private stdin' in proc.stderr
            record('diagnostic',op=op,exit=proc.returncode,stdout=proc.stdout.decode().strip(),stderr=proc.stderr.decode().strip())
    v.resize(round(960*scale),round(640*scale))
    if feature=="ja18":
        v.key(119);until(1);time.sleep(1.3)
        bindings.sample('B',state()['sessions'])
        def take(tag):
            time.sleep(.25);record(tag);v.snap(tag)
        take('start');v.key(120);take('denied')
        v.click(898,523);take('details')
        v.key(27);take('escape')
        v.key(13);take('reopen')
        v.key(9);take('tab')
        v.key(13);take('closed')
        v.click(708,597);take('retry')
        assert state()['activationAttempts']==2 and not state()['active']
        v.click(620,38);take('settings');time.sleep(.6);take('settings-settled')
        v.click(490,38);take('devices');v.click(700,105);time.sleep(2.5);take('refresh')
        v.click(426,35);v.key(122);time.sleep(.6);take('fullscreen')
        for x in [115,117,119]:mouse(x,165)
        take('hover');v.key(122);time.sleep(.5);take('restored')
        (out/(mode+'-receiver.jsonl')).write_text(''.join(json.dumps(e)+'\n' for e in events()))
        return
    v.click(round(391*scale),round(36*scale))
    v.click(round(655*scale),round(180*scale))
    v.key(119);until(1);time.sleep(1.25)
    bindings.sample('B',state()['sessions'])
    record('initial',options={k:v.doc()[k] for k in ['absoluteMouseMode','connectionWarnings','configurationWarnings','detectBlockedConnections']})
    v.snap('initial')
    if feature.startswith('loss'):
        prior=state()['quality'][0][2]
        (folder/'drop-one').touch()
        seen=wait(lambda:state()['quality'][0][2]>prior)
        time.sleep(.28);record('loss',recovery=seen);v.snap('loss')
        assert seen and state()['quality'][0][3]==(feature=='loss-on')
        time.sleep(3.3);record('settled');v.snap('settled')
        assert not state()['quality'][0][3]
    elif feature=='edges':
        from targeted_edges import check
        check(v,scale,state,record,events,mouse)
    elif feature in ('raw','absolute'):
        v.key(120);time.sleep(.4);record('activated');v.snap('activated')
        if feature=="raw" and build=="151-r17":
            def denied(label,count):
                time.sleep(.3)
                a=state()
                record(label);v.snap(label)
                assert a['lastForegroundRejected'] and not a['rawMouse'] and not a['active']
                assert a['activationAttempts']==count and a['selected']=='B' and a['sessions'][0][:2]==['B',1]
            denied('f9-denied',1)
            v.click(899,526);denied('details',1)
            v.click(270,399);denied('closed',1)
            time.sleep(1)
            v.click(672,596);denied('retry',2)
        n=len(events())
        if feature=="absolute":mouse(700,180);mouse(700,180,513,1);mouse(700,180,514,0)
        for x in (670,860,920,940,958,959,958,900,600,450,150,5,0,1):mouse(x,225)
        time.sleep(.45);record('ordinary-motion',receiver=events()[n:])
        v.key(27);time.sleep(.35);record('released')
        assert not state()['active'] and not state()['rawMouse']
        # Esc on rejected activation navigates back. Explicitly reopen split view.
        v.click(391,36);v.click(655,180);v.key(118);until(0);time.sleep(.9)
        v.click(165,440);assert state()['selected']=='C'
        v.key(119);until(1);time.sleep(1.2)
        assert state()['sessions'][0][0]=='C' and not state()['active']
        bindings.sample('C',state()['sessions'])
        v.snap('selected-C')
        n=len(events())
        for x in (5,200,400,500,899,959,0):mouse(x,450)
        time.sleep(.4);record('selected-C',receiver=events()[n:])
        assert state()['selected']=='C' and not events()[n:]
    (out/(mode+'-receiver.jsonl')).write_text(''.join(json.dumps(e)+'\n' for e in events()))

