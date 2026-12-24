shader_type spatial;
render_mode specular_disabled;
#include "mond.gdshaderinc"
global uniform float nass;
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
varying float hoehe;
varying float wolke;
void vertex(){
    hoehe = VERTEX.y;
    wolke = smoothstep(.34,.65,textureLod(windbild,UV*.0041-wind*TIME*.0024,2.).g);
}
void fragment(){
    vec4 fleck = texture(windbild,UV*.038);
    vec4 korn = texture(windbild,UV*.147);
    float rand = (korn.r-.5)*.49+(korn.a-.5)*.56+(fleck.a-.5)*.37;
    vec2 p = (UV+(fleck.rg-.5)*.34)/256.+.5;
    vec4 weg = texture(wege,p);
    vec4 hof = texture(grund,UV/256.+0.5);
    float stellen = smoothstep(.29,.73,.45*fleck.g+.55*korn.g+.09*rand);
    vec3 gruen = texture(wiese,UV*.148).rgb * mix(vec3(.56,.68,.62),vec3(.87,.94,.87),stellen);
    float herbst = smoothstep(.46,.79,jahresgang);
    gruen *= mix(vec3(.89,1.,1.),vec3(1.6,.81,1.18),herbst);
    vec2 du=dFdx(UV);
    vec2 dv=dFdy(UV);
    vec3 c=gruen;
    float trampel=0.;
    if (max(max(weg.r,weg.b),max(hof.r,weg.a))>.008 || hoehe<.89) {
        vec3 sand=textureGrad(erde,UV*.176,du*.176,dv*.176).rgb*vec3(.98,1.06,1.24);
        float wald = smoothstep(.15,.64,weg.b+rand*.6);
        gruen = mix(gruen,sand*vec3(.29,.29,.26),wald);
        float spur = 1.-smoothstep(.016,.099,abs(weg.r-.71+rand*.19));
        trampel = smoothstep(.17,.43,weg.r+rand*.86)*smoothstep(.01,.19,weg.r);
        float platz = smoothstep(.19,.57,hof.r+rand*1.16)*smoothstep(0.,.14,hof.r);
        float fels = max(weg.a,hof.b*step(.23,hof.b));
        float ufer = 1.-smoothstep(.28,.62,hoehe+rand*.47);
        vec3 stein = textureGrad(kies,UV*.207,du*.207,dv*.207).rgb;
        c = mix(gruen,stein,max(ufer,smoothstep(.15,.7,fels+rand*.69)));
        vec3 wegfarbe = sand*(1.13-.49*spur+.12*korn.r);
        float narbe=smoothstep(.86,.99,weg.r+.045*rand)*smoothstep(.39,.66,korn.g+rand*.5);
        wegfarbe=mix(wegfarbe,gruen,.47*narbe*(1.-hof.r));
        wegfarbe = mix(wegfarbe,stein,smoothstep(.54,.91,korn.r+rand)*.43);
        if (weg.g>.01) { wegfarbe = mix(wegfarbe,textureGrad(pflaster,UV*.22,du*.22,dv*.22).rgb,smoothstep(.17,.48,weg.g+rand*.27)); }
        c = mix(c,wegfarbe,max(trampel,platz*(1.-hof.b)));
        c = mix(c,sand*vec3(.45,.32,.23)*(.46+hof.a),platz*hof.g);
    }
    c *= 1.-nass*(.35+.33*korn.r);
    float weiss = schnee*(1.-.71*max(trampel,hof.r));
    c = mix(c,vec3(.77,.85,.96)*(.84+.27*fleck.g),smoothstep(.1,.82,weiss+rand*.58));
    c *= (.83+.17*fleck.r+.14*korn.g)*(1.-.78*weg.b)*(1.-.23*wolke);
    c *= 1.-.86*hof.a*(1.-hof.g)*(1.-trampel);
    ALBEDO = mond(c);
    ROUGHNESS = 1.;
}
