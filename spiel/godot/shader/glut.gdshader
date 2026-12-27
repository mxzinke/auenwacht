// Embers: the corner colour is what they glow in when the bellows blow, black coal when nobody tends them.
shader_type spatial;
render_mode cull_disabled;
#include "res://natur/fuge.gdshaderinc"
#include "res://natur/stand.gdshaderinc"
instance uniform float glut = 1.;
varying vec3 ort;
varying vec3 seite;
#include "res://natur/luftlicht.gdshaderinc"
void vertex() {
	ort = VERTEX;
	seite = NORMAL;
}
void fragment() {
	AO=FUGE;
	// A slow breath runs through the bed, no two pieces in step.
	float zelle = dot(floor(ort * 22.), vec3(1.7, 3.1, 2.3));
	float atem = .78 + .22 * sin(TIME * 2.1 + zelle) * sin(TIME * 5.3 + 1.7 * zelle);
	// It glows from below and in the cracks. What looks up has cooled and wears a skin of ash, in patches.
	float fleck = .5 + .5 * sin(ort.x * 173. + 2.1 * sin(ort.z * 131.)) * sin(ort.z * 151. + 1.7 * sin(ort.x * 119.));
	float kruste = smoothstep(.25, .85, seite.y) * smoothstep(.15, .75, fleck + .35 - .3 * glut);
	float tief = 1. - smoothstep(.015, .085, ort.y);
	float heiss = glut * atem * mix(1., .16, kruste) * (1. + .5 * tief);
	ALBEDO = mix(vec3(.050, .044, .042), vec3(.11, .10, .095), kruste * .5 * smoothstep(.2, .7, COLOR.r) * min(1., glut * 1.6));
	ROUGHNESS = .9;
	SPECULAR = .1;
	// Dying it does not only get darker but redder. No blue in it: the tone curve would make that pink.
	vec3 ton = mix(vec3(.55, .010, 0.), vec3(1., .33, .0), smoothstep(.12, 1., heiss * (.25 + 1.3 * COLOR.g)));
	EMISSION = ton * heiss * COLOR.r * mix(.75, 1., tageslicht);
	HIMMELSLICHT
	SPIEGELLICHT
}
