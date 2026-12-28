// The colours of the open country. Ground, blades and the hills beyond the map share them.
#include "mond.gdshaderinc"
#include "res://natur/seiten.gdshaderinc"
global uniform float jahresgang;
#include "res://natur/wind.gdshaderinc"
// What the character of the valley does to the grass; alpha: how much of it is peat and heather.
global uniform vec4 talton;
// From high up the turf in the sun is brighter, see licht.rs.
global uniform float wiesenlicht;
uniform sampler2D feld : repeat_enable,filter_linear_mipmap;
// Red: worn grass, green: near houses, blue: flowers, alpha: tall grass.
uniform sampler2D garten : repeat_disable,filter_linear;
// What lies in the ground, laid over it while somebody looks for it.
global uniform float bodenschau;
global uniform sampler2D schaubild : repeat_disable,filter_linear,hint_default_transparent;
const vec3 HALME=vec3(.144,.200,.034);
// When what grows on the meadow has its blossoms, heads or cobs, by its picture in blatt.png from 9 on, in parts of the year: they come,
// are all there, go, are gone. Beyond 1 it is the next spring. Ground and plants go by the same.
const vec4 BLUEHT[7]=vec4[](
    vec4(.22,.32,.94,1.05),  // 9 seed heads: they stand dry until the new grass
    vec4(.13,.22,.46,.57),   // 10 daisies
    vec4(.05,.13,.40,.55),   // 11 buttercups, the first of all
    vec4(.21,.28,.43,.51),   // 12 poppy and cornflower
    vec4(-1.,-1.,9.,9.),     // 13 corn, not here
    vec4(.27,.37,1.04,1.13), // 14 the cobs of the reed
    vec4(.26,.34,.46,.55));  // 15 water lilies
float blueht(int bild,float wurf) {
    vec4 b=BLUEHT[bild-9];
    float j=jahresgang+.05*(wurf-.5);
    return max(smoothstep(b.x,b.y,j)*(1.-smoothstep(b.z,b.w,j)),1.-smoothstep(b.z,b.w,j+1.));
}
// How high the grass stands: short after the winter, full from early summer on, laid down by the first frosts.
float grashoch() { return mix(.55,1.,smoothstep(.02,.22,jahresgang))*(1.-.42*smoothstep(.62,.80,jahresgang)); }
// Whoever walks through it treads it down for a moment: p, and how high above the ground. To the side, and how far down (0-1).
vec3 zertreten(vec2 p,mat4 wer,mat4 wer2,float weit) {
    vec3 s=vec3(0.);
    // Four at a time: this is asked for every blade near the eye.
    for (int i=0;i<4;i++) {
        vec4 x=p.x-vec4(wer[i].xz,wer2[i].xz), z=p.y-vec4(wer[i].yw,wer2[i].yw);
        vec4 l=max(sqrt(x*x+z*z),vec4(.05)), k=max(1.-l/weit,vec4(0.));
        s+=vec3(dot(x/l,k),dot(z/l,k),dot(k,vec4(1.)));
    }
    return s;
}

