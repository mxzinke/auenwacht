// Turned earth, for the mounds of the garden and the clods of the field: the same crumbly soil and the same rime as on the ground around it.
uniform sampler2D erde : source_color,filter_linear_mipmap_anisotropic,repeat_enable;
uniform sampler2D wiese : source_color,filter_linear_mipmap_anisotropic,repeat_enable;
// How bright it is, how white, and what makes an edge ragged. `hang`: where the soil's picture slides to as the ground rises; across the slope, or it smears.
vec3 krumig(vec3 ort,vec2 hang) {
    vec4 krume=texture(erde,(ort.xz+ort.y*hang)*.47);
    vec4 fleck=texture(feld,ort.xz*.061);
    float halme=texture(wiese,ort.xz*.148).a;
    float ton=(.55+.95*krume.a)*(.8+.4*fleck.g)*(.30+1.55*krume.g);
    float weiss=.8*smoothstep(.36,.80,schnee*.80+(halme-.45)*1.05+(krume.a-.5)*.4+(fleck.g-.5)*.45);
    weiss=mix(weiss,1.,smoothstep(.62,.97,schnee))*step(.001,schnee);
    return vec3(ton,weiss,(krume.a-.5)*.9+(halme-.5)*.5);
}
