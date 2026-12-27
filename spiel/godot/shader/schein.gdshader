shader_type spatial;
render_mode unshaded, blend_add, depth_draw_never, cull_disabled, shadows_disabled;
global uniform float gluehen;
// One instance per window or lantern, see schein.rs: lantern, light, how far it is seen.
varying flat vec2 art;
// Close by one sees the flame itself and hardly any glow round it.
varying flat float dicht;

void vertex() {
    art = INSTANCE_CUSTOM.xy;
    dicht = 0.;
    if (gluehen < .5 || distance(CAMERA_POSITION_WORLD, MODEL_MATRIX[3].xyz) > INSTANCE_CUSTOM.z) VERTEX = vec3(0.);
    if (art.x > .5) {
        // A lantern shines to all sides: its glow faces the eye and stands behind the iron of its near side.
        vec3 m = (VIEW_MATRIX*vec4(MODEL_MATRIX[3].xyz,1.)).xyz;
        float r = length(MODEL_MATRIX[1].xyz);
        dicht = mix(.38,.95,smoothstep(3.,16.,-m.z));
        m += vec3(VERTEX.xy*r,0.);
        POSITION = PROJECTION_MATRIX*vec4(m,1.);
    }
}

void fragment() {
    vec2 p = UV*2.-1.;
    float r = dot(p,p);
    float saum = max(0.,1.-r);
    // Let the dark leading show through the glow.
    float schein = mix(.126*smoothstep(.018,.19,r),dicht*exp(-5.*r),art.x);
    ALBEDO = mix(vec3(1.,.232,.026),vec3(1.,.4,.1),art.x);
    ALPHA = schein*saum*saum*saum*art.y;
}
