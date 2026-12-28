shader_type spatial;
render_mode world_vertex_coords,cull_disabled,vertex_lighting,ambient_light_disabled,specular_disabled;
#include "res://natur/fuge.gdshaderinc"
#include "korn.gdshaderinc"

// Height on the ear, below zero on everything else.
varying float korn;

#include "res://natur/sonne.gdshaderinc"
void vertex(){
    vec3 fuss=MODEL_MATRIX[3].xyz;
    float s=INSTANCE_CUSTOM.x;
    float wurf=INSTANCE_CUSTOM.y;
    float teil=floor(UV.x+.5);
    korn=teil==1. ? (COLOR.a-.8)*5. : -9.;
    float fern=distance(CAMERA_POSITION_WORLD,fuss)/reicht;
    vec3 p=VERTEX-fuss;
    float schatten=wolkenschatten(fuss.xz)*(1.-.24*nass);
    if (teil==4.) {
        // Stubble shows where the corn has gone, and goes under with the spade.
        float da=smoothstep(.1,.7,stand.z-s+wurf*.3)*(1.-smoothstep(-.2,.5,stand.w-s+wurf*.4));
        p.y=p.y*da-(1.-da)*.12-smoothstep(.75,1.,fern)*.2;
        VERTEX=fuss+p;
        VERTEX.y-=schnee*.06;
        COLOR.rgb*=mix(vec3(.21,.145,.060),vec3(.50,.36,.155),COLOR.a)*schatten;
    } else {
        vec3 wurzel=mat3(MODEL_MATRIX)*vec3(UV2.x,0.,UV2.y);
        vec3 q=p-wurzel;
        float hoch=COLOR.a;
        float ohr=smoothstep(.45,.85,stand.x);
        // Ears swell late, the leaves are most of the young plant.
        if (teil==1. || teil==3.) q=mix(vec3(q.x*.15,UV.y,q.z*.15),q,ohr);
        if (teil==3.) q=mix(vec3(q.x*.3,UV.y,q.z*.3),q,smoothstep(.1,.6,stand.y));
        if (teil==2.) q=mix(q*vec3(1.35,1.18,1.35),q*vec3(.9,.86,.9),stand.y);
        if (teil==2.) q.xz*=mix(.40,1.,stand.x);
        q.y*=hochgewachsen(wurf);
        // The sickle goes through, the stalks sink aside, and are gathered into the sheaf behind.
        float hier=stand.z-s+wurf*.35+UV2.x*.6;
        float um=smoothstep(.0,.55,hier);
        float auf=smoothstep(1.5,2.7,hier);
        vec2 wogen=wogt(fuss.xz,wurf);
        vec2 bieg=wind*wogen.x*.15+ausweichen(fuss.xz+wurzel.xz)*1.1;
        float weit=min(length(bieg),.8);
        q.xz+=bieg*q.y*q.y*(1.-um);
        q.y-=weit*weit*q.y*.45*(1.-um);
        vec2 seite=MODEL_MATRIX[0].xz+vec2(.35)*(wurf-.5);
        seite/=max(length(seite),.001);
        seite*=dot(seite,wind)<0. ? -1. : 1.;
        float a=um*1.50;
        q=vec3(q.x*cos(a)+seite.x*q.y*sin(a),q.y*cos(a)+.05*um*(1.+wurf),q.z*cos(a)+seite.y*q.y*sin(a));
        q=mix(q,vec3(0.,-.12,0.),auf);
        // Out there the cards carry on alone.
        q.y-=smoothstep(.70,.98,fern+.12*wurf)*1.25;
        // Young corn looks out of the snow only with its tips.
        q.y-=schnee*.09+smoothstep(.60,.95,schnee)*.018;
        VERTEX=fuss+wurzel+q;
        vec3 c=kornton(hoch,float(teil==1. || teil==3.));
        c*=mix(mix(.95,.36,stand.x),1.02,smoothstep(.1,.85,hoch))*(1.+.20*wogen.y*(1.-um));
        if (teil==3.) c*=1.1;
        COLOR.rgb*=c*(.88+.2*wurf)*schatten;
    }
    // Round ears take the sun on one side, the rest is lit as the field.
    NORMAL=normalize(mix(vec3(0.,1.,0.),NORMAL,teil==1. ? .8 : .0));
    SONNENWAERTS_WELT
}
void fragment(){
    // Thin blades have no dark back: they are lit as the field is. Only the ears are round.
    NORMAL=gesicht*inversesqrt(max(dot(gesicht,gesicht),1e-9))*(FRONT_FACING || korn<-.5 ? 1. : -1.);
    AO=FUGE;
    SPECULAR=0.;
    ROUGHNESS=1.;
    vec3 c=COLOR.rgb;
    if (korn>-.5) {
        // Grain sits upon grain; from afar the notches melt into one tone.
        float reihe=korn*6.5;
        float kerbe=smoothstep(.0,.35,fract(reihe))*smoothstep(1.,.7,fract(reihe));
        c*=mix(.95,.62+.52*kerbe,1.-smoothstep(.15,.5,fwidth(reihe)))*mix(.86,1.14,korn);
    }
    ALBEDO=mond(mix(c,schneeton(),schnee*(korn>-.5 ? .35 : .12)));
    BELICHTE_LAUB
}
