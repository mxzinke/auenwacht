shader_type spatial;
render_mode world_vertex_coords, unshaded, cull_disabled;
#define FERN
#define REISIG
#include "baum.gdshaderinc"

// Keep summer foliage out of the depth pass for bare branches and conifers.
void fragment() {
    vec4 farbe;
    if (UV.x>1.) {
        farbe=trieb(UV,COLOR.rgb);
    } else {
        vec3 c=COLOR.rgb*texture(borke,UV).rgb*vec3(1.38,1.94,2.45);
        farbe=vec4(mix(c,vec3(.78,.87,.94),reif*(.79+.21*c.g)),1.);
    }
    ALBEDO=mond(farbe.rgb)*einfall;
    ALPHA=farbe.a*maske(VERTEX,SCREEN_UV,FRAGCOORD.xy);
    ALPHA_SCISSOR_THRESHOLD=.39;
}
