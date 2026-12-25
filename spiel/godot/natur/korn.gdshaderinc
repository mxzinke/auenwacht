// What stalks and cards of a cornfield have in common: the way it grows, bows and falls.
#include "wiese.gdshaderinc"
// Who walks near the camera, two places to a column.
global uniform mat4 gaenger;
global uniform mat4 gaenger2;
uniform sampler2D wege : repeat_disable,filter_linear;
uniform float reicht=34.;
// Height, ripeness, metres of the reapers' way that are cut, and that are dug over.
instance uniform vec4 stand=vec4(1.,1.,-2.,-4.);

float hochgewachsen(float wurf){
    return stand.x<.004 ? 0. : (.10+.90*stand.x)*(.90+.20*wurf);
}
// Gusts run over the field as broad waves: x how far it bows, y whether it shines or stands dark.
vec2 wogt(vec2 p,float wurf){
    float w=TIME*1.35-dot(p,vec2(.42,.30));
    float lang=textureLod(feld,p*.012-wind*TIME*.012,1.).r*2.-1.;
    float welle=sin(w+lang*2.2);
    return vec2(.55+.60*welle+.16*sin(TIME*3.7+wurf*6.3+p.x),welle*.6+lang*.5);
}
vec2 ausweichen(vec2 p){
    vec2 weg=vec2(0.);
    for (int i=0;i<8;i++) {
        vec4 v=i<4 ? gaenger[i] : gaenger2[i-4];
        vec2 a=p-v.xy;
        vec2 b=p-v.zw;
        float l=length(a);
        float m=length(b);
        weg+=(l<.62 ? a/max(l,.06)*(.62-l) : vec2(0.))+(m<.62 ? b/max(m,.06)*(.62-m) : vec2(0.));
    }
    return weg;
}
// Young corn is green all over, ripe corn turns from the ear downwards.
vec3 kornton(float hoch,float korn){
    float gold=smoothstep(.0,1.,stand.y*1.35-.35*(1.-hoch));
    vec3 jung=mix(vec3(.080,.165,.024),vec3(.180,.270,.055),hoch);
    vec3 reif=mix(vec3(.255,.158,.044),mix(vec3(.500,.335,.112),vec3(.640,.405,.108),korn),hoch);
    return mix(jung,reif,gold);
}
