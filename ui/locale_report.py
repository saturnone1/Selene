# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
import sys,json,csv,re
from pathlib import Path
base=Path(__file__).resolve().parents[1]
build=sys.argv[1]
dist=base/'builds'/build/'Moonlight'
out=base/'handoff/ui'/build
qml=(dist/'Main.qml').read_text('utf8')
langs=json.loads(re.search(r'property var localeCodes: (.*)',qml)[1])
tables=json.loads((dist/'assets/legacy_locales.json').read_text('utf8'))
en=json.loads((dist/'assets/en.json').read_text('utf8'))
source=set(re.findall(r'tx\("([^"]+)"\)',qml))
assert len(langs)==32 and not (source-set(en)),source-set(en)
with (out/'locales.csv').open('w',encoding='utf-8-sig',newline='') as f:
    w=csv.writer(f)
    w.writerow(['language option','locale','direction','literal keys','native or mapped keys','fallback keys','launcher screenshot suffix'])
    for label,code in langs.items():
        if code=='auto':
            w.writerow([label,code,'Windows UI',len(source),'system','system','locale-system-settings.png'])
            continue
        mapped=len(source) if code in ('ko','en') else sum(en[k] in tables[code] for k in source)
        suffix={'ko':'ko','en':'en','he':'he','ckb':'ckb','zh_tw':'zh-TW'}.get(code)
        w.writerow([label,code,'RTL' if code in ('he','ckb') else 'LTR',len(source),mapped,len(source)-mapped,f'locale-{suffix}-settings.png' if suffix else ''])

