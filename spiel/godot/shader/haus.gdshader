// Every part of a house knows when it is built. Colours come divided by three.
shader_type spatial;
render_mode cull_back,vertex_lighting,ambient_light_disabled,specular_disabled;
#include "res://natur/kante.gdshaderinc"
uniform sampler2DArray bild : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2DArray bild_n : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2DArray bild_r : hint_roughness_g, filter_linear_mipmap, repeat_enable;
uniform float tiefe = 1.5;
instance uniform float fortschritt = 1.0;
instance uniform vec4 tonung = vec4(1.0, 1.0, 1.0, 0.0);
instance uniform vec3 kamin : instance_index(3) = vec3(0.);
// How many plants of a flower box are out.
instance uniform float bluete : instance_index(4) = 1.;
// Below this height a canopy keeps rain and snow off.
instance uniform float schirm : instance_index(5) = -99.;
// No two houses had their tiles from the same kiln.
instance uniform vec3 brand_eigen : instance_index(6) = vec3(1.);
// Where it has burnt, and how far: metres, plus ten for each twentieth of the glow at its rim.
instance uniform vec4 russ : instance_index(7) = vec4(0.);

// The board on its bracket: where it hangs, centimetres down from there, and metres to each side behind the point (Bau::schild).
instance uniform vec4 schild : instance_index(9) = vec4(0.);
// The cap of a mill: from which height on it turns, and how far it is turned.
instance uniform vec2 kappe : instance_index(10) = vec2(0.);

global uniform float jahresgang;
varying vec3 ort;
#include "res://natur/wind.gdshaderinc"
#include "res://natur/stand.gdshaderinc"
#include "res://natur/schnee.gdshaderinc"
varying float oben;
// Which way it faces: 1 into the weather, that is north west, 0 in its lee.
varying float luv;
varying float sockel;
varying float hoehe;
#include "res://natur/gestein.gdshaderinc"
#include "res://natur/sonne.gdshaderinc"

