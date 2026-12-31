shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_never;
#include "res://natur/wind.gdshaderinc"
global uniform float jahresgang;
#include "res://natur/luftlicht.gdshaderinc"
uniform int art;
uniform float tau;
// Heights of the ground and of the roofs by the metre, as the lake mirrors them.
uniform sampler2D ufer : repeat_disable,filter_nearest;
#include "res://natur/vorab.gdshaderinc"
#include "res://natur/seiten.gdshaderinc"
uniform sampler2D windbild : repeat_enable,filter_linear_mipmap;
varying vec4 farbe;
varying float seehoehe;
varying float tief;
varying flat float krone;
varying flat float reif;
// The ground under a bank of mist over the moor, below zero for all others.
varying flat float moor;
// What lanterns and fires throw on a drop.
varying vec3 schein;
vec3 beschienen(vec3 p) {
    return tageslicht>.7 ? vec3(0.) : (lampenlicht(p,vec3(0.,1.,0.))+lampenlicht(p,vec3(0.,-1.,0.)))*(.7-tageslicht);
}
void vertex() {
    vec3 p=MODEL_MATRIX[3].xyz;
    float boden=p.y;
    float k=fract(float(INSTANCE_ID)*.61803);
    vec3 rechts=INV_VIEW_MATRIX[0].xyz;
    vec3 hoch=INV_VIEW_MATRIX[1].xyz;
    vec2 uv=UV-.5;
    krone=0.;
    moor=-1.;
    schein=vec3(0.);
    reif=0.;
    if (art==0) {
        float schneit=step(regen,flocken);
        if (INSTANCE_ID%7==1 && schneit<.5) {
            // Where a drop bursts, on whatever stands in its way: a small crown on ground, roofs, walls, barrels and hats around what the
            // eye rests on. The column it falls down is followed in the depth of the picture until something solid begins.
            vec3 hin=-INV_VIEW_MATRIX[2].xyz;
            float t=min((CAMERA_POSITION_WORLD.y-2.)/max(-hin.y,.05),60.), b=clamp(t*.95,12.,52.);
            vec2 m=CAMERA_POSITION_WORLD.xz+hin.xz*t;
            float takt=TIME*(1.5+k)+k*37., f=fract(takt);
            vec2 wo=fract(sin(vec2(k*127.1,k*311.7)+floor(takt)*vec2(.618,.414))*4375.85)*b;
            p.xz=mod(wo-m,b)+m-b*.5;
            vec2 h=textureLod(ufer,LANDORT(p.xz),0.).rg*255.;
            float grund=h.x/32.-1., unter=grund-.4, ueber=min(grund+(h.x>254. ? 34. : 16.),CAMERA_POSITION_WORLD.y-.3), spalt=9.;
            vec2 stelle=vec2(0.);
            for (int i=0;i<11;i++) {
                p.y=.5*(unter+ueber);
                vec4 q=VIEW_MATRIX*vec4(p,1.), s=PROJECTION_MATRIX*q;
                stelle=s.xy/s.w*.5+.5;
                spalt=q.z-dahinter(stelle,INV_PROJECTION_MATRIX).z;
                if (spalt>0.) ueber=p.y; else unter=p.y;
            }
            float d=distance(CAMERA_POSITION_WORLD,p);
            // Only where the column ends on something, not where it comes out behind an edge, and never under a roof.
            bool da=abs(spalt)<.08+.012*d && stelle==clamp(stelle,vec2(0.),vec2(1.)) && !(h.y>0. && p.y<h.x/32.-2.2+h.y/16.);
            p.y=max(p.y,.01);
            float r=(.050+.055*f)*max(.6,d*.06);
            p+=rechts*uv.x*r*2.1+hoch*(.5-uv.y)*r*1.3;
            if (!da) p.y=-999.;
            krone=.6+.8*k;
            reif=f;
            schein=beschienen(p);
            farbe=vec4(.74,.83,.92,(1.-f)*smoothstep(1.7,4.2,d)*.8);
        } else {
        float b=INSTANCE_ID%3==0 ? 14. : 45.;
        float zug=mix(REGENZUG,FLOCKENZUG,schneit), faellt=mix(13.,1.62,schneit);
        vec3 flug=vec3(wind.x*zug,-faellt,wind.y*zug);
        vec3 aug=CAMERA_POSITION_WORLD-INV_VIEW_MATRIX[2].xyz*b*.45;
        p=mod(p+vec3(windweg.x*zug,-faellt*TIME,windweg.y*zug)-aug,b)+aug-b*.5;
        p.xz+=schneit*.28*vec2(sin(TIME+p.z),cos(TIME+p.x));
        float d=distance(CAMERA_POSITION_WORLD,p);
        vec3 mitte=p;
        vec4 dach=textureLod(ufer,LANDORT(mitte.xz),0.)*255.;
        float r=mix(.0098+.005*k,.026+.014*k,schneit)*max(.28,d*mix(.085,.048,schneit));
        p+=rechts*uv.x*r*mix(1.,3.,schneit)+uv.y*mix(flug*.055,hoch*r*3.,schneit);
        farbe=vec4(mix(vec3(.78,.88,1.),vec3(1.),schneit),smoothstep(1.7,4.2,d)*mix(mix(.20,.46,k),.80*mix(1.,.27,smoothstep(12.,60.,d)),schneit));
        schein=beschienen(p);
        // Under a roof it is dry. The middle decides for all four corners, or one at the eaves is drawn out into a long streak.
        if (dach.g>0. && mitte.y<dach.r/32.-1.+dach.g/16.) p=vec3(0.,-999.,0.);
        }
    } else if (art==1 && MODEL_MATRIX[1].y<0.) {
        // Now and then a bough lets go of its snow, in a wind more often: eight puffs fall together, spread and are gone.
        float baum=float(INSTANCE_ID/8), takt=TIME/21.+fract(baum*.61803)*7.;
        vec3 w=fract(sin((baum+floor(takt)*vec3(7.,13.,19.))*vec3(12.99,78.23,37.72))*4375.85);
        k=fract(float(INSTANCE_ID)*.7548);
        float s=max(fract(takt)*21.-.45*k,0.), lage=mix(MODEL_MATRIX[2].z,.85,.8*w.y), weg=k*39.;
        p+=vec3(cos(w.z*6.283),0.,sin(w.z*6.283))*MODEL_MATRIX[0].x*(1.-lage)*(.6+.5*k)+vec3(cos(weg),0.,sin(weg))*(.12+.32*s)+vec3(wind.x,0.,wind.y)*s*(.25+.4*s);
        p.y+=max(-lage*MODEL_MATRIX[1].y-.7*s-1.9*s*s,.12*k);
        p+=(rechts*uv.x+hoch*uv.y)*(.3+.6*s);
        farbe=vec4(.93,.97,1.,step(w.x,.16+.5*length(wind))*smoothstep(.3,.6,schnee)*smoothstep(0.,.12,s)*(1.-smoothstep(.7,2.1,s))*.8);
        krone=1.;
    } else if (art==1) {
        // It sails down, further the harder it blows. In a storm more of them let go, and what has landed is swept along the ground.
        float t=TIME*(.085+.045*k)+k, runde=floor(t), kraft=length(wind);
        t-=runde;
        float da=step(fract(k*7.3+runde*.618),.15+.38*kraft);
        float f=min(t/.62,1.), feger=smoothstep(.7,1.7,kraft), roll=max(t-.62,0.)/.38;
        p.xz+=wind*(3.6*f+4.2*roll*feger)+vec2(sin(6.*f+k*9.),cos(8.*f-k*9.))*.45*(1.+.4*kraft*f);
        // Lands where the ground is there, not at the foot of its tree. Behind a roof it is gone.
        vec2 h=textureLod(ufer,LANDORT(p.xz),0.).rg*255.;
        float unten=mix(p.y,h.x/32.-1.,f)+.04+feger*.35*abs(sin(roll*15.+k*9.))*roll*(1.-roll)*4.;
        p.y=unten+(1.-f)*(5.+2.4*k)*MODEL_MATRIX[0].x;
        if (h.y>0. && p.y<h.x/32.-1.+h.y/16.) p.y=-999.;
        float a=f*11.*(1.+.35*kraft)+roll*17.*feger+k*8.;
        vec2 q=mat2(vec2(cos(a),sin(a)),vec2(-sin(a),cos(a)))*uv;
        float fern=smoothstep(2.85,6.45,distance(CAMERA_POSITION_WORLD,p));
        p+=rechts*q.x*.143+hoch*q.y*.089*(.26+.74*abs(sin(a*1.35)));
        farbe=vec4(.76,.19+.35*k,.019,fern*da*smoothstep(1.,.93,t)*smoothstep(.51,.6,jahresgang)*(1.-smoothstep(.69,.75,jahresgang)));
        // The petals of the fruit trees in April and May.
        if (jahresgang<.3) farbe=vec4(.88,.74+.10*k,.74+.08*k,fern*da*smoothstep(1.,.93,t)*smoothstep(.115,.14,jahresgang));
    } else if (art==2) {
        float t=clamp((MODEL_MATRIX[0].x-k*.16)*1.35,0.,1.);
        p.xz+=vec2(cos(k*71.),sin(k*71.))*(1.-(1.-t)*(1.-t))*1.1+wind*t*.5;
        p.y+=.05+t*(.12+.34*k);
        p+=(rechts*uv.x+hoch*uv.y)*(.25+t*1.1);
        farbe=vec4(mix(vec3(.72,.60,.42),vec3(.94,.97,1.),schnee),smoothstep(0.,.08,t)*(1.-t)*(1.-t)*mix(.42,.55,schnee));
    } else if(art==3){
        float t=clamp((MODEL_MATRIX[0].x-.12-k*.24)*.95,0.,1.);
        vec3 richtung=vec3(cos(k*56.),0.,sin(k*56.));
        // From the back of the crown they fly up and sink to the ground.
        p+=richtung*t*(1.+k)+vec3(wind.x*t*.8,.06+(abs(MODEL_MATRIX[1].y)-1.)*(1.-t*t)+4.*t*(1.-t)*(.7+1.3*k),wind.y*t*.8);
        float a=k*45.+t*9.;
        vec2 q=mat2(vec2(cos(a),sin(a)),vec2(-sin(a),cos(a)))*uv;
        float fern=smoothstep(2.85,6.45,distance(CAMERA_POSITION_WORLD,p));
        // Without leaves there are only bits of twig to break off, and snow.
        bool nadel=MODEL_MATRIX[1].y<0., kahl=jahresgang>.74 || jahresgang<.03;
        p+=rechts*q.x*.143+hoch*q.y*.089*(.26+.74*abs(sin(a*1.35)))*(nadel || kahl ? .35 : 1.);
        vec3 ton=nadel ? vec3(.11,.20,.08) : kahl ? vec3(.24,.17,.12) : mix(vec3(.39,.55,.13),vec3(.85,.29,.037),smoothstep(.50,.60,jahresgang));
        farbe=vec4(mix(ton,vec3(.92,.96,1.),schnee*step(.4,fract(k*13.))),fern*sin(3.14159*t));
    } else if(art==4){
        vec3 aug=CAMERA_POSITION_WORLD-INV_VIEW_MATRIX[2].xyz*8.;
        p=mod(p+vec3(windweg.x*.5,-.08*TIME,windweg.y*.5)-aug,19.)+aug-9.5;
        p.y+=.21*sin(TIME+k*25.);
        float blick=max(0.,dot(normalize(p-CAMERA_POSITION_WORLD),sonnenlicht));
        p+=(rechts*uv.x+hoch*uv.y)*(.021+.026*k);
        farbe=vec4(1.7,1.17,.52,blick*blick*smoothstep(1.,4.,distance(p,CAMERA_POSITION_WORLD))*.76);
    } else if(art==5){
        float a=TIME*(.76+k*.48)+k*98.;
        p+=vec3(cos(a),.28*sin(a*1.65),sin(a*.71))*.88;
        p+=(rechts*uv.x+hoch*uv.y)*(.11+.12*k);
        farbe=vec4(4.6,4.2,.37,(1.-tageslicht)*smoothstep(-.4,.85,sin(a*2.7)));
    } else if(art==6){
        float a=TIME*(.68+k*.66)+k*47.;
        p+=vec3(cos(a),.22*cos(a*3.),sin(a*.6))*(.4+1.4*k);
        p+=rechts*uv.x*.19+hoch*uv.y*.13;
        farbe=vec4(.11,.69,.74,.94);
    } else {
        // A bank forms over the low ground, drifts a stretch with the wind and dissolves.
        float t=fract(TIME*.017+k*7.);
        p.xz+=wind*(t-.5)*26.+vec2(cos(k*39.+TIME*.10),sin(k*49.+TIME*.13))*1.8;
        krone=k;
        float flach=step(1.5,MODEL_MATRIX[0].x);
        if (flach>.5) moor=boden;
        float d=distance(CAMERA_POSITION_WORLD,p);
        float ferne=smoothstep(4.,15.,d)*(1.-smoothstep(mix(68.,150.,flach),mix(100.,210.,flach),d));
        float sonne=smoothstep(.35,.99,dot(sonnenlicht,-INV_VIEW_MATRIX[2].xyz));
        p+=rechts*uv.x*(15.+k*12.)+hoch*uv.y*mix(7.+k*4.,3.6+k*2.,flach)+vec3(0.,mix(1.6,.7,flach),0.);
        float mulde=1.-.52*smoothstep(1.38,4.,boden)*(1.-flach);
        float abend=smoothstep(.01,.49,-sonnenlicht.x);
        // From above one looks through the thin layer, only along the ground it gathers.
        ferne*=mix(1.+.9*flach,mix(.22,1.5,flach),smoothstep(.30,.72,INV_VIEW_MATRIX[2].y));
        vec3 streu=mix(vec3(.66,.74,.80),vec3(1.,.72,.44),sonne);
        farbe=vec4(mix(streu,vec3(1.,.70,.46),abend),.17*tau*ferne*mulde*smoothstep(0.,.25,t)*smoothstep(1.,.75,t)*(.65+.35*k));
    }
    // What cannot be seen costs nothing.
    if (farbe.a<=0.) p.y=-999.;
    seehoehe=p.y-boden+.34;
    tief=(VIEW_MATRIX*vec4(p,1.)).z;
    POSITION=PROJECTION_MATRIX*VIEW_MATRIX*vec4(p,1.);
}
void fragment(){
    ALBEDO=farbe.rgb*mix(vec3(.079,.21,.4),vec3(1.),tageslicht)+schein;
    vec2 d=abs(UV-.5);
    float r=length(d);
    ALPHA=farbe.a*(1.-smoothstep(.04,.5,r));
    if(art==0 && krone>.1){
        // A ring runs outwards on what was hit, and a few drops leap up from it, never the same way.
        float s=UV.x-.5, y=1.-UV.y;
        float e=length(vec2(s*2.,(y-.26)*3.6));
        float gischt=(1.-smoothstep(.05,.20,abs(e-.12-.80*sqrt(reif))))*(1.-reif)*.5;
        for (int i=0;i<4;i++) {
            vec3 w=fract(krone*vec3(float(7*i+5),float(11*i+3),float(5*i+13))*3.7);
            float auf=reif*(1.5-.8*w.z);
            // Drawn out along their way up and down.
            vec2 q=vec2(s-(w.x-.5)*.9*(.25+reif),(y-.26-4.*auf*(1.-auf)*(.12+.58*w.y))*(.45+.5*auf));
            gischt=max(gischt,(1.-smoothstep(.015,.060,length(q)))*step(auf,1.));
        }
        ALPHA=farbe.a*gischt;
    }
    if((art==1 && krone<.5) || art==3){
        float x=clamp((UV.x-.13)*1.15,0.,1.);
        float ader=abs(UV.y-.5-.077*sin(3.14*x));
        float blatt=4.*x*(1.-x)*(.41+.05*sin(37.*x));
        float stiel=.026*(1.-smoothstep(.13,.21,UV.x));
        ALPHA=farbe.a*(1.-smoothstep(0.,.062,ader-max(blatt,stiel)));
        ALBEDO*=.61+.39*smoothstep(.013,.052,ader);
    }
    if(art==7){
        float schicht=texture(windbild,UV*vec2(.13,.08)+krone*vec2(3.7,5.3)+vec2(TIME*.004,-TIME*.002)).r;
        // It thins out towards everything it touches, so no edge shows.
        vec3 q=dahinter(SCREEN_UV,INV_PROJECTION_MATRIX);
        // Pale as milk, never the blue of the lake, or the lake seems to stand on the shore.
        ALBEDO=farbe.rgb*mix(vec3(.20,.24,.29),vec3(1.),tageslicht);
        vec3 grund=(INV_VIEW_MATRIX*vec4(q,1.)).xyz;
        ALPHA*=mix(1.,.45,smoothstep(.05,.7,grund.y-max(moor,0.)));
        float weg=tief-q.z;
        ALPHA*=smoothstep(.0,1.5,seehoehe)*(.17+1.12*schicht)*smoothstep(0.,5.,weg);
    }
    if(art==5){
        ALBEDO=farbe.rgb;
        ALPHA*=.24+.76*(1.-smoothstep(.025,.17,r));
    }
    if(art==6){
        float fluegel=abs(d.y-d.x*(.24+.31*abs(sin(TIME*52.))));
        // A thin bright body between four wings of glass.
        float koerper=1.-smoothstep(.020,.045,d.x);
        float glas=(1.-smoothstep(.35,.50,d.x))*(1.-smoothstep(.03,.085,fluegel));
        ALPHA=farbe.a*max(koerper*(1.-smoothstep(.36,.46,d.y)),glas*.30);
        ALBEDO=mix(vec3(.70,.80,.80)*mix(.3,1.,tageslicht),ALBEDO*.7,koerper);
    }
}
