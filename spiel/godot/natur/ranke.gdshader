shader_type spatial;
render_mode world_vertex_coords,cull_disabled,vertex_lighting,ambient_light_disabled,specular_disabled,alpha_to_coverage;
#include "rand.gdshaderinc"
#include "wiese.gdshaderinc"
// What grows between the cabbages: peas, flowers, lavender, leek. The same bed, the same numbers, but each has its own time.
// Light from the windows, as it falls on the ground.
uniform sampler2D lichtkarte : filter_linear,repeat_disable;
uniform sampler2D blatt : source_color,filter_linear_mipmap;
// Four to a kind, in sixteenths of the year from March on: comes out, is full, fades, is gone. Beyond 16 it goes on into the next one. See SORTEN in beet.rs.
uniform vec4 zeiten[32];
// Growth and cut are for the cabbage. How much is dug, and how far the bed is for this time of the year.
instance uniform vec4 stand=vec4(1.,0.,1.,1.);
// 0 of one colour, 1 from the sheet of leaves, 2 a ball.
varying flat float woraus;
varying float fahl;
// A bare rod carries little snow.
varying float duenn;
varying float fenster;

#include "res://natur/sonne.gdshaderinc"
float da(vec4 z,float tag){
    return smoothstep(z.x,z.y,tag)*(1.-smoothstep(z.z,z.w,tag));
}
void vertex(){
    vec3 fuss=MODEL_MATRIX[3].xyz;
    float wurf=INSTANCE_CUSTOM.y;
    int teil=int(COLOR.a*32.);
    vec4 z=zeiten[teil];
    // No two of them bloom on the same morning.
    float tag=jahresgang*16.+(wurf-.5)*.5;
    float k=max(da(z,tag),da(z,tag+16.))*(z.x<-.5 ? 1. : stand.w)*step(.5,float(teil/4==int(INSTANCE_CUSTOM.w+.5)));
    float erde=smoothstep(.0,.10,stand.z-INSTANCE_CUSTOM.x*.9);
    float gross=erde*(.84+.30*wurf);
    // Only the plant itself goes yellow, its flowers drop.
    fahl=teil%4==0 && z.w<20. ? smoothstep(z.z-.9,z.w-.4,z.w>16. && tag<z.x ? tag+16. : tag) : 0.;
    woraus=UV2==vec2(0.) ? 0. : UV.x<0. ? 2. : 1.;
    duenn=z.x<-.5 ? .35 : 1.;
    vec3 p=VERTEX-fuss;
    if (woraus>0.) {
        // It climbs: what sits low comes first.
        k*=clamp(k*2.4-p.y,0.,1.);
        p*=gross;
        p+=(INV_VIEW_MATRIX[0].xyz*UV2.x+INV_VIEW_MATRIX[1].xyz*UV2.y)*k*gross;
    } else p*=k*gross;
    p.xz+=(wiegt(fuss.xz,1.72,1.43)+wind*.21*sin(TIME*5.3+wurf*6.3))*.06*max(p.y,0.)*(z.x<-.5 ? 0. : 1.);
    VERTEX=fuss+p;
    VERTEX.y-=schnee*.05+(k<=0. ? .3 : 0.);
    fenster=tageslicht<1. ? textureLod(lichtkarte,FEINORT(VERTEX.xz,seite_bei(VERTEX.xz)),0.).r : 0.;
    COLOR.rgb*=(.86+.26*wurf)*wolkenschatten(fuss.xz)*(1.-.22*nass);
    SONNENWAERTS_WELT
}
void fragment(){
    SEITE
    SPECULAR=0.;
    ROUGHNESS=.9;
    vec3 c=COLOR.rgb;
    float halt=.45;
    if (woraus>.5 && woraus<1.5) {
        vec4 f=texture(blatt,UV);
        c*=mix(vec3(.31),f.rgb,.78)*3.;
        ALPHA=f.a;
        halt=.55;
    } else if (woraus>1.5) {
        vec2 e=UV+vec2(4.,0.);
        float r=dot(e,e);
        c*=.80+.34*e.y-.25*r;
        ALPHA=1.-smoothstep(.72,1.,r);
        halt=.2;
    } else ALPHA=1.;
    c=mix(c,vec3(.30,.215,.085)*(.35+2.6*dot(c,vec3(.33))),fahl*.9);
    float oben=(INV_VIEW_MATRIX*vec4(NORMAL,0.)).y;
    NORMAL=normalize(mix(mat3(VIEW_MATRIX)*vec3(0.,1.,0.),NORMAL,halt));
    ALBEDO=mond(mix(c,schneeton(),schnee*(woraus>.5 ? .5 : smoothstep(.25,.75,oben)*.9*duenn)));
    if (tageslicht<1.) EMISSION=fensterlicht(fenster,c);
    BLATTRAND(.38,.3,UV*vec2(textureSize(blatt,0)))
    BELICHTE_LAUB
}
