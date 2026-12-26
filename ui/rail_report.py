# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
import hashlib,csv,json
from pathlib import Path
from PIL import Image,ImageChops
base=Path(__file__).resolve().parents[1]
out=base/'handoff/ui/151-r07'
def manifest(folder):
 return {e['Path']:e['Hash'] for e in csv.DictReader((folder/'manifest.csv').open(encoding='utf-8-sig'))}
current=manifest(out)
previous=manifest(out.parent/'151-r06')
changed=[p for p in current if previous.get(p)!=current[p]]
assert current.keys()==previous.keys()
for file,checksum in current.items():
 with (base/'builds/151-r07/Moonlight'/file).open('rb') as f:assert hashlib.file_digest(f,'sha256').hexdigest().upper()==checksum
(out/'postcheck.json').write_text(json.dumps(dict(files=len(current),changed=changed,hashesMatch=True),indent=1))
with (out/'rail-comparison.csv').open('w',encoding='utf-8-sig',newline='') as f:
 w=csv.writer(f)
 w.writerow(['build','launcher','language','width','help_rect','QT_grab_first','QT_grab_last','QT_grab_width','native_x_y100','native_help_open','fields_pressed_xy','field_pixel_changes','rail_rect','drag_from_to','rail_thumb_first_y_before_after_restored','drag_opened_help','field_diff_after_return_bboxes','events','video'])
 for d in [out/'before',out]:
  for mode in ['Default','Direct']:
   for lang in ['he','ckb','English']:
    for size in [960,1280]:
     key=f'rail-{lang}-{size}';stem=mode+'-'+key
     data=json.loads((d/(key+'.json')).read_text())
     ev=json.loads((d/(stem+'.json')).read_text())
     points=data['pressed'];buttons=ev[1:4];fields=ev[5:8]
     res=[a['open'] for a in buttons]
     a,b=ev[-8],ev[-1]
     assert a['event']=='dragged' and not a['open'] and not b['open']
     rx,ry,rw,rh=data['rail']
     def top(phase):
      im=Image.open(d/(stem+'-'+phase+'.png')).convert('RGB')
      return next(y for y in range(ry,ry+rh) if im.getpixel((rx+rw//2,y))==(130,139,145))
     thumb=list(map(top,['typed','dragged','restored']))
     assert thumb[0]==thumb[2] and thumb[1]>thumb[0],(stem,thumb)
     assert all(t['diff']>400 for t in fields)
     assert res==([False,False,True] if d!=out and lang!='English' else [True]*3)
     if d==out:assert len(points)>=44 and len(points)==data['button'][2]
     im1,im2=[Image.open(d/(stem+'-'+kind+'.png')).convert('RGB') for kind in ['typed','restored']]
     boxes=[]
     for x,y,width,height in data['fields']:
      area=x,y,x+width,y+height
      box=ImageChops.difference(im1.crop(area),im2.crop(area)).point(lambda c:255 if c>35 else 0).getbbox()
      boxes.append(box)
      assert not box or box[2]-box[0]<=2,box
     assert (d/(stem+'.mp4')).stat().st_size>5000
     w.writerow(['151-r07' if d==out else '151-r06',mode,lang,size,data['button'],points[0],points[-1],len(points),[t['x'] for t in buttons],res,[(t['x'],t['y']) for t in fields],[t['diff'] for t in fields],data['rail'],(data['rail'][0]+22,110,230),thumb,False,boxes,(d/(stem+'.json')).relative_to(out),(d/(stem+'.mp4')).relative_to(out)])
