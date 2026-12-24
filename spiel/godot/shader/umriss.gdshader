// The one who is chosen stays findable: hidden by a house or a crown, only the rim shows.
shader_type spatial;
render_mode unshaded, depth_test_disabled, depth_draw_never, cull_back, shadows_disabled;
uniform sampler2D tiefe : hint_depth_texture, filter_nearest;
uniform vec3 farbe : source_color = vec3(1., .86, .52);

void fragment() {
	float davor = texture(tiefe, SCREEN_UV).r;
	vec4 p = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2. - 1., davor, 1.);
	float weit = -p.z / p.w;
	float hier = -VERTEX.z;
	float rand = 1. - abs(dot(normalize(NORMAL), VIEW));
	ALBEDO = farbe;
	ALPHA = smoothstep(.25, .6, hier - weit) * (.16 + .84 * smoothstep(.42, .72, rand));
}
