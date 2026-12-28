shader_type spatial;
render_mode world_vertex_coords,cull_disabled,vertex_lighting,ambient_light_disabled,specular_disabled,alpha_to_coverage;
#include "rand.gdshaderinc"
#include "mond.gdshaderinc"
#include "res://natur/wind.gdshaderinc"
#include "res://natur/stand.gdshaderinc"
// The bees of a garden. Each instance stands at its flower, every bee flies there from the hive, tries what is open, and flies home.
// The hole in the straw, seen from the hive, and how many of them are out.
instance uniform vec3 loch=vec3(0.,.5,0.);
instance uniform float wach=0.;
varying vec2 karte;

#include "res://natur/sonne.gdshaderinc"
vec3 wuerfel(float a){
    return fract(sin(a*vec3(12.99,78.23,37.72))*4375.85)*2.-1.;
}
// Where it is after this share of its round.
vec3 bahn(float t,float los,vec3 heim,vec3 blume){
    // The way out and home is one flat bow. Among the flowers it hangs still over one, then darts to the next.
    float weg=smoothstep(.02,.16,t)-smoothstep(.74,.90,t);
    float s=clamp((t-.16)/.58,0.,.999)*5.;
    vec3 sucht=mix(wuerfel(los+floor(s)),wuerfel(los+floor(s)+1.),smoothstep(.70,1.,fract(s)))*vec3(.42,.07,.42);
    return mix(heim,blume+sucht,weg)+vec3(0.,.55*sin(3.14159*weg)*(1.-.5*weg),0.);
}
void vertex(){
    vec3 blume=MODEL_MATRIX[3].xyz;
    vec4 los=INSTANCE_CUSTOM;
    vec3 heim=NODE_POSITION_WORLD+loch;
    // Some only dance before the hole.
    bool wartet=los.x<.24;
    float zeit=TIME/(11.+9.*los.z)+los.y;
    float t=fract(zeit), runde=floor(zeit)*1.7+los.w*31.;
    vec3 ort, dann;
    if (wartet) {
        float a=TIME*(1.3+los.z)+los.y*6.3;
        ort=heim+vec3(sin(a)*.16,.05+.10*sin(a*1.7+los.w*6.),cos(a*.83)*.12)+normalize(loch*vec3(1.,0.,1.)+1e-4)*.14;
        dann=ort+vec3(cos(a),0.,-sin(a*.83))*.01;
        t=.5;
    } else {
        ort=bahn(t,runde,heim,blume);
        dann=bahn(min(t+.004,1.),runde,heim,blume);
    }
    ort+=.012*sin(TIME*vec3(17.,23.,19.)+los.y*40.)+vec3(wind.x,0.,wind.y)*.05*sin(TIME*3.+los.w*9.);
    // The way it flies, as one sees it.
    vec2 hin=vec2(dot(dann-ort,INV_VIEW_MATRIX[0].xyz),dot(dann-ort,INV_VIEW_MATRIX[1].xyz));
    float lang=length(hin);
    hin=lang>.0004 ? hin/lang : vec2(los.w>.5 ? 1. : -1.,0.);
    // Head and wings stay up.
    hin=normalize(vec2(hin.x<0. ? min(hin.x,-.5) : max(hin.x,.5),hin.y*.6));
    vec2 hoch=vec2(-hin.y,hin.x)*sign(hin.x);
    karte=UV;
    // Twice as big as they are, or nobody saw them.
    float gross=.021*step(los.x,wach-.001)*smoothstep(0.,.03,t)*(1.-smoothstep(.89,.92,t))
        // One before the lens is a black blot.
        *smoothstep(.7,1.4,distance(ort,CAMERA_POSITION_WORLD));
    vec2 e=(hin*UV.x+hoch*UV.y)*gross;
    VERTEX=ort+INV_VIEW_MATRIX[0].xyz*e.x+INV_VIEW_MATRIX[1].xyz*e.y;
    NORMAL=vec3(0.,1.,0.);
    SONNENWAERTS_WELT
}
void fragment(){
    SEITE
    SPECULAR=0.;
    ROUGHNESS=.9;
    float leib=length((karte+vec2(0.,.28))/vec2(.92,.42));
    vec2 f=karte-vec2(.05,.42);
    float schlag=.75+.25*sin(TIME*61.);
    float fluegel=min(length((f+vec2(.25,0.)*1.)/vec2(.34,.5*schlag)),length((f-vec2(.2,0.))/vec2(.3,.44*schlag)));
    vec3 c=mix(vec3(.42,.22,.035),vec3(.045,.028,.016),smoothstep(-.25,.25,sin(karte.x*9.+2.)));
    c=mix(c,vec3(.16,.085,.03),smoothstep(.25,.45,karte.x));
    if (leib>1.) c=vec3(.50,.52,.50);
    ALPHA=max(1.-smoothstep(.85,1.,leib),.55*(1.-smoothstep(.8,1.,fluegel)));
    ALBEDO=mond(c);
    BLATTRAND(.3,.3,karte*32.)
    BELICHTE_LAUB
}
