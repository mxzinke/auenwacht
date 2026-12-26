#[versions]
tiefe = "#define TIEFE";
tiefe_ungeglaettet = "#define TIEFE\n#define EINFACH";
sammeln = "#define SAMMELN";
weich = "#define WEICH";
mischen = "#define MISCHEN";

#[compute]
#version 450
#VERSION_DEFINES
// The contact shade as Godot draws it (Intel's ASSAO, medium, half the size), but out of the depth alone. For its own Godot has every
// solid thing write a normal as well and settles those four times over, and that costs more than the whole shade. See fugen.rs.
// After servers/rendering/renderer_rd/shaders/effects/ssao*.glsl, MIT, (c) Godot Engine contributors, (c) 2016 Intel Corporation.
layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;
layout(push_constant, std430) uniform Wie {
	ivec2 gross;
	ivec2 klein;
	// Half the picture at a distance of one metre.
	vec2 halb;
	// The two numbers of the projection that make the depth.
	vec2 tiefe;
	float radius;
	float kraft;
	float steil;
	float fein;
	float horizont;
	float schaerfe;
	// Nought: no edges.
	float linie;
} wie;

float meter(float d) {
	return wie.tiefe.y / (d + wie.tiefe.x);
}
// x to the right, y down, z away from the eye.
vec3 punkt(vec2 uv, float z) {
	return vec3((uv * 2. - 1.) * wie.halb * z, z);
}
vec4 kanten(float gepackt) {
	uint k = uint(gepackt * 255.5);
	return clamp(vec4((uvec4(k) >> uvec4(6, 4, 2, 0)) & 3u) / 3. + wie.schaerfe, 0., 1.);
}

#ifdef TIEFE
// The depth of the first of the four points, which way everything faces, and four small pictures of the distance, each shifted by two points.
// The four smoothed points lie apart: every one is fetched once for the whole square and its seam.
#ifdef EINFACH
layout(set = 0, binding = 0) uniform sampler2D von;
#else
layout(set = 0, binding = 0) uniform sampler2DMS von;
#endif
layout(r32f, set = 0, binding = 1) uniform restrict writeonly image2D hin;
layout(rgba8, set = 0, binding = 2) uniform restrict writeonly image2D normalen;
layout(r16f, set = 0, binding = 3) uniform restrict writeonly image2DArray fern;
shared float z[10][10];
float hole(ivec2 p) {
	return texelFetch(von, clamp(p, ivec2(0), wie.gross - 1), 0).r;
}
void main() {
	ivec2 p = ivec2(gl_GlobalInvocationID.xy), q = ivec2(gl_LocalInvocationID.xy) + 1;
	ivec2 ecke = p - q;
	float d = hole(p), m = meter(d);
	z[q.y][q.x] = m;
	// Half of them see to the four sides of the seam.
	int i = int(gl_LocalInvocationIndex);
	if (i < 32) {
		int k = i % 8 + 1;
		ivec2 r = i < 8 ? ivec2(k, 0) : i < 16 ? ivec2(k, 9) : i < 24 ? ivec2(0, k) : ivec2(9, k);
		z[r.y][r.x] = meter(hole(ecke + r));
	}
	barrier();
	if (any(greaterThanEqual(p, wie.gross))) return;
	imageStore(hin, p, vec4(d));
	float l = m - z[q.y][q.x - 1], r = z[q.y][q.x + 1] - m, o = m - z[q.y - 1][q.x], u = z[q.y + 1][q.x] - m;
	vec2 e = 2. * wie.halb / vec2(wie.gross), s = (vec2(p * 2 + 1) / vec2(wie.gross) - 1.) * wie.halb;
	// Along the side that goes on more evenly: the other one lies across an outline.
	float dx = abs(r) < abs(l) ? r : l, dy = abs(u) < abs(o) ? u : o;
	vec3 x = vec3(e.x * m + s.x * dx, s.y * dx, dx), y = vec3(s.x * dy, e.y * m + s.y * dy, dy);
	vec3 n = normalize(cross(y, x));
	// As Godot keeps them: y up, z towards the eye.
	imageStore(normalen, p, vec4(vec3(n.x, -n.y, -n.z) * .5 + .5, .5));
	if ((p.x & 1) + (p.y & 1) == 0) {
		ivec2 k = p >> 1;
		imageStore(fern, ivec3(k >> 1, (k.x & 1) + 2 * (k.y & 1)), vec4(m));
	}
}
#endif

