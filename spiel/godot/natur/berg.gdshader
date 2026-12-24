shader_type spatial;
render_mode cull_disabled,specular_disabled,diffuse_lambert;
#include "wiese.gdshaderinc"
#include "gestein.gdshaderinc"
uniform sampler2D wiese : source_color,repeat_enable,filter_linear_mipmap;
uniform sampler2D wege : repeat_disable,filter_linear;
uniform float fels;
varying vec3 ort;
varying vec3 flanke;
varying vec3 ton;
void vertex(){
    ort=VERTEX;
    flanke=NORMAL;
    ton=wiesenton(UV,textureLod(garten,UV/256.+.5,0.));
}
void fragment(){
    SPECULAR=0.;
    vec3 n=normalize(flanke);
    vec4 k=texture(feld,UV*.047);
    vec3 halme=texture(wiese,UV*.148).rgb/HALME;
    vec3 c=ton*mix(vec3(1.),halme,.6);
    // COLOR carries how thick the wood stands here.
    float wald=smoothstep(.24,.66,COLOR.r+.25*(k.g-.5));
    c=mix(c,mix(vec3(.040,.060,.016),vec3(.095,.060,.028),smoothstep(.36,.66,k.r)),wald*.86);
    float klippe=smoothstep(.20,.36,1.-n.y+.16*(k.g-.5)+.05*fels);
    c=mix(c,steinfarbe(ort,n,.8),klippe);
    float eis=max(schnee,smoothstep(44.,60.,ort.y+16.*(k.r-.5)));
    c=mix(c,vec3(.63,.69,.79),eis*smoothstep(.55,.82,n.y+.1*(k.g-.5)));
    ALBEDO=mond(c*wolkenschatten(UV)*(.93+.14*k.r));
    ROUGHNESS=1.;
}
