shader_type spatial;
render_mode world_vertex_coords,cull_disabled,specular_disabled,diffuse_lambert_wrap,alpha_to_coverage;
#include "wiese.gdshaderinc"
// Light from the windows, as it falls on the ground.
uniform sampler2D lichtkarte : filter_linear,repeat_disable;
uniform sampler2D blatt : source_color,filter_linear_mipmap;
// Growth, how much is cut, how much is dug.
instance uniform vec3 stand=vec3(1.,0.,1.);
varying float fenster;

void vertex(){
    vec3 fuss=MODEL_MATRIX[3].xyz;
    float wurf=INSTANCE_CUSTOM.y;
    vec3 p=VERTEX-fuss;
    float erde=smoothstep(.0,.10,stand.z-INSTANCE_CUSTOM.x*.9);
    if (COLOR.a<.5) {
        p*=vec3(.4+.6*erde,erde,.4+.6*erde);
        p.y-=(1.-erde)*.08;
    } else {
        // One head after the other, but not in a row.
        float da=1.-smoothstep(.0,.08,stand.y*1.08-INSTANCE_CUSTOM.z);
        float k=stand.x*erde*(.82+.34*wurf)*mix(.22,1.,da);
        p*=k;
        p.y+=.06;
        p.xz+=wind*.012*sin(TIME*2.3+wurf*6.3)*p.y*8.*k;
        COLOR.rgb*=.86+.26*wurf;
    }
    VERTEX=fuss+p;
    VERTEX.y-=schnee*.05;
    fenster=tageslicht<1. ? textureLod(lichtkarte,VERTEX.xz/256.+.5,0.).r : 0.;
    COLOR.rgb*=wolkenschatten(fuss.xz)*(1.-.22*nass);
}
void fragment(){
    SPECULAR=0.;
    ROUGHNESS=.9;
    vec3 c=COLOR.rgb;
    if (COLOR.a>.5) {
        vec4 b=texture(blatt,UV);
        vec3 f=b.rgb;
        ALPHA=b.a;
        // Cabbage is blue green with pale ribs, not mint.
        c*=f*f*vec3(1.1,1.15,1.35)+f*vec3(.30,.40,.32);
    }
    // The sheet is wider than the leaf painted on it.
    ALPHA_SCISSOR_THRESHOLD=.38;
    ALPHA_ANTIALIASING_EDGE=.26;
    ALPHA_TEXTURE_COORDINATE=UV*vec2(textureSize(blatt,0));
    NORMAL=normalize(mix(mat3(VIEW_MATRIX)*vec3(0.,1.,0.),FRONT_FACING ? NORMAL : -NORMAL,.55));
    ALBEDO=mond(mix(c,schneeton(),schnee*.7));
    if (tageslicht<1.) EMISSION=vec3(1.,.44,.125)*fenster*(c+.03)*1.55*(1.-smoothstep(.97,1.,tageslicht));
}
