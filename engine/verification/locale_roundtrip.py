# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""QA-093 compare the actual init, import and persisted files against a synthetic profile."""
import ctypes as c, json, os, sys, tempfile, copy, hashlib
from pathlib import Path
base=Path(__file__).resolve().parents[1]
old='--r04' in sys.argv
folder=base.parent/'builds/151-r04/Moonlight' if old else base/'bin'
dll_dir=os.add_dll_directory(str(folder))
dll=c.CDLL(str(folder/'moon151.dll'))
dll.ml_call.restype=c.c_char_p
def call(op,**kwargs):
    reply=json.loads(dll.ml_call(json.dumps(dict(op=op,**kwargs),ensure_ascii=False).encode()))
    assert reply['ok'],reply
    return reply
print('QA-093',hashlib.sha256((folder/'moon151.dll').read_bytes()).hexdigest())
with tempfile.TemporaryDirectory() as tmp:
    root=Path(tmp)
    for mode in ('default','direct'):
        for lang in ('English','한국어','العربية','system'):
            pane=dict(id='A',name='Automatique',overrides={'video-codec':'Automatique','custom':'Stéréo'})
            source=dict(version=1,language=lang,layout={'pane':'A'},defaults={'video-decoder':'Forcer le décodage logiciel','resolution':'1600x900','video-fit':'future-choice'},panes=[pane],presets=[dict(id='P',name='Stéréo',defaults={'audio-config':'Stéréo'},panes=[pane],layout={'pane':'A'})],unknown={'opaque':['한글',1,True]})
            expected=copy.deepcopy(source)
            expected['defaults']['video-decoder']='software'
            expected['panes'][0]['overrides']['video-codec']='auto'
            expected['presets'][0]['defaults']['audio-config']='stereo'
            expected['presets'][0]['panes'][0]['overrides']['video-codec']='auto'
            src=root/f'{mode}-{lang}.json'
            dest=root/f'{mode}-{lang}-new.json'
            src.write_text(json.dumps(source,ensure_ascii=False),encoding='utf8')
            before=src.read_bytes()
            args=dict(identity=str(root/'identity'),mode=mode)
            opened=call('init',profile=str(src),**args)['doc']
            assert opened==expected
            imported=call('import',path=str(src),dest=str(dest))['doc']
            disk=json.loads(dest.read_bytes())
            assert src.read_bytes()==before and imported==disk
            assert imported==(source if old else expected)
            call('shutdown')
            assert call('init',profile=str(dest),**args)['doc']==expected
            call('shutdown')
            print(mode,lang,'init==import',opened==imported,'import==disk',disk==imported,'reopen==init true, language, names, nonstandard values, unknown fields and source bytes preserved')
print('r04 discrepancy reproduced' if old else 'PASS')

