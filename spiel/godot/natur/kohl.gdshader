shader_type spatial;
render_mode world_vertex_coords,cull_disabled,specular_disabled,diffuse_lambert_wrap;
#include "wiese.gdshaderinc"
uniform sampler2D blatt : source_color,filter_linear_mipmap;
// Growth, how much is cut, how much is dug.
instance uniform vec3 stand=vec3(1.,0.,1.);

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
    COLOR.rgb*=wolkenschatten(fuss.xz)*(1.-.22*nass);
}
void fragment(){
    SPECULAR=0.;
    ROUGHNESS=.9;
    vec3 c=COLOR.rgb;
    if (COLOR.a>.5) {
        vec3 f=texture(blatt,UV).rgb;
        // Cabbage is blue green with pale ribs, not mint.
        c*=f*f*vec3(1.1,1.15,1.35)+f*vec3(.30,.40,.32);
    }
    NORMAL=normalize(mix(mat3(VIEW_MATRIX)*vec3(0.,1.,0.),FRONT_FACING ? NORMAL : -NORMAL,.55));
    ALBEDO=mond(mix(c,schneeton(),schnee*.7));
}
