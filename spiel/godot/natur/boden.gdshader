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
    float stellen = smoothstep(.36,.64,fleck.g+.15*rand);
    vec3 gruen = texture(wiese,UV*.148).rgb * mix(vec3(.32,.47,.54),vec3(.91,.99,.96),stellen);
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
    float spur = 1.-smoothstep(.012,.076,abs(weg.r-.75+rand*.13));
    trampel = smoothstep(.145,.555,weg.r+rand*.82)*smoothstep(.01,.19,weg.r);
    float platz = smoothstep(.11,.62,hof.r+rand*.73)*smoothstep(0.,.14,hof.r);
    float fels = max(weg.a,hof.b*step(.23,hof.b));
    float ufer = 1.-smoothstep(.28,.62,hoehe+rand*.47);
    vec3 stein = textureGrad(kies,UV*.207,du*.207,dv*.207).rgb;
    c = mix(gruen,stein,max(ufer,smoothstep(.15,.7,fels+rand*.69)));
    vec3 wegfarbe = sand*(1.13-.49*spur+.12*korn.r);
    wegfarbe = mix(wegfarbe,stein,smoothstep(.54,.91,korn.r+rand)*.43);
    if (weg.g>.01) { wegfarbe = mix(wegfarbe,textureGrad(pflaster,UV*.22,du*.22,dv*.22).rgb,smoothstep(.17,.48,weg.g+rand*.27)); }
    c = mix(c,wegfarbe,max(trampel,platz*(1.-hof.b)));
    c = mix(c,sand*vec3(.45,.32,.23)*(.46+hof.a),platz*hof.g);
    }
    c *= 1.-nass*(.35+.33*korn.r);
    float weiss = schnee*(1.-.6*max(weg.r,hof.r));
    c = mix(c,vec3(.77,.85,.96)*(.84+.27*fleck.g),smoothstep(.1,.82,weiss+rand*.58));
    c *= (.7+.35*fleck.r+.21*korn.g)*(1.-.78*weg.b)*(1.-.23*wolke);
    c *= 1.-.86*hof.a*(1.-hof.g)*(1.-trampel);
    ALBEDO = mond(c);
    ROUGHNESS = 1.;
}
