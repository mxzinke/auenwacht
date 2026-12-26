shader_type spatial;
render_mode cull_disabled;
stencil_mode write,1;
#include "res://natur/fuge.gdshaderinc"
global uniform float schnee;
global uniform float tageslicht;

#include "res://natur/luftlicht.gdshaderinc"
// The texture layers of the houses.
uniform sampler2DArray bild : source_color, filter_linear_mipmap_anisotropic, repeat_enable;

void vertex() {
    // UV and UV2.x: the place under the tiles where this corner hangs. COLOR.a: which way the roof looks there.
    // It lies where the roof beside it is white (haus.gdshader), a little longer, and shrinks under the tiles where that is bare.
    if (schnee<.98) {
        vec3 fuss=vec3(UV.x,UV2.x,UV.y);
        float a=(COLOR.a-.5)*TAU;
        vec3 n=normalize((MODEL_MATRIX*vec4(cos(a),0.,sin(a),0.)).xyz)*.68;
        float luv=clamp(.5-dot(n.xz,vec2(.62,.94)),0.,1.);
        float weit=-(MODELVIEW_MATRIX*vec4(fuss,1.)).z;
        float fern=smoothstep(26.,75.,weit);
        float drift=textureLod(bild,vec3(fuss.xz*.19,2.),2.).r;
        float sitz=.015+.17*luv+mix(.50,.60,fern)*textureLod(bild,vec3(fuss.xz*.052+fuss.y*.06,2.),2.).r+mix(.21,.18,fern)*drift;
        sitz=mix(sitz,.30*luv+.50*textureLod(bild,vec3(fuss.xz*.014,2.),2.).r+.05*drift,smoothstep(40.,95.,weit));
        float da=smoothstep(1.-schnee*1.2-.05,1.-schnee*1.2+.09,sitz);
        da=max(da*(.55+.45*schnee),smoothstep(.72,.98,schnee));
        VERTEX=mix(fuss,VERTEX,da);
    }
}
void fragment() {
    AO=FUGE;
    if(!FRONT_FACING) NORMAL=-NORMAL;
    float eis=1.-smoothstep(.48,.57,COLOR.r);
    ALBEDO=COLOR.rgb*(.82+.18*schnee)*mix(.88,.64,tageslicht);
    ROUGHNESS=mix(.82,.19,eis);
    SPECULAR=.31+.44*eis;
    float saum=clamp(1.-abs(dot(NORMAL,VIEW)),0.,1.);
    EMISSION=eis*vec3(.044,.094,.17)*saum*saum;
    IRRADIANCE=himmelslicht(mat3(INV_VIEW_MATRIX)*NORMAL);
    RADIANCE=himmelslicht(mat3(INV_VIEW_MATRIX)*reflect(-VIEW,NORMAL));
}
