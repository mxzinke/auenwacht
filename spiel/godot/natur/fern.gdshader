shader_type spatial;
render_mode world_vertex_coords, unshaded, cull_disabled;
#define FERN
#include "baum.gdshaderinc"

void fragment() {
    vec4 farbe;
    if (UV.x>0.) {
        farbe=UV.x>1. ? trieb(UV,COLOR.rgb) : texture(blatt,UV,-.73)*vec4(COLOR.rgb,1.);
    } else {
        farbe=vec4(COLOR.rgb*texture(borke,UV).rgb*vec3(1.38,1.94,2.45),1.);
    }
    if (UV.x>.5 && UV.x<1.) farbe.a*=laubkante(UV);
    vec3 c=fruehling(farbe.rgb,UV,bluete);
    float laub=UV.x>1. ? 0. : 1.;
    ALBEDO=mond(mix(c,vec3(.78,.87,.94),laub*reif*(.79+.21*c.g)))*einfall;
    ALPHA=farbe.a*decke*maske(FRAGCOORD.xy)*freiblick(VERTEX,SCREEN_UV,FRAGCOORD.xy);
    ALPHA_SCISSOR_THRESHOLD=.39;
}
