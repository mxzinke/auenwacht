// Running water in its bed: clear over the stones, white where it falls, open in the middle when the edges freeze.
shader_type spatial;
render_mode cull_disabled,diffuse_lambert,specular_disabled;
global uniform float schnee;
global uniform float regen;
global uniform float tageslicht;
global uniform vec3 sonnenlicht;
uniform sampler2D wellen : repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D feld : repeat_enable, filter_linear_mipmap;
#define SCHIRM
#include "res://natur/vorab.gdshaderinc"
varying vec3 ort;
varying vec2 lauf;
#include "res://natur/luftlicht.gdshaderinc"
void vertex(){ort=VERTEX;lauf=COLOR.rg*2.-1.;}
vec3 dahinter(vec2 uv,mat4 zurueck) {
    vec4 q=zurueck*vec4(uv*2.-1.,textureLod(tiefen,uv,0.).r,1.);
    return q.xyz/q.w;
}
void fragment() {
    vec2 p=ort.xz;
    // Two short descents in turn, so that the waves follow every bend without stretching.
    float gefaelle=COLOR.b;
    vec2 zug=lauf*(.62+1.9*gefaelle);
    float takt=TIME*.62;
    float z1=fract(takt), z2=fract(takt+.5);
    vec2 s1=vec2(.37,.61)*floor(takt), s2=vec2(.71,.23)*floor(takt+.5);
    vec4 a=texture(wellen,p*.40-zug*(z1-.5)*.66+s1);
    vec4 b=texture(wellen,p*.40-zug*(z2-.5)*.66+s2);
    vec4 w=mix(a,b,abs(2.*z1-1.));
    vec4 g=mix(texture(wellen,p*1.13-zug*(z1-.5)*1.6+s2),texture(wellen,p*1.13-zug*(z2-.5)*1.6+s1),abs(2.*z1-1.));
    vec2 hang=(w.rg-.5)*.9+(g.rg-.5)*.7;
    float weit=-VERTEX.z;
    vec3 unten=dahinter(SCREEN_UV,INV_PROJECTION_MATRIX);
    float dick=max(0.,distance(unten,VERTEX));
    vec2 knick=(VIEW_MATRIX*vec4(hang.x,0.,hang.y,0.)).xy*.050*min(dick*2.,1.)/max(weit*.12,.5);
    vec2 uv=SCREEN_UV+vec2(knick.x,-knick.y);
    vec3 schief=dahinter(uv,INV_PROJECTION_MATRIX);
    if (-schief.z>weit) { unten=schief; dick=distance(unten,VERTEX); } else uv=SCREEN_UV;
    vec3 bett=(INV_VIEW_MATRIX*vec4(unten,1.)).xyz;
    float unter=max(0.,ort.y-bett.y);
    vec3 n=normalize(vec3(-hang.x*.42,1.,-hang.y*.42));
    vec3 auge=mat3(INV_VIEW_MATRIX)*VIEW;
    float fresnel=.05+.72*pow(1.-clamp(dot(n,auge),0.,1.),3.2);
    float abend=1.-smoothstep(.07,.50,sonnenlicht.y);
    // The bed, greener the deeper it lies, with the light the waves gather on it.
    vec3 klar=exp(-(dick*1.1+unter*3.2)*vec3(1.30,.44,.62));
    vec3 grund=textureLod(schirm,uv,0.).rgb*vec3(.88,.95,.84);
    // No snow lies under running water.
    grund*=mix(vec3(1.),vec3(.16,.17,.15),schnee);
    float netz=1.-abs(w.g-g.b)*5.;
    grund*=1.+max(netz,0.)*max(netz,0.)*.85*smoothstep(.02,.10,unter)*smoothstep(.05,.35,sonnenlicht.y)*tageslicht*(1.-regen);
    vec3 spiegel=reflect(-auge,n);
    // As on the lake: warm only towards the sun, cool from above.
    float zur=smoothstep(.30,1.02,dot(normalize(spiegel.xz+vec2(1e-4)),normalize(sonnenlicht.xz+vec2(1e-4))));
    vec3 himmel=mix(mix(vec3(.40,.55,.60),mix(vec3(.13,.24,.32),vec3(.70,.47,.20),zur),abend*.9),mix(vec3(.18,.36,.52),vec3(.05,.165,.205),abend),smoothstep(.05,mix(.8,.55,abend),spiegel.y));
    himmel*=mix(vec3(.50,.54,.54),vec3(1.,.96,.92),abend);
    himmel=mix(vec3(.040,.066,.116),himmel,tageslicht);
    grund*=mix(vec3(1.),vec3(.50,.80,.88),abend*tageslicht);
    vec3 c=mix(vec3(.018,.088,.082)*(.7+.6*w.b)*mix(vec3(1.),vec3(.36,.98,.98),abend*tageslicht),himmel,fresnel);
    float durch=(1.-fresnel);
    // White where it falls, and a broken thread of it where it rubs along the stones.
    float saum=1.-smoothstep(.0,.075,unter);
    float schaum=smoothstep(.76-.20*gefaelle,.94-.16*gefaelle,.62*w.b+.45*g.b)*smoothstep(.12,.55,gefaelle);
    schaum=max(schaum,saum*smoothstep(.55,.70,.6*g.b+.45*w.r)*(.35+.65*gefaelle));
    schaum*=.72;
    if (regen>.015) c+=vec3(.10,.12,.12)*regen*smoothstep(.62,.74,g.r)*(.2+.8*tageslicht);
    // Frost grows from both banks; the current keeps a dark channel open.
    float frost=smoothstep(.15,.9,schnee);
    float eis=frost*(1.-smoothstep(.10,.22,unter-.08*frost+(texture(feld,p*.16).g-.5)*.22+.10*gefaelle));
    vec3 weiss=mix(vec3(.13,.21,.26),vec3(.44,.52,.60),smoothstep(.35,.75,texture(feld,p*.31).b+.35*saum));
    c=mix(c*(1.-klar*durch),weiss,eis);
    durch*=1.-eis*.92;
    schaum*=1.-eis;
    vec3 fein=normalize(vec3(-hang.x*.7,1.,-hang.y*.7));
    float glanz=pow(max(0.,dot(reflect(-auge,fein),sonnenlicht)),180.)*1.1*(1.-regen)*(1.-eis);
    vec3 reflex=mix(vec3(.30,.40,.60),mix(vec3(1.,.93,.78),vec3(1.,.56,.20),abend),tageslicht)*glanz*(.15+.85*tageslicht);
    float haut=smoothstep(0.,.045,dick)*COLOR.a;
    ALBEDO=mix(c,vec3(.72,.80,.78),schaum);
    EMISSION=(grund*klar*durch+reflex)*(1.-schaum);
    NORMAL=normalize(mat3(VIEW_MATRIX)*n);
    ALPHA=haut;
    IRRADIANCE=himmelslicht(mat3(INV_VIEW_MATRIX)*NORMAL);
}
