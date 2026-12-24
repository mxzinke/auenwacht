shader_type spatial;
render_mode cull_disabled, specular_disabled;
#include "mond.gdshaderinc"
global uniform float schnee;
uniform sampler2D windbild : repeat_enable,filter_linear_mipmap;
uniform sampler2D wiese : source_color,repeat_enable,filter_linear_mipmap;
uniform float fels;
varying float steil;
varying float hoch;
void vertex(){
    steil=1.-NORMAL.y;
    hoch=VERTEX.y;
}
void fragment(){
    vec4 m=texture(windbild,UV*.019);
    vec3 gruen=texture(wiese,UV*.131).rgb*vec3(.69,.80,.76);
    vec3 gestein=vec3(.164,.176,.181)*(.48+.65*m.r+.37*m.b);
    float klippe=smoothstep(.04,.31,steil+.27*m.g+.14*fels-.17);
    vec3 c=mix(gruen,gestein,klippe);
    float eis=max(schnee,smoothstep(42.,60.,hoch+8.*m.r));
    EMISSION=c*vec3(.14,.20,.27)*tageslicht;
    ALBEDO=mond(mix(c,vec3(.72,.79,.87),eis*(1.-smoothstep(.19,.62,steil))));
}
