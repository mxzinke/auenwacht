shader_type spatial;
render_mode unshaded, blend_add, depth_draw_never, cull_disabled, shadows_disabled;
instance uniform float fortschritt = 1.0;
instance uniform float licht : instance_index(2) = 0.0;
global uniform float gluehen;

void vertex() {
    if (gluehen < .5 || licht < .01 || UV2.x > fortschritt + .0005) VERTEX = vec3(0.);
}

void fragment() {
    float r = dot(UV,UV);
    float saum = max(0.,1.-r);
    // Let the dark leading show through the glow.
    float schein = mix(.126*smoothstep(.018,.19,r),.72*exp(-5.*r),UV2.y);
    ALBEDO = vec3(1.,.232,.026);
    ALPHA = schein*saum*saum*saum*licht;
}
