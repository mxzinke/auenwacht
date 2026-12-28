shader_type spatial;
render_mode world_vertex_coords,cull_disabled,vertex_lighting,ambient_light_disabled,specular_disabled,alpha_to_coverage;
#include "rand.gdshaderinc"
#include "res://natur/sonne.gdshaderinc"
#define FERNE
varying vec4 ferne;
#include "baum.gdshaderinc"
void fragment() {
    SEITE
    SPECULAR=0.;
    // A bough seen from its edge is thinner than a point. Beside it the chip reckons colour and haze on beyond the corners, far below
    // nothing: out came blue specks.
    vec3 c=clamp(COLOR.rgb,0.,1.6);
    float a=1.;
    vec3 n=FRONT_FACING ? NORMAL : -NORMAL;
    ROUGHNESS=0.;
    if (UV.x>1.) {
        vec4 f=trieb(UV,c);
        EMISSION=mond(f.rgb)*einfall;
        c=vec3(0.);
        a=f.a*(1.-welk);
    } else if (UV.x>0.) {
        vec4 f=texture(blatt,UV,-.6);
        // The card's own light and shade, softened so that the round crown leads.
        float w=dot(f.rgb,vec3(.33));
        vec3 blattlicht=mix(vec3(.31),f.rgb,.78)*3.0;
        // Close by a leaf is a leaf: mottled, with a yellow rim here and there, and never quite black.
        vec2 stelle=UV*2048.;
        float nahe=1.-smoothstep(.18,.55,max(length(dFdx(stelle)),length(dFdy(stelle))));
        if (nahe>0.) {
            float fleck=texture(feld,UV*17.).r, fein=texture(feld,UV*53.+fleck*.1).g;
            blattlicht=mix(blattlicht,max(blattlicht,vec3(.42))*(.70+.40*fleck+.22*fein),nahe);
            c=mix(c,c*vec3(1.30,1.10,.70),nahe*smoothstep(.50,.66,fein)*.7);
        }
        c*=blattlicht;
        if (bluete>0.) {
            float blume=smoothstep(.10,.50,texture(streu,UV*3.1).r);
            c=mix(c,vec3(.80,.60,.58)*(.55+.9*w),bluete*blume*.85);
        }
        if (apfel>0.) {
            // Two apples to a card, round and with a light cheek.
            for (int i=0;i<2;i++) {
                float w=float(i)*2.1+floor(COLOR.g*400.);
                vec2 e=fract(UV*4.)-.5-vec2(sin(w),cos(w))*.22;
                float r=length(e)/(.050*clamp(apfel,.3,1.));
                if (r<1. && f.a>.3) c=mix(vec3(.105,.125,.034),vec3(.40,.050,.026),clamp(apfel-1.,0.,1.))*(1.25-.75*r);
            }
        }
        a=f.a;
        if (welk>0.) {
            vec2 z=UV*4.*9.+vec2(w,-w)*2.2+COLOR.g*91.;
            float los=fract(sin(dot(floor(z),vec2(12.99,78.23)))*4375.85);
            a*=smoothstep(welk*1.02-.06,welk*1.02+.02,los);
        }
        // Shadows fall on a leafy dome, not on the flat card.
        vec2 e=(fract(UV*4.)-.5)*2.;
        LIGHT_VERTEX=VERTEX+vec3(0.,0.,bauch*(.75*(1.-dot(e,e))+1.6*(w-.35)));
        // Sun behind the leaves lights them up.
        float gegen=max(0.,dot(-VIEW,mat3(VIEW_MATRIX)*sonnenlicht));
        EMISSION=c*durch*(vec3(.62,.50,.12)*gegen*gegen+vec3(.045,.050,.035))*tageslicht*(1.-.5*schnee);
        float oben=(INV_VIEW_MATRIX*vec4(n,0.)).y;
        float weiss=smoothstep(.05,.75,oben)*smoothstep(.10,.42,w)*.95;
        // On the broad boughs of the tree of the feast it lies in cushions, whichever side of the card one sees.
        if (COLOR.a>.93 && COLOR.a<.97) weiss=max(weiss,smoothstep(.45,.62,texture(feld,UV*5.+COLOR.g*7.).r)*smoothstep(.35,.7,abs(oben)));
        vec3 schneelicht=schneeton();
        if (schnee>0. && durch>.2 && durch<.5 && COLOR.a<.93) {
            // The boughs of a spruce carry it on their flat backs, in cushions, and least where the next one hangs over them.
            vec3 fl=cross(dFdx(VERTEX),dFdy(VERTEX));
            float flach=abs(dot(fl,VIEW_MATRIX[1].xyz))/max(length(fl),1e-9);
            // Where the axe has been most of it was shaken off.
            // From afar the dark between the boughs is thinner than a point: it goes into the white, or the wood would fade away.
            float polster=smoothstep(.34,.60,texture(feld,UV*4.+COLOR.g*7.).r+.25*(w-.1)-(liegt.x>0. ? .17 : 0.));
            weiss=max(weiss,polster*smoothstep(.12,.5,flach)*smoothstep(0.,.3,1.-fract(UV.y*4.))*mix(.92,.58,smoothstep(45.,120.,-VERTEX.z)));
            // Under it one still sees the twigs.
            schneelicht*=mix(.70,1.08,smoothstep(.02,.24,w));
        }
        c=mix(c*(1.-.2*nass),schneelicht,schnee*weiss);
        // From below a crown is not black: day shines through it, and leaves that hang down take it from the side.
        n+=VIEW_MATRIX[1].xyz*max(0.,.35-oben);
        // The candles on it, all together: no lamp could light it from everywhere at once.
        if (COLOR.a>.93 && COLOR.a<.97) EMISSION+=c*vec3(.34,.165,.03)*liegt.z*(.15+1.1*pow(fract(COLOR.g*13.7),2.));
        ROUGHNESS=.55;
    } else if (UV.x < -3.) {
        float r=length(UV+vec2(4.,0.));
        c=min(c,vec3(.74,.55,.33));
        c*=mix(1.-.33*smoothstep(.57,.98,sin(r*156.)),.24,smoothstep(.276,.31,r));
        c=mix(c*(1.-.36*nass),schneeton(),schnee*smoothstep(.35,.8,(INV_VIEW_MATRIX*vec4(n,0.)).y));
    } else {
        vec3 rinde=texture(borke,UV*vec2(2.,1.)).rgb;
        // Birch: white bark with dark bands across, brown and furrowed where it is not white yet or no more.
        float birke=smoothstep(.45,.95,c.r);
        vec3 braun=c*mix(vec3(dot(rinde,vec3(.33))),mix(vec3(.22),rinde,.72),.7)*1.9;
        if (birke>0.) {
            float ring=smoothstep(.60,.70,texture(feld,vec2(UV.x*.23,UV.y*1.7)).g);
            c=mix(braun,mix(c*.52,vec3(.05,.045,.04),ring)*(.72+.8*rinde.g),birke);
        } else c=braun;
        // Dark bark in the shade is brown and not black: grass and leaves around it throw some light back.
        EMISSION=c*vec3(.105,.10,.085)*tageslicht;
        ROUGHNESS=.12;
        float oben=(INV_VIEW_MATRIX*vec4(n,0.)).y;
        // On timber fresh from the axe it lies only in patches.
        float liegen=liegt.x>0. ? .75*smoothstep(.52,.66,texture(feld,UV*vec2(.31,.17)).r) : 1.;
        c=mix(c*(1.-.36*nass),schneeton(),schnee*liegen*smoothstep(.35,.8,oben));
    }
    NORMAL=n;
    FOG=vec4(max(ferne.rgb,vec3(0.)),clamp(ferne.a,0.,1.));
    ALBEDO=mond(c);
    ALPHA=a;
    BLATTRAND(.39,.27,UV*vec2(textureSize(blatt,0)))
    BELICHTE_LAUB
}
