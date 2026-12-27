#[compute]
#version 450
// Before the chip enlarges a smaller picture every point takes a little of its four neighbours. Else a thin edge or a single gleam
// jumps from point to point as the eye moves, and the enlargement sharpens each jump. See ruhe.rs.
// It works in place, tile by tile like a chessboard: first the black ones, then the white. A white tile finds the rim of its neighbours
// already softened. That is a hundredth of what an edge stands out, and it is the same in every picture.
layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;
layout(push_constant, std430) uniform Wie {
	ivec2 gross;
	float anteil;
	int weiss;
} wie;
layout(rgba16f, set = 0, binding = 0) uniform restrict image2D bild;
// The tile and one point around it, each looked up once.
shared vec3 kachel[100];

void hole(int i, ivec2 ecke) {
	vec3 f = max(imageLoad(bild, clamp(ecke + ivec2(i % 10, i / 10) - 1, ivec2(0), wie.gross - 1)).rgb, vec3(0.));
	// Pressed below one a single gleam weighs no more among its neighbours than it will be seen.
	kachel[i] = f / (1. + max(f.r, max(f.g, f.b)));
}
void main() {
	ivec2 nr = ivec2(gl_WorkGroupID.xy);
	ivec2 ecke = ivec2(nr.x * 2 + ((nr.y + wie.weiss) & 1), nr.y) * 8;
	int i = int(gl_LocalInvocationIndex);
	hole(i, ecke);
	if (i < 36) hole(i + 64, ecke);
	memoryBarrierShared();
	barrier();
	ivec2 p = ecke + ivec2(gl_LocalInvocationID.xy);
	if (p.x >= wie.gross.x || p.y >= wie.gross.y) return;
	int k = (int(gl_LocalInvocationID.y) + 1) * 10 + int(gl_LocalInvocationID.x) + 1;
	vec3 f = mix(kachel[k], (kachel[k - 1] + kachel[k + 1] + kachel[k - 10] + kachel[k + 10]) * .25, wie.anteil);
	imageStore(bild, p, vec4(f / max(1. - max(f.r, max(f.g, f.b)), 1. / 4096.), 1.));
}
