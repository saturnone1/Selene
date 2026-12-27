#version 440
// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
// One stream picture from engine/src/hdr.rs `pack_yuv10` (10-bit limited-range BT.2020 PQ) to
// extended sRGB, the encoding of the rest of the scene: 1.0 is SDR white, highlights go above it.
// `display` is the monitor's peak in nits, or 0 on an SDR monitor: then it is the same tone map as
// `tone_map` in hdr.rs. Rebuild with ui/assets/hdr/build.py.
layout(location=0) in vec2 qt_TexCoord0;
layout(location=0) out vec4 fragColor;
layout(std140,binding=0) uniform buf{mat4 qt_Matrix;float qt_Opacity;float white;float content;float display;};
layout(binding=1) uniform sampler2D source;

vec3 texel(ivec2 p,ivec2 last){
    uvec4 b=uvec4(texelFetch(source,clamp(p,ivec2(0),last),0)*255.0+0.5);
    uint w=b.r|b.g<<8|b.b<<16|b.a<<24;
    return vec3(w&1023u,(w>>10)&1023u,(w>>20)&1023u);
}
// The words cannot be filtered by the sampler, so blend after unpacking.
vec3 picture(vec2 uv){
    ivec2 size=textureSize(source,0);
    vec2 p=uv*vec2(size)-0.5,f=fract(p);
    ivec2 i=ivec2(floor(p)),last=size-1;
    return mix(mix(texel(i,last),texel(i+ivec2(1,0),last),f.x),
               mix(texel(i+ivec2(0,1),last),texel(i+ivec2(1,1),last),f.x),f.y);
}
vec3 toNits(vec3 e){
    vec3 p=pow(clamp(e,0.0,1.0),vec3(1.0/78.84375));
    return 10000.0*pow(max(p-0.8359375,0.0)/(18.8515625-18.6875*p),vec3(1.0/0.1593017578125));
}
float toPq(float nits){
    float y=pow(clamp(nits/10000.0,0.0,1.0),0.1593017578125);
    return pow((0.8359375+18.8515625*y)/(1.0+18.6875*y),78.84375);
}
// ITU-R BT.2390 roll-off of the brightest channel, only when the content outshines the display.
vec3 fit(vec3 nits){
    if(content<=display)return nits;
    float m=max(nits.r,max(nits.g,nits.b));
    if(m<=0.0)return nits;
    float top=toPq(content),limit=toPq(display)/top,e=min(toPq(m)/top,1.0),knee=max(1.5*limit-0.5,0.0);
    if(e>knee){
        float t=(e-knee)/(1.0-knee),t2=t*t,t3=t2*t;
        e=(2.0*t3-3.0*t2+1.0)*knee+(t3-2.0*t2+t)*(1.0-knee)+(3.0*t2-2.0*t3)*limit;
    }
    return nits*(toNits(vec3(e*top)).r/m);
}
// Extended Reinhard curve on the brightest channel, SDR white at 203 nits.
vec3 toneMap(vec3 l){
    float w=max(content,203.0)/203.0,m=max(l.r,max(l.g,l.b));
    return l*(1.0+m/(w*w))/(1.0+m);
}
vec3 encode(vec3 l){
    vec3 a=abs(l);
    return sign(l)*mix(1.055*pow(a,vec3(1.0/2.4))-0.055,a*12.92,vec3(lessThanEqual(a,vec3(0.0031308))));
}
void main(){
    vec3 c=picture(qt_TexCoord0);
    float y=(c.x-64.0)/876.0,cb=(c.y-512.0)/896.0,cr=(c.z-512.0)/896.0;
    float r=y+1.4746*cr,b=y+1.8814*cb,g=(y-0.2627*r-0.0593*b)/0.6780;
    bool sdr=display<=0.0;
    vec3 l=toNits(vec3(r,g,b));
    l=sdr?toneMap(l/203.0):fit(l)/white;
    // BT.2020 to BT.709 primaries; colours outside BT.709 stay as negative values.
    l=mat3(1.660491,-0.124550,-0.018151,-0.587641,1.132900,-0.100579,-0.072850,-0.008349,1.118730)*l;
    if(sdr)l=clamp(l,0.0,1.0);
    fragColor=vec4(encode(l),1.0)*qt_Opacity;
}
