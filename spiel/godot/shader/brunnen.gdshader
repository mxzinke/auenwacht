// The water of a well: the surface down in its shaft with rings and ice, the jets of the well house, and every drop that falls.
// UV2.x says what a corner belongs to (Teil in bild/src/brunnen.rs), UV2.y how long an icicle is. COLOR: four random numbers.
shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled;
#include "res://natur/luftlicht.gdshaderinc"
#include "res://natur/spiegel.gdshaderinc"
#include "res://natur/tropfen.gdshaderinc"
global uniform vec2 wind;
// Radius of the shaft, from the water up to its rim and up to the eaves, and how wide those reach.
instance uniform vec4 raum = vec4(.7, .9, 1.6, 2.5);
// 1: four jets fall into it all the time.
instance uniform float laeuft = 0.;
// How far it is frozen: 1 leaves only the hole that is in use.
instance uniform float eis = 0.;
// Seconds since the bucket went under, and since it came out again; and how high its bottom hangs over the water.
instance uniform vec2 stoss = vec2(99.);
instance uniform float eimer = 1.;
varying vec3 ort;
varying vec3 da;
varying flat float teil;
varying flat vec4 los;
// The drum winds the rope up this far before the middle, and the jets come down this far out.
const vec2 HAKEN=vec2(0.,-.13);
const float FALL=.647;

