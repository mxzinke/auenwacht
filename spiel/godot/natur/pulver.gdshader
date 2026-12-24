shader_type spatial;
render_mode cull_disabled, specular_disabled, diffuse_lambert;
#include "mond.gdshaderinc"
global uniform float schnee;
uniform sampler2D windbild : repeat_enable,filter_linear_mipmap;
void vertex(){
    VERTEX.y+=UV.x*schnee-.37*(1.-schnee);
    UV=VERTEX.xz;
}
void fragment(){
    SPECULAR=0.;
    vec3 k=texture(windbild,UV*.147).rgb;
    ALBEDO=mond(vec3(.62,.68,.78)*(.81+.24*k.g+.12*k.b));
    ROUGHNESS=1.;
}
