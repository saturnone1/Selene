# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
import os, sys, time, tempfile, ctypes as c
from pathlib import Path
sys.path.insert(0,'E:/Moonlight-142-QA-b81f')
import motion_test as m
from motion_test import k,H,D,api,u,w,I
base=Path(__file__).resolve().parents[1]
build=sys.argv[1]
out=base/'handoff/ui'/build
out.mkdir(exist_ok=True)
m.iced=True
post=api(u,'PostMessageW',I,H,w.UINT,w.WPARAM,w.LPARAM)
for mode in ('Default','Direct'):
    with tempfile.TemporaryDirectory() as tmp:
        p=Path(tmp)
        os.environ.update(LOCALAPPDATA=tmp,APPDATA=tmp,QT_QUICK_BACKEND='software',QML_DISABLE_DISK_CACHE='1')
        command=[os.environ['COMSPEC'],'/d','/c',base/os.getenv('ML_TEST_DIR','builds')/build/'Moonlight'/(mode+'.cmd'),'--profile',p/'work.json','--identity-dir',p/'identity']
        proc=m.launch(command,tmp)
        h=None
        try:
            for _ in range(80):
                handles=m.windows()
                if handles:
                    h=handles[0]
                    break
                time.sleep(.1)
            assert h
            time.sleep(.6)
            m.shot(h,None).save(out/(mode+'-launch.png'))
            assert (p/'identity').exists()
        finally:
            if h:post(h,16,0,0)
            assert api(k,'WaitForSingleObject',D,H,D)(proc,5000)==0
            code=D()
            api(k,'GetExitCodeProcess',I,H,c.POINTER(D))(proc,c.byref(code))
            print(mode,'exit',code.value)
            assert code.value==0

