shader_type spatial;
render_mode cull_disabled,vertex_lighting,ambient_light_disabled,specular_disabled;
#include "res://natur/fuge.gdshaderinc"
// Hides, wool and feathers. Alpha of the paint tells the coat from the markings: each beast dyes both its own way.
uniform sampler2D tuch : source_color, filter_linear_mipmap_anisotropic, repeat_disable;
uniform sampler2D relief : hint_normal, filter_linear_mipmap_anisotropic, repeat_disable;
#include "res://natur/stand.gdshaderinc"
instance uniform vec3 fell = vec3(1.);
instance uniform vec3 zeichnung = vec3(1.);
instance uniform float wer = 0.;
// How far the coat stands off, in metres: a sheep before and after the shears.
instance uniform float wolle = 0.;
// Patches: how much of the hide is white, 0 leaves the mask of the paint as it is.
instance uniform float scheck = 0.;
varying float lid;

#include "res://natur/sonne.gdshaderinc"
void vertex() {
    // Beasts blink slowly, each at its own time.
    float t=TIME+wer*5.17;
    float f=mod(t,3.7+2.3*fract(wer*.618));
    lid=1.-smoothstep(.02,.11,abs(f-.13));
    if (wolle!=0. && COLOR.a>=.5) VERTEX+=NORMAL*wolle*textureLod(tuch,UV,3.).a;
    SONNENWAERTS
}

void fragment() {
    SEITE
    AO=FUGE;
    vec4 b=texture(tuch,UV);
    vec3 c=b.rgb*mix(zeichnung,fell,scheck>0.?smoothstep(scheck,scheck+.1,b.a):b.a);
    vec2 haar=texture(relief,UV).rg;
    ROUGHNESS=1.;
    SPECULAR=0.;
    vec3 n=mat3(INV_VIEW_MATRIX)*NORMAL;
    float rand=clamp(1.-abs(dot(NORMAL,VIEW)),0.,1.);
    if (COLOR.a<.5) {
        // An eye: the lid comes down over it, and it mirrors the sky.
        float hoch=(COLOR.r-.5)*4.;
        float zu=step(1.15-2.3*lid,hoch);
        vec3 r=mat3(INV_VIEW_MATRIX)*reflect(-VIEW,NORMAL);
        float himmel=smoothstep(.1,.8,r.y)*.10+pow(clamp(dot(r,sonnenlicht),0.,1.),60.)*.9;
        c=mix(b.rgb+himmel*mix(vec3(.35,.45,.6),vec3(1.),tageslicht),vec3(.09,.055,.04),zu);
        haar=vec2(.5);
        EMISSION=b.rgb*.12*(1.-zu)*mix(.25,1.,tageslicht);
    } else {
        // Wet hair lies dark.
        c*=mix(1.,.74,nass*(.55+.45*n.y));
        // The outermost hairs catch the light.
        float sonne=clamp(dot(n,sonnenlicht)*.5+.6,0.,1.);
        c*=1.+.42*rand*rand*sonne;
        EMISSION=c*vec3(.13,.095,.06)*sonne*mix(.15,1.,tageslicht);
        if (tageslicht<1.) {
            float mond=smoothstep(-.33,.81,dot(n,sonnenlicht));
            float oben=smoothstep(-.4,.74,n.y);
            c=mix(c,c*(1.12+.3*oben)+vec3(.09,.15,.2)*rand*rand*(.29+.71*mond)+.018*oben,1.-tageslicht);
        }
    }
    ALBEDO=c;
    NORMAL=erhaben(NORMAL,TANGENT,BINORMAL,haar,1.);
    BELICHTE
}
