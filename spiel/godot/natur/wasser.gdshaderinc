global uniform float schnee;
global uniform float regen;
global uniform float tageslicht;
global uniform vec3 sonnenlicht;
global uniform vec2 wind;
uniform sampler2D wellen : repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D feld : repeat_enable, filter_linear_mipmap;
uniform sampler2D kies : source_color, repeat_enable, filter_linear_mipmap;
uniform sampler2D ufer : repeat_disable, filter_linear;
uniform vec3 strahl;
varying vec3 ort;
#ifdef EIS
#include "eis.gdshaderinc"
#endif
void vertex(){ort=VERTEX;}
void fragment() {
    SPECULAR=0.;
    vec2 p=ort.xz;
    float t=TIME;
    // Three trains of waves that never line up. Close to the shore they lie down.
    float tiefe=-UV.x+.10*(texture(feld,p*.09).g-.5);
    float ruhe=smoothstep(-.05,.9,tiefe);
    vec4 a=texture(wellen,p*.043-wind*t*.007);
    vec4 b=texture(wellen,mat2(vec2(.74,.67),vec2(-.67,.74))*p*.101+t*vec2(.009,-.014));
    vec4 f=texture(wellen,mat2(vec2(.31,-.95),vec2(.95,.31))*p*.27+t*vec2(-.021,.017));
    vec2 hang=((a.rg-.5)*.85+(b.rg-.5)*.70+(f.rg-.5)*.45)*(.35+.65*ruhe)*(.8+.4*length(wind));
#ifdef EIS
    // No wave runs and no ring opens on what is frozen; near its edge the water lies still.
    Eis eis=eisdecke(p,-UV.x,tiefe,sonnenlicht);
    hang*=1.-.65*eis.nah;
    hang=mix(hang,eis.rau,eis.decke);
#endif
    float ring=0.;
    if (regen>.015) {
        // Every drop falls somewhere else: cells of two sizes, each drop with its own place, hour and reach.
        for (int s=0; s<2; s++) {
            vec2 g=(s==0?p:mat2(vec2(.79,.61),vec2(-.61,.79))*p)*(s==0?1.05:1.72)+float(s)*17.3;
            vec2 z=floor(g);
            vec3 w=fract(sin(vec3(dot(z,vec2(127.1,311.7)),dot(z,vec2(269.5,183.3)),dot(z,vec2(419.2,371.9))))*43758.5);
            float takt=t*(1.3+w.x*.7)+w.z*9.;
            float r=fract(takt);
            // Each time round it lands elsewhere, and now and then not at all.
            vec3 v=fract(w*vec3(1.,1.37,1.91)+floor(takt)*vec3(.618,.754,.569));
            float weit=.16+.14*v.z;
            vec2 o=vec2(weit)+(1.-2.*weit)*v.xy;
            float d=length(fract(g)-o);
            ring=max(ring,(1.-smoothstep(0.,.045,abs(d-r*weit)))*(1.-r)*(1.-r)*step(v.z,.35+.65*regen)*min(regen*1.4,1.)*(s==0?1.:.7));
        }
#ifdef EIS
        ring*=1.-eis.decke;
#endif
    }
    vec3 n=normalize(vec3(-hang.x*.34+ring*.1,1.,-hang.y*.34+ring*.21));
    vec3 auge=mat3(INV_VIEW_MATRIX)*VIEW;
    vec3 spiegel=reflect(-auge,n);
    // From warm shallows over green to a deep blue.
    vec3 grund=texture(kies,(p+hang*.8)*.23).rgb*vec3(.52,.52,.38)+vec3(.02,.03,.015);
    vec3 c=mix(vec3(.105,.215,.160),vec3(.028,.108,.142),smoothstep(.25,2.6,tiefe));
    c=mix(grund,c,smoothstep(.0,.72,tiefe));
    c*=.94+.16*(b.b-.5)+.12*(a.b-.5);
    float rand=0.;
    vec2 haus=vec2(0.);
    vec3 sicht=reflect(-auge,mix(vec3(0.,1.,0.),n,.30));
    // Sample the height and crown maps along the reflected ray.
    for (int i=0;i<5;i++){
        float weg=(1.1+float(i*i)*.96)*(.86+.28*f.b);
        vec4 h=texture(ufer,(p+sicht.xz*weg+hang*.7)/256.+.5);
        float y=weg*sicht.y-h.r*8.+1.;
        float decke=smoothstep(.028,.24,h.b)*8.6;
        float hit=smoothstep(.03,.20,h.g)*smoothstep(-1.42,.84,h.a*16.-y);
        hit*=1.-smoothstep(.54,.94,rand);
        haus+=vec2(hit,hit*smoothstep(-1.68,.37,y-h.g*16.))*(1.-haus.x);
        // Far crowns fade, else the last step draws a hard line on the water.
        rand=max(rand,max(hit*.62,smoothstep(-2.6,4.2,decke-y)*(1.-.19*float(i))));
    }
    // From high above the shore no longer stands on its head.
    rand*=(1.-smoothstep(.42,.80,sicht.y))*.85;
    float fresnel=.05+.70*pow(1.-clamp(dot(n,auge),0.,1.),3.8);
    float abend=1.-smoothstep(.07,.50,sonnenlicht.y);
    vec3 horizont=mix(vec3(.42,.58,.64),vec3(1.,.56,.27),abend*.9);
    vec3 oben=mix(vec3(.20,.42,.62),vec3(.60,.40,.40),abend);
    vec3 himmel=mix(horizont,oben,smoothstep(.05,.8,spiegel.y));
    // Clouds drift over the mirror.
    float wolke=smoothstep(.50,.80,texture(feld,(p+spiegel.xz*30.)*.0047-wind*t*.0021).b);
    himmel=mix(himmel,vec3(.86,.83,.78),wolke*.45);
    // The mirror is lit once more like any other surface, so at noon it starts out darker.
    himmel*=mix(vec3(.46,.56,.64),vec3(1.05,1.,.95),abend);
    himmel=mix(vec3(.040,.066,.116),himmel,tageslicht);
    vec3 bild=mix(himmel,vec3(.040,.085,.040)*(.35+.65*tageslicht),rand);
    // A low sun lays the whole sky on the lake, seen from any height.
    c=mix(c,bild,min(1.,fresnel+.14*rand*ruhe+.34*abend*tageslicht*(1.-fresnel)));
    vec3 dach=mix(vec3(.20,.055,.030),vec3(.48,.53,.58),schnee);
    c=mix(c,mix(vec3(.36,.271,.180),dach,haus.y),haus.x*smoothstep(.02,.45,tiefe)*(.16+.55*fresnel));
    // The water laps at the shore: a bright hem that comes and goes.
    float schlag=.075+.050*sin(t*.85+a.b*9.+p.x*.21);
    float saum=1.-smoothstep(.0,.055,abs(tiefe-schlag));
    float schleier=(1.-smoothstep(.0,.42,tiefe))*smoothstep(.52,.70,b.b+.25*(f.b-.5));
    c=mix(c,vec3(.80,.86,.82)*(.30+.70*tageslicht),saum*(.24+.32*b.b)+schleier*.10);
    // Low light would dye the water brown; it keeps its own blue.
    c*=mix(vec3(1.),vec3(.80,1.,1.42),abend*tageslicht*(1.-fresnel)*.8);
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
    vec3 fein=normalize(vec3(-(hang.x+(f.r-.5)*.8)*.42,1.,-(hang.y+(f.g-.5)*.8)*.42));
    float licht=max(0.,dot(reflect(-auge,fein),sonnenlicht));
    float glanz=pow(licht,420.)*2.2+pow(licht,48.)*.10+abend*pow(licht,120.)*.55;
    vec3 reflex=mix(vec3(.40,.50,.72),mix(vec3(1.,.93,.78),vec3(1.,.56,.20),abend),tageslicht)*glanz*offen*(.22+.78*tageslicht)*(1.-rand*.8)*(1.-regen);
    // Vertex lighting preserves local lamps. Correct the sun term for each wave.
    ALBEDO=c;
    EMISSION=reflex+c*strahl*(max(dot(n,sonnenlicht),0.)-sonnenlicht.y);
}
