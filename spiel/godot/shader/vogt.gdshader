shader_type canvas_item;
// Wendelin in his window: a painting that breathes. The head sways a little in the collar, now and then he blinks, and behind closed lids the face changes.
uniform sampler2D jetzt : filter_linear_mipmap, repeat_disable;
/// His eyes in points of the picture: middle, half width, half height. The left one and the right one lie at different slopes.
uniform vec4 links = vec4(328.0, 180.0, 28.0, 10.0);
uniform vec4 rechts = vec4(426.0, 197.0, 17.5, 9.0);
/// How far the lids are down.
uniform float zu = 0.0;
uniform float neigung = 0.0;
uniform vec2 rueckt = vec2(0.0);
/// 0 behind closed shutters.
uniform float hell = 1.0;
/// By candle light, 0 by day.
uniform float kerze = 0.0;
const vec2 MASS = vec2(640.0, 800.0);

vec3 lid(vec3 c, vec2 uv, vec4 auge, float schief) {
	vec2 d = uv * MASS - auge.xy;
	mat2 r = mat2(vec2(cos(schief), -sin(schief)), vec2(sin(schief), cos(schief)));
	vec2 e = r * d / auge.zw;
	float bogen = sqrt(max(1.0 - e.x * e.x, 0.0));
	if (bogen <= 0.0 || abs(e.y) > 1.2) {
		return c;
	}
	// The skin above the eye comes down with the lid, its edge is dark with lashes.
	float rand = mix(-bogen, bogen * 0.72, zu);
	vec2 oben = vec2(e.x, -bogen - 0.12 - (rand - e.y) * 0.42);
	vec3 haut = texture(jetzt, (inverse(r) * (oben * auge.zw) + auge.xy) / MASS).rgb;
	haut *= 1.0 - 0.75 * smoothstep(0.26, 0.0, rand - e.y);
	float da = smoothstep(0.04, -0.04, e.y - rand) * smoothstep(-bogen - 0.05, -bogen + 0.05, e.y);
	return mix(c, haut, da * smoothstep(0.0, 0.12, zu));
}
void fragment() {
	vec2 uv = UV;
	// The head turns in the collar, the shoulders hardly.
	float kopf = 1.0 - smoothstep(0.40, 0.60, uv.y);
	float w = neigung * mix(0.18, 1.0, kopf);
	vec2 d = (uv - vec2(0.47, 0.52)) * vec2(0.8, 1.0);
	d = mat2(vec2(cos(w), sin(w)), vec2(-sin(w), cos(w))) * d;
	uv = d / vec2(0.8, 1.0) + vec2(0.47, 0.52) - rueckt * mix(0.35, 1.0, kopf);
	vec3 c = texture(jetzt, uv).rgb;
	if (zu > 0.0) {
		c = lid(lid(c, uv, links, 0.13), uv, rechts, 0.36);
	}
	// Above the picture the room goes on.
	c = mix(vec3(0.075, 0.035, 0.018), c, smoothstep(-0.004, 0.02, uv.y));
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