#include "res://shader/fahne.gdshaderinc"
void vertex() {
	ort=VERTEX;
	// What a gust makes of the wind at this house. Only what moves in it asks.
	vec2 hier=(UV2.y==6. || UV2.y==7.) && (UV.x<-900. || UV.x>=300.) ? brise(MODEL_MATRIX[3].xz) : wind;
	if(UV2.y==6. && UV.x<-900.) {
		// Washing on the line (Werk::haengt). UV.y tells how far below the line, each piece swings for itself.
		float u=UV.y*2., x=UV.x*2.+4000., nr=floor(x/10.);
		vec2 w=(vec4(hier.x,0.,hier.y,0.)*MODEL_MATRIX).xz;
		float kraft=clamp(length(hier),.25,1.8);
		w*=kraft/max(length(w),.001);
		float a=TIME*(1.9+.23*nr)+nr*2.1+MODEL_MATRIX[3].x, b=(x-nr*10.)*4.4-TIME*5.3+nr;
		vec2 q=w*u*(.15+.10*sin(TIME*.6+nr*.4)+.09*sin(a)+.05*sin(b));
		VERTEX.xz+=q;
		VERTEX.y+=dot(q,q)/max(2.*u,.05);
	} else if(UV2.y==6. && UV.x<-200.) {
		// The sail of a mill (Werk::segel), UV.x tells how far this corner lies from its stock. It is let out one after the other (bluete),
		// and rolled up it is a rope along the stock.
		float q=(UV.x+300.)*2.;
		vec2 u=sign(VERTEX.xy)*.70711;
		vec3 v=vec3(u.y,-u.x,-.17)*.98586, vorn=cross(v,vec3(u,0.));
		float s=dot(VERTEX.xy,u), w=q*5.2+s*1.3, seite=dot(NORMAL,vorn)>0. ? 1. : -1.;
		vec3 rolle=v*cos(w)+vorn*sin(w);
		float auf=smoothstep(0.,1.,bluete*1.6-.3+dot(u,vec2(.28,.14)));
		VERTEX=mix(VERTEX-v*(q-.17)+vorn*.03+rolle*.075,VERTEX,auf)+vorn*q*auf*(.5*(1.-auf)+q*.015*min(length(wind),1.8)*sin(TIME*7.3+s*4.7+q*2.));
		// The folds stay soft, or in a grazing sun every panel is a tone of its own.
		NORMAL=normalize(mix(-seite*rolle,mix(NORMAL,seite*vorn,.6),auf)+NORMAL*.001);
	} else if(UV2.y==6. && UV.x>=1950.) {
		// A ribbon on the maypole. It hangs by its upper end, UV.y tells how far down.
		float u=UV.y*2., nr=floor((UV.x-1999.)/5.);
		vec2 w=(vec4(hier.x,0.,hier.y,0.)*MODEL_MATRIX).xz;
		float kraft=clamp(length(hier),.3,1.6);
		w*=kraft/max(length(w),.001);
		float a=u*3.1-TIME*(2.3+.17*fract(nr*.618))+nr*1.9, b=u*6.7-TIME*4.1+nr*2.7;
		float boe=.75+.25*sin(TIME*.7+nr*.35);
		vec2 q=w*u*(.1+.12*u)*boe+vec2(w.y,-w.x)*u*(.075*sin(a)+.03*sin(b))+w*u*.06*cos(a+.8);
		VERTEX.xz+=q;
		VERTEX.y+=dot(q,q)/max(2.*u,.05);
		NORMAL.xz+=vec2(w.y,-w.x)*(.3*cos(a)+.2*cos(b));
		NORMAL=normalize(NORMAL);
	} else if(UV2.y==6. && UV.x>=1000. && UV.x<1800.) {
		// A young tree in the nursery (Werk::jungholz), UV.y tells how high up. Its leaves turn, thin out and fall one by one.
		float h=UV.y*2., nr=floor((UV.x-997.5)/5.), a=dot(VERTEX.xz,vec2(2.3,1.7));
		vec2 w=(vec4(hier.x,0.,hier.y,0.)*MODEL_MATRIX).xz;
		w*=min(1.,1.6/max(length(w),.001));
		VERTEX.xz+=h*h*(w*(.07+.05*sin(TIME*1.9+a))+vec2(w.y,-w.x)*.035*sin(TIME*3.1+a*1.7));
		if(UV.x<1745.) {
			float los=fract(nr*.618+.07);
			if(los>=bluete) VERTEX=vec3(0.);
			COLOR.rgb=mix(COLOR.rgb,COLOR.g*mix(vec3(1.75,.62,.09),vec3(1.7,1.12,.16),los),smoothstep(.45+.05*los,.54+.05*los,jahresgang));
		}
	} else if(UV2.y==6. && UV.x>=1900.) {
		// What hangs on a rope (Werk::pendel). UV.y tells how far below its wheel, two metres and a half swing in three seconds.
		float t=UV.y*2., ph=MODEL_MATRIX[3].x*.7+floor(UV.x-1900.)*1.7;
		vec2 w=(vec4(hier.x,0.,hier.y,0.)*MODEL_MATRIX).xz;
		w*=min(1.,1.7/max(length(w),.001));
		vec2 q=t*(w*(.045+.04*sin(TIME*2.+ph))+(vec2(w.y,-w.x)+.12)*.035*sin(TIME*2.17+ph*1.7));
		VERTEX.xz+=q;
		VERTEX.y+=dot(q,q)/max(2.*t,.05);
		// On a tree that lies or leans it hangs down all the same.
		VERTEX+=t*(vec3(0.,1.,0.)-MODEL_MATRIX[1].y*vec3(0.,1.,0.)-vec3(MODEL_MATRIX[0].y,0.,MODEL_MATRIX[2].y));
	} else if(UV2.y==6. && UV.x>=420. && UV.x<430.) {
		// Loose below a seam (Werk::lose), UV.y tells how far. The hem runs in waves and beats hardest in a gust.
		float t=UV.y*2.;
		vec2 w=(vec4(hier.x,0.,hier.y,0.)*MODEL_MATRIX).xz;
		w*=min(1.,2./max(length(w),.001));
		float a=dot(VERTEX.xz,vec2(1.7,1.5))+MODEL_MATRIX[3].x-TIME*6.1;
		vec2 q=w*t*(.16+.15*sin(a)+.07*sin(a*1.9-TIME*3.))+vec2(w.y,-w.x)*t*.06*sin(a*.7);
		// Before a post or a counter it cannot go back.
		if(UV.x>=425.) q.y=max(q.y,0.)+t*.09;
		VERTEX.xz+=q;
		VERTEX.y+=min(dot(q,q)/max(2.*t,.05),t*.5);
	} else if(UV2.y==6. && UV.x>=440. && UV.x<442.) {
		// An awning (Werk::gespannt): UV.x tells how far from the upper pole to the lower one, UV.y how deep it is. The wind lifts it
		// between them, and waves run down it. While it is put up it hangs as a roll where it has got to.
		float v=UV.x-440., s=sin(PI*v), kraft=min(length(hier),2.4), dreht=NORMAL.y<0. ? -1. : 1.;
		float a=v*6.3+VERTEX.x*1.9+MODEL_MATRIX[3].x-TIME*(2.6+kraft), b=v*11.-VERTEX.x*2.7-TIME*7.7;
		float hub=.030+.026*sin(a)+.010*sin(b);
		VERTEX.y+=kraft*s*hub;
		NORMAL=normalize(NORMAL-dreht*kraft*vec3(s*(.049*cos(a)-.027*cos(b)),0.,(PI*cos(PI*v)*hub+s*(.164*cos(a)+.11*cos(b)))/UV.y));
		float weg=max(v-clamp((fortschritt-.669)/.115,0.,1.),0.);
		if(weg>0.) {
			float r=.055+.03*weg, w=weg*UV.y/r;
			VERTEX.z+=r*sin(w)-weg*UV.y;
			VERTEX.y+=r*(1.-cos(w))+.622*weg;
			NORMAL=normalize(NORMAL+vec3(0.,cos(w),-sin(w))*.8*dreht);
		}
	} else if(UV2.y==6. && UV.x>=1800.) {
		// Ivy on a wall: gusts run up it, and each leaf lifts on its own.
		float boe=min(length(hier),1.6);
		// It always grows on the front, so away from the wall is z.
		VERTEX.z+=boe*(.018+.014*sin(VERTEX.y*2.3-TIME*2.1))*(.5+.5*sin(TIME*5.3+dot(floor(VERTEX*9.),vec3(1.7,2.3,.9))));
	} else if(UV2.y==6. && UV.x>=300.) {
		// One plant of a flower box. Older ones nod as a whole, those in a pot (Werk::topf) bend from their root: UV.y tells
		// which part this is and how far from the root.
		float nr=floor((UV.x-497.5)/5.), los=fract(nr*.618+.07), teil=floor(UV.y*.01);
		vec2 w=(vec4(hier.x,0.,hier.y,0.)*MODEL_MATRIX).xz;
		VERTEX.xz+=w*(teil>0. ? (UV.y-100.*teil)*2.*(.05+.07*sin(TIME*3.1+nr*1.3+UV.y*6.)) : .012+.014*sin(TIME*3.1+nr*1.3+VERTEX.x*2.));
		if(teil==3.) {
			// Fir for the cold months, where somebody looks after the box.
			if(bluete<0. || jahresgang>.02+.03*los && jahresgang<.72+.02*los) VERTEX=vec3(0.);
		} else if(los>=bluete) VERTEX=vec3(0.);
		else if(teil==2.) {
			// Primroses and violets in spring, asters and heather in autumn, in between what the house has chosen.
			vec3 frueh=los<.45 ? vec3(.68,.47,.05) : los<.75 ? vec3(.68,.64,.52) : vec3(.24,.17,.60);
			vec3 spaet=los<.35 ? vec3(.46,.13,.03) : los<.7 ? vec3(.33,.09,.42) : vec3(.55,.30,.46);
			float hell=max(COLOR.r,max(COLOR.g,COLOR.b))*1.5;
			COLOR.rgb=mix(mix(frueh*hell,COLOR.rgb,smoothstep(.15,.22,jahresgang+.03*los)),spaet*hell,smoothstep(.48,.55,jahresgang+.04*los));
		}
	} else if(UV2.y==6. && weht(UV.x)) wehe(UV.x,UV.y,wind,MODEL_MATRIX,VERTEX,NORMAL);
	else if(UV2.y==7. && UV.x<-900.) {
		// A weathercock (Werk::windfahne): u and v say how far this corner is from the pin. He looks into the wind,
		// jerks in the gusts, and when there is hardly any he does not know where to look.
		vec2 ab=vec2(UV.x+2000.,UV.y)*2., w=(vec4(hier.x,0.,hier.y,0.)*MODEL_MATRIX).xz;
		float kraft=length(w), uhr=TIME+MODEL_MATRIX[3].x*3.7;
		float a=.30*sin(uhr*.23)/(1.+2.5*kraft*kraft)+(.05+.06*min(kraft,2.2))*(sin(uhr*1.3)*sin(uhr*.41)+.35*sin(uhr*4.7)*sin(uhr*.9));
		vec2 d=mat2(vec2(cos(a),sin(a)),vec2(-sin(a),cos(a)))*(-w/max(kraft,.001));
		mat2 m=mat2(d,vec2(-d.y,d.x));
		VERTEX.xz+=m*ab-ab;
		NORMAL.xz=m*NORMAL.xz;
		TANGENT.xz=m*TANGENT.xz;
	}
	if (schild.w!=0.) {
		// Only the flat board, not the stones of the porch beside it.
		vec3 d=VERTEX-schild.xyz;
		vec2 quer=vec2(.9563,-.2924*sign(schild.w));
		if (d.y<.01 && d.y>-.01*floor(abs(schild.w))-.02 && abs(dot(d.xz,quer))<fract(abs(schild.w)) && abs(dot(d.xz,vec2(-quer.y,quer.x)))<.1) {
			// Swings to and fro on its hook, broadside to the wind the furthest, and squeaks a little askew.
			vec2 w=(vec4(brise(MODEL_MATRIX[3].xz),0.,0.).xzyw*MODEL_MATRIX).xz;
			float ph=MODEL_MATRIX[3].x*1.7;
			vec2 q=-d.y*vec2(w.x*.02*sin(TIME*2.6+ph)+w.y*.012*sin(TIME*1.1+ph),clamp(w.y,-2.6,2.6)*(.05+.055*sin(TIME*2.3+ph)));
			VERTEX.xz+=q;
			VERTEX.y+=dot(q,q)/max(-2.*d.y,.05);
		}
	}
	// The weathercock has already looked for the wind himself.
	if (kappe.x>0. && ort.y>kappe.x && (UV2.y!=7. || UV.x>-900.)) {
		float s=sin(kappe.y), c=cos(kappe.y);
		mat2 m=mat2(vec2(c,-s),vec2(s,c));
		VERTEX.xz=m*VERTEX.xz;
		NORMAL.xz=m*NORMAL.xz;
		TANGENT.xz=m*TANGENT.xz;
	}
	if (UV2.x > fortschritt + 0.0005) {
		VERTEX = vec3(0.0);
	}
	sockel = smoothstep(-.06,.62,VERTEX.y);
	hoehe = VERTEX.y;
	vec3 welt = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
	oben = welt.y;
	luv = clamp(.5 - dot(welt.xz, vec2(.62, .94)), 0., 1.);
	// Red clay beside green turf shouts: it gives a little of its colour away and keeps all of its brightness.
	if (UV2.y>3.5 && UV2.y<4.5 && COLOR.b<COLOR.r) COLOR.rgb=mix(vec3(dot(COLOR.rgb,vec3(.27,.59,.14))),COLOR.rgb,.84);
	SONNENWAERTS
}
void fragment() {
	SEITE
	vec3 uv = vec3(UV, floor(UV2.y + .5));
	vec3 ton = vec3(1.);
	if (UV.x<-200.) uv.xy=ort.xy*.5;
	bool plane=uv.z==6. && UV.x>=440. && UV.x<442.;
	if (plane) uv.xy=ort.xz*.5;
	// What hangs carries its rope in there, not its weave.
	else if (uv.z==6. && UV.x>=1900. && UV.x<1950.) uv.xy=vec2(ort.x+ort.z,ort.y)*.5;
	if (UV.x>=400. && (uv.z==4. || uv.z==5. || uv.z==8.)) {
		// Whole courses from afar. The tiles drawn here match the real ones: same corners, same kiln.
		float reihe=floor(UV.y), breit=fwidth(UV.x), hoch=fwidth(UV.y);
		float s=UV.x-500.+.5*mod(reihe,2.);
		vec2 q=vec2(fract(UV.y),fract(s));
		float fein=1.-smoothstep(.45,1.3,max(breit,hoch));
		vec2 eck=uv.z==4. ? vec2(.236,.275) : uv.z==5. ? vec2(.088,.124) : vec2(.08,.2);
		float rest=(1.-q.x)/eck.x+min(q.y,1.-q.y)/eck.y;
		float loch=1.-smoothstep(1.-breit*2.5,1.+breit*2.5,rest);
		// Behind a clipped corner lies the next course.
		if (rest<1.) { reihe+=1.; s+=mod(reihe,2.)-.5; q=vec2(0.,fract(s)); }
		vec2 los=fract(sin(vec2(floor(s)*12.9898+reihe*78.233,floor(s)*39.346+reihe*11.135))*vec2(43758.547,24634.63));
		vec3 brand=vec3(1.);
		if (uv.z==4. && COLOR.b<COLOR.r) brand=los.y<.16 ? vec3(1.12,1.55,1.25) : los.y<.32 ? vec3(.72,.62,.8) : los.y<.42 ? vec3(.86,1.08,1.25) : vec3(1.);
		else if (uv.z==5. && COLOR.b<COLOR.r) brand=los.y<.2 ? vec3(1.2,1.25,1.3) : los.y<.36 ? vec3(.74,.68,.66) : vec3(1.);
		else if (uv.z!=8.) brand=los.y<.12 ? vec3(1.7,1.25,.95) : los.y<.3 ? vec3(.8) : vec3(1.);
		float fuge=mix(.48,1.,smoothstep(0.,.05+breit,min(q.y,1.-q.y)))*mix(.52+.3*min(hoch,1.),1.,smoothstep(-.5*hoch,.30+.5*hoch,q.x));
		ton=mix(vec3(.98),brand*(.80+.54*los.x)*fuge*(1.-.35*loch*(1.-smoothstep(.4,1.,rest))),fein);
		uv.xy=vec2(q.x+reihe*.37,UV.x-500.)*.35;
	}
	if (uv.z==0. && UV.x>=700.) {
		// Bark (wald::stammholz): ridges that part and meet again, in metres around the trunk and along it.
		vec2 q=(UV-vec2(750.,0.))*2.;
		float wirr=texture(bild,vec3(q*.9,2.)).r*1.6+.5*texture(bild,vec3(q.yx*vec2(.8,2.1),0.)).r;
		float a=q.x*17.+wirr, b=.33*sin(q.y*23.+wirr*3.);
		float furche=min(abs(fract(a+b)-.5),abs(fract(a-b+.5)-.5));
		float weit=smoothstep(.2,.7,fwidth(q.x)*17.);
		ton=vec3(mix(mix(.42,1.3,smoothstep(.02,.2,furche)),1.05,weit));
		uv.xy=q.yx*vec2(.5,.8);
	} else if (uv.z==0. && UV.x>=450.) {
		// A sawn end (Werk::hirnholz): the grain runs around the heart, with a few cracks from there outwards.
		vec2 q=(UV-vec2(500.,0.))*2.;
		float r=length(q), w=atan(q.y,q.x);
		uv.xy=vec2(abs(w)*.11,r*1.5);
		float ring=sin(r*330.+2.2*sin(w*2.+r*9.)+1.3*sin(w*5.));
		ton=vec3(1.)*(1.+.17*ring*(1.-smoothstep(.25,.9,fwidth(r)*105.)))*mix(.78,1.,smoothstep(.004,.03,r));
	}
	vec3 farbe = texture(bild, uv).rgb * COLOR.rgb * 3.0 * ton;
	// Polished metal (Werk::blank): hammered, with the light and dark of long use, but without the gravel of the picture for iron.
	// A surface of its own like living rock, or every wall would pay for it.
#ifdef BLANK
	const bool blank=true;
#else
	const bool blank=false;
#endif
	if (blank) {
		float beule=texture(bild,vec3(ort.xz*.9+ort.y*vec2(.7,-.4),2.)).r;
		farbe=COLOR.rgb*3.*(.36+.30*beule);
		// In the open it goes brown, and green where the water runs off.
		farbe=mix(farbe,vec3(.17,.33,.25)*(.6+.8*beule),step(4.,hoehe)*smoothstep(.30,.50,.6*beule+.4*texture(bild,vec3(ort.xz*vec2(2.1,1.7),2.)).r)*.8);
	}
	// Rain splashes earth against the foot of a rendered wall.
	else if (uv.z==2.) farbe*=mix(vec3(.80,.74,.66),vec3(1.),smoothstep(.25,1.15,hoehe+.5*(texture(bild,vec3(ort.xz*.4+ort.y*.21,2.)).r-.5)));
	if (uv.z==4. || uv.z==5.) {
		// Sun and moss take the blue ones too, only less, and grey shingles stay grey.
		vec3 eigen=mix(vec3(1.),brand_eigen,COLOR.b>=COLOR.r ? .3 : uv.z==5. ? .4 : 1.);
		float wetter=texture(bild,vec3(ort.xz*.045+ort.y*.05+eigen.gb,2.)).r;
		farbe*=eigen*mix(vec3(.80,.84,.90),vec3(1.16,1.13,1.04),smoothstep(.25,.75,wetter));
		// The moon takes the colour out of blue tiles, else they glow among the red ones that go black.
		if (COLOR.b>COLOR.r) farbe=mix(farbe,dot(farbe,vec3(.3,.45,.25))*vec3(.86,.93,1.06),.7*(1.-tageslicht));
	}
	// Living rock is the same stone as in the valley, whatever stands around it. A surface of its own, see formen.rs.
#ifdef FELS
	const bool fels=true;
#else
	const bool fels=false;
#endif
	vec3 glatt,rau;
	if (fels) {
		vec3 p=(INV_VIEW_MATRIX*vec4(VERTEX,1.)).xyz;
		glatt=normalize(mat3(INV_VIEW_MATRIX)*NORMAL);
		rau=felsrelief(p,glatt,1.-smoothstep(25.,70.,-VERTEX.z));
		// Where the sun never comes moss climbs the steep faces too.
		float nord=smoothstep(.15,.9,-glatt.z);
		farbe=steinfarbe(p,rau+vec3(0.,.5*nord,0.),.55+.4*nord)*COLOR.rgb*3.;
	}
	if (uv.z==6. && weht(UV.x)) farbe=texture(bild,uv).rgb*fahnenfarbe(UV,COLOR.rgb*3.);
	// The lower half of the channel means: under a roof.
	float schatten = COLOR.a<.475 ? COLOR.a/.45 : COLOR.a*2.-1.;
	float frei = step(.475,COLOR.a);
	// Trodden ground (Werk::zertreten) has no hard edge under the eaves: snow and rain drift in a little way.
	bool getreten = uv.z==7. && UV.y>=450.;
	if (getreten) {
		schatten = 1.;
		frei = nass+schnee>0. ? smoothstep(.25,.55,COLOR.a+.45*(texture(bild,vec3(ort.xz*.31,2.)).r-.5)) : 1.;
	}
	frei *= step(schirm, ort.y);
	float feucht = nass * frei;
	// Water in a trough (Werk::wasser): the wind draws streaks over it, and each drop leaves a ring.
	if (uv.z==7. && UV.y<=-1450.) {
		vec2 q=ort.xz*.35, l=TIME*wind*.02;
		farbe*=clamp(1.+3.5*(textureLod(bild,vec3(q-l,2.),1.).r-textureLod(bild,vec3(q.yx*1.6+l.yx+TIME*.004,2.),1.).r),.4,2.2);
		if (regen*frei>.01) {
			vec2 feld=ort.xz*4.5+vec2(0.,.5*step(1.,mod(ort.x*4.5,2.))), los=fract(sin(dot(floor(feld),vec2(12.99,78.23)))*vec2(43758.5,24634.6));
			float t=fract(TIME*(.8+.5*los.x)+los.y);
			float ring=1.-smoothstep(.0,.07,abs(length(fract(feld)-.5)-.45*t));
			farbe+=vec3(.10,.125,.13)*ring*(1.-t)*min(regen*1.5,1.)*(.15+.85*tageslicht);
		}
	}
	float weiss = 0.;
	if (schnee>0.) {
		weiss = schnee * frei * smoothstep(0.35, 0.6, oben);
		if (fels) weiss=schnee*frei*felsschnee((INV_VIEW_MATRIX*vec4(VERTEX,1.)).xyz,glatt,rau);
		// A table that is wiped (Werk::gewischt).
		if (uv.z==1. && UV.x>=450.) weiss=0.;
		// Over the fire of an oven it melts as it falls (Werk::geschuettet).
		if (uv.z==3. && UV.y<=-450.) weiss=0.;
		// On turf it holds where a board has long let it slide.
		if (uv.z==7. && COLOR.g>COLOR.r) weiss=max(weiss,schnee*frei*smoothstep(-.05,.30,oben+.3*(texture(bild,vec3(ort.xz*.31,2.)).r-.5)));
		// Snow also bridges the short risers between the courses of a roof.
		if (uv.z==4. || uv.z==5. || uv.z==8. && UV.y>-450.) weiss=max(weiss,.72*schnee*smoothstep(-.75,-.2,oben));
		// Dung is warm inside (Werk::geschuettet), only here and there a flake lasts.
		if (uv.z==7. && UV.y<=-450. && UV.y>-1450.) weiss*=.8*smoothstep(.60,.70,texture(bild,vec3(ort.xz*.55,2.)).r);
		if (weiss>.001 && (uv.z==4. || uv.z==5. || uv.z==8.)) {
			// Melt darkens the lower course first. Each tile lip holds a ridge of powder.
			float naht=smoothstep(.15,.256,UV2.y-uv.z);
			float drift=texture(bild,vec3(ort.xz*.19,2.)).r;
			float dist=length(ort.xz-kamin.xz)+.12*(drift-.55);
			// Around a warm chimney it lies thinner, but no bare circle of clay shines out of the white.
			weiss*=1.-.45*kamin.y*(1.-smoothstep(.42,.78,dist+.5*(drift-.55)));
			weiss*=clamp(.83+.12*naht+.15*drift,.79,1.);
			// Even a full cover has slid off here and there: a house stays known by the colour of its roof.
			float halt=.62*texture(bild,vec3(ort.xz*.052+ort.y*.06,2.)).r+.28*drift+.14*luv+.07*naht+.15*flocken;
			weiss*=1.-.94*(1.-smoothstep(HALT,HALT+.03,halt));
			// Under a closed cover there is no rime to work out.
			if (schnee<.98) {
				// The first frost is rime: it sits on lips and ridges and on the weather side, in patches with clean tiles between.
				// Spread evenly over red clay it would only turn the roof lilac.
				// The patches carry it, near and far: a lip that decides alone turns every roof into a striped awning.
				float fern=smoothstep(26.,75.,-VERTEX.z);
				float sitz=.015+.17*luv+mix(.50,.60,fern)*texture(bild,vec3(ort.xz*.052+ort.y*.06,2.)).r+mix(.21,.18,fern)*drift;
				// From far off a mottled roof is noise: there one whole side goes white before the next, the weather side first.
				float ganz=texture(bild,vec3(ort.xz*.014,2.)).r;
				sitz=mix(sitz,.30*luv+.50*ganz+.05*drift+.15*flocken,smoothstep(40.,95.,-VERTEX.z));
				weiss=mix(weiss/schnee*mix(.90,.74,fern)*smoothstep(1.-schnee*1.2-.06,1.-schnee*1.2+.12+.12*fern,sitz),weiss,smoothstep(.72,.98,schnee));
				// White or clay, seldom anything between: half covered, a red roof goes lilac.
				weiss=mix(.93*smoothstep(.16,.58,weiss),weiss,smoothstep(.8,.98,schnee));
			}
		} else if (weiss>.001 && schnee<.98 && !fels) {
			// Turf whitens with the meadow around it, wood and stone later.
			float sitz=texture(bild,vec3(ort.xz*.31,2.)).r+(uv.z==7. && COLOR.g>COLOR.r ? .22 : 0.);
			weiss=mix(weiss/schnee*.9*smoothstep(.98-schnee,1.14-schnee,sitz),weiss,smoothstep(.72,.98,schnee));
		}
		// Trodden ground (platz::fleck): the hooves bring the earth up through the snow.
		if (getreten) weiss*=.55+.43*smoothstep(.34,.62,texture(bild,vec3(ort.xz*.27,2.)).r);
	}
	vec3 glimmt=vec3(0.);
	if (russ.w>.0) {
		float glut=floor(russ.w*.1), bis=russ.w-10.*glut;
		float rand=texture(bild,vec3(ort.xz*.31+ort.y*.17,2.)).r*1.6+texture(bild,vec3(ort.zx*.9+ort.y*.4,2.)).r*.5;
		float weg=length(ort-russ.xyz)+(rand-1.2)*bis*1.1;
		float kohle=1.-smoothstep(bis*.55,bis,weg);
		farbe=mix(farbe,vec3(.022,.019,.018)*(.6+.9*rand),kohle*.94);
		weiss*=1.-kohle;
		// The fire eats its way outward: the rim glows, and breathes.
		float saum=smoothstep(bis*.45,bis*.66,weg)*(1.-smoothstep(bis*.66,bis*.86,weg));
		glimmt=vec3(2.4,.48,.05)*glut*.05*saum*(.65+.35*sin(TIME*2.3+rand*9.))*smoothstep(.55,1.2,rand);
	}
	// Wet clay goes deeper and redder, never pink.
	farbe *= mix(vec3(1.0), (uv.z==4. || uv.z==5.) && COLOR.r>COLOR.b ? vec3(.80,.60,.50) : vec3(.72), feucht * (1.0 - weiss));
	vec3 decke=farbe;
	if (schnee>0.) decke=mix(farbe, schneeton()*mix(vec3(1.48,1.38,1.22),vec3(1.),smoothstep(.42,.76,schnee))*(.90+.22*texture(bild,vec3(ort.xz*.07,2.)).r), weiss);
	ALBEDO = mix(decke, tonung.rgb, tonung.a);
	vec3 flach=NORMAL;
	if (fels) NORMAL=mat3(VIEW_MATRIX)*normalize(mix(rau,glatt,.8*weiss));
	else if (blank) {
		// The dents of the hammer, the same from sheet to sheet.
		vec3 q=ort*58., d=cos(q)*cos(q.yzx)-sin(q.zxy)*sin(q);
		NORMAL=normalize(NORMAL-.13*(1.-smoothstep(6.,24.,-VERTEX.z))*(mat3(VIEW_MATRIX)*(mat3(MODEL_MATRIX)*d)));
	} else {
		NORMAL = erhaben(NORMAL,TANGENT,BINORMAL,texture(bild_n,uv).rg,tiefe*(1.-weiss*.7));
	}
	float dach=(uv.z==4. || uv.z==5. || uv.z==8.) ? 1. : 0.;
	// Dry clay does not gleam against the light: rougher than any point of its picture, so nobody needs to look that up.
	if (dach>0.) ROUGHNESS=.96;
	else ROUGHNESS = mix(texture(bild_r, uv).g, 0.45, feucht * 0.6 * (1.0 - weiss));
	if (fels) ROUGHNESS=.97;
	if (blank) ROUGHNESS=.34+.3*weiss;
	float film=feucht*(1.-weiss)*dach*smoothstep(.18,.78,oben);
	// Rough enough that no single tile flashes like a mirror.
	ROUGHNESS=mix(ROUGHNESS,.58,film);
	SPECULAR=mix(.3,.14,dach)+.08*film;
	// Only the raised lips and ridge tiles catch the cool skylight.
	if (tageslicht < 1. && uv.z >= 4. && uv.z <= 5. && oben > .19) {
		float saum = smoothstep(.172,.25,UV2.y-uv.z);
		float first = smoothstep(.91,.957,oben);
		float nacht = (1.-tageslicht)*(1.-weiss)*(1.-tonung.a);
		float glanz = (.095 + .175*saum + .44*first)*(.44+4.4*farbe.r);
		EMISSION = vec3(.018,.041,.070)*glanz*nacht;
	}
	if (tageslicht>.02 && sonnenlicht.y<.57) {
		float tief=(1.-smoothstep(.16,.57,sonnenlicht.y))*tageslicht;
		float gegen=max(dot(sonnenlicht,-INV_VIEW_MATRIX[2].xyz),0.);
		float lippe=smoothstep(.19,.254,UV2.y-uv.z);
		float first=smoothstep(.922,.97,oben);
		float saum=dach*(1.-weiss)*smoothstep(.18,.46,oben)*(.057*lippe+.48*first);
		float seite=smoothstep(-.76,.45,dot(sonnenlicht,mat3(INV_VIEW_MATRIX)*flach));
		EMISSION+=vec3(1.52,.62,.086)*tief*saum*(.17+.77*gegen*gegen)*(.24+.76*seite);
	}
	if (film>.01) {
		float glanz=clamp(1.-abs(dot(flach,VIEW)),0.,1.);
		EMISSION+=(farbe*.6+vec3(.022,.028,.034))*film*glanz*glanz*(.13+.87*tageslicht);
	}
	EMISSION+=glimmt;
	KANTEN(NORMAL,flach)
	// Open turf comes with a full alpha (keller::boeschung): it is ground, not the dark foot of a wall.
	AO = min(FUGE, schatten * (uv.z==7. && COLOR.a>.995 && !getreten ? 1. : mix(.57,1.,sockel)));
	AO_LIGHT_AFFECT = 0.35;
	// Dry clay and plaster have no gleam worth reckoning, and what is only smooth throws back the light around it.
	if (uv.z==6. && UV.x<-200. && UV.x>-900. || plane && weiss<.5) {
		// The sun shines through a sail and through an awning.
		HIMMELSGABE
		float s=dot(NORMAL,mat3(VIEW_MATRIX)*sonnenlicht);
		ALBEDO*=max(s,-.55*s);
	} else if (blank) {
		// A bright sky above a dark horizon, as on the tools in ding.gdshader, and the lamps near by.
		vec3 r=mat3(INV_VIEW_MATRIX)*reflect(-VIEW,NORMAL);
		vec3 spiegelt=himmelslicht(r).rgb*(.34+.95*smoothstep(-.12,.62,r.y)+.3*smoothstep(.05,-.75,r.y))+.5*lampenlicht((INV_VIEW_MATRIX*vec4(VERTEX,1.)).xyz,r);
		BELICHTE_BLANK(.6*(1.-weiss),spiegelt)
	} else if (ROUGHNESS<.9) BELICHTE_BLANK(0.,feucht>0. ? himmelslicht(mat3(INV_VIEW_MATRIX)*reflect(-VIEW,NORMAL)).rgb : matt_)
	else BELICHTE
	FOG = dunstig(VERTEX,INV_VIEW_MATRIX,sonnenlicht);
}
