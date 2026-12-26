# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
from desktop import *
uid='00112233-4455-6677-8899-aabbccddeeff'
def invalid(folder,mode,path,*extra):
    cmd=[os.environ['COMSPEC'],'/d','/c',binpath/(mode+'.cmd'),'--profile',path,'--identity-dir',folder/'empty',*extra]
    h=m.launch(cmd,folder)
    assert api(k,'WaitForSingleObject',D,H,D)(h,12000)==0
    rc=D()
    assert api(k,'GetExitCodeProcess',I,H,c.POINTER(D))(h,c.byref(rc))
    assert rc.value!=0
    return rc.value
for mode in ['Default','Direct']:
    with (out/(mode+'-import.txt')).open('w') as report:
        for companion in [False,True]:
            with tempfile.TemporaryDirectory() as t:
                folder=Path(t)
                src=folder/'source with space.json'
                doc=dict(version=1,defaults={},panes=[dict(id='A',host=uid if companion else '192.0.2.3:47989',app='Desktop')],layout={'pane':'A'},presets=[],activePane='A',language='한국어')
                src.write_text(json.dumps(doc))
                ini=folder/'Qt offline.ini'
                ini.write_text(f'[hosts]\nsize=1\n1\\uuid={uid}\n1\\hostname=Desk\n1\\localaddress=192.0.2.3\n')
                orig=(src.read_bytes(),ini.read_bytes())
                params=['--import',src]+(['--qt-hosts',ini] if companion else [])
                v=Client(folder,mode,*params)
                try:
                    v.snap('import-ini' if companion else 'import')
                    assert v.doc()['panes'][0]['host']=='192.0.2.3:47989'
                    if companion:
                        assert v.doc()['panes'][0]['legacyHostId']==uid
                        assert v.doc()['migrationReport']['requiresPairing']==['A']
                    v.key(121)
                    v.snap('F10')
                    if mode=='Direct':
                        v.type('F11')
                        v.snap('commands-filter')
                        v.key(13)
                        time.sleep(.5)
                        assert json.loads(v.trace.read_text().splitlines()[-1])['fullscreen']
                        v.key(122)
                        v.key(114)
                        v.key(115)
                        v.type('Desk')
                        v.snap('F4-search')
                finally:v.close()
                before=v.path.read_bytes()
                duplicate=invalid(folder,mode,v.path,*params)
                without=invalid(folder,mode,folder/'invalid.json','--qt-hosts',ini)
                assert v.path.read_bytes()==before and not (folder/'invalid.json').exists()
                assert orig==(src.read_bytes(),ini.read_bytes())
                print(build,mode,'companion',companion,'host resolved, source and destination preserved, reject exits',duplicate,without,file=report)

