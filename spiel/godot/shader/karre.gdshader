shader_type canvas_item;
// The cart on the map (tafel/knopf/karre.png): its wheel turns. What is seen between the spokes stands still.
/// How far the wheel has turned, in radians.
uniform float rollt = 0.0;
const vec2 NABE = vec2(0.381, 0.664);
const float FELGE = 0.172;
/// Where the first of the eight spokes stands in the picture.
const float SPEICHE = 0.14;
/// COLOR has the picture's own transparency in it by then, and that stands still between the spokes.
varying float da;

void vertex() {
	da = COLOR.a;
}
void fragment() {
	vec2 d = UV - NABE;
	float r = length(d);
	if (r < FELGE) {
		float c = cos(rollt), s = sin(rollt);
		vec2 q = mat2(vec2(c, -s), vec2(s, c)) * d;
		float w = mod(atan(q.y, q.x) - SPEICHE + 0.3927, 0.7854) - 0.3927;
		float quer = min(abs(sin(w)) * r - 0.024, r - 0.062);
		float px = 1.5 * fwidth(UV.x);
		// Boards of the box above, below them the map.
		vec4 dahinter = vec4(texture(TEXTURE, vec2(0.60, 0.55 + 0.03 * d.y)).rgb * 0.62, 1.0 - smoothstep(0.575, 0.575 + px, UV.y));
		vec4 rad = textureLod(TEXTURE, NABE + q, 0.0);
		COLOR = mix(rad, dahinter, smoothstep(-px, px, quer)) * vec4(vec3(1.0), da);
	}
}
