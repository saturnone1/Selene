# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
from pathlib import Path
import csv,json,shutil
from PIL import Image
out=Path('handoff/ui/151-r14')
before=out/'before';before.mkdir(exist_ok=True)
src=Path('design/captures/after/151-r13')
def hashes(r):
 with open('handoff/ui/151-r'+r+'/manifest.csv',encoding='utf-8-sig') as f:return {x['Path']:x['Hash'] for x in csv.DictReader(f)}
a,b=hashes('13'),hashes('14')
assert a.keys()==b.keys()
print('r13/r14',len(a),[k for k in a if a[k]!=b[k]])
def rows(p):return [json.loads(s) for s in p.read_text(encoding='utf8').splitlines()]
summary=[]
for mode in ['Default','Direct']:
 for file in [src/'clean'/f'{mode}-approval-result.png',src/'long'/f'{mode}-same-draft.png',*(src/'access').glob(mode+'-*.png')]:
    shutil.copyfile(file,before/file.name)
 events=rows(out/'alias'/f'{mode}-pair.jsonl')
 masked=0
 for item in events:
    if item.get('pinVisible'):
        with Image.open(out/'alias'/f"{mode}-{item['step']}.png") as im:
            assert len(im.crop((40,214,136,258)).getcolors())==1
            masked+=1
    if item['step'] in ['escape-verified','cancelled','alias-confirm','restart-confirm-button','restart-return']:print(item)
 assert events[-1]['step']=='complete'
 print(mode,'masked',masked)
 access=rows(out/'access'/f'{mode.lower()}-access.jsonl')
 for lang in ['ko','English','he','ckb','ja','zh_cn']:
    for light in [False,True]:
        tag=lang+('-light' if light else '-dark')
        dialog=next(x for x in access if x['stage']=='dialog' and x['lang']==lang and x['large']==light)
        failure=next(x for x in access if x['stage']=='failed-copy' and x['lang']==lang and x['large']==light)
        check=next(x for x in access if x['stage']=='failed' and x['lang']==('en' if lang=='English' else lang) and x['large']==light)
        assert check['contentFits'] and not check['truncated'] and not check['visible']
        assert dialog['hasDescription'] and dialog['buttonsExposed'] and failure['accessible']
        assert lang=='English' or not dialog['explanation'].startswith('The host')
        diffs=[]
        for state,box in [('confirm',(224,270,736,365)),('failure',(32,200,926,275))]:
            def pixels(m):return Image.open(out/'guidance'/f'{m}-{tag}-{state}.png').convert('RGB').crop(box).tobytes()
            diffs.append(pixels('Default')==pixels('Direct'))
        summary.append([mode,tag,failure['rtl'],dialog['clearance'],check['contentFits'],dialog['hasDescription'],failure['accessible'],*diffs,dialog['explanation'],failure['text'].replace(chr(10),' ')])
 for case in ['hosts','ports']:
    for width in [960,1280]:
        seq=rows(out/'layout'/f'{mode}-{case}-{width}.jsonl')
        assert [e['order'] for e in seq]==['DCBA']*5+['ACBD','DCBA']
        assert all(e['originalBytes'] for e in seq[:5])
        print(mode,case,width,'DCBA ACBD DCBA')
with (out/'language.csv').open('w',encoding='utf-8-sig',newline='') as f:
 w=csv.writer(f);w.writerow(['mode','language-theme','rtl','clearance','fits','description','accessibleFailure','sameDialogRegion','sameFailureRegion','confirmation','failure']);w.writerows(summary)
print('shared pixel region matches',sum(x[7] for x in summary),sum(x[8] for x in summary))
