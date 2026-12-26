shader_type canvas_item;
// The town behind the title as a picture, until it stands there itself: windows and lanterns flicker, the air over them breathes.
uniform float uhr = 0.0;
void fragment() {
	vec4 c = texture(TEXTURE, UV);
	float warm = smoothstep(0.55, 0.95, c.r) * smoothstep(0.10, 0.45, c.r - c.b);
	vec2 o = floor(UV * vec2(38.0, 16.0));
	float los = fract(sin(dot(o, vec2(12.99, 78.23))) * 43758.5);
	float f = sin(uhr * (5.0 + 4.0 * los) + los * 40.0) * sin(uhr * (2.1 + los) + los * 9.0);
	// It begins at rest, so that the picture before it fits.
	COLOR = vec4(c.rgb * (1.0 + 0.11 * warm * f * smoothstep(0.0, 0.8, uhr)), COLOR.a);
}
