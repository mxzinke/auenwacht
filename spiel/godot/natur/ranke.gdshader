shader_type spatial;
render_mode world_vertex_coords,cull_disabled,vertex_lighting,ambient_light_disabled,specular_disabled,alpha_to_coverage;
#include "rand.gdshaderinc"
#include "wiese.gdshaderinc"
// Beans and flowers between the cabbages: the same bed, the same numbers, but made of leaves on cards.
// Light from the windows, as it falls on the ground.
uniform sampler2D lichtkarte : filter_linear,repeat_disable;
uniform sampler2D blatt : source_color,filter_linear_mipmap;
// Growth, how much is cut, how much is dug.
instance uniform vec3 stand=vec3(1.,0.,1.);
varying flat float busch;
varying float fenster;

#include "res://natur/sonne.gdshaderinc"
void vertex(){
    vec3 fuss=MODEL_MATRIX[3].xyz;
    float wurf=INSTANCE_CUSTOM.y;
    float erde=smoothstep(.0,.10,stand.z-INSTANCE_CUSTOM.x*.9);
    float da=1.-smoothstep(.0,.08,stand.y*1.08-INSTANCE_CUSTOM.z);
    float k=stand.x*erde*(.82+.34*wurf)*mix(.16,1.,da);
    busch=float(floor(UV.y*4.)<.5);
    // Flowers from May until the leaves fall, the poles of the beans the whole year.
    if (busch<.5) k*=smoothstep(.03,.17,jahresgang)*(1.-smoothstep(.58,.72,jahresgang));
    if (COLOR.a<.5) k=erde;
    vec3 p=(VERTEX-fuss)*k;
    if (UV2!=vec2(0.)) p+=(INV_VIEW_MATRIX[0].xyz*UV2.x+INV_VIEW_MATRIX[1].xyz*UV2.y)*k;
    p.xz+=(wiegt(fuss.xz,1.72,1.43)+wind*.21*sin(TIME*5.3+wurf*6.3))*.06*max(p.y,0.)*COLOR.a;
    VERTEX=fuss+p;
    VERTEX.y-=schnee*.05;
    fenster=tageslicht<1. ? textureLod(lichtkarte,FEINORT(VERTEX.xz,seite_bei(VERTEX.xz)),0.).r : 0.;
    COLOR.rgb*=(.86+.26*wurf)*wolkenschatten(fuss.xz)*(1.-.22*nass);
    SONNENWAERTS_WELT
}
void fragment(){
    SEITE
    SPECULAR=0.;
    ROUGHNESS=.9;
    vec4 f=texture(blatt,UV);
    vec3 c=mix(f.rgb*.92,mix(vec3(.31),f.rgb,.78)*3.,busch)*COLOR.rgb;
    NORMAL=normalize(mix(mat3(VIEW_MATRIX)*vec3(0.,1.,0.),FRONT_FACING ? NORMAL : -NORMAL,.55*busch));
    ALBEDO=mond(mix(c,schneeton(),schnee*(COLOR.a>.5 ? .5 : .1)));
    if (tageslicht<1.) EMISSION=fensterlicht(fenster,c);
    ALPHA=f.a;
    BLATTRAND(.38,.3,UV*vec2(textureSize(blatt,0)))
    BELICHTE_LAUB
}
