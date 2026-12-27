shader_type canvas_item;
global uniform vec2 wind;
// The smoke over the painted town: the same puffs as over the real one, on the same way and in the same wind (rauch.gdshader), seen by the same eye.
uniform sampler2D karte : filter_linear, repeat_disable;
uniform sampler2D rausch : filter_linear, repeat_enable;
uniform float uhr = 0.0;
uniform vec2 mass = vec2(1440.0, 900.0);
uniform float seiten = 2.3889;
uniform float brenn = 3.0777;
uniform vec3 fahrt = vec3(0.0);
uniform vec3 auge;
uniform mat3 achsen;
/// Since when the fires burn, in the same time as uhr. The first one is the baker's.
uniform float feuer = -99.0;
uniform vec3 farbe : source_color = vec3(0.8);
uniform float dichte = 1.0;
varying flat vec4 los;
varying vec2 bei;
varying flat float weit;
const float LEBEN = 6.5;

void vertex() {
	float nr = float(INSTANCE_ID);
	vec2 z = fract(sin(vec2(nr * 12.9898, nr * 78.233) + INSTANCE_CUSTOM.w * 43.0) * 43758.5453);
	float alter = fract(uhr / LEBEN + INSTANCE_CUSTOM.w);
	float t = alter * LEBEN;
	// Whatever would have left the chimney before the fire was lit is not there.
	float kamin = floor(nr / 34.0);
	float wann = feuer + (kamin < 25.0 ? 1.4 + fract(kamin * 0.618) * 4.2 : 0.0);
	float da = step(wann, uhr - t);
	vec3 p = INSTANCE_CUSTOM.xyz + vec3(0.0, 0.87 * t + 0.015 * t * t, 0.0);
	p.xz += wind * (5.6 * alter * alter + 0.75 * alter);
	p.y -= 2.4 * smoothstep(0.9, 2.4, length(wind)) * alter * alter;
	p.xz += vec2(sin(p.y * 2.0 + uhr), cos(p.y * 1.7 + uhr)) * 0.19 * alter + (z - 0.5) * 0.5 * alter;
	vec3 v = transpose(achsen) * (p - auge) - fahrt;
	weit = -(v.z + fahrt.z);
	float gross = 2.3 * mix(0.18, 1.0, alter) * (1.0 + 0.75 * z.x);
	float s = brenn / max(-v.z, 0.1) * mass.y * 0.5 * max(1.0, mass.x / mass.y / seiten);
	float w = (z.y - 0.5) * 6.283;
	vec2 ecke = mat2(vec2(cos(w), sin(w)), vec2(-sin(w), cos(w))) * VERTEX;
	vec2 punkt = mass * 0.5 + vec2(v.x, -v.y) * s + ecke * gross * s * da;
	// Where this puff would be in the picture, to see what stands before it.
	vec2 q = (vec2(v.x, v.y) + fahrt.xy) / weit * brenn;
	vec2 mitte = mass * 0.5 + vec2(v.x, -v.y) * s;
	bei = vec2(q.x / seiten, -q.y) * 0.5 + 0.5 + (punkt - mitte) / vec2(mass.y * seiten, mass.y);
	VERTEX = punkt;
	float a = alter < 0.12 ? alter / 0.12 * 0.42 : alter < 0.55 ? mix(0.42, 0.22, (alter - 0.12) / 0.43) : 0.22 * (1.0 - (alter - 0.55) / 0.45);
	los = vec4(z, alter, a * dichte * da * (1.0 - smoothstep(95.0, 150.0, weit)));
}
void fragment() {
	float davor = 14.0 / max(texture(karte, bei).r, 0.02);
	float frei = smoothstep(-1.4, 0.4, davor - weit);
	float zeit = uhr * 0.03;
	float grob = texture(rausch, UV * 0.5 + los.xy + vec2(0.0, zeit)).r;
	float fein = texture(rausch, UV * 1.15 + los.yx + (grob - 0.5) * 0.4 - zeit).g;
	float huelle = 1.0 - smoothstep(0.1, 1.0, length(UV - 0.5) * 2.0 + (grob - 0.5) * 0.75);
	float jung = 1.0 - smoothstep(0.0, 0.35, los.z);
	float dicht = huelle * mix(0.42 + 1.05 * (grob * 0.45 + fein * 0.55), 0.80 + 0.35 * fein, jung * 0.75);
	float fort = 0.46 * los.z;
	COLOR = vec4(farbe * (0.84 + 0.30 * fein), los.w * 1.35 * smoothstep(0.02 + fort, 0.86 + fort * 0.6, dicht) * frei * COLOR.a);
}
