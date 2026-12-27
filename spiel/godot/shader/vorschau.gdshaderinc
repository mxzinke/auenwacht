// The house in the hand: where its corners are. A field lies on the slope: nine by nine heights over its plot.
uniform float hoehe[81];
uniform vec2 mass = vec2(0.);
vec3 am_hang(vec3 v) {
	if (mass.x <= 0.) return v;
	vec2 p = clamp((v.xz / mass + .5) * 8., vec2(0.), vec2(7.999));
	ivec2 i = ivec2(p);
	vec2 t = p - vec2(i);
	int k = i.y * 9 + i.x;
	v.y += mix(mix(hoehe[k], hoehe[k + 1], t.x), mix(hoehe[k + 9], hoehe[k + 10], t.x), t.y);
	return v;
}
