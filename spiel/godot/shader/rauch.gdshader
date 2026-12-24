shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_never;
global uniform float tageslicht;
global uniform vec2 wind;
global uniform vec3 sonnenlicht;
uniform sampler2D wolke : filter_linear_mipmap, repeat_disable;
varying vec4 dunst;

void vertex() {
    float a = INSTANCE_CUSTOM.x;
    float alter = INSTANCE_CUSTOM.y;
    vec2 p = mat2(vec2(cos(a),sin(a)),vec2(-sin(a),cos(a))) * VERTEX.xy;
    vec3 ort=MODEL_MATRIX[3].xyz;
    ort.xz+=wind*(5.6*alter*alter+.75*alter);
    ort.xz+=vec2(sin(ort.y*2.+TIME),cos(ort.y*1.7+TIME))*.19*alter;
    vec3 mitte = (VIEW_MATRIX * vec4(ort,1.)).xyz;
    POSITION = PROJECTION_MATRIX * vec4(mitte + vec3(p * length(MODEL_MATRIX[0].xyz),0.),1.);
    float glut = 1.-smoothstep(.02,.23,alter);
    vec3 nacht = mix(vec3(.036,.054,.076),vec3(.195,.096,.050),glut);
    vec3 farbe = mix(nacht, COLOR.rgb * .84, tageslicht);
    float abend=(1.-smoothstep(.15,.55,sonnenlicht.y))*tageslicht;
    float gegen=max(dot(sonnenlicht,-INV_VIEW_MATRIX[2].xyz),0.);
    farbe=mix(farbe,vec3(2.16,1.19,.46),abend*(.24+.75*gegen*gegen));
    dunst = vec4(farbe, COLOR.a * mix(.69,1.+.44*abend,tageslicht) * smoothstep(4.,17.,length(mitte)));
}
void fragment() {
    ALBEDO = dunst.rgb;
    ALPHA = dunst.a * texture(wolke,UV).a;
}
