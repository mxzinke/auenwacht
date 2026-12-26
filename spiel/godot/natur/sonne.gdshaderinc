#include "luftlicht.gdshaderinc"
// Most things reckon their light themselves: Godot would look for five kinds of lights, for probes and pictures of the sky at each point.
// It only brings the shadow. Every corner turns straight to the sun (SONNENWAERTS, in vertex), so what arrives is sun times shadow,
// and how the surface really faces it is put into ALBEDO at the end (BELICHTE). Needs vertex_lighting, ambient_light_disabled, specular_disabled.
varying vec3 gesicht;
#define SONNENWAERTS gesicht=mat3(VIEW_MATRIX)*(MODEL_NORMAL_MATRIX*NORMAL); NORMAL=sonnenlicht*mat3(MODEL_MATRIX);
#define SONNENWAERTS_WELT gesicht=mat3(VIEW_MATRIX)*NORMAL; NORMAL=sonnenlicht;
// First of all in fragment.
#define SEITE NORMAL=gesicht*(inversesqrt(max(dot(gesicht,gesicht),1e-9))*(FRONT_FACING ? 1. : -1.));
float schlick(float x) { float m=clamp(1.-x,0.,1.),q=m*m; return q*q*m; }
// Matt and a little brighter against the light, as Burley reckons it.
float sonnenseite(vec3 n,vec3 v,vec3 l,float rau) {
    float nl=max(dot(n,l),0.);
    float f=(1.+dot(l,v))*rau-.5;
    return nl*(1.+f*schlick(max(dot(n,v),0.)))*(1.+f*schlick(nl));
}
#define BELICHTE { HIMMELSGABE ALBEDO*=sonnenseite(NORMAL,VIEW,mat3(VIEW_MATRIX)*sonnenlicht,ROUGHNESS); }
// Leaves and stalks let some of it through: the light reaches round them, the further the greater ROUGHNESS.
#define BELICHTE_LAUB { HIMMELSGABE ALBEDO*=max(0.,dot(NORMAL,mat3(VIEW_MATRIX)*sonnenlicht)+ROUGHNESS)/((1.+ROUGHNESS)*(1.+ROUGHNESS)); }
// The same as BELICHTE for what gleams, METALL from 0 to 1, SPIEGELT what it sees in the mirror: a lobe as in GGX, its share of the sky after Karis.
vec3 widerschein(vec3 f0,float metall,float rau,float nv,vec3 himmel,vec3 matt) {
    vec4 r=rau*vec4(-1.,-.0275,-.572,.022)+vec4(1.,.0425,1.04,-.04);
    float a=min(r.x*r.x,exp2(-9.28*nv))*r.x+r.y;
    vec2 k=vec2(-1.04,1.04)*a+r.zw;
    // In a dark corner nothing mirrors the sky.
    float hell=min(dot(matt,vec3(2.4,4.72,.88)),1.);
    return himmel*(f0*k.x+clamp(50.*f0.g,metall,1.)*k.y)*max(min((1.-rau)*metall*hell*10.,1.),hell);
}
vec3 sonnenglanz(vec3 f0,float metall,float rau,vec3 n,vec3 v,vec3 l) {
    float nl=max(dot(n,l),0.), nv=max(dot(n,v),1e-4), lv=dot(l,v), nh=clamp((nl+dot(n,v))*inversesqrt(max(2.+2.*lv,1e-4)),0.,1.);
    float a=rau*rau, q=(nh*nh*(a*a-1.)+1.)/a;
    vec3 f=f0+(clamp(dot(f0,vec3(16.5)),metall,1.)-f0)*schlick(sqrt(max(.5+.5*lv,0.)));
    return f*(nl*.5/(q*q*mix(2.*nl*nv,nl+nv,a)));
}
#define BELICHTE_BLANK(METALL,SPIEGELT) { vec3 n_=mat3(INV_VIEW_MATRIX)*NORMAL, p_=(INV_VIEW_MATRIX*vec4(VERTEX,1.)).xyz, l_=mat3(VIEW_MATRIX)*sonnenlicht; \
    vec3 f_=mix(vec3(.16*SPECULAR*SPECULAR),ALBEDO,METALL), matt_=AO*(himmelslicht(n_).rgb+lampenlicht(p_,n_)); \
    ALBEDO*=1.-METALL; \
    EMISSION+=ALBEDO*matt_+widerschein(f_,METALL,ROUGHNESS,max(dot(NORMAL,VIEW),0.),SPIEGELT,matt_); \
    ALBEDO=ALBEDO*sonnenseite(NORMAL,VIEW,l_,ROUGHNESS)+sonnenglanz(f_,METALL,ROUGHNESS,NORMAL,VIEW,l_); }
