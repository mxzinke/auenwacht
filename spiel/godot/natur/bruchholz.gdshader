shader_type spatial;
render_mode world_vertex_coords,cull_disabled,specular_disabled;
#include "mond.gdshaderinc"
global uniform float schnee;
uniform sampler2D wege : repeat_disable,filter_linear;
uniform sampler2D grund : repeat_disable,filter_linear;
uniform sampler2D strassen : repeat_disable,filter_linear;
uniform sampler2D borke : source_color,repeat_enable,filter_linear_mipmap;
void vertex(){
    vec3 fuss=MODEL_MATRIX[3].xyz;
    vec2 p=fuss.xz/256.+.5;
    vec4 weg=textureLod(wege,p,0.);
    if(weg.b<.36 || weg.r>.08 || weg.g>.1 || textureLod(grund,p,0.).r>.01 || max(textureLod(strassen,p,0.).r,textureLod(strassen,p,0.).g)>.25) VERTEX=fuss;
    UV.y=dot(VERTEX.xz,normalize(MODEL_MATRIX[0].xz))*.48;
}
void fragment(){
    SPECULAR=0.;
    vec3 rinde=COLOR.rgb*(.54+texture(borke,UV).r*1.5);
    float oben=(mat3(INV_VIEW_MATRIX)*NORMAL).y;
    ALBEDO=mond(mix(rinde,vec3(.63,.69,.79),smoothstep(.31,.87,oben)*schnee));
    ROUGHNESS=1.;
}
