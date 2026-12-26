# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
from desktop import Client,Path,tempfile,json,base,build,out,time,subprocess,os
fixture=base/'engine/target/release/examples/advertise_loopback.exe'
with subprocess.Popen([fixture],stdin=subprocess.PIPE,stdout=subprocess.PIPE,creationflags=subprocess.CREATE_NO_WINDOW) as pub:
    try:
        assert pub.stdout.readline().strip()==b'Ready'
        for mode in ['Default','Direct']:
            with tempfile.TemporaryDirectory() as tmp:
                folder=Path(tmp)
                host='192.0.2.33:47989'
                doc=dict(version=1,defaults={},panes=[dict(id='A')],layout={'pane':'A'},presets=[],activePane='A',
                    discoverLoopbackOnly=True,discoveryTimeoutMs=2500,registeredHosts={host:{'name':'Alpha'},'192.0.2.34:47989':{'name':'Beta'}},
                    cachedApplications={host:[[1,'Desktop'],[2,'Delta App']]})
                path=folder/'work.json'
                path.write_text(json.dumps(doc))
                v=Client(folder,mode)
                try:
                    v.key(115)
                    v.snap('F4')
                    v.click(490,34)
                    v.click(503,102)
                    v.type('Delta')
                    v.snap('search-title')
                    v.key(27)
                    v.click(770,102,4)
                    v.snap('loopback')
                    v.click(584,38)
                    v.click(168,99)
                    v.snap('main-two')
                    assert len(v.doc()['layout']['children'][1]['children'])==2
                finally:v.close()
                doc['language']='English'
                path.write_text(json.dumps(doc))
                v=Client(folder,mode)
                try:
                    v.snap('english')
                    if mode=='Direct' and build>='151-r06':v.click(680,36)
                    else:v.key(121)
                    v.snap('english-settings')
                    assert v.doc()==doc
                finally:v.close()
    finally:pub.communicate(b'quit\n',timeout=5)
