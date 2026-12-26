shader_type spatial;
render_mode unshaded, blend_add, depth_draw_never, cull_disabled, shadows_disabled;
global uniform float gluehen;
// One instance per window or lantern, see schein.rs: lantern, light, how far it is seen.
varying flat vec2 art;

void vertex() {
    art = INSTANCE_CUSTOM.xy;
    if (gluehen < .5 || distance(CAMERA_POSITION_WORLD, MODEL_MATRIX[3].xyz) > INSTANCE_CUSTOM.z) VERTEX = vec3(0.);
}

void fragment() {
    vec2 p = UV*2.-1.;
    float r = dot(p,p);
    float saum = max(0.,1.-r);
    // Let the dark leading show through the glow.
    float schein = mix(.126*smoothstep(.018,.19,r),.72*exp(-5.*r),art.x);
    ALBEDO = vec3(1.,.232,.026);
    ALPHA = schein*saum*saum*saum*art.y;
}
