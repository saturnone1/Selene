# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Exercise the candidate's actual SDR-only admission gate with no host traffic."""
from discover import call
from pathlib import Path
import tempfile
with tempfile.TemporaryDirectory() as root:
    for mode in ('default','direct'):
        doc=call('init',profile=str(Path(root)/'test.json'),identity=str(Path(root)/'identity'),mode=mode)['doc']
        doc['panes'][0]['host']='127.0.0.1:42101'
        for value in (True,"true"):
            doc['defaults']['hdr']=value
            call('apply',doc=doc)
            try:call('connect',id='A')
            except AssertionError as error:
                assert 'HDR unavailable on SDR output' in str(error),error
                print(mode,repr(value),error)
            else:raise AssertionError('HDR session accepted')
            assert not call('state')['sessions']
        call('shutdown')
print('QA-078 both modes rejected HDR before launch, PASS')

