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
