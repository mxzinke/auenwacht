shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_never;
global uniform float tageslicht;
uniform sampler2D wolke : filter_linear_mipmap, repeat_disable;
varying vec4 dunst;

void vertex() {
    float a = INSTANCE_CUSTOM.x;
    float alter = INSTANCE_CUSTOM.y;
    vec2 p = mat2(vec2(cos(a),sin(a)),vec2(-sin(a),cos(a))) * VERTEX.xy;
    vec3 mitte = (VIEW_MATRIX * MODEL_MATRIX[3]).xyz;
    POSITION = PROJECTION_MATRIX * vec4(mitte + vec3(p * length(MODEL_MATRIX[0].xyz),0.),1.);
    float glut = 1.-smoothstep(.02,.23,alter);
    vec3 nacht = mix(vec3(.036,.054,.076),vec3(.195,.096,.050),glut);
    vec3 farbe = mix(nacht, COLOR.rgb * .84, tageslicht);
    dunst = vec4(farbe, COLOR.a * mix(.69,1.,tageslicht) * smoothstep(4.,17.,length(mitte)));
}
void fragment() {
    ALBEDO = dunst.rgb;
    ALPHA = dunst.a * texture(wolke,UV).a;
}
