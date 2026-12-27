shader_type spatial;
render_mode world_vertex_coords, unshaded, cull_disabled, alpha_to_coverage;
#include "rand.gdshaderinc"
#include "baum.gdshaderinc"

// Bare branches from afar: lit as a whole, without the depth of leaves.
void fragment() {
    vec4 farbe;
    if (UV.x>1.) {
        farbe=trieb(UV,COLOR.rgb);
    } else {
        vec3 c=COLOR.rgb*texture(borke,UV*vec2(2.,1.)).rgb*1.9;
        if (COLOR.r>.75) c*=.5;
        c*=1.-.36*nass;
        farbe=vec4(c,1.);
    }
    ALBEDO=mond(farbe.rgb)*einfall;
    ALPHA=farbe.a*maske(FRAGCOORD.xy);
    BLATTRAND(.39,.30,UV*1024.)
}
