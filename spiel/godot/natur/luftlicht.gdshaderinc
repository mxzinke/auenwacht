#include "stand.gdshaderinc"
#include "weite.gdshaderinc"
// Haze and skylight, reckoned instead of looked up: the same values Godot takes from its environment, see licht.rs.
global uniform mat4 himmel_r;
global uniform mat4 himmel_g;
global uniform mat4 himmel_b;
// Where it begins and ends, how it bends and how dense it gets.
global uniform vec4 dunst;
global uniform vec3 dunstfarbe;
global uniform vec3 dunstsonne;
// What the whole sky gives to a face that looks towards n, in the world, and the weak light against the sun with it.
// Written to IRRADIANCE it takes the place of the one flat colour the environment has. Of each matrix only the upper half is filled.
vec4 himmelslicht(vec3 n) {
    // On slivers thinner than a point n runs past the edge and gets far longer than 1: single points would glare.
    n*=inversesqrt(max(dot(n,n),.0001));
    vec4 x=vec4(n,1.);
    vec3 y=vec3(n.yz,1.);
    vec3 a=vec3(dot(himmel_r[0],x),dot(himmel_g[0],x),dot(himmel_b[0],x));
    vec3 b=vec3(dot(himmel_r[1].yzw,y),dot(himmel_g[1].yzw,y),dot(himmel_b[1].yzw,y));
    vec3 c=vec3(himmel_r[2].z,himmel_g[2].z,himmel_b[2].z)*n.z+vec3(himmel_r[2].w,himmel_g[2].w,himmel_b[2].w);
    return vec4(max(a*n.x+b*n.y+c*n.z+vec3(himmel_r[3].w,himmel_g[3].w,himmel_b[3].w),0.),1.);
}
// Lamps and fires, see lampen.rs. Which of them reach a cell of four metres: up to eight, the brightest first.
global uniform sampler2D lampen : repeat_disable, filter_nearest;
global uniform sampler2D lampenkarte : repeat_disable, filter_nearest;
#ifdef TAG
const float lampenzahl=0.;
#else
global uniform float lampenzahl;
#endif
vec3 lampenlicht(vec3 p,vec3 n) {
    vec3 s=vec3(0.);
    ivec2 k=ivec2(floor(p.xz*.25+landweite*.125));
    if (lampenzahl<.5 || any(lessThan(k,ivec2(0))) || any(greaterThanEqual(k,ivec2(int(landweite*.25))))) return s;
    vec4 reihe=texelFetch(lampenkarte,k*ivec2(2,1),0)*255.;
    // Ends after eight by itself. Said aloud, the compiler would write the same lines eight times over.
    for (int i=0; reihe.x>.5; i++) {
        vec4 a=texelFetch(lampen,ivec2(0,int(reihe.x+.5)),0), b=texelFetch(lampen,ivec2(1,int(reihe.x+.5)),0);
        vec3 hin=a.xyz-p;
        float weit2=dot(hin,hin), q=weit2*a.w*a.w;
        q=max(1.-q*q,0.);
        // The same fall as Godot's lamps.
        if (q>0.) s+=b.rgb*(q*q*pow(weit2,-.5*b.a)*max(dot(n,hin)*inversesqrt(weit2),0.));
        reihe=i==3 ? texelFetch(lampenkarte,k*ivec2(2,1)+ivec2(1,0),0)*255. : vec4(reihe.yzw,0.);
    }
#ifdef TAGBLIND
    s*=1.-smoothstep(.97,1.,tageslicht);
#endif
    return s;
}
// What is small, clear or shines like glass leaves sun and shade to Godot and only brings sky and lamps along. All others: sonne.gdshaderinc.
#define HIMMELSLICHT IRRADIANCE=vec4(himmelslicht(mat3(INV_VIEW_MATRIX)*NORMAL).rgb+lampenlicht((INV_VIEW_MATRIX*vec4(VERTEX,1.)).xyz,mat3(INV_VIEW_MATRIX)*NORMAL),1.);
#define SPIEGELLICHT RADIANCE=himmelslicht(mat3(INV_VIEW_MATRIX)*reflect(-VIEW,NORMAL));
// Where only the corners get sun from Godot (vertex_lighting,ambient_light_disabled): at the end, when ALBEDO and AO are there.
#define HIMMELSGABE { vec3 n_=mat3(INV_VIEW_MATRIX)*NORMAL; EMISSION+=ALBEDO*AO*(himmelslicht(n_).rgb+lampenlicht((INV_VIEW_MATRIX*vec4(VERTEX,1.)).xyz,n_)); }
// p seen from the camera, `sonne` in the world. Most of what is near lies before the haze and is done at once.
vec4 dunstig(vec3 p,mat4 zurueck,vec3 sonne) {
    float d=length(p);
    if (d<=dunst.x) return vec4(0.);
    vec3 blick=mat3(zurueck)*p/d;
    float hell=max(dot(blick,sonne),0.);
    hell*=hell; hell*=hell; hell*=hell;
    return vec4(dunstfarbe+dunstsonne*hell,pow(smoothstep(dunst.x,dunst.y,d),dunst.z)*dunst.w);
}
// What NORMAL_MAP and NORMAL_MAP_DEPTH do, but the result is there at once.
vec3 erhaben(vec3 p_n,vec3 p_quer,vec3 p_laengs,vec2 p_karte,float p_kraft) {
    vec2 q=p_karte*2.-1.;
    return normalize(mix(p_n,p_quer*q.x+p_laengs*q.y+p_n*sqrt(max(0.,1.-dot(q,q))),p_kraft));
}
