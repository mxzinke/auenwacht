shader_type spatial;
render_mode cull_disabled;
instance uniform float fortschritt = 1.0;
instance uniform float licht = 0.0;
void vertex() {
	if (UV2.x > fortschritt + 0.0005) {
		VERTEX = vec3(0.0);
	}
}
void fragment() {
	ALBEDO = vec3(0.05, 0.075, 0.09);
	ROUGHNESS = 0.12;
	SPECULAR = 0.6;
	float rand = 0.75 + 0.25 * sin(UV.x * 21.0) * sin(UV.y * 17.0);
	EMISSION = vec3(1.0, 0.46, 0.14) * licht * rand * 2.6;
}
