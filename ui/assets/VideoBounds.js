.pragma library

// One physical, half-open pixel rectangle for the scene graph and input.
// `fit`: "stretch" | "contain" | "cover" | "auto" (a boolean true means stretch).
// "cover" fills the area and crops the overflow; "auto" does that only when it crops
// at most a fifth of the picture. The returned l/t/w/h is the whole frame; vl/vt/vw/vh
// is the part inside the area that is visible and accepts input.
function bounds(x,y,w,h,fw,fh,fit) {
    if(fit===true)fit="stretch"
    let l=Math.round(x), t=Math.round(y)
    let sw=Math.max(0,Math.round(x+w)-l), sh=Math.max(0,Math.round(y+h)-t)
    let factor=0
    if(fit!=="stretch" && fw>0 && fh>0){
        let inside=Math.min(w/fw,h/fh), outside=Math.max(w/fw,h/fh)
        factor=(fit==="cover"||(fit==="auto"&&outside>0&&inside/outside>=0.8))?outside:inside
    }
    let vw=factor?Math.max(1,Math.round(factor*fw)):sw
    let vh=factor?Math.max(1,Math.round(factor*fh)):sh
    if(factor&&factor===Math.min(w/fw,h/fh)){vw=Math.min(sw,vw);vh=Math.min(sh,vh)}
    return {l:l+Math.floor((sw-vw)/2),t:t+Math.floor((sh-vh)/2),w:vw,h:vh,vl:l,vt:t,vw:sw,vh:sh}
}
function pixel(rect,x,y) {
    let px=Math.round(x)-rect.l, py=Math.round(y)-rect.t
    let vx=Math.round(x)-(rect.vl===undefined?rect.l:rect.vl), vy=Math.round(y)-(rect.vt===undefined?rect.t:rect.vt)
    if(px<0 || py<0 || px>=rect.w || py>=rect.h || vx<0 || vy<0 || vx>=(rect.vw===undefined?rect.w:rect.vw) || vy>=(rect.vh===undefined?rect.h:rect.vh))return null
    return {x:Math.round(32767*px/Math.max(1,rect.w-1)),y:Math.round(32767*py/Math.max(1,rect.h-1))}
}

