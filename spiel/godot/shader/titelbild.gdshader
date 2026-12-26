shader_type canvas_item;
// The town behind the title as a picture, until it stands there itself. Four pictures of the same view, how near and how high everything in
// them is, and what the lamps add: out of that a night turns into a morning, while the eye glides back to where it will stay.
uniform sampler2D nacht : filter_linear, repeat_disable;
uniform sampler2D blau : filter_linear, repeat_disable;
uniform sampler2D gold : filter_linear, repeat_disable;
uniform sampler2D licht : filter_linear, repeat_disable;
uniform sampler2D karte : filter_linear, repeat_disable;
uniform sampler2D rausch : filter_linear, repeat_enable;
uniform float uhr = 0.0;
/// Width of the screen by its height, the same of the pictures.
uniform float breit = 1.7778;
uniform float seiten = 2.3889;
/// One by the tangent of half the angle of the view.
uniform float brenn = 3.0777;
/// Where the eye is beside its last place: right, up, back, in metres.
uniform vec3 fahrt = vec3(0.0);
uniform vec3 auge;
uniform mat3 achsen;
/// 0 night, 1 blue hour, 2 the sun is up, 3 full light. In between the pictures are mixed.
uniform float stunde = 3.0;
/// Down to which height the sun reaches, in metres over the valley.
uniform float sonne = -9.0;
/// How far the lamps have come: each goes on when its own number is reached, and off again by the second.
uniform float lampen = 0.0;
uniform float lampen_aus = 0.0;
uniform float dunkel = 0.0;
uniform float nebel = 0.0;
uniform vec3 nebelfarbe = vec3(0.6);
uniform float strahlen = 0.0;

vec3 hell(vec3 c) {
	return c * c;
}
void fragment() {
	vec2 n = vec2((UV.x - 0.5) * 2.0 * breit, (0.5 - UV.y) * 2.0) * min(1.0, seiten / breit);
	vec2 strahl = n / brenn;
	vec2 bei = vec2(n.x / seiten, -n.y) * 0.5 + 0.5;
	float weit = 14.0 / max(texture(karte, bei).r, 0.02);
	if (dot(fahrt, fahrt) > 0.00001) {
		for (int i = 0; i < 7; i++) {
			vec2 q = (fahrt.xy + strahl * (weit + fahrt.z)) / weit * brenn;
			bei = vec2(q.x / seiten, -q.y) * 0.5 + 0.5;
			weit = mix(weit, 14.0 / max(textureLod(karte, bei, 0.0).r, 0.02), 0.7);
		}
	}
	vec3 k = texture(karte, bei).rgb;
	float hoch = k.g * 30.0;
	vec3 ort = auge + achsen * vec3(strahl * weit, -weit);
	vec3 c;
	float da = 1.0;
	if (stunde < 1.0) {
		vec3 a = hell(texture(nacht, bei).rgb);
		a = mix(a, vec3(dot(a, vec3(0.25, 0.6, 0.15))) * vec3(0.62, 0.86, 1.5), 0.55 * dunkel) * (1.0 - 0.52 * dunkel);
		c = stunde > 0.0 ? mix(a, hell(texture(blau, bei).rgb), stunde) : a;
	} else if (stunde < 3.0) {
		// The sun finds the towers first and comes down over the roofs into the lanes.
		float rauh = texture(rausch, ort.xz * 0.021).r - 0.5;
		da = smoothstep(-1.3, 1.3, hoch - sonne + rauh * 5.0 + (weit - 60.0) * 0.045);
		vec3 kalt = da < 1.0 ? hell(texture(blau, bei).rgb) : vec3(0.0);
		float voll = clamp(stunde - 2.0, 0.0, 1.0);
		vec3 warm = voll < 1.0 ? hell(texture(gold, bei).rgb) : vec3(0.0);
		if (voll > 0.0) {
			warm = mix(warm, hell(texture(TEXTURE, bei).rgb), voll);
		}
		// Where it has only just arrived it glows.
		float saum = da * (1.0 - da) * 4.0;
		c = mix(kalt, warm * (1.0 + 0.75 * saum), da);
		c += warm * vec3(1.0, 0.55, 0.2) * saum * 0.35;
	} else {
		c = hell(texture(TEXTURE, bei).rgb);
	}
	if (lampen > 0.0 && lampen_aus < 1.2) {
		vec3 l = texture(licht, bei).rgb;
		float wann = k.b;
		float seit = lampen - wann;
		// It catches, flares up, and burns quietly.
		float an = smoothstep(0.0, 0.035, seit) * (1.0 + 0.45 * exp(-seit * 26.0) * sin(seit * 160.0));
		an *= 1.0 - smoothstep(0.0, 0.10, lampen_aus - fract(wann * 7.31));
		float f = 1.0 + 0.10 * sin(uhr * (5.0 + 6.0 * wann) + wann * 90.0) * sin(uhr * (2.1 + wann) + wann * 41.0);
		c += l * l * an * f * (1.0 + 0.35 * dunkel);
	}
	if (nebel > 0.0) {
		vec2 zug = vec2(uhr * 0.016, uhr * 0.007);
		// Where the look crosses the height of the mist: smoother than the depth of the picture.
		vec3 von = auge + achsen * fahrt, hin = achsen * vec3(strahl, -1.0);
		vec2 dort = von.xz + hin.xz * min((von.y - 4.0) / max(-hin.y, 0.03), 260.0);
		float w = texture(rausch, dort * 0.0085 + zug).r * 0.62 + texture(rausch, dort * 0.027 - zug * 1.7).g * 0.38;
		// It lies in the hollows and thins out towards the ridges.
		float tief = exp(-max(hoch - 0.5, 0.0) * (0.42 - 0.10 * nebel));
		float d = nebel * tief * smoothstep(0.34, 0.76, w + 0.10 * nebel) * (0.35 + 0.65 * smoothstep(20.0, 75.0, weit));
		d += nebel * 0.30 * smoothstep(70.0, 190.0, weit) * (0.6 + 0.6 * w);
		vec3 farbe = nebelfarbe * (1.0 + 0.7 * da * step(1.0, stunde) * (1.0 - step(3.0, stunde)));
		c = mix(c, farbe, clamp(d, 0.0, 0.82));
	}
	if (strahlen > 0.0) {
		vec2 zur = n - vec2(breit * 0.86, 1.32);
		float winkel = atan(zur.x, -zur.y);
		float s = texture(rausch, vec2(winkel * 0.9, uhr * 0.008)).r;
		c += vec3(1.0, 0.62, 0.26) * strahlen * (smoothstep(0.42, 0.78, s) * 0.34 + 0.16) * exp(-length(zur) * 0.85);
	}
	COLOR = vec4(sqrt(clamp(c, 0.0, 1.0)), COLOR.a);
}
