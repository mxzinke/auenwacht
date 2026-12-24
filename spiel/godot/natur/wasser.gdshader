shader_type spatial;
render_mode specular_disabled;
global uniform float schnee;
global uniform float regen;
global uniform float tageslicht;
global uniform vec3 sonnenlicht;
global uniform vec2 wind;
uniform sampler2D windbild : repeat_enable, filter_linear_mipmap;
varying vec3 ort;
void vertex(){ort=VERTEX;}
void fragment() {
    vec2 p=ort.xz;
    float t=TIME;
    vec4 a=texture(windbild,p*.042-wind*t*.016);
    vec4 b=texture(windbild,p*vec2(.047,.14)+t*.008);
    float tiefe=-UV.x;
    float band=tiefe+.23*(b.r-.5);
    float eis=schnee*(1.-smoothstep(.21,1.08,band));
    vec2 falte=vec2(a.b-b.b,a.a+b.b-1.);
    float ring=0.;
    if (regen>.015) {
        vec2 g=p*2.;
        float k=texture(windbild,floor(g)*.077).a;
        float r=fract(t*2.35+k*43.);
        ring=(1.-smoothstep(0.,.068,abs(length(fract(g)-.5)-r*.48)))*(1.-r)*regen;
    }
    vec3 n=normalize(vec3(falte.x*.25,1.,falte.y*.39+ring*.24));
    vec3 auge=mat3(INV_VIEW_MATRIX)*VIEW;
    vec3 spiegel=reflect(-auge,n);
    float licht=max(0.,dot(spiegel,sonnenlicht));
    float glanz=pow(licht,133.)*1.3+pow(licht,785.)*4.;
    glanz+=smoothstep(.38,.57,falte.y)*.65;
    vec3 c=mix(vec3(.042,.23,.166),vec3(.004,.052,.091),smoothstep(.03,2.5,band));
    float himmel=pow(1.-clamp(dot(n,auge),0.,1.),3.);
    c=mix(c,vec3(.34,.64,.84),.18*himmel);
    c*=.63+.26*a.g+.15*b.r+.68*falte.y;
    float saum=1.-smoothstep(.005,.072,abs(band-.065+.045*a.b));
    c+=vec3(.52,.79,.78)*(saum*(.16+.42*b.g)+ring*.42);
    ALBEDO=mix(c,vec3(.44,.67,.8)*(.74+.23*b.a+.33*a.r),eis);
    EMISSION=mix(vec3(.17,.47,.86),vec3(1.,.92,.74),tageslicht)*glanz*(1.-eis)*(.25+.75*tageslicht);
    NORMAL=mat3(VIEW_MATRIX)*n;
}
