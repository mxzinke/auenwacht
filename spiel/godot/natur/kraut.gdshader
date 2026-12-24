shader_type spatial;
render_mode world_vertex_coords,cull_disabled,specular_disabled;
#include "mond.gdshaderinc"
uniform sampler2D wege : repeat_disable,filter_linear;
uniform sampler2D grund : repeat_disable,filter_linear;
uniform sampler2D blatt : source_color,filter_linear_mipmap;
global uniform vec2 wind;
global uniform float schnee;
global uniform float nass;
global uniform float jahresgang;
uniform sampler2D erze : repeat_disable, filter_linear;
void vertex(){
    vec3 fuss=MODEL_MATRIX[3].xyz;
    vec2 p=fuss.xz/256.+.5;
    vec4 weg=textureLod(wege,p,0.);
    vec4 hof=textureLod(grund,p,0.);
    bool kohl=UV.y>.75 && UV.x>.5 && UV.x<.75;
    bool aehre=UV.x>.75 && UV.y<.75;
    bool feld=kohl || aehre;
    if (aehre) { COLOR.rgb*=vec3(.91,.56,.27); }
    float h=max(0.,VERTEX.y-fuss.y);
    if (UV.y>.5 && UV.y<.75 && UV.x<.5) {
        VERTEX.y+=h*(.67*smoothstep(.04,.3,weg.b)+.74*smoothstep(.025,.19,hof.r));
    }
    float wurf=fract(dot(fuss.xz,vec2(.736,.367)));
    vec2 ader=textureLod(erze,p,0.).ga;
    float gehalt=max(ader.x,ader.y);
    if (!feld && gehalt>wurf*.82) VERTEX=fuss;
    if (!feld && ((hof.b>.02 && UV.y<.5) || hof.r>.22 || weg.r>.21+wurf*.23 || weg.g>.18)) {
        VERTEX=fuss;
    } else {
        float a=TIME*1.72+dot(fuss.xz,vec2(1.17,.82));
        VERTEX.xz+=wind*(sin(a)+.21*sin(a*3.1))*.113*h;
        COLOR.rgb*=(.73+.46*wurf)*(.52+.54*smoothstep(.04,.31,h))*(1.-.55*weg.b);
        if (!feld && UV.y>.5 && UV.y<.75 && UV.x<.75) {
            VERTEX.y-=schnee*.45;
            COLOR.rgb*=mix(vec3(1.),vec3(1.27,.72,.69),smoothstep(.48,.69,jahresgang));
        }
    }
}
void fragment(){
    NORMAL=FRONT_FACING ? NORMAL : -NORMAL;
    if (UV.x>0. && UV.y>.5) NORMAL=mat3(VIEW_MATRIX)*vec3(0.,1.,0.);
    float oben=(mat3(INV_VIEW_MATRIX)*NORMAL).y;
    vec4 f=texture(blatt,UV);
    vec3 c=f.rgb*COLOR.rgb;
    ALBEDO=mond(mix(c*(1.-.27*nass),vec3(.78,.87,.94),schnee*smoothstep(.08,.84,oben)*(.75+.25*c.r)));
    ALPHA=f.a;
    ALPHA_SCISSOR_THRESHOLD=.36;
    ROUGHNESS=1.;
}
