shader_type canvas_item;
// The bell wakes the pigeons in the tower. They break away, find each other in a turn over the roofs and pass close by.
uniform sampler2D karte : filter_linear, repeat_disable;
uniform vec2 mass = vec2(1440.0, 900.0);
uniform float seiten = 2.3889;
uniform float brenn = 3.0777;
uniform vec3 fahrt = vec3(0.0);
uniform vec3 auge;
uniform mat3 achsen;
/// Seconds since the stroke.
uniform float seit = -1.0;
varying flat float weit;
varying vec2 bei;
varying float seite;
varying flat float drehung;

vec3 weg(float t, vec4 z) {
	float u = t / 6.5;
	// Out of the tower, up and round, and past the eye on the left.
	vec3 a = vec3(4.5, 14.2, -38.0), b = vec3(16.0, 25.0, -26.0), c = vec3(-14.0, 27.0, -6.0), d = vec3(-2.0, 27.5, 44.0);
	float m = 1.0 - u;
	vec3 p = a * m * m * m + b * 3.0 * m * m * u + c * 3.0 * m * u * u + d * u * u * u;
	float auf = smoothstep(0.0, 0.35, u);
	vec3 streu = (z.xyz - 0.5) * vec3(11.0, 5.0, 11.0) * mix(0.18, 1.0, auf);
	streu += vec3(sin(t * 1.7 + z.w * 40.0), 0.6 * sin(t * 2.3 + z.x * 30.0), cos(t * 1.4 + z.y * 50.0)) * 1.1 * auf;
	return p + streu;
}
vec2 bild(vec3 p, out float w) {
	vec3 v = transpose(achsen) * (p - auge) - fahrt;
	w = -v.z;
	return mass * 0.5 + vec2(v.x, -v.y) * brenn / max(w, 0.5) * mass.y * 0.5 * max(1.0, mass.x / mass.y / seiten);
}
void vertex() {
	vec4 z = INSTANCE_CUSTOM;
	float t = seit - z.w * 0.9;
	float w1, w2;
	vec3 p = weg(max(t, 0.0), z);
	vec2 hier = bild(p, w1);
	weit = w1;
	vec2 dort = bild(weg(max(t, 0.0) + 0.08, z), w2);
	vec2 v = dort - hier;
	float l = max(length(v), 0.001);
	vec2 vor = v / l;
	float s = brenn / max(w1, 0.5) * mass.y * 0.5 * max(1.0, mass.x / mass.y / seiten);
	// Hard strokes at first, later now and then a glide.
	float ruhe = smoothstep(1.5, 3.0, t) * smoothstep(0.1, 0.6, sin(t * 1.1 + z.x * 20.0));
	float schlag = mix(sin(t * (27.0 + 6.0 * z.y) + z.z * 6.28), 0.28, ruhe);
	drehung = schlag;
	// VERTEX.x along the body, y across the wing, COLOR.r how far out on it.
	float spanne = abs(VERTEX.y);
	vec2 quer = vec2(-vor.y, vor.x);
	float flach = mix(0.45, 1.0, clamp(l / s * 2.2, 0.0, 1.0));
	vec2 o = vor * VERTEX.x * flach + quer * VERTEX.y * (0.42 + 0.35 * (1.0 - abs(schlag)));
	o.y -= spanne * schlag * 0.85;
	float da = step(0.0, t) * (1.0 - step(6.4, t));
	vec2 punkt = hier + o * s * 1.55 * da;
	seite = UV.x;
	vec3 vp = transpose(achsen) * (p - auge);
	vec2 q = vp.xy / max(-vp.z, 0.5) * brenn;
	bei = vec2(q.x / seiten, -q.y) * 0.5 + 0.5;
	VERTEX = punkt;
}
void fragment() {
	float davor = 14.0 / max(texture(karte, bei).r, 0.02);
	vec3 c = mix(vec3(0.44, 0.45, 0.52), vec3(1.0, 0.90, 0.74), clamp(0.55 + 0.5 * drehung * seite, 0.0, 1.0));
	COLOR = vec4(c * (0.85 + 0.15 * abs(seite)), step(weit, davor + 1.5) * COLOR.a);
}
