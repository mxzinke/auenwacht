// The long ribbons of the maypole (maibaum.rs), one instance each. Loose they hang and blow like the short ones on the wreath
// (haus.gdshader), in a hand they run down to it, sag a little and flutter. UV.x across, UV.y how far along.
shader_type spatial;
render_mode cull_disabled,vertex_lighting,ambient_light_disabled,specular_disabled;
#include "res://natur/wind.gdshaderinc"
#include "res://natur/sonne.gdshaderinc"
// How much of them has dropped since the pole stands upright.
instance uniform float faellt = 1.;
const float LANG=3.5;
varying float falte;
vec3 bahn(float t,vec4 hand,vec2 w,float nr) {
	float u=t*LANG*faellt;
	float a=u*2.3-TIME*(2.3+.17*fract(nr*.618))+nr*1.9, b=u*5.1-TIME*4.1+nr*2.7;
	vec2 quer=vec2(w.y,-w.x);
	vec2 q=w*u*(.07+.05*u)*(.75+.25*sin(TIME*.7+nr*.35))+quer*u*(.05*sin(a)+.02*sin(b))+w*u*.05*cos(a+.8);
	q*=min(1.,.8*u/max(length(q),.001));
	vec3 lose=vec3(q.x,dot(q,q)/max(2.*u,.05)-u,q.y);
	float bauch=4.*t*(1.-t);
	vec2 zug=w*(.09+.05*sin(t*7.-TIME*5.+nr))+quer*.05*sin(t*11.-TIME*6.3+nr*2.);
	vec3 fest=hand.xyz*t+bauch*vec3(zug.x,-.13,zug.y);
	return mix(lose,fest,hand.a);
}
void vertex() {
	float t=UV.y, nr=float(INSTANCE_ID);
	vec4 hand=INSTANCE_CUSTOM;
	vec2 w=brise(MODEL_MATRIX[3].xz);
	w*=clamp(length(w),.3,1.6)/max(length(w),.001);
	vec3 o=bahn(t,hand,w,nr), d=normalize(bahn(t+.02,hand,w,nr)-bahn(t-.02,hand,w,nr)+vec3(0.,-1e-4,0.));
	// Silk turns about itself, in the wind faster.
	falte=nr*2.1+t*4.2+.5*sin(t*9.-TIME*1.7+nr);
	vec3 x=normalize(cross(d,vec3(.36,.1,.93))), y=cross(d,x);
	vec3 breit=x*cos(falte)+y*sin(falte);
	// Seen on its edge it would be gone for half a metre and hang in two pieces.
	vec3 quer=normalize(cross(d,CAMERA_POSITION_WORLD-MODEL_MATRIX[3].xyz-o)+vec3(1e-4,0.,0.));
	float zeigt=dot(breit,quer);
	breit+=quer*(zeigt<0.?-1.:1.)*max(.35-abs(zeigt),0.);
	VERTEX=o+breit*(UV.x-.5)*.085;
	NORMAL=normalize(cross(breit,d));
	SONNENWAERTS
}
void fragment() {
	SEITE
	// It shines where it bends.
	ALBEDO=COLOR.rgb*(.92+.16*pow(abs(dot(NORMAL,VIEW)),2.));
	ROUGHNESS=.62;
	AO=1.;
	FOG=dunstig(VERTEX,INV_VIEW_MATRIX,sonnenlicht);
	BELICHTE_LAUB
}
