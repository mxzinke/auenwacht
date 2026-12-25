shader_type spatial;
render_mode world_vertex_coords,cull_disabled,specular_disabled,diffuse_lambert_wrap, alpha_to_coverage;
#include "wiese.gdshaderinc"
// Who walks near the camera, two places to a column.
global uniform mat4 gaenger;
global uniform mat4 gaenger2;
uniform sampler2D wege : repeat_disable,filter_linear;
uniform sampler2D grund : repeat_disable,filter_linear;
uniform sampler2D strassen : repeat_disable,filter_linear;
uniform sampler2D erze : repeat_disable, filter_linear;
uniform sampler2D blatt : source_color,filter_linear_mipmap;
varying vec3 ton;
// 0 leaves its own colour, 1 herbs with the tint of the meadow, 2 corn, 3 bushes.
varying flat int art;
varying float reif;
varying flat float rispe;
varying flat float kohl;
// Where a gust has just bowed the corn: +1 it shines, -1 it stands dark.
varying float woge;
// Twigs give way to a body and close behind it.
vec2 weicht(vec2 p,vec2 wer){
    vec2 d=p-wer;
    float l=length(d);
    return l<.80 ? d/max(l,.05)*(.80-l) : vec2(0.);
}
void vertex(){
    vec3 fuss=MODEL_MATRIX[3].xyz;
    vec2 p=fuss.xz/256.+.5;
    vec4 weg=textureLod(wege,p,0.);
    vec4 hof=textureLod(grund,p,0.);
    vec4 bau=textureLod(strassen,p,0.);
    // Metres inside of a road; under a bridge nothing big grows either.
    float strasse=(max(bau.r,max(bau.g,bau.b))-.5)*5.;
    vec4 g=textureLod(garten,p,0.);
    vec2 zelle=floor(UV*4.);
    float nr=zelle.x+4.*zelle.y;
    // What somebody planted has no alpha and grows where wild herbs do not.
    bool acker=nr==5. || nr==13. || COLOR.a<.5;
    art=nr<4. ? 3 : nr==13. ? 2 : (nr>=8. && nr<=12.) || nr==14. || nr==7. ? 1 : 0;
    rispe=float(nr==9.);
    kohl=float(nr==15.);
    float h=max(0.,VERTEX.y-fuss.y);
    float wurf=fract(dot(fuss.xz,vec2(.736,.367)));
    vec2 ader=textureLod(erze,p,0.).ga;
    float k=1.;
    if (!acker) {
        float grenze=.04+wurf*.16;
        k=1.-smoothstep(grenze,grenze+.10,max(weg.r,hof.r*.55));
        k*=1.-smoothstep(.0,.2,max(ader.x,ader.y)-wurf*.7);
        if (hof.b>.02 || strasse>(art==3 ? -1.1 : -.1) || (art==3 && max(bau.a*.08,hof.b)>.008)) k=0.;
        if (art==3) {
            // No bush grows into a wall or before a door.
            float eng=0.;
            for (int i=0;i<4;i++) {
                vec2 d=vec2(float(i%2*2-1),float(i/2*2-1))*1.35/256.;
                vec4 nah=textureLod(grund,p+d,0.);
                eng=max(eng,max(max(nah.r,step(.008,nah.b)),textureLod(wege,p+d*.55,0.).r*.6));
            }
            k*=1.-smoothstep(.25,.45,eng);
        }
        if (nr>=8. && nr<=12.) {
            // Flowers wither, tall grass stays short between the houses.
            k*=1.-.45*g.g;
            if (nr>=10.) k*=smoothstep(.0,.10,jahresgang)*(1.-smoothstep(.60,.72,jahresgang));
        }
    }
    if (art==3) {
        vec2 weg2=vec2(0.);
        for (int i=0;i<4;i++) weg2+=weicht(VERTEX.xz,gaenger[i].xy)+weicht(VERTEX.xz,gaenger[i].zw)+weicht(VERTEX.xz,gaenger2[i].xy)+weicht(VERTEX.xz,gaenger2[i].zw);
        VERTEX.xz+=weg2;
        VERTEX.y=mix(VERTEX.y,fuss.y,min(.45,length(weg2)*.6));
    }
    vec3 hoch=vec3(0.,1.,0.);
    if (UV2!=vec2(0.)) {
        float gross=length(MODEL_MATRIX[0].xyz)*k;
        VERTEX+=(INV_VIEW_MATRIX[0].xyz*UV2.x+INV_VIEW_MATRIX[1].xyz*UV2.y)*gross;
        h=max(0.,VERTEX.y-fuss.y);
    }
    VERTEX=mix(fuss,VERTEX,k);
    float a=TIME*1.72+dot(fuss.xz,vec2(1.17,.82));
    float wogt=sin(a)+.21*sin(a*3.1);
    if (art==2) {
        // Gusts run over the field as broad waves.
        wogt=1.1*sin(TIME*1.5-dot(fuss.xz,vec2(.42,.30)))+.4*sin(a*1.7);
        reif=smoothstep(.22,.37,jahresgang)*mix(.66,1.,COLOR.a);
    }
    VERTEX.xz+=wind*wogt*(art==3 ? .03 : .10)*h*k;
    woge=0.;
    if (art==2) woge=sin(TIME*1.5-dot(fuss.xz,vec2(.42,.30))+.9)*.65+.55*(textureLod(feld,fuss.xz*.031,0.).g-.5)*2.;
    ton=wiesenton(fuss.xz,g);
    float schatten=wolkenschatten(fuss.xz)*(1.-.30*weg.b);
    if (art==3) {
        float herbst=smoothstep(.48,.64,jahresgang);
        vec3 bunt=mix(vec3(.42,.085,.022),vec3(.50,.27,.035),wurf);
        COLOR.rgb=mix(COLOR.rgb,bunt*(COLOR.g*7.),herbst*.8);
        COLOR.rgb=mix(COLOR.rgb,vec3(.105,.092,.066),max(schnee,smoothstep(.69,.77,jahresgang))*.85);
    }
    COLOR.rgb*=(.86+.26*wurf)*schatten*(1.-.22*nass);
    if (art!=3) VERTEX.y-=schnee*.45*h;
}
void fragment(){
    SPECULAR=0.;
    vec4 f=texture(blatt,UV);
    vec3 c=f.rgb;
    if (art==1) {
        // Stems and blades take the colour of the meadow, petals keep theirs.
        float gruen=smoothstep(-.01,.05,c.g-max(c.b*1.6,c.r*.86));
        // Seed heads are last week's grass: the meadow a shade drier, never white.
        vec3 halb=mix(ton*1.5,vec3(.235,.185,.085),.45)*(.35+1.1*dot(c,vec3(.3,.5,.2)));
        c=mix(mix(c*.92,halb,rispe),ton*dot(c,vec3(.8,3.0,.4))*1.35,gruen*.86);
    } else if (art==2) {
        float w=dot(c,vec3(.45,.75,.2));
        vec3 jung=mix(vec3(.115,.225,.034),vec3(.215,.315,.066),smoothstep(.2,.7,w))*w*1.25;
        c=mix(jung,c*vec3(.71,.475,.195),reif);
        c*=1.+.17*woge;
        // Little light gets down between the stalks.
        c*=mix(.20,1.16,smoothstep(.96,.44,fract(UV.y*4.)));
    }
    // Cabbage is blue green with pale ribs, not mint.
    c=mix(c,c*c*vec3(1.5,1.55,1.75)+c*vec3(.20,.26,.22),kohl);
    if (art==3) c=mix(vec3(.31),c,.78)*3.0;
    vec3 laub=COLOR.rgb;
    // The moon has no red to give: autumn leaves turn grey blue at night.
    if (art==3) laub=mix(vec3(.6,.95,1.05)*dot(laub,vec3(.22,.62,.16))*.8,laub,.25+.75*tageslicht);
    c*=laub;
    NORMAL=FRONT_FACING ? NORMAL : -NORMAL;
    if (art!=3) NORMAL=normalize(mat3(VIEW_MATRIX)*vec3(0.,1.,0.));
    float oben=(mat3(INV_VIEW_MATRIX)*NORMAL).y;
    ALBEDO=mond(mix(c,schneeton(),schnee*(art==3 ? smoothstep(.0,.7,oben)*(.62+.38*smoothstep(.1,.5,f.g)) : art==2 ? .5 : .28)));
    ALPHA=f.a;
    ALPHA_SCISSOR_THRESHOLD=.38;
    // The edge of a leaf fades over the samples of a pixel instead of flickering in and out.
    ALPHA_ANTIALIASING_EDGE=0.26;
    ALPHA_TEXTURE_COORDINATE=UV*vec2(textureSize(blatt,0));
    ROUGHNESS=art==3 ? .55 : 0.;
}