float korn(vec2 p) { return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453); }
float rausch(vec2 p) {
	vec2 i=floor(p), f=fract(p);
	f=f*f*(3.-2.*f);
	return mix(mix(korn(i),korn(i+vec2(1.,0.)),f.x),mix(korn(i+vec2(0.,1.)),korn(i+vec2(1.,1.)),f.x),f.y);
}
void vertex() {
	teil=UV2.x;
	los=COLOR;
	vec3 p=VERTEX;
	float gross=0.;
	if (teil==1.) {
		// A jet is never quite still, less so the further it has fallen.
		p+=NORMAL*.0045*UV.y*(sin(UV.x*12.6+TIME*23.-UV.y*9.+los.x*6.)+sin(TIME*31.-UV.y*17.));
	} else if (teil==2.) {
		float takt=TIME*(1.7+los.w)+los.x*7.;
		float t=fract(takt)*.36;
		vec3 w=fract(los.xyz+floor(takt)*vec3(.618,.754,.569));
		p+=vec3((w.x-.5)*1.1,.75+.8*w.y,(w.z-.5)*1.1)*t-vec3(0.,4.905*t*t,0.);
		gross=p.y>0. ? mix(.004,.0095,w.y*w.z) : 0.;
	} else if (teil==3.) {
		// Beside the anchor, which every ring of it shares, only its length grows with the frost.
		float dick=sqrt(clamp(eis*1.6,0.,1.));
		p.y+=UV2.y*UV.y*(1.-dick);
		p-=NORMAL*.012*(1.-UV.y)*(1.-dick);
		if (eis<=.02) p=vec3(0.,-9.,0.);
	} else if (teil==4.) {
		// Fewer and fewer fall off the bucket.
		float t=stoss.y-los.w*los.w*3.6;
		float fall=eimer-4.905*t*t;
		p.xz+=(los.xy-.5)*.2;
		p.y=fall;
		gross=t>0. && fall>0. && eimer>0. ? .0075 : 0.;
	}
	if (teil==2. || teil==4.) {
		vec3 x=INV_VIEW_MATRIX[0].xyz*mat3(MODEL_MATRIX), y=INV_VIEW_MATRIX[1].xyz*mat3(MODEL_MATRIX);
		p+=(x*UV.x+y*UV.y*1.5)*gross;
	}
	VERTEX=p;
	ort=p;
	da=(MODEL_MATRIX*vec4(p,1.)).xyz;
}
// How the surface leans at p where rings run out from o: a train of waves that began `seit` ago and dies away.
vec2 wellen(vec2 p,vec2 o,float seit,float kraft) {
	vec2 weg=p-o;
	float d=length(weg);
	float vorn=seit*.62-d;
	float hoehe=sin(vorn*46.)*smoothstep(0.,.05,vorn)*exp(-2.6*max(vorn,0.)-1.1*seit);
	return weg/max(d,.02)*hoehe*kraft;
}
void fragment() {
	vec3 auge=mat3(INV_VIEW_MATRIX)*VIEW;
	vec3 licht=himmelslicht(vec3(0.,1.,0.)).rgb*(.45+.55*tageslicht);
	if (teil!=0. && teil!=5.) {
		vec3 n=normalize(mat3(INV_VIEW_MATRIX)*NORMAL+vec3(0.,.0001,0.));
		vec3 hell=himmelslicht(n).rgb+lampenlicht(da,n);
		if (teil==3.) {
			ALBEDO=mix(vec3(.34,.45,.52),vec3(.62,.72,.78),pow(max(1.-abs(dot(n,auge)),0.),2.)*.8+.2*UV.y)*hell;
		} else {
			if (teil!=1. && dot(UV,UV)>1.) discard;
			// Clear in the middle, bright where it bends the light, with white threads that run down.
			float faden=teil==1. ? smoothstep(.45,.8,rausch(vec2(UV.x*6.,UV.y*5.-TIME*6.5+los.x*9.))) : .5;
			float rand=teil==1. ? pow(max(1.-abs(dot(n,auge)),0.),1.5) : smoothstep(.2,1.,dot(UV,UV));
			ALBEDO=mix(vec3(.17,.27,.31),vec3(.66,.76,.80),clamp(.55*faden+.6*rand,0.,1.))*hell;
		}
	} else {
		vec2 p=ort.xz;
		float r=length(p);
		vec2 hang=vec2(0.);
		float schaum=0.;
		if (teil==5.) {
			hang=vec2(sin(TIME*7.+p.x*30.),sin(TIME*6.+p.y*30.))*.05;
		} else {
			// The air that finds its way down there only makes it shiver.
			float zieht=.006+.010*length(wind);
			hang=zieht*vec2(sin(p.x*17.+p.y*9.+TIME*1.7)+sin(p.y*23.-TIME*2.3),sin(p.y*15.-p.x*11.+TIME*1.9)+sin(p.x*21.+TIME*2.1));
			if (stoss.x<9.) hang+=wellen(p,HAKEN,stoss.x,.5);
			if (stoss.y<9.) hang+=wellen(p,HAKEN,stoss.y,.3);
			if (laeuft>.5) {
				// All four the same: the nearest is enough.
				vec2 q=abs(p.x)>abs(p.y) ? vec2(p.y,abs(p.x)) : vec2(p.x,abs(p.y));
				float d=distance(q,vec2(0.,FALL));
				float dort=exp(-6.*d);
				hang+=normalize(p+vec2(.0001))*sin(62.*(d-.55*TIME))*dort*.32;
				hang+=(vec2(rausch(p*21.+TIME*2.),rausch(p.yx*23.-TIME*2.3))-.5)*(.05+.3*dort);
				schaum=smoothstep(.085,.02,d+.07*(rausch(p*46.+vec2(TIME*5.,-TIME*4.))-.5));
				schaum=max(schaum,.55*smoothstep(.17,.05,d)*smoothstep(.55,.75,rausch(p*34.-TIME*2.5)));
			}
		}
		// Frozen from the wall inwards. Where the bucket goes down and where a jet falls it stays open.
		float decke=0., lippe=0.;
		if (teil==0. && eis>.01) {
			float zacke=(rausch(p*7.)-.5)*.16+(rausch(p*23.)-.5)*.05;
			float offen=laeuft>.5 ? distance(abs(p.x)>abs(p.y) ? vec2(p.y,abs(p.x)) : vec2(p.x,abs(p.y)),vec2(0.,FALL))-.13 : distance(p,HAKEN)-.23;
			float tief=min(eis*1.25*raum.x-(raum.x-r),offen)+zacke*min(1.,eis*3.);
			decke=smoothstep(0.,.012,tief);
			lippe=decke*(1.-smoothstep(.012,.05,tief));
			hang*=1.-decke;
		}
		vec3 n=normalize(vec3(-hang.x,1.,-hang.y));
		vec3 s=reflect(-auge,n);
		s.y=max(s.y,.03);
		// What stands in the way of the mirrored ray: the shaft, the underside of the roof, or nothing.
		vec3 q=s*mat3(MODEL_MATRIX);
		float a=max(dot(q.xz,q.xz),.0001), b=dot(p,q.xz), c=dot(p,p)-raum.x*raum.x;
		float hoch=q.y*(sqrt(max(b*b-a*c,0.))-b)/a;
		// Little of a lantern gets down there or up under the roof, or clear water would look like broth at night.
		vec3 lampe=lampenlicht(da+vec3(0.,raum.y,0.),vec3(0.,1.,0.));
		vec3 hell=licht+.3*mix(vec3(dot(lampe,vec3(.3,.5,.2))),lampe,.5);
		float fuge=.75+.25*smoothstep(0.,.03,abs(fract(hoch/.18)-.5)*.18);
		vec3 stein=vec3(.30,.27,.23)*fuge*exp(-2.6*max(raum.y-hoch,0.));
		vec2 traufe=p+q.xz/q.y*raum.w;
		float t=length(traufe);
		float sparren=.7+.3*smoothstep(.0,.25,abs(fract(atan(traufe.x,traufe.y)*1.2732)-.5));
		vec3 dach=vec3(.115,.085,.06)*sparren*(.35+.65*t/raum.z);
		vec3 himmel=himmelsbild(s,sonnenlicht,tageslicht,regen,0.);
		vec3 oben=mix(dach*hell,himmel,smoothstep(raum.z-.06,raum.z+.06,t));
		vec3 bild=mix(stein*hell,oben,smoothstep(-.02,.02,hoch-raum.y));
		if (teil==5.) bild=mix(dach*hell,himmel,.45);
		float fresnel=.06+.94*pow(1.-clamp(dot(n,auge),0.,1.),4.);
		// Clear and cold: green where the light still gets down, and darker along the wall.
		// Down in a shaft there is little of that and more of the mirror than in the wide basin the jets keep stirring.
		float still=1.-laeuft;
		vec3 koerper=vec3(.018,.066,.070)*(1.25-.5*r/raum.x)*(1.-.5*still)*hell;
		vec3 farbe=koerper+bild*(.30+.45*still+(.70-.45*still)*fresnel);
		// The bright spot over it, broken by every ring: the gap between rim and eaves all round.
		float kante=dot(hang,hang)*30.;
		farbe+=himmel*min(kante,.5)*.55;
		farbe=mix(farbe,vec3(.60,.68,.70)*hell,schaum*.8);
		if (teil==0. && stoss.y<4. && eimer>0.) farbe+=vec3(.42,.48,.50)*hell*ringe(p*3.,TIME,.9*(1.-stoss.y/4.))*smoothstep(.34,.12,distance(p,HAKEN));
		if (decke>0.) {
			float milch=smoothstep(.35,.75,.6*rausch(p*5.+3.)+.4*rausch(p*17.));
			float riss=1.-smoothstep(.0,.035,abs(rausch(p*4.+9.)-.5));
			vec3 e=mix(vec3(.10,.17,.20),vec3(.36,.45,.51),clamp(milch*(.4+.6*eis)+.35*riss,0.,1.));
			e=mix(e,vec3(.58,.66,.71),lippe*.7);
			farbe=mix(farbe,e*hell*exp(-.5*raum.y)+bild*fresnel*.5,decke);
		}
		ALBEDO=farbe;
	}
}
