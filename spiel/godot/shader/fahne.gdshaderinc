// Cloth that the wind takes: flags on a mast and long cloths on a wall. zimmerei/src/fahne.rs lays them flat and leaves a mark in u:
// 32 + 4 * kind + how far along the cloth. Kinds 0-29: with the lord's arms, a kind for every ten centimetres of length.
// 30-59: the same in one colour, or painted by zimmerei/src/heraldik.rs: then v is raised by ten for each layer of `wappentuch`, and one more.
// 60-66: hangs on a wall, a kind for every ten centimetres of width from half a metre on.
#include "res://natur/wind.gdshaderinc"
uniform sampler2DArray wappentuch : source_color, filter_linear_mipmap_anisotropic, repeat_disable;
// Washing and whatever is loose below a seam, for the cloth and for its shadow (Stoffe::neu). `hier` is the wind at this place.
bool lose(float x) { return x<-900. || x>=420. && x<430.; }
void schlage(vec2 uv,vec2 hier,mat4 lage,inout vec3 p) {
	float t=uv.y*2.;
	vec2 w=(vec4(hier.x,0.,hier.y,0.)*lage).xz, q;
	if (uv.x<-900.) {
		// Washing on the line (Werk::haengt). t is how far below the line, each piece swings for itself.
		float x=uv.x*2.+4000., nr=floor(x/10.);
		w*=clamp(length(hier),.25,1.8)/max(length(w),.001);
		float a=TIME*(1.9+.23*nr)+nr*2.1+lage[3].x, b=(x-nr*10.)*4.4-TIME*5.3+nr;
		q=w*t*(.15+.10*sin(TIME*.6+nr*.4)+.09*sin(a)+.05*sin(b));
		p.y+=dot(q,q)/max(2.*t,.05);
	} else {
		// Loose below a seam (Werk::lose), t is how far. The hem runs in waves and beats hardest in a gust.
		// Below zero for cloth that is fast all round (Werk::bauscht).
		t=abs(t);
		w*=min(1.,2./max(length(w),.001));
		float a=dot(p.xz,vec2(1.7,1.5))+lage[3].x-TIME*6.1;
		q=w*t*(.16+.15*sin(a)+.07*sin(a*1.9-TIME*3.))+vec2(w.y,-w.x)*t*.06*sin(a*.7);
		// Before a post or a counter it cannot go back.
		if (uv.x>=425.) q.y=max(q.y,0.)+t*.09;
		p.y+=min(dot(q,q)/max(2.*t,.05),t*.5);
	}
	p.xz+=q;
}
bool weht(float x) { return x>=32. && x<300.; }
void wehe(float x,float unten,vec2 luft,mat4 lage,inout vec3 p,inout vec3 n) {
	float art=floor((x-32.)*.25), u=x-32.-4.*art;
	if (unten>=10.) unten=mod(unten,10.)-1.;
	luft*=.6+.8*stoss((lage*vec4(0.,0.,0.,1.)).xz);
	vec2 w=(vec4(luft.x,0.,luft.y,0.)*lage).xz;
	float kraft=length(w);
	if (art>=60.) {
		float t=unten*(.5+.1*(art-60.)), ph=dot((lage*vec4(p,1.)).xz,vec2(.9,1.3))*.2+u*.9;
		vec3 quer=vec3(n.z,0.,-n.x);
		float seit=clamp(dot(w,quer.xz),-1.6,1.6)*(.62+.26*sin(TIME*1.1+ph)+.12*sin(TIME*2.7+ph*2.))*.055*t*t;
		// Never into the wall: what lifts it only goes one way.
		float a=t*2.7-TIME*4.1+ph*2., b=t*7.3-TIME*9.7+ph, c=t*2.2+TIME*.55+ph;
		float hub=min(kraft,2.)*.055, halb=hub*t;
		float ab=.012*t*(1.+sin(c))+halb*(.5+.5*sin(a))+.18*halb*(1.+sin(b));
		float steil=.012*(1.+sin(c)+2.2*t*cos(c))+hub*(.5+.5*sin(a)+1.35*t*cos(a)+.18+.18*sin(b)+1.3*t*cos(b));
		p+=quer*seit+n*ab;
		p.y+=seit*seit/max(2.*t,.1);
		n=normalize(n+vec3(0.,steil,0.));
		return;
	}
	float lang=.1*(mod(art,30.)+1.), s=u*lang, k=smoothstep(.05,1.5,kraft);
	vec3 mast=vec3(p.x-s,p.y,p.z);
	float ph=dot((lage*vec4(mast,1.)).xz,vec2(.73,1.17));
	vec2 hin=kraft>.001 ? w/kraft : vec2(1.,0.);
	// It swings about the wind, wider the less there is.
	float d=(.17*sin(TIME*.53+ph)+.1*sin(TIME*1.37+ph*1.7))*(1.5-k);
	hin=mat2(vec2(cos(d),sin(d)),vec2(-sin(d),cos(d)))*hin;
	// In a calm it hangs down the mast, a storm holds it straight out.
	float fall=mix(1.24,.1,k)+(.16*sin(TIME*.83+ph)+.07*sin(TIME*2.1+ph))*(1.-.7*k);
	float cf=cos(fall), a=s*3.9-TIME*5.3+ph+p.y*.6, b=s*7.7-TIME*9.9-p.y*1.3, c=s*12.5-TIME*18.;
	float h1=.13*(.45+.55*k), h2=.05*k+.012, h3=.024*smoothstep(1.,2.2,kraft);
	float z=s*u*(h1*sin(a)+h2*sin(b)+h3*sin(c)), steil=u*(h1*(sin(a)*2.+s*3.9*cos(a))+h2*(sin(b)*2.+s*7.7*cos(b))+h3*s*12.5*cos(c));
	vec2 quer=vec2(-hin.y,hin.x);
	// Slack cloth lies in folds.
	float falten=(1.-k)*.045*min(u*4.,1.);
	z+=falten*sin(s*11.+ph); steil+=falten*11.*cos(s*11.+ph);
	p.xz=mast.xz+hin*s*cf+quer*z;
	// The tip whips up and down.
	p.y-=s*sin(fall)*(.75+.25*u)+s*u*u*.09*k*sin(s*2.3-TIME*6.7+ph);
	n=normalize(vec3(quer.x,0.,quer.y)-vec3(hin.x,0.,hin.y)*steil/max(cf,.45))*(n.z<0. ? -1. : 1.);
}
// Gold tower over a silver river, with an embroidered edge.
vec3 wappen(vec2 uv) {
	vec2 d=abs(uv-vec2(.41,.5));
	float tor=step(.045,d.x)+step(uv.y,.46);
	bool zinnen=d.x<.184 && uv.y>.19 && uv.y<.34 && (uv.y>.26 || d.x<.034 || d.x>.113);
	bool turm=d.x<.144 && uv.y>=.34 && uv.y<.64 && tor>.5;
	float saum=min(min(uv.y,1.-uv.y),min(uv.x,1.-uv.x)*1.95);
	if(zinnen || turm || (saum>.024 && saum<.063)) return vec3(2.42,1.58,.33);
	if(d.x<.213 && abs(uv.y-.734-.037*sin(uv.x*33.))<.037) return vec3(2.29,2.24,1.69);
	return vec3(1.48,.055,.048);
}
// The same tower alone on the colour of the cloth, between two golden borders. Both ways in widths of the cloth.
vec3 behang(vec2 q,vec3 grund) {
	float x=abs(q.x-.5), y=q.y-1.;
	bool turm=x<.16 && y>-.2 && y<.27 && (x>.052 || y<.06), zinnen=x<.215 && y>-.39 && y<=-.2 && (y>-.29 || x<.045 || x>.13);
	if(turm || zinnen || (x>.4 && x<.47)) return vec3(2.3,1.33,.24);
	return grund;
}
vec3 fahnenfarbe(vec2 uv,vec3 grund) {
	float art=floor((uv.x-32.)*.25);
	uv.x-=32.+4.*art;
	if (uv.y>=10.) {
		// The arms of another lord, or the sign of a troop. A long cloth is painted two widths down, below that it goes on.
		float lage=floor(uv.y*.1)-1.;
		return texture(wappentuch,vec3(uv.x,(mod(uv.y,10.)-1.)*(art>=60. ? .5 : 1.),lage)).rgb*2.9;
	}
	return art<30. ? wappen(uv) : art<60. ? grund : behang(uv,grund);
}
