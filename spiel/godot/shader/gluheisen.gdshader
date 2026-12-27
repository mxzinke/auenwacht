// The iron in the tongs of the smith: `hitze` 0 is cold and grey, 1 is as hot as the fire makes it.
shader_type spatial;
render_mode cull_disabled;
#include "res://natur/fuge.gdshaderinc"
#include "res://natur/stand.gdshaderinc"
instance uniform float hitze = 1.;
varying vec3 ort;
#include "res://natur/luftlicht.gdshaderinc"
void vertex() {
	ort = VERTEX;
}
void fragment() {
	AO=FUGE;
	// Scale on it, dark flakes that spring off under the hammer.
	float fleck = .5 + .25 * sin(ort.x * 210. + 3. * sin(ort.z * 160.)) + .25 * sin(ort.z * 330. + 2.5 * sin(ort.x * 95.) + ort.y * 240.);
	// The jaws draw the heat out of the end they hold.
	float h = hitze * mix(.72, 1., smoothstep(.0, -.10, ort.x));
	h *= 1. - .30 * smoothstep(.62, .85, fleck) * (1.25 - h);
	ALBEDO = mix(vec3(.17, .165, .17), vec3(.075, .06, .055), smoothstep(.02, .4, hitze)) * (.8 + .4 * fleck);
	METALLIC = .5;
	ROUGHNESS = .55;
	// Dark red, orange, yellow: the colours a smith reads.
	vec3 ton = mix(vec3(.50, .008, .0), vec3(.9, .06, .003), smoothstep(.15, .5, h));
	ton = mix(ton, vec3(1., .19, .012), smoothstep(.45, .8, h));
	ton = mix(ton, vec3(1., .36, .05), smoothstep(.78, 1., h));
	EMISSION = ton * smoothstep(.05, .55, h) * mix(.35, 1., h) * mix(1.3, 1.8, tageslicht);
	HIMMELSLICHT
	SPIEGELLICHT
}
