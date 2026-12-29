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
global uniform vec2 wind;
/// Where the night watchman stands, how far he has walked, and how bright his lantern is.
uniform vec3 wer = vec3(0.0);
uniform float schrittbild = 0.0;
uniform vec2 traegt = vec2(-.438, 1.133);
uniform float laterne = 0.0;
uniform float angezuendet = 1.0;
uniform sampler2D mann : filter_linear_mipmap, repeat_disable;

vec3 hell(vec3 c) {
	return c * c;
}
/// Nothing in the picture stands nearer than twenty metres.
const float NAH = 1.0 / 20.0;
float nah(vec2 bei) {
	return textureLod(karte, bei, 0.0).r / 14.0;
}
/// The watchman as he goes, step for step, eight in a row (werkzeug/waechterbild): from where in metres beside him, and how large.
const vec4 GESTALT = vec4(-0.70, -0.22, 1.40, 2.80);
const vec2 TAFEL = vec2(8.0, 12.0);
/// How much of him covers this point, and what is seen of him there.
vec4 waechter(vec2 p, float px) {
	vec2 u = (p - GESTALT.xy) / GESTALT.zw;
	if (min(u.x, u.y) < 0.0 || max(u.x, u.y) > 1.0) {
		return vec4(0.0);
	}
	float bild = schrittbild;
	vec2 zelle = vec2(mod(bild, TAFEL.x), floor(bild / TAFEL.x));
	float stufe = log2(max(px / GESTALT.w * float(textureSize(mann, 0).y) / TAFEL.y, 1.0));
	vec4 m = textureLod(mann, (zelle + vec2(u.x, 1.0 - u.y)) / TAFEL, stufe);
	return vec4(hell(m.rgb), m.a);
}
void fragment() {
	vec2 n = vec2((UV.x - 0.5) * 2.0 * breit, (0.5 - UV.y) * 2.0) * min(1.0, seiten / breit);
	vec2 strahl = n / brenn;
	vec2 bei = vec2(n.x / seiten, -n.y) * 0.5 + 0.5;
	float weit = 14.0 / max(texture(karte, bei).r, 0.02);
	if (dot(fahrt, fahrt) > 0.00001) {
		// From near to far along the look until it meets the town. Counted in nearness (one by the depth) its way over the picture is straight.
		vec2 fern = bei, zieht = brenn * (fahrt.xy + strahl * fahrt.z) * vec2(0.5 / seiten, -0.5);
		// So fine that not even the tip of a gable is stepped over.
		float schritt = 1.6 / max(length(zieht * vec2(textureSize(karte, 0))), 1.6 / NAH * 4.0);
		float draussen = NAH, drin = NAH;
		for (int i = 0; i < 100 && drin > 0.0; i++) {
			drin = NAH - schritt * float(i);
			if (nah(fern + zieht * drin) >= drin) {
				break;
			}
			draussen = drin;
		}
		for (int i = 0; i < 4; i++) {
			float s = 0.5 * (draussen + drin);
			if (nah(fern + zieht * s) >= s) {
				drin = s;
			} else {
				draussen = s;
			}
		}
		bei = fern + zieht * drin;
		weit = 1.0 / max(nah(bei), 0.001);
		// Behind an edge lies what no picture shows: there comes once more what is seen beside it.
		float saum = 0.006 / max(length(zieht * vec2(seiten, 1.0)), 0.001);
		vec2 rand = fern + zieht * (draussen + saum);
		float grund = nah(rand);
		float vorn = max(nah(fern + zieht * (drin - 0.4 * saum)), nah(fern + zieht * (drin - saum)));
		if (vorn > grund * 1.07) {
			vec2 dort = fern + zieht * vorn;
			bei = nah(dort) < grund * 1.05 ? dort : rand;
			weit = 1.0 / max(grund, 0.001);
		}
	}
	vec4 k = texture(karte, bei);
	float baum = 1.0 - 2.0 * k.a;
	if (baum > 0.0) {
		// Trees sway in the same breeze as the real ones (baum.gdshaderinc), their leaves tremble. A crown is some metres wide and moves as one.
		vec2 wo = (auge + achsen * vec3(strahl * weit, -weit)).xz;
		float a = uhr * 1.61 + dot(wo, vec2(0.42, 0.27));
		vec2 zittert = texture(rausch, wo * 0.31 + uhr * vec2(0.05, 0.036)).rg - 0.5;
		vec2 weht = (transpose(achsen) * vec3(wind.x, 0.0, wind.y)).xy * (sin(a) + 0.32 * sin(a * 2.77)) * 0.07 + zittert * 0.14 * length(wind);
		bei += baum * weht / weit * brenn * vec2(-0.5 / seiten, 0.5);
	}
	float hoch = k.g * 30.0;
	vec3 ort = auge + achsen * vec3(strahl * weit, -weit);
	vec3 c;
	float da = 1.0;
	// The same place, worked out from its height: finer than the depth of the picture.
	vec3 von = auge + achsen * fahrt, hin = achsen * vec3(strahl, -1.0);
	if (stunde < 1.0) {
		vec3 a = hell(texture(nacht, bei).rgb);
		// Clouds go over the moon, their shadows over the roofs.
		vec2 boden = von.xz + hin.xz * min((von.y - hoch) / max(-hin.y, 0.03), 260.0);
		float mond = smoothstep(0.38, 0.60, texture(rausch, boden * 0.0052 + vec2(uhr * 0.021, uhr * -0.010)).r);
		a *= mix(1.0, mix(0.86, 1.91, mond), dunkel);
		a = mix(a, vec3(dot(a, vec3(0.25, 0.6, 0.15))) * vec3(0.55, 0.81, 1.61), 0.55 * dunkel) * (1.0 - 0.26 * dunkel);
		// Small points of starlight in the high haze above the distant roofs.
		vec2 feld = bei * vec2(seiten, 1.0) * 23.0;
		vec2 saat = fract(sin(floor(feld) * mat2(vec2(17.39, 43.1), vec2(94.81, 31.7))) * 8783.1);
		vec2 spitze = abs(fract(feld) - (0.25 + 0.5 * saat));
		float stern = exp(-length(spitze) * 69.) + 0.21 * exp(-min(dot(spitze,vec2(180.,22.)),dot(spitze,vec2(22.,180.))));
		a += vec3(.34,.48,.74) * stern * smoothstep(0.74, 0.96, saat.x) * smoothstep(0.42, 0.04, UV.y) * (0.58 + 0.42 * sin(uhr * (1.0 + saat.y * 2.4) + saat.x * 80.));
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
		float seit = max(lampen - wann, 0.0);
		// It catches, flares up, and burns quietly.
		float an = smoothstep(0.0, 0.035, seit) * (1.0 + 0.45 * exp(-seit * 26.0) * sin(seit * 160.0));
		an *= 1.0 - smoothstep(0.0, 0.10, lampen_aus - fract(wann * 7.31));
		float f = 1.0 + 0.10 * sin(uhr * (5.0 + 6.0 * wann) + wann * 90.0) * sin(uhr * (2.1 + wann) + wann * 41.0);
		c += l * l * an * f * (1.0 + 0.35 * dunkel);
	}
	if (laterne > 0.0) {
		vec3 v = transpose(achsen) * (wer - auge) - fahrt;
		// Metres beside him, as he is seen.
		vec2 l = (n - v.xy / -v.z * brenn) * -v.z / brenn;
		// In his left hand, a little before him.
		vec3 flamme = wer + achsen * vec3(traegt.x, 0.0, -0.32) + vec3(0.0, traegt.y, 0.0);
		float f = angezuendet * laterne * (1.0 + 0.10 * sin(uhr * 9.7) * sin(uhr * 4.3 + 1.0));
		vec3 hier = von + hin * min((von.y - hoch) / max(-hin.y, 0.03), 260.0);
		vec3 d = hier - flamme;
		float w = dot(d, d);
		if (w < 200.0) {
			// From below it finds walls and lanes, but no roof.
			float auf = clamp(k.a * 2.0 - 1.0, 0.0, 1.0);
			vec3 dorthin = -d / sqrt(w + 0.01);
			float trifft = smoothstep(-0.05, 0.35, auf * dorthin.y + sqrt(1.0 - auf * auf) * 0.7 * length(dorthin.xz));
			// He stands in his own light: behind him it is dark, wider and wider.
			vec2 zu = wer.xz - flamme.xz, hin2 = hier.xz - flamme.xz;
			float hinter = dot(hin2, zu) / dot(zu, zu);
			trifft *= 1.0 - 0.75 * smoothstep(0.7, 1.4, hinter) * smoothstep(0.34, 0.16, length(hin2 - zu * hinter) / max(hinter, 0.1)) * smoothstep(9.0, 3.0, hinter);
			c += hell(texture(gold, bei).rgb) * vec3(1.0, 0.50, 0.17) * f * 5.0 / (1.0 + w * 0.42) * smoothstep(200.0, 20.0, w) * trifft;
		}
		float davor = step(-v.z, weit + 2.5);
		float px = -v.z / brenn * fwidth(n.y);
		// Where his feet are it is a little darker.
		c *= 1.0 - 0.45 * davor * smoothstep(0.42, 0.08, distance(hier.xz, wer.xz));
		vec4 er = waechter(l, px);
		// The mist takes him while the light goes out.
		// Moonlight on his back, and warm where his own lantern reaches.
		vec3 mann_hell = er.rgb * (vec3(1.9, 2.0, 2.2) + vec3(5.0, 2.6, 1.0) * f * exp(-3.2 * distance(l, traegt)));
		c = mix(c, mann_hell, er.a * davor * smoothstep(0.0, 0.3, laterne));
		float zur = distance(l * vec2(1.25, 1.0), traegt * vec2(1.25, 1.0));
		c += vec3(1.0, 0.47, 0.13) * f * davor * (0.9 * exp(-zur * zur * 60.0) + 0.24 * exp(-zur * 2.6) + 0.05 * exp(-zur * 0.7));
	}
	if (nebel > 0.0) {
		vec2 zug = vec2(uhr * 0.016, uhr * 0.007);
		// Where the look crosses the height of the mist: smoother than the depth of the picture.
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
