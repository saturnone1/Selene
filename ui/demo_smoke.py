# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Focused smoke of the frozen demo. Only temporary, offline profiles."""
import os,subprocess,sys
if len(sys.argv)==2:
    jobs=[subprocess.Popen([sys.executable,'-B',__file__,sys.argv[1],mode],creationflags=subprocess.CREATE_NO_WINDOW) for mode in ('Default','Direct')]
    assert [j.wait(120) for j in jobs]==[0,0]
else:
    from desktop import Client,out,json,tempfile,Path,time
    from menu_stage import doc
    from layout_group import test
    mode=sys.argv[2]
    test(mode,'three',960)
    for lang in ('ja','zh_cn'):
        with tempfile.TemporaryDirectory() as tmp:
            folder=Path(tmp)
            os.environ['ML_TEST_TRACE_SUFFIX']='-'+lang
            p=folder/'work.json'
            p.write_text(json.dumps(doc(lang,'dark')))
            initial=p.read_bytes()
            v=Client(folder,mode)
            try:
                v.key(114);v.click(165,208);v.snap(lang+'-details')
                v.key(113);time.sleep(.25);v.snap(lang+'-manage')
                assert p.read_bytes()==initial
            finally:v.close()
            print(mode,lang,'ok',flush=True)
