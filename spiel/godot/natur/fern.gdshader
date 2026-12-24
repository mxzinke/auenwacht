shader_type spatial;
render_mode world_vertex_coords, unshaded, cull_disabled;
#define FERN
#include "baum.gdshaderinc"

void fragment() {
    vec4 farbe;
    if (UV.x>0.) {
        farbe=texture(blatt,UV,-.73)*vec4(COLOR.rgb,1.);
        farbe.a*=laubkante(VERTEX,VIEW);
    } else {
        farbe=vec4(COLOR.rgb*texture(borke,UV).rgb*vec3(1.38,1.94,2.45),1.);
    }
    vec3 c=fruehling(farbe.rgb,UV,bluete);
    ALBEDO=mond(mix(c,vec3(.78,.87,.94),reif*(.79+.21*c.g)))*einfall;
    ALPHA=farbe.a*decke*maske(VERTEX,SCREEN_UV,FRAGCOORD.xy);
    ALPHA_SCISSOR_THRESHOLD=.39;
}
