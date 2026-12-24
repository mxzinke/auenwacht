shader_type spatial;
render_mode cull_disabled,specular_disabled;
uniform sampler2D tuch : source_color, filter_linear_mipmap,repeat_enable;
uniform sampler2D relief : hint_normal, filter_linear_mipmap,repeat_enable;
global uniform float tageslicht;
instance uniform float blass=0.;
// The dye of this one person, for the cloth on top and the one below, as a factor on the painted colour.
instance uniform vec3 farbe_oben=vec3(1.);
instance uniform vec3 farbe_unten=vec3(1.);
global uniform vec3 sonnenlicht;

void fragment() {
    vec3 c=texture(tuch,UV).rgb*COLOR.rgb*mix(vec3(1.),farbe_oben,UV2.x)*mix(vec3(1.),farbe_unten,UV2.y);
    // Washed out and a little dusty.
    float grau=dot(c,vec3(.3,.5,.2));
    c=mix(c,mix(c,vec3(1.04,.97,.86)*(grau*.9+.03),.62),blass);
    if(tageslicht<1.) {
        // Lift the moon-facing edge of a fold in reflected light only.
        vec3 n=mat3(INV_VIEW_MATRIX)*NORMAL;
        float saum=1.-abs(dot(NORMAL,VIEW));
        float oben=smoothstep(-.4,.74,n.y);
        float mond=smoothstep(-.33,.81,dot(n,sonnenlicht));
        vec3 kante=vec3(.11,.18,.24)*saum*saum*(.29+.71*mond);
        c=mix(c,c*(1.15+.37*oben)+kante+.035*oben,1.-tageslicht);
    }
    ALBEDO=c;
    NORMAL_MAP=texture(relief,UV).rgb;
    ROUGHNESS=.88;
    SPECULAR=0.;
    if(COLOR.a<.5) {
        // Hammered steel mirrors a bright sky above a dark horizon.
        vec3 beule=normalize(NORMAL+.05*sin(vec3(UV.y,UV.x,UV.y+UV.x)*620.));
        vec3 r=mat3(INV_VIEW_MATRIX)*reflect(-VIEW,beule);
        float himmel=smoothstep(-.12,.62,r.y);
        float boden=smoothstep(.05,-.75,r.y);
        float glanz=pow(max(dot(r,sonnenlicht),0.),34.);
        ALBEDO=COLOR.rgb*(.16+.42*himmel+.13*boden)+glanz*vec3(.62,.58,.48);
        NORMAL=beule;
        NORMAL_MAP=vec3(.5,.5,1.);
        ROUGHNESS=.4;
    }
}
