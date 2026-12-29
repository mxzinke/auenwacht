shader_type canvas_item;
// Thin shavings catch the light while the cuts lift away from the face.
uniform float wind;
void fragment() {
	vec4 c = COLOR;
	if (wind > 0.) {
		vec2 span = floor(UV * vec2(155., 345.));
		float k = fract(sin(dot(span, vec2(63.41, 15.72))) * 41375.48);
		float rand = k - wind * 1.25;
		c.rgb += vec3(.6, .39, .13) * (1. - smoothstep(.0, .24, abs(rand)));
		c.a *= smoothstep(-.15, .02, rand);
	}
	COLOR = c;
}
