// The figure once more, moved a little to one corner, only beside the mask and only where something stands in front.
// Four of these, one per corner, close the line. Swelling it along its normals tore it at hems, hats and folds.
shader_type spatial;
render_mode unshaded, depth_test_disabled, depth_draw_never, cull_disabled, shadows_disabled;
stencil_mode read, compare_not_equal, 7;
#include "res://natur/vorab.gdshaderinc"
uniform vec3 farbe : source_color = vec3(1., .86, .52);
uniform float breit = 2.2;
uniform vec2 ecke = vec2(1.);
// What stands less than this in front hides nobody.
uniform float luft = .12;
// Closer than this no line runs: right in front of a gate it would only show as loose threads.
uniform float ab = 0.;
uniform float sohle = -1000.;
varying float weit_weg;
varying float tief;

void vertex() {
	tief = VERTEX.y - sohle;
	vec4 v = MODELVIEW_MATRIX * vec4(VERTEX, 1.);
	weit_weg = -v.z;
	POSITION = PROJECTION_MATRIX * v;
	// As wide on a sharp screen as on a small one.
	POSITION.xy += ecke * breit / 600. * vec2(VIEWPORT_SIZE.y / VIEWPORT_SIZE.x, 1.) * POSITION.w;
}

void fragment() {
	if (tief < 0.) discard;
	vec4 p = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2. - 1., texture(tiefen, SCREEN_UV).r, 1.);
	float davor = -p.z / p.w;
	ALBEDO = farbe;
	ALPHA = smoothstep(luft, luft + .18, weit_weg - davor) * smoothstep(ab * .6, ab + .01, weit_weg) * .95;
}
