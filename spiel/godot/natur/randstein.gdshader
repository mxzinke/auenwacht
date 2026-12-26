shader_type spatial;
render_mode world_vertex_coords,specular_disabled;
#include "res://natur/fuge.gdshaderinc"
global uniform vec3 sonnenlicht;
#include "wiese.gdshaderinc"
#include "gestein.gdshaderinc"
varying vec3 ort;
varying flat vec3 ton;
varying float ueber;
#include "res://natur/luftlicht.gdshaderinc"
void vertex(){
    vec3 fuss=MODEL_MATRIX[3].xyz;
    float wurf=fract(dot(fuss.xz,vec2(.736,.367))*13.7);
    ton=mix(vec3(1.52,1.22,.82),vec3(1.30,1.10,.82),wurf)*(.82+.32*fract(wurf*7.7))*wolkenschatten(fuss.xz);
    // Trodden askew over the years.
    VERTEX.y+=(wurf-.5)*.10*dot(VERTEX.xz-fuss.xz,vec2(.8,.6));
    ort=VERTEX;
    ueber=VERTEX.y-fuss.y;
}
void fragment(){
    SPECULAR=0.;
    vec3 n=mat3(INV_VIEW_MATRIX)*normalize(NORMAL);
    vec3 stein=steinfarbe(ort*1.7,n,.35)*ton*1.12;
    stein*=.55+.45*smoothstep(.02,.11,ueber);
    ALBEDO=mond(mix(stein*(1.-nass*.30),schneeton(),schnee*smoothstep(.40,.80,n.y+.2*rauh(ort))));
    vec3 rand=fugenwert(SCREEN_UV,VIEWPORT_SIZE);
    AO=rand.x;
    ROUGHNESS=.97;
    IRRADIANCE=himmelslicht(mat3(INV_VIEW_MATRIX)*NORMAL);
    KANTEN(rand,NORMAL,NORMAL)
}
