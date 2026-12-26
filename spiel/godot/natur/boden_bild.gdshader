// The ground on a dry day from pictures painted beforehand, see bodenbild.rs: only light, clouds and haze are worked out here.
shader_type spatial;
#define TROCKEN
#define TAG
#define TAGBLIND
render_mode vertex_lighting,ambient_light_disabled,specular_disabled,diffuse_lambert;
#include "res://natur/fuge.gdshaderinc"
#include "wiese.gdshaderinc"
#include "res://natur/stand.gdshaderinc"
#include "res://natur/luftlicht.gdshaderinc"
// One picture lies within the other, all around the same middle, the finest first.
uniform sampler2DArray bodenbild : source_color, repeat_disable, filter_linear_mipmap_anisotropic;
uniform vec2 mitte;
uniform vec4 weiten;
varying float wolke;
void vertex(){
    wolke=wolkenschatten(UV);
}
void fragment(){
    AO=FUGE;
    SPECULAR=0.;
    ROUGHNESS=1.;
    FOG=dunstig(VERTEX,INV_VIEW_MATRIX,sonnenlicht);
    vec2 du=dFdx(UV), dv=dFdy(UV), p=UV-mitte;
    float r=2.*max(abs(p.x),abs(p.y));
    int i=r<weiten.x ? 0 : r<weiten.y ? 1 : 2;
    float s=1./weiten[i];
    vec3 c=textureGrad(bodenbild,vec3(p*s+.5,float(i)),du*s,dv*s).rgb;
    // The outer seam of each fades into the next.
    float saum=smoothstep(.88,.99,r*s);
    if (saum>0. && i<2) {
        s=1./weiten[i+1];
        c=mix(c,textureGrad(bodenbild,vec3(p*s+.5,float(i+1)),du*s,dv*s).rgb,saum);
    }
    ALBEDO=mond(geschaut(c*wolke,UV));
    HIMMELSGABE
}
