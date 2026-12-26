shader_type spatial;
render_mode cull_back, specular_disabled, diffuse_lambert;
#include "mond.gdshaderinc"
global uniform float schnee;
uniform sampler2D windbild : repeat_enable,filter_linear_mipmap;
varying float hoch;
#include "res://natur/luftlicht.gdshaderinc"
void vertex(){
    hoch=UV.x;
    VERTEX.y+=UV.x*schnee-.37*(1.-schnee);
    UV=VERTEX.xz;
}
void fragment(){
    SPECULAR=0.;
    vec3 k=texture(windbild,UV*.147).rgb;
    float korn=texture(windbild,UV*.83).g;
    // It runs out in tongues, without a hem.
    float da=smoothstep(-.03,.075,hoch+(korn-.5)*.13);
    if (da<.02) discard;
    ALPHA=da;
    ALBEDO=mond(schneeton()*(.80+.20*k.g+.10*k.b));
    ROUGHNESS=1.;
    IRRADIANCE=himmelslicht(mat3(INV_VIEW_MATRIX)*NORMAL);
}
