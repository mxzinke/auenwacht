// The bow across from a low sun, while the last drops still fall over there. It stands in the air as far off as the rim of the wood:
// whatever is nearer hides its feet.
shader_type spatial;
render_mode unshaded, blend_add, cull_disabled, depth_draw_never, fog_disabled, shadows_disabled;
global uniform vec3 sonnenlicht;
uniform float kraft = 0.;
const float FERN = 135.;
const float ENG = .63, WEIT = .97;
void vertex() {
    // x goes once around, y from the inner rim to the outer.
    vec3 hin=-sonnenlicht;
    vec3 quer=normalize(cross(hin,vec3(.01,1.,.02))), hoch=cross(quer,hin);
    float r=mix(ENG,WEIT,VERTEX.y);
    vec3 p=CAMERA_POSITION_WORLD+FERN*(hin*cos(r)+(quer*cos(VERTEX.x)+hoch*sin(VERTEX.x))*sin(r));
    UV=vec2(VERTEX.x,r);
    POSITION=PROJECTION_MATRIX*VIEW_MATRIX*vec4(p,1.);
}
vec3 farben(float t) {
    // Violet inside, red outside, each band soft in the next.
    vec3 c=vec3(1.,.10,.04)*exp(-pow((t-.90)*7.,2.))+vec3(1.,.62,.06)*exp(-pow((t-.70)*7.,2.))+vec3(.16,.95,.20)*exp(-pow((t-.50)*6.5,2.))
        +vec3(.08,.42,1.)*exp(-pow((t-.30)*6.5,2.))+vec3(.42,.12,.90)*exp(-pow((t-.13)*7.5,2.));
    return c;
}
void fragment() {
    float r=UV.y;
    vec3 c=farben((r-.686)/.064);
    // The second one is weak and turned about.
    c+=farben((.930-r)/.075)*.20;
    // Within the bow the air is brighter.
    c+=vec3(.10,.11,.12)*smoothstep(ENG,.69,r)*smoothstep(.71,.69,r);
    // Never the same all the way round.
    ALBEDO=c*kraft*(.72+.28*sin(UV.x*3.+1.))*.30;
}
