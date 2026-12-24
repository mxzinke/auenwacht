shader_type spatial;
render_mode cull_disabled,specular_disabled;
uniform sampler2D tuch : source_color, filter_linear_mipmap,repeat_enable;
uniform sampler2D relief : hint_normal, filter_linear_mipmap,repeat_enable;
global uniform float tageslicht;
global uniform vec3 sonnenlicht;

void fragment() {
    vec3 c=texture(tuch,UV).rgb*COLOR.rgb;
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
}
