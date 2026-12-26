# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Private-desktop public-launcher probe. Derive the four edges from live pixels."""
import time,os,json
from desktop import out,post,m

def run(v,folder,state,until,bindings):
    scale=float(os.environ['QT_SCALE_FACTOR'])
    mode=v.mode
    target='B'
    pointer=folder/'A/pointer.jsonl'
    def events():
        return [json.loads(s) for s in pointer.read_text().splitlines()] if pointer.exists() else []
    def record(label,**kw):
        row=dict(label=label,at=time.time_ns()//1000,state=state(),**kw)
        with (out/(mode+'-edges.jsonl')).open('a') as f:print(json.dumps(row),file=f)
    def mouse(p,msg,flag):
        x,y=p
        assert post(v.h,msg,flag,x|(y<<16))
        time.sleep(.021)
    def press(p):
        mouse(p,512,0);mouse(p,513,1)
    def release(p):
        mouse(p,514,0)
    def sample(label,x,y,end,expect):
        assert state()['active']==target,state()
        n=len(events());start=time.time_ns()//1000
        press((x,y))
        if end!=(x,y):mouse(end,512,1)
        release(end)
        time.sleep(.075)
        deadline=time.monotonic()+.7
        while expect and not any(r[1]==514 for r in events()[n:]) and time.monotonic()<deadline:
            time.sleep(.015)
        e=events()[n:]
        actual=[r[1] for r in e if r[1]!=512]
        ok=actual==expect
        record(label,p=[x,y],end=end,expected=expect,events=e,ok=ok,start=start)
        if not ok:print('FAIL',label,x,y,end,e)
    def scene(w,h,tag=None):
        tag=tag or str(w)
        im=v.grab().convert('RGB');im.save(out/(mode+'-'+tag+'.png'))
        cx=round(scale*(w*.65));cy=round(scale*(81+((h-166)/2-44)*.25))
        def lit(x,y):
            a,b,c=im.getpixel((x,y))
            return max(a,b,c)>68 and not (b>a+12 and b>c+12)
        assert lit(cx,cy),(cx,cy,state())
        l=r=cx;t=b=cy
        while lit(l-1,cy):l-=1
        while lit(r+1,cy):r+=1
        cx=l+round(.14*(r-l))
        while lit(cx,t-1):t-=1
        while lit(cx,b+1):b+=1
        print(tag,l,t,r,b,state())
        assert r-l>220*scale and b-t>130*scale
        record(tag+'-bounds',bounds=[l,t,r,b],size=im.size,scale=scale,fit=os.environ['ML_GEOMETRY'])
        for x,dx in [(l,-1),(cx,0),(r,1)]:
            for y,dy in [(t,-1),(cy,0),(b,1)]:
                if not(dx or dy):continue
                assert lit(x,y),(x,y,im.getpixel((x,y)))
                sample(tag+'-inside',x,y,(x,y),[513,514])
                assert not lit(x+dx,y+dy),(x,y,dx,dy)
                sample(tag+'-outside',x+dx,y+dy,(x+dx,y+dy),[])
        sample(tag+'-drag',cx,cy,(r+12,cy),[513,514])
        sample(tag+'-inward',r+1,cy,(cx,cy),[])
        return cx,cy
    v.resize(round(960*scale),round(640*scale))
    v.click(round(391*scale),round(36*scale))
    v.click(round(655*scale),round(180*scale))
    v.key(119);until(1)
    time.sleep(.8)
    bindings.sample('original',state()['sessions'])
    v.key(120);time.sleep(.35)
    scene(960,640)
    v.resize(round(1280*scale),round(840*scale))
    p=scene(1280,840)
    import ctypes as c
    from ctypes import wintypes as wt
    show=m.api(m.u,"ShowWindowAsync",m.I,m.H,m.I)
    show(v.h,3);time.sleep(.5)
    a,b,pt=wt.RECT(),wt.RECT(),wt.POINT()
    for func,buffer in [('GetClientRect',a),('GetWindowRect',b),('ClientToScreen',pt)]:
        assert m.api(m.u,func,m.I,m.H,c.POINTER(type(buffer)))(v.h,c.byref(buffer))
    v.offset=pt.x-b.left,pt.y-b.top
    v.width,v.height=a.right,a.bottom
    scene(max(a.right/scale,960),max(a.bottom/scale,640),'max')
    show(v.h,9);time.sleep(.4)
    v.resize(round(1280*scale),round(840*scale))
    n=len(events());press(p);time.sleep(.18)
    show=m.api(m.u,"ShowWindowAsync",m.I,m.H,m.I)
    show(v.h,6);time.sleep(.5)
    e=events()[n:]
    record('focus-loss',events=e,ok=not state()['active'] and not state()['focused'] and [z[1] for z in e if z[1]!=512]==[513,514])
    show(v.h,9);time.sleep(.45)
    release(p);time.sleep(.2)
    record('restore',events=events()[n+len(e):],ok=not state()['active'] and not events()[n+len(e):])
    v.key(120);time.sleep(.25)
    assert state()['active']=='B',state()
    gen=state()['sessions'][0][1]
    n=len(events());press(p);time.sleep(.2);v.key(27);time.sleep(.35)
    e=events()[n:]
    record('release-before-disconnect',events=e,ok=[z[1] for z in e if z[1]!=512]==[513,514] and not state()['active'])
    v.key(118);until(0);time.sleep(.55)
    if os.getenv('ML_NEW_PANE'):
        # Keep the physical up pending. Navigate to C using only keyboard input.
        assert scale==1
        target='C'
        for step in range(30):
            v.key(9)
            shot=v.grab().convert('RGB')
            if all(shot.getpixel((x,427))==(255,255,255) for x in (120,185,244)):
                shot.save(out/(mode+'-tabC.png'))
                v.key(13)
                break
        assert state()['selected']==target,state()
        p=(270,550)
    v.key(119);until(1);time.sleep(2.6);v.key(120);time.sleep(.25)
    assert state()['active']==target and state()['sessions'][0][1]!=gen,state()
    if target=='C':v.snap('activeC')
    bindings.sample('replacement',state()['sessions'])
    n=len(events());release(p);time.sleep(.3)
    record('stale-up',events=events()[n:],ok=not events()[n:])
    sample('fresh',*p,p,[513,514])
    v.key(27)
    (out/(mode+'-receiver.jsonl')).write_bytes(pointer.read_bytes())
    print([row['label'] for row in map(json.loads,(out/(mode+'-edges.jsonl')).read_text().splitlines()) if not row.get('ok',True)])




