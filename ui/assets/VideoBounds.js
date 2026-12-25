.pragma library

// One physical, half-open pixel rectangle for the scene graph and input.
function bounds(x,y,w,h,fw,fh,stretch) {
    let factor = stretch || fw<=0 || fh<=0 ? 0 : Math.min(w/fw,h/fh)
    let l=Math.round(x), t=Math.round(y)
    let sw=Math.max(0,Math.round(x+w)-l), sh=Math.max(0,Math.round(y+h)-t)
    let vw=factor?Math.min(sw,Math.round(factor*fw)):sw
    let vh=factor?Math.min(sh,Math.round(factor*fh)):sh
    return {l:l+Math.floor((sw-vw)/2),t:t+Math.floor((sh-vh)/2),w:vw,h:vh}
}
function pixel(rect,x,y) {
    let px=Math.round(x)-rect.l, py=Math.round(y)-rect.t
    if(px<0 || py<0 || px>=rect.w || py>=rect.h)return null
    return {x:Math.round(32767*px/Math.max(1,rect.w-1)),y:Math.round(32767*py/Math.max(1,rect.h-1))}
}

