shader_type canvas_item;
// While a village is being built: by the light of a lantern its map draws itself on the table, first the pen, then the colour,
// from the road inwards to the castle, and the cart leaves its track on it.
uniform sampler2D feder : filter_linear, repeat_disable;
uniform sampler2D taler : filter_linear, repeat_disable;
uniform sampler2D holz : filter_linear, repeat_enable;
uniform sampler2D karte : source_color, filter_linear_mipmap;
/// How far the map itself has faded in, 0 while the valley is still being thrown.
uniform float da = 0.0;
/// How far the drawing has come, 0 to 1.
uniform float weit = 0.0;
uniform float uhr = 0.0;
uniform vec2 mass = vec2(1440.0, 900.0);
/// Side and middle of the sheet in points.
uniform float seite = 640.0;
uniform vec2 mitte = vec2(720.0, 450.0);
/// Whether the sheet lies in a book: then there is the back of it below.
uniform float buch = 0.0;
/// The way of the cart over the sheet, 0 to 1 across it.
uniform vec2 weg_a = vec2(0.05, 0.86);
uniform vec2 weg_b = vec2(0.52, 0.98);
uniform vec2 weg_c = vec2(0.5, 0.5);
/// The fall through the paper and the clouds, and how light it is below.
uniform float sturz = 0.0;
uniform float tag = 1.0;
/// Whatever rests is painted once for each size of the window, point for point: 1 the table with the bare sheet, 2 the numbers of the sheet.
/// 3 looks both up, only while the paper gives way everything is reckoned anew.
uniform int vorlage = 0;
uniform sampler2D tisch : filter_nearest, repeat_disable;
uniform sampler2D zahlen : filter_nearest, repeat_disable;

float zufall(vec2 p) {
	return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}