#ifdef SAMMELN
layout(set = 0, binding = 0) uniform sampler2DArray von;
layout(set = 0, binding = 1) uniform sampler2D normalen;
layout(rg8, set = 0, binding = 2) uniform restrict writeonly image2DArray hin;
const vec3 MUSTER[5] = vec3[](vec3(.78488064, .56661671, 1.5), vec3(.26022232, -.29575172, 1.5), vec3(.10459357, .08372527, 1.11), vec3(-.68286800, .04963045, 1.09), vec3(-.13570161, -.64190155, 1.25));
const float FOLGE[5] = float[](0., 1., 4., 3., 2.);

float deckt(vec3 n, vec3 d, float abfall) {
	float l = dot(d, d);
	return max(0., dot(n, d) / sqrt(l) - wie.horizont) * max(0., l * abfall + 1.);
}
void nimm(vec2 uv, float bild, vec3 hier, vec3 n, float abfall, float w, inout float summe, inout float gewicht) {
	vec3 d = punkt(uv, textureLod(von, vec3(uv, bild), 0.).x) - hier;
	w *= .6 * clamp(max(0., -d.z) / -wie.radius + 2., 0., 1.) + .4;
	summe += deckt(n, d, abfall) * w;
	gewicht += w;
}
void main() {
	ivec3 p = ivec3(gl_GlobalInvocationID);
	if (any(greaterThanEqual(p.xy, wie.klein))) return;
	vec2 e = 4. / vec2(wie.gross), uv = (vec2(p.xy) + .75) * e;
	float bild = float(p.z);
	vec4 lo = textureGather(von, vec3(vec2(p.xy) * e, bild)), ru = textureGather(von, vec3(vec2(p.xy + 1) * e, bild));
	float z = lo.y;
	vec4 rings = vec4(lo.x, ru.z, lo.z, ru.x);
	vec3 hier = punkt(uv, z);
	vec3 n = normalize(texelFetch(normalen, min(p.xy * 4 + ivec2(p.z % 2, p.z / 2) * 2, wie.gross - 1), 0).xyz * 2. - 1.) * vec3(1., -1., -1.);
	vec2 punktmass = 2. * wie.halb * e * z;
	float r = wie.radius * (clamp(length(hier) * wie.halb.y / (wie.radius * 1.2), 0., 1.) * .8 + .2);
	float weit = .85 * r / punktmass.x, abfall = -1. / (r * r);
	vec2 saum = min(uv, 1. - uv);
	weit *= clamp(10. * min(saum.x, saum.y) + .6, 0., 1.);
	float b = FOLGE[(p.y * 2 + p.x) % 5];
	float w = (bild + b / 5.) * 1.5707963, g = 1. + (bild - 1.5 + (b - 2.) / 5.) * .07;
	mat2 dreh = weit * g * mat2(cos(w), -sin(w), -sin(w), -cos(w));
	hier *= .99;
	vec4 sprung = rings - z;
	sprung = min(abs(sprung), abs(sprung + sprung.yxwz));
	vec4 k = clamp(1.3 - sprung / (z * .04), 0., 1.);
	// The neighbours themselves give the finest joints.
	vec3 blick = vec3(hier.xy / hier.z, 1.);
	vec4 nah = vec4(deckt(n, vec3(-punktmass.x, 0., 0.) + blick * (rings.x - hier.z), 4. * abfall), deckt(n, vec3(punktmass.x, 0., 0.) + blick * (rings.y - hier.z), 4. * abfall),
		deckt(n, vec3(0., -punktmass.y, 0.) + blick * (rings.z - hier.z), 4. * abfall), deckt(n, vec3(0., punktmass.y, 0.) + blick * (rings.w - hier.z), 4. * abfall));
	float summe = wie.fein * dot(nah, k), gewicht = 0.;
	for (int i = 0; i < 5; i++) {
		vec2 o = round(MUSTER[i].xy * dreh);
		nimm(uv + o * e, bild, hier, n, abfall, MUSTER[i].z, summe, gewicht);
		nimm(uv - o * e, bild, hier, n, abfall, MUSTER[i].z, summe, gewicht);
	}
	float da = clamp(1.2 - hier.z / 250., 0., 1.);
	da *= clamp(1. - clamp((1. - k.x - k.y) * .35, 0., 1.) - clamp((1. - k.z - k.w) * .35, 0., 1.), 0., 1.);
	float hell = pow(clamp(1. - min(wie.kraft * summe / gewicht, .98) * da, 0., 1.), wie.steil);
	imageStore(hin, p, vec4(hell, dot(round(k * 3.05), vec4(64., 16., 4., 1.) / 255.), 0., 0.));
}
#endif

