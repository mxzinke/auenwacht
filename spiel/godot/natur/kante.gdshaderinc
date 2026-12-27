// Light on the edges that stand out, shade in the joints: what a painter adds last. For houses, things and stone;
// leaves, grass and ground have no edges.
#include "res://natur/fuge.gdshaderinc"
global uniform sampler2D vorabtiefe : repeat_disable, filter_nearest;
// Which way everything faces, y down. Godot takes two channels for grey and cover.
global uniform sampler2D vorabnormalen : repeat_disable, filter_linear;
global uniform float kantenlicht;

float kantenlage(vec2 uv,vec2 weg){
    // Half a point aside: there the chip hands out the mean of two rows for the price of one.
    vec2 q=vec2(weg.x>0. ? 0. : .5,weg.x>0. ? .5 : 0.)/vec2(textureSize(vorabnormalen,0));
    vec2 hin=textureLod(vorabnormalen,uv+weg+q,0.).ra-textureLod(vorabnormalen,uv-weg+q,0.).ra;
    return weg.x>0. ? hin.x : hin.y;
}
// The same over two rows. A rim thinner than a point would else be hit by one point and missed by the next, and break into dots.
float kantenlage2(vec2 uv,vec2 weg){
    vec2 q=vec2(weg.x>0. ? 0. : 1.,weg.x>0. ? 1. : 0.)/vec2(textureSize(vorabnormalen,0));
    return .5*(kantenlage(uv,weg)+kantenlage(uv-2.*q,weg));
}
float kantensprung(vec2 uv,vec2 weg,vec2 m,float d){
    return abs(m.y/(textureLod(vorabtiefe,uv+weg,0.).r+m.x)+m.y/(textureLod(vorabtiefe,uv-weg,0.).r+m.x)-2.*d);
}
// By how much the colour changes. `norm` with the grain of the surface, `flach` without.
vec3 kantenton(vec2 uv,vec2 gross,vec3 ort,vec3 norm,vec3 flach,mat4 linse,mat3 zurueck,vec3 sonne,float tag,float weiss){
    float d=-ort.z;
    float weit=max(1.,gross.y/1100.)*mix(1.5,1.,smoothstep(12.,45.,d));
    // How far a face bends within itself it knows best. The grain changes within a point or two: over the whole width it would count many times over.
    vec2 biegt=vec2(dFdx(flach.x)-dFdy(flach.y),dFdx(norm.x)-dFdy(norm.y));
    vec3 quer=dFdx(ort), hoch=dFdy(ort);
    // The sharp edges lie between two faces and are looked for in the picture, the fine ones and the broad ones: a thin line with a soft seam.
    // Most points lie on something flat and are done after the first four looks.
    vec2 px=vec2(weit)/gross, b=px*2.6;
    float breit=2.*(kantenlage(uv,vec2(b.x,0.))+kantenlage(uv,vec2(0.,b.y)));
    // A twig is thinner than the look is wide: its roundness alone knows nothing of the next one, so there the picture decides.
    float rund=biegt.x*weit, eng=smoothstep(.14,.30,abs(rund));
    float krumm=clamp(rund*3.2,-.8,.8);
    // Between two tiles there is a rim of a point's width: beyond it everything faces the same way again.
    if (abs(breit)>.35 || eng>0.) {
        float fein=2.*(kantenlage2(uv,vec2(px.x,0.))+kantenlage2(uv,vec2(0.,px.y)));
        breit=2.*(kantenlage2(uv,vec2(b.x,0.))+kantenlage2(uv,vec2(0.,b.y)));
        float bild=clamp(.62*fein+.38*breit,-1.,1.);
        // What is painted round has none between its flat pieces: there it faces another way than the piece itself does.
        // Between two round logs there is a joint all the same, and in it the roundness beside it no longer counts.
        vec3 eben=cross(quer,hoch);
        float gilt=bild>0. ? smoothstep(.30,.60,max(abs(fein),abs(breit)))*smoothstep(.45,.85,breit)*smoothstep(.955,.99,abs(dot(eben,flach))*inversesqrt(max(dot(eben,eben),1e-20)))
            : smoothstep(.35,.60,-breit);
        if (gilt+eng>0.) {
            // Only within one body, never across an outline.
            vec2 m=vec2(linse[2].z,linse[3].z);
            float s=max(kantensprung(uv,vec2(px.x,0.),m,d),kantensprung(uv,vec2(0.,px.y),m,d));
            bild*=1.-smoothstep(.006*d+.02,.012*d+.10,s);
            float k=bild*gilt;
            if (k<0.) krumm=mix(krumm,min(krumm,0.),min(1.,-3.*k));
            krumm=mix(krumm+k,bild,eng);
        }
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
#define KANTEN(N,F) if (kantenlicht!=0. && VERTEX.z>-105. && DABEI) { vec3 k=kantenton(SCREEN_UV,VIEWPORT_SIZE,VERTEX,N,F,PROJECTION_MATRIX,mat3(INV_VIEW_MATRIX),sonnenlicht,tageslicht,schnee); ALBEDO*=k; EMISSION*=k; }
