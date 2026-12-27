// The one who is chosen stays findable: where a house, a crown or a neighbour hides them, a line runs around them.
// First a mask of the whole figure, over everything; the line itself is umriss_linie. In a fight the hidden body is
// tinted as well, for a line alone falls apart on thatch.
shader_type spatial;
render_mode unshaded, depth_test_disabled, depth_draw_never, cull_disabled, shadows_disabled;
// Only the first of all the folds one behind the other paints a pixel.
stencil_mode read, write, compare_not_equal, 7;
#include "res://natur/vorab.gdshaderinc"
uniform vec3 farbe : source_color = vec3(1., .86, .52);
uniform float fuellung = 0.;
uniform float luft = .12;
uniform float ab = 0.;
// What lies deeper than this in its own measure counts for nothing: the foot of a house in the ground.
uniform float sohle = -1000.;
varying float tief;

void vertex() {
	tief = VERTEX.y - sohle;
}
void fragment() {
	if (tief < 0.) discard;
	vec4 p = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2. - 1., texture(tiefen, SCREEN_UV).r, 1.);
	ALBEDO = farbe;
	ALPHA = max(.002, fuellung * smoothstep(ab * .6, ab + .01, -VERTEX.z) * smoothstep(luft, luft + .18, -VERTEX.z + p.z / p.w));
}
