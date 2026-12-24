shader_type spatial;
render_mode world_vertex_coords, cull_disabled, specular_disabled, diffuse_lambert_wrap;
#include "baum.gdshaderinc"
global uniform float nass;
void fragment() {
    vec3 c=COLOR.rgb;
    float a=1.;
    vec3 n=FRONT_FACING ? NORMAL : -NORMAL;
    ROUGHNESS=0.;
    if (UV.x>1.) {
        vec4 f=trieb(UV,c);
        EMISSION=mond(f.rgb)*einfall;
        c=vec3(0.);
        a=f.a;
    } else if (UV.x>0.) {
        vec4 f=texture(blatt,UV,-.6);
        // The card's own light and shade, softened so that the round crown leads.
        float w=dot(f.rgb,vec3(.33));
        vec3 blattlicht=mix(vec3(.31),f.rgb,.78)*3.0;
        c*=blattlicht;
        if (bluete>0.) {
            float blume=smoothstep(.10,.50,texture(streu,UV*3.1).r);
            c=mix(c,vec3(.80,.60,.58)*(.55+.9*w),bluete*blume*.85);
        }
        a=f.a;
        // Sun behind the leaves lights them up.
        float gegen=max(0.,dot(-VIEW,mat3(VIEW_MATRIX)*sonnenlicht));
        EMISSION=c*durch*(vec3(.62,.50,.12)*gegen*gegen+vec3(.045,.050,.035))*tageslicht*(1.-.5*schnee);
        float oben=(INV_VIEW_MATRIX*vec4(n,0.)).y;
        c=mix(c*(1.-.2*nass),vec3(.80,.85,.92),schnee*smoothstep(.05,.75,oben)*smoothstep(.10,.42,w)*.95);
        ROUGHNESS=.55;
    } else if (UV.x < -3.) {
        float r=length(UV+vec2(4.,0.));
        c*=mix(1.-.33*smoothstep(.57,.98,sin(r*156.)),.24,smoothstep(.276,.31,r));
    } else {
        vec3 rinde=texture(borke,UV*vec2(2.,1.)).rgb;
        // Birch: white bark with dark bands across.
        if (c.r>.80) {
            float ring=smoothstep(.60,.70,texture(feld,vec2(UV.x*.23,UV.y*1.7)).g);
            c=mix(c*.52,vec3(.05,.045,.04),ring)*(.72+.8*rinde.g);
        } else c*=rinde*1.9;
        float oben=(INV_VIEW_MATRIX*vec4(n,0.)).y;
        c=mix(c,vec3(.80,.85,.92),schnee*smoothstep(.35,.8,oben));
    }
    NORMAL=n;
    ALBEDO=mond(c);
    ALPHA=a*maske(FRAGCOORD.xy);
    ALPHA_SCISSOR_THRESHOLD=.39;
}
