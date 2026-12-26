# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Verify the immutable candidate and summarize app replacement checkpoints."""
from pathlib import Path
import csv,hashlib,json
base=Path(__file__).resolve().parents[1]
out=base/'handoff/ui/151-r08'
def digest(p):
 with p.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest().upper()
def manifest(p):
 return {x['Path']:x['Hash'] for x in csv.DictReader((p/'manifest.csv').open(encoding='utf-8-sig'))}
new=manifest(out);old=manifest(out.parent/'151-r07')
assert new.keys()==old.keys()
for k,v in new.items():assert digest(base/'builds/151-r08/Moonlight'/k)==v,k
delta=[k for k in new if old[k]!=new[k]]
fixtures={x['relative']:x['sha256'] for x in csv.DictReader((base/'qa/runs/phase2d/fixtures.csv').open(encoding='utf-8-sig'))}
hosts={'peer':Path('E:/MoonParity1e36/sunshine-host.exe'),'status':base/'engine/target/status-fixture/host-rust/target/debug/sunshine-host.exe'}
for k,p in hosts.items():assert digest(p)==fixtures[k+'\\sunshine-host.exe']
(out/'postcheck.json').write_text(json.dumps(dict(manifest=digest(out/'manifest.csv'),verified=len(new),changed=delta,hosts={k:digest(p) for k,p in hosts.items()}),indent=1))
def rows(path):
 return [json.loads(t) for t in path.read_text().splitlines()]
with (out/'checkpoints.csv').open('w',encoding='utf-8-sig',newline='') as f:
 w=csv.writer(f);w.writerow(['suite','mode','step','host_current','assignment','generation','ready','pid','original_alive','profile_SHA256'])
 for suite in ['151-r07-switch-original','same-path','shipped-repeat','status-repeat']:
  folder=out.parent/suite if suite.startswith('151') else out/suite
  for mode in ['Default','Direct']:
   if suite=='status-repeat' and mode=='Direct':folder=out/'status-recheck'
   records=rows(folder/(mode+'-app-state.jsonl'))
   first=records[0]
   print(suite,mode,first['pid'],records[-1]['pid'])
   for record in records:
    session=record['sessions'][0]
    w.writerow([folder.name,mode,record['step'],record['hostCurrent'],record['assignment'],session[1],session[2],record['pid'],record['originalAlive'],record['profileSHA256']])
    if suite.startswith('151'):
     assert record['hostCurrent']==0
     if record['step']=='confirm':assert not record['originalAlive'] and record['assignment']['app']=='2'
     continue
    if record['step']!='failed':
     assert record['hostCurrent']==((2 if record['step']=='success' else 1) if suite.startswith('status') else 0)
    assert record['currentAlive'] and session[2] and not session[3]
    if record['step']=='success':
     assert record['assignment']['app']=='2' and not record['originalAlive']
     assert session[1]!=first['sessions'][0][1] and record['pid'].endswith('Second')
    else:
     assert all(record[k]==first[k] for k in ('profileSHA256','sessions','pid','assignment','originalAlive'))
     assert record['originalAlive'] and record['pid'].endswith('Desktop')
   if suite.endswith('-repeat'):
    assert [r['step'] for r in records]==['before','same','assign-prompt','assign-cancel','confirm','cancel','failed','success']
    cold=rows(folder/(mode+'-cold.jsonl'))
    assert len(cold)==3 and len({r['sha'] for r in cold})==1 and all(not c['live'] and not c['pidExists'] for c in cold)
for mode in ['Default','Direct']:
 r=rows(out/'race'/(mode+'-race.jsonl'))
 assert len(r)==6
 for a,b,c in (r[:3],r[3:]):
  assert b['pid']==c['pid'] and a['sha']==b['sha']==c['sha'] and b['sessions']==c['sessions']
  assert b['viewAddress']!=a['viewAddress'] or b['sessions'][0]['generation']!=a['sessions'][0]['generation']
