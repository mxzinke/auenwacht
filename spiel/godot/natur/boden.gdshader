shader_type spatial;
render_mode vertex_lighting,specular_disabled,diffuse_lambert;
#include "mond.gdshaderinc"
global uniform float nass;
global uniform float regen;
global uniform vec3 sonnenlicht;
global uniform float schnee;
global uniform float jahresgang;
global uniform vec2 wind;
uniform sampler2D wege : repeat_disable, filter_linear;
uniform sampler2D grund : repeat_disable, filter_linear;
uniform sampler2D wiese : source_color, filter_linear_mipmap,repeat_enable;
uniform sampler2D erde : source_color, filter_linear_mipmap,repeat_enable;
uniform sampler2D kies : source_color, filter_linear_mipmap,repeat_enable;
uniform sampler2D pflaster : source_color, filter_linear_mipmap,repeat_enable;
uniform sampler2D windbild : repeat_enable,filter_linear_mipmap;
uniform sampler2D streu : repeat_enable,filter_linear_mipmap;
uniform sampler2D lichtkarte : repeat_disable, filter_linear;
uniform sampler2D erze : repeat_disable, filter_linear;
uniform int tal;
varying vec2 ader;
varying float hoehe;
varying float wolke;
varying vec3 saison;
varying vec3 pfad;
void vertex(){
    float frueh=1.-smoothstep(.04,.20,jahresgang);
    float herbst=smoothstep(.46,.79,jahresgang);
    saison=mix(vec3(1.),vec3(.86,1.08,1.15),frueh)*mix(vec3(.79,.94,.98),vec3(1.29,.87,1.08),herbst);
    hoehe = VERTEX.y;
    pfad=vec3(0.);
    if (schnee>0.) {
        // The chord along the path stays darker than the one across it.
        vec2 ort=UV/256.+.5;
        vec2 x=vec2(1.38/256.,0.);
        float l=textureLod(wege,ort-x,0.).r;
        float r=textureLod(wege,ort+x,0.).r;
        float u=textureLod(wege,ort-x.yx,0.).r;
        float v=textureLod(wege,ort+x.yx,0.).r;
        pfad=vec3(l-r,u-v,l+r-u-v);
    }
    ader = textureLod(erze,UV/256.+.5,0.).ga;
    wolke = smoothstep(.34,.65,textureLod(windbild,UV*.0062-wind*TIME*.0041,2.).g);
}
void fragment(){
    vec4 fleck = texture(windbild,UV*.038);
    vec4 korn = texture(windbild,UV*.147);
    float rand = (korn.r-.5)*.49+(korn.a-.5)*.56+(fleck.a-.5)*.37;
    vec2 p = (UV+(fleck.rg-.5)*.34)/256.+.5;
    vec4 weg = texture(wege,p);
    vec4 hof = texture(grund,UV/256.+0.5);
    vec2 du=dFdx(UV);
    vec2 dv=dFdy(UV);
    vec3 c;
    vec2 spurweite=vec2(0.);
    if (schnee>0.) {
        // Suppress tracks where a crossing flattens or folds the mapping.
        vec2 dx=dFdx(pfad.xy);
        vec2 dz=dFdy(pfad.xy);
        spurweite=abs(vec2(dx.x*dv.y-dz.x*du.y,dz.y*du.x-dx.y*dv.x))/max(.000001,abs(du.x*dv.y-dv.x*du.y));
    }
    float trampel=0.;
    // Solid snow hides the underlying materials, except on roads and yards.
    if (schnee>=.999 && max(weg.r,hof.r)<.008 && rand>-.20) {
        c=vec3(.76,.84,.93)*(.84+.23*fleck.g);
    } else {
        float stellen = smoothstep(.29,.73,.45*fleck.g+.55*korn.g+.09*rand);
        vec3 gruen = textureGrad(wiese,UV*.148,du*.148,dv*.148).rgb * mix(vec3(.56,.68,.62),vec3(.87,.94,.87),stellen);
        if(tal==1) gruen*=mix(vec3(1.,.98,.91),vec3(1.34,1.08,.82),stellen);
        if(tal==2) gruen*=vec3(.78,.89,1.05);
        gruen*=saison;
        c=gruen;
        if (max(weg.r,hof.r)>.008 || weg.b>.295 || weg.a>.001 || hoehe<.89) {
            vec3 sand=textureGrad(erde,UV*.176,du*.176,dv*.176).rgb*vec3(.91,.97,1.14);
            float wald = smoothstep(.32,.68,weg.b+rand*.36)*smoothstep(.295,.42,weg.b);
            gruen = mix(gruen,sand*vec3(.50,.47,.42),wald);
            float fels = max(weg.a,hof.b*step(.23,hof.b));
            float ufer = 1.-smoothstep(.28,.62,hoehe+rand*.47);
            vec3 stein = textureGrad(kies,UV*.207,du*.207,dv*.207).rgb;
            c = mix(gruen,stein,max(ufer,smoothstep(.15,.7,fels+rand*.69)));
            if (max(weg.r,hof.r)>.008) {
                float spur = 1.-smoothstep(.016,.099,abs(weg.r-.71+rand*.19));
                trampel = smoothstep(.17,.43,weg.r+rand*.86)*smoothstep(.01,.19,weg.r);
                float platz = smoothstep(.19,.57,hof.r+rand*1.16)*smoothstep(0.,.14,hof.r);
                vec3 wegfarbe = sand*(1.13-.49*spur+.12*korn.r);
                float narbe=smoothstep(.86,.99,weg.r+.045*rand)*smoothstep(.39,.66,korn.g+rand*.5);
                wegfarbe=mix(wegfarbe,gruen,.47*narbe*(1.-hof.r));
                wegfarbe = mix(wegfarbe,stein,smoothstep(.54,.91,korn.r+rand)*.43);
                if (weg.g>.01) { wegfarbe = mix(wegfarbe,textureGrad(pflaster,UV*.22,du*.22,dv*.22).rgb,smoothstep(.17,.48,weg.g+rand*.27)); }
                c = mix(c,wegfarbe,max(trampel,platz*(1.-hof.b)));
                c = mix(c,sand*vec3(.45,.32,.23)*(.46+hof.a),platz*hof.g);
            }
        }
        if(tal==2 && COLOR.r>.01) {
            float bett=COLOR.r*(1.-max(hof.r,trampel));
            float nassrand=smoothstep(.14,.66,bett+rand*.35);
            c=mix(c,textureGrad(kies,UV*.47,du*.47,dv*.47).rgb*vec3(.42,.51,.55),nassrand);
            float bach=smoothstep(.66,.84,bett+rand*.64);
            vec2 hang=(mat3(INV_VIEW_MATRIX)*NORMAL).xz;
            // Blend two short descents so the flow follows bends without stretching.
            float zeit=fract(TIME*.54);
            float a=textureGrad(windbild,UV*.63-hang*zeit,du*.63,dv*.63).g;
            float b=textureGrad(windbild,UV*.63-hang*fract(zeit+.5),du*.63,dv*.63).g;
            float glanz=mix(a,b,abs(2.*zeit-1.));
            c=mix(c,vec3(.035,.128,.145)*(.63+glanz)+.33*smoothstep(.633,.81,glanz+rand*.38),bach*.83);
        }
        float gehalt = max(ader.x,ader.y);
        if(gehalt>.01){
            vec3 erz=mix(vec3(.020,.021,.028),vec3(.39,.105,.034),step(ader.y,ader.x));
            float staub=smoothstep(.15,.66,gehalt+rand*.9)*smoothstep(.0,.32,gehalt);
            c=mix(c,erz*(.33+1.28*korn.r+.31*fleck.g),staub*.88*(1.-max(hof.r,trampel)));
        }
        c *= 1.-nass*(.25+.26*korn.r)*(.59+.41*tageslicht);
        if (jahresgang>.48 || weg.b>.30) {
            vec4 streuung=textureGrad(streu,UV*.154,du*.154,dv*.154);
            float herbstlaub=smoothstep(.495,.63,jahresgang);
            float laub=herbstlaub*smoothstep(.075,.48,weg.b+.11*rand+.03*fleck.g);
            float ton=streuung.b;
            vec3 blatt=ton<.33 ? vec3(.51,.058,.015) : ton<.53 ? vec3(.97,.52,.039) :
                ton<.72 ? vec3(.32,.107,.041) : vec3(.87,.211,.024);
            float streuung_wald=smoothstep(.31,.52,weg.b)*(1.-hof.r)*(1.-trampel);
            c=mix(c,vec3(.28,.136,.045)*(.6+.62*korn.r),streuung_wald*smoothstep(.21,.57,streuung.g)*.79);
            c=mix(c,blatt,laub*smoothstep(.27,.78,streuung.g)*(1.-hof.r));
            float gang=max(trampel,.58*hof.r);
            float rutte=smoothstep(.01,.065,abs(weg.r-.70+rand*.12));
            float sohle=0.;
            if (schnee>0. && weg.r>.32) {
                // Centre two lanes across the track. Follow the dominant axis along it.
                vec2 achse=pfad.z>0. ? vec2(1.,0.) : vec2(0.,1.);
                float quer=dot(pfad.xy,achse.yx);
                vec2 tritt=vec2(dot(UV,achse),quer*1.12+(fleck.r-.5)*.24);
                sohle=textureGrad(streu,tritt*.125+vec2(0.,.5),du*.125,dv*.125).a;
                float breite=dot(spurweite,achse.yx);
                sohle*=smoothstep(.38,.94,weg.r)*smoothstep(.10,.52,abs(pfad.z))*smoothstep(.41,.78,breite);
            }
            float weiss=schnee*(1.-gang*(.66-.18*rutte+.22*weg.g+.53*sohle));
            float weich=smoothstep(.18,.85,weiss+rand*.47);
            vec3 flocke=mix(vec3(.45,.58,.75),vec3(.76,.84,.93),weich);
            c=mix(c,flocke*(.84+.23*fleck.g),weich);
            c*=1.-schnee*(.54*sohle+.15*gang*(1.-rutte));
        }
    }
    c *= (.83+.17*fleck.r+.14*korn.g)*(1.-.53*weg.b)*(1.-.265*wolke);
    c *= 1.-.95*hof.a*(1.-hof.g)*(1.-.62*trampel);
    ALBEDO = mond(c);
    if (tageslicht < 1.) EMISSION = vec3(1.,.276,.043)*texture(lichtkarte,UV/256.+.5).r*(c+.038)*1.62*(1.-smoothstep(.97,1.,tageslicht));
    // Shallow hollows and paired wheel ruts retain the sky after a shower.
    if (nass>.08 && weg.r>.27 && hof.g<.2) {
        float rinne=1.-smoothstep(.028,.12,abs(weg.r-.70+rand*.13));
        float tiefe=.64*korn.g+.36*fleck.a+.14*rinne+.13*rand;
        float wasser=smoothstep(.728,.802,tiefe+.105*nass)*smoothstep(.27,.58,weg.r)*smoothstep(.08,.49,nass);
        vec3 auge=mat3(INV_VIEW_MATRIX)*VIEW;
        vec2 ring=textureGrad(windbild,UV*.63+TIME*.14,du*.63,dv*.63).rg-.5;
        vec3 n=normalize(vec3(.047*rand+ring.x*regen*.21,1.,.045*korn.a+ring.y*regen*.21));
        vec3 spiegel=reflect(-auge,n);
        float glanz=smoothstep(.95,.999,dot(spiegel,sonnenlicht));
        vec3 himmel=mix(vec3(.019,.063,.136),vec3(.20,.41,.62),tageslicht);
        vec3 reflex=himmel*(.41+.62*(1.-auge.y)) + vec3(1.,.74,.35)*glanz*glanz;
        vec2 versatz=spiegel.xz/256.;
        float haus=textureLod(grund,p+versatz*3.1,0.).r;
        vec4 ufer=textureLod(wege,p+versatz*6.4,0.);
        float randlicht=max(haus,smoothstep(.04,.40,ufer.b));
        reflex*=mix(.72+.42*fleck.g,.21,randlicht);
        ALBEDO*=1.-wasser*.73;
        EMISSION+=wasser*reflex*(.75-.52*weg.b);
    }
    ROUGHNESS = 1.;
}
