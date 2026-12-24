shader_type spatial;
uniform sampler2D bild : source_color, hint_default_white, filter_linear_mipmap_anisotropic;
uniform bool wasser = false;
varying vec3 ort;

float streu(vec2 p) {
	vec2 q = fract(p * vec2(0.1031, 0.1130));
	vec2 r = q + dot(q, q.yx + 33.33);
	return fract((r.x + r.y) * r.x * 7.13);
}
float rauschen(vec2 p) {
	vec2 i = floor(p);
	vec2 f = p - i;
	vec2 u = f * f * (3.0 - 2.0 * f);
	return mix(mix(streu(i), streu(i + vec2(1.0, 0.0)), u.x), mix(streu(i + vec2(0.0, 1.0)), streu(i + vec2(1.0, 1.0)), u.x), u.y);
}
float wellen(vec2 p, float t) {
	return 0.5 * rauschen(p * 1.7 + vec2(t * 0.35, t * 0.21))
		+ 0.3 * rauschen(p * 4.1 - vec2(t * 0.42, -t * 0.3))
		+ 0.2 * rauschen(p * 9.3 + vec2(-t * 0.6, t * 0.5));
}
void vertex() {
	ort = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}
void fragment() {
	vec2 p = ort.xz;
	float fern = length(VERTEX);
	if (wasser) {
		float e = 0.06;
		float h = wellen(p, TIME);
		float dx = wellen(p + vec2(e, 0.0), TIME) - h;
		float dz = wellen(p + vec2(0.0, e), TIME) - h;
		float k = 0.55 / (1.0 + fern * 0.05);
		NORMAL = normalize((VIEW_MATRIX * vec4(normalize(vec3(-dx * k / e * 0.35, 1.0, -dz * k / e * 0.35)), 0.0)).xyz);
		ALBEDO = vec3(0.012, 0.06, 0.07);
		ROUGHNESS = 0.09;
		SPECULAR = 0.35;
	} else {
		float nah = 1.0 - smoothstep(12.0, 45.0, fern);
		float korn = rauschen(p * 23.0) * 0.5 + rauschen(p * 61.0) * 0.5;
		float breit = rauschen(p * 3.1);
		ALBEDO = texture(bild, UV).rgb * (1.0 + (korn - 0.5) * 0.42 * nah + (breit - 0.5) * 0.16);
		float e = 0.012;
		float h0 = rauschen(p * 23.0);
		float gx = rauschen((p + vec2(e, 0.0)) * 23.0) - h0;
		float gz = rauschen((p + vec2(0.0, e)) * 23.0) - h0;
		NORMAL = normalize(NORMAL - (VIEW_MATRIX * vec4(gx, 0.0, gz, 0.0)).xyz * 0.9 * nah);
		ROUGHNESS = 0.95;
		SPECULAR = 0.15;
	}
}
