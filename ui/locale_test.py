# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Launch simultaneous isolated profiles on independent private desktops."""
import sys,subprocess,os
langs=['English','한국어','he','system','ckb','zh-TW']
if len(sys.argv)==2:
    for mode in ['Default','Direct']:
        for pair in [langs[:2],langs[2:4],langs[4:]]:
            jobs=[subprocess.Popen([sys.executable,'-B',__file__,sys.argv[1],mode,lang],creationflags=subprocess.CREATE_NO_WINDOW) for lang in pair]
            assert [p.wait(timeout=40) for p in jobs]==[0,0]
else:
    from desktop import Client,tempfile,Path,json,time,out
    mode,lang=sys.argv[2:]
    token={'English':'en','한국어':'ko'}.get(lang,lang)
    os.environ['ML_TEST_TRACE_SUFFIX']='-locale-'+token
    with tempfile.TemporaryDirectory() as t:
        tmp=Path(t)
        addr='192.0.2.45:47989'
        doc=dict(version=1,language=lang,activePane='A',panes=[dict(id='A',host=addr,app='Desktop')],layout={'pane':'A'},presets=[],defaults={},registeredHosts={addr:{'name':'Alpha 이름'}})
        p=tmp/'work.json'
        p.write_text(json.dumps(doc))
        orig=p.read_bytes()
        v=Client(tmp,mode)
        try:
            v.snap('locale-'+token)
            if mode=='Direct' and sys.argv[1] != '151-r05':
                v.click(346 if lang in ('he','ckb') else 680 if lang=='English' else 640 if lang=='zh-TW' else 668,35)
            else:v.key(121)
            v.snap('locale-'+token+'-settings')
            assert p.read_bytes()==orig
            print(mode,lang,'unchanged')
        finally:v.close()
