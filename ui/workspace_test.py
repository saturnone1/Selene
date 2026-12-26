# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Public entry regression on isolated Win32 desktops. Never use SendInput."""
from desktop import *
def chord(v, host, letter):
    for msg,key in [(256,host),(256,ord(letter)),(257,ord(letter)),(257,host)]:
        post(v.h,msg,key,1 if msg==256 else 0xc0000001)
        time.sleep(.07)
    time.sleep(.25)

def state(v):
    return json.loads(v.trace.read_text().splitlines()[-1])

def run(mode):
    with tempfile.TemporaryDirectory() as t:
        root=Path(t)
        path=root/'work.json'
        addr='192.0.2.33:47989'
        doc=dict(version=1,defaults={},panes=[dict(id='A',host=addr,app='Desktop')],layout={'pane':'A'},presets=[],activePane='A',hostKey="F24",registeredHosts={addr:{'name':'Alpha'}},language='한국어')
        path.write_text(json.dumps(doc))
        original=path.read_bytes()
        v=Client(root,mode)
        v.key(112)
        v.snap("help")
        v.key(27)
        chord(v,135,'M')
        v.snap('host-menu')
        chord(v,135,'F')
        assert state(v)['fullscreen']
        chord(v,135,'F')
        assert not state(v)['fullscreen']
        v.resize(960,640)
        v.key(113)
        v.click(148,162)
        v.type('North')
        v.snap('dirty')
        post(v.h,16,0,0)
        time.sleep(.35)
        v.snap('close-question')
        v.key(27)
        v.snap('cancel-close')
        assert path.read_bytes()==original
        post(v.h,16,0,0)
        time.sleep(.25)
        v.click(340,325)
        if api(k,'WaitForSingleObject',D,H,D)(v.proc,3500)!=0:
            v.snap('unexpected-close')
            post(v.h,16,0,0)
            time.sleep(.3)
            v.click(340,325)
            raise AssertionError("Close action failed")
        assert path.read_bytes()==original
        v=Client(root,mode)
        v.key(113)
        v.click(148,162)
        v.type('North')
        post(v.h,16,0,0)
        time.sleep(.25)
        v.click(414,325)
        if api(k,'WaitForSingleObject',D,H,D)(v.proc,3500)!=0:
            v.snap('unexpected-close')
            post(v.h,16,0,0)
            time.sleep(.3)
            v.click(340,325)
            raise AssertionError("Close action failed")
        assert 'North' in v.doc()['registeredHosts'][addr]['name']
        v=Client(root,mode)
        v.key(114)
        v.snap('close-reopen')
        v.close()
        assert not Path(str(path)+'.connections.json').exists()
        print(mode,'F24+M, F24+F, cancel/discard/save, no false history')
if __name__=='__main__':
    for mode in ('Default','Direct'):run(mode)
