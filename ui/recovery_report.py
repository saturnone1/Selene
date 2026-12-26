# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Build an audit trail from completed r09 public-launcher runs only."""
import json,csv,hashlib,sys,subprocess
from pathlib import Path
from datetime import datetime,timezone
root=Path(__file__).resolve().parents[1]
art=root/'handoff/ui';out=art/'151-r09'
def sha(p):
 with p.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest().upper()
def iso(ms):return datetime.fromtimestamp(ms/1000,timezone.utc).isoformat(timespec='microseconds')
def read(p):return [json.loads(line) for line in p.read_text('utf8').splitlines()]
def manifest(folder):return {x['Path']:x['Hash'] for x in csv.DictReader((folder/'manifest.csv').open(encoding='utf-8-sig'))}
def table(name,headers,rows):
 with (out/name).open('w',encoding='utf-8-sig',newline='') as f:
  w=csv.writer(f);w.writerow(headers.split());w.writerows(rows)
hashes=manifest(out);old=manifest(art/'151-r08')
assert hashes.keys()==old.keys()
if '--quick' not in sys.argv:
 for k,v in hashes.items():assert sha(root/'builds/151-r09/Moonlight'/k)==v,k
 (out/'postcheck.json').write_text(json.dumps(dict(files=len(hashes),manifest=sha(out/'manifest.csv'),delta={k:v for k,v in hashes.items() if old[k]!=v},baselineManifest=sha(art/'151-r08/manifest.csv')),indent=1))
modes=['Default','Direct']
expected={'shipped':'1E050DAFF1384DFF5BCE5C84FB132D8C27C07116CA546CA873514BD674F62CBA','status':'11F4803A8A85A077E5E66A5DA9BB4AD57D83141ADEB434C95004C0E96148FC09','denied':'3BE1077568D3553D6B55CF406F14D79F7227F476D759C511D86552D6BEBCD1C9','auth401':'33D224A13E8C89B91388E206272C0DEA35BFC8B718BA410FE40FA66E9B84AC26'}
results=[line.split() for line in (out/'run.log').read_text().splitlines()]
runs=[];bindings=[];timings=[];points=[];seen=set();summary=[];movies=[]
for suite,mode,code in results:
 folder=out/suite
 def f(tag):return folder/(mode+'-'+tag)
 fix=json.loads(f('fixture.json').read_text())
 peer=fix['peer'];host=fix['pid']
 assert fix['hostHash']==expected[peer] and fix['control']==42401
 assert fix['cwd'] not in seen;seen.add(fix['cwd'])
 events=read(f('bindings.jsonl'))
 assert events[0]['event']=='preflight' and not events[0]['bound']
 assert events[-1]['event']=='postflight' and not events[-1]['bound']
 starts={x['pid']:x for x in events if x['event']=='started'}
 stops={x['pid']:x['exit'] for x in events if x['event']=='stopped'}
 assert starts.keys()==stops.keys() and all(stops.values())
 for e in events:
  if e['event']!='bound':continue
  links={x['ProcessId']:x['ParentProcessId'] for x in e['links']}
  ports={p:(addr,pid) for addr,p,pid in e['udp']}
  assert set(ports)=={42720,42721,42724,42725}
  for rtp in [42720,42724]:
   addr,pid=ports[rtp]
   assert ports[rtp]==ports[rtp+1]
   helper=links[pid]
   assert links[helper]==host
   bindings.append([suite,mode,e['stage'],42401,host,starts[host]['path'],starts[host]['created'],stops[host],helper,starts[helper]['path'],starts[helper]['created'],stops[helper],pid,starts[pid]['path'],starts[pid]['created'],e['observationStart'],e['observationEnd'],stops[pid],addr,rtp,rtp+1,fix['cwd'],fix['senderLog'],f('bindings.jsonl').relative_to(out)])
   assert starts[pid]['created']<=e['observationStart']<e['observationEnd']<=stops[pid]
 if code!='0':continue
 trace=read(f('trace.jsonl'));render=[x.split() for x in f('trace.jsonl.render').read_text().splitlines()]
 stats=read(f('frames.jsonl'))
 for q in stats:
  gen=q['generation']
  ready=next(t['at'] for t in trace if any(g==gen and on and not end for _,g,on,end in t['sessions']))
  decoded=q['trace_epoch_us']+next(us for us,stage in q['timeline_us_stage'] if stage==2)
  paint=next(int(t[0]) for t in render if any(col.startswith(f'0/{gen}/') and int(col.split('/')[-1])>0 for col in t[1:]))
  assert q['decoded']>=6
  timings.append([suite,mode,gen,iso(ready),iso(decoded/1000),iso(paint),round(decoded/1000-ready,3),q['decoded']])
 denied=peer in ('auth401','denied')
 assert sorted(q['generation'] for q in stats)==([1] if denied else [1,2])
 cold=read(f('cold.jsonl'))
 assert len(cold)==3 and not any(x['live'] or x['pidExists'] for x in cold) and len({x['sha'] for x in cold})==1
 states=read(f('app-state.jsonl'));first=states[0]
 assert [x['step'] for x in states]==['before','same','assign-prompt','assign-cancel','confirm','cancel','button-cancel','before-approval','failed','failed-recheck','verified','retry-pending']+(['denied','denied-verified','denied-dismissed'] if denied else ['success'])
 for x in states:
  assert x['currentAlive'] and x['sessions'][0][2:] == [True,False]
  if x['step']=='success':
   assert not x['originalAlive'] and x['pid'].endswith('Second') and x['assignment']['app']=='2' and x['sessions'][0][1]==2
  else:
   assert all(x[k]==first[k] for k in ['profileSHA256','sessions','assignment','pid']) and x['originalAlive'] and x['pid'].endswith('Desktop')
  if not x['step'].startswith('failed'):assert x['hostCurrent']==(0 if peer=='shipped' else int(x['assignment']['app']))
  points.append([suite,mode,iso(x['at']/1000),x['step'],x['hostCurrent'],x['assignment']['app'],x['sessions'][0][1],x['pid'],x['originalAlive'],x['currentAlive'],x['profileSHA256']])
 marker=f('denials.txt').read_text()
 if denied:
  assert marker.startswith('TEST_AUTH_CANCEL_'+('DENIED' if peer=='denied' else '401')) and f'host_pid={host} current=1' in marker
 else:assert not marker
 movie=f('switch.mp4')
 assert movie.stat().st_size>10000
 samples=[[int(v) for v in line.split(',')] for line in f('recorder.csv').read_text().splitlines()]
 if '--quick' not in sys.argv:
  cmd=[str(root/'builds/151-r09/Moonlight/ffmpeg.exe'),'-hide_banner','-v','error','-xerror','-progress','pipe:1','-nostats','-i',str(movie),'-map','0:v:0','-f','null','-']
  log=subprocess.check_output(cmd,creationflags=subprocess.CREATE_NO_WINDOW,timeout=30).decode()
  decoded=int([line for line in log.splitlines() if line.startswith('frame=')][-1].split('=')[1])
  assert decoded==len(samples)
  movies.append([suite,mode,decoded,sum(p[-1] for p in samples),iso(samples[0][1]),iso(samples[-1][2]),sha(movie)])
 assert not any('bind failed' in line for line in f('sender.txt').read_text().splitlines())
 runs.append((peer,mode))
 summary.append([suite,mode,first['pid'],states[-1]['pid'],states[-1]['sessions'][0][1],states[-1]['assignment']['app'],marker or '—',f('switch.mp4').relative_to(out)])
