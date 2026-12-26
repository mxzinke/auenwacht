shader_type spatial;
render_mode world_vertex_coords,cull_disabled,specular_disabled,diffuse_lambert_wrap,alpha_to_coverage;
#include "korn.gdshaderinc"
uniform sampler2D blatt : source_color,filter_linear_mipmap;
uniform float nah=34.;
varying float welle;
varying float hoch;
// Up to here the card is drawn: near the eye the stalks bring their own ears.
varying flat float bis;

#include "res://natur/luftlicht.gdshaderinc"
void vertex(){
    vec3 fuss=MODEL_MATRIX[3].xyz;
    float wurf=INSTANCE_CUSTOM.y;
    vec3 p=VERTEX-fuss;
    hoch=clamp(p.y,0.,1.);
    p.y*=hochgewachsen(wurf);
    // Cards cannot lie down: they sink where the stalks fall.
    p.y*=1.-smoothstep(-.1,.45,stand.z-INSTANCE_CUSTOM.x+wurf*.35);
    vec2 wogen=wogt(fuss.xz,wurf);
    vec2 bieg=wind*wogen.x*.15+ausweichen(fuss.xz)*1.1;
    p.xz+=bieg*p.y*p.y;
    p.y-=min(dot(bieg,bieg),.6)*p.y*.45;
    float fern=distance(CAMERA_POSITION_WORLD,fuss);
    bis=mix(.60,1.1,smoothstep(nah*.62,nah*.95,fern+nah*.12*wurf))+.06*wurf;
    p.y-=smoothstep(.86,1.,fern/reicht)*1.2;
    VERTEX=fuss+p;
    welle=wogen.y;
    NORMAL=vec3(0.,1.,0.);
    COLOR.rgb=vec3((.88+.24*wurf)*wolkenschatten(fuss.xz)*(1.-.24*nass));
}
void fragment(){
    SPECULAR=0.;
    ROUGHNESS=1.;
    vec4 f=texture(blatt,UV);
    float w=dot(f.rgb,vec3(.45,.75,.2));
    // Little light gets down between the stalks.
    vec3 c=kornton(hoch,smoothstep(.55,.75,hoch))*(.42+.92*w)*mix(mix(.75,.26,stand.x),1.12,smoothstep(.12,.72,hoch))*(1.+.20*welle);
    NORMAL=normalize(mat3(VIEW_MATRIX)*vec3(0.,1.,0.));
    ALBEDO=mond(mix(c*COLOR.rgb,schneeton(),schnee*.35));
    ALPHA=f.a*step(hoch,bis);
    ALPHA_SCISSOR_THRESHOLD=.38;
    ALPHA_ANTIALIASING_EDGE=.26;
    ALPHA_TEXTURE_COORDINATE=UV*vec2(textureSize(blatt,0));
    IRRADIANCE=himmelslicht(mat3(INV_VIEW_MATRIX)*NORMAL);
}
