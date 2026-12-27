#[versions]
sammeln = "#define SAMMELN";
sammeln_ungeglaettet = "#define SAMMELN\n#define EINFACH";
weich = "#define WEICH";
mischen = "#define MISCHEN";
mischen_ungeglaettet = "#define MISCHEN\n#define EINFACH";

#[compute]
#version 450
#VERSION_DEFINES
// What lies far away softens, as in a model village: the six-cornered blur of Godot, reckoned only for the upper rows of the
// picture that are far enough away, and with as many looks as a circle of three points needs. See linse.rs.
layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;
layout(push_constant, std430) uniform Wie {
	ivec2 gross;
	int zeilen;
	float gross_weich;
	float ab;
	float bis;
	float nah;
	float fern;
	float vorn;
} wie;
#ifdef WEICH
layout(set = 0, binding = 0) uniform sampler2D bild;
layout(rgba16f, set = 0, binding = 1) uniform restrict writeonly image2D hin;
#else
layout(set = 0, binding = 0) uniform sampler2D bild;
#ifdef EINFACH
layout(set = 0, binding = 2) uniform sampler2D tiefe;
#else
layout(set = 0, binding = 2) uniform sampler2DMS tiefe;
#endif
#ifdef SAMMELN
layout(rgba16f, set = 0, binding = 1) uniform restrict writeonly image2D hin;
#else
layout(rgba16f, set = 0, binding = 1) uniform restrict image2D hin;
#endif
// How many points wide it is softened here.
float weite(float d) {
	float m = wie.nah * wie.fern / (wie.nah + d * (wie.fern - wie.nah));
	return max(smoothstep(wie.ab, wie.bis, m), wie.vorn > 0. ? 1. - smoothstep(wie.vorn * .35, wie.vorn, m) : 0.) * wie.gross_weich;
}
float weite_bei(ivec2 p) {
#ifdef EINFACH
	return weite(texelFetch(tiefe, p, 0).r);
#else
	float d = texelFetch(tiefe, p, 0).r;
	for (int i = 1; i < textureSamples(tiefe); i++) d += texelFetch(tiefe, p, i).r;
	return weite(d / float(textureSamples(tiefe)));
#endif
}
#endif

void main() {
	ivec2 p = ivec2(gl_GlobalInvocationID.xy);
#ifdef SAMMELN
	ivec2 halb = wie.gross / 2;
	if (p.x >= halb.x || p.y >= halb.y) return;
	vec3 f = textureLod(bild, vec2(p * 2 + 1) / vec2(wie.gross), 0.).rgb;
	ivec2 q = p * 2;
	imageStore(hin, p, vec4(f, .25 * (weite_bei(q) + weite_bei(q + ivec2(1, 0)) + weite_bei(q + ivec2(0, 1)) + weite_bei(q + ivec2(1, 1)))));
#endif
#ifdef WEICH
	ivec2 halb = wie.gross / 2;
	if (p.x >= halb.x || p.y >= halb.y) return;
	vec2 uv = (vec2(p) + .5) / vec2(halb);
	vec4 hier = textureLod(bild, uv, 0.);
	if (hier.a <= 0.) {
		imageStore(hin, p, hier);
		return;
	}
	// Two leaning squares that share the upright line in the middle. The darker of the two gives the six corners.
	float r = wie.gross_weich * .355;
	vec4 summe[3] = vec4[3](hier, vec4(0.), vec4(0.));
	for (int s = 0; s < 3; s++) {
		vec2 quer = vec2(s == 0 ? 0. : s == 1 ? .866 : -.866, s == 0 ? 0. : .5) * r;
		for (int i = -1; i <= 1; i++) for (int k = -1; k <= 1; k++) {
			if (s == 0 ? i != 0 || k == 0 : i == 0) continue;
			vec4 da = textureLod(bild, uv + (quer * float(i) + vec2(0., r * float(k))) / vec2(halb), 0.);
			// What is sharp does not run into what is soft.
			summe[s] += mix(hier, da, smoothstep(r - .5, r + .5, min(da.a, hier.a)));
		}
	}
	vec4 eins = (summe[0] + summe[1]) / 9., zwei = (summe[0] + summe[2]) / 9.;
	imageStore(hin, p, vec4(min(eins.rgb, zwei.rgb), .5 * (eins.a + zwei.a)));
#endif
#ifdef MISCHEN
	if (p.x >= wie.gross.x || p.y >= wie.gross.y) return;
	float w = min(1., weite_bei(p));
	if (w <= 0.) return;
	vec4 hier = imageLoad(hin, p);
	imageStore(hin, p, vec4(mix(hier.rgb, textureLod(bild, (vec2(p) + .5) / vec2(wie.gross), 0.).rgb, w), hier.a));
#endif
}
