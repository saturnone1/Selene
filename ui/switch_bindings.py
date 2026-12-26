# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Only record our own loopback sender chain. Keep OS process handles until teardown."""
import json,os,subprocess,time
from datetime import datetime,timezone
from pathlib import Path
import win32api,win32process,win32event
PORTS={42720,42721,42724,42725}
def now():return datetime.now(timezone.utc).isoformat()
def table():
 data=subprocess.check_output([os.path.join(os.environ['SystemRoot'],'System32','netstat.exe'),'-ano','-p','UDP'],creationflags=subprocess.CREATE_NO_WINDOW)
 for row in data.splitlines():
  fields=row.split()
  if not fields or fields[0]!=b'UDP':continue
  host,port=fields[1].decode('ascii').rsplit(':',1)
  if int(port) in PORTS:yield host,int(port),int(fields[-1])
class CaptureLog:
 def __init__(self,out,mode,build):
  self.out=out;self.mode=mode;self.build=build;self.handles={};self.file=out/(mode+'-bindings.jsonl')
  self.write('preflight',bound=list(table()))
  assert not list(table()),'UI-only RTP ports busy before launch'
 def write(self,event,**fields):
  with self.file.open('a',encoding='utf8') as f:print(json.dumps(dict(build=self.build,run=self.out.name,mode=self.mode,event=event,utc=now(),**fields)),file=f)
 def hold(self,pid):
  if pid not in self.handles:
   h=win32api.OpenProcess(0x100410,False,pid)
   path=Path(win32process.GetModuleFileNameEx(h,0))
   created=win32process.GetProcessTimes(h)['CreationTime'].astimezone(timezone.utc).isoformat()
   self.handles[pid]=(h,path)
   self.write('started',pid=pid,path=str(path),created=created)
  return self.handles[pid][1]
 def sample(self,label,sessions):
  fixture=json.loads((self.out/(self.mode+'-fixture.json')).read_text())
  host=fixture['pid'];self.hold(host)
  start=now();observed=list(table());end=now()
  assert {port for _,port,_ in observed}==PORTS,observed
  senders={pid for _,_,pid in observed}
  assert len(senders)==2
  for pid in senders:assert self.hold(pid).samefile('E:/MoonParity1e36/host-ffmpeg.exe')
  query=' OR '.join('ProcessId='+str(pid) for pid in sorted(senders))
  script="""$ErrorActionPreference='Stop'
  $stream=Get-CimInstance Win32_Process -Filter '%s'
  $parent=foreach($s in $stream){Get-CimInstance Win32_Process -Filter ("ProcessId="+$s.ParentProcessId)}
  @($stream;$parent)|Select-Object ProcessId,ParentProcessId|ConvertTo-Json -Compress"""%query
  links=json.loads(subprocess.check_output(['powershell.exe','-NoProfile','-Command',script],creationflags=subprocess.CREATE_NO_WINDOW,timeout=12))
  parents={e['ProcessId']:e['ParentProcessId'] for e in links}
  for pid in senders:
   helper=parents[pid]
   assert self.hold(helper).name=='r09-capture.exe' and parents[helper]==host,parents
  self.write('bound',control=42401,host=host,stage=label,sessions=sessions,observationStart=start,observationEnd=end,links=links,udp=observed)
 def close(self):
  for pid,(handle,exe) in self.handles.items():
   code=win32event.WaitForSingleObject(handle,5000)
   stamp=win32process.GetProcessTimes(handle)['ExitTime'].astimezone(timezone.utc).isoformat() if code==0 else None
   self.write('stopped',pid=pid,path=str(exe),exit=stamp)
   handle.Close()
  self.write('postflight',bound=list(table()))
