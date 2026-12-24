shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_never;
global uniform vec2 wind;
global uniform float tageslicht;
global uniform float flocken;
global uniform float regen;
global uniform float jahresgang;
uniform int art;
varying vec4 farbe;
void vertex() {
    vec3 p=MODEL_MATRIX[3].xyz;
    float k=fract(float(INSTANCE_ID)*.61803);
    vec3 rechts=INV_VIEW_MATRIX[0].xyz;
    vec3 hoch=INV_VIEW_MATRIX[1].xyz;
    vec2 uv=UV-.5;
    if (art==0) {
        float schneit=step(regen,flocken);
        float b=INSTANCE_ID%3==0 ? 14. : 45.;
        vec3 flug=vec3(wind.x,-mix(13.,1.62,schneit),wind.y);
        vec3 aug=CAMERA_POSITION_WORLD-INV_VIEW_MATRIX[2].xyz*b*.45;
        p=mod(p+flug*TIME-aug,b)+aug-b*.5;
        p.xz+=schneit*.28*vec2(sin(TIME+p.z),cos(TIME+p.x));
        float d=distance(CAMERA_POSITION_WORLD,p);
        float r=mix(.0082+.004*k,.019+.009*k,schneit)*max(.28,d*.048);
        p+=rechts*uv.x*r*mix(1.,3.,schneit)+uv.y*mix(flug*.024,hoch*r*3.,schneit);
        farbe=vec4(mix(vec3(.6,.81,1.),vec3(1.),schneit),smoothstep(1.7,4.2,d)*mix(.29,.75,schneit));
    } else if (art==1) {
        float t=fract(TIME*(.14+.07*k)+k);
        p.y+=(1.-t)*6.7*MODEL_MATRIX[0].x;
        p.xz+=wind*t*2.+vec2(sin(9.*t+k),cos(12.*t-k))*.41;
        float a=t*13.+k*8.;
        vec2 q=mat2(vec2(cos(a),sin(a)),vec2(-sin(a),cos(a)))*uv;
        p+=rechts*q.x*.17+hoch*q.y*.083;
        farbe=vec4(.76,.19+.35*k,.019,smoothstep(.51,.6,jahresgang)*(1.-smoothstep(.69,.75,jahresgang)));
    } else {
        float t=clamp((MODEL_MATRIX[0].x-k*.38)*.86,0.,1.);
        p.y+=t*(.86+k);
        p.xz+=wind*t*.45;
        p+=(rechts*uv.x+hoch*uv.y)*(.24+t*1.86);
        farbe=vec4(.76,.5,.28,sin(t*3.14159)*.32);
    }
    POSITION=PROJECTION_MATRIX*VIEW_MATRIX*vec4(p,1.);
}
void fragment(){
    ALBEDO=farbe.rgb*mix(vec3(.079,.21,.4),vec3(1.),tageslicht);
    ALPHA=farbe.a*(1.-smoothstep(art==1 ? .33 : .04,.5,length(UV-.5)));
}
