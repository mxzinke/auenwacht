// Goods and tools. The corner colour is the mean of the painted layer in UV2.x, its alpha the open sky.
shader_type spatial;
render_mode cull_disabled;
uniform sampler2DArray bild : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2DArray relief : filter_linear_mipmap_anisotropic, repeat_enable;
global uniform float schnee;
global uniform float nass;
global uniform float tageslicht;
global uniform vec3 sonnenlicht;
// Single things under a canopy.
instance uniform float trocken = 0.;
// Piles tell whether they lie outside (x) or under a roof (y).
varying flat vec2 lager;
varying flat float lage;

const float EISEN = 8.;
const float STAHL = 9.;
const float KOHLE = 15.;
const float LICHT = 21.;

void vertex() {
	lage = round(UV2.x);
	lager = INSTANCE_CUSTOM.xy;
}
void fragment() {
	vec4 n = texture(relief, vec3(UV, lage));
	vec3 farbe = texture(bild, vec3(UV, lage)).rgb * COLOR.rgb * 2.;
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
	AO = COLOR.a;
	AO_LIGHT_AFFECT = .45;
}
