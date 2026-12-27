#[versions]
sammeln = "#define SAMMELN";
zurueck = "";

#[compute]
#version 450
#VERSION_DEFINES
// Before the chip enlarges a smaller picture every point takes a little of its four neighbours. Else a thin edge or a single gleam
// jumps from point to point as the eye moves, and the enlargement sharpens each jump. See ruhe.rs.
layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;
layout(push_constant, std430) uniform Wie {
	ivec2 gross;
	float anteil;
	float leer;
} wie;
// Ten bits are enough: as roots, and with all that shines pressed below one, the steps are finer than those of the screen.
// Each is either read or written: many a chip cannot do both with ten bits.
#ifdef SAMMELN
layout(rgba16f, set = 0, binding = 0) uniform restrict readonly image2D bild;
layout(rgb10_a2, set = 0, binding = 1) uniform restrict writeonly image2D kladde;

// Pressed below one a single gleam weighs no more among its neighbours than it will be seen.
vec3 da(ivec2 p) {
	vec3 f = max(imageLoad(bild, clamp(p, ivec2(0), wie.gross - 1)).rgb, vec3(0.));
	return f / (1. + max(f.r, max(f.g, f.b)));
}
#else
layout(rgba16f, set = 0, binding = 0) uniform restrict writeonly image2D bild;
layout(rgb10_a2, set = 0, binding = 1) uniform restrict readonly image2D kladde;
#endif
void main() {
	ivec2 p = ivec2(gl_GlobalInvocationID.xy);
	if (p.x >= wie.gross.x || p.y >= wie.gross.y) return;
#ifdef SAMMELN
	vec3 um = da(p + ivec2(1, 0)) + da(p - ivec2(1, 0)) + da(p + ivec2(0, 1)) + da(p - ivec2(0, 1));
	imageStore(kladde, p, vec4(sqrt(mix(da(p), um * .25, wie.anteil)), 1.));
#else
	vec3 f = imageLoad(kladde, p).rgb;
	f *= f;
	imageStore(bild, p, vec4(f / max(1. - max(f.r, max(f.g, f.b)), 1. / 512.), 1.));
#endif
}
