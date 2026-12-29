shader_type canvas_item;
// The whole flight is a single pass. The forest has the height of the canopy,
// the light coming back from the pond and the shadow of each tree on the bank.
uniform sampler2D wald : filter_linear_mipmap, repeat_disable;
uniform sampler2D rausch : filter_linear, repeat_enable;
uniform vec2 mass;
uniform float zeit;
uniform float stand;
uniform vec2 ziel;
const vec3 GRUEN = vec3(11., 37., 31.) / 255.;

float strich(vec2 p, float halb, float dick) {
    return length(vec2(max(0.0, abs(p.x) - halb + dick), p.y)) - dick;
}

// The moon in a light breeze. The long streaks break into flecks further from the reflection.
vec3 weiher(vec2 p, float t, float schatten) {
    vec2 d = p - vec2(-5.4, -48.);
    vec2 w = texture(rausch, p*vec2(.021,.088)+vec2(-.031,.057)*t).rg-.5;
    float ring = length(d-vec2(17.,21.))-(8.*t+6.);
    float kraus = sin(ring*2.9)*exp(-abs(ring)*.55)*(1.-smoothstep(.15,2.4,t));
    float wellen = sin(p.y*3.1+w.y*3.+t*2.9)*.35 + w.x*1.65 + kraus;
    vec2 spiegel = d+vec2(w.x,wellen)*vec2(.92,1.35);
    float weite = length(spiegel);
    float stern = smoothstep(.44,.94,wellen) * exp(-abs(d.x+w.y*6.)*.14-abs(d.y)*.038);
    float mond = 1.-smoothstep(8.7,9.25,weite);
    float hof = exp(-weite*.069);
    vec3 blau = vec3(.035,.105,.15)+vec3(.10,.18,.23)*(.68+w.y*.37+wellen*.07);
    blau += vec3(.43,.64,.78)*(hof*.95+stern*1.82+kraus*.077);
    // The same mottled lunar seas and rounded limb as in natur/himmel.gdshader.
    vec2 m = spiegel / 9.;
    float meer = smoothstep(.40,.70,.65*texture(rausch,m*.105+vec2(.37,.21)).g+.35*texture(rausch,m*.31).b);
    float rund = sqrt(max(1.-dot(m,m),0.));
    float wolke = texture(rausch,d*.009+vec2(-.042*t,.24)).g;
    float freiheit = mix(.96,.75,smoothstep(.35,.76,wolke)) + .15*smoothstep(1.7,2.62,t);
    blau = mix(blau,vec3(.94,.99,1.)*(.92+.19*rund-.18*meer)*freiheit + wellen*.085,mond);
    // Ripples carry a bright front out from the moon, then along the brook.
    bool bach = p.y>33.;
    float lauf = bach ? (t-2.82)*173.-abs(p.x) : (t-2.29)*86.-weite;
    float frei = smoothstep(-13.,11.,lauf+w.x*7.+wellen*2.);
    float schimmer = exp(-abs(lauf+w.y*8.)*.095);
    float spiegellicht = sin(p.y*1.52+w.y*4.+t*3.2+p.x*.15)*.29 + w.x*1.35+wellen*.32;
    float glitzer = smoothstep(.34,.80,spiegellicht);
    vec3 silber = vec3(.34,.57,.68)+vec3(.67,.75,.77)*(.20*spiegellicht+.51*glitzer+.31*schimmer);
    silber += vec3(.17,.18,.18)*smoothstep(2.85,3.54,t);
    vec3 farbe = mix(blau,max(blau,silber),frei);
    farbe += vec3(.53,.73,.92)*schimmer*(.23+glitzer);
    // The trees reach back into the water. Displace their reflection with the waves.
    float innen = bach ? 8.-abs(p.y-56.) : 52.-length(p+vec2(0.,40.));
    vec2 von = bach ? vec2(0.,sign(p.y-56.)) : (p+vec2(0.,40.))/max(1.,52.-innen);
    vec2 ast = p+von*(2.*innen+4.) + vec2(w.x,wellen)*4.;
    float e = texture(wald,.5+.5*asinh(ast/vec2(80.,66.))/vec2(3.33,2.78)).r;
    float decke = smoothstep(.31,.91,e)*(1.-smoothstep(0.,bach ? 6. : 17.,innen+w.y*4.));
    float dunkel = min(schatten,1.-.94*decke);
    if (bach) dunkel *= 1.-smoothstep(63.,85.,abs(p.x));
    return farbe*mix(.10,1.,dunkel);
}

vec2 waldort(vec2 q) {
    return .5+.5*asinh(q/vec2(80.,66.))/vec2(3.33,2.78);
}

