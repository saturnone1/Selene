# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
from desktop import *
for mode in ('Default','Direct'):
 with tempfile.TemporaryDirectory() as t:
  folder=Path(t)
  os.environ['ML_TEST_TRACE_SUFFIX']='-empty'
  path=folder/'work.json'
  doc=dict(version=1,language='한국어',activePane='A',panes=[dict(id='A')],defaults={},layout={'pane':'A'},presets=[],registeredHosts={})
  path.write_text(json.dumps(doc));original=path.read_bytes()
  v=Client(folder,mode)
  try:
   v.snap('empty-home')
   v.key(115)
   if mode=='Direct':v.type('Alph')
   v.snap('empty-f4')
   if mode=='Direct':
    v.key(121);v.type('관리');v.snap('menu-command');v.key(13);time.sleep(.4)
    v.snap('menu-open')
   assert path.read_bytes()==original
  finally:v.close()
