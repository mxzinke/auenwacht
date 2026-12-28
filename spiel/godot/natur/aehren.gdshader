shader_type spatial;
render_mode world_vertex_coords,cull_disabled,vertex_lighting,ambient_light_disabled,specular_disabled,alpha_to_coverage;
#include "rand.gdshaderinc"
#include "korn.gdshaderinc"
uniform sampler2D blatt : source_color,filter_linear_mipmap;
uniform float nah=34.;
// Poppies between the corn: they keep the colours they are painted in, and flower from May until the harvest.
uniform float bunt=0.;
varying float welle;
varying float hoch;
// Up to here the card is drawn: near the eye the stalks bring their own ears.
varying flat float bis;

#include "res://natur/sonne.gdshaderinc"
void vertex(){
    vec3 fuss=MODEL_MATRIX[3].xyz;
    float wurf=INSTANCE_CUSTOM.y;
    vec3 p=VERTEX-fuss;
    hoch=clamp(p.y,0.,1.);
    p.y*=hochgewachsen(wurf);
    if (bunt>.5) p*=smoothstep(.17,.24,jahresgang)*(1.-smoothstep(.44,.52,jahresgang));
    // Cards cannot lie down: they sink where the stalks fall.
    p.y*=1.-smoothstep(-.1,.45,stand.z-INSTANCE_CUSTOM.x+wurf*.35);
    vec2 wogen=wogt(fuss.xz,wurf);
    vec2 bieg=wind*wogen.x*.15+ausweichen(fuss.xz)*1.1;
    p.xz+=bieg*p.y*p.y;
    p.y-=min(dot(bieg,bieg),.6)*p.y*.45;
    float fern=distance(CAMERA_POSITION_WORLD,fuss);
    bis=mix(.60,1.1,smoothstep(nah*.62,nah*.95,fern+nah*.12*wurf))+.06*wurf;
    // Between the stalks the cards need not be as wide as where they carry the field alone.
    if (bunt<.5) p.xz*=mix(.80,1.,smoothstep(nah*.5,nah*.95,fern));
    p.y-=smoothstep(.86,1.,fern/reicht)*1.2;
    p.y-=schnee*.09+smoothstep(.60,.95,schnee)*.018;
    VERTEX=fuss+p;
    welle=wogen.y;
    NORMAL=sonnenlicht;
    if (bunt>.5) bis=2.;
    COLOR.rgb=vec3((.88+.24*wurf)*wolkenschatten(fuss.xz)*(1.-.24*nass));
}
void fragment(){
    SPECULAR=0.;
    ROUGHNESS=1.;
    vec4 f=texture(blatt,UV);
    float w=dot(f.rgb,vec3(.45,.75,.2));
    // Little light gets down between the stalks.
    vec3 c=kornton(hoch,smoothstep(.55,.75,hoch))*(.42+.92*w)*mix(mix(.75,.36,stand.x),1.10,smoothstep(.12,.72,hoch))*(1.+.20*welle);
    // From afar one sees only the lit tops. Without this the field turns paler in a line where the stalks take over.
    c*=mix(vec3(.97),vec3(.96,.96,.92)*(.84+.16*stand.y),clamp(bis*2.-1.2,0.,1.));
    if (bunt>.5) c=f.rgb*mix(vec3(.45),vec3(1.05,.95,.95),hoch);
    NORMAL=normalize(mat3(VIEW_MATRIX)*vec3(0.,1.,0.));
    ALBEDO=mond(mix(c*COLOR.rgb,schneeton(),schnee*mix(.12,.35,stand.x)));
    ALPHA=f.a*step(hoch,bis);
    BLATTRAND(.38,.26,UV*vec2(textureSize(blatt,0)))
    BELICHTE_LAUB
}
