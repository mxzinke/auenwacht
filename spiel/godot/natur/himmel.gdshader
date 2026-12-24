shader_type sky;
global uniform float tageslicht;
global uniform vec3 sonnenlicht;
global uniform float regen;
uniform sampler2D windbild : repeat_enable,filter_linear_mipmap;
void sky(){
    float h=max(EYEDIR.y,0.);
    float d=clamp(dot(EYEDIR,sonnenlicht),0.,1.);
    float abend=1.-smoothstep(.07,.53,sonnenlicht.y);
    vec3 blass=mix(vec3(.64,.81,1.),vec3(1.,.51,.24),abend);
    vec3 tag=mix(blass,vec3(.074,.27,.54),smoothstep(.0,.63,h));
    vec2 p=EYEDIR.xz/(h+.09)*.04;
    float wolke=texture(windbild,p).r;
    tag=mix(tag,vec3(.89,.88,.86),smoothstep(.49,.81,wolke)*.67);
    vec3 nacht=mix(vec3(.018,.04,.091),vec3(.002,.006,.029),h);
    vec3 disk=mix(vec3(.32,.68,1.),vec3(1.,.78,.44),tageslicht);
    COLOR=mix(nacht,tag,tageslicht)+disk*(smoothstep(.9997,.9999,d)*3.+pow(d,88.)*.64);
    float west=pow(max(0.,-EYEDIR.x),5.)*(1.-smoothstep(.02,.42,h));
    COLOR+=vec3(.86,.29,.12)*west*(1.-smoothstep(.09,.43,sonnenlicht.y))*smoothstep(0.,.18,tageslicht);
    COLOR=mix(COLOR,vec3(.42,.51,.61)*(.06+tageslicht),regen*.75);
}
