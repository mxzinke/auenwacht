// The one who is chosen stays findable: where a house, a crown or a neighbour hides them, a line runs around them.
// First a mask of the whole figure, over everything; the line itself is umriss_linie.
shader_type spatial;
render_mode unshaded, depth_test_disabled, depth_draw_never, cull_disabled, shadows_disabled, blend_add;
stencil_mode write, 7;

void fragment() {
	ALBEDO = vec3(0.);
	ALPHA = .004;
}