#ifdef WEICH
layout(set = 0, binding = 0) uniform sampler2DArray von;
layout(rg8, set = 0, binding = 1) uniform restrict writeonly image2DArray hin;
void main() {
	ivec3 p = ivec3(gl_GlobalInvocationID);
	if (any(greaterThanEqual(p.xy, wie.klein))) return;
	vec2 e = 1. / vec2(wie.klein);
	float gepackt = texelFetch(von, p, 0).y;
	vec4 k = kanten(gepackt);
	vec4 lo = textureGather(von, vec3(vec2(p.xy) * e, p.z)), ru = textureGather(von, vec3(vec2(p.xy + 1) * e, p.z));
	float hell = (.5 * lo.y + dot(vec4(lo.x, ru.z, lo.z, ru.x), k)) / (.5 + dot(k, vec4(1.)));
	imageStore(hin, p, vec4(hell, gepackt, 0., 0.));
}
#endif

#ifdef MISCHEN
// The four pictures together, and the edges: where two faces meet, not where one of them bends.
layout(set = 0, binding = 0) uniform sampler2DArray von;
layout(set = 0, binding = 1) uniform sampler2D normalen;
layout(set = 0, binding = 2) uniform sampler2D tiefen;
layout(rg8, set = 0, binding = 3) uniform restrict writeonly image2D hin;
float schatten(ivec2 p, vec2 e) {
	int x = p.x & 1, y = p.y & 1;
	vec2 hier = texelFetch(von, ivec3(p >> 2, x + 2 * y), 0).xy;
	vec4 k = kanten(hier.y);
	vec2 f = vec2(x, y), weg = vec2(k.y - k.x, k.w - k.z), m = vec2(p) + .5;
	float quer = textureLod(von, vec3((m + vec2(f.x + weg.x - .5, .5 - f.y)) * e, (1 - x) + 2 * y), 0.).x;
	float laengs = textureLod(von, vec3((m + vec2(.5 - f.x, f.y - .5 + weg.y)) * e, x + 2 * (1 - y)), 0.).x;
	float schraeg = textureLod(von, vec3((m + f - .5 + weg) * e, (1 - x) + 2 * (1 - y)), 0.).x;
	vec4 w = vec4(1., (k.x + k.y) * .5, (k.z + k.w) * .5, 0.);
	w.w = (w.y + w.z) * .5;
	return dot(vec4(hier.x, quer, laengs, schraeg), w) / dot(w, vec4(1.));
}
vec2 lage(vec2 uv) {
	return textureLod(normalen, uv, 0.).xy;
}
float weit(vec2 uv) {
	return meter(textureLod(tiefen, uv, 0.).r);
}
float kante(ivec2 p, vec2 e) {
	float d = meter(texelFetch(tiefen, p, 0).r);
	if (d >= 105.) return 0.;
	vec2 uv = (vec2(p) + .5) * e, px = max(1., float(wie.gross.y) / 1100.) * mix(1.5, 1., smoothstep(12., 45., d)) * e, b = px * 2.6;
	vec2 r = uv + vec2(px.x, 0.), l = uv - vec2(px.x, 0.), o = uv - vec2(0., px.y), u = uv + vec2(0., px.y);
	// Fine and broad together: a thin line with a soft seam.
	float fein = 2. * (lage(r).x - lage(l).x + lage(o).y - lage(u).y);
	float breit = 2. * (lage(uv + vec2(b.x, 0.)).x - lage(uv - vec2(b.x, 0.)).x + lage(uv - vec2(0., b.y)).y - lage(uv + vec2(0., b.y)).y);
	float krumm = .62 * fein + .38 * breit;
	// Between two tiles there is a rim of a point's width: beyond that one everything faces the same way again.
	krumm *= smoothstep(.30, .60, max(abs(fein), abs(breit))) * smoothstep(.45, .85, breit * sign(krumm));
	if (krumm == 0.) return 0.;
	// Only within one body, never across an outline.
	float sprung = max(abs(weit(r) + weit(l) - 2. * d), abs(weit(o) + weit(u) - 2. * d));
	return clamp(krumm, -1., 1.) * (1. - smoothstep(.006 * d + .02, .012 * d + .10, sprung)) * (1. - smoothstep(38., 105., d));
}
void main() {
	ivec2 p = ivec2(gl_GlobalInvocationID.xy);
	if (any(greaterThanEqual(p, wie.gross))) return;
	vec2 e = 1. / vec2(wie.gross);
	imageStore(hin, p, vec4(wie.kraft > 0. ? schatten(p, e) : 1., wie.linie * (kante(p, e) * 127. + 128.) / 255., 0., 0.));
}
#endif
