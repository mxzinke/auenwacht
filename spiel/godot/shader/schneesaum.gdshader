shader_type spatial;
render_mode cull_disabled;
#include "res://natur/fuge.gdshaderinc"
#include "res://natur/schnee.gdshaderinc"
global uniform float flocken;

#include "res://natur/luftlicht.gdshaderinc"
// The texture layers of the houses.
uniform sampler2DArray bild : source_color, filter_linear_mipmap_anisotropic, repeat_enable;

void vertex() {
    // UV and UV2.x: the place under the tiles where this corner hangs. COLOR.a: which way the roof looks there.
    // It lies where the roof beside it is white (haus.gdshader), a little longer, and shrinks under the tiles where that is bare.
    // Both have gone through `rohnetz`: plaster takes half its uv, and what lies under a roof the lower half of the alpha.
    vec3 fuss=vec3(UV.x*2.,UV2.x,UV.y*2.);
    float a=((COLOR.a<.475 ? COLOR.a/.45 : COLOR.a*2.-1.)-.5)*TAU;
    vec3 n=normalize((MODEL_MATRIX*vec4(cos(a),0.,sin(a),0.)).xyz)*.68;
    float luv=clamp(.5-dot(n.xz,vec2(.62,.94)),0.,1.);
    float fleck=textureLod(bild,vec3(fuss.xz*.052+fuss.y*.06,2.),2.).r;
    float drift=textureLod(bild,vec3(fuss.xz*.19,2.),2.).r;
    // Where even a full cover has slid off (`halt` there), it took the edge along.
    float da=smoothstep(HALT,HALT+.05,.62*fleck+.28*drift+.14*luv+.03+.15*flocken);
    if (schnee<.98) {
        float weit=-(MODELVIEW_MATRIX*vec4(fuss,1.)).z;
        float fern=smoothstep(26.,75.,weit);
        float sitz=.015+.17*luv+mix(.50,.60,fern)*fleck+mix(.21,.18,fern)*drift;
        sitz=mix(sitz,.30*luv+.50*textureLod(bild,vec3(fuss.xz*.014,2.),2.).r+.05*drift,smoothstep(40.,95.,weit));
        float liegt=smoothstep(1.-schnee*1.2-.05,1.-schnee*1.2+.09,sitz);
        da*=max(liegt*(.55+.45*schnee),smoothstep(.72,.98,schnee));
    }
    VERTEX=mix(fuss,VERTEX,da);
}
void fragment() {
    AO=FUGE;
    if(!FRONT_FACING) NORMAL=-NORMAL;
    float eis=1.-smoothstep(.48,.57,COLOR.r);
    // The same white as on the roof above it.
    vec3 weiss=schneeton()*1.3*mix(vec3(1.48,1.38,1.22),vec3(1.),smoothstep(.42,.76,schnee));
    ALBEDO=COLOR.rgb*mix(weiss,vec3(mix(.88,.64,tageslicht)),eis);
    ROUGHNESS=mix(.82,.19,eis);
    SPECULAR=.31+.44*eis;
    float saum=clamp(1.-abs(dot(NORMAL,VIEW)),0.,1.);
    EMISSION=eis*vec3(.044,.094,.17)*saum*saum;
    HIMMELSLICHT
    SPIEGELLICHT
}
