// Goods and tools. The corner colour is the mean of the painted layer in UV2.x, its alpha the open sky.
shader_type spatial;
render_mode cull_disabled;
#include "res://natur/fuge.gdshaderinc"
uniform sampler2DArray bild : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2DArray relief : filter_linear_mipmap_anisotropic, repeat_enable;
global uniform float schnee;
global uniform float nass;
global uniform float tageslicht;
global uniform vec3 sonnenlicht;
// Single things under a canopy.
instance uniform float trocken = 0.;
// A trunk off the ground: 1 and the form of its tree.
instance uniform float holz = 0.;
// Dough that turns into bread.
instance uniform float gebacken = 0.;
// Piles tell whether they lie outside (x) or under a roof (y).
varying flat vec2 lager;
varying flat float lage;
varying flat float baum;

const float RINDE = 1.;
const float EISEN = 8.;
const float STAHL = 9.;
const float KOHLE = 15.;
const float LICHT = 21.;

#include "res://natur/luftlicht.gdshaderinc"
void vertex() {
	lage = round(UV2.x);
	lager = INSTANCE_CUSTOM.xy;
	baum = round(max(holz, INSTANCE_CUSTOM.z));
}
void fragment() {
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
	farbe *= mix(vec3(1.), vec3(.86, .52, .24), gebacken);
	NORMAL_MAP = vec3(n.rg, 1.);
	vec3 welt = mat3(INV_VIEW_MATRIX) * NORMAL;
	float weiss = schnee * lager.x * smoothstep(.35, .75, welt.y + .25 * (COLOR.a - .6));
	float naesse = nass * (1. - max(lager.y, trocken)) * (1. - weiss);
	float rau = n.b;
	farbe *= mix(1., .74, naesse);
	rau = mix(rau, rau * .55 + .04, naesse * smoothstep(-.2, .6, welt.y));
	SPECULAR = .3;
	if (lage == EISEN || lage == STAHL) {
		// Metal mirrors a bright sky above a dark horizon, dulled by its roughness.
		vec2 beule = n.rg * 2. - 1.;
		vec3 norm = normalize(NORMAL + TANGENT * beule.x + BINORMAL * beule.y);
		vec3 r = mat3(INV_VIEW_MATRIX) * reflect(-VIEW, norm);
		float blank = 1. - smoothstep(.2, .75, rau);
		float himmel = smoothstep(-.12, .62, r.y);
		float boden = smoothstep(.05, -.75, r.y);
		float glanz = pow(max(dot(r, sonnenlicht), 0.), mix(9., 42., blank)) * tageslicht;
		farbe *= mix(1., .34 + .82 * himmel + .3 * boden, .35 + .65 * blank);
		farbe += glanz * COLOR.a * mix(.1, .62, blank) * vec3(.95, .87, .72);
		SPECULAR = .5;
	}
	ALBEDO = mix(farbe, vec3(.82, .87, .93), weiss);
	ROUGHNESS = mix(rau, .8, weiss);
	NORMAL_MAP_DEPTH = 1. - .7 * weiss;
	if (lage == LICHT) {
		EMISSION = COLOR.rgb * (.15 + 1.9 * (1. - tageslicht)) * (.55 + .45 * abs(dot(NORMAL, VIEW)));
	}
	vec3 rand=fugenwert(SCREEN_UV,VIEWPORT_SIZE);
	KANTEN(rand,normalize(NORMAL+(TANGENT*(n.r*2.-1.)+BINORMAL*(n.g*2.-1.))*NORMAL_MAP_DEPTH),NORMAL)
	AO = min(rand.x, COLOR.a);
	AO_LIGHT_AFFECT = .45;
	IRRADIANCE=himmelslicht(mat3(INV_VIEW_MATRIX)*NORMAL);
	RADIANCE=himmelslicht(mat3(INV_VIEW_MATRIX)*reflect(-VIEW,NORMAL));
}
