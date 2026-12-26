# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Measure the shipped launchers on fresh noninteractive desktops. Replay only local UI events."""
import sys,os
if sys.argv[1]=='151-r06':os.environ.setdefault('ML_TEST_OUTPUT','151-r07/before')
from desktop import *
from PIL import ImageChops
def test(mode,lang):
 os.environ['ML_TEST_TRACE_SUFFIX']='-rail-'+lang
 with tempfile.TemporaryDirectory() as tmp:
  folder=Path(tmp)
  addr='192.0.2.45:47989'
  doc=dict(version=1,language=lang,activePane='A',panes=[dict(id='A',host=addr,app='Desktop')],layout={'pane':'A'},presets=[],defaults={},registeredHosts={addr:{'name':'Alpha 이름'}})
  p=folder/'work.json';p.write_text(json.dumps(doc));orig=p.read_bytes()
  v=Client(folder,mode)
  try:
   v.key(115)
   for width,height in ((960,640),(1280,840)):
    v.resize(width,height)
    tag=f'{mode}-rail-{lang}-{width}'
    metrics=json.loads((out/f'rail-{lang}-{width}.json').read_text())
    frames=folder/tag;frames.mkdir()
    events=[]
    def frame(name,**props):
     im=v.grab().convert('RGB')
     im.save(frames/f'{len(events):04}.png')
     if not name.startswith('move'):im.save(out/(tag+'-'+name+'.png'))
     events.append(dict(event=name,ms=int(time.monotonic()*1000),**props))
     return im
    def dialog(im):
     x,y=width//2-264,height//2+58
     return sum(1 for r,g,b in im.crop((x,y,x+120,y+65)).getdata() if g>210 and r>140 and b<140)>500
    def drag(x,y,end):
     for msg,flag in [(512,0),(513,1)]:post(v.h,msg,flag,x|(y<<16));time.sleep(.035)
     for i in range(1,7):
      yy=round(y+(end-y)*i/6);post(v.h,512,1,x|(yy<<16));time.sleep(.04)
      frame('move',x=x,y=yy)
     post(v.h,514,0,x|(end<<16));time.sleep(.22)
    baseimg=frame('start')
    x,y,bw,bh=metrics['button']
    for key,xx in zip(['left','center','right'],[x,x+bw//2,x+bw-1]):
     v.click(xx,y+22,.26)
     yes=dialog(frame(key,x=xx,y=y+22))
     events[-1]['open']=yes
     if yes:v.key(27);time.sleep(.16)
    frame('closed')
    for i,(fx,fy,fw,fh) in enumerate(metrics['fields']):
     v.click(fx+1,fy+22,.08);v.type(['first.dat','second.dat','Raw-123'][i])
     sample=frame('field'+str(i),x=fx+1,y=fy+22)
     part=(fx,fy,fx+fw,fy+fh)
     events[-1]['diff']=sum(1 for a in ImageChops.difference(sample.crop(part),baseimg.crop(part)).getdata() if max(a)>35)
    rx,ry,rw,rh=metrics['rail'];cx=rx+22
    initial=frame('typed')
    drag(cx,110,230)
    after=frame('dragged')
    events[-1].update(start=initial.getpixel((cx,92)),end=after.getpixel((cx,92)),open=dialog(after))
    drag(cx,230,84)
    back=frame('restored')
    events[-1].update(rail=back.getpixel((cx,92)),open=dialog(back))
    for fx,fy,fw,fh in metrics['fields']:
     part=(fx,fy,fx+fw,fy+fh)
     events[-1].setdefault('restoredDiff',[]).append(sum(1 for a in ImageChops.difference(initial.crop(part),back.crop(part)).getdata() if max(a)>35))
    (out/(tag+'.json')).write_text(json.dumps(events,indent=1))
    print(tag,[e for e in events if 'open' in e or 'diff' in e],flush=True)
    subprocess.run([str(binpath/'ffmpeg.exe'),'-loglevel','error','-y','-framerate','4','-i',str(frames/'%04d.png'),'-pix_fmt','yuv420p',str(out/(tag+'.mp4'))],check=True)
    if width==960:
     for fx,fy,fw,fh in metrics['fields']:
      v.click(fx+fw+21,fy+22,.07)
   v.resize(960,640)
   v.key(114);v.snap(f'rail-{lang}-devices')
   if lang!='English':
    v.click(70,100);v.snap(f'rail-{lang}-add')
    v.type(addr);v.click(380,400);v.type('בדיקה کوردی 82')
    v.snap(f'rail-{lang}-raw')
    v.key(114)
    v.click(210,210);v.snap(f'rail-{lang}-host')
    v.click(64,160);v.snap(f'rail-{lang}-alias')
   v.key(121);time.sleep(.2);v.snap(f'rail-{lang}-f10')
   v.key(27)
   assert p.read_bytes()==orig
  finally:v.close()
if __name__=='__main__':
 for mode in (sys.argv[2:3] or ['Default','Direct']):
  for lang in (sys.argv[3:4] or ['he','ckb','English']):test(mode,lang)
