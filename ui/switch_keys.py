# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Keyboard navigation evidence, private desktops and synthetic profiles."""
from desktop import *
for mode in ('Default','Direct'):
 for lang in ('한국어','he','ckb'):
  with tempfile.TemporaryDirectory() as t:
   folder=Path(t);a='192.0.2.45:47989';b='192.0.2.46:47989'
   doc=dict(version=1,language=lang,activePane='A',panes=[dict(id='A',host=a,app='Desktop')],defaults={},layout={'pane':'A'},presets=[],registeredHosts={a:{'name':'Alpha'},b:{'name':'Beta'}})
   path=folder/'work.json';path.write_text(json.dumps(doc));original=path.read_bytes()
   tag='route-'+lang+'-'
   os.environ['ML_TEST_TRACE_SUFFIX']='-'+tag
   v=Client(folder,mode)
   try:
    v.key(112);v.snap(tag+'help');v.key(27);time.sleep(.2)
    v.key(121);v.snap(tag+'f10');v.key(27);time.sleep(.2)
    v.key(115);v.snap(tag+'home-f4')
    if mode=='Direct':
     v.type('Alph');v.snap(tag+'home-filter')
     for _ in range(4):v.key(8)
    v.key(114);v.key(115);v.snap(tag+'devices-f4')
    if mode=='Direct':
     v.type('Bet');v.snap(tag+'list-filter')
    assert path.read_bytes()==original
    print(mode,lang,'unmodified')
   finally:v.close()