if movies:table('recordings.csv','run launcher frames black firstCaptureUTC lastCaptureUTC SHA256',movies)
table('bindings.csv','run launcher phase control hostPid hostPath hostStartUTC hostExitUTC wrapperPid wrapperPath wrapperStartUTC wrapperExitUTC ffmpegPid ffmpegPath ffmpegStartUTC observedFromUTC observedToUTC ffmpegExitUTC bindAddress RTP RTCP workdir temporarySenderLog evidence',bindings)
table('timing.csv','run launcher generation firstReadyObservationUTC firstDecodeUTC firstQtSwapWithFramesUTC decodeMinusReadyMs frames',timings)
table('checkpoints.csv','run launcher timeUTC step hostReported assignedApp generation process originalAlive currentAlive profileSHA256',points)
table('summary.csv','run launcher firstPID finalPID finalGeneration finalApp serverMarker recording',summary)
print(len(bindings),'port observations',len(timings),'generations',len(points),'checkpoints',runs)
doc=['# 151-r09 UI 캡처 바인드 기록','',f"매니페스트 SHA-256 {sha(out/'manifest.csv')}. [공통 할당](../capture-ports.md) · [프로세스별 모든 시각과 경로](151-r09/bindings.csv) · [입력 준비와 디코딩](151-r09/timing.csv).",'','제어 주소는 127.0.0.1:42401이다. 캡처 프로세스의 실제 로컬 UDP 바인드는 아래와 같다. 주소 0.0.0.0은 Windows가 보고한 로컬 바인드이고 시험 대상은 루프백이다. 각 실행은 별도 임시 디렉터리를 사용했다. 원본 관측 JSONL, 호스트 실행 경로와 해시, 시험 캡처의 포트·PID 로그는 같은 하위 폴더의 *-bindings.jsonl, *-fixture.json 및 *-sender.txt에 있다. 프로필과 인증 자료가 있는 임시 폴더는 실행 직후 폐기했다. 시각은 UTC이며 OS 프로세스 생성·종료 시간과 바인드 표본 시각을 구분했다. 표는 1회 이상 실제로 관측한 포트만 포함한다. 실행 전후 UDP 점유는 빈 목록으로 확인했다.','', '|실행|단계|호스트 → 캡처 도우미 → host-ffmpeg PID|주소 및 RTP/RTCP|시작 UTC|점유 UTC|종료 UTC|','|---|---|---|---|---|---|---|']
for row in bindings:
 suite,mode,phase,_,host,_,_,_,helper,_,_,_,pid,_,start,at,_,end,addr,rtp,rtcp,*_=row
 doc.append(f'|[{suite}/{mode}](151-r09/{suite}/{mode}-bindings.jsonl)|{phase}|{host} → {helper} → {pid}|{addr} {rtp}/{rtcp}|{start}|{at}|{end}|')
doc+=['','캡처 미사용 시험은 언어·기기 검색·빈 프로필·접근성·9면 편집이다. r08 및 이전 임시 실행에서 시각과 PID가 함께 수집되지 않은 항목은 확인 대기다. 임시 검증 [stage09-bindings](stage09-bindings/Default-bindings.jsonl)는 고정 후보 집계에서 제외했다. 공유 로그의 과거 바인드 오류를 특정 연결 실패의 증거로 사용하지 않았다.']
(art/'capture-bindings.md').write_text('\n'.join(doc)+'\n','utf8')
if '--quick' not in sys.argv:assert set(runs)=={(p,m) for p in expected for m in modes}
