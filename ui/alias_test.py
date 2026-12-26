# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Check bidirectional text round-trip using public F2, Save and restart on a private desktop."""
from desktop import *
for mode in ['Default','Direct']:
 for lang in ['he','ckb']:
  os.environ['ML_TEST_TRACE_SUFFIX']='-alias-'+lang
  with tempfile.TemporaryDirectory() as tmp:
   path=Path(tmp);address='192.0.2.45:47989';alias='בדיקה کوردی 82 - 원문'
   doc=dict(version=1,language=lang,activePane='A',panes=[dict(id='A',host=address,app='Desktop')],layout={'pane':'A'},presets=[],defaults={},registeredHosts={address:{'name':'Alpha 이름'}})
   (path/'work.json').write_text(json.dumps(doc))
   for phase in ['save','restart']:
    v=Client(path,mode)
    try:
     v.key(113)
     if phase=='save':
      v.click(420,151);v.click(290,151);v.type(alias)
      v.snap('alias-'+lang+'-edit')
      v.click(310,285)
     else:v.snap('alias-'+lang+'-restart')
     disk=v.doc()
     actual=disk['registeredHosts'][address]['name']
     print(mode,lang,phase,repr(actual),disk['panes'][0].get('host'),flush=True)
     assert alias==actual and disk['panes'][0]['host']==address
    finally:v.close()
