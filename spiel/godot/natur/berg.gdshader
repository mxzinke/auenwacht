shader_type spatial;
render_mode cull_disabled,vertex_lighting,ambient_light_disabled,specular_disabled,diffuse_lambert;
#include "res://natur/fuge.gdshaderinc"
#include "wiese.gdshaderinc"
#include "gestein.gdshaderinc"
uniform sampler2D wiese : source_color,repeat_enable,filter_linear_mipmap;
uniform float fels;
varying vec3 ort;
varying vec3 flanke;
varying vec3 ton;
varying vec3 himmelsgabe;
#include "res://natur/luftlicht.gdshaderinc"
#include "res://natur/gelaende.gdshaderinc"
void vertex(){
    gelaende(VERTEX,NORMAL,COLOR,CUSTOM0,CUSTOM1,CAMERA_POSITION_WORLD);
    UV=VERTEX.xz;
    himmelsgabe=himmelslicht(NORMAL).rgb;
    ort=VERTEX;
    flanke=NORMAL;
    ton=wiesenton(UV,textureLod(garten,LANDORT(UV),0.));
}
void fragment(){
    AO=FUGE;
    SPECULAR=0.;
    vec3 n=normalize(flanke);
    vec4 k=texture(feld,UV*.047);
    vec3 halme=texture(wiese,UV*.148).rgb/HALME;
    vec3 c=ton*mix(vec3(1.),halme,.6);
    // COLOR carries how thick the wood stands here.
    // Near by the floor shows needles, moss and roots; far off it is only a tone.
    vec4 korn=texture(feld,UV*.39);
    float wald=smoothstep(.24,.66,COLOR.r+.25*(k.g-.5)+.34*(korn.r-.5));
    // Both, wood and rock, grow out of nothing: at the rim of a branch nobody sees a wrong mip level.
    if (wald>0.) {
        vec3 moos=vec3(.034,.054,.013)*(.62+.76*halme.g);
        vec3 nadeln=vec3(.078,.047,.021)*(.45+1.1*texture(feld,UV*1.7).a);
        c=mix(c,mix(moos,nadeln,smoothstep(.40,.60,.45*k.r+.55*korn.g)),wald*.90);
    }
    float klippe=smoothstep(.24,.32,1.-n.y+.16*(k.g-.5)+.14*(korn.r-.5)+.05*fels);
    if (klippe>0.) {
        vec3 stein=steinfarbe(ort,n,.8);
        // Seen across the land its own pattern is all there is to see of it: clefts darker, faces lighter.
        stein*=clamp(.22+3.1*dot(stein,vec3(.3,.5,.2)),.45,1.35);
        // Beds that dip one way, light along the upper rim and dark below it, and no ledge runs through the whole cliff.
        float hoch=ort.y*.40+dot(ort.xz,vec2(.055,-.034))+(k.r-.5)*.75+(korn.r-.5)*.22;
        float lage=fract(hoch), breit=clamp(fwidth(hoch)*1.4,.05,.5);
        float da=(1.-smoothstep(.15,.5,breit))*smoothstep(.38,.60,k.b+.3*(korn.g-.5))*smoothstep(.95,.70,n.y);
        stein*=1.+da*(.34*smoothstep(.26+breit,.0,1.-lage)-.52*smoothstep(.22+breit,.0,lage));
        stein*=.86+.28*fract(sin(floor(hoch)*41.7)*17.3);
        c=mix(c,stein,klippe);
    }
    float eis=max(schnee,smoothstep(44.,60.,ort.y+16.*(k.r-.5)));
    c=mix(c,schneeton(),eis*smoothstep(.55,.82,n.y+.1*(k.g-.5)));
    ALBEDO=mond(c*wolkenschatten(UV)*(.93+.14*k.r));
    ROUGHNESS=1.;
    EMISSION=ALBEDO*AO*himmelsgabe;
}
