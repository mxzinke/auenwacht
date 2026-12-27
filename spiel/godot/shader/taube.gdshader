// Pigeons (tauben.rs), one instance each. UV.x says what a corner belongs to: 1 head, 2 legs, 3 spread wing, 4 folded wing,
// UV.y how far out on the wing, UV2.x which side. INSTANCE_CUSTOM: how far the wings are open, sleep, its number, the beat 0-1.
shader_type spatial;
render_mode cull_disabled,vertex_lighting,ambient_light_disabled,specular_disabled;
#include "res://natur/fuge.gdshaderinc"
#include "res://natur/stand.gdshaderinc"
#include "res://natur/sonne.gdshaderinc"
varying float hals;
float los(float n) { return fract(sin(n*12.9898)*43758.547); }
mat2 dreh(float a) { float s=sin(a), c=cos(a); return mat2(vec2(c,s),vec2(-s,c)); }
void vertex() {
	int teil=int(UV.x+.5);
	float offen=INSTANCE_CUSTOM.x, schlaf=INSTANCE_CUSTOM.y, nr=INSTANCE_CUSTOM.z*37., fliegt=step(.02,offen);
	hals=float(teil==1 && VERTEX.y<.185);
	// Every few seconds it thinks of something else: looks elsewhere, picks at the stone, or preens.
	float t=TIME*.62+nr, k=floor(t), f=smoothstep(0.,.16,fract(t));
	float wohin=mix(los(k-1.),los(k),f)*2.-1.;
	float pickt=(1.-fliegt)*(1.-schlaf)*step(.72,los(k+7.))*sin(PI*smoothstep(.1,.9,fract(t)))*(.75+.25*sin(TIME*11.+nr));
	if(teil==3) {
		// The hand lags behind the arm.
		float phi=TAU*INSTANCE_CUSTOM.w, seite=UV2.x, l=UV.y*.33;
		float a=.12+(.75*offen)*sin(phi)+.12*(1.-offen), b=a+.62*offen*sin(phi-1.)-.05;
		float arm=min(l,.13), hand=l-arm;
		VERTEX.x=seite*(.03+arm*cos(a)+hand*cos(b));
		VERTEX.y+=arm*sin(a)+hand*sin(b);
		float n=hand>0. ? b : a;
		NORMAL=vec3(-seite*sin(n),cos(n),0.);
		if(fliegt<.5) VERTEX=vec3(0.,.11,0.);
	}
	if(teil==4 && fliegt>.5) VERTEX=vec3(0.,.11,0.);
	if(teil==2 && fliegt>.5) VERTEX=vec3(0.,.09,-.02);
	if(teil==1) {
		vec3 m=vec3(0.,.15,.09), p=VERTEX-m;
		float hoch=smoothstep(.13,.19,VERTEX.y);
		// Asleep the head sinks between the shoulders, in flight it stretches forward.
		float w=wohin*1.3*(1.-fliegt)*(1.-.8*schlaf)*(1.-pickt)*hoch;
		p.xz=dreh(-w)*p.xz;
		NORMAL.xz=dreh(-w)*NORMAL.xz;
		p.y-=hoch*(.030*schlaf+.032*fliegt);
		p.z+=hoch*(.022*fliegt-.018*schlaf);
		VERTEX=m+p;
	}
	if(teil!=2 && pickt>0.) {
		// It tips about its hips.
		vec3 m=vec3(0.,.075,0.), p=VERTEX-m;
		mat2 d=dreh(-pickt*(teil==1 ? 1.15 : .75));
		p.yz=d*p.yz;
		NORMAL.yz=d*NORMAL.yz;
		VERTEX=m+p;
	}
	if(teil!=2) {
		// It breathes, and sits lower when it sleeps.
		VERTEX.y+=(1.-fliegt)*(.0015*sin(TIME*3.+nr)-.022*schlaf);
	}
	SONNENWAERTS
}
void fragment() {
	SEITE
	vec3 farbe=COLOR.rgb;
	// Green from here, purple from there.
	farbe=mix(farbe,farbe.gbr*1.15,hals*smoothstep(.35,.95,abs(dot(NORMAL,VIEW))));
	ALBEDO=farbe*(1.-.2*nass);
	ROUGHNESS=.8;
	AO=FUGE;
	BELICHTE
}
