# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
"""Execute the actual shipped coordinate functions with sub-pixel Qt scene origins."""
import sys,json
from pathlib import Path
from PySide6.QtCore import QCoreApplication
from PySide6.QtQml import QJSEngine
app=QCoreApplication([])
js=QJSEngine()
source=Path(sys.argv[1]).read_text(encoding='utf8').split('\n',1)[1]
result=js.evaluate(source+"""
let count=0
for(let dpi of [1,1.25,1.5,2])for(let zoom of [1,1.25,1.75,2.25])
for(let stretch of [false,true])for(let size of [[444,193],[604,293],[391.5,403],[1281,719],[309.25,91.75]])
for(let frame of [[640,360],[1280,720],[1024,768],[1920,1080],[683,971]])
for(let dx of [0,0.25,0.5,0.75]){
    let d=zoom*dpi,x=(489+dx)*d,y=(81.5-dx)*d,r=bounds(x,y,size[0]*d,size[1]*d,frame[0],frame[1],stretch)
    for(let i of [-1,0,1,r.w-2,r.w-1,r.w])for(let j of [-1,0,1,r.h-2,r.h-1,r.h]){
        let a=x+((r.l+i-x)/d)*d,b=y+((r.t+j-y)/d)*d,p=pixel(r,a,b)
        let inside=i>=0&&j>=0&&i<r.w&&j<r.h
        if(Boolean(p)!==inside || (p && (p.x!==Math.round(32767*i/(r.w-1))||p.y!==Math.round(32767*j/(r.h-1))))) throw Error(JSON.stringify([r,a,b,p]))
        count++
    }
}
count
""")
assert not result.isError(),result.toString()
print('local pixel assertions',result.toInt(),sys.argv[1])

edge=js.evaluate(source+"""
function same(a,b){return JSON.stringify(a)===JSON.stringify(b)}
let bad=[]
// A fractional slot must still be covered to its last physical pixel in cover and auto.
for(let fit of ['cover','auto']){
    let r=bounds(0.4,0.4,959.2,539.2,1920,1080,fit)
    if(r.w<r.vw||r.h<r.vh||!pixel(r,r.vl+r.vw-1,r.vt+10)||!pixel(r,r.vl+10,r.vt+r.vh-1))bad.push(['gap',fit,r])
}
// Zero, negative and non-finite slots produce an empty rectangle for every fit.
for(let fit of ['auto','contain','cover','stretch',true,false])
    for(let a of [[0,0,0,500],[0,0,500,-10],[0,0,500,0],[0,0,NaN,10],[0,0,10,Infinity],[NaN,0,10,10]]){
        let r=bounds(a[0],a[1],a[2],a[3],1920,1080,fit)
        if(r.w!==0||r.h!==0||r.vw!==0||r.vh!==0||pixel(r,r.l,r.t))bad.push(['empty',fit,a,r])
    }
// Exactly 20 % crop picks cover, like the engine's integer test; just beyond it keeps the picture.
let edgeAuto=bounds(0,0,1600,1125,1920,1080,'auto')
if(edgeAuto.h!==1125||edgeAuto.w!==2000)bad.push(['auto-edge',edgeAuto])
let beyond=bounds(0,0,1600,1126,1920,1080,'auto')
if(beyond.w!==1600)bad.push(['auto-beyond',beyond])
// Unknown fit text means auto, as in stream_settings.rs.
if(!same(bounds(0,0,1200,675,1920,1080,'bogus'),bounds(0,0,1200,675,1920,1080,'auto'))||!same(bounds(0,0,1202,482,1920,1080,'bogus'),bounds(0,0,1202,482,1920,1080,'auto')))bad.push(['unknown-fit'])
// Contain never exceeds the slot; cover never falls short of it.
for(let sw=1;sw<40;sw++)for(let sh=1;sh<40;sh++)for(let f of [[16,9],[4,3],[1,1],[9,16]]){
    let c=bounds(0.3,0.7,sw-0.3,sh-0.7,f[0],f[1],'contain'),v=bounds(0.3,0.7,sw-0.3,sh-0.7,f[0],f[1],'cover')
    if(c.w>c.vw||c.h>c.vh||v.w<v.vw||v.h<v.vh)bad.push(['slot',sw,sh,f,c,v])
}
JSON.stringify(bad.slice(0,3))
""")
assert not edge.isError(),edge.toString()
assert edge.toString()=='[]','VideoBounds regressions: '+edge.toString()
print('edge cases ok')
