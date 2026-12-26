// Ice on the lake. How thick it is and how far the thaw has got come from the rules (regeln/src/eis.rs).
uniform sampler2D eisbild : repeat_enable, filter_linear_mipmap_anisotropic;
// Centimetres by which each field lags behind a quiet bay, 1/255 is a quarter.
uniform sampler2D verzug : repeat_disable, filter_linear;
uniform float dicke;
uniform float tau;
// The slide of the children, from and to, and how polished it is.
uniform vec4 bahn;
uniform float glatt;
struct Eis {
    float decke;   // 1 where one looks at ice
    float nah;     // close to its edge
    float cm;
    float rand;    // the bright lip of a floe or of the first skin
    float schnee;
    float wehe;    // drifts: lit towards the sun, shaded behind
    float nass;    // melt water standing on it
    vec4 bild;     // cracks, number of the floe, bubbles, distance to its edge
    vec4 fein;
    vec4 wolke;
    vec2 rau;
};
Eis eisdecke(vec2 p,float tief,vec4 zug,vec3 sonne) {
    Eis e;
    e.wolke=texture(feld,p*.021);
    e.fein=texture(eisbild,mat2(vec2(.83,.56),vec2(-.56,.83))*p*.137+.3);
    e.bild=texture(eisbild,p*.041+(e.wolke.rg-.5)*.05);
    float spaet=texture(verzug,(p+(zug.ra-.5)*2.6)/256.+.5).r*63.75;
    // The edge runs out in needles and tongues, not along a contour.
    float zunge=(e.wolke.a-.5)*2.2+(e.wolke.r-.5)*3.+(e.fein.a-.5)*.35;
    e.cm=dicke-spaet;
    float roh=e.cm+zunge*smoothstep(.5,4.,spaet+dicke*.12);
    float haut=smoothstep(0.,.5,roh);
    e.rand=.6*smoothstep(0.,.12,roh)*(1.-smoothstep(.12,.75,roh));
    // The thaw breaks the edge into floes: the joints open, the weak ones go first, the others stand a little apart.
    float morsch=smoothstep(.22,.6,tau);
    if (morsch>0.) {
        // Along the bank the ice lets go as well.
        float halt=e.cm-morsch*7.*(1.-smoothstep(.12,.75,tief+.3*(e.wolke.g-.5)));
        float treibt=1.-smoothstep(2.,9.,halt);
        float fuge=mix(.0,.62,treibt*treibt)*morsch;
        float scholle=smoothstep(fuge,fuge+.07,e.bild.a+.04*(e.fein.r-.3));
        float bleibt=smoothstep(-.4,.2,halt-8.*e.bild.g*morsch);
        float gebrochen=scholle*bleibt;
        haut=mix(haut,gebrochen,morsch);
        e.rand=mix(e.rand,gebrochen*(1.-smoothstep(fuge+.06,fuge+.26,e.bild.a))*smoothstep(0.,.05,fuge),morsch);
    }
    // Before that it rots: holes open in the middle of the plates, and around them the ice stands full of water.
    float faul=0.;
    if (tau>.2) {
        float wo=.62*zug.r+.18*zug.g+.20*e.wolke.g;
        float ab=mix(.70,.50,smoothstep(.2,.75,tau));
        faul=smoothstep(ab-.09,ab,wo);
        float loch=smoothstep(ab,ab+.035,wo);
        haut*=1.-loch;
        e.rand*=1.-loch;
    }
    e.decke=haut*smoothstep(-.02,.03,tief);
    e.nah=smoothstep(-6.,-.5,roh);
    // Snow lies in drifts along the wind, thick ice carries more of it. On the slide the feet keep it away.
    vec2 w=mat2(vec2(.94,.34),vec2(-.34,.94))*p;
    vec2 wo=w*vec2(.013,.052)+(e.wolke.rg-.5)*.06;
    vec4 wehe=texture(feld,wo);
    vec2 zur=mat2(vec2(.94,.34),vec2(-.34,.94))*sonne.xz*vec2(.013,.052)*.45;
    vec4 davor=texture(feld,wo+zur);
    e.wehe=clamp((.55*(wehe.b-davor.b)+.45*(wehe.r-davor.r))*9.,-1.,1.);
    float liegt=.55*wehe.b+.45*wehe.r+.16*(e.fein.a-.5)*e.wolke.a+.10*(e.wolke.a-.5);
    float viel=smoothstep(4.5,15.,e.cm)*schnee;
    e.schnee=smoothstep(.65-.15*viel,.80-.15*viel,liegt)*smoothstep(.0,.2,viel);
    // Along the bank it has drifted onto the ice, so that nowhere bare ice ends at the edge of the meadow.
    float saum=1.-smoothstep(.05,.42,tief+.40*(e.wolke.g-.5)+.24*(e.fein.a-.5));
    e.schnee=max(e.schnee,saum*smoothstep(.45,.9,schnee)*smoothstep(1.5,5.,e.cm));
    vec2 a=p-bahn.xy;
    vec2 b=bahn.zw-bahn.xy;
    float l=clamp(dot(a,b)/max(dot(b,b),.01),0.,1.);
    float spur=(1.-smoothstep(.22,.52,length(a-b*l)+.22*(e.wolke.a-.5)))*glatt;
    e.schnee*=1.-spur;
    e.bild.r*=1.-.6*spur;
    e.wolke.rg*=1.-.45*spur;
    e.nass=max(faul,smoothstep(.03,.30,tau)*smoothstep(.40,.60,e.wolke.g+.22*(e.fein.a-.5)+.30*tau));
    e.rau=(e.fein.rg-.3)*.05*(1.-e.nass)*(1.-.8*spur);
    return e;
}
// Below: the water as it would look without ice. Spiegel: sky, houses and trees upside down.
vec3 eisfarbe(Eis e,vec2 p,vec3 wasser,vec3 spiegel,float fresnel,float abend) {
    float fest=smoothstep(2.5,11.,e.cm);
    // Thin: one looks through a dark pane into the water. Thick: blue green, with milky clouds in it.
    vec3 klar=mix(wasser*vec3(.62,.72,.78),vec3(.052,.090,.112),fest);
    float milch=smoothstep(.36,.70,e.wolke.r*.55+e.wolke.g*.45+.14*(e.bild.g-.5))*(.10+.72*fest);
    vec3 c=mix(klar,mix(vec3(.165,.222,.258),vec3(.285,.348,.396),e.wolke.a),milch);
    // Plates differ by a shade, as if each had been painted for itself.
    c*=.90+.20*e.bild.g;
    c=mix(c,vec3(.38,.46,.53),e.fein.b*.2*smoothstep(3.,8.,e.cm)*(1.-milch*.7));
    c=mix(c,vec3(.40,.48,.55),e.bild.b*.35*fest*(1.-milch));
    // Cracks: a bright line with a dark one beside it.
    float riss=max(e.bild.r*smoothstep(3.,8.,e.cm),e.fein.r*.26*smoothstep(7.,14.,e.cm));
    float falte=(1.-smoothstep(.02,.16,e.bild.a))*fest*(1.-e.bild.r);
    c*=1.-.24*falte;
    c=mix(c,vec3(.44,.52,.60),riss*.78);
    // The mirror is soft and lies only on what is bare.
    float blank=(1.-.72*milch)*(.62+.38*smoothstep(.0,.4,e.nass));
    c=mix(c,spiegel,blank*min(1.,.10+.90*fresnel+.22*abend*tageslicht));
    // The same snow as on the land around, only ribbed by the wind.
    vec3 pulver=mix(vec3(.40,.47,.61),vec3(.54,.60,.71),smoothstep(.2,.95,e.schnee))*(.92+.20*e.wolke.g);
    pulver*=mix(vec3(1.),vec3(.605,.65,.73),tageslicht)*(1.+.24*e.wehe*tageslicht);
    c=mix(c,pulver,e.schnee*.95);
    // Thaw: the white goes first. What is left is dark and full of water, one looks through it into the depth,
    // and only the thickest plates keep a grey crust.
    float grau=smoothstep(.01,.16,tau);
    float kruste=smoothstep(.52,.74,.6*e.wolke.a+.4*e.bild.g+.25*(e.fein.a-.5))*(1.-smoothstep(.15,.75,tau));
    vec3 dunkel=mix(wasser*.62+vec3(.010,.020,.026),vec3(.150,.200,.222),.34+.36*e.bild.g);
    dunkel=mix(dunkel,vec3(.235,.290,.315),kruste*.7);
    dunkel=mix(dunkel,vec3(.28,.34,.38),riss*.35);
    c=mix(c,dunkel,grau*.90);
    c=mix(c,mix(wasser*.70,spiegel,.18+.6*fresnel),e.nass*grau*.75);
    c=mix(c,vec3(.46,.54,.61),e.rand*(.34+.22*grau));
    return c;
}
