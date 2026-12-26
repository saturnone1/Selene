# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""UI toggle checks in an isolated test copy with no ffmpeg executable."""
from desktop import *
for mode in ['Default','Direct']:
    with tempfile.TemporaryDirectory() as t:
        folder=Path(t)
        doc=dict(version=1,language='ko',activePane='A',panes=[dict(id='A')],layout={'pane':'A'},defaults={},presets=[],registeredHosts={'127.0.0.1:42401':{}},configurationWarnings=False,connectionWarnings=False,detectBlockedConnections=False,absoluteMouseMode=False)
        (folder/'work.json').write_text(json.dumps(doc))
        v=Client(folder,mode)
        try:
            def check(tag):
                time.sleep(.45);v.snap(tag)
                s=json.loads(v.trace.read_text().splitlines()[-1])
                with (out/(mode+'-settings.jsonl')).open('a') as log:
                    print(json.dumps(dict(tag=tag,values={k:v.doc().get(k,True) for k in keys},probe=s['probeStatus'],warning=s['probeWarning'])),file=log)
            keys=['configurationWarnings','connectionWarnings','detectBlockedConnections','absoluteMouseMode']
            v.click(660,36)
            check('disabled')
            for i,k in enumerate(keys):
                if i:v.click(912,102)
                v.click(810,102)
                v.type(k);time.sleep(.2)
                v.click(600,188);check(k+'-select')
                v.click(480,335);check(k+'-on')
                assert v.doc().get(k,True) is True
                v.click(600,188);v.click(480,384);check(k+'-off')
                assert v.doc().get(k,True) is False
        finally:v.close()

