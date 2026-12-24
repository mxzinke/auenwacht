shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_never;
void fragment() {
    vec2 d=UV*2.-1.;
    float t=max(0.,1.-dot(d,d));
    ALBEDO=vec3(.017,.012,.014);
    ALPHA=.58*t*t;
}
