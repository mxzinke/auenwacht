#include "mond.gdshaderinc"
global uniform vec2 wind;
global uniform vec3 sonnenlicht;
global uniform float jahresgang;
global uniform float schnee;
uniform sampler2D blatt : source_color, filter_linear_mipmap;
uniform sampler2D borke : source_color, filter_linear_mipmap,repeat_enable;
uniform sampler2D windbild : filter_linear_mipmap,repeat_enable;
uniform sampler2D streu : repeat_enable,filter_linear_mipmap;
instance uniform float schnitt = 0.;
uniform sampler2D reisig : filter_linear_mipmap,repeat_disable;
float rauschen(vec2 pixel) {
    return texelFetch(reisig,ivec2(pixel)%64,0).a;
}
float maske(vec2 pixel){
    if (schnitt==0.) return 1.;
    float k=rauschen(pixel);
    return schnitt>0. ? step(schnitt,k) : 1.-step(-schnitt,k);
}
// Only the cone between the eye and the aim point clears.
global uniform float blickweite;
float freiblick(vec3 v,vec2 uv,vec2 pixel){
    if (blickweite<=0. || -v.z>=blickweite*.84) return 1.;
    float r=length((uv-.5)*vec2(1.34,1.));
    float k=smoothstep(.10,.24,-v.z/blickweite);
    float da=smoothstep(.71,.84,-v.z/blickweite);
    da=max(da,smoothstep(.101,.283,r)*k);
    if(da>=1.) return 1.;
    return step(rauschen(pixel)+.002,da);
}
// The mip levels of fine twigs have low mean coverage but carry their own light.
vec4 trieb(vec2 uv,vec3 farbe) {
    vec3 daten=texture(reisig,uv-vec2(1.,0.)).rgb;
    float nadel=step(1.5,uv.x)*step(.5,uv.y);
    vec2 stoff=daten.gb/max(.015,daten.r);
    float reif=schnee*smoothstep(mix(.25,.39,nadel),.84,stoff.y);
    vec3 ton=mix(vec3(.68,.76,.82),vec3(.34,.52,.37),nadel);
    vec3 g=ton*(.31+stoff.x*stoff.x*1.43);
    g+=nadel*vec3(.54,.18,.01)*smoothstep(.65,.97,stoff.x);
    return vec4(mix(g*farbe,vec3(.64,.74,.87),reif*.86),daten.r*mix(2.29,1.11,nadel));
}
// Fade edge-on sprays before their mip levels turn into solid slivers.
float laubkante(vec2 uv) {
    vec2 x=dFdx(uv);
    vec2 y=dFdy(uv);
    float winkel=abs(x.x*y.y-x.y*y.x)/max(.0000001,dot(x,x)+dot(y,y));
    return smoothstep(.032,.19,winkel);
}
varying float decke;
varying float bluete;
vec3 fruehling(vec3 c,vec2 uv,float anzahl){
    if(jahresgang<.22 && uv.x>0. && uv.x<1.) {
        float blume=texture(streu,uv*2.35).r;
        c=mix(c,vec3(1.,.71,.66)*(.65+.55*blume),anzahl*smoothstep(.04,.51,blume));
    }
    return c;
}
uniform vec3 streulicht;
uniform vec3 strahl;
varying vec3 einfall;
#ifdef FERN
varying float reif;
#endif
void vertex() {
    vec3 fuss = MODEL_MATRIX[3].xyz;
    float art = COLOR.a;
    float h = max(0.,VERTEX.y-fuss.y);
    float t = fract(dot(fuss.xz,vec2(.361,.713)));
    float jahr = jahresgang + .023*t;
    if (art > .72 && art < .9 && dot(MODEL_MATRIX[1].xz,MODEL_MATRIX[1].xz)>.0001) {
        VERTEX=fuss;
    }
    decke = 1.;
    bluete=0.;
    if (art < .45) {
        float frueh = 1.-smoothstep(.055,.185,jahr);
        bluete=frueh*smoothstep(.32,.68,t);
        COLOR.rgb*=mix(vec3(1.),vec3(1.05,1.31,1.15),frueh);
        float herbst = smoothstep(.48,.655,jahresgang);
        vec3 rot = mix(vec3(1.65,.133,.035),vec3(1.64,.90,.055),t);
        COLOR.rgb *= mix(vec3(.71,.95,1.22),vec3(1.21,.98,.69),t);
        COLOR.rgb = mix(COLOR.rgb,rot,herbst);
        float saum=smoothstep(-.43,1.,dot(NORMAL,sonnenlicht));
        COLOR.rgb*=mix(vec3(.51,.76,1.23),vec3(1.13,1.02,.87),saum);
        float durch=max(0.,dot(normalize(VERTEX-CAMERA_POSITION_WORLD),sonnenlicht));
        COLOR.rgb+=vec3(.29,.19,.018)*durch*durch*tageslicht;
        decke = smoothstep(-.01,.028,jahr)*(1.-smoothstep(.673,.799,jahr));
    }
    if (art < .72) {
        float a = TIME*1.61+dot(VERTEX.xz,vec2(.42,.27));
        VERTEX.xz += wind*(sin(a)+.32*sin(a*2.77))*(.023+h*.009)*mix(1.,.36,step(.7,art));
    }
    COLOR.rgb *= (.61+.51*t)*(1.-.23*smoothstep(.34,.65,textureLod(windbild,fuss.xz*.0041-wind*TIME*.0024,2.).g));
    // Light a spray as a volume. The reverse side shares its sky and sun.
    float steil=max(0.,dot(NORMAL,sonnenlicht));
    if (UV.x>1.) {
        float nadel=step(1.5,UV.x)*step(.5,UV.y);
        float seite=dot(NORMAL.xz,sonnenlicht.xz);
        float licht=mix(.23,.18+.18*steil+.07*seite,nadel);
        einfall=streulicht+strahl*licht;
    }
#ifdef FERN
    else {
        float offen=UV.x>0. ? .49+.51*smoothstep(-.6,.6,NORMAL.y) : .47;
        einfall=streulicht*(.8+offen*.46)+strahl*(steil*.61*offen);
    }
    reif=schnee*smoothstep(.12,.77,NORMAL.y);
#endif
}
