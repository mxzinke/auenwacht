shader_type canvas_item;
// Wendelin in his window. One painted face goes over into the next, the head leans and nods, the jaw falls as far as he is loud.
uniform sampler2D jetzt : filter_linear_mipmap, repeat_disable;
uniform sampler2D vorher : filter_linear_mipmap, repeat_disable;
uniform float wechsel = 1.0;
/// Where the mouth is in both, and how much it is open already.
uniform vec3 mund = vec3(0.5625, 0.362, 1.0);
uniform vec3 mund_vorher = vec3(0.5625, 0.362, 1.0);
uniform float offen = 0.0;
uniform float neigung = 0.0;
uniform vec2 rueckt = vec2(0.0);
/// 0 behind closed shutters.
uniform float hell = 1.0;
/// By candle light, 0 by day.
uniform float kerze = 0.0;

vec3 gesicht(sampler2D bild, vec2 uv, vec3 m) {
	vec2 d = uv - m.xy;
	float neben = exp(-pow(d.x / 0.105, 2.0) * 1.2);
	float auf = offen * 0.020 * neben;
	// Below the line everything goes down, and comes to rest at the collar.
	float tief = smoothstep(0.0, 0.012 + auf, d.y) * (1.0 - smoothstep(0.075, 0.15, d.y));
	vec3 c = texture(bild, uv - vec2(0.0, auf * tief)).rgb;
	// Above the picture the room goes on.
	c = mix(vec3(0.075, 0.035, 0.018), c, smoothstep(-0.004, 0.02, uv.y));
	float spalt = smoothstep(0.0, 0.006, d.y) * (1.0 - smoothstep(auf * 0.85, auf * 1.05 + 0.004, d.y));
	spalt *= 1.0 - smoothstep(0.035, 0.056, abs(d.x + 0.004));
	return mix(c, vec3(0.13, 0.035, 0.03), spalt * smoothstep(0.1, 0.5, offen) * mix(0.85, 0.0, m.z));
}
void fragment() {
	vec2 uv = UV;
	// The head turns in the collar, the shoulders hardly.
	float kopf = 1.0 - smoothstep(0.40, 0.60, uv.y);
	float w = neigung * mix(0.18, 1.0, kopf);
	vec2 d = (uv - vec2(0.47, 0.52)) * vec2(0.8, 1.0);
	d = mat2(vec2(cos(w), sin(w)), vec2(-sin(w), cos(w))) * d;
	uv = d / vec2(0.8, 1.0) + vec2(0.47, 0.52) - rueckt * mix(0.35, 1.0, kopf);
	vec3 c = gesicht(jetzt, uv, mund);
	if (wechsel < 1.0) {
		c = mix(gesicht(vorher, uv, mund_vorher), c, smoothstep(0.0, 1.0, wechsel));
	}
	// The lintel and the right post keep the sun off, the sill sends some of it back.
	vec2 p = (UV - vec2(0.094, 0.05)) / vec2(0.828, 0.7625);
	float schatten = mix(0.45, 1.0, smoothstep(0.0, 0.13, p.y + 0.02)) * mix(0.55, 1.0, smoothstep(0.0, 0.10, 1.0 - p.x)) * mix(0.8, 1.0, smoothstep(0.0, 0.06, p.x));
	c *= c;
	c *= schatten * mix(0.05, 1.12, hell);
	c += c * vec3(0.30, 0.17, 0.05) * smoothstep(0.75, 1.0, p.y) * hell;
	float schein = 1.0 - 0.75 * smoothstep(0.10, 0.75, distance(p * vec2(0.8, 1.0), vec2(0.62, 0.55)));
	c *= mix(vec3(1.0), vec3(1.25, 0.84, 0.50) * schein, kerze);
	COLOR = vec4(sqrt(c), COLOR.a);
}
