shader_type spatial;
render_mode world_vertex_coords,cull_disabled,specular_disabled;
#include "mond.gdshaderinc"
uniform sampler2D wege : repeat_disable,filter_linear;
uniform sampler2D grund : repeat_disable,filter_linear;
uniform sampler2D erze : repeat_disable,filter_linear;
uniform sampler2D wiese : source_color,repeat_enable,filter_linear_mipmap;
uniform sampler2D windbild : repeat_enable,filter_linear_mipmap;
global uniform vec2 wind;
global uniform float schnee;
global uniform float nass;
global uniform float jahresgang;

void vertex(){
    vec3 fuss=MODEL_MATRIX[3].xyz;
    vec2 p=fuss.xz/256.+.5;
    vec4 weg=textureLod(wege,p,0.);
    float hof=textureLod(grund,p,0.).r;
    vec2 ader=textureLod(erze,p,0.).ga;
    float wurf=fract(dot(fuss.xz,vec2(.736,.367)));
    if (hof>.22 || weg.r>.21+wurf*.23 || weg.g>.18 || max(ader.x,ader.y)>wurf*.82 || schnee>.86){
        VERTEX=fuss;
    } else {
        float a=TIME*1.72+dot(fuss.xz,vec2(1.17,.82));
        float saum=.67*smoothstep(.04,.3,weg.b)+.74*smoothstep(.025,.19,hof);
        VERTEX.y+=max(0.,VERTEX.y-fuss.y)*saum-schnee*.39;
        VERTEX.xz+=wind*(sin(a)+.21*sin(a*3.1))*.049*UV.x*UV.x;
        float wolke=smoothstep(.34,.65,textureLod(windbild,fuss.xz*.0041-wind*TIME*.0024,2.).g);
        vec3 kraut=textureLod(wiese,fuss.xz*.148,2.).rgb;
        kraut*=mix(vec3(.55,.78,.71),vec3(.96,1.08,.75),UV.x);
        kraut*=mix(vec3(.94,1.,1.),vec3(1.29,.87,1.08),smoothstep(.46,.79,jahresgang));
        COLOR.rgb*=kraut*(.86+.25*wurf)*(1.-.52*weg.b)*(1.-.23*wolke)*(1.-.32*nass);
    }
}
void fragment(){
    NORMAL=mat3(VIEW_MATRIX)*vec3(0.,1.,0.);
    ALBEDO=mond(COLOR.rgb);
    ROUGHNESS=1.;
}
