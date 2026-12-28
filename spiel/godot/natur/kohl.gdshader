shader_type spatial;
render_mode world_vertex_coords,cull_disabled,vertex_lighting,ambient_light_disabled,specular_disabled,alpha_to_coverage;
#include "rand.gdshaderinc"
#include "wiese.gdshaderinc"
#include "krume.gdshaderinc"
// Light from the windows, as it falls on the ground.
uniform sampler2D lichtkarte : filter_linear,repeat_disable;
uniform sampler2D blatt : source_color,filter_linear_mipmap;
// Growth, how much is cut, how much is dug. The last is for the plants of ranke.gdshader.
instance uniform vec4 stand=vec4(1.,0.,1.,1.);
varying float welk;
varying float fenster;
varying vec3 ort;

#include "res://natur/sonne.gdshaderinc"
void vertex(){
    vec3 fuss=MODEL_MATRIX[3].xyz;
    float wurf=INSTANCE_CUSTOM.y;
    vec3 p=VERTEX-fuss;
    float grab=smoothstep(.0,.10,stand.z-INSTANCE_CUSTOM.x*.9);
    if (COLOR.a<.5) {
        // Snow fills the furrows, no mound shows through it.
        grab*=1.-smoothstep(.45,.80,schnee);
        p*=vec3(.3+.4*grab,grab,.3+.4*grab);
        p.y-=(1.-grab)*.08;
    } else {
        // One head after the other, but not in a row.
        welk=smoothstep(.0,.08,stand.y*1.08-INSTANCE_CUSTOM.z);
        float k=stand.x*grab*(.82+.34*wurf);
        // The head swells late, and the knife takes it. The wreath of leaves stays, falls flat, goes yellow and rots.
        if (COLOR.a>.9) k*=mix(.45,1.,smoothstep(.40,.95,stand.x))*(1.-welk);
        else {
            p.y*=mix(1.,.35,welk);
            p.xz*=mix(1.,.86,welk);
        }
        p*=k;
        p.y+=k>0. ? .04 : -.2;
        p.xz+=brise(fuss.xz)*.012*sin(TIME*2.3+wurf*6.3)*p.y*8.*k;
        COLOR.rgb*=.86+.26*wurf;
    }
    VERTEX=fuss+p;
    VERTEX.y-=schnee*.05;
    ort=VERTEX;
    fenster=tageslicht<1. ? textureLod(lichtkarte,FEINORT(VERTEX.xz,seite_bei(VERTEX.xz)),0.).r : 0.;
    COLOR.rgb*=wolkenschatten(fuss.xz)*(1.-.22*nass);
    SONNENWAERTS_WELT
}
void fragment(){
    SEITE
    SPECULAR=0.;
    ROUGHNESS=.9;
    vec3 c=COLOR.rgb;
    float weiss=schnee*.7;
    float rund=.55;
    if (COLOR.a>.5) {
        vec4 b=texture(blatt,UV);
        vec3 f=b.rgb;
        ALPHA=b.a;
        // Cabbage is blue green with pale ribs, not mint.
        c*=f*f*vec3(.85,.72,1.05)+f*vec3(.20,.22,.24);
        c=mix(c,vec3(.33,.26,.075)*(.3+1.5*f.g),welk*.75);
    } else {
        vec3 k=krumig(ort,vec2(1.1,.8));
        c*=k.x;
        weiss=k.y;
        // It crumbles away into the ground, no rim.
        ALPHA=1.-smoothstep(.62,.98,UV.x+k.z);
        rund=.25;
    }
    // The sheet is wider than the leaf painted on it.
    BLATTRAND(.38,.26,UV*vec2(textureSize(blatt,0)))
    NORMAL=normalize(mix(mat3(VIEW_MATRIX)*vec3(0.,1.,0.),FRONT_FACING ? NORMAL : -NORMAL,rund));
    ALBEDO=mond(mix(c,schneeton(),weiss));
    if (tageslicht<1.) EMISSION=fensterlicht(fenster,c);
    BELICHTE_LAUB
}
