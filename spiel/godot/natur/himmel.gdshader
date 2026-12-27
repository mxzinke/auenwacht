// A surface at the far end of everything instead of Godot's own sky: that one gets a pass of its own after everything solid, for which
// a chip that draws in tiles stores the whole smoothed picture and fetches it again.
shader_type spatial;
render_mode unshaded,cull_disabled,fog_disabled,shadows_disabled;
global uniform float tageslicht;
global uniform float regen;
global uniform vec3 dunstfarbe;
global uniform vec3 dunstsonne;
#include "res://natur/wind.gdshaderinc"
uniform sampler2D windbild : repeat_enable,filter_linear_mipmap;
uniform sampler2D feld : repeat_enable,filter_linear_mipmap_anisotropic;
// Where they really are, the sun below the rim at night. `sonnenlicht` is only what the light comes from. All of this from licht.rs.
uniform vec3 sonne=vec3(0.,1.,0.);
uniform vec3 mond=vec3(0.,1.,0.);
uniform mat3 sternzelt=mat3(1.);
// How much of the sky is covered, and how much it is one grey lid, out of which it rains or snows.
uniform float wolken=.4;
uniform float truebe;
uniform vec3 blitz=vec3(0.);
uniform vec3 blitz_woher=vec3(0.,1.,0.);
// How much of the haze lies before the sky.
uniform float dunst=.12;
varying vec3 strahl;

