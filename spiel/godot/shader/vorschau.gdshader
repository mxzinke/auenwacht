// The house in the hand of the player: green where it may stand, red where not.
shader_type spatial;
render_mode cull_back, blend_mix, depth_draw_always, shadows_disabled;
uniform vec4 farbe : source_color = vec4(0.5, 0.9, 0.4, 0.55);
void fragment() {
	float rand = pow(1.0 - clamp(dot(NORMAL, VIEW), 0.0, 1.0), 1.6);
	ALBEDO = farbe.rgb * COLOR.rgb * 3.0 * 0.6 + farbe.rgb * 0.35;
	EMISSION = farbe.rgb * (0.12 + 0.5 * rand);
	ALPHA = farbe.a + 0.25 * rand;
	ROUGHNESS = 1.0;
}
