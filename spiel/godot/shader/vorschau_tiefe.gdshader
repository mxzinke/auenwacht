// First the depth of the house in the hand alone: of all its beams and boards one then sees only the foremost, once.
shader_type spatial;
render_mode unshaded, depth_draw_always, cull_back, shadows_disabled, fog_disabled;
#include "vorschau.gdshaderinc"
void vertex() {
	VERTEX = am_hang(VERTEX);
	vec4 v = MODELVIEW_MATRIX * vec4(VERTEX, 1.);
	POSITION = PROJECTION_MATRIX * v;
	// A hair behind itself, so that the colour lands on it for certain.
	vec4 h = PROJECTION_MATRIX * vec4(v.xyz * 1.0006, 1.);
	POSITION.z = h.z / h.w * POSITION.w;
}
void fragment() {
	ALBEDO = vec3(0.);
	ALPHA = .004;
}
