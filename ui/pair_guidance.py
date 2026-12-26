# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Failure copy via controlled local endpoint without a listening server. No approval or PIN entry."""
from desktop import *
import socket
languages=['ko','English','he','ckb','ja','zh_cn']
def run(mode,lang,theme,port):
    tag=f'{lang}-{theme}'
    os.environ['ML_TEST_TRACE_SUFFIX']='-'+tag
    with tempfile.TemporaryDirectory() as t,socket.socket() as probe:
        probe.setsockopt(socket.SOL_SOCKET,socket.SO_EXCLUSIVEADDRUSE,1)
        probe.bind(('127.0.0.1',port))
        addr=f'127.0.0.1:{port}'
        doc=dict(version=1,language=lang,activePane='A',panes=[dict(id='A',host=addr,app='Desktop')],layout={'pane':'A'},presets=[],defaults={},registeredHosts={addr:{}},pairReviewHosts=[addr],appearance=dict(theme=theme,fontSize=18 if theme=='light' else 16))
        folder=Path(t)
        (folder/'work.json').write_text(json.dumps(doc))
        v=Client(folder,mode)
        try:
            v.key(116);time.sleep(.27);v.snap(tag+'-confirm')
            v.key(9);v.key(13)
            time.sleep(3.6)
            im=v.grab().convert('RGB')
            assert im.size==(960,640)
            # This isolated endpoint has no server. Discard frames with PIN-colored ink.
            for x in (40,824):
                block=im.crop((x,208,x+96,267))
                assert not any(g>200 and b<130 and g>r+20 or (r,g,b)==(49,95,9) for r,g,b in block.get_flattened_data())
            im.save(out/f'{mode}-{tag}-failure.png')
            assert v.doc()['pairReviewHosts']==[addr]
            print(mode,tag,'review retained',flush=True)
        finally:v.close()
if __name__=='__main__':
    if len(sys.argv)>2:run(sys.argv[2],sys.argv[3],sys.argv[4],int(sys.argv[5]))
    else:
        for lang in languages:
            for theme in ('light','dark'):
                jobs=[subprocess.Popen([sys.executable,'-B',__file__,build,mode,lang,theme,str(port)],creationflags=subprocess.CREATE_NO_WINDOW) for mode,port in [('Default',42401),('Direct',42461)]]
                assert [p.wait(70) for p in jobs]==[0]*2
