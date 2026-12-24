shader_type spatial;
render_mode world_vertex_coords, unshaded, cull_disabled;
#define FERN
#include "baum.gdshaderinc"

void fragment() {
    vec4 farbe;
    if (UV.x>0.) {
        farbe=texture(blatt,UV);
    } else {
        farbe=vec4(texture(borke,UV).rgb*vec3(1.62,2.1,2.75),1.);
    }
    vec3 c=fruehling(COLOR.rgb*farbe.rgb,UV,bluete);
    ALBEDO=mond(mix(c,vec3(.78,.87,.94),reif*(.79+.21*c.g)))*einfall;
    ALPHA=farbe.a*decke*maske(FRAGCOORD.xy);
    ALPHA_SCISSOR_THRESHOLD=.39;
}
