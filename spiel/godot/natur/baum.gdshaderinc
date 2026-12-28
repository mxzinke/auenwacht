#include "mond.gdshaderinc"
#include "res://natur/wind.gdshaderinc"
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
// Its number, 0 to 1. Whoever stands takes it from his place; one that falls or is carried is told the number it stands with.
instance uniform float eigen=-1.;
uniform vec3 streulicht;
uniform vec3 strahl;
varying vec3 einfall;
varying float bluete;
// Apples: 0 none, 1 small and green, up to 2 ripe.
varying float apfel;
varying float durch;
// 0 to 1: how many leaves of this tuft lie on the ground. On a twig: how much of it still hides among the leaves.
varying float welk;
// Half the width of a card, to give it a belly.
varying float bauch;

// Near, middle and far form are one tree: where they change places each already has the shape of the next one. Until then
// the points wander from one to the other, by how far the tree itself is away. The numbers are WANDEL and TEIL in form.rs.
const vec4 WANDEL=vec4(13.,22.,40.,58.);
const float TEIL=.76;
// From very far off a few tufts and boughs stand for all of them, and from across the land fewer still: WEITAB, WEITER, GROSS
// and RIESIG in form.rs.
const vec4 WEITAB=vec4(205.,250.,330.,390.);
const vec2 GROSS=vec2(1.75,1.75);
// The mip levels of fine twigs have low mean coverage but carry their own light.
vec4 trieb(vec2 uv,vec3 farbe) {
    vec3 daten=texture(reisig,uv-vec2(1.,0.)).rgb;
    vec2 stoff=daten.gb/max(.015,daten.r);
    // Snow lies on top of the twigs, their underside stays dark: that is what makes them read as wood.
    float reif=schnee*smoothstep(.34,.70,stoff.y);
    vec3 g=vec3(.80,.755,.72)*(.31+stoff.x*stoff.x*1.43)*mix(1.,.60,schnee);
    // Far off a card is mostly air. It thins out instead of closing to a solid fan.
    return vec4(mix(g*farbe,vec3(.86,.92,1.),reif*.92),daten.r*mix(1.55,2.29,smoothstep(.25,.7,daten.r)));
}
// What the leaves turn to: beech, oak, birch, two colours each, in between lie the single trees.
const vec3 HERBSTFARBEN[6]=vec3[6](vec3(.74,.43,.040),vec3(.74,.17,.036), vec3(.60,.34,.055),vec3(.52,.21,.045),
    vec3(.76,.54,.045),vec3(.74,.43,.035));
