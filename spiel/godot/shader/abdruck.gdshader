// Prints of feet and wheels, thousands in one draw: each multiplies what lies under it by the light and shade of a dent. See abdruck.rs.
shader_type spatial;
render_mode unshaded, blend_mul, cull_disabled, depth_test_disabled, depth_draw_never, shadows_disabled, fog_disabled;
#include "res://natur/fuge.gdshaderinc"
global uniform sampler2D vorabtiefe : repeat_disable, filter_nearest;
#include "res://natur/stand.gdshaderinc"
// Depth, a quarter is even ground. All soles side by side.
uniform sampler2D bild : filter_linear_mipmap, repeat_disable;
uniform float arten = 5.;
// What time and weather have taken so far, from snow and from earth.
uniform vec2 zehrt = vec2(0.);
// The one to be overwritten next, below zero: none yet.
uniform float dran = -1.;
uniform float ring = 8192.;
// Metres over which a rut fades at both ends into the next piece.
uniform float naht = .07;
const float WEIT = 85.;
varying flat mat4 hinein;
varying flat vec4 was;
varying flat vec2 sonne;
// Points of the picture to a metre.
varying flat float dicht;
void vertex() {
	was = INSTANCE_CUSTOM;
	float bleibt = 1. - ((was.w < .5 ? zehrt.x : zehrt.y) - was.x);
	// The oldest go softly before a new one takes their place.
	float da = clamp(bleibt * 2.2, 0., 1.);
	if (dran >= 0.) da *= min(1., mod(was.y - dran + ring, ring) / (ring * .15));
	da *= was.w < .5 ? smoothstep(.25, .6, schnee) : smoothstep(.10, .34, nass) * (1. - schnee);
	da *= 1. - smoothstep(WEIT * .7, WEIT, distance(MODEL_MATRIX[3].xyz, CAMERA_POSITION_WORLD));
	was.x = da;
	VERTEX = da > .01 ? VERTEX * 1.2 : vec3(0.);
	hinein = inverse(MODEL_MATRIX);
	dicht = 128. / length(MODEL_MATRIX[2].xyz);
	// One centimetre towards the sun, seen from the print.
	vec3 s = (hinein * vec4(sonnenlicht, 0.)).xyz;
	sonne = s.xz * .016 / max(length(sonnenlicht.xz), .2);
}
float tief(vec2 p, float stufe) {
	// Never over the edge into the next sole.
	p = clamp(p + .5, vec2(.02, .01), vec2(.98, .99));
	return textureLod(bild, vec2((p.x + was.z) / arten, p.y), stufe).r - .25;
}
void fragment() {
	if (!DABEI) discard;
	vec4 q = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2. - 1., textureLod(vorabtiefe, SCREEN_UV, 0.).r, 1.);
	vec3 p = (hinein * (INV_VIEW_MATRIX * vec4(q.xyz / q.w, 1.))).xyz;
	if (max(abs(p.x), max(abs(p.y), abs(p.z))) > .5) discard;
	float stufe = clamp(log2(-q.z / q.w * 2. / (PROJECTION_MATRIX[1][1] * VIEWPORT_SIZE.y) * dicht), 0., 3.);
	float t = tief(p.xz, stufe);
	// Where the ground is higher towards the sun lies shade, the far wall catches the light.
	float wand = t - tief(p.xz + sonne, stufe);
	float klar = mix(.35, 1., tageslicht) * (1. - .6 * regen);
	float schatten = clamp(wand * 1.7, 0., 1.) * klar, licht = clamp(-wand * 1.7, 0., 1.) * klar;
	float boden = clamp(t * 1.33, 0., 1.);
	vec3 c = was.w < .5
		? mix(vec3(1.), vec3(.54, .64, .80), boden) * mix(vec3(1.), vec3(.46, .56, .75), schatten) * (1. + .30 * licht)
		: mix(vec3(1.), vec3(.54, .50, .48), boden) * mix(vec3(1.), vec3(.50, .48, .48), schatten) * (1. + .55 * licht + .25 * max(-t * 4., 0.));
	float da = was.z < 3.5 ? was.x : was.x * min(1., (.5 - abs(p.z)) * 128. / (dicht * naht));
	ALBEDO = mix(vec3(1.), c, da);
}
