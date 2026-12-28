// The pennant where guards were sent to, see truppe.rs: flies with the same wind as all the flags of the valley.
shader_type spatial;
render_mode cull_disabled, specular_disabled;
#include "res://natur/luftlicht.gdshaderinc"
#include "fahne.gdshaderinc"
void vertex() {
	wehe(UV.x, UV.y, wind, MODEL_MATRIX, VERTEX, NORMAL);
}
void fragment() {
	// Of one colour, or painted with the arms of whose troop it is.
	vec3 tuch = UV.y>=10. ? fahnenfarbe(UV, vec3(0.))/2.9 : pow(COLOR.rgb, vec3(2.4));
	ALBEDO = tuch;
	ROUGHNESS = .9;
	// Glows a little, so that it is found at night.
	EMISSION = tuch * .5;
	HIMMELSLICHT
}
