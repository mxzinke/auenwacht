// Light on the edges that stand out, shade in the joints: what a painter adds last. For houses, things and stone;
// leaves, grass and ground have no edges.
#include "res://natur/fuge.gdshaderinc"
// The edges between two faces, found beforehand at half the size, see fugen.glsl.
global uniform sampler2D vorabkanten : repeat_disable, filter_linear;
global uniform float kantenlicht;

// By how much the colour changes. `norm` with the grain of the surface, `flach` without.
vec3 kantenton(vec2 uv,vec2 gross,vec3 ort,vec3 norm,vec3 flach,mat3 zurueck,vec3 sonne,float tag,float weiss){
    float d=-ort.z;
    float weit=max(1.,gross.y/1100.)*mix(1.5,1.,smoothstep(12.,45.,d));
    // How far a face bends within itself it knows best. The grain changes within a point or two: over the whole width it would count many times over.
    vec2 biegt=vec2(dFdx(flach.x)-dFdy(flach.y),dFdx(norm.x)-dFdy(norm.y));
    // A twig is thinner than the look is wide: its roundness alone knows nothing of the next one, so there the picture decides.
    float rund=biegt.x*weit, eng=smoothstep(.14,.30,abs(rund));
    float krumm=clamp(rund*3.2,-.8,.8);
    vec2 fund=textureLod(vorabkanten,uv,0.).rg;
    float bild=fund.r*2.-1., gilt=fund.g;
    if (gilt+eng>.004) {
        if (gilt>.004 && bild>0.) {
            // What is painted round has none between its flat pieces: there it faces another way than the piece itself does.
            // Between two round logs there is a joint all the same, and in it the roundness beside it no longer counts.
            vec3 eben=cross(dFdx(ort),dFdy(ort));
            gilt*=smoothstep(.955,.99,abs(dot(eben,flach))*inversesqrt(max(dot(eben,eben),1e-20)));
        }
        float k=bild*gilt;
        if (k<0.) krumm=mix(krumm,min(krumm,0.),min(1.,-3.*k));
        krumm=mix(krumm+k,bild,eng);
    }
    krumm+=clamp((biegt.y-biegt.x)*1.3,-.5,.5);
    if (abs(krumm)<=.06) return vec3(1.);
    float nah=1.-smoothstep(38.,105.,d);
    float vor=smoothstep(.06,.90,krumm)*nah, tief=smoothstep(.06,.90,-krumm)*nah;
    vec3 n=zurueck*norm;
    // Edges that look up or to the light catch most.
    float hin=.35+.40*clamp(n.y*.5+.5,0.,1.)+.45*max(dot(n,sonne),0.);
    // Under snow all edges are round and no brighter than the white beside them.
    float decke=weiss*smoothstep(.15,.55,n.y);
    vor*=1.-.92*decke;
    tief*=1.-.45*decke;
    return vec3(1.)+kantenlicht*(vor*hin*mix(vec3(1.05,1.31,1.70),vec3(1.06,1.,.88),tag)-tief*.45);
}
// Last of all, when colour and glow are there.
#define KANTEN(N,F) if (kantenlicht!=0. && VERTEX.z>-105. && DABEI) { vec3 k=kantenton(SCREEN_UV,VIEWPORT_SIZE,VERTEX,N,F,mat3(INV_VIEW_MATRIX),sonnenlicht,tageslicht,schnee); ALBEDO*=k; EMISSION*=k; }
