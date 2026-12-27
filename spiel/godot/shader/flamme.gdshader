// Fire: tongues that stand on what burns, and the sparks over them. One mesh for each kind (bild/src/feuer.rs), all that moves is here.
shader_type spatial;
render_mode unshaded, blend_premul_alpha, cull_disabled, depth_draw_never, shadows_disabled, fog_disabled;
#include "res://natur/wind.gdshaderinc"
global uniform float regen;
uniform sampler2D rausch : filter_linear_mipmap, repeat_enable;
// How strong it burns; how much of wind and rain gets to it; how far it leans with what it sits on instead of standing upright.
instance uniform vec3 lohe = vec3(1., 1., 0.);
// UV: across (-1 to 1) and up. CUSTOM0: a number of its own, height, width, 1 for a spark. UV2.x: which are the last to go out.
varying flat vec2 los;
varying float alter;

void vertex() {
	float nr = CUSTOM0.x, hoch = CUSTOM0.y, breit = CUSTOM0.z;
	float mass = length(MODEL_MATRIX[1].xyz);
	// What stands up the poles comes down with them.
	vec3 o = (MODEL_MATRIX * vec4(VERTEX.x, VERTEX.y * smoothstep(.2, .9, lohe.x), VERTEX.z, 1.)).xyz;
	vec3 auf = normalize(mix(vec3(0., 1., 0.), MODEL_MATRIX[1].xyz / max(mass, .001), lohe.z));
	vec2 zug = wind * lohe.y;
	float kraft = length(zug), nass = regen * lohe.y;
	float fern = distance(o, CAMERA_POSITION_WORLD);
	los = vec2(nr, CUSTOM0.w);
	alter = 0.;
	// From above one still sees them stand up.
	float schau = abs(dot(auf, normalize(CAMERA_POSITION_WORLD - o)));
	vec3 hin = normalize(mix(auf, INV_VIEW_MATRIX[1].xyz, .2 + .55 * schau * schau));
	vec3 quer = cross(hin, CAMERA_POSITION_WORLD - o);
	quer /= max(length(quer), .001);
	if (los.y < .5) {
		// A low fire has fewer tongues, and shorter ones. So has one in the rain.
		float da = smoothstep(0., .45, lohe.x * (1. - .32 * nass) * 1.45 - UV2.x);
		// The wind makes them lean and lash, never beat faster: a clock times a wind that changes would race.
		float t = TIME * 1.2 + nr * 40.;
		float h = hoch * mass * da * (.74 + .17 * sin(t * (4.3 + 3. * nr)) + .15 * sin(t * (9.1 - 2. * nr) + 2.)) * (1. - .12 * nass) * (1. - .1 * kraft);
		float b = breit * mass * (.45 + .55 * da) * step(.01, da);
		o += (hin * UV.y - auf * .06) * h + quer * UV.x * b;
		o.xz += (brise(o.xz) * lohe.y * .42 + vec2(sin(t * 3.1), cos(t * 2.7)) * (.06 + .04 * kraft)) * h * UV.y * UV.y;
		// Towards the eye along the line of sight: it stays where it is seen, and no slope cuts into it.
		o += normalize(CAMERA_POSITION_WORLD - o) * b * .9;
	} else {
		float lang = 1. + 1.3 * nr;
		float t = TIME / lang + nr * 17.3;
		alter = fract(t);
		// Every time another way up.
		vec2 z = fract(sin((floor(t) + nr * 91.) * vec2(12.9898, 78.233)) * 43758.5453);
		float r = max(breit * mass, fern * .0005) * sqrt(1. - alter) * step(z.x, lohe.x * (1. - .85 * nass) * (.35 + .4 * kraft + lohe.x * .4));
		o += auf * hoch * mass * alter * (.7 + z.y);
		o.xz += vec2(sin(alter * 8. + z.x * 40.), cos(alter * 6. + z.y * 40.)) * .16 * hoch * mass * alter + zug * lang * alter * (.25 + .75 * alter);
		o += quer * UV.x * r + hin * (UV.y * 2. - 1.) * r * 1.7;
	}
	VERTEX = (inverse(MODEL_MATRIX) * vec4(o, 1.)).xyz;
}
void fragment() {
	vec3 farbe;
	float a;
	if (los.y < .5) {
		// Torn upwards: broad swells first, small tears in them.
		float grob = texture(rausch, vec2(UV.x * .13 + los.x * 3.1, UV.y * .30 + los.x * 7. - TIME * .52)).r - .5;
		float fein = texture(rausch, vec2(UV.x * .30 + los.x * 5.3, UV.y * .62 - TIME * 1.05)).r - .5;
		float x = abs(UV.x + grob * (.25 + 1.5 * UV.y));
		// Narrow where it licks out of the wood, widest a third up, and a point at the end, never a cut.
		float bauch = .74 * smoothstep(-.18, .34, UV.y) * pow(max(1. - UV.y, 0.), .72);
		float d = bauch - x + fein * 1.1 * UV.y - .9 * smoothstep(.62, 1., UV.y);
		a = smoothstep(0., .2, d) * smoothstep(1., .86, abs(UV.x)) * smoothstep(0., .4, UV.y + grob * .7);
		// Red at the rim, yellow inside, nearly white where it is hottest.
		float heiss = clamp(d * 1.55 + .26 - UV.y * .85 + fein * .75 + grob * .4, 0., 1.);
		farbe = mix(vec3(1.15, .085, .008), vec3(1.75, .45, .030), smoothstep(.04, .34, heiss));
		farbe = mix(farbe, vec3(1.92, .93, .125), smoothstep(.42, 1., heiss));
	} else {
		vec2 q = vec2(UV.x, UV.y * 2. - 1.);
		a = smoothstep(1., .35, dot(q, q));
		farbe = mix(vec3(3., 1.05, .10), vec3(1.8, .25, .02), alter);
	}
	// Under a sky full of rain the whole picture is held brighter, and the fire would turn pale.
	ALBEDO = farbe * mix(vec3(1.), vec3(.82, .56, .45), regen);
	PREMUL_ALPHA_FACTOR = a;
	// It covers a little less than it shines: by day it has a body, by night it glows.
	ALPHA = a * .9;
}
