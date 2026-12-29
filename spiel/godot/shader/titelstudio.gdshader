shader_type canvas_item;
// Same geometry as werkzeug/studio, in points relative to the centre, at a height of 900.
uniform vec2 mass;
uniform float zeit;
uniform float stand;
uniform vec2 ziel;

float strich(vec2 p, float halb, float dick) {
	return length(vec2(max(0.0, abs(p.x) - halb + dick), p.y)) - dick;
}
void fragment() {
	vec2 p = (UV - 0.5) * 900.0 * vec2(mass.x / mass.y, 1.0);
	float t = zeit;
	float k = smoothstep(0.32, 0.85, t);
	float sprung = smoothstep(1.37, 1.59, t) - smoothstep(1.59, 1.75, t);
	float flug = smoothstep(3.32, 4.77, t);
	float gold = smoothstep(3.25, 3.75, t);
	vec2 ort = mix(vec2(0., -40.0 - 82.0 * k + 78.0 * sprung), ziel, flug);
	ort.x += sin(flug * 3.14159) * 55.0;
	float radius = mix(52.0 - k * 17.0, 3.8, flug);
	float r = length(p - ort);
	float weich = max(0.5 * fwidth(p.y), 0.45);
	// A pool of light opens onto the roofs, spreading beyond the corners of a wide window.
	float auf = smoothstep(3.48, 4.94, t);
	float ende = length(vec2(mass.x / mass.y, 1.0) * 450.0) + length(ziel) + 360.0;
	float gruen = smoothstep(-320., 270., r + 280.0 - auf * ende);
	vec3 grund = vec3(11., 37., 31.) / 255.0;
	grund += k * vec3(0.052, 0.146, 0.101) * exp(-dot(p, p) * 0.0000046);
	float saum = smoothstep(186., 445., p.y) * 0.94;
	saum *= 1. - .86 * exp(-length((p - ziel) * vec2(.014, .011)));
	float a = mix(saum, 1., gruen);
	vec3 c = mix(vec3(0.012, 0.021, 0.055), grund, gruen) * a;

	float zug = smoothstep(3.42, 4.68, t);
	vec2 q = p - vec2(0., 56.0 + 300.0 * zug);
	float halb = 80.0 + 254.0 * k;
	float dick = 8.0 - 4.5 * k - 2.45 * zug;
	float spur = strich(q, halb, dick);
	float deckt = 1.0 - smoothstep(-weich, weich, spur);
	float spitze = halb * (2.0 * stand - 1.0);
	float an = mix(1., 1. - smoothstep(spitze - weich, spitze + weich, q.x), zug);
	vec3 messing = mix(vec3(0.47, 0.35, 0.19), vec3(1., 0.78, 0.37), an);
	vec3 linie = mix(vec3(1.), messing, zug);
	deckt *= mix(1.0, 0.65 + an * 0.35, zug);
	c = mix(c, linie, deckt);
	a = mix(a, 1., deckt);
	if (zug > 0.) {
		// The glint at the tip and two little cut diamonds on the thread.
		vec2 e = abs(q - vec2(spitze, 0.));
		float licht = exp(-length(e * vec2(0.065, 0.20)));
		float schliff = min(e.x + e.y, abs(abs(q.x) - halb - 17.) + abs(q.y) + 1.);
		float stern = (1. - smoothstep(4.5 - weich, 4.5 + weich, schliff)) * zug;
		c = mix(c, vec3(1., .85, .5), stern) + vec3(.55, .28, .065) * licht * zug;
		a = max(a, max(stern, licht * zug));
	}

	float da = 1.0 - smoothstep(4.67, 4.95, t);
	float glanz = gold * da * exp(-max(0., r - radius) / (radius + 14.));
	c += vec3(.75, .32, .06) * glanz;
	a = max(a, glanz);
	float kreis = (1.0 - smoothstep(-weich, weich, r - radius)) * da;
	c = mix(c, mix(vec3(1.), vec3(1., .87, .46), gold), kreis);
	a = mix(a, 1., kreis);
	COLOR = vec4(c / max(a, 0.001), a * COLOR.a);
}
