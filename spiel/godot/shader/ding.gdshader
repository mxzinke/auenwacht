// Goods and tools. The corner colour is the mean of the painted layer in UV2.x, its alpha the open sky.
shader_type spatial;
render_mode cull_disabled,vertex_lighting,ambient_light_disabled,specular_disabled;
#include "res://natur/kante.gdshaderinc"
uniform sampler2DArray bild : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2DArray relief : filter_linear_mipmap_anisotropic, repeat_enable;
#include "res://natur/schnee.gdshaderinc"
#include "res://natur/stand.gdshaderinc"
// Single things under a canopy.
instance uniform float trocken = 0.;
// A trunk off the ground: 1 and the form of its tree.
instance uniform float holz = 0.;
// Dough that turns into bread.
instance uniform float gebacken = 0.;
// Sheets over goods in the open: how many of them are pulled over.
instance uniform float plane = 0.;
#include "res://natur/wind.gdshaderinc"
// Piles tell whether they lie outside (x) or under a roof (y).
varying flat vec2 lager;
varying flat float lage;
varying flat float baum;

const float RINDE = 1.;
const float LEINEN = 4.;
const float EISEN = 8.;
const float STAHL = 9.;
const float KOHLE = 15.;
const float LICHT = 21.;

#include "res://natur/sonne.gdshaderinc"
void vertex() {
	lage = round(UV2.x);
	lager = INSTANCE_CUSTOM.xy;
	baum = round(max(holz, INSTANCE_CUSTOM.z));
	if (INSTANCE_CUSTOM.w > 0.) {
		// Pulled from one side to the other, each in its turn. The hem flaps where no stone lies.
		float eigen = fract(dot(MODEL_MATRIX[3].xz, vec2(.37, .71)));
		float zug = smoothstep(0., 1., plane * 1.8 - .8 * eigen);
		float lose = lage == LEINEN ? pow(1. - clamp(VERTEX.y, 0., 1.), 2.) : 0.;
		VERTEX.xz += NORMAL.xz * lose * .05 * min(1., length(brise(MODEL_MATRIX[3].xz)) * .5) * sin(TIME * 6.3 + VERTEX.x * 9. + VERTEX.z * 7. + eigen * 40.);
		VERTEX.x = min(VERTEX.x, mix(-.6, .65, zug));
		VERTEX.y *= smoothstep(0., .15, zug);
	}
	SONNENWAERTS
}
void fragment() {
	SEITE
	float metall = 0.;
	vec4 n = texture(relief, vec3(UV, lage));
	vec3 farbe = texture(bild, vec3(UV, lage)).rgb * COLOR.rgb * 2.;
	if (lage == RINDE && baum > 0.) {
		// Grey beech and oak, white birch with dark bands, red-brown pine, grey-brown spruce.
		float hell = dot(farbe, vec3(.5));
		vec3 ton = baum == 3. ? vec3(1.62, 1.58, 1.45) : (baum == 4. ? vec3(1.02, .62, .38) : (baum == 5. ? vec3(.78, .60, .46) : vec3(.74, .62, .48)));
		farbe = mix(farbe, ton * hell * (baum == 3. ? 1.9 : 1.25), .8);
		if (baum == 3.) {
			// White, with dark bands across.
			float zeile = UV.x * 13. + .35 * sin(UV.y * 11.);
			vec4 los = fract(sin(vec4(1., 7.3, 3.1, 5.7) * floor(zeile) * 12.9898) * 43758.547);
			float weit = abs(fract(UV.y - los.x) - .5) / mix(.07, .40, los.y * los.y);
			float hoch = abs(fract(zeile) - .5) / mix(.10, .42, los.z);
			float fleck = step(.38, los.w) * (1. - smoothstep(.82, 1.05, weit * weit + hoch));
			farbe = mix(vec3(.60, .575, .50) * clamp(.62 + hell * 1.4, .7, 1.15), vec3(.055, .05, .045), fleck);
		}
	}
	// First it dries to straw, then the crust gets as brown as the finished loaf.
	farbe *= mix(mix(vec3(1.), vec3(.9, .6, .3), min(gebacken * 2., 1.)), vec3(.62, .26, .085), max(gebacken * 2. - 1., 0.));
	vec3 welt = mat3(INV_VIEW_MATRIX) * NORMAL;
	float weiss = schnee * lager.x * smoothstep(.35, .75, welt.y + .25 * (COLOR.a - .6));
	float naesse = nass * (1. - max(lager.y, trocken)) * (1. - weiss);
	float rau = n.b;
	farbe *= mix(1., .74, naesse);
	rau = mix(rau, rau * .55 + .04, naesse * smoothstep(-.2, .6, welt.y));
	SPECULAR = .3;
	if (lage == EISEN || lage == STAHL) {
		// It has no colour of its own light, only what it mirrors: sun and lamps come from Godot, the sky from below.
		metall = .82;
		farbe *= 1.5;
	}
	ALBEDO = mix(farbe, schneeton(), weiss);
	ROUGHNESS = mix(rau, .8, weiss);
	metall *= 1. - weiss;
	vec3 flach = NORMAL;
	NORMAL = erhaben(NORMAL, TANGENT, BINORMAL, n.rg, 1. - .7 * weiss);
	if (lage == LICHT) {
		EMISSION = COLOR.rgb * (.15 + 1.9 * (1. - tageslicht)) * (.55 + .45 * abs(dot(NORMAL, VIEW)));
	}
	KANTEN(NORMAL,flach)
	AO = min(FUGE, COLOR.a);
	AO_LIGHT_AFFECT = .35;
	vec3 r = mat3(INV_VIEW_MATRIX) * reflect(-VIEW, NORMAL);
	vec3 spiegelt = himmelslicht(r).rgb;
	// A bright sky above a dark horizon, not the soft mean of both.
	if (metall > 0.) {
		spiegelt *= mix(1., .34 + .95 * smoothstep(-.12, .62, r.y) + .3 * smoothstep(.05, -.75, r.y), 1. - smoothstep(.2, .9, ROUGHNESS));
		spiegelt += .5 * lampenlicht((INV_VIEW_MATRIX * vec4(VERTEX, 1.)).xyz, r);
	}
	BELICHTE_BLANK(metall,spiegelt)
}
