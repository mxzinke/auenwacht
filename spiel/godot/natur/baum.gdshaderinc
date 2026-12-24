#include "mond.gdshaderinc"
global uniform vec2 wind;
global uniform vec3 sonnenlicht;
global uniform float jahresgang;
global uniform float schnee;
uniform sampler2D blatt : source_color, filter_linear_mipmap;
uniform sampler2D borke : source_color, filter_linear_mipmap,repeat_enable;
uniform sampler2D windbild : filter_linear_mipmap,repeat_enable;
varying float decke;
#ifdef FERN
uniform vec3 streulicht;
uniform vec3 strahl;
varying vec3 einfall;
varying float reif;
#endif
void vertex() {
    vec3 fuss = MODEL_MATRIX[3].xyz;
    float art = COLOR.a;
    float h = max(0.,VERTEX.y-fuss.y);
    float t = fract(dot(fuss.xz,vec2(.361,.713)));
    float jahr = fract(jahresgang + .038*t);
    if (art > .72 && art < .9 && dot(MODEL_MATRIX[1].xz,MODEL_MATRIX[1].xz)>.0001) {
        VERTEX=fuss;
    }
    decke = 1.;
    if (art < .45) {
        float herbst = smoothstep(.47,.67,jahr);
        vec3 rot = mix(vec3(.92,.165,.047),vec3(1.,.72,.068),t);
        COLOR.rgb = mix(COLOR.rgb,rot,herbst);
        float saum=smoothstep(-.43,1.,dot(NORMAL,sonnenlicht));
        COLOR.rgb*=mix(vec3(.51,.76,1.23),vec3(1.13,1.02,.87),saum);
        float durch=max(0.,dot(normalize(VERTEX-CAMERA_POSITION_WORLD),sonnenlicht));
        COLOR.rgb+=vec3(.29,.19,.018)*durch*durch*tageslicht;
        decke = smoothstep(-.01,.04,jahr)*(1.-smoothstep(.655,.77,jahr));
    }
    if (art < .7) {
        float a = TIME*1.61+dot(VERTEX.xz,vec2(.42,.27));
        VERTEX.xz += wind*(sin(a)+.32*sin(a*2.77))*(.023+h*.009);
    }
    COLOR.rgb *= (.61+.51*t)*(1.-.23*smoothstep(.34,.65,textureLod(windbild,fuss.xz*.0041-wind*TIME*.0024,2.).g));
#ifdef FERN
    float steil=max(0.,dot(NORMAL,sonnenlicht));
    float offen=UV.x>0. ? .49+.51*smoothstep(-.6,.6,NORMAL.y) : .47;
    einfall=streulicht*(.8+offen*.46)+strahl*(steil*.61*offen);
    if (art > .45 && art < .7) einfall*=vec3(1.48,1.35,1.29);
    reif=schnee*smoothstep(.04,.77,NORMAL.y);
#endif
}
