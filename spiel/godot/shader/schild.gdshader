shader_type canvas_item;
// The carved board: its colour, its slope at every point and how much of it is gold or iron. The light is worked out here, so that the
// letters flash up while it swings.
uniform sampler2D form : filter_linear_mipmap, repeat_disable;
/// How far it leans to the front, and is turned.
uniform float kipp = 0.0;
uniform float dreh = 0.0;
/// A gleam wandering over the gold, seen from 0 to 1.
uniform float blitz = -1.0;
/// 0 before the sun is up.
uniform float tag = 1.0;
uniform float nass = 0.0;
uniform float schnee = 0.0;
uniform sampler2D rausch : filter_linear, repeat_enable;
/// COLOR has the picture's own transparency in it by then, and the snow lies outside the picture.
varying float da;

void vertex() {
	da = COLOR.a;
}
void fragment() {
	vec4 f = texture(TEXTURE, UV);
	vec3 w = texture(form, UV).rgb;
	vec2 n2 = (w.rg * 2.0 - 1.0);
	vec3 n = vec3(n2, sqrt(max(0.05, 1.0 - dot(n2, n2))));
	float c = cos(dreh), s = sin(dreh);
	n.xy = mat2(vec2(c, s), vec2(-s, c)) * n.xy;
	c = cos(kipp * 0.8);
	s = sin(kipp * 0.8);
	n = vec3(n.x, n.y * c - n.z * s, n.y * s + n.z * c);
	float metall = smoothstep(0.42, 0.80, w.b);
	// The paint is old and deep.
	vec3 farbe = f.rgb * f.rgb * mix(vec3(0.62, 0.60, 0.66), vec3(1.0), metall);
	farbe *= 1.0 - 0.38 * nass * (1.0 - metall);
	vec3 sonne = normalize(vec3(0.62, -0.52, 0.50));
	vec3 glut = mix(vec3(0.10, 0.13, 0.22), vec3(1.95, 1.45, 0.86), tag);
	vec3 himmel = mix(vec3(0.10, 0.14, 0.24), vec3(0.42, 0.50, 0.62), tag) * (0.72 - 0.42 * n.y);
	// Warm light comes back from the roofs below.
	himmel += mix(vec3(0.10, 0.05, 0.02), vec3(0.30, 0.17, 0.08), tag) * max(0.0, n.y);
	float d = max(dot(n, sonne), 0.0);
	vec3 h = normalize(sonne + vec3(0.0, 0.0, 1.0));
	float g = max(dot(n, h), 0.0);
	vec3 o = farbe * (1.0 - 0.55 * metall) * (himmel + glut * d);
	// Gold mirrors a sky that is bright above and has the town below.
	vec3 r = reflect(vec3(0.0, 0.0, -1.0), n);
	float oben = smoothstep(-0.55, 0.75, -r.y + 0.25 * r.x);
	vec3 spiegel = mix(vec3(0.16, 0.075, 0.03), vec3(1.15, 0.98, 0.74), oben) * mix(0.35, 1.0, tag);
	o += metall * farbe * spiegel * 1.15;
	o += glut * (metall * farbe * 1.5 + 0.035) * pow(g, mix(9.0, 46.0, w.b));
	float band = exp(-pow((UV.x + UV.y * 0.22 - blitz * 1.5 + 0.2) * 11.0, 2.0));
	o += metall * band * (vec3(1.0, 0.86, 0.55) * (0.25 + 1.4 * pow(g, 6.0))) * tag * step(0.0, blitz) * step(blitz, 1.0);
	o = o / (1.0 + 0.30 * o);
	float a = f.a;
	if (schnee > 0.0) {
		// It lies on the upper rim, on the rings and in the letters, thicker here than there.
		float w1 = texture(rausch, UV * vec2(1.7, 0.6)).r;
		float drauf = smoothstep(0.15, 0.85, texture(TEXTURE, UV + vec2(0.0, 0.052 * schnee * (0.35 + w1))).a - f.a);
		float liegt = max(drauf, smoothstep(0.30, 0.62, -(w.g * 2.0 - 1.0) + 0.5 * (w1 - 0.5)) * smoothstep(0.3, 1.0, schnee) * f.a);
		vec3 weiss = himmel * 0.9 + glut * 0.32 * (0.55 + 0.45 * w1);
		o = mix(o, weiss / (1.0 + 0.30 * weiss), liegt);
		a = max(a, drauf);
	}
	COLOR = vec4(sqrt(clamp(o, 0.0, 1.0)), a * da);
}
