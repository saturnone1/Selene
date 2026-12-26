# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Exercise management edits via the packaged UI on a private desktop."""
from workspace_test import *
for mode in ('Default','Direct'):
    with tempfile.TemporaryDirectory() as t:
        folder=Path(t)
        addr='192.0.2.33:47989'
        doc=dict(version=1,defaults={},panes=[dict(id='A',host=addr,app='Desktop')],layout={'pane':'A'},presets=[],activePane='A',hostKey='F24',registeredHosts={addr:{'name':'Alpha'}},language='한국어')
        path=folder/'work.json'
        path.write_text(json.dumps(doc))
        old=path.read_bytes()
        v=Client(folder,mode)
        try:
            chord(v,135,'M')
            for kind,menu,full in [('reserved','Ctrl+V','Ctrl+J'),('duplicate','Ctrl+Y','Ctrl+Y'),('configured','Ctrl+Y','Alt+J')]:
                v.click(253,100)
                v.type(menu)
                v.click(326,325)
                v.type(full)
                v.key(13)
                v.snap('keys-'+kind)
                if kind!='configured':
                    assert old==path.read_bytes()
                    v.key(27)
                else:
                    assert (v.doc()['menuShortcut'],v.doc()['fullscreenShortcut'])==(menu,full)
        finally:
            v.key(27)
            v.close()
        v=Client(folder,mode)
        try:
            v.key(112)
            v.snap('keys-reopened')
            v.key(27)
            assert v.doc()['menuShortcut']=='Ctrl+Y' and v.doc()['fullscreenShortcut']=='Alt+J'
            print(mode,'reserved and duplicate rejected, configured bindings survive restart')
        finally:v.close()

