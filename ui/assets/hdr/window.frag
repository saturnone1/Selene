#version 440
// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
// The finished scene in extended sRGB to scRGB for an HDR window: linear, 1.0 is 80 nits.
// Rebuild with ui/assets/hdr/build.py.
layout(location=0) in vec2 qt_TexCoord0;
layout(location=0) out vec4 fragColor;
layout(std140,binding=0) uniform buf{mat4 qt_Matrix;float qt_Opacity;float white;};
layout(binding=1) uniform sampler2D source;

void main(){
    vec4 c=texture(source,qt_TexCoord0);
    vec3 v=c.a>0.0?c.rgb/c.a:vec3(0.0),a=abs(v);
    vec3 l=sign(v)*mix(pow((a+0.055)/1.055,vec3(2.4)),a/12.92,vec3(lessThanEqual(a,vec3(0.04045))));
    fragColor=vec4(l*(white/80.0)*c.a,c.a)*qt_Opacity;
}
