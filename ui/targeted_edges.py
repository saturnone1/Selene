# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Maximized 125% contain. Only the private test window receives mouse messages."""
import time,ctypes as c
from ctypes import wintypes as wt
from desktop import m,out
def check(v,scale,state,record,events,mouse):
    v.key(120);time.sleep(.4)
    assert state()['active']=='B' and not state()['rawMouse']
    m.api(m.u,'ShowWindowAsync',m.I,m.H,m.I)(v.h,3);time.sleep(.8)
    a,b,pt=wt.RECT(),wt.RECT(),wt.POINT()
    for name,obj in [('GetClientRect',a),('GetWindowRect',b),('ClientToScreen',pt)]:
        assert m.api(m.u,name,m.I,m.H,c.POINTER(type(obj)))(v.h,c.byref(obj))
    v.offset=pt.x-b.left,pt.y-b.top
    v.width,v.height=a.right,a.bottom
    im=v.grab().convert('RGB');im.save(out/'max-before.png')
    cx,cy=int(a.right*.65),round(scale*(81+((a.bottom/scale-166)/2-44)*.25))
    def lit(x,y):
        red,g,blue=im.getpixel((x,y))
        return max(red,g,blue)>68 and not (g>red+12 and g>blue+12)
    assert lit(cx,cy)
    l=r=cx;t=b=cy
    while lit(l-1,cy):l-=1
    while lit(r+1,cy):r+=1
    cx=l+round(.14*(r-l))
    while lit(cx,t-1):t-=1
    while lit(cx,b+1):b+=1
    record('painted',size=im.size,scale=scale,inclusive=[l,t,r,b])
    assert r-l>220*scale and b-t>130*scale
    points=[(r,cy,1,0),(l,t,-1,-1),(cx,b,0,1),(r,t,1,-1),(l,cy,-1,0),(r,b,1,1),(cx,t,0,-1),(l,b,-1,1)]
    offset=0
    for i,(x,y,dx,dy) in enumerate(points):
        for inside in ([False,True] if i%2==0 else [True,False]):
            pos=(x,y) if inside else (x+dx,y+dy)
            assert lit(*pos)==inside
            time.sleep(.22)
            now=len(events())
            record('drain',residual=events()[offset:now])
            start=time.time_ns()//1000
            mouse(*pos);down=time.time_ns()//1000;mouse(*pos,513,1)
            up=time.time_ns()//1000;mouse(*pos,514,0)
            time.sleep(.35)
            batch=events();offset=len(batch)
            record('click',inside=inside,point=pos,paint=im.getpixel(pos),start=start,down=down,up=up,receiver=batch[now:])
    time.sleep(.45);record('drain',residual=events()[offset:])
    v.key(27)