float rausch(vec2 p) {
	vec2 i = floor(p), f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(zufall(i), zufall(i + vec2(1, 0)), f.x), mix(zufall(i + vec2(0, 1)), zufall(i + vec2(1, 1)), f.x), f.y);
}
float wolke(vec2 p) {
	return rausch(p) * 0.55 + rausch(p * 2.3 + 7.0) * 0.3 + rausch(p * 5.1 + 3.0) * 0.15;
}
vec2 weg(float t) {
	return mix(mix(weg_a, weg_b, t), mix(weg_b, weg_c, t), t);
}
/// How far this point is from the track of the cart, and how far along it.
vec2 spur(vec2 q) {
	vec2 am = vec2(10.0, 0.0);
	vec2 vor = weg(0.0);
	for (int i = 1; i <= 20; i++) {
		float t = float(i) / 20.0;
		vec2 n = weg(t), d = n - vor;
		float u = clamp(dot(q - vor, d) / dot(d, d), 0.0, 1.0);
		float l = distance(q, vor + d * u);
		if (l < am.x) {
			am = vec2(l, t - (1.0 - u) / 20.0);
		}
		vor = n;
	}
	return am;
}
/// Scratched double rule, scale marks and four small flowers drawn with a compass.
vec3 rahmen(vec3 papier, vec2 q, float px) {
	vec2 e = min(q, 1.0 - q);
	float r = min(e.x, e.y);
	float w = max(e.x, e.y);
	float tint = 1. - smoothstep(.00045, .00045 + px, min(abs(r - .025), abs(r - .036)));
	float t = abs(fract((w - .5) * 42.0) - .5);
	tint += step(.026, r) * step(r, .035) * smoothstep(.08, .01, t);
	vec2 m = e - .036;
	float b = length(m);
	if (b < .036) {
		float a = atan(m.y, m.x);
		float rad = .019 + .006 * cos(a * 8.);
		tint = max(smoothstep(.0022, .0004, abs(b - rad)), smoothstep(.009, .006, b));
		tint += smoothstep(.002, .0002, abs(b - .029));
	}
	float k = rausch(q * 120.);
	vec3 rot = mix(vec3(.30, .11, .049), vec3(.51, .28, .10), k);
	float gitter = min(abs(fract(q.x * 10.) - .5), abs(fract(q.y * 10.) - .5));
	papier *= 1.0 - .10 * smoothstep(.015, .001, gitter) * smoothstep(.036, .055, r);
	// A ridge along the fold, rubbed pale on one side and dark on the other.
	float falte = q.x - .50 + .003 * (rausch(vec2(1., q.y * 12.)) - .5);
	papier *= 1. + sign(falte) * .075 * exp(-abs(falte) * 150.);
	// An old compass rose under the wash. Each point has a light and a dark half.
	vec2 achse = q - vec2(.5,.46);
	float ab = length(achse);
	if (ab < .19) {
		float phi = atan(achse.x, achse.y);
		float ring = min(abs(ab - .124), abs(ab - .135));
		float speiche = sin(phi * 4.);
		float teil = abs(speiche);
		float aussen = cos(phi * 4.) > 0. ? .176 : .115;
		float spitz = aussen * .044 / (.044 + teil * aussen);
		float stern = smoothstep(spitz + px, spitz - px, ab) * (.44 + .56 * step(0.,speiche));
		float linie = max(smoothstep(.0022,.0005,ring),smoothstep(.0022,.0006,abs(ab - spitz)));
		float teilung = smoothstep(.124,.126,ab) * smoothstep(.135,.134,ab) * smoothstep(.23,.04,abs(sin(phi * 64.)));
		float nabe = smoothstep(.02,.019,ab);
		float rose = max(max(stern,linie) * (1.-nabe), max(teilung,smoothstep(.002,.0008,abs(ab-.02))));
		papier = mix(papier,rot, rose * (.13 + .15 * k));
	}
	return mix(papier, rot, min(tint, 1.) * (.48 + .36 * k));
}
/// A shallow brass dish, wax and wick, seen from above.
vec3 kerze(vec3 c, vec2 p) {
	float r = length(p);
	if (r > .20) { return c; }
	c *= 1. - .72 * smoothstep(.147, .077, length(p - vec2(.022, .024)));
	if (r > .119) { return c; }
	float winkel = atan(p.y, p.x);
	float glanz = pow(abs(cos(winkel + .68)), 6.);
	float schlag = rausch(p * 335.) * .57 + .43 * rausch(p * 75.);
	vec3 metall = vec3(.54,.32,.11) * (.35 + .53 * glanz + .33 * schlag);
	float ring = abs(r - .111);
	metall += vec3(.63,.53,.28) * (smoothstep(.0045, .001, ring) + .4 * smoothstep(.003,.0001,abs(r-.094))) * (.32 + .68 * glanz);
	metall *= .47 + .53 * smoothstep(.049,.09,r);
	c = mix(c, metall, smoothstep(.119, .117, r));
	// Pale pools where the wax spilled over.
	float tropfen = r + .012 * sin(winkel*4.) + .009 * sin(winkel*9.) + .004 * schlag;
	vec3 honig = vec3(.94,.77,.48) * (.88 + .17 * schlag);
	c = mix(c, honig * .62, smoothstep(.067, .064, tropfen));
	vec2 z = p + vec2(.006,.014);
	float d = length(z) + .002 * schlag;
	vec3 wachs = mix(vec3(.79,.44,.17),honig,smoothstep(.012, .04,d)) * (.88 + .10 * sin(winkel));
	c = mix(c,honig * (.72 - z.y * 6.), smoothstep(.05,.048,length(p + vec2(.002,-.006))));
	wachs += vec3(.33,.31,.16) * smoothstep(.004,.001,abs(d-.043));
	c = mix(c, wachs, smoothstep(.049,.047,d));
	return c;
}
/// The quill, an inkwell of blown glass, and two coins beside the map. All cast shadows away from the flame.
vec3 tischzeug(vec3 c,vec2 q) {
	vec2 z = q - vec2(1.17,.77);
	float r=length(z);
	c *= 1. - .72 * smoothstep(.108,.047,length(z - vec2(-.014,.028)));
	if (r < .087) {
		float reflex = smoothstep(.011,.0,abs(r - .069)) + smoothstep(.004,.0,abs(r - .043));
		vec3 glas = vec3(.052,.073,.078) + vec3(.18,.22,.21) * reflex;
		glas += vec3(.34,.32,.24) * smoothstep(.002, .001, abs(r - .081)) * (.5 + .4 * sin(atan(z.y,z.x)*5.));
		glas += vec3(.42,.55,.61) * exp(-length((z + vec2(.006,.033)) * vec2(95., 330.)));
		glas += vec3(.87,.64,.34) * pow(max(0., dot(z / max(r,.001), vec2(.36,-.932))), 14.) * reflex;
		c = mix(c, glas, smoothstep(.087,.084,r));
	}
	vec2 uv = (z + vec2(.006,.005)) / .34 + vec2(.139,.87);
	if (all(greaterThan(uv,vec2(0.))) && all(lessThan(uv,vec2(1.)))) {
		vec4 f = textureLod(feder,uv,0.);
		c *= 1. - .61 * textureLod(feder,uv+vec2(.045,-.085),0.).a;
		c = mix(c, f.rgb * vec3(1.,.95,.8), f.a);
	}
	for (int i=0;i<2;i++) {
		vec2 m = q - (i==0 ? vec2(-.235,.34) : vec2(-.17,.38));
		c *= 1. - .72 * smoothstep(.064,.034,length(m - vec2(-.009,.008)));
		vec2 d = (i==0 ? m : vec2(m.y,-m.x)) / .125 + .5;
		if (all(greaterThan(d,vec2(0.))) && all(lessThan(d,vec2(1.)))) {
			vec4 g = textureLod(taler,d,0.);
			c = mix(c,g.rgb * vec3(.95,.86,.72),g.a);
		}
	}
	return kerze(c,q - vec2(1.215,.185));
}
/// The table and on it the sheet, still without a map. `blatt`: how much of this point is paper.
vec3 lege(vec2 p, vec2 q, out float blatt) {
	// The table: boards with their grain.
	float brett = floor(p.y / (seite * 0.21));
	float maser = wolke(vec2(p.x * 0.004 + brett * 13.0, p.y * 0.085)) * 0.6 + wolke(vec2(p.x * 0.02 + brett * 5.0, p.y * 0.35)) * 0.4;
	float fuge = smoothstep(0.0, 3.0, min(mod(p.y, seite * 0.21), seite * 0.21 - mod(p.y, seite * 0.21)));
	float eiche = textureLod(holz, q * vec2(.86,1.9) + brett * .71,0.).r;
	vec3 c = mix(vec3(.12,.059,.035), vec3(.48,.263,.148), maser) * (.23 + .77 * fuge) * (.8 + .28 * zufall(vec2(brett)));
	c *= .12 + 1.62 * eiche * eiche;
	if (q.x < -.04 || q.x > 1.04) { c = tischzeug(c,q); }
	// The sheet and its shadow. Its rim is torn, not cut.
	float riss = (wolke(q * 9.0) - 0.5) * 0.022 + (rausch(q * 60.0) - 0.5) * 0.006;
	vec2 r = abs(q - 0.5) - 0.5;
	float rand = max(r.x, r.y) + riss;
	vec2 s = abs(q - 0.5 - vec2(0.012, 0.016)) - 0.5;
	c *= mix(1.0, 0.35, smoothstep(0.035, -0.01, max(s.x, s.y) - 0.0225 * buch));
	float px = 1.0 / seite;
	if (buch > 0.0) {
		// Leather all around, and on it the edges of the other leaves.
		vec2 b = abs(q - 0.5) - 0.5225;
		float deckel = max(b.x, b.y);
		float korn = rausch(q * 95.0) * 0.6 + rausch(q * 210.0) * 0.4;
		vec3 leder = vec3(0.30, 0.125, 0.075) * (0.70 + 0.55 * korn) * mix(0.55, 1.0, smoothstep(0.0, -0.008, deckel));
		c = mix(c, leder, smoothstep(px, -px, deckel));
		float lagen = max(b.x, b.y) + 0.011;
		vec3 rand_blatt = vec3(0.70, 0.58, 0.40) * (0.62 + 0.38 * step(0.45, fract(lagen * 230.0)));
		c = mix(c, rand_blatt, smoothstep(px, -px, lagen));
	}
	blatt = smoothstep(px, -px, rand);
	if (blatt > 0.0) {
		float fleck = wolke(q * 4.0 + 11.0);
		vec3 papier = mix(vec3(0.80, 0.68, 0.47), vec3(0.93, 0.84, 0.65), fleck) * (0.97 + 0.05 * rausch(q * 180.0));
		papier *= mix(0.62, 1.0, smoothstep(0.0, 0.05, -rand));
		c = mix(c, rahmen(papier, q, px), blatt);
	}
	return c;
}
/// When the pen comes by, how far inside the rim of the map, and how far from the track of the cart.
vec3 miss(vec2 q) {
	// The map leaves a rim of bare paper.
	vec2 k = (q - 0.5) / 0.90 + 0.5;
	float innen = smoothstep(0.0, 0.035, 0.5 - max(abs(k.x - 0.5), abs(k.y - 0.5)) - (wolke(q * 14.0) - 0.5) * 0.03);
	// Drawn first is what lies near the way in.
	float nah = 10.0;
	for (int i = 0; i <= 8; i++) {
		float t = float(i) / 8.0;
		nah = min(nah, distance(q, weg(t)) * 0.95 + t * 0.42);
	}
	return vec3(nah + (wolke(q * 6.0) - 0.5) * 0.20, innen, spur(q).x);
}
/// Clouds that fly past the eye: three layers, each comes out of the middle, grows and is gone.
vec4 wolken(vec2 p, float u) {
	float a = 0.0, hell = 0.0;
	for (int i = 0; i < 4; i++) {
		float f = float(i);
		float s = (u - 0.10 - f * 0.13) / 0.52;
		if (s <= 0.0 || s >= 1.0) {
			continue;
		}
		float nah = 0.35 + 3.2 * s * s;
		vec2 q = p / nah;
		vec2 dreh = mat2(vec2(cos(f), sin(f)), vec2(-sin(f), cos(f))) * q * 2.6 + f * 17.0;
		float w = wolke(dreh + 0.7 * vec2(wolke(dreh * 1.7 + 4.0), wolke(dreh * 1.7 + 9.0)));
		float dick = smoothstep(0.40, 0.74, w + 0.10 - 0.05 * f) * smoothstep(0.0, 0.25, s) * (1.0 - smoothstep(0.55, 1.0, s));
		float l = 0.80 + 0.30 * smoothstep(0.45, 0.8, w) - 0.18 * smoothstep(0.1, -0.6, -q.y);
		hell = mix(hell, l, dick);
		a = a + dick * (1.0 - a);
	}
	return vec4(vec3(hell / max(a, 0.001)), a);
}
void fragment() {
	vec2 p = UV * mass;
	if (vorlage == 1 || vorlage == 2) {
		vec2 q = (p - mitte) / seite + 0.5;
		float blatt;
		COLOR = vec4(vorlage == 1 ? lege(p, q, blatt) : miss(q), 1.0);
	} else {
	vec2 aus = (p - mass * 0.5) / mass.y;
	p = mass * 0.5 + (p - mass * 0.5) / (1.0 + 1.5 * sturz + 7.0 * sturz * sturz * sturz);
	if (sturz > 0.62) {
		// Nothing but clouds is left of the room.
		vec4 w = wolken(aus, sturz);
		COLOR = vec4(w.rgb * mix(vec3(0.16, 0.20, 0.31), vec3(1.0, 0.985, 0.96), tag), w.a * COLOR.a);
	} else {
	// The lantern stands at the upper right and is never quite still.
	float flackern = 1.0 + 0.045 * sin(uhr * 7.3) * sin(uhr * 2.9 + 1.0) + 0.03 * sin(uhr * 13.7);
	vec2 zur = (p - (mitte + vec2(.715, -.315) * seite)) / seite;
	float licht = .46 + .64 * flackern / (1.0 + 2.3 * dot(zur, zur));
	vec2 q = (p - mitte) / seite + 0.5;
	bool ruht = vorlage == 3 && sturz <= 0.0;
	float blatt = 1.0;
	vec3 c = ruht ? texelFetch(tisch, ivec2(FRAGCOORD.xy), 0).rgb : lege(p, q, blatt);
	// Bare paper lies all around the map and the track, so no corner of the table shows through them.
	if (blatt > 0.0 && max(abs(q.x - 0.5), abs(q.y - 0.5)) < 0.5) {
		vec3 z = ruht ? texelFetch(zahlen, ivec2(FRAGCOORD.xy), 0).rgb : miss(q);
		vec3 blattfarbe = c;
		if (z.y > 0.0) {
			vec2 k = (q - 0.5) / 0.90 + 0.5;
			vec3 bild = textureLod(karte, k, 0.0).rgb;
			float h = 1.0 / 768.0;
			vec3 grau = vec3(0.3, 0.55, 0.15);
			float dx = dot(texture(karte, k + vec2(1.3 * h, 0.0)).rgb - texture(karte, k - vec2(1.3 * h, 0.0)).rgb, grau);
			float dy = dot(texture(karte, k + vec2(0.0, 1.3 * h)).rgb - texture(karte, k - vec2(0.0, 1.3 * h)).rgb, grau);
			float kontur = smoothstep(0.025, 0.16, length(vec2(dx, dy)));
			float stand = weit * 1.42 - 0.08;
			float tinte = smoothstep(0.03, -0.03, z.x - stand) * da * z.y;
			float farbe = smoothstep(0.10, -0.04, z.x - stand + 0.15) * da * z.y;
			blattfarbe = mix(c, c * vec3(0.30, 0.21, 0.15), kontur * tinte * 0.85);
			vec3 bunt = mix(bild, vec3(dot(bild, grau)), 0.12) * mix(vec3(1.0), c * 1.12, 0.55);
			// Where the wash ends the colour is still wet and dark.
			float nass = smoothstep(0.10, 0.0, abs(z.x - stand + 0.15)) * da * z.y;
			blattfarbe = mix(blattfarbe, bunt * (1.0 - 0.28 * kontur), farbe * 0.93) * (1.0 - 0.10 * nass);
		}
		// The track of the cart: dashes in sepia.
		if (z.z < 0.006) {
			vec2 am = spur(q);
			float strich = smoothstep(0.0052, 0.0034, am.x) * smoothstep(0.40, 0.52, abs(fract(am.y * 17.0) - 0.5) + 0.22) * step(am.y, weit - 0.02);
			blattfarbe = mix(blattfarbe, vec3(0.33, 0.10, 0.05), strich * 0.9);
		}
		c = mix(c, blattfarbe, blatt);
	}
	// Warm where the lantern reaches, dark in the corners of the room.
	c *= mix(vec3(0.16, 0.10, 0.09), vec3(1.16, 1.0, 0.80), clamp(licht, 0.0, 1.2));
	// The flame is the only part of the still life that moves.
	vec2 flamme = zur + vec2(.006,.014);
	flamme.x += .005 * sin(uhr * 3.2) + flamme.y * .12;
	float docht = length(flamme * vec2(1.,.68));
	c *= 1. - .6 * smoothstep(.45,1.3,length(aus));
	c += vec3(1.,.46,.11) * flackern * (.30 * exp(-9.8 * length(flamme)) + .50 * exp(-41. * docht));
	c += vec3(1.,.93,.75) * smoothstep(.013,.005,docht);
	float a = COLOR.a;
	if (sturz > 0.0) {
		// The paper gives way from the middle.
		float loch = smoothstep(0.0, 0.16, sturz * 2.1 - 0.42 - length(aus) - 0.30 * (wolke(aus * 5.0) - 0.5));
		vec4 w = wolken(aus, sturz);
		vec3 rand = vec3(1.0, 0.72, 0.40) * smoothstep(0.0, 0.5, loch) * smoothstep(1.0, 0.5, loch);
		c += rand * 0.35 * tag;
		float papier = 1.0 - loch;
		a *= papier + w.a * (1.0 - papier);
		c = mix(c, w.rgb * mix(vec3(0.16, 0.20, 0.31), vec3(1.0, 0.985, 0.96), tag), w.a);
	}
	COLOR = vec4(c, a);
	}
	}
}
