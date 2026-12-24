uniform float staerke = 0.1;
uniform float hoehe = 3.0;

vec3 beuge(vec3 p, vec3 fuss, float y) {
	float h = clamp(y / hoehe, 0.0, 1.0);
	float welle = dot(fuss.xz, vec2(0.254, 0.107)) - TIME * 0.9;
	float boe = 0.55 + 0.45 * sin(welle) * sin(welle * 0.37 + 1.7);
	float flattern = sin(TIME * 3.1 + dot(p, vec3(3.7, 2.9, 4.3))) * 0.18;
	float weg = staerke * h * h * boe * (0.7 + 0.3 * sin(welle * 3.0) + flattern);
	return p + vec3(weg, -weg * 0.12, weg * 0.35);
}
