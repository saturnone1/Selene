# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Open device details and registration with isolated profiles, no host or pairing operation."""
from desktop import *
def doc(lang,theme):
    addr='127.0.0.1:42401'
    return dict(version=1,language=lang,activePane='A',panes=[dict(id='A',host=addr,app='Desktop')],layout={'pane':'A'},defaults={},presets=[],appearance={'fontSize':18,'theme':theme},registeredHosts={addr:{'name':'Studio'}})
if __name__=='__main__':
    for lang in ['ja','zh_cn']:
        for theme in ['dark','light']:
            with tempfile.TemporaryDirectory() as temp:
                folder=Path(temp)
                tag=lang+'-'+theme
                os.environ['ML_TEST_TRACE_SUFFIX']='-'+tag
                (folder/'work.json').write_text(json.dumps(doc(lang,theme)))
                v=Client(folder,sys.argv[2])
                try:
                    orig=v.path.read_bytes()
                    v.key(114);v.click(165,208)
                    v.snap(tag+'-details')
                    v.key(113);time.sleep(.25);v.snap(tag+'-manage')
                    assert orig==v.path.read_bytes()
                finally:v.close()
