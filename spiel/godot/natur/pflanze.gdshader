shader_type spatial;
render_mode world_vertex_coords, cull_disabled, specular_disabled;
#include "mond.gdshaderinc"
global uniform vec2 wind;
global uniform float jahresgang;
global uniform float schnee;
uniform sampler2D blatt : source_color, filter_linear_mipmap;
uniform sampler2D borke : source_color, filter_linear_mipmap,repeat_enable;
uniform sampler2D windbild : filter_linear_mipmap,repeat_enable;
varying float decke;
void vertex() {
    vec3 fuss = MODEL_MATRIX[3].xyz;
    float art = COLOR.a;
    float h = max(0.,VERTEX.y-fuss.y);
    float t = fract(dot(fuss.xz,vec2(.361,.713)));
    float jahr = jahresgang + .038*t;
    decke = 1.;
    if (art < .45) {
        float herbst = smoothstep(.47,.67,jahr);
        vec3 rot = mix(vec3(.92,.165,.047),vec3(1.,.72,.068),t);
        COLOR.rgb = mix(COLOR.rgb,rot,herbst);
        decke = smoothstep(.0,.08,jahr)*(1.-smoothstep(.655,.77,jahr));
    }
    if (art < .7) {
        float a = TIME*1.61+dot(VERTEX.xz,vec2(.42,.27));
        VERTEX.xz += wind*(sin(a)+.32*sin(a*2.77))*(.023+h*.009);
    }
    COLOR.rgb *= (.80+.42*t)*(1.-.23*smoothstep(.34,.65,textureLod(windbild,fuss.xz*.0041-wind*TIME*.0024,2.).g));
}
void fragment() {
    vec3 c=COLOR.rgb;
    float a=1.;
    if (UV.x>0.) {
        vec4 f=texture(blatt,UV);
        c*=f.rgb;
        a=f.a*decke;
    } else {
        c*=texture(borke,UV).rgb*vec3(1.62,2.1,2.75);
    }
    NORMAL = FRONT_FACING ? NORMAL : -NORMAL;
    float oben=(INV_VIEW_MATRIX * vec4(NORMAL,0.)).y;
    ALBEDO=mond(mix(c,vec3(.78,.87,.94),schnee*smoothstep(.015,.8,oben)*(.79+.21*c.g)));
    ALPHA=a;
    ALPHA_SCISSOR_THRESHOLD=.39;
    ROUGHNESS=1.;
}
