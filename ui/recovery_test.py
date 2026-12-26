# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
from desktop import Client,Path,tempfile,build,out,time
import json
for mode in ['Default','Direct']:
    with tempfile.TemporaryDirectory() as temp:
        folder=Path(temp)
        malformed=folder/'work.json'
        malformed.write_text('{"broken":')
        before=malformed.read_bytes()
        view=Client(folder,mode)
        try:
            view.snap("malformed")
            view.click(548,434,.5)
            view.snap("recovery-form")
            view.type('192.0.2.31')
            view.key(13)
            time.sleep(.65)
            view.snap('recovered')
            assert malformed.read_bytes()==before
            files=list(folder.glob('recovery-*/workspace.json'))
            assert len(files)==1
            assert '192.0.2.31:47989' in json.loads(files[0].read_text())['registeredHosts']
            print(mode,'new workspace saved, malformed source unchanged')
        finally:view.close()
