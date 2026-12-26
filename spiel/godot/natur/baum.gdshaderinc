#include "mond.gdshaderinc"
global uniform vec2 wind;
#include "res://natur/stand.gdshaderinc"
global uniform float jahresgang;
uniform sampler2D blatt : source_color, filter_linear_mipmap;
uniform sampler2D borke : source_color, filter_linear_mipmap,repeat_enable;
uniform sampler2D feld : filter_linear_mipmap,repeat_enable;
uniform sampler2D streu : repeat_enable,filter_linear_mipmap;
uniform sampler2D reisig : filter_linear_mipmap,repeat_disable;
// A felled tree: how many metres of it are free of boughs, half the thickness of its logs, how far the brushwood has
// rotted, the slope it lies on. And how long the timber is; below zero it has been taken out as goods.
instance uniform vec4 liegt=vec4(0.);
instance uniform float holzlang=0.;
#ifdef SCHATTEN
const float schnitt=0.;
#else
instance uniform float schnitt = 0.;
#endif
global uniform float blickweite;
// One when the focus lies under trees: then the whole wood in front of it opens.
global uniform float lichtung;
// One while something is being planned: the wood thins out, so that the ground shows what is marked there.
global uniform float planung;
uniform vec3 streulicht;
uniform vec3 strahl;
varying vec3 einfall;
varying float bluete;
// Apples: 0 none, 1 small and green, up to 2 ripe.
varying float apfel;
varying float durch;
// 0 to 1: how many leaves of this tuft lie on the ground.
varying float welk;
// Half the width of a card, to give it a belly.
varying float bauch;

