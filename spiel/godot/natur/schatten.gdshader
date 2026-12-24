shader_type spatial;
render_mode unshaded, cull_disabled;
global uniform vec3 sonnenlicht;
global uniform vec2 wind;
uniform sampler2D reisig : filter_linear_mipmap,repeat_disable;

void vertex() {
    // Project the ellipsoid onto one card perpendicular to the light.
    if (UV.x>=0.) {
        vec3 oben=MODEL_MATRIX[1].xyz;
        vec3 achse=normalize(oben);
        vec3 quer=cross(achse,sonnenlicht);
        quer=dot(quer,quer)<.00001 ? normalize(MODEL_MATRIX[0].xyz) : normalize(quer);
        vec3 hoch=cross(sonnenlicht,quer);
        float b=length(MODEL_MATRIX[0].xyz)*abs(VERTEX.x);
        float h=length(oben)*VERTEX.y*.657;
        float k=dot(achse,sonnenlicht);
        float r=sqrt(mix(h*h,b*b,k*k));
        vec3 mitte=MODEL_MATRIX[3].xyz+oben*VERTEX.y;
        vec2 st=UV*2.-1.;
        vec3 ort=mitte+quer*st.x*b+hoch*st.y*r;
        float a=TIME*1.61+dot(mitte.xz,vec2(.42,.27));
        ort.xz+=wind*(sin(a)+.32*sin(a*2.77))*.074;
        POSITION=PROJECTION_MATRIX*VIEW_MATRIX*vec4(ort,1.);
        float d=dot(mitte.xz,vec2(.361,.713));
        UV=.5+mat2(vec2(cos(d),sin(d)),vec2(-sin(d),cos(d)))*st*.5;
    } else {
        POSITION=PROJECTION_MATRIX*MODELVIEW_MATRIX*vec4(VERTEX,1.);
        UV=vec2(.5);
    }
}
void fragment(){
    // Rotated UVs must not stretch border texels or reach the noise tile.
    vec2 d=UV-.5;
    ALPHA=texture(reisig,UV).a*step(dot(d,d),.25);
    ALPHA_SCISSOR_THRESHOLD=.49;
}
