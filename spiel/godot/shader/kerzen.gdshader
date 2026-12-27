shader_type spatial;
render_mode unshaded, blend_add, depth_draw_never, cull_disabled, shadows_disabled;
// All candles of the tree in one mesh: every quad sits on its wick and turns to the eye, see festplatz.rs.
instance uniform float fortschritt = 1.0;
instance uniform float licht : instance_index(2) = 0.0;
global uniform vec2 wind;
varying flat float los;
// How far it has caught, and which way the wind lays it over.
varying flat float brennt;
varying flat float neigt;

void vertex() {
    los = fract(UV2.y);
    vec3 m = (VIEW_MATRIX*MODEL_MATRIX*vec4(VERTEX,1.)).xyz;
    // Far off a flame would be smaller than a pixel, but one still sees its light.
    float r = .17*max(1.,-m.z*.028);
    // One after the other is lit.
    brennt = smoothstep(0.,.1,licht-.01-.88*fract(los*7.3));
    if (brennt<=0. || UV2.x>fortschritt+.0005) r = 0.;
    float weht = length(wind);
    neigt = clamp(dot(VIEW_MATRIX[0].xz,wind),-2.4,2.4)*(.10+.05*sin(TIME*3.7+los*40.)*min(weht,2.));
    // A little towards the eye, so that no needle cuts through it.
    m += normalize(-m)*.09+vec3(UV.x*r,UV.y*r+.036,0.);
    POSITION = PROJECTION_MATRIX*vec4(m,1.);
}

void fragment() {
    float t = TIME+los*70.;
    float flackern = 1.+(.10*sin(t*9.3)+.07*sin(t*17.1))*(1.+.8*abs(neigt)*4.);
    vec2 q = UV;
    float h = (q.y+.22)/(.5*(.92+.08*flackern));
    q.x += sin(t*3.1)*.035*max(0.,h)-neigt*max(0.,h);
    float breit = .19*sqrt(max(0.,h))*max(0.,1.-h);
    float flamme = h>0. && h<1. ? smoothstep(breit,breit*.3,abs(q.x)) : 0.;
    float weit = dot(UV,UV);
    float saum = max(0.,1.-weit);
    float schein = (.85*exp(-26.*weit)+.20*exp(-5.*weit))*saum*saum;
    ALBEDO = vec3(1.,.40,.085)*schein+mix(vec3(2.2,1.0,.22),vec3(3.2,2.4,1.2),smoothstep(.75,.1,h))*flamme;
    ALPHA = brennt*flackern;
}