// Two forms share a tree while the distance changes. Leaves open and close one by one, see vertex().
float maske(vec2 pixel){
    if (schnitt==0.) return 1.;
    float k=texelFetch(reisig,ivec2(pixel)%64,0).a;
    return (schnitt>0. ? k<schnitt : k>=-schnitt) ? 0. : 1.;
}
// The mip levels of fine twigs have low mean coverage but carry their own light.
vec4 trieb(vec2 uv,vec3 farbe) {
    vec3 daten=texture(reisig,uv-vec2(1.,0.)).rgb;
    vec2 stoff=daten.gb/max(.015,daten.r);
    // Snow lies on top of the twigs, their underside stays dark: that is what makes them read as wood.
    float reif=schnee*smoothstep(.34,.70,stoff.y);
    vec3 g=vec3(.74,.75,.78)*(.31+stoff.x*stoff.x*1.43)*mix(1.,.60,schnee);
    // Far off a card is mostly air. It thins out instead of closing to a solid fan.
    return vec4(mix(g*farbe,vec3(.86,.92,1.),reif*.92),daten.r*mix(1.55,2.29,smoothstep(.25,.7,daten.r)));
}
// How far a tree stands in the way: 0 not at all, 1 it steps aside.
float weicht(vec3 fuss,vec3 oben,mat4 blick,float m){
    float f=0.;
    if (blickweite<=0.) return f;
    vec3 a=(blick*vec4(fuss,1.)).xyz;
    vec3 b=(blick*vec4(fuss+oben*11.,1.)).xyz;
    float tiefe=-.5*(a.z+b.z)/blickweite;
    vec2 p=a.xy*m/max(.6,-a.z);
    vec2 q=b.xy*m/max(.6,-b.z);
    float breit=2.4*length(oben)*m/max(.6,-.5*(a.z+b.z));
    // Distance of its silhouette from the middle of the picture.
    vec2 d=vec2(max(0.,abs(mix(p.x,q.x,.5))-breit),max(0.,max(min(p.y,q.y),-max(p.y,q.y))));
    float vorn=1.-smoothstep(.94,1.03,-a.z/blickweite);
    float r=.10+.38*lichtung;
    f=max(f,vorn*(1.-smoothstep(r,r+.24,length(d*vec2(.75,1.)))));
    // Whatever would hang right before the lens.
    return max(f,1.-smoothstep(.20,.62,tiefe));
}
void vertex() {
    vec3 fuss = MODEL_MATRIX[3].xyz;
    vec3 oben = MODEL_MATRIX[1].xyz;
    float gross=length(oben);
    float art = COLOR.a;
    // A cut one, dressed or on a shoulder: stiff, never out of the way, and of one colour wherever it is carried.
    bool steif=art>.93 && art<.97;
    float t = steif ? .5 : fract(dot(fuss.xz,vec2(.361,.713)));
    float jahr = jahresgang + .023*t;
    // The whole leaf card shares this number, so it opens and closes as one.
    float los=fract(sin(dot(VERTEX-fuss,vec3(12.99,78.23,37.72)))*4375.85);
    if (UV2.x>9.) los=fract(UV2.x);
    float offen=1.;
    // A tree in the way ducks down to a sapling and keeps its leaves: no bare poles.
    float duckt=1.-.60*planung;
#ifndef SCHATTEN
    float f=smoothstep(.12,.80,weicht(fuss,oben,VIEW_MATRIX,abs(PROJECTION_MATRIX[1][1])));
    duckt=min(duckt,1.-.82*f);
#endif
    if (holzlang!=0. || steif) duckt=1.;
    oben*=duckt;
    gross*=duckt;
    VERTEX=fuss+(VERTEX-fuss)*duckt;
    // First the new leaves unfold, then the old ones close.
    if (schnitt>0.) offen*=smoothstep(0.,.3,(2.-2.*schnitt)*1.3-los);
    if (schnitt<0.) offen*=smoothstep(0.,.3,-2.*schnitt*1.3-los);
    if (art > .72 && art < .9 && dot(oben.xz,oben.xz)>.0001) VERTEX=fuss;
    bluete=0.;
    apfel=0.;
    durch=0.;
    bauch=0.;
    welk=0.;
    bool laub=art<.45;
    if (laub) {
        float frueh = 1.-smoothstep(.055,.20,jahr);
        bluete=(1.-smoothstep(.10,.20,jahr))*smoothstep(.50,.72,t);
        if (art<.25) {
            bluete=1.-smoothstep(.13,.21,jahr);
            apfel=smoothstep(.30,.40,jahr)*(1.-smoothstep(.60,.64,jahr))*(1.+smoothstep(.36,.47,jahr));
        }
        COLOR.rgb*=mix(vec3(1.),vec3(1.20,1.26,.98),frueh);
        COLOR.rgb*=mix(vec3(.66,.86,.98),vec3(1.14,1.04,.84),t);
        float herbst = smoothstep(.47,.555,jahresgang+.05*(t-.5)+.03*los);
        vec3 bunt = t<.36 ? vec3(.74,.17,.038) : t<.70 ? vec3(.74,.33,.036) : vec3(.70,.50,.050);
        float hell=COLOR.g/.23;
        COLOR.rgb = mix(COLOR.rgb,bunt*hell*(.80+.4*los),herbst*.94);
        // Leaves unfold in spring and drop one after the other.
        offen*=smoothstep(.040,.105,jahr-.012*los);
#ifdef SCHATTEN
        offen*=1.-smoothstep(.69,.757,jahresgang+.022*los);
#else
        // The tufts grow thin leaf by leaf, and only the last wisps go as a whole.
        welk=smoothstep(.685,.755,jahresgang+.03*los);
        offen*=1.-smoothstep(.733,.756,jahresgang+.012*los);
#endif
    }
    if (liegt.y>0.) {
        vec3 achse=normalize(oben);
        float lang=length(oben);
        float kippt=smoothstep(.45,.98,1.-achse.y);
        vec3 hin=vec3(achse.x,0.,achse.z)/max(.02,length(achse.xz));
        float s=dot(VERTEX-fuss,achse)/lang;
        vec3 quer=VERTEX-fuss-achse*s*lang;
        float an=UV2.x>9. ? UV2.y : s;
        float ab=smoothstep(0.,1.3,liegt.x-an);
        bool mitte=UV2==vec2(0.) && length(quer)<.60*lang;
        bool stamm=mitte && s<abs(holzlang);
        if (stamm) {
            // The axe takes off the thick bark and the knots, what is left is straight timber.
            vec3 n=NORMAL-achse*dot(NORMAL,achse);
            vec3 z=fuss+achse*s*lang+n/max(.01,length(n))*liegt.y*(1.-.05*s);
            VERTEX=mix(VERTEX,z,ab*step(.2,length(n)));
            if (holzlang<0.) VERTEX=fuss-vec3(0.,1.,0.);
        } else if (mitte) {
            // The thin top is brushwood like the rest.
            vec3 n=NORMAL-achse*dot(NORMAL,achse);
            VERTEX=mix(VERTEX,fuss+achse*s*lang+n/max(.01,length(n))*.045-vec3(0.,.06+liegt.z,0.),ab);
        } else {
            // Boughs drop where the axe has been, lie beside the trunk and rot away one by one.
            float weit=dot(VERTEX.xz-fuss.xz,hin.xz);
            float boden=fuss.y+liegt.w*weit;
            vec3 seite=vec3(-hin.z,0.,hin.x);
            float neben=dot(quer,seite);
            float faul=smoothstep(los*.7,los*.7+.3,liegt.z);
            // A bough of a spruce is one piece and falls to one side.
            float wo=UV2.x>9. ? (los>.5 ? 1. : -1.)*(.75+.5*fract(los*7.))-neben*.62 : sign(neben)*.55-neben*.42;
            VERTEX+=seite*wo*ab;
            NORMAL=mix(NORMAL,vec3(0.,1.,0.),.8*ab);
            NORMAL/=max(length(NORMAL),.001);
            VERTEX.y=mix(VERTEX.y,boden+.03+.17*los*los,ab);
            if (kippt>0.) VERTEX.y=max(VERTEX.y,mix(VERTEX.y,boden+.05+.22*los,kippt));
            VERTEX.y-=faul*(UV2==vec2(0.) ? .9 : .12);
            gross*=mix(1.,.44+.16*los,ab)*(1.-faul);
            COLOR.rgb*=mix(vec3(1.),vec3(.80,.74,.62),ab*(.4+.6*liegt.z));
            if (UV2.x>9.) VERTEX.y-=.9*faul;
        }
    }
    if (UV2.x>9.) {
        // A bough draws back to its trunk.
        vec3 w=fuss+oben*UV2.y;
        VERTEX=mix(w,VERTEX,offen);
        durch=.35;
    } else if (UV2!=vec2(0.)) {
#ifdef SCHATTEN
        VERTEX-=sonnenlicht*.9*gross;
        gross*=.86;
#endif
        VERTEX=mix(fuss+oben*dot(VERTEX-fuss,oben)/max(.0001,dot(oben,oben)),VERTEX,.8+.2*offen);
        VERTEX+=(INV_VIEW_MATRIX[0].xyz*UV2.x+INV_VIEW_MATRIX[1].xyz*UV2.y)*gross*offen;
        durch=1.;
        // Half the diagonal of the whole field, of which the card shows only the painted part.
        bauch=length(UV2)/length(fract(UV*4.)-.5)*.49*gross;
    }
    float h = max(0.,VERTEX.y-fuss.y);
    if (art < .72) {
        float a = TIME*1.61+dot(VERTEX.xz,vec2(.42,.27));
        VERTEX.xz += wind*(sin(a)+.32*sin(a*2.77))*(.02+h*.0075)*mix(1.,.36,step(.7,art));
        if (UV2!=vec2(0.) && UV2.x<9.) VERTEX+=INV_VIEW_MATRIX[1].xyz*sin(a*2.3+los*6.)*.018*length(wind);
    }
    COLOR.rgb *= (.84+.24*t)*(1.-.20*smoothstep(.40,.68,textureLod(feld,fuss.xz*.0043-wind*TIME*.0021,2.).r));
    einfall=streulicht+strahl*.24;
#ifdef FERNE
    // By the corner: a leaf is small against the haze. In the fragment the chip here drew black specks along the leaves.
    ferne=dunstig(VERTEX-CAMERA_POSITION_WORLD,mat4(1.),sonnenlicht);
    SONNENWAERTS_WELT
#endif
}
