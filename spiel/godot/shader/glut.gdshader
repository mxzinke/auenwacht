// Embers: the corner colour is what they are when the bellows blow, black coal when nobody tends them.
shader_type spatial;
render_mode cull_disabled;
stencil_mode write,1;
#include "res://natur/fuge.gdshaderinc"
global uniform float tageslicht;
instance uniform float glut = 1.;
varying vec3 ort;
#include "res://natur/luftlicht.gdshaderinc"
void vertex() {
	ort = VERTEX;
}
void fragment() {
    AO=FUGE;
	// A slow breath runs through the bed, no two pieces in step.
	float zelle = dot(floor(ort * 22.), vec3(1.7, 3.1, 2.3));
	float atem = .72 + .28 * sin(TIME * 2.1 + zelle) * sin(TIME * 5.3 + 1.7 * zelle);
	float rand = pow(abs(dot(NORMAL, VIEW)), .6);
	ALBEDO = mix(vec3(.055, .045, .04), COLOR.rgb * .5, .5 * glut);
	ROUGHNESS = .9;
	SPECULAR = .1;
	EMISSION = COLOR.rgb * COLOR.rgb * glut * atem * mix(.55, 1., rand) * mix(2.6, 3.4, tageslicht);
	IRRADIANCE=himmelslicht(mat3(INV_VIEW_MATRIX)*NORMAL);
	RADIANCE=himmelslicht(mat3(INV_VIEW_MATRIX)*reflect(-VIEW,NORMAL));
}
