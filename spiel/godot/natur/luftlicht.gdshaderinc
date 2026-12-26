// Haze and skylight, reckoned instead of looked up: the same values Godot takes from its environment, see licht.rs.
global uniform mat4 himmel_r;
global uniform mat4 himmel_g;
global uniform mat4 himmel_b;
// Where it begins and ends, how it bends and how dense it gets.
global uniform vec4 dunst;
global uniform vec3 dunstfarbe;
global uniform vec3 dunstsonne;
// What the whole sky gives to a face that looks towards n, in the world, and the weak light against the sun with it.
// Written to IRRADIANCE it takes the place of the one flat colour the environment has.
vec4 himmelslicht(vec3 n) {
    // On slivers thinner than a point n runs past the edge and gets far longer than 1: single points would glare.
    vec4 v=vec4(n*inversesqrt(max(dot(n,n),.0001)),1.);
    return vec4(max(vec3(dot(v,himmel_r*v),dot(v,himmel_g*v),dot(v,himmel_b*v)),0.),1.);
}
// What every lit material sets at the end, when its NORMAL is there. The second only for what is smooth enough to mirror the sky.
#define HIMMELSLICHT IRRADIANCE=himmelslicht(mat3(INV_VIEW_MATRIX)*NORMAL);
#define SPIEGELLICHT RADIANCE=himmelslicht(mat3(INV_VIEW_MATRIX)*reflect(-VIEW,NORMAL));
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
