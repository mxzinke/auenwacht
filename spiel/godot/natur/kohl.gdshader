shader_type spatial;
render_mode world_vertex_coords,cull_disabled,vertex_lighting,ambient_light_disabled,specular_disabled,alpha_to_coverage;
#include "rand.gdshaderinc"
#include "wiese.gdshaderinc"
// Light from the windows, as it falls on the ground.
uniform sampler2D lichtkarte : filter_linear,repeat_disable;
uniform sampler2D blatt : source_color,filter_linear_mipmap;
uniform sampler2D erde : source_color,filter_linear_mipmap_anisotropic,repeat_enable;
uniform sampler2D wiese : source_color,filter_linear_mipmap_anisotropic,repeat_enable;
// How round the mounds take the light; the ploughed field is all ridges and clods.
uniform float erdrund=.25;
// What share of the bed rises at once behind the spade.
uniform float kante=.10;
// Growth, how much is cut, how much is dug.
instance uniform vec3 stand=vec3(1.,0.,1.);
varying float fenster;
varying vec3 ort;

#include "res://natur/sonne.gdshaderinc"
void vertex(){
    vec3 fuss=MODEL_MATRIX[3].xyz;
    float wurf=INSTANCE_CUSTOM.y;
    vec3 p=VERTEX-fuss;
    float grab=smoothstep(.0,kante,stand.z-INSTANCE_CUSTOM.x*(1.-kante));
    if (COLOR.a<.5) {
        p*=vec3(.4+.6*grab,grab,.4+.6*grab);
        p.y-=(1.-grab)*.08;
    } else {
        // One head after the other, but not in a row.
        float da=1.-smoothstep(.0,.08,stand.y*1.08-INSTANCE_CUSTOM.z);
        float k=stand.x*grab*(.82+.34*wurf);
        // The head swells late, and the knife takes it. The wreath of leaves stays, falls flat and fades.
        if (UV2.x>.5) k*=mix(.45,1.,smoothstep(.40,.95,stand.x))*da;
        else {
            p.y*=mix(.35,1.,da);
            p.xz*=mix(.86,1.,da);
            COLOR.rgb*=mix(vec3(.80,.66,.42),vec3(1.),da);
        }
        p*=k;
        p.y+=.06;
        p.xz+=brise(fuss.xz)*.012*sin(TIME*2.3+wurf*6.3)*p.y*8.*k;
        COLOR.rgb*=.86+.26*wurf;
    }
    VERTEX=fuss+p;
    // The cover lies as high on the ridges of the field as between them.
    if (erdrund<.5) VERTEX.y-=schnee*.05;
    ort=VERTEX;
    fenster=tageslicht<1. ? textureLod(lichtkarte,VERTEX.xz/256.+.5,0.).r : 0.;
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
        c*=f*f*vec3(1.1,1.15,1.35)+f*vec3(.30,.40,.32);
    } else {
        // The same crumbly soil and the same rime as on the ground around it, or it lies there like a lid.
        vec4 krume=texture(erde,(ort.xz+ort.y*vec2(1.1,.8))*.47);
        vec4 fleck=texture(feld,ort.xz*.061);
        c*=(.55+.95*krume.a)*(.8+.4*fleck.g)*(.30+1.55*krume.g);
        float halme=texture(wiese,ort.xz*.148).a;
        weiss=.8*smoothstep(.36,.80,schnee*.80+(halme-.45)*1.05+(krume.a-.5)*.4+(fleck.g-.5)*.45);
        weiss=mix(weiss,1.,smoothstep(.62,.97,schnee))*step(.001,schnee);
        // It crumbles away into the ground, no rim.
        ALPHA=1.-smoothstep(.62,.98,UV.x+(krume.a-.5)*.9+(halme-.5)*.5);
        rund=erdrund;
    }
    // The sheet is wider than the leaf painted on it.
    BLATTRAND(.38,.26,UV*vec2(textureSize(blatt,0)))
    NORMAL=normalize(mix(mat3(VIEW_MATRIX)*vec3(0.,1.,0.),FRONT_FACING ? NORMAL : -NORMAL,rund));
    ALBEDO=mond(mix(c,schneeton(),weiss));
    if (tageslicht<1.) EMISSION=fensterlicht(fenster,c);
    BELICHTE_LAUB
}