void vertex() {
    vec3 fuss = MODEL_MATRIX[3].xyz;
    vec3 oben = MODEL_MATRIX[1].xyz;
    float gross=length(oben);
    float art = COLOR.a;
    // A cut one, dressed or on a shoulder: stiff, and of one colour wherever it is carried.
    bool steif=art>.93 && art<.97;
    float t = steif ? .5 : eigen<0. ? fract(dot(fuss.xz,vec2(.361,.713))) : eigen;
    float jahr = jahresgang + .023*t;
    // The whole leaf card shares this number, so it opens and closes as one.
    // Reckoned in the tree and not in the world: it keeps its leaves while it falls.
    float los=fract(dot((VERTEX-fuss)*mat3(MODEL_MATRIX),vec3(12.99,78.23,37.72))+t*7.);
    if (UV2.x>9.) los=fract(UV2.x);
    float offen=1.;
#ifndef SCHATTEN
    float was=abs(CUSTOM0.w);
    if (was>4.) {
        // The same tree from far off. Below zero it is one of those that make room.
        bool land=was>8.;
        vec2 von=land ? WEITAB.zw : WEITAB.xy;
        float weit=smoothstep(von.x,von.y,distance(fuss,CAMERA_POSITION_WORLD));
        if (weit>0.) {
            if (CUSTOM0.w<0.) {
                offen=1.-weit;
                if (weit>=1.) {
                    if (UV2.x<9.) UV2=vec2(0.);
                    VERTEX=fuss;
                }
            } else {
                VERTEX+=mat3(MODEL_MATRIX)*CUSTOM0.xyz*weit;
                COLOR.rgb*=1.+(was-(land ? 9. : 5.))*weit;
                if (UV2.x<9.) UV2*=mix(1.,land ? GROSS.y : GROSS.x,weit);
            }
        }
    } else if (was!=0.) {
        // 1 from close by, 2 less. Below zero it is the twin that vanishes under the other once both are the same.
        vec2 von=was>2. ? WANDEL.zw : WANDEL.xy;
        float nah=1.-smoothstep(von.x,von.y,distance(fuss,CAMERA_POSITION_WORLD));
        float heller=was-(was>2. ? 3. : 1.);
        VERTEX+=mat3(MODEL_MATRIX)*CUSTOM0.xyz*nah;
        COLOR.rgb*=1.+heller*nah;
        if (UV2!=vec2(0.) && UV2.x<9.) {
            float w=heller*4.*nah, s=sin(w), c=cos(w);
            UV2=mat2(vec2(c,s),vec2(-s,c))*UV2*mix(1.,TEIL,nah);
        }
        if (CUSTOM0.w<0. && nah<=0.) {
            if (UV2.x<9.) UV2=vec2(0.);
            VERTEX=fuss;
            offen=0.;
        }
    }
#endif
    if (art > .72 && art < .9 && dot(oben.xz,oben.xz)>.0001) VERTEX=fuss;
    bluete=0.;
    apfel=0.;
    durch=0.;
    bauch=0.;
    // From full leaves no twig sticks out, however close one is.
    welk=UV.x<=1. ? 0. : jahresgang>.5 ? 1.-smoothstep(.672,.728,jahresgang) : smoothstep(.075,.12,jahresgang);
    if (welk>=1.) VERTEX=fuss;
    bool laub=art<.45;
    if (laub) {
        float frueh = 1.-smoothstep(.055,.20,jahr);
        // Among the beeches stands a wild cherry here and there: white in spring, red in autumn.
        float kirsche=art<.30 ? smoothstep(.80,.84,t) : 0.;
        bluete=(1.-smoothstep(.10,.18,jahr))*kirsche;
        if (art<.25) {
            bluete=1.-smoothstep(.13,.21,jahr);
            apfel=smoothstep(.30,.40,jahr)*(1.-smoothstep(.60,.64,jahr))*(1.+smoothstep(.36,.47,jahr));
        }
        COLOR.rgb*=mix(vec3(1.),vec3(1.20,1.26,.98),frueh);
        COLOR.rgb*=mix(vec3(.66,.86,.98),vec3(1.14,1.04,.84),t);
        // One tree begins as summer ends, the next two weeks later, and each with single tufts.
        float herbst = smoothstep(.505,.585,jahresgang+.055*(fract(t*5.3)-.5)+.03*(los-.5));
        vec3 bunt;
        if (art<.25) {
            // A fruit tree is still green when its apples are red. It turns late, and yellow rather than red.
            herbst=smoothstep(.545,.64,jahresgang+.03*(t-.5)+.03*los);
            bunt=t<.36 ? vec3(.44,.34,.052) : t<.70 ? vec3(.62,.38,.044) : vec3(.56,.25,.042);
        } else {
            int wer=2*int((art-.26)*25.);
            bunt=mix(mix(HERBSTFARBEN[wer],HERBSTFARBEN[wer+1],smoothstep(.2,.8,fract(t*3.7))),vec3(.70,.13,.035),kirsche);
        }
        float hell=COLOR.g/.23;
        COLOR.rgb = mix(COLOR.rgb,bunt*hell*(.80+.4*los),herbst*.94);
        // Leaves unfold in spring, small at first and one after the other, and drop the same way.
        float auf=smoothstep(.040,.105,jahr-.012*los);
#ifdef SCHATTEN
        offen*=auf*auf;
#else
        offen*=auf>0. ? .4+.6*auf : 0.;
#endif
#ifdef SCHATTEN
        offen*=1.-smoothstep(.69,.757,jahresgang+.022*los);
#else
        // The tufts grow thin leaf by leaf, and only the last wisps go as a whole.
        welk=jahresgang<.5 ? 1.-smoothstep(0.,.8,auf) : smoothstep(.685,.755,jahresgang+.03*los);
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
        bool mitte=UV2==vec2(0.) && UV.x<0.;
        bool stamm=mitte && s<abs(holzlang);
        if (stamm) {
            // The axe takes off the thick bark and the knots, what is left is straight timber. The cut shrinks with it.
            vec3 n=NORMAL-achse*dot(NORMAL,achse);
            if (dot(n,n)<.04) n=quer;
            vec3 z=fuss+achse*s*lang+n/max(.01,length(n))*liegt.y*(1.-.05*s);
            VERTEX=mix(VERTEX,z,ab);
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
            // Any other bough is one piece as well and falls to one side.
            float wo=UV2.x>9. ? (los>.5 ? 1. : -1.)*(.75+.5*fract(los*7.))-neben*.62 : sign(neben)*.55-neben*.42;
            float z=UV2.x>9. ? floor(UV2.x)-11. : -1.;
            vec3 lage=VERTEX+seite*wo;
            lage.y=boden+.03+.17*los*los+(UV.x<0. ? .05+.05*NORMAL.y : 0.);
            if (z>=0.) {
                // The bough of a spruce is flat: it is laid down as it grew, its foot to the trunk, each a little askew. RICHTUNGEN in form.rs.
                float w=(z+.5)*TAU/64., dreh=(fract(los*13.)-.5)*1.7;
                vec3 aus=mat3(MODEL_MATRIX)*vec3(sin(w),0.,cos(w));
                aus/=max(length(aus),.001);
                vec3 weg=VERTEX-fuss-achse*an*lang;
                float da=dot(aus,seite)>0. ? 1. : -1.;
                vec3 hinaus=seite*da*cos(dreh)+hin*sin(dreh);
                float vor=dot(achse,hin)*an*lang+(fract(los*29.)-.5)*1.3;
                lage=fuss+hin*vor+seite*da*(.25+.45*fract(los*7.))+hinaus*dot(weg,aus)+vec3(-hinaus.z,0.,hinaus.x)*dot(weg,cross(achse,aus));
                lage.y=fuss.y+liegt.w*dot(lage.xz-fuss.xz,hin.xz)+.05+.16*los+.35*abs(dot(weg,achse));
            }
            VERTEX=mix(VERTEX,lage,ab);
            // Wood stays round, twigs and leaves lie flat.
            bool rund=UV.x<0.;
            if (!rund) NORMAL=mix(NORMAL,vec3(0.,1.,0.),.8*ab);
            NORMAL/=max(length(NORMAL),.001);
            if (kippt>0.) VERTEX.y=max(VERTEX.y,mix(VERTEX.y,boden+.05+.22*los,kippt));
            VERTEX.y-=faul*(UV2==vec2(0.) ? .9 : .12);
            bool nadel=art>.5 && art<.7;
            // The dark twigs inside a spruce come off with its boughs.
            gross*=mix(1.,nadel && UV.x<.25 && UV.y<.5 ? 0. : .44+.16*los,ab)*(1.-faul);
            COLOR.rgb*=mix(vec3(1.),vec3(.80,.74,.62),ab*(.4+.6*liegt.z));
            // Needles go rusty before they fall.
            if (nadel) COLOR.rgb=mix(COLOR.rgb,vec3(1.25,.60,.24)*COLOR.g,ab*smoothstep(los*.35,los*.35+.35,liegt.z)*.9);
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
        vec2 ecke=UV2;
        if (UV.x<.25 && UV.y>.25 && UV.y<.5) {
            // The dark twigs of a spruce stand around the trunk, so they hide it from wherever one looks. They point the way it does, also when it falls.
            vec2 a=vec2(dot(oben,INV_VIEW_MATRIX[0].xyz),dot(oben,INV_VIEW_MATRIX[1].xyz)+.2*length(oben));
            a/=max(length(a),.001);
            ecke=vec2(a.y*UV2.x+a.x*UV2.y,a.y*UV2.y-a.x*UV2.x);
            VERTEX+=INV_VIEW_MATRIX[2].xyz*.4*gross;
        }
        VERTEX+=(INV_VIEW_MATRIX[0].xyz*ecke.x+INV_VIEW_MATRIX[1].xyz*ecke.y)*gross*offen;
        durch=1.;
        // Half the diagonal of the whole field, of which the card shows only the painted part.
        bauch=length(UV2)/length(fract(UV*4.)-.5)*.49*gross;
    }
    // The feast's fir, lying down: what is under it is pressed flat (festplatz::am_boden).
    if (steif && liegt.x>0.) VERTEX.y=max(VERTEX.y,fuss.y+.03+.14*los);
    // On a shoulder it is tied up: the boughs lie along the trunk, and one sees who carries it.
    if (steif && liegt.x==0.) {
        vec3 achse=oben/max(gross,.001), weg=VERTEX-fuss;
        weg-=achse*dot(weg,achse);
        VERTEX+=achse*length(weg)*.95-weg*.7;
    }
#ifndef SCHATTEN
    if (INSTANCE_CUSTOM.r+INSTANCE_CUSTOM.g>0.) {
        // A stump: how grey its cut has become, and whether it was a birch.
        if (UV.x<-3.) COLOR.rgb=mix(min(COLOR.rgb,vec3(.74,.55,.33)),vec3(.15,.132,.108),INSTANCE_CUSTOM.r*.85);
        else COLOR.rgb*=mix(1.,.12+.88*smoothstep(.10,.60,(VERTEX.y-fuss.y)/gross),INSTANCE_CUSTOM.g);
    }
#endif
    float h = max(0.,VERTEX.y-fuss.y);
    if (!steif && (art<.72 || liegt.y<=0.)) {
        // Trunk and crown give way to the gust as one, the more the higher up. A storm bends what the breeze only stirs.
        float kraft=length(wind);
        vec2 zug=brise(fuss.xz);
        float a=TIME*1.61-dot(fuss.xz,wind)/max(kraft,.05)*.35+t*4.;
        VERTEX.xz+=(zug*(.42*kraft+.62*sin(a)+.22*sin(a*1.73+1.))+vec2(-zug.y,zug.x)*.25*sin(a*1.27+t*9.))*h*(.008+.0009*h);
        if (art<.72) {
            // Then each bough for itself, and the leaves turn.
            float b=TIME*3.9+dot(VERTEX.xz,vec2(.9,.7))+h*.6;
            VERTEX.xz+=zug*sin(b)*(.02+h*.0025);
            if (UV2!=vec2(0.) && UV2.x<9.) VERTEX+=INV_VIEW_MATRIX[1].xyz*sin(b*1.4+los*6.)*.022*length(zug);
        }
    }
    COLOR.rgb *= (.84+.24*t)*(1.-.20*(1.-TRUEB)*smoothstep(.40,.68,textureLod(feld,(fuss.xz-windweg*WOLKENZUG)*.0043,2.).r));
    einfall=streulicht+strahl*.24;
#ifdef FERNE
    // By the corner: a leaf is small against the haze.
    ferne=dunstig(VERTEX-CAMERA_POSITION_WORLD,mat4(1.),sonnenlicht);
    SONNENWAERTS_WELT
#endif
}
