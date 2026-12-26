# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
import ctypes as c,json,os,subprocess,tempfile,time
from pathlib import Path
base=Path(__file__).resolve().parents[1]
directory=os.add_dll_directory(str(base/'bin'))
dll=c.CDLL(str(base/'bin/moon151.dll'))
dll.ml_call.restype=c.c_char_p
def call(op,**kwargs):
    reply=json.loads(dll.ml_call(json.dumps(dict(op=op,**kwargs)).encode()))
    assert reply['ok'],reply
    return reply
def verify():
    target={'address':'127.0.0.1:42101','name':'Moon151 Isolated'}
    with subprocess.Popen([str(base/'target/release/examples/advertise_loopback.exe')],stdin=subprocess.PIPE,stdout=subprocess.PIPE,creationflags=subprocess.CREATE_NO_WINDOW) as pub:
        try:
            assert pub.stdout.readline().strip()==b'Ready'
            time.sleep(1)
            for i in range(2):
                hosts=call('scan',loopbackOnly=True)['hosts']
                print('QA-013 loopback',i,hosts,flush=True)
                assert hosts.count(target)==1
        finally:
            pub.communicate(b'quit\n',timeout=5)
    assert target not in call('scan',loopbackOnly=True)['hosts']
    print('QA-013 fresh browse after advertiser shutdown PASS')
if __name__=='__main__':
    with tempfile.TemporaryDirectory() as tmp:
        for mode in ('default','direct'):
            print('Mode',mode,flush=True)
            call('init',profile=tmp+'/workspace.json',identity=tmp+'/id',mode=mode)
            verify()
            call('shutdown')



