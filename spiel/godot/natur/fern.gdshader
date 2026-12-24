shader_type spatial;
render_mode world_vertex_coords, unshaded, cull_disabled;
#define FERN
#include "baum.gdshaderinc"

void fragment() {
    vec4 farbe;
    if (UV.x>0.) {
        farbe=texture(blatt,UV);
    } else {
        farbe=vec4(texture(borke,UV).rgb*vec3(1.38,1.94,2.45),1.);
    }
    vec3 c=fruehling(COLOR.rgb*farbe.rgb,UV,bluete);
    float nadel=UV.x>.5 ? (.35+.65*smoothstep(.011,.13,c.g)) : 1.;
    ALBEDO=mond(mix(c,vec3(.78,.87,.94),nadel*reif*(.79+.21*c.g)))*einfall;
    ALPHA=farbe.a*decke*maske(FRAGCOORD.xy)*freiblick(VERTEX,SCREEN_UV,FRAGCOORD.xy);
    ALPHA_SCISSOR_THRESHOLD=.39;
}
