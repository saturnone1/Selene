# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
from pair_live import *
import secrets
if len(sys.argv)==3:
    with tempfile.TemporaryDirectory(dir=base/'.cache') as temp:
        for k in ['LOCALAPPDATA','APPDATA','USERPROFILE','HOME','TMP','TEMP']:os.environ[k]=temp
        h=m.launch([sys.executable,'-B',__file__,build,mode,temp],Path(temp))
        assert m.api(m.k,'WaitForSingleObject',m.D,m.H,m.D)(h,30000)==0
        assert json.loads(path('pair.jsonl').read_text().splitlines()[-1])['step']=='complete'
else:
    d=Path(sys.argv[3])
    a=Host(42401,d)
    try:
        p=sp.Popen([os.environ['COMSPEC'],'/d','/c',str(binpath/(mode+'.cmd')),'--pair','127.0.0.1:42401',str(d/'identity')],stdin=sp.PIPE,stdout=sp.PIPE,stderr=sp.PIPE,creationflags=sp.CREATE_NO_WINDOW)
        p.stdin.write(f'{secrets.randbelow(10000):04d}\n'.encode());p.stdin.close();p.stdin=None
        wait(lambda:a.count()==1 and a.req)
        a.decline()
        stdout,stderr=p.communicate(timeout=12)
        checks={k:k.encode() in stderr for k in ['run --pair manually','same identity','private stdin','new matching request']}
        log('declined',exit=p.returncode,stdoutBytes=len(stdout),guidance=checks,pending=a.count(),certs=len(list((d/'identity').glob('*.cert'))))
        assert p.returncode==1 and all(checks.values()) and not a.count()
    finally:a.close()
    log('complete')

