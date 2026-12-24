shader_type spatial;
render_mode cull_disabled;
instance uniform float fortschritt = 1.0;
// Slot 1 is the tint of the other surfaces in this mesh.
instance uniform float licht : instance_index(2) = 0.0;
void vertex() {
	if (UV2.x > fortschritt + 0.0005) {
		VERTEX = vec3(0.0);
	}
}
void fragment() {
	float himmel = smoothstep(-0.2, 0.75, (mat3(INV_VIEW_MATRIX) * reflect(-VIEW, NORMAL)).y);
	ALBEDO = mix(vec3(0.025, 0.045, 0.062), vec3(0.075, 0.15, 0.21), himmel);
	// Leaded rhombi fade out below pixel resolution.
	vec2 gitter = vec2(UV.x * 4.0 + UV.y * 2.8, UV.x * 4.0 - UV.y * 2.8);
	vec2 pixel = max(fwidth(gitter), vec2(0.0001));
	vec2 steg = abs(fract(gitter + 0.5) - 0.5);
	vec2 linie = (1.0 - smoothstep(vec2(0.015), 0.018 + pixel, steg)) * (1.0 - smoothstep(vec2(0.04), vec2(0.23), pixel));
	float blei = max(linie.x, linie.y);
	ALBEDO = mix(ALBEDO, vec3(0.017, 0.018, 0.022), blei);
	ROUGHNESS = mix(0.22, 0.73, blei);
	SPECULAR = 0.6;
	float rand = 0.75 + 0.25 * sin(UV.x * 21.0) * sin(UV.y * 17.0);
	EMISSION = vec3(1.0, 0.46, 0.14) * licht * rand * (1.0 - blei) * 2.6;
}
