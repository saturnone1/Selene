# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Collate live QML observations without interpreting WM_* coordinates on button messages."""
import csv,sys,json,hashlib
from collections import Counter
from pathlib import Path
from PIL import Image
root=Path(__file__).resolve().parents[1]
dest=root/'handoff/ui'/sys.argv[1]
def rows(path):return list(map(json.loads,path.read_text(encoding='utf8').splitlines()))
def write(file,data):
    if not data:return
    with (dest/file).open('w',encoding='utf-8-sig',newline='') as f:
        writer=csv.DictWriter(f,fieldnames=list(data[0]))
        writer.writeheader();writer.writerows(data)
def contrast(img):
    colors=Counter(img.crop((146,221,258,245)).get_flattened_data())
    def linear(n):
        n/=255
        return n/12.92 if n<=.04045 else ((n+.055)/1.055)**2.4
    def lum(rgb):return sum(a*linear(b) for a,b in zip((.2126,.7152,.0722),rgb))+.05
    (bg,bgPixels),(fg,fgPixels)=colors.most_common(2)
    return dict(bg='#%02x%02x%02x'%bg,fg='#%02x%02x%02x'%fg,ratio=round(max(lum(bg),lum(fg))/min(lum(bg),lum(fg)),3),foregroundPixels=fgPixels,backgroundPixels=bgPixels)
colors=[]
for version in ('before','focus'):
    for theme in ('light','dark'):
        path=version+'/ui-'+theme+'-pressed.png'
        img=Image.open(dest/path).convert('RGB')
        colors.append(dict(path=path,**contrast(img)))
        assert any(r['pressed'] for r in json.loads((dest/version/('tree-'+theme+'-pressed.json')).read_text('utf8')))
        if version=='focus':assert colors[-1]['ratio']>=4.5
write('colors.csv',colors)
shots=[];events=[];bind=[];issues=[];runs=[]
for log in sorted(dest.glob('*/*-receiver.jsonl')):
    run=log.parent.name
    mode=log.name.split('-')[0]
    prefix=mode+'-'
    def file(tail):return log.parent/(prefix+tail)
    if not file('bindings.jsonl').exists():continue
    chain=rows(file('bindings.jsonl'))
    if chain[-1]['event']!='postflight':continue
    info=json.loads(file('fixture.json').read_text())
    assert not chain[0]['bound'] and not chain[-1]['bound']
    start={x['pid']:x for x in chain if x['event']=='started'}
    stop={x['pid']:x['exit'] for x in chain if x['event']=='stopped'}
    for obs in chain:
        if obs['event']!='bound':continue
        parents={v['ProcessId']:v['ParentProcessId'] for v in obs['links']}
        for addr,port,pid in obs['udp']:
            helper=parents[pid]
            assert parents[helper]==info['pid'] and stop[pid]
            bind.append(dict(run=run,mode=mode,session=obs['sessions'],stage=obs['stage'],control=obs['control'],host=info['pid'],helper=helper,pid=pid,exe=start[pid]['path'],address=addr,port=port,started=start[pid]['created'],sampleStart=obs['observationStart'],sampleEnd=obs['observationEnd'],exit=stop[pid],log=run+'/'+prefix+'bindings.jsonl'))
    records=rows(file('edges.jsonl'))
    actual=rows(log)
    ndown=sum(x[1]==513 for x in actual)
    nup=sum(x[1]==514 for x in actual)
    grouped=[]
    for r in records:
        tag=r['label']
        slot,generation=r['state']['sessions'][0][:2]
        if 'bounds' in r:
            image=run+'/'+prefix+tag.split('-')[0]+'.png'
            img=Image.open(dest/image).convert('RGB')
            left,top,right,bottom=r['bounds']
            shots.append(dict(run=run,mode=mode,image=image,scale=r['scale'],fit=r['fit'],size=r['size'],bounds=r['bounds'],inside=0,outside=0,outsideDown=0,outsideUp=0,dragUp=0,errors=0))
            continue
        recv=r['events']
        grouped+=recv
        button=[x[1] for x in recv if x[1]!=512]
        move=next((x[2:] for x in reversed(recv) if x[1]==512),None)
        ok=r['ok']
        p=r.get('p')
        if tag.endswith('-inside'):
            shots[-1]['inside']+=1
            expected=[round(639*(p[0]-left)/(right-left)),round(359*(p[1]-top)/(bottom-top))]
            ok=ok and move is not None and max(abs(x-y) for x,y in zip(move,expected))<=1
        elif tag.endswith('-outside'):
            shots[-1]['outside']+=1
            shots[-1]['outsideDown']+=button.count(513)
            shots[-1]['outsideUp']+=button.count(514)
        elif tag.endswith('-drag'):shots[-1]['dragUp']+=button.count(514)
        if not ok:
            shots[-1]['errors']+=1
            issues.append((run,mode,tag,p,button,move))
        if tag=='fresh':img=Image.open(file('activeC.png') if slot=='C' else file('1280.png')).convert('RGB')
        events.append(dict(run=run,mode=mode,host=info['pid'],slot=slot,generation=generation,action=tag,point=p,rgb=img.getpixel(tuple(p)) if p else None,end=r.get('end'),remote=move,events=len(recv),down=button.count(513),up=button.count(514),ok=ok,atUs=r['at'],raw=run+'/'+prefix+'edges.jsonl'))
    groupedButtons=[x for x in grouped if x[1]!=512]
    receiverButtons=[x for x in actual if x[1]!=512]
    if groupedButtons!=receiverButtons or ndown!=nup or ndown!=30:issues.append((run,mode,'receiver count',ndown,nup))
    runs.append(dict(run=run,mode=mode,host=info['pid'],sha256=info['hostHash'],down=ndown,up=nup,receiver=str(log.relative_to(dest))))
write('points.csv',events);write('scenes.csv',shots);write('bindings.csv',bind);write('receivers.csv',runs)
print('completed',len(runs),'screens',len(shots),'points',len(events),'issues',len(issues))
for i in issues:print(i)

