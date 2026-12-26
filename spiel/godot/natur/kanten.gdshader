// Light on the edges that stand out, shade in the joints: what a painter adds last.
shader_type spatial;
render_mode unshaded,blend_mul,depth_test_inverted,depth_draw_never,cull_disabled,shadows_disabled,fog_disabled;
#include "res://natur/vorab.gdshaderinc"
#ifdef NORMALEN
global uniform sampler2D vorabnormalen : filter_linear,repeat_disable;
// The sign of the roughness tells Godot what moves.
vec4 lage(vec2 uv){
    vec4 n=textureLod(vorabnormalen,uv,0.);
    return vec4(n.xyz,min(n.a,1.-n.a)*255./127.);
}
#else
uniform sampler2D normalen : hint_normal_roughness_texture,filter_linear,repeat_disable;
vec4 lage(vec2 uv){
    return textureLod(normalen,uv,0.);
}
#endif
global uniform float tageslicht;
global uniform vec3 sonnenlicht;
global uniform float schnee;
uniform float licht=1.;
uniform float fuge=.45;
uniform float mondlicht=1.9;
void vertex(){
    // It stands where the edges have faded out. Whatever lies further away the chip leaves out by itself.
    vec4 fern=PROJECTION_MATRIX*vec4(0.,0.,-105.,1.);
    POSITION=vec4(VERTEX.xy,fern.z/fern.w,1.);
}
float weit(vec2 uv,mat4 zurueck){
    // The two rows of the matrix that matter for the depth.
    vec2 p=mat2(zurueck[2].zw,zurueck[3].zw)*vec2(textureLod(tiefen,uv,0.).r,1.);
    return -p.x/p.y;
}
vec3 normal(vec2 uv){
    return normalize(lage(uv).xyz*2.-1.);
}
void fragment(){
    vec4 hier=lage(SCREEN_UV);
    // Leaves, grass and ground say with their roughness that they have no edges.
    if (hier.a<.02 || hier.a>.992) discard;
    float d=weit(SCREEN_UV,INV_PROJECTION_MATRIX);
    float nah=1.-smoothstep(38.,105.,d);
    if (nah<=0.) discard;
    vec2 px=max(1.,VIEWPORT_SIZE.y/1100.)*mix(1.5,1.,smoothstep(12.,45.,d))/VIEWPORT_SIZE;
    vec2 r=SCREEN_UV+vec2(px.x,0.), l=SCREEN_UV-vec2(px.x,0.);
    vec2 o=SCREEN_UV-vec2(0.,px.y), u=SCREEN_UV+vec2(0.,px.y);
    // Fine and broad together: a thin line with a soft seam.
    vec2 b=px*2.6;
    float krumm=.62*((normal(r).x-normal(l).x)+(normal(o).y-normal(u).y))
        +.38*((normal(SCREEN_UV+vec2(b.x,0.)).x-normal(SCREEN_UV-vec2(b.x,0.)).x)+(normal(SCREEN_UV-vec2(0.,b.y)).y-normal(SCREEN_UV+vec2(0.,b.y)).y));
    // Most points lie on something flat. They are done here, before the depths are asked: up to .10 the light below would
    // change by less than a hundredth, and what is not written costs nothing.
    if (abs(krumm)<=.10) discard;
    // Only within one body, never across an outline.
    vec4 t=vec4(weit(r,INV_PROJECTION_MATRIX),weit(l,INV_PROJECTION_MATRIX),weit(o,INV_PROJECTION_MATRIX),weit(u,INV_PROJECTION_MATRIX));
    float sprung=max(abs(t.x+t.y-2.*d),abs(t.z+t.w-2.*d));
    float ganz=1.-smoothstep(.006*d+.02,.012*d+.10,sprung);
    float vor=smoothstep(.06,.90,krumm);
    float tief=smoothstep(.06,.90,-krumm);
    vec3 n=mat3(INV_VIEW_MATRIX)*normalize(hier.xyz*2.-1.);
    // Edges that look up or to the light catch most.
    float hin=.35+.40*clamp(n.y*.5+.5,0.,1.)+.45*max(dot(n,sonnenlicht),0.);
    // Under snow all edges are round and no brighter than the white beside them.
    float decke=schnee*smoothstep(.15,.55,n.y);
    vor*=1.-.92*decke;
    tief*=1.-.45*decke;
    vec3 ton=mix(vec3(.80,1.,1.32)*mondlicht,vec3(1.06,1.,.88)*licht,tageslicht);
    ALBEDO=max(vec3(0.),vec3(1.)+(vor*hin*ton-tief*fuge)*nah*ganz);
}
