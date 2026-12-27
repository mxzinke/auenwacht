shader_type spatial;
render_mode cull_disabled;
#include "res://natur/fuge.gdshaderinc"
instance uniform float fortschritt = 1.0;
instance uniform float licht : instance_index(2) = 0.0;
// Of the lanterns, where they have a light of their own. Else they go with the windows.
instance uniform float laterne : instance_index(8) = -1.0;
varying flat float los;
// In a lantern: a number of its own, and how far off its middle this point lies.
varying flat float takt;
varying vec3 innen;

#include "res://natur/luftlicht.gdshaderinc"
void vertex() {
    if (UV2.x > fortschritt + 0.0005) VERTEX = vec3(0.);
    innen = vec3(0.);
    if (UV2.y < 0.) {
        innen = vec3(UV.x,-2.-UV2.y,UV.y);
        takt = fract(dot(MODEL_MATRIX[3].xz+VERTEX.xz-innen.xz,vec2(.731,1.413)));
        innen = mat3(MODEL_MATRIX)*innen;
    }
    else takt = 0.;
    los = UV2.y < 0. ? -1. : fract(UV2.y + dot(MODEL_MATRIX[3].xz, vec2(.231,.413)));
}

void fragment() {
    AO=FUGE;
    vec2 gitter = vec2(UV.x*4.+UV.y*2.8,UV.x*4.-UV.y*2.8);
    // Every little pane sits a bit askew in its lead and shows another piece of the sky.
    vec2 zelle = floor(gitter+.5);
    vec2 schief = fract(sin(vec2(dot(zelle,vec2(12.99,78.23)),dot(zelle,vec2(39.35,11.13)))+los*61.)*43758.5)-.5;
    vec3 quer = normalize(cross(NORMAL,vec3(.01,1.,.02)));
    if (los >= 0.) NORMAL = normalize(NORMAL+(quer*schief.x+cross(quer,NORMAL)*schief.y)*.34);
    vec3 r = mat3(INV_VIEW_MATRIX) * reflect(-VIEW,NORMAL);
    float himmel = smoothstep(-.35,.6,r.y);
    float streif = pow(1.-clamp(dot(NORMAL,VIEW),0.,1.),2.);
    ALBEDO = mix(vec3(.030,.050,.066),vec3(.40,.56,.66),himmel*(.30+.70*streif));
    // Church glass is told by its pale colour: every pane another one, all of them mixed from afar.
    float bunt = step(0.,los)*step(.4,COLOR.b);
    // The candles of a house are lit and blown out one by one, see fensterlicht() in formen.rs. Those of a church only grow dim.
    float an = los < 0. ? (laterne < 0. ? licht : laterne) : mix(clamp((licht-.92*fract(los*11.3))/.08,0.,1.),licht,bunt);
    ALBEDO *= 1.-.84*an;
    METALLIC = .62*(1.-an);
    float zufall = fract(sin(dot(zelle,vec2(27.17,61.7))+los*19.)*9173.7);
    vec3 ton = zufall<.34 ? vec3(.80,.075,.045) : zufall<.76 ? vec3(.98,.50,.08) : zufall<.93 ? vec3(.07,.20,.78) : vec3(.10,.46,.16);
    ton = mix(ton*(.75+.5*fract(zufall*13.)),vec3(.62,.33,.15),smoothstep(.35,1.1,max(fwidth(gitter.x),fwidth(gitter.y))));
    ALBEDO = mix(ALBEDO,ALBEDO*.55+ton*.20*(1.-.7*an),bunt);
    ROUGHNESS = .16;
    SPECULAR = .6;
    float t = TIME + (los<0. ? takt : los)*72.;
    float flackern = 1.+.045*sin(t*9.3)+.038*sin(t*17.1)+.055*sin(t*4.86);
    if (los < 0.) {
        // Behind thin horn a candle, the same one through every side: where the eye passes nearest to the middle.
        vec3 hin = mat3(INV_VIEW_MATRIX)*(-VIEW);
        float flach = max(length(hin.xz),.05);
        vec3 q = innen-hin*clamp(dot(innen.xz,hin.xz)/(flach*flach),-.3,.3);
        q.x = dot(q.xz,vec2(-hin.z,hin.x))/flach;
        float docht = .010*sin(t*5.1)*sin(t*1.7);
        float h = (q.y+.048)/(.105*flackern);
        float quer = abs(q.x-docht*h*h);
        float breit = .046*sqrt(max(h,0.))*max(1.-h,0.)+.0002;
        float flamme = smoothstep(breit,breit*.3,quer);
        float wachs = smoothstep(.026,.022,abs(q.x))*smoothstep(-.050,-.056,q.y);
        float weit = dot(vec2(q.x,q.y-.01)*vec2(1.15,.85),vec2(q.x,q.y-.01)*vec2(1.15,.85));
        ALBEDO = mix(vec3(.300,.205,.095),vec3(.62,.54,.40),wachs*.75)*(.55+.45*smoothstep(-.17,.10,innen.y))*(1.-.6*an);
        METALLIC = 0.;
        ROUGHNESS = .30;
        EMISSION = (vec3(6.2,1.75,.14)*(.30+1.05*exp(-weit*95.))*(1.-.45*wachs)+vec3(9.,7.2,3.4)*flamme)*an*flackern;
    } else {
        vec2 pixel = max(fwidth(gitter),vec2(.0001));
        vec2 steg = abs(fract(gitter+.5)-.5);
        vec2 linie = (1.-smoothstep(vec2(.013),.018+pixel,steg))*(1.-smoothstep(vec2(.045),vec2(.26),pixel));
        float blei = max(linie.x,linie.y);
        ALBEDO = mix(ALBEDO,vec3(.014,.012,.019),blei);
        ROUGHNESS += .48*blei;
        METALLIC *= 1.-blei;
        // Lit curtains, a candle and an occasional passing silhouette.
        vec2 p = UV - vec2(.54*(los-.5),-.29+.27*fract(7.31*los));
        float kern = exp(-dot(p*p,vec2(10.,7.)*(.76+fract(los*5.7))));
        float kerze = exp(-dot(p*p,vec2(640.,128.)));
        float x = 2.*(fract(t/(16.+19.*los))-.5)*8.-UV.x;
        float kopf = dot(vec2(x,UV.y-.13)*vec2(6.7,5.),vec2(x,UV.y-.13)*vec2(6.7,5.));
        float schatten = 1.-.73*(1.-smoothstep(.35,2.5,min(kopf,abs(x)*4.+max(0.,UV.y)*15.)));
        float saum = smoothstep(.16,.71,length(UV*vec2(1.26,.88)));
        vec3 feuer = mix(vec3(1.32,.113,.004),vec3(4.44,.68+.66*fract(los*4.4),.026),kern);
        feuer += vec3(10.,4.7,.64)*kerze;
        EMISSION = feuer*flackern*an*(1.-.72*saum)*(.21+1.23*fract(los*3.4))*(1.-.95*blei)*schatten;
        // A hundred candles stand behind it, brighter below, and nobody walks past.
        float hell = (1.25-.35*clamp(UV.y,-1.4,1.4))*(.65+.7*fract(zufall*7.3));
        EMISSION = mix(EMISSION,(ton*ton*.80+ton*.16+vec3(.055,.020,.003))*hell*an*(.985+.25*(flackern-1.))*(1.-.96*blei),bunt);
    }
    HIMMELSLICHT
    SPIEGELLICHT
}
