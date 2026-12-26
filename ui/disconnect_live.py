# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Only the isolated fixture host receives quit. No client release before disconnect."""
import json,time
from desktop import out,post
from switch_bindings import table

def run(v,folder,state,until,bindings):
    def file(name):return out/(v.mode+'-'+name)
    events=folder/'A/pointer.jsonl'
    def received():
        return [json.loads(line) for line in events.read_text().splitlines()] if events.exists() else []
    def log(stage,**args):
        row=dict(at=time.time_ns()//1000,stage=stage,state=state(),**args)
        print(row,flush=True)
        with file('loss.jsonl').open('a') as f:print(json.dumps(row),file=f)
    def wait(test,seconds=12):
        stop=time.monotonic()+seconds
        while not test():
            if time.monotonic()>stop:raise AssertionError(state())
            time.sleep(.05)
    def postmouse(msg,flag):
        assert post(v.h,msg,flag,710|(165<<16))
        time.sleep(.05)
    def inactive():
        x=state()
        return not (x['active'] or x['releasing'] or x['systemCapture'] or x['backgroundController'])
    try:
        v.click(391,36);v.click(655,180);v.key(119);until(1)
        time.sleep(1.5)
        bindings.sample('B-before-drop',state()['sessions'])
        v.key(120);wait(lambda:state()['active']=='B')
        gen=state()['sessions'][0][1]
        oldpid=int((folder/'A/pid').read_text().split()[0])
        log('capture',appPid=oldpid)
        postmouse(512,0);postmouse(513,1)
        wait(lambda:any(e[1]==513 for e in received()))
        time.sleep(.2)
        assert [e[1] for e in received() if e[1]!=512]==[513]
        v.snap('held');log('down-confirmed',events=received())
        (folder/'drop').touch()
        wait(lambda:(folder/'dropped').exists(),16)
        log('fixture-stopped',host=int((folder/'dropped').read_text()),events=received())
        wait(lambda:inactive() and all(s[3] for s in state()['sessions']),35)
        wait(lambda:not list(table()))
        time.sleep(.4)
        v.snap('lost')
        prior=received()
        log('lost-without-physical-up',events=prior,udp=list(table()))
        file('old-receiver.jsonl').write_bytes(events.read_bytes())
        (folder/'restart').touch()
        wait(lambda:(folder/'restarted').exists())
        log('fixture-restarted',host=int((folder/'restarted').read_text()))
        time.sleep(.6)
        if not any(s[2] and not s[3] for s in state()['sessions']):v.key(119)
        until(1)
        time.sleep(1.4)
        assert state()['sessions'][0][1]!=gen
        bindings.sample('B-after-drop',state()['sessions'])
        v.snap('reconnected')
        log('new-generation',appPid=int((folder/'A/pid').read_text().split()[0]),events=received()[len(prior):])
        assert inactive() and received()==prior
        v.key(120);wait(lambda:state()['active']=='B');time.sleep(.7)
        log('explicit-capture',events=received()[len(prior):])
        assert received()==prior
        postmouse(514,0);time.sleep(.7)
        log('late-up',events=received()[len(prior):])
        assert received()==prior
        postmouse(512,0);postmouse(513,1);postmouse(514,0)
        wait(lambda:any(e[1]==514 for e in received()[len(prior):]))
        time.sleep(.25)
        fresh=received()[len(prior):]
        log('new-click',events=fresh)
        assert [e[1] for e in fresh if e[1]!=512]==[513,514]
        v.snap('new-click');v.key(27);wait(inactive)
        log('done')
    finally:
        if events.exists():file('receiver.jsonl').write_bytes(events.read_bytes())
