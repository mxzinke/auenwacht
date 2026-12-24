shader_type spatial;
render_mode specular_disabled;
global uniform float schnee;
global uniform float regen;
global uniform float tageslicht;
global uniform vec3 sonnenlicht;
global uniform vec2 wind;
uniform sampler2D windbild : repeat_enable, filter_linear_mipmap;
uniform sampler2D kies : source_color, repeat_enable, filter_linear_mipmap;
uniform sampler2D ufer : repeat_disable, filter_linear;
varying vec3 ort;
void vertex(){ort=VERTEX;}
void fragment() {
    vec2 p=ort.xz;
    float t=TIME;
    vec4 a=texture(windbild,p*.042-wind*t*.016);
    vec4 b=texture(windbild,p*vec2(.079,.24)+t*vec2(.009,-.027));
    float band=-UV.x+.13*(b.r-.5);
    float eis=schnee*(1.-smoothstep(.21,1.08,band));
    vec2 falte=vec2(a.b-b.b,a.a+b.b-1.);
    float ring=0.;
    if (regen>.015) {
        vec2 g=p*2.;
        float k=texture(windbild,floor(g)*.077).a;
        float r=fract(t*2.35+k*43.);
        ring=(1.-smoothstep(0.,.068,abs(length(fract(g)-.5)-r*.48)))*(1.-r)*regen;
    }
    vec3 n=normalize(vec3(falte.x*.126,1.,falte.y*.172+ring*.21));
    vec3 auge=mat3(INV_VIEW_MATRIX)*VIEW;
    vec3 spiegel=reflect(-auge,n);
    float licht=max(0.,dot(spiegel,sonnenlicht));
    float glanz=pow(licht,188.)*.24+pow(licht,1070.)*1.35;
    vec3 c=mix(vec3(.054,.138,.119),vec3(.009,.058,.075),smoothstep(.0,2.4,band));
    vec3 grund=texture(kies,(p+falte*.16)*.207).rgb;
    c=mix(grund*vec3(.53,.71,.67),c,smoothstep(.02,.91,band));
    float rand=0.;
    // Sample the height and crown maps along the reflected ray.
    for (int i=0;i<5;i++){
        float weg=1.1+float(i*i)*.96;
        vec2 h=texture(ufer,(p+spiegel.xz*weg)/256.+.5).rb;
        float decke=h.r*8.-1.+smoothstep(.02,.64,h.g)*9.;
        rand=max(rand,smoothstep(-.9,1.45,decke-weg*spiegel.y));
    }
    float fresnel=pow(1.-clamp(dot(n,auge),0.,1.),3.);
    vec3 himmel=mix(vec3(.085,.15,.23),vec3(.225,.47,.59),tageslicht);
    vec3 bild=mix(himmel,vec3(.021,.052,.034),rand);
    c=mix(c,bild,.076+.49*fresnel+.26*rand);
    c*=.81+.18*a.g+.15*b.r+.21*falte.y;
    float saum=1.-smoothstep(.005,.072,abs(band-.065+.045*a.b));
    c+=vec3(.52,.79,.78)*(saum*(.08+.22*b.g)+ring*.29);
    ALBEDO=mix(c,vec3(.44,.67,.8)*(.74+.23*b.a+.33*a.r),eis);
    EMISSION=mix(vec3(.30,.46,.66),vec3(1.,.92,.74),tageslicht)*glanz*(1.-eis)*(.25+.75*tageslicht)*(1.-rand)*(1.-regen);
    NORMAL=mat3(VIEW_MATRIX)*n;
}
