// The figure once more, two pixels fatter, only beside the mask and only where something stands in front.
shader_type spatial;
render_mode unshaded, depth_test_disabled, depth_draw_never, cull_disabled, shadows_disabled;
stencil_mode read, compare_not_equal, 7;
uniform sampler2D tiefe : hint_depth_texture, filter_nearest;
uniform vec3 farbe : source_color = vec3(1., .86, .52);
uniform float breit = 2.2;
// What stands less than this in front hides nobody.
uniform float luft = .12;
// Closer than this no line runs: right in front of a gate it would only show as loose threads.
uniform float ab = 0.;
varying float weit_weg;

void vertex() {
	vec4 v = MODELVIEW_MATRIX * vec4(VERTEX, 1.);
	vec3 n = normalize(MODELVIEW_NORMAL_MATRIX * NORMAL);
	weit_weg = -v.z;
	POSITION = PROJECTION_MATRIX * v;
	vec2 s = n.xy / max(length(n.xy), .001);
	POSITION.xy += s * breit * 2. / VIEWPORT_SIZE * POSITION.w;
}

void fragment() {
	vec4 p = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2. - 1., texture(tiefe, SCREEN_UV).r, 1.);
	float davor = -p.z / p.w;
	ALBEDO = farbe;
	ALPHA = smoothstep(luft, luft + .18, weit_weg - davor) * smoothstep(ab * .6, ab + .01, weit_weg) * .95;
}
