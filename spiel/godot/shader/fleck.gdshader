// A stain or a print laid over what stands there already, whatever light falls on it: it multiplies the finished colour. See fleck.rs.
shader_type spatial;
render_mode unshaded, blend_mul, cull_front, depth_test_disabled, depth_draw_never, shadows_disabled, fog_disabled;
#include "res://natur/fuge.gdshaderinc"
global uniform sampler2D vorabtiefe : repeat_disable, filter_nearest;
// Which way everything faces, y down. Godot takes two channels for grey and cover.
global uniform sampler2D vorabnormalen : repeat_disable, filter_linear;
uniform sampler2D bild : source_color, filter_linear_mipmap, repeat_disable;
// What it makes of a colour that would otherwise be white; alpha: how thick it lies.
instance uniform vec4 ton = vec4(1.);
// From which slant on it no longer holds, 0: everywhere. And from how far it can no longer be seen.
instance uniform float steil = 0.;
instance uniform float fern = 1e4;
varying flat mat4 hinein;
void vertex() {
	hinein = inverse(MODEL_MATRIX);
}
void fragment() {
	if (!DABEI) discard;
	vec4 q = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2. - 1., textureLod(vorabtiefe, SCREEN_UV, 0.).r, 1.);
	vec3 p = (hinein * (INV_VIEW_MATRIX * vec4(q.xyz / q.w, 1.))).xyz;
	if (max(abs(p.x), max(abs(p.y), abs(p.z))) > .5) discard;
	vec4 b = textureLod(bild, p.xz + .5, max(0., log2(-q.z / q.w * .03)));
	float a = b.a * ton.a * (1. - smoothstep(fern, fern + 10., -q.z / q.w));
	if (steil > 0.) {
		vec2 n = textureLod(vorabnormalen, SCREEN_UV, 0.).ra * 2. - 1.;
		vec3 auf = normalize(mat3(VIEW_MATRIX) * MODEL_MATRIX[1].xyz);
		a *= smoothstep(steil, 1., dot(vec3(n.x, -n.y, sqrt(max(0., 1. - dot(n, n)))), auf) * .5 + .5);
	}
	ALBEDO = mix(vec3(1.), b.rgb * ton.rgb, a);
}