vec3 lichtung(vec2 p, float t) {
    float steigt = smoothstep(.33,3.98,t);
    float licht = smoothstep(2.54,3.38,t);
    float eben = smoothstep(3.21,4.03,t);
    float z = exp(mix(log(7.2),0.,steigt));
    vec2 q = p/z + vec2(-2.2,-37.)*(1.-steigt);
    // The nearest leaves swing further than the floor. The moon itself stays on the water.
    float h = max(0.,texture(wald,waldort(q)).r-.35);
    vec2 luft = texture(rausch, q*.006+vec2(.021,.004)*t).rg-.5;
    vec2 wind = (luft+vec2(sin(t*1.8+q.y*.071),cos(t*1.4+q.x*.077))*.32)*h*1.17;
    vec2 ort = q + wind + (q-vec2(0.,-37.))*h*.026*(1.-steigt);
    vec3 w = texture(wald,waldort(ort)).rgb;
    float tiefe = smoothstep(.34,.95,w.r);
    float wasser = 1.-smoothstep(.03,.24,w.r);
    float nebel = texture(rausch,q*.0026+vec2(-.019,.005)*t).g;
    float dunst = smoothstep(.40,.93,nebel+luft.x*.17)*(1.-tiefe*.85);
    float strahl = exp(-length((q-vec2(-2.,-39.))*vec2(.011,.013)));
    vec3 laub = mix(vec3(.095,.29,.35),vec3(.21,.42,.27),w.b);
    float hell = w.g*w.g*1.39 + .55*w.g;
    vec3 wipfel = vec3(.008,.035,.047)+laub*hell*(.73+.64*strahl);
    wipfel += vec3(.46,.69,.86)*pow(max(0.,w.g-.35),1.6)*(.67+strahl*.83+licht*.49);
    // A passing cloud leaves some clearings in shade.
    wipfel *= .71+.44*smoothstep(.22,.74,nebel+.11*luft.y);
    vec3 wasserfarbe = weiher(q,t,w.b);
    vec3 bild = mix(wipfel,wasserfarbe,wasser);
    bild += vec3(.09,.145,.191)*dunst*(.31+.32*strahl);
    float ufer = min(abs(length(q+vec2(0.,40.))-52.),abs(strich(q-vec2(0.,56.),80.,8.)));
    bild += vec3(.14,.28,.36)*exp(-ufer*.063)*licht*(1.-wasser)*(.21+hell);
    bild *= .79+.21*strahl+.18*licht;
    bild = mix(bild,GRUEN,smoothstep(2.6,3.98,t)*smoothstep(.2,1.8,length(q/vec2(512.,307.2))));
    // The two banks gradually lose their last twigs and become the studio mark.
    float marke = min(length(p+vec2(0.,40.))-52.,strich(p-vec2(0.,56.),80.,8.));
    float saum = max(.5*fwidth(p.y),.45);
    vec3 zeichen = mix(GRUEN,vec3(1.),1.-smoothstep(-saum,saum,marke));
    return mix(mix(GRUEN,bild,smoothstep(0.,.61,t)), zeichen, eben);
}

void fragment() {
    vec2 p = (UV - .5) * 900. * vec2(mass.x / max(1.,mass.y), 1.);
    float t = zeit;
    if (t < 4.05) {
        COLOR = vec4(lichtung(p,max(t,0.)), COLOR.a);
    } else {
        float flug = smoothstep(5.22,6.67,t);
        float gold = smoothstep(5.12,5.63,t);
        vec2 ort = mix(vec2(0.,-40.),ziel,flug);
        ort.x += sin(flug * 3.14159) * 55.;
        float radius = mix(52.,3.8,flug);
        float r = length(p-ort);
        float weich = max(.5*fwidth(p.y),.45);
        float auf = smoothstep(5.38,6.84,t);
        float ende = length(vec2(mass.x / max(1.,mass.y), 1.) * 450.) + length(ziel) + 360.;
        float gruen = smoothstep(-320.,270.,r+280.-auf*ende);
        float saum = smoothstep(186.,445.,p.y)*.94;
        saum *= 1.-.86*exp(-length((p-ziel)*vec2(.014,.011)));
        float a = mix(saum,1.,gruen);
        vec3 c = mix(vec3(.012,.021,.055),GRUEN,gruen)*a;
        float zug = smoothstep(5.19,6.08,t);
        vec2 q = p-vec2(0.,56.+300.*zug);
        float halb = 80.+254.*zug;
        float spur = strich(q,halb,8.-6.95*zug);
        float deckt = 1.-smoothstep(-weich,weich,spur);
        float spitze = halb*(2.*stand-1.);
        float an = mix(1.,1.-smoothstep(spitze-weich,spitze+weich,q.x),zug);
        vec3 messing = mix(vec3(.47,.35,.19),vec3(1.,.78,.37),an);
        deckt *= mix(1.,.65+an*.35,zug);
        c = mix(c,mix(vec3(1.),messing,zug),deckt);
        a = mix(a,1.,deckt);
        if (zug > 0.) {
            vec2 e = abs(q-vec2(spitze,0.));
            float licht = exp(-length(e*vec2(.065,.20)));
            float schliff = min(e.x+e.y,abs(abs(q.x)-halb-17.)+abs(q.y)+1.);
            float stern = (1.-smoothstep(4.5-weich,4.5+weich,schliff))*zug;
            c = mix(c,vec3(1.,.85,.5),stern)+vec3(.55,.28,.065)*licht*zug;
            a = max(a,max(stern,licht*zug));
        }
        float da = 1.-smoothstep(6.67,6.85,t);
        float glanz = gold*da*exp(-max(0.,r-radius)/(radius+14.));
        c += vec3(.75,.32,.06)*glanz;
        a = max(a,glanz);
        float kreis = (1.-smoothstep(-weich,weich,r-radius))*da;
        c = mix(c,mix(vec3(1.),vec3(1.,.87,.46),gold),kreis);
        a = mix(a,1.,kreis);
        COLOR = vec4(c/max(a,.001),a*COLOR.a);
    }
}
