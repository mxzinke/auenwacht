// The linen of a tent (zimmerei/src/lagerplatz.rs). It breathes in the wind, its flaps swing on their hinges, sun and lantern shine
// through the weave, and when the poles are drawn it falls, is folded and rolled up.
shader_type spatial;
render_mode cull_disabled,vertex_lighting,ambient_light_disabled,specular_disabled;
#include "res://natur/kante.gdshaderinc"
uniform sampler2DArray bild : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2DArray bild_n : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
// How far the flaps are open; how far it has come down; how far it is rolled up; how much of the lantern shines.
instance uniform vec4 stand = vec4(1.,0.,0.,0.);
// Where the lantern hangs, and from where to where the cloth is rolled.
instance uniform vec3 laterne = vec3(0.,1.5,0.);
instance uniform vec2 bahn = vec2(1.7,-1.8);
#include "res://natur/wind.gdshaderinc"
#include "res://natur/stand.gdshaderinc"
#include "res://natur/schnee.gdshaderinc"
#include "res://natur/sonne.gdshaderinc"
varying vec3 ort;
varying float dicht;
// Lies on the ground, in folds.
varying float faltig;

vec3 gedreht(vec3 v, vec3 a, float w) {
	return v*cos(w)+cross(a,v)*sin(w)+a*dot(a,v)*(1.-cos(w));
}
void vertex() {
	float los=fract(dot(MODEL_MATRIX[3].xz,vec2(.37,.71)))*6.283;
	vec2 luft=brise(MODEL_MATRIX[3].xz);
	float kraft=min(length(luft),2.4);
	vec3 von=mat3(MODEL_MATRIX)*vec3(0.,0.,1.);
	float vorn=dot(normalize(von.xz),luft);
	float steht=1.-smoothstep(0.,.35,stand.y);
	if (CUSTOM0.w>0.) {
		// A flap. Closed it still breathes, half open it beats, and wind from ahead pushes it in.
		vec3 d=CUSTOM0.xyz, a=CUSTOM1.xyz, rand=VERTEX-d;
		float lang=length(d);
		float schlag=CUSTOM1.w*(.10+.17*kraft)*(sin(TIME*2.3+los)+.45*sin(TIME*5.1+los*2.+lang*3.));
		float w=stand.x*CUSTOM0.w+schlag*(.25+.75*stand.x)-.14*CUSTOM1.w*vorn*(1.-stand.x);
		w=max(w,-.12);
		// Open it falls into folds.
		float eng=stand.x*(.42-.15*CUSTOM1.w);
		// They fan out from the top, and away from the side of the tent when it is thrown right back.
		float quer=-UV2.y, tief=stand.x*.05*min(lang*2.5,1.);
		vec3 n=normalize(cross(a,d)+vec3(0.,0.,1e-4)), hin=d/max(lang,.02);
		float falten=quer*20.+.5*sin(UV.y*1.7+los);
		d=d*(1.-eng)-n*tief*(.5+.5*sin(falten));
		VERTEX=rand+gedreht(d,a,w);
		NORMAL=normalize(gedreht(NORMAL+hin*tief*10.*quer/max(lang,.15)*cos(falten),a,w));
	}
	// The wind stands on one side of it: there it is pressed in, and waves run over it.
	vec3 aus=normalize(MODEL_NORMAL_MATRIX*NORMAL);
	float druck=-dot(aus.xz,luft);
	float welle=sin(dot(VERTEX,vec3(2.1,1.3,2.7))-TIME*(2.1+1.2*kraft)+los)+.5*sin(dot(VERTEX,vec3(5.3,-2.1,4.7))-TIME*5.3+los);
	VERTEX+=NORMAL*UV2.x*steht*(kraft*.022*welle-.035*druck);
	NORMAL=normalize(NORMAL+vec3(cos(VERTEX.x*3.+VERTEX.z*2.-TIME*(2.1+1.2*kraft)+los),0.,sin(VERTEX.z*3.1-TIME*3.+los))*UV2.x*kraft*.05*steht);
	faltig=0.;
	if (stand.y>0.) {
		// The front pole goes first. The air under it holds it up a little, then it lies.
		float s=clamp((VERTEX.z-bahn.y)/(bahn.x-bahn.y),0.,1.);
		float t=clamp(stand.y*1.7-.7*(1.-s),0.,1.);
		float fall=t*t*(3.-2.*t);
		vec3 q=CUSTOM2.xyz;
		vec3 p=mix(VERTEX,q,fall);
		p.y=mix(VERTEX.y,q.y,pow(t,1.6));
		p+=NORMAL*sin(3.1416*t)*(.16+.05*sin(TIME*7.+VERTEX.x*4.));
		p.y=max(p.y,q.y*fall);
		faltig=fall;
		if (stand.z>0.) {
			// Both sides are laid to the middle.
			float legt=smoothstep(0.,.4,stand.z), seite=sign(p.x), b=.62;
			float ueber=max(abs(p.x)-b,0.);
			float w=legt*3.0;
			if (ueber>0.) {
				p.x=seite*(b+ueber*cos(w)*(1.-.12*legt));
				p.y+=ueber*sin(w)+.03*legt*(1.+ueber);
			}
			p.y*=1.-.45*legt;
			// Then it is rolled from the back, and lies before the doorway in the end.
			float r=smoothstep(.34,1.,stand.z);
			float bis=mix(bahn.y-.3,bahn.x+.1,r), weg=bis-p.z;
			float dick=.07+.105*sqrt(r);
			if (weg>0. && r>0.) {
				float a=weg/dick, innen=dick*max(1.-.035*a,.25)-p.y*.3;
				p.z=bis-sin(a)*innen;
				p.y=dick-cos(a)*innen;
				NORMAL=normalize(vec3(0.,-cos(a),-sin(a))+NORMAL*.15);
			}
			p.x+=.03*sin(p.z*8.+p.y*21.)*r;
		}
		VERTEX=p;
		NORMAL=normalize(mix(NORMAL,vec3(.25*sin(q.x*9.+q.z*5.),1.,.25*cos(q.z*8.-q.x*4.)),faltig*(1.-smoothstep(.4,.7,stand.z))));
	}
	ort=VERTEX;
	dicht=max(UV2.y,0.);
	SONNENWAERTS
}
void fragment() {
	SEITE
	vec2 faden=UV*1.15;
	vec3 gewebe=texture(bild,vec3(faden,6.)).rgb;
	vec3 farbe=gewebe*COLOR.rgb*3.;
	float fein=1.-smoothstep(.004,.02,fwidth(UV.x));
	bool flick=UV.x>90.;
	float naht=0.;
	if (flick) {
		// Big stitches round the edge of a patch, no two alike.
		vec2 q=abs(UV-100.);
		float rand=max(q.x,q.y), laengs=q.x>q.y ? UV.y : UV.x;
		float stich=step(.42,fract(laengs*3.7+.2*sin(laengs*11.)));
		naht=smoothstep(.80,.84,rand)*(1.-smoothstep(.95,.99,rand))*stich*fein;
		farbe*=mix(1.,.62,smoothstep(.93,1.,rand));
		farbe=mix(farbe,vec3(.62,.47,.27),naht*.8);
	} else {
		// Widths of cloth sewn together, a double seam with a shadow beside it, and a hem.
		float breit=.78, a=abs(fract(UV.x/breit+.5)-.5)*breit;
		float b=max(fwidth(UV.x),.004);
		float saum=max(1.-smoothstep(.012,.012+b,a),1.-smoothstep(.045,.045+b,UV.y));
		float faden1=1.-smoothstep(.003,.003+b,abs(a-.021));
		farbe*=1.-.20*saum-.26*faden1*fein*step(.35,fract(UV.y*28.));
		naht=saum*.7;
	}
	// Where rain has run down for weeks, and where the hands always take hold; earth has splashed up on the hem.
	// No two widths come from the same bale.
	if (!flick) farbe*=.93+.13*fract(sin(floor(UV.x/.78+.5)*12.9898)*43758.547);
	float fleck=texture(bild,vec3(ort.xz*.16+ort.y*vec2(.11,-.07),2.)).r;
	float bahnen=texture(bild,vec3(UV.x*.9,UV.y*.05,2.)).r;
	farbe*=mix(vec3(.74,.70,.62),vec3(1.10,1.08,1.04),smoothstep(.22,.72,fleck*.6+bahnen*.4));
	float dreck=(1.-smoothstep(.02,.42,ort.y+.30*(fleck-.4)))*(1.-faltig*.7);
	farbe=mix(farbe,farbe*vec3(.52,.42,.31),dreck*.75);
	vec3 aufwaerts=mat3(INV_VIEW_MATRIX)*NORMAL;
	bool innen=!FRONT_FACING;
	// Soaked linen goes dark, along the ridge and in the bellies first.
	float feucht=nass*(innen ? .55 : 1.);
	float zieht=smoothstep(1.02-feucht*1.15,1.22-feucht*1.05,.55*fleck+.45*bahnen+.35*feucht);
	farbe*=mix(vec3(1.),vec3(.50,.47,.43),clamp(zieht*feucht*1.25,0.,1.));
	float weiss=0.;
	if (schnee>0. && !innen) {
		// It clings to the flat top and in the folds, the steep sides shed it in tongues.
		float sitz=aufwaerts.y+.42*(texture(bild,vec3(ort.xz*.35+ort.y*.1,2.)).r-.5)+.22*(bahnen-.5);
		weiss=schnee*smoothstep(.43,.52,sitz+.12*schnee);
		weiss*=mix(1.,smoothstep(.98-schnee,1.14-schnee,fleck+.2),1.-smoothstep(.7,.98,schnee));
	}
	vec3 flach=NORMAL;
	if (faltig>.5) {
		// Crumpled: the light breaks at every fold.
		vec3 k=normalize(cross(dFdy(VERTEX),dFdx(VERTEX)));
		k*=sign(dot(k,VIEW)+1e-5);
		NORMAL=normalize(mix(NORMAL*sign(dot(NORMAL,VIEW)+1e-5),k,.45));
	}
	NORMAL=erhaben(NORMAL,TANGENT,BINORMAL,texture(bild_n,vec3(faden,6.)).rg,1.1*(1.-weiss)*fein);
	ALBEDO=mix(farbe,schneeton(),weiss);
	ROUGHNESS=mix(.96,.62,feucht*(1.-weiss));
	SPECULAR=.2;
	// What comes through: less where it lies double, is wet or carries snow.
	float durch=(1.-.62*max(dicht,naht))*(1.-.35*feucht)*(1.-.85*weiss)*(1.-faltig);
	AO=min(FUGE,COLOR.a*(innen ? .34 : 1.));
	AO_LIGHT_AFFECT=.35;
	KANTEN(NORMAL,flach)
	HIMMELSGABE
	vec3 warm=ALBEDO*mix(vec3(1.),vec3(1.12,.86,.56),.8);
	if (innen) {
		// By day the whole tent is full of the light that falls through its cloth.
		EMISSION+=warm*durch*(.10*tageslicht)*himmelslicht(-aufwaerts).rgb*3.;
	}
	if (stand.w>.01) {
		vec3 zu=(MODEL_MATRIX*vec4(laterne,1.)).xyz-(INV_VIEW_MATRIX*vec4(VERTEX,1.)).xyz;
		float weit=length(zu), streift=abs(dot(aufwaerts,zu/max(weit,.05)));
		float flackert=1.+.05*sin(TIME*9.1+ort.x)*sin(TIME*4.3)+.03*sin(TIME*17.);
		float hell=stand.w*flackert*(.25+.75*streift)/(.35+weit*weit*1.15);
		// The threads show against the flame.
		vec3 glut=vec3(1.,.50,.17)*hell*durch*mix(vec3(1.),gewebe*2.4,.6)*mix(vec3(1.),COLOR.rgb*3./max(max(COLOR.r,COLOR.g),COLOR.b)*.34,.55);
		EMISSION+=glut*(innen ? 1.1 : .95);
	}
	float s=dot(NORMAL,mat3(VIEW_MATRIX)*sonnenlicht);
	// The sun from behind: the linen glows, seams and patches stay dark in it.
	ALBEDO=s>0. ? ALBEDO*sonnenseite(NORMAL,VIEW,mat3(VIEW_MATRIX)*sonnenlicht,ROUGHNESS) : warm*(-s)*.62*durch;
	FOG=dunstig(VERTEX,INV_VIEW_MATRIX,sonnenlicht);
}
