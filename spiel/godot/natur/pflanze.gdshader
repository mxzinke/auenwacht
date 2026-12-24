shader_type spatial;
render_mode world_vertex_coords, cull_disabled, specular_disabled;
#include "baum.gdshaderinc"
void fragment() {
    vec3 c=COLOR.rgb;
    float a=1.;
    if (UV.x>1.) {
        vec4 f=trieb(UV,c);
        EMISSION=mond(f.rgb)*einfall;
        c=vec3(0.);
        a=f.a;
    } else if (UV.x>0.) {
        vec4 f=texture(blatt,UV,-.73)*vec4(c,1.);
        c=fruehling(f.rgb,UV,bluete);
        a=f.a*decke*(UV.x>.5 ? laubkante(UV) : 1.);
        // Scattered light keeps the underside of foliage cool in backlight.
        EMISSION=c*vec3(.058,.096,.135)*(.08+.92*tageslicht);
    } else if (UV.x < -3.) {
        float r=length(UV+vec2(4.,0.));
        c*=mix(1.-.33*smoothstep(.57,.98,sin(r*156.)),.24,smoothstep(.276,.31,r));
    } else {
        c*=texture(borke,UV).rgb*vec3(1.38,1.94,2.45);
    }
    NORMAL = FRONT_FACING ? NORMAL : -NORMAL;
    float oben=(INV_VIEW_MATRIX * vec4(NORMAL,0.)).y;
    float laub=UV.x>1. ? 0. : 1.;
    ALBEDO=mond(mix(c,vec3(.78,.87,.94),laub*schnee*smoothstep(.015,.8,oben)*(.79+.21*c.g)));
    ALPHA=a*maske(FRAGCOORD.xy)*freiblick(VERTEX,SCREEN_UV,FRAGCOORD.xy);
    ALPHA_SCISSOR_THRESHOLD=.39;
    ROUGHNESS=1.;
}
