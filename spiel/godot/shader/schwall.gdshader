shader_type spatial;
render_mode cull_disabled, depth_draw_never, shadows_disabled;
// A bucket of water, all of it in closed form: a sheet that tears, drops around it, and what
// splashes off whoever stands in the way or off the ground.
// UV: across and along the gush. UV2: corner of a drop. COLOR: four random numbers.
// CUSTOM0.x: 0 sheet, 1 drop, 2 splash.
instance uniform float zeit = 0.0;
// Distance of the one it hits; how the ground rises ahead.
instance uniform float wand = 9.0;
instance uniform float steigt = 0.0;
// How hard it is thrown: less when the other one lies at the feet.
instance uniform float schwung = 1.0;
// Thrown up at a burning roof: so much faster upwards.
instance uniform float hoch = 0.0;
varying float riss;
varying flat float art;
varying vec2 ecke;

const vec3 RAND = vec3(-0.25, 0.86, 0.5);
const float DAUER = 0.2;

float korn(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float rausch(vec2 p) {
	vec2 i = floor(p), f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(korn(i), korn(i + vec2(1, 0)), f.x), mix(korn(i + vec2(0, 1)), korn(i + vec2(1, 1)), f.x), f.y);
}
vec3 wurf(vec2 u, vec4 z, float streu) {
	float quer = u.x - 0.5;
	return vec3(0.55 + quer * 1.25 + (z.x - 0.5) * streu,
		1.75 - 0.75 * u.y - 1.1 * quer * quer + (z.y - 0.5) * streu + hoch,
		(3.5 - 1.5 * u.y - 1.4 * quer * quer + (z.z - 0.5) * streu) * schwung);
}
vec3 bahn(vec2 u, vec4 z, float streu, float t) {
	vec3 p = RAND + vec3((u.x - 0.5) * 0.26, -0.07 * (1.0 - 4.0 * (u.x - 0.5) * (u.x - 0.5)), 0.0);
	return p + wurf(u, z, streu) * t - vec3(0, 4.9 * t * t, 0);
}
#include "res://natur/luftlicht.gdshaderinc"
void vertex() {
	art = CUSTOM0.x;
	ecke = UV2;
	float t = max(zeit - UV.y * DAUER, 0.0);
	float da = step(0.0001, t);
	if (art < 0.5) {
		vec3 p = bahn(UV, vec4(0.5), 0.0, t);
		// The sheet waves and stops at the one it meets.
		p.y += 0.035 * sin(UV.x * 9.0 + UV.y * 7.0 + COLOR.w * 6.0) * min(t * 5.0, 1.0);
		p.z = min(p.z, wand - 0.02 * COLOR.x);
		vec3 q = bahn(UV + vec2(0.02, 0), vec4(0.5), 0.0, t) - bahn(UV, vec4(0.5), 0.0, t);
		vec3 l = -wurf(UV, vec4(0.5), 0.0) + vec3(0, 9.8 * t, 0);
		NORMAL = normalize(cross(q, l) + 0.0001 * vec3(0, 1, 0));
		VERTEX = p;
		riss = t * 2.5 / (1.0 + 0.16 * hoch) + 0.35 * abs(UV.x - 0.5) + step(wand - 0.03, p.z) * 0.6 + (1.0 - da) * 9.0;
	} else {
		vec3 p, v;
		float streu = art < 1.5 ? 1.3 : 0.7;
		vec3 v0 = wurf(UV, COLOR, streu);
		float boden;
		float gross = mix(0.0045, 0.0125, COLOR.w * COLOR.w) * (1.0 + 0.22 * hoch);
		float tw = (wand - RAND.z) / v0.z;
		// When it comes down to the ground.
		float tb = (v0.y + sqrt(v0.y * v0.y + 19.6 * (RAND.y - steigt * 1.6))) / 9.8;
		if (art < 1.5) {
			if (t < tw) {
				p = bahn(UV, COLOR, streu, t);
				v = v0 - vec3(0, 9.8 * t, 0);
			} else {
				float n = t - tw;
				v = vec3((COLOR.y - 0.5) * 2.6, COLOR.z * 1.5 - 0.3, -0.25 - 0.9 * COLOR.x);
				p = bahn(UV, COLOR, streu, tw) + v * n - vec3(0, 4.9 * n * n, 0);
				v.y -= 9.8 * n;
			}
			da *= step(steigt * p.z, p.y);
		} else {
			// Off the ground, where the gush came down.
			float an = min(tb, tw < tb ? tw + 0.22 : tb);
			float n = t - an;
			vec3 o = tw < tb ? vec3(RAND.x + v0.x * tw + (COLOR.y - 0.5) * 0.5, 0.0, wand - 0.35 * COLOR.x) : bahn(UV, COLOR, streu, tb);
			o.y = steigt * o.z + 0.01;
			v = vec3((COLOR.y - 0.5) * 1.6, 0.7 + 1.1 * COLOR.z, (COLOR.x - 0.4) * 1.5);
			p = o + v * n - vec3(0, 4.9 * n * n, 0);
			v.y -= 9.8 * n;
			gross *= 0.75;
			da *= step(0.0, n) * step(o.y - 0.01, p.y);
		}
		// Drawn out along the flight, the broad side to the eye.
		vec3 auge = (inverse(MODEL_MATRIX) * vec4(CAMERA_POSITION_WORLD, 1.0)).xyz;
		vec3 lang = normalize(v);
		vec3 sicht = normalize(auge - p);
		vec3 breit = normalize(cross(lang, sicht) + 0.0001);
		float zug = 1.0 + 0.45 * length(v);
		VERTEX = p + (breit * ecke.x + lang * ecke.y * zug) * gross * da;
		NORMAL = sicht;
		riss = 0.0;
	}
}
void fragment() {
	vec3 n = normalize(NORMAL);
	float a;
	if (art < 0.5) {
		float r = 0.62 * rausch(vec2(UV.x * 7.0, UV.y * 9.0)) + 0.38 * rausch(vec2(UV.x * 21.0 + 3.0, UV.y * 17.0));
		float rand = r - riss + 0.32;
		if (rand < 0.0) discard;
		// The rim of a tear is a thick bead of water.
		float saum = 1.0 - smoothstep(0.0, 0.09, rand);
		vec2 h = vec2(dFdx(r), dFdy(r));
		n = normalize(n - vec3(h * 5.0, 0.0));
		float streif = pow(1.0 - abs(dot(n, VIEW)), 3.0);
		ALBEDO = mix(vec3(0.20, 0.31, 0.36), vec3(0.62, 0.74, 0.78), max(saum * 0.75, streif));
		a = 0.36 + 0.42 * saum + 0.3 * streif;
	} else {
		float d = dot(ecke, ecke);
		if (d > 1.0) discard;
		n = normalize(vec3(ecke.x, -ecke.y, 0.7));
		ALBEDO = mix(vec3(0.46, 0.56, 0.6), vec3(0.2, 0.29, 0.33), smoothstep(0.1, 0.9, 1.0 - d));
		a = 0.62 * smoothstep(1.0, 0.5, d);
	}
	NORMAL = n;
	ROUGHNESS = 0.08;
	SPECULAR = 0.6;
	ALPHA = a;
	HIMMELSLICHT
	SPIEGELLICHT
}
