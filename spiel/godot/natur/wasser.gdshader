shader_type spatial;
render_mode vertex_lighting,diffuse_lambert,specular_disabled,shadows_disabled;
global uniform float schnee;
global uniform float regen;
global uniform float tageslicht;
global uniform vec3 sonnenlicht;
global uniform vec2 wind;
uniform sampler2D windbild : repeat_enable, filter_linear_mipmap;
uniform sampler2D kies : source_color, repeat_enable, filter_linear_mipmap;
uniform sampler2D ufer : repeat_disable, filter_linear;
uniform vec3 strahl;
varying vec3 ort;
void vertex(){ort=VERTEX;}
void fragment() {
    vec2 p=ort.xz;
    float t=TIME;
    vec4 a=texture(windbild,p*.042-wind*t*.016);
    vec4 b=texture(windbild,p*vec2(.079,.24)+t*vec2(.009,-.027));
    vec2 wellen=texture(windbild,p*vec2(.17,.52)+t*vec2(-.013,.044)).rg-.5;
    vec2 kamm=texture(windbild,p*vec2(1.24,.375)+t*vec2(-.081,.029)).ga;
    float kraus=kamm.x+.33*kamm.y-.665;
    float band=-UV.x+.13*(b.r-.5);
    float kalt=band+.26*(b.g-.5)+.52*(a.r-.5)+wellen.x*.11;
    float eis=schnee*(1.-smoothstep(.63,.78,kalt));
    vec2 falte=vec2(a.r-b.g,a.g+b.r-1.)*.74+wellen*.80;
    float ring=0.;
    if (regen>.015) {
        vec2 g=p*2.;
        float k=texture(windbild,floor(g)*.077).a;
        float r=fract(t*2.35+k*43.);
        ring=(1.-smoothstep(0.,.068,abs(length(fract(g)-.5)-r*.48)))*(1.-r)*regen;
    }
    vec3 n=normalize(vec3(falte.x*.136+kraus*.34,1.,falte.y*.172+ring*.21));
    vec3 auge=mat3(INV_VIEW_MATRIX)*VIEW;
    vec3 spiegel=reflect(-auge,n);
    float licht=max(0.,dot(spiegel,sonnenlicht));
    float glanz=licht<.96 ? 0. : pow(licht,188.)*.24+pow(licht,1070.)*1.35;
    vec3 c=mix(vec3(.079,.193,.162),vec3(.008,.047,.067),smoothstep(.06,2.92,band));
    vec3 grund=texture(kies,(p+falte*.16)*.207).rgb;
    c=mix(grund*vec3(.53,.71,.67),c,smoothstep(.04,1.02,band));
    float rand=0.;
    vec2 haus=vec2(0.);
    vec3 sicht=reflect(-auge,mix(vec3(0.,1.,0.),n,.21));
    // Sample the height and crown maps along the reflected ray.
    for (int i=0;i<5;i++){
        float weg=1.1+float(i*i)*.96;
        vec4 h=texture(ufer,(p+sicht.xz*weg+falte*.36)/256.+.5);
        float y=weg*sicht.y-h.r*8.+1.;
        float decke=smoothstep(.028,.24,h.b)*8.6;
        float hit=smoothstep(.03,.20,h.g)*smoothstep(-1.42,.84,h.a*16.-y);
        hit*=1.-smoothstep(.54,.94,rand);
        haus+=vec2(hit,hit*smoothstep(-1.68,.37,y-h.g*16.))*(1.-haus.x);
        rand=max(rand,max(hit*.62,smoothstep(-1.26,2.07,decke-y)));
    }
    rand*=.84+.16*b.g;
    float fresnel=pow(1.-clamp(dot(n,auge),0.,1.),3.);
    vec3 himmel=mix(vec3(.085,.15,.23),vec3(.251,.511,.68),tageslicht);
    vec3 bild=mix(himmel,vec3(.030,.074,.054),rand);
    c=mix(c,bild,.065+.61*fresnel+.30*rand);
    vec3 dach=mix(vec3(.092,.025,.019),vec3(.48,.53,.58),schnee);
    vec3 wand=vec3(.36,.271,.199);
    float saumhaus=smoothstep(.02,.45,band)*(.63+.65*b.g);
    c=mix(c,mix(wand,dach,haus.y),haus.x*saumhaus*(.21+.55*fresnel));
    c*=.81+.18*a.g+.15*b.r+.14*falte.y;
    float saum=1.-smoothstep(.005,.072,abs(band-.065+.038*a.r));
    c+=vec3(.52,.79,.78)*(saum*(.08+.22*b.g)+ring*.29);
    if(schnee>0.) {
        vec3 frost=mix(vec3(.145,.36,.48),vec3(.58,.78,.85),1.-smoothstep(.1,.77,kalt));
        frost+=.17*smoothstep(.46,.79,kalt)+.18*smoothstep(.55,.75,b.a);
        c=mix(c,frost*(.72+.24*b.a+.31*a.r),eis);
        n=mix(n,vec3(0.,1.,0.),eis);
    }
    vec3 reflex=mix(vec3(.30,.46,.66),vec3(1.,.92,.74),tageslicht)*glanz*(1.-eis)*(.25+.75*tageslicht)*(1.-rand)*(1.-regen);
    // A long reflected path breaks up on the wind-facing wavelets.
    float streif=(1.-smoothstep(.17,.61,sonnenlicht.y))*tageslicht*(1.-regen)*(1.-eis);
    float bahn=1.-smoothstep(.016,.265,abs(auge.x*sonnenlicht.z-auge.z*sonnenlicht.x+falte.y*.12));
    bahn*=smoothstep(.52,.75,-dot(auge.xz,sonnenlicht.xz))*smoothstep(.08,.69,band)*(1.-.55*rand);
    float bruch=texture(windbild,p*vec2(1.19,1.88)-t*.052).g;
    float spitz=smoothstep(.14,.28,kraus+.16*falte.x+.28*(bruch-.56));
    vec3 gold=vec3(1.,.456,.086)*streif;
    reflex+=gold*bahn*(.045+spitz*spitz*1.74+.31*spitz)*(1.08+.43*a.r);
    c*=.93+.26*kamm.x+.44*kraus;
    // Vertex lighting preserves local lamps. Correct the sun term for each wave.
    ALBEDO=c;
    EMISSION=reflex+c*strahl*(max(dot(n,sonnenlicht),0.)-sonnenlicht.y);
}
