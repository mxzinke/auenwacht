// The house in the hand of the player: its own tiles and beams as if painted on glass, held in one colour. Before it: vorschau_tiefe.
shader_type spatial;
render_mode cull_back, blend_mix, depth_draw_never, shadows_disabled, specular_disabled;
uniform sampler2DArray bild : source_color, filter_linear_mipmap, repeat_enable;
uniform vec3 farbe : source_color = vec3(.55, .85, .42);
#include "res://natur/luftlicht.gdshaderinc"
#include "vorschau.gdshaderinc"
void vertex() {
	VERTEX = am_hang(VERTEX);
}
void fragment() {
	vec3 eigen = min(texture(bild, vec3(UV, floor(UV2.y + .5))).rgb * COLOR.rgb * 3., vec3(1.2));
	float rand = pow(1. - clamp(dot(NORMAL, VIEW), 0., 1.), 2.);
	float hell = dot(eigen, vec3(.27, .59, .14));
	ALBEDO = mix(eigen, farbe * (.03 + 1.25 * hell), .76);
	// It never goes dark, and it breathes a little: it is not there yet.
	EMISSION = farbe * ((.05 + .30 * hell) * mix(1., .5, tageslicht) + .30 * rand) * (1. + .12 * sin(TIME * 3.4));
	ALPHA = min(.86 + .2 * rand, 1.);
	ROUGHNESS = 1.;
	HIMMELSLICHT
}
