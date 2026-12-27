// What the hand draws on the ground: lines, veils and tinted places, see zeichen.rs. UV2: half the width and which of the five it is.
shader_type spatial;
render_mode unshaded, depth_draw_never, cull_disabled, shadows_disabled, fog_disabled;
#include "res://natur/stand.gdshaderinc"
const float LINIE = 0., FLECK = 1., SPERRE = 2., SCHLEIER = 3., HOF = 4.;
varying flat float sorte;
varying float quer;
varying float halb;
varying float saum;
varying vec3 ort;
void vertex() {
	sorte = round(UV2.y);
	float weit = max(-(MODELVIEW_MATRIX * vec4(VERTEX, 1.)).z, .1);
	halb = UV2.x;
	if (sorte == LINIE) {
		// From afar a line stays as wide as a stroke of the pen. NORMAL leads out to its own side, up and down with the slope.
		float strich = weit / abs(PROJECTION_MATRIX[1][1]);
		halb = max(halb, strich * .0030);
		saum = max(.035, strich * .0030);
		quer = UV.x * (halb + saum);
		VERTEX += NORMAL * (halb + saum - UV2.x);
	}
	ort = VERTEX;
	vec4 v = MODELVIEW_MATRIX * vec4(VERTEX, 1.);
	POSITION = PROJECTION_MATRIX * v;
	if (sorte != SCHLEIER) {
		// It lies on stalks, stones and ruts, not in them: compared as if it were a little nearer. Whatever stands up still hides it.
		float l = max(length(v.xyz), .1);
		vec4 n = PROJECTION_MATRIX * vec4(v.xyz * (1. - min(.24 + .004 * l, .3 * l) / l), 1.);
		POSITION.z = n.z / n.w * POSITION.w;
	}
}
void fragment() {
	vec3 farbe = COLOR.rgb;
	float a = COLOR.a;
	if (sorte == LINIE) {
		// A dark seam on both sides: gold on sand and green on grass, and all of them on snow, are told by it.
		float d = abs(quer), w = max(fwidth(quer), .0001);
		float kern = 1. - smoothstep(halb - w * .5, halb + w * .5, d);
		farbe = mix(farbe * .03, farbe, kern);
		a *= mix(.8 * (1. - smoothstep(halb + saum * .4, halb + saum, d)), 1., kern);
	} else if (sorte == HOF) {
		a *= smoothstep(0., 1., UV.x);
	} else if (sorte == FLECK || sorte == SPERRE) {
		// UV.x: how far it is to the edge. Dense there, clear in the middle, where one wants to see the ground.
		a *= mix(.5, 1., exp(-1.1 * UV.x));
		if (sorte == SPERRE) {
			// Hatched where nothing may stand, so that it needs no eye for red and green.
			float s = (ort.x - ort.z) * .62, w = fwidth(s);
			a *= mix(.35, 1., mix(smoothstep(.25 - w, .25 + w, abs(fract(s) - .5)), .5, smoothstep(.3, .8, w)));
		}
	}
	// At night the eye is wide open, in the rain half.
	ALBEDO = farbe * mix(.6, mix(1.9, 1.2, regen), tageslicht);
	ALPHA = a;
}
