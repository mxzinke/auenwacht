shader_type spatial;
render_mode world_vertex_coords,cull_disabled,specular_disabled,diffuse_lambert_wrap,alpha_to_coverage;
#include "wiese.gdshaderinc"
// Beans and flowers between the cabbages: the same bed, the same numbers, but made of leaves on cards.
// Light from the windows, as it falls on the ground.
uniform sampler2D lichtkarte : filter_linear,repeat_disable;
uniform sampler2D blatt : source_color,filter_linear_mipmap;
// Growth, how much is cut, how much is dug.
instance uniform vec3 stand=vec3(1.,0.,1.);
varying flat float busch;
varying float fenster;

#include "res://natur/luftlicht.gdshaderinc"
void vertex(){
    vec3 fuss=MODEL_MATRIX[3].xyz;
    float wurf=INSTANCE_CUSTOM.y;
    float erde=smoothstep(.0,.10,stand.z-INSTANCE_CUSTOM.x*.9);
    float da=1.-smoothstep(.0,.08,stand.y*1.08-INSTANCE_CUSTOM.z);
    float k=stand.x*erde*(.82+.34*wurf)*mix(.16,1.,da);
    busch=float(floor(UV.y*4.)<.5);
    vec3 p=(VERTEX-fuss)*k;
    if (UV2!=vec2(0.)) p+=(INV_VIEW_MATRIX[0].xyz*UV2.x+INV_VIEW_MATRIX[1].xyz*UV2.y)*k;
    p.xz+=wind*(sin(TIME*1.72+dot(fuss.xz,vec2(1.17,.82)))+.21*sin(TIME*5.3+wurf*6.3))*.05*max(p.y,0.);
    VERTEX=fuss+p;
    VERTEX.y-=schnee*.05;
    fenster=tageslicht<1. ? textureLod(lichtkarte,VERTEX.xz/256.+.5,0.).r : 0.;
    COLOR.rgb*=(.86+.26*wurf)*wolkenschatten(fuss.xz)*(1.-.22*nass);
}
void fragment(){
    SPECULAR=0.;
    ROUGHNESS=.9;
    vec4 f=texture(blatt,UV);
    vec3 c=mix(f.rgb*.92,mix(vec3(.31),f.rgb,.78)*3.,busch)*COLOR.rgb;
    NORMAL=normalize(mix(mat3(VIEW_MATRIX)*vec3(0.,1.,0.),FRONT_FACING ? NORMAL : -NORMAL,.55*busch));
    ALBEDO=mond(mix(c,schneeton(),schnee*.5));
    if (tageslicht<1.) EMISSION=vec3(1.,.44,.125)*fenster*(c+.03)*1.55*(1.-smoothstep(.97,1.,tageslicht));
    ALPHA=f.a;
    ALPHA_SCISSOR_THRESHOLD=.38;
    ALPHA_ANTIALIASING_EDGE=.3;
    ALPHA_TEXTURE_COORDINATE=UV*vec2(textureSize(blatt,0));
    IRRADIANCE=himmelslicht(mat3(INV_VIEW_MATRIX)*NORMAL);
}
