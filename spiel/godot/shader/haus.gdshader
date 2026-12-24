// Every part of a house knows when it is built. Colours come divided by three.
shader_type spatial;
render_mode cull_back;
uniform sampler2DArray bild : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2DArray bild_n : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2DArray bild_r : hint_roughness_g, filter_linear_mipmap, repeat_enable;
uniform float tiefe = 1.0;
instance uniform float fortschritt = 1.0;
instance uniform vec4 tonung = vec4(1.0, 1.0, 1.0, 0.0);
global uniform float schnee;
global uniform float nass;
global uniform float tageslicht;
varying float oben;
varying float sockel;

void vertex() {
	if (UV2.x > fortschritt + 0.0005) {
		VERTEX = vec3(0.0);
	}
	sockel = smoothstep(-.06,.62,VERTEX.y);
	oben = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz).y;
}
void fragment() {
	vec3 uv = vec3(UV, floor(UV2.y + .5));
	vec3 farbe = texture(bild, uv).rgb * COLOR.rgb * 3.0;
	float weiss = schnee * smoothstep(0.35, 0.6, oben);
	farbe *= mix(1.0, 0.72, nass * (1.0 - weiss));
	ALBEDO = mix(mix(farbe, vec3(0.82, 0.87, 0.93), weiss), tonung.rgb, tonung.a);
	NORMAL_MAP = texture(bild_n, uv).rgb;
	NORMAL_MAP_DEPTH = tiefe * (1.0 - weiss * 0.7);
	ROUGHNESS = mix(texture(bild_r, uv).g, 0.45, nass * 0.6 * (1.0 - weiss));
	float film=nass*(1.-weiss)*step(3.5,uv.z)*step(uv.z,6.5)*smoothstep(.18,.78,oben);
	ROUGHNESS=mix(ROUGHNESS,.22,film);
	SPECULAR=.3+.44*film;
	// Only the raised lips and ridge tiles catch the cool skylight.
	if (tageslicht < 1. && uv.z >= 4. && uv.z <= 5. && oben > .19) {
		float saum = smoothstep(.172,.25,UV2.y-uv.z);
		float first = smoothstep(.91,.957,oben);
		float nacht = (1.-tageslicht)*(1.-weiss)*(1.-tonung.a);
		float glanz = (.095 + .175*saum + .44*first)*(.44+4.4*farbe.r);
		EMISSION = vec3(.018,.041,.070)*glanz*nacht;
	}
	if (film>.01) {
		float glanz=1.-abs(dot(NORMAL,VIEW));
		EMISSION+=vec3(.077,.125,.18)*film*glanz*glanz*(.13+.87*tageslicht);
	}
	AO = COLOR.a * mix(.57,1.,sockel);
	AO_LIGHT_AFFECT = 0.35;
}
