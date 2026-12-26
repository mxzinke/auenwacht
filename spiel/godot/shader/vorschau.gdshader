// The house in the hand of the player: green where it may stand, red where not.
shader_type spatial;
render_mode cull_back, blend_mix, depth_draw_always, shadows_disabled;
uniform vec4 farbe : source_color = vec4(0.5, 0.9, 0.4, 0.55);
// A field lies on the slope: nine by nine heights over its plot.
uniform float hoehe[81];
uniform vec2 mass = vec2(0.0);
#include "res://natur/luftlicht.gdshaderinc"
void vertex() {
	if (mass.x > 0.0) {
		vec2 p = clamp((VERTEX.xz / mass + 0.5) * 8.0, vec2(0.0), vec2(7.999));
		ivec2 i = ivec2(p);
		vec2 t = p - vec2(i);
		int k = i.y * 9 + i.x;
		VERTEX.y += mix(mix(hoehe[k], hoehe[k + 1], t.x), mix(hoehe[k + 9], hoehe[k + 10], t.x), t.y);
	}
}
void fragment() {
	float rand = pow(1.0 - clamp(dot(NORMAL, VIEW), 0.0, 1.0), 1.6);
	ALBEDO = farbe.rgb * COLOR.rgb * 3.0 * 0.6 + farbe.rgb * 0.35;
	EMISSION = farbe.rgb * (0.12 + 0.5 * rand);
	ALPHA = farbe.a + 0.25 * rand;
	ROUGHNESS = 1.0;
	IRRADIANCE=himmelslicht(mat3(INV_VIEW_MATRIX)*NORMAL);
	RADIANCE=himmelslicht(mat3(INV_VIEW_MATRIX)*reflect(-VIEW,NORMAL));
}
