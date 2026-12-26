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
varying float weit;
varying vec2 bei;
varying float seite;
varying float drehung;

// Out of the tower to the right, round over the market and past the eye on the left, always where it looks.
const vec3 BAHN[8] = vec3[](vec3(0.0, 11.0, -44.0), vec3(4.5, 14.2, -38.0), vec3(13.5, 17.5, -25.0), vec3(18.5, 14.5, -2.0), vec3(8.5, 14.5, 12.0), vec3(5.0, 15.5, 28.0), vec3(13.0, 19.0, 45.0), vec3(26.0, 24.0, 62.0));
vec3 weg(float t, vec4 z) {
	float u = clamp(t / 1.18, 0.0, 4.999);
	int i = int(u);
	float f = u - float(i);
	vec3 a = BAHN[i], b = BAHN[i + 1], c = BAHN[i + 2], d = BAHN[i + 3];
	vec3 p = 0.5 * (2.0 * b + (c - a) * f + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f + (3.0 * b - a - 3.0 * c + d) * f * f * f);
	float auf = smoothstep(0.0, 1.6, t);
	vec3 streu = (z.xyz - 0.5) * vec3(11.0, 5.5, 11.0) * mix(0.2, 1.0, auf);
	streu += vec3(sin(t * 1.7 + z.w * 40.0), 0.6 * sin(t * 2.3 + z.x * 30.0), cos(t * 1.4 + z.y * 50.0)) * 1.0 * auf;
	return p + streu;
}
void vertex() {
	vec4 z = INSTANCE_CUSTOM;
	float t = seit - z.w * 1.3;
	vec3 p = weg(max(t, 0.0), z);
	vec3 nach = weg(max(t, 0.0) + 0.1, z) - p, davor = p - weg(max(t, 0.0) - 0.1, z);
	vec3 vor = normalize(nach + vec3(0.001));
	// They lean into the turn.
	vec3 quer = normalize(cross(vor, vec3(0.0, 1.0, 0.0)));
	vec3 hoch = normalize(cross(quer, vor) + quer * clamp(dot(nach - davor, quer) * 2.5, -0.9, 0.9));
	quer = normalize(cross(vor, hoch));
	// Hard strokes at first, later now and then a glide.
	float ruhe = smoothstep(1.5, 3.0, t) * smoothstep(0.1, 0.6, sin(t * 1.1 + z.x * 20.0));
	float schlag = mix(sin(t * (24.0 + 6.0 * z.y) + z.z * 6.28), 0.22, ruhe) * 0.95 + 0.12;
	float da = step(0.0, t) * (1.0 - step(5.85, t));
	// VERTEX.x along the body, y across the wing. The tip lags behind the elbow.
	float aussen = max(abs(VERTEX.y) - 0.08, 0.0);
	float w = schlag * (1.0 - 0.25 * aussen);
	vec3 o = vor * VERTEX.x + quer * sign(VERTEX.y) * (min(abs(VERTEX.y), 0.08) + aussen * cos(w)) + hoch * aussen * sin(w);
	p += o * 1.25 * da;
	vec3 v = transpose(achsen) * (p - auge);
	vec2 q = v.xy / max(-v.z, 0.5) * brenn;
	bei = vec2(q.x / seiten, -q.y) * 0.5 + 0.5;
	v -= fahrt;
	weit = -v.z;
	VERTEX = mass * 0.5 + vec2(v.x, -v.y) * brenn / max(-v.z, 0.5) * mass.y * 0.5 * max(1.0, mass.x / mass.y / seiten);
	seite = UV.x;
	// How the wing lies to the sun.
	vec3 n = normalize(hoch * cos(w) - quer * sign(UV.x + 0.0001) * sin(w) * abs(UV.x));
	drehung = clamp(dot(n, normalize(vec3(0.75, 0.55, 0.35))), 0.0, 1.0);
}
void fragment() {
	float davor = 14.0 / max(texture(karte, bei).r, 0.02);
	vec3 c = mix(vec3(0.40, 0.41, 0.50), vec3(1.0, 0.93, 0.80), smoothstep(0.15, 0.8, drehung));
	COLOR = vec4(c * mix(0.92, 1.0, abs(seite)), step(weit, davor + 1.5) * COLOR.a);
}
