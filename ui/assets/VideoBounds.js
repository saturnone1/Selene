.pragma library

// One physical, half-open pixel rectangle for the scene graph and input.
// `fit`: "stretch" | "contain" | "cover" | "auto" (a boolean true means stretch, false contain;
// any other value is "auto", like the engine). "cover" fills the area and crops the overflow;
// "auto" does that only when it crops at most a fifth of the picture. The returned l/t/w/h is
// the whole frame; vl/vt/vw/vh is the part inside the area that is visible and accepts input.
// All decisions use the integer physical slot, so the frame always covers every slot pixel.
function bounds(x,y,w,h,fw,fh,fit) {
    if(fit===true)fit="stretch"
    else if(fit===false)fit="contain"
    else if(fit!=="stretch"&&fit!=="contain"&&fit!=="cover")fit="auto"
    if(!Number.isFinite(x)||!Number.isFinite(y)||!Number.isFinite(w)||!Number.isFinite(h))return {l:0,t:0,w:0,h:0,vl:0,vt:0,vw:0,vh:0}
    let l=Math.round(x), t=Math.round(y)
    let sw=Math.max(0,Math.round(x+w)-l), sh=Math.max(0,Math.round(y+h)-t)
    if(sw<=0||sh<=0)return {l:l,t:t,w:0,h:0,vl:l,vt:t,vw:0,vh:0}
    let vw=sw, vh=sh
    if(fit!=="stretch" && fw>0 && fh>0){
        // Compare the slot with the frame by cross-multiplying, so a boundary like exactly 4:5 is exact.
        let a=sw*fh, b=sh*fw
        let fill=fit==="cover"||(fit==="auto"&&Math.min(a,b)*5>=Math.max(a,b)*4)
        let factor=fill?Math.max(sw/fw,sh/fh):Math.min(sw/fw,sh/fh)
        vw=Math.max(1,Math.round(factor*fw))
        vh=Math.max(1,Math.round(factor*fh))
        if(fill){vw=Math.max(sw,vw);vh=Math.max(sh,vh)}
        else{vw=Math.min(sw,vw);vh=Math.min(sh,vh)}
    }
    return {l:l+Math.floor((sw-vw)/2),t:t+Math.floor((sh-vh)/2),w:vw,h:vh,vl:l,vt:t,vw:sw,vh:sh}
}
function pixel(rect,x,y) {
    let px=Math.round(x)-rect.l, py=Math.round(y)-rect.t
    let vx=Math.round(x)-(rect.vl===undefined?rect.l:rect.vl), vy=Math.round(y)-(rect.vt===undefined?rect.t:rect.vt)
    if(px<0 || py<0 || px>=rect.w || py>=rect.h || vx<0 || vy<0 || vx>=(rect.vw===undefined?rect.w:rect.vw) || vy>=(rect.vh===undefined?rect.h:rect.vh))return null
    return {x:Math.round(32767*px/Math.max(1,rect.w-1)),y:Math.round(32767*py/Math.max(1,rect.h-1))}
}

