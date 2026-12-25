// Where a fighter is in plain sight nobody behind them is drawn over them: only houses and trees hide people.
shader_type spatial;
render_mode unshaded, depth_draw_never, cull_disabled, shadows_disabled, blend_add;
stencil_mode write, 7;

void fragment() {
	ALBEDO = vec3(0.);
	ALPHA = .004;
}
