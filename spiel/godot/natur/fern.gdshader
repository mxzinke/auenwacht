shader_type spatial;
render_mode world_vertex_coords, unshaded, cull_disabled;
#define FERN
#include "baum.gdshaderinc"

void fragment() {
    vec4 farbe;
    if (UV.x>0.) {
        farbe=UV.x>1. ? trieb(UV,COLOR.rgb) : texture(blatt,UV)*vec4(COLOR.rgb,1.);
    } else {
        farbe=vec4(COLOR.rgb*texture(borke,UV).rgb*vec3(1.38,1.94,2.45),1.);
    }
    vec3 c=fruehling(farbe.rgb,UV,bluete);
    float nadel=UV.x>1. ? 0. : UV.x>.5 ? (.35+.65*smoothstep(.011,.13,c.g)) : 1.;
    ALBEDO=mond(mix(c,vec3(.78,.87,.94),nadel*reif*(.79+.21*c.g)))*einfall;
    ALPHA=farbe.a*decke*maske(FRAGCOORD.xy)*freiblick(VERTEX,SCREEN_UV,FRAGCOORD.xy);
    ALPHA_SCISSOR_THRESHOLD=.39;
}
