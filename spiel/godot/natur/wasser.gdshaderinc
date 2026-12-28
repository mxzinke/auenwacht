#include "schnee.gdshaderinc"
#include "res://natur/stand.gdshaderinc"
#include "res://natur/wind.gdshaderinc"
global uniform vec4 talton;
global uniform sampler2D strichton : repeat_disable,filter_linear;
// How brown the water is from the peat around it.
varying float moor;
uniform sampler2D wellen : repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D feld : repeat_enable, filter_linear_mipmap;
uniform sampler2D ufer : repeat_disable, filter_linear;
uniform vec3 strahl;
// What stands behind and under the surface, and how far away it is.
#define SCHIRM
#include "res://natur/vorab.gdshaderinc"
varying vec3 ort;
#include "res://natur/seiten.gdshaderinc"
#ifdef EIS
#include "eis.gdshaderinc"
#endif
#include "luftlicht.gdshaderinc"
#include "spiegel.gdshaderinc"
#include "tropfen.gdshaderinc"
void vertex(){
    ort=VERTEX;
    moor=landweite>300. ? textureLod(strichton,LANDORT(ort.xz),0.).a : talton.a;
}
float ferne(vec2 uv,mat4 bild) {
    return -bild[3][2]/(textureLod(tiefen,uv,0.).r+bild[2][2]);
}
// Light nets on the bed: where two trains of waves cross they focus.
float netz(vec2 p,float t) {
    float a=texture(feld,p*.21+vec2(t*.013,-t*.009)).g;
    float b=texture(feld,mat2(vec2(.6,.8),vec2(-.8,.6))*p*.25+vec2(-t*.011,t*.012)).g;
    float k=1.-abs(a-b)*7.;
    return k>0.?k*k*k:0.;
}
void fragment() {
    SPECULAR=0.;
    vec2 p=ort.xz;
    float t=TIME;
    // Three trains of waves that never line up. Close to the shore they lie down.
    vec4 zug=texture(feld,p*.09);
    float tiefe=-UV.y+.10*(zug.g-.5);
    float ruhe=smoothstep(-.05,.9,tiefe);
    vec4 a=texture(wellen,p*.043-windweg*.011);
    vec4 b=texture(wellen,mat2(vec2(.74,.67),vec2(-.67,.74))*p*.101+t*vec2(.009,-.014));
    vec4 f=texture(wellen,mat2(vec2(.31,-.95),vec2(.95,.31))*p*.27+t*vec2(-.021,.017));
    vec2 hang=((a.rg-.5)*.85+(b.rg-.5)*.70+(f.rg-.5)*.45)*(.35+.65*ruhe)*(.8+.4*length(wind));
    // Gusts wander over it: ruffled here, and next to it as smooth as glass.
    vec4 fleck=texture(feld,(p-windweg*BOENZUG)*.0135);
    float boe=smoothstep(.40,.62,.65*fleck.r+.35*zug.r+.16*(stoss(p)-.5));
    hang*=.40+.95*boe;
    // A river draws its waves along, in two short runs that take turns.
    float stark=(1.-COLOR.a)*COLOR.b;
    float strich=0.;
    float gischt=0.;
    if (stark>.02) {
        vec2 v=COLOR.rg-.5;
        v/=max(length(v),.001);
        // A bend changes the drift, never the origin of the texture. Otherwise distant fords stretch into stripes.
        float lauf=t*.22;
        vec2 lage=p*.18;
        vec2 weg=v*(1.18*(.6+stark));
        vec4 r=mix(texture(wellen,lage-fract(lauf)*weg),texture(wellen,lage+.37-fract(lauf+.5)*weg),abs(2.*fract(lauf)-1.));
        vec2 q=r.rg-.5;
        hang=mix(hang,(q-.46*v*dot(q,v))*1.49,.62*min(stark*1.6,1.));
        strich=smoothstep(.60,.78,r.b)*stark;
        // Over the gravel of a ford it breaks: long torn threads that run with it.
        gischt=.85*smoothstep(.52,.72,.66*r.b+.30*b.b+.22*(fleck.g-.5))*smoothstep(.20,.55,stark)*(1.-smoothstep(.12,.42,tiefe));
    }
#ifdef EIS
    // No wave runs and no ring opens on what is frozen; near its edge the water lies still.
    Eis eis=eisdecke(p,-UV.x,zug,sonnenlicht);
    hang*=1.-.65*eis.nah;
    hang=mix(hang,eis.rau,eis.decke);
#endif
    float ring=0.;
    if (regen>.015) {
        ring=ringe(p,t,regen);
#ifdef EIS
        ring*=1.-eis.decke;
#endif
    }
    vec3 n=normalize(vec3(-hang.x*.34+ring*.1,1.,-hang.y*.34+ring*.21));
    vec3 auge=mat3(INV_VIEW_MATRIX)*VIEW;
    vec3 spiegel=reflect(-auge,n);
    // One looks through it: what lies below bends with the waves and drowns in green and blue.
    float weit=-VERTEX.z;
    vec3 unten=dahinter(SCREEN_UV,INV_PROJECTION_MATRIX);
    float dick=max(0.,distance(unten,VERTEX));
    vec2 knick=(VIEW_MATRIX*vec4(hang.x,0.,hang.y,0.)).xy*.055*min(dick,1.2)/max(weit*.12,.5);
    vec2 uv=SCREEN_UV+vec2(knick.x,-knick.y);
    vec3 schief=dahinter(uv,INV_PROJECTION_MATRIX);
    // Never bend in what stands before the water, nor a lily that lies on it further back.
    if (-schief.z>weit && (INV_VIEW_MATRIX*vec4(schief,1.)).y<.0) { unten=schief; dick=distance(unten,VERTEX); } else uv=SCREEN_UV;
    vec3 bett=(INV_VIEW_MATRIX*vec4(unten,1.)).xyz;
    float unter=max(0.,-bett.y);
    vec3 klar=exp(-(dick*.42+unter*.75)*vec3(1.25,.42,.44));
    vec3 grund=textureLod(schirm,uv,0.).rgb*vec3(.80,.93,.90);
    // Between snow and ice open water is a dark hole.
    grund*=1.-.55*schnee;
    float fokus=exp(-unter*1.4)*smoothstep(.02,.22,unter)*smoothstep(.05,.35,sonnenlicht.y)*tageslicht*(1.-TRUEB);
    grund*=1.+fokus*(netz(bett.xz+hang*.3,t)*1.5-.16);
    // The water itself: turquoise over sand, then green, then a deep blue.
    vec3 c=mix(vec3(.034,.150,.132),vec3(.007,.050,.080),smoothstep(.15,2.1,tiefe));
    c*=.90+.26*(b.b-.5)+.20*(a.b-.5);
    // Water that comes out of the peat is brown as tea.
    c=mix(c,vec3(.040,.030,.013),moor*.78);
    klar*=mix(vec3(1.),vec3(.40,.68,.76),smoothstep(.15,.6,stark));
    klar*=mix(vec3(1.),exp(-(dick*.8+unter*.8)*vec3(.35,.75,1.5)),moor);
    c+=vec3(.045,.060,.058)*strich*tageslicht;
    // Ruffled water shows the sky from every side, it is paler than the smooth.
    c*=.86+.32*boe;
    c+=vec3(.010,.019,.021)*boe*ruhe*(1.-.7*moor)*(.15+.85*tageslicht);
    c*=1.-.35*schnee;
    // By moonlight it is dark, not blue as ink.
    c*=mix(mix(vec3(1.25,.66,.36),vec3(.55,.70,1.),moor),vec3(1.),tageslicht);
    float rand=0.;
    vec2 haus=vec2(0.);
    vec3 sicht=reflect(-auge,mix(vec3(0.,1.,0.),n,.30));
    // Sample the height and crown maps along the reflected ray.
    for (int i=0;i<5;i++){
        float weg=(1.1+float(i*i)*.96)*(.86+.28*f.b);
        vec4 h=texture(ufer,LANDORT(p+sicht.xz*weg+hang*.7));
        float y=weg*sicht.y-h.r*8.+1.;
        float decke=smoothstep(.028,.24,h.b)*8.6;
        float hit=smoothstep(.03,.20,h.g)*smoothstep(-1.42,.84,h.a*16.-y);
        hit*=1.-smoothstep(.54,.94,rand);
        haus+=vec2(hit,hit*smoothstep(-1.68,.37,y-h.g*16.))*(1.-haus.x);
        // Far crowns fade, else the last step draws a hard line on the water.
        rand=max(rand,max(hit*.62,smoothstep(-2.6,4.2,decke-y)*(1.-.19*float(i))));
    }
    // From high above the shore no longer stands on its head.
    rand*=(1.-smoothstep(.60,.97,sicht.y))*.85;
    float fresnel=.085+.735*pow(1.-clamp(dot(n,auge),0.,1.),3.4);
    float abend=abendhimmel(sonnenlicht);
    float zur=zur_sonne(spiegel,sonnenlicht);
    // Clouds drift over the mirror, ruffled water is paler, black water swallows half of it.
    float wolke=smoothstep(.50,.80,texture(feld,(p+spiegel.xz*30.-windweg*WOLKENZUG)*.0047).b);
    vec3 himmel=himmelsbild(spiegel,sonnenlicht,tageslicht,regen,wolke)*(.86+.40*boe)*(1.-.50*moor*tageslicht);
    vec3 bild=mix(himmel,vec3(.040,.085,.040)*(.35+.65*tageslicht),rand);
    // What the camera sees anyway stands in the mirror as it is: stage, boats, trunks, roofs.
    vec3 blick=normalize(VERTEX);
    // Where the waves turn faster than the points of the picture lie, next to each other one finds a wall and the next one sky, and all of
    // it sparkles as the eye moves. There only the calm of the water is left to the mirror.
    float kraus=length(dFdx(n.xz))+length(dFdy(n.xz));
    vec3 flach=normalize(mix(vec3(0.,1.,0.),n,.42/(1.+kraus*18.)));
    vec3 lauf=reflect(blick,normalize((VIEW_MATRIX*vec4(flach,0.)).xyz));
    vec4 treffer=vec4(0.);
    float schritt=.16+weit*.006;
    vec3 q=VERTEX;
    // Where next to nothing is mirrored nobody needs to search.
    int suche=fresnel*1.25+.20>.05 && weit<140. ? 18 : 0;
    float steil=dot(lauf,VIEW_MATRIX[1].xyz), hinauf=0.;
    for (int i=0;i<suche;i++) {
        q+=lauf*schritt;
        // Above the crowns on the highest hill nothing is left to be met.
        hinauf+=steil*schritt;
        if (hinauf>38.) break;
        vec4 h=PROJECTION_MATRIX*vec4(q,1.);
        vec2 u=h.xy/h.w*.5+.5;
        if (h.w<=0. || any(lessThan(u,vec2(0.))) || any(greaterThan(u,vec2(1.)))) break;
        float hier=ferne(u,PROJECTION_MATRIX);
        if (q.z<hier && hier-q.z<schritt*2.2+.25 && hier>-400.) {
            // Back to the edge that was crossed.
            vec3 x=q-lauf*schritt, y=q;
            for (int k=0;k<4;k++) {
                vec3 m=(x+y)*.5;
                vec4 g=PROJECTION_MATRIX*vec4(m,1.);
                u=g.xy/g.w*.5+.5;
                if (m.z<ferne(u,PROJECTION_MATRIX)) y=m; else x=m;
            }
            // Only what stands above the water has a mirror image, lilies lie on it.
            float hoch=(INV_VIEW_MATRIX*vec4(dahinter(u,INV_PROJECTION_MATRIX),1.)).y;
            vec2 saum=smoothstep(vec2(0.),vec2(.08),u)*smoothstep(vec2(0.),vec2(.08),1.-u);
            // Single dark leaves would lie on the water like pepper.
            treffer=vec4(max(textureLod(schirm,u,0.).rgb,bild*.5),saum.x*saum.y*smoothstep(.05,.12,hoch));
            break;
        }
        schritt*=1.24;
    }
    // A low sun lays the whole sky on the lake, seen from any height.
    float spiegelt=min(1.,fresnel*(.80+.55*boe)+.52*rand*ruhe*(1.-.45*boe)+(.03+.17*zur*smoothstep(.75,.30,spiegel.y))*abend*tageslicht*(1.-.5*moor)*(1.-fresnel));
    // The low light would dye the water itself like skin: the depth keeps its petrol, and sinks with the sun.
    c*=mix(vec3(1.),vec3(.36,.98,.98),abend*tageslicht);
    c=mix(c,bild,spiegelt);
    float echt=treffer.a*min(1.,fresnel*1.25+.20);
    vec3 dach=mix(vec3(.20,.055,.030),vec3(.48,.53,.58),schnee);
    c=mix(c,mix(vec3(.36,.271,.180),dach,haus.y),haus.x*smoothstep(.02,.45,tiefe)*(.16+.55*fresnel));
    // The water laps at the shore: two thin torn hems, one after the other, and lace between them.
    float spitze=texture(wellen,p*.61+hang*.5+t*vec2(.004,-.003)).b*.6+texture(feld,p*.47-t*vec2(.006,.002)).g*.4;
    float schaum=0.;
    for (int i=0;i<2;i++) {
        float takt=fract(t*.085+float(i)*.5+a.b*.55);
        float wo=mix(.34,.015,takt);
        float breit=mix(.020,.050,takt);
        float zug=1.-smoothstep(breit*.35,breit,abs(tiefe-wo-(spitze-.5)*.10));
        schaum=max(schaum,zug*smoothstep(0.,.35,takt)*smoothstep(1.,.80,takt)*smoothstep(.36,.58,spitze+.10*takt));
    }
    schaum=max(schaum,(1.-smoothstep(.0,.045,tiefe))*smoothstep(.40,.62,spitze)*.7);
    // They break where the gusts drive them in, elsewhere the shore lies quiet. In a current there are none.
    schaum*=smoothstep(.40,.60,zug.b+.35*(boe-.5))*(1.-smoothstep(.15,.5,stark));
    // Whatever stands in the water wears a ring.
    float am_stein=(1.-smoothstep(.03,.13+.10*spitze,dick))*smoothstep(.10,.22,tiefe);
    schaum=max(schaum,gischt);
    schaum=max(schaum,am_stein*smoothstep(.38,.56,spitze)*.75);
    schaum=max(schaum,.55*strich*smoothstep(.62,.12,tiefe)*smoothstep(.0,.06,tiefe));
    c+=vec3(.42,.52,.52)*ring*.29*(.2+.8*tageslicht);
    float offen=1.;
#ifdef EIS
    vec3 stumpf=himmel*(1.-rand)+vec3(.040,.085,.040)*(.35+.65*tageslicht)*rand;
    stumpf=mix(stumpf,mix(vec3(.36,.271,.180),dach,haus.y),haus.x*.8);
    vec3 frost=eisfarbe(eis,p,c,stumpf,fresnel,abend);
    // Under a low sun ice goes blue as well, only the snow on it takes the red.
    frost*=mix(vec3(1.),vec3(.68,.94,1.42),abend*tageslicht*(1.-.8*eis.schnee)*.9);
    c=mix(c,frost,eis.decke);
    n=mix(n,vec3(0.,1.,0.),eis.decke);
    offen-=eis.decke;
#endif
    // Sparkle: sharp on the fine waves, wide under a low sun.
    // Lace, not paint: thin where the hem runs out, and grey at night.
    // On a tarn hardly a wave runs.
    schaum*=(.42+.30*smoothstep(.45,.75,spitze))*(1.-.88*moor);
    float durch=1.-spiegelt;
#ifdef EIS
    durch*=1.-eis.decke;
    echt*=1.-.75*eis.decke;
    schaum*=1.-eis.decke;
#endif
    vec3 fein=normalize(vec3(-(hang.x+(f.r-.5)*.8)*.42,1.,-(hang.y+(f.g-.5)*.8)*.42));
    float licht=max(0.,dot(reflect(-auge,fein),sonnenlicht));
    // Waves smaller than a point of the picture spread the sparkle instead of throwing it at single points.
    vec3 fx=dFdx(fein), fy=dFdy(fein);
    vec3 scharf=1./(vec3(1./420.,1./48.,1./120.)+min(dot(fx,fx)+dot(fy,fy),.02));
    vec3 funkelt=pow(vec3(licht),scharf)*sqrt(scharf*vec3(1./420.,1./48.,1./120.));
    float glanz=funkelt.x*2.2+funkelt.y*.10+abend*funkelt.z*.55;
    // The moon and a low sun lay a road of light on it, straight towards whoever looks.
    vec3 hin=reflect(-auge,fein);
    float strasse=max(0.,dot(normalize(hin.xz+vec2(1e-4)),normalize(sonnenlicht.xz+vec2(1e-4))));
    float hoeher=hin.y-sonnenlicht.y;
    glanz+=max(abend,1.-tageslicht)*pow(strasse,110.)*exp(-mix(26.,9.,tageslicht)*hoeher*hoeher)*smoothstep(.52,.74,.6*f.b+.4*b.b-mix(.05,0.,tageslicht)-.07*moor)*1.1*(1.-.5*moor);
    vec3 reflex=mix(vec3(.62,.72,.86),mix(vec3(1.,.93,.78),vec3(1.,.56,.20),abend),tageslicht)*glanz*offen*(.22+.78*tageslicht)*(1.-rand*.8)*(1.-TRUEB);
    // Vertex lighting preserves local lamps. Correct the sun term for each wave.
    vec3 licht_grund=grund*klar*durch;
    c*=1.-klar*durch;
    // Next to the bank the surface thins out to nothing, no knife edge between sand and lake.
    float haut=smoothstep(.09*spitze-.02,.05+.09*spitze,dick);
    vec3 weiss=vec3(.74,.82,.80);
    ALBEDO=mix(c,weiss,schaum)*(1.-echt);
    EMISSION=((licht_grund+reflex)*(1.-schaum)+c*strahl*(max(dot(n,sonnenlicht),0.)-sonnenlicht.y))*(1.-echt)+treffer.rgb*vec3(.86,.94,.96)*echt;
    ALPHA=haut;
    HIMMELSGABE
}
