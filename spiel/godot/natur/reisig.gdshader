shader_type spatial;
render_mode world_vertex_coords, unshaded, cull_disabled, alpha_to_coverage;
#include "baum.gdshaderinc"

// Bare branches from afar: lit as a whole, without the depth of leaves.
void fragment() {
    vec4 farbe;
    if (UV.x>1.) {
        farbe=trieb(UV,COLOR.rgb);
    } else {
        vec3 c=COLOR.rgb*texture(borke,UV*vec2(2.,1.)).rgb*1.9;
        if (COLOR.r>.75) c*=.5;
        farbe=vec4(c,1.);
    }
    ALBEDO=mond(farbe.rgb)*einfall;
    ALPHA=farbe.a*maske(FRAGCOORD.xy);
    ALPHA_SCISSOR_THRESHOLD=.39;
    ALPHA_ANTIALIASING_EDGE=.30;
    ALPHA_TEXTURE_COORDINATE=UV*1024.;
}