// What the windows throw on the ground at night, in the colour of a lantern. `karte` comes from haeuser.rs.
vec3 fensterlicht(float karte,vec3 c){
    return vec3(1.,.54,.17)*(c+vec3(.030,.026,.018))*karte*1.45*(1.-smoothstep(.97,1.,tageslicht));
}
// Large soft clouds of colour instead of speckles.
// In a wide land every countryside has a face of its own, see strich.rs. The tint, and the peat; straw, heather and last year's leaves.
global uniform sampler2D strichton : repeat_disable,filter_linear;
global uniform sampler2D strichart : repeat_disable,filter_linear;
// With the peat beside the colour, for the shores.
vec4 wiesengrund(vec2 p,vec4 g){
    vec4 tal=talton;
    vec3 art=vec3(0.);
    if (landweite>300.) {
        tal=textureLod(strichton,LANDORT(p),0.);
        tal.rgb*=2.;
        art=textureLod(strichart,LANDORT(p),0.).rgb;
    }
    vec2 a=textureLod(feld,p*.0052,1.).rg;
    vec2 b=textureLod(feld,p*.021+.37,1.).gr;
    float hell=smoothstep(.30,.74,.62*a.r+.38*b.x);
    float herb=smoothstep(.50,.80,.60*a.g+.40*b.y);
    vec2 d=textureLod(feld,p*.061+.71,1.).rg;
    vec3 c=mix(vec3(.032,.080,.017),vec3(.086,.148,.030),hell);
    c=mix(c,vec3(.132,.134,.042),herb*.50);
    // Within a few steps: clover, moss and dry places.
    c=mix(c,vec3(.034,.082,.024),smoothstep(.54,.70,d.x)*.62);
    c=mix(c,vec3(.150,.134,.050),smoothstep(.56,.74,d.y)*(.62-.3*g.a)*(1.-.65*g.g));
    c=mix(c,vec3(.098,.128,.036),g.a*.34);
    c=mix(c,vec3(.052,.104,.016),g.g*.42);
    c*=tal.rgb;
    if (tal.a>0.) {
        // Bent grass the colour of straw, dark peat, and heather that flowers in late summer.
        float frei=tal.a*(1.-.8*g.g);
        c=mix(c,vec3(.150,.112,.040),smoothstep(.44,.62,b.x)*.60*frei);
        c=mix(c,vec3(.052,.040,.022),smoothstep(.50,.66,a.g)*.55*frei);
        float bluete=smoothstep(.30,.42,jahresgang)*(1.-smoothstep(.56,.70,jahresgang));
        c=mix(c,mix(vec3(.086,.062,.032),vec3(.150,.060,.105),bluete),smoothstep(.52,.66,.5*d.x+.5*b.y)*.75*frei);
    }
    if (max(art.r,max(art.g,art.b))>0.) {
        art*=1.-.8*g.g;
        c=mix(c,vec3(.196,.166,.080),art.r*(.22+.58*smoothstep(.36,.60,.6*b.x+.4*d.y)));
        c=mix(c,vec3(.108,.068,.032),art.b*smoothstep(.40,.60,.6*d.y+.4*a.g)*.72);
        // Cushions of heather with green between them: brown all the year, and for some weeks not.
        float bluete=smoothstep(.30,.42,jahresgang)*(1.-smoothstep(.56,.70,jahresgang))*(.35+.65*tageslicht);
        c=mix(c,mix(vec3(.088,.062,.036),vec3(.128,.060,.106),bluete),art.g*smoothstep(.43,.66,.55*d.x+.45*b.y)*.78);
    }
    float frueh=1.-smoothstep(.05,.21,jahresgang);
    float herbst=smoothstep(.47,.70,jahresgang);
    c*=mix(vec3(1.),vec3(.88,1.10,1.02),frueh);
    vec3 falb=mix(vec3(.118,.100,.022),vec3(.190,.108,.028),smoothstep(.35,.7,.5*a.g+.5*b.x));
    return vec4(mix(c,falb,herbst*(.62-.22*g.g))*wiesenlicht,tal.a);
}
vec3 wiesenton(vec2 p,vec4 g){ return wiesengrund(p,g).rgb; }
vec3 geschaut(vec3 c,vec2 p){
    if (bodenschau<.01) return c;
    vec4 s=textureLod(schaubild,LANDORT(p),0.);
    vec3 f=pow(s.rgb,vec3(2.2));
    return mix(c,f*(.22+3.2*dot(c,vec3(.27,.59,.14))),s.a*bodenschau*.82);
}
// Under one grey lid there are none.
float wolkenschatten(vec2 p){
    return 1.-.20*(1.-TRUEB)*smoothstep(.40,.68,textureLod(feld,(p-windweg*WOLKENZUG)*.0043,2.).r);
}