// The layer of cloud from below: great heaps, round ones on them, torn rims. Slowly one becomes another.
float ballen(vec2 q){
    return texture(feld,q*.062+TIME*.0002).g*.40+texture(feld,q*.21+.3).b*.31+texture(feld,q*.57-TIME*.0007).r*.18+texture(feld,q*1.9+TIME*.0011).b*.11;
}
vec3 zufall(vec2 z){
    uvec3 v=uvec3(ivec3(ivec2(z),7)+4096)*1664525u+1013904223u;
    v.x+=v.y*v.z; v.y+=v.z*v.x; v.z+=v.x*v.y;
    v^=v>>16u;
    v.x+=v.y*v.z; v.y+=v.z*v.x; v.z+=v.x*v.y;
    return vec3(v>>8u)/16777216.;
}
vec3 sterne(vec3 blick){
    vec3 s=sternzelt*blick;
    vec2 p=s.xz/(1.+abs(s.y));
    vec2 g=p*170.;
    vec3 r=zufall(floor(g)+(s.y<0. ? 400. : 0.));
    // One cell in twelve has one; most are faint, a few stand out and twinkle.
    float da=step(.92,r.x), kraft=(r.x-.92)*12.5;
    kraft=.10+.90*kraft*kraft*kraft*kraft;
    float weit=length(fract(g)-.2-.6*r.yz);
    float funkelt=1.+.35*kraft*sin(TIME*(2.+3.*r.y)+r.z*40.);
    vec3 c=mix(vec3(1.,.80,.58),vec3(.62,.76,1.),r.z)*da*kraft*funkelt*(1.-smoothstep(.0,.075+.10*kraft,weit))*2.6;
    // The Milky Way, a pale band across.
    float quer=dot(s,vec3(.62,.35,.70));
    float band=exp(-quer*quer*26.)*(.35+.9*smoothstep(.3,.75,textureLod(windbild,p*.9,0.).g));
    // Next to the moon it drowns.
    band*=1.-.85*smoothstep(.3,.9,dot(blick,mond));
    return c*(1.+band)+vec3(.022,.027,.045)*band;
}
void vertex(){
    vec4 p=INV_PROJECTION_MATRIX*vec4(VERTEX.xy,1.,1.);
    strahl=mat3(INV_VIEW_MATRIX)*(p.xyz/p.w);
    POSITION=vec4(VERTEX.xy,0.,1.);
}
void fragment(){
    vec3 blick=normalize(strahl);
    float h=max(blick.y,0.);
    float zur=max(dot(blick,sonne),0.), zum=max(dot(blick,mond),0.);
    float nacht=1.-tageslicht;
    // How low the sun stands, and how much of the sky lies towards it.
    float abend=1.-smoothstep(.05,.42,sonne.y);
    float seite=max(0.,.5+.5*dot(normalize(blick.xz+vec2(1e-4)),normalize(sonne.xz+vec2(1e-4))));
    seite*=seite*sqrt(seite);

    vec3 dunkel=mix(vec3(.026,.043,.105),vec3(.005,.009,.036),smoothstep(0.,.55,h));

    vec2 q=blick.xz/(h+.17);
    vec2 hin=mix(mond.xz,sonne.xz,smoothstep(.2,.6,tageslicht))*.26-q*.075/(1.+length(q)*.12);
    q-=windweg*HIMMELSZUG;
    float d=ballen(q), schwelle=.5+(.5-wolken)*.40;
    float dicht=smoothstep(schwelle,schwelle+.075,d)*(1.-.45*smoothstep(.06,.0,h));
    // Round on top and grey below: in its own shade where there is more of it overhead or towards the light, and where it is thick.
    float schatten=smoothstep(-.07,.24,ballen(q+hin)-schwelle)*.62+.38*smoothstep(0.,.26,d-schwelle);
    vec3 tag=vec3(0.);
    if (tageslicht>0.) {
        // By day pale at the rim and deep overhead. Under a low sun a band of fire lies over it, and across from it the dusk rises in violet.
        vec3 oben=mix(vec3(.10,.36,.70),vec3(.09,.24,.50),abend);
        vec3 rand=mix(vec3(.56,.78,.98),mix(vec3(.46,.42,.62),vec3(1.55,.46,.07),seite),abend);
        vec3 mitte=mix(oben,mix(vec3(.28,.36,.62),vec3(1.02,.44,.34),seite),abend*.85);
        tag=mix(mix(rand,mitte,smoothstep(.02,.17,h)),oben,smoothstep(.06,mix(.30,.46,abend),h));
        vec3 licht=mix(vec3(1.62,1.56,1.44),mix(vec3(1.02,.66,.62),vec3(2.10,.92,.36),seite),abend);
        vec3 grund=mix(vec3(.30,.39,.57),mix(vec3(.33,.36,.55),vec3(.60,.33,.36),seite),abend);
        grund*=1.30-1.1*max(d-schwelle,0.);
        vec3 wolke=mix(licht,grund,schatten);
        // What is thin glows right before the sun.
        wolke+=licht*pow(zur,24.)*(1.-schatten)*.5;
        tag=mix(tag,wolke,dicht);
    }
    if (nacht>0.) {
        float hof=pow(zum,14.);
        if (dicht<.99) dunkel+=sterne(blick)*smoothstep(.02,.30,h)*(1.-.8*pow(zum,60.))*nacht*nacht;
        dunkel+=vec3(.10,.14,.24)*pow(zum,70.)*.7+vec3(.03,.045,.08)*hof;
        dunkel=mix(dunkel,mix(vec3(.082,.104,.178)+vec3(.24,.29,.40)*hof,vec3(.030,.041,.080)+vec3(.05,.06,.09)*hof,schatten),dicht*.92);
    }
    vec3 farbe=mix(dunkel,tag,tageslicht);

    // The sun, and the moon with its dark seas, some days before it is full. Cloud covers them, but its rim glows.
    float frei=1.-.93*dicht;
    farbe+=mix(vec3(1.,.86,.60),vec3(1.,.52,.18),abend)*(smoothstep(.99968,.99985,zur)*4.*frei+pow(zur,400.)*.9*frei+pow(zur,40.)*.26)*tageslicht;
    if (zum>.9990 && nacht>0.) {
        vec3 x=normalize(cross(vec3(0.,1.,0.),mond)), y=cross(mond,x);
        vec2 m=vec2(dot(blick,x),dot(blick,y))/.0262;
        float r2=dot(m,m);
        float z=sqrt(max(1.-r2,0.));
        // Lit from the west, where the sun went down.
        float voll=smoothstep(-.18,.22,dot(vec3(m,z),normalize(vec3(.72,-.05,.70))));
        float meer=smoothstep(.42,.66,texture(feld,m*.11+vec2(.37,.21)).g*.65+texture(feld,m*.31).b*.35);
        farbe=mix(farbe,vec3(1.45,1.52,1.62)*(1.-.42*meer)*(.55+.45*z)*voll+farbe*(1.-voll),smoothstep(1.,.93,sqrt(r2))*frei*nacht);
    }

    // The lid before rain and snow has no blue left, no edges and nothing behind it.
    vec3 grau=vec3(.44,.53,.66)*(1.-.34*regen)*(.80+(.62+.5*regen)*(d-.5)+.22*pow(zur,3.))*(.055+.945*tageslicht);
    grau=mix(grau,dunstfarbe,.75*smoothstep(.24,.03,h));
    farbe=mix(farbe,grau,smoothstep(.10,.75,truebe)*.97);
    farbe+=blitz*(.05+.30*pow(max(dot(blick,blitz_woher),0.),5.))*(.35+1.1*d);
    // Godot's haze over the sky.
    ALBEDO=mix(farbe,dunstfarbe+dunstsonne*pow(max(dot(blick,normalize(vec3(sonne.x,max(sonne.y,.1),sonne.z))),0.),8.)*step(.001,tageslicht),dunst);
}
