shader_type spatial;
render_mode cull_disabled;
global uniform float schnee;
global uniform float tageslicht;

void fragment() {
    if(!FRONT_FACING) NORMAL=-NORMAL;
    float eis=1.-smoothstep(.48,.57,COLOR.r);
    ALBEDO=COLOR.rgb*(.82+.18*schnee)*mix(.88,.64,tageslicht);
    ROUGHNESS=mix(.82,.19,eis);
    SPECULAR=.31+.44*eis;
    float saum=clamp(1.-abs(dot(NORMAL,VIEW)),0.,1.);
    EMISSION=eis*vec3(.044,.094,.17)*saum*saum;
}
