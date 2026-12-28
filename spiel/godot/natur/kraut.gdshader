shader_type spatial;
render_mode world_vertex_coords,cull_disabled,vertex_lighting,ambient_light_disabled,specular_disabled,alpha_to_coverage;
#include "rand.gdshaderinc"
#include "wiese.gdshaderinc"
// Who walks near the camera, two places to a column.
global uniform mat4 gaenger;
global uniform mat4 gaenger2;
uniform sampler2D wege : repeat_disable,filter_linear;
uniform sampler2D grund : repeat_disable,filter_linear;
uniform sampler2D strassen : repeat_disable,filter_linear;
uniform sampler2D erze : repeat_disable, filter_linear;
uniform sampler2D liegt : repeat_disable,filter_linear;
uniform sampler2D blatt : source_color,filter_linear_mipmap;
// Of what stands on the meadow, by its picture: width, height, how far both cards stand off the root; and the painted part.
uniform vec4 wuchs[16];
uniform vec4 zuschnitt[16];
varying vec3 ton;
// 0 leaves its own colour, 1 herbs with the tint of the meadow, 3 bushes.
varying flat int art;
varying flat float rispe;
// Cotton grass: the same heads in the moor of a wide land, white from May into July.
varying flat float wolle;
varying flat float kohl;
varying flat float schilf;
// Twigs give way to a body and close behind it.
vec2 weicht(vec2 p,vec2 wer){
    vec2 d=p-wer;
    float l=length(d);
    return l<.80 ? d/max(l,.05)*(.80-l) : vec2(0.);
}
#include "res://natur/sonne.gdshaderinc"
void vertex(){
    vec3 fuss=MODEL_MATRIX[3].xyz;
    vec2 p=LANDORT(fuss.xz), q=FEINORT(fuss.xz,seite_bei(fuss.xz));
    vec4 weg=textureLod(wege,p,0.);
    vec4 hof=textureLod(grund,q,0.);
    vec4 bau=textureLod(strassen,q,0.);
    // Metres inside of a road; under a bridge nothing big grows either.
    float strasse=(max(bau.r,max(bau.g,bau.b))-.5)*5.;
    vec4 g=textureLod(garten,p,0.);
    if (INSTANCE_CUSTOM.x>0.) {
        // One form for all of them: NORMAL is where a card faces, UV its corner, COLOR.a which of the two it is.
        int w=int(INSTANCE_CUSTOM.x+.5);
        vec4 m=wuchs[w];
        vec4 z=zuschnitt[w];
        vec2 e=mix(z.xy,z.zw,UV);
        vec3 d=normalize(NORMAL);
        float y=(e.y+.49)*m.y;
        VERTEX=fuss+length(MODEL_MATRIX[0].xyz)*(d*(mix(m.w,m.z,COLOR.a)+y*mix(-.12,.12,COLOR.a))+cross(d,vec3(0.,1.,0.))*e.x*m.x);
        VERTEX.y+=length(MODEL_MATRIX[1].xyz)*y;
        UV=(vec2(float(w%4),float(w/4))+.5+vec2(e.x,-e.y)*.99)*.25;
    }
    vec2 zelle=floor(UV*4.);
    float nr=zelle.x+4.*zelle.y;
    art=nr<4. ? 3 : (nr>=8. && nr<=12.) || nr==14. || nr==7. ? 1 : 0;
    rispe=float(nr==9.);
    kohl=float(nr==15.);
    schilf=float(nr==14.);
    float h=max(0.,VERTEX.y-fuss.y);
    float wurf=fract(dot(fuss.xz,vec2(.736,.367)));
    vec2 ader=textureLod(erze,p,0.).ga;
    float k=1.;
    {
        float grenze=.04+wurf*.16;
        k=1.-smoothstep(grenze,grenze+.10,max(weg.r,hof.r*.55));
        k*=1.-smoothstep(.0,.2,max(ader.x,ader.y)-wurf*.7);
        if (hof.b>.02 || strasse>(art==3 ? -1.1 : -.1) || (art==3 && max(bau.a*.08,hof.b)>.008)) k=0.;
        if (art==3 && k>0.) {
            // No bush grows into a wall or before a door.
            float eng=0.;
            for (int i=0;i<4;i++) {
                vec2 d=vec2(float(i%2*2-1),float(i/2*2-1))*1.35;
                vec4 nah=textureLod(grund,FEINORT(fuss.xz+d,seite_bei(fuss.xz+d)),0.);
                eng=max(eng,max(max(nah.r,step(.008,nah.b)),textureLod(wege,LANDORT(fuss.xz+d*.55),0.).r*.6));
            }
            k*=1.-smoothstep(.25,.45,eng);
        }
        if (art!=3) k*=1.-textureLod(liegt,q,0.).r;
        if (nr>=8. && nr<=12.) {
            // Flowers wither, tall grass stays short between the houses.
            k*=1.-.45*g.g;
            if (nr>=10.) k*=smoothstep(.0,.10,jahresgang)*(1.-smoothstep(.60,.72,jahresgang));
        }
    }
    float weg_da=art==3 ? distance(fuss,CAMERA_POSITION_WORLD) : 0.;
    float fern=smoothstep(70.,100.,weg_da);
    if (art==3 && fern<1.) {
        vec2 weg2=vec2(0.);
        for (int i=0;i<4;i++) weg2+=weicht(VERTEX.xz,gaenger[i].xy)+weicht(VERTEX.xz,gaenger[i].zw)+weicht(VERTEX.xz,gaenger2[i].xy)+weicht(VERTEX.xz,gaenger2[i].zw);
        VERTEX.xz+=weg2;
        VERTEX.y=mix(VERTEX.y,fuss.y,min(.45,length(weg2)*.6));
    }
    vec3 hoch=vec3(0.,1.,0.);
    if (UV2!=vec2(0.)) {
        float gross=length(MODEL_MATRIX[0].xyz)*k;
        // From afar a few tufts stand for all: most of them close, the others grow over their places. See BUSCH_FERN.
        gross*=COLOR.a<.6 ? 1.-fern : 1.+.32*fern;
        // From across the land two for these. See BUSCH_LAND.
        float land=smoothstep(330.,390.,weg_da);
        gross*=COLOR.a<.9 ? 1.-land : 1.+.80*land;
        VERTEX+=(INV_VIEW_MATRIX[0].xyz*UV2.x+INV_VIEW_MATRIX[1].xyz*UV2.y)*gross;
        h=max(0.,VERTEX.y-fuss.y);
    }
    VERTEX=mix(fuss,VERTEX,k);
    VERTEX.xz+=wiegt(fuss.xz,1.72,1.43)*(art==3 ? .035 : .12)*h*k;
    // A bush has its own colours and needs none of the meadow.
    if (art!=3) {
        vec4 grundton=wiesengrund(fuss.xz,g);
        ton=grundton.rgb;
        wolle=landweite>300. ? smoothstep(.70,.95,grundton.w)*smoothstep(.07,.12,jahresgang)*(1.-smoothstep(.42,.52,jahresgang)) : 0.;
        // Reed stands dry and yellow from the late autumn until the new shoots come.
        if (nr==14.) ton=mix(ton,vec3(.265,.185,.072),max(smoothstep(.55,.72,jahresgang),1.-smoothstep(.04,.17,jahresgang)));
        ton=geschaut(ton,fuss.xz);
    } else { ton=vec3(0.); wolle=0.; }
    float schatten=wolkenschatten(fuss.xz)*(1.-.30*weg.b);
    if (art==3) {
        // From across the land a bush is two or three points: there its own shade would leave nothing but a black dot.
        COLOR.rgb=mix(COLOR.rgb,max(COLOR.rgb*1.2,vec3(.125,.200,.043)),smoothstep(240.,400.,weg_da));
        float herbst=smoothstep(.48,.64,jahresgang);
        vec3 bunt=mix(vec3(.42,.085,.022),vec3(.50,.27,.035),wurf);
        COLOR.rgb=mix(COLOR.rgb,bunt*(COLOR.g*7.),herbst*.8);
        COLOR.rgb=mix(COLOR.rgb,vec3(.105,.092,.066),max(schnee,smoothstep(.69,.77,jahresgang))*.85);
    }
    COLOR.rgb*=(.86+.26*wurf)*schatten*(1.-.22*nass);
    if (art!=3) VERTEX.y-=schnee*.45*h;
    SONNENWAERTS_WELT
}
void fragment(){
    SEITE
    SPECULAR=0.;
    vec4 f=texture(blatt,UV);
    vec3 c=f.rgb;
    if (art==1) {
        // Stems and blades take the colour of the meadow, petals keep theirs.
        float gruen=smoothstep(-.01,.05,c.g-max(c.b*1.6,c.r*.86));
        // Seed heads are last week's grass: the meadow a shade drier, never white.
        vec3 halb=mix(ton*1.5,vec3(.235,.185,.085),.45)*(.35+1.1*dot(c,vec3(.3,.5,.2)));
        halb=mix(halb,vec3(.60,.59,.54)*(.45+.9*dot(c,vec3(.3,.5,.2))),wolle);
        c=mix(mix(c*.92,halb,rispe),ton*dot(c,vec3(.8,3.0,.4))*1.35,gruen*.86);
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
    vec3 n=mat3(INV_VIEW_MATRIX)*NORMAL;
    float oben=n.y;
    FOG=dunstig(VERTEX,INV_VIEW_MATRIX,sonnenlicht);
    ALBEDO=mond(mix(c,schneeton(),schnee*(art==3 ? smoothstep(.0,.7,oben)*(.62+.38*smoothstep(.1,.5,f.g)) : .28-.18*schilf)));
    ALPHA=f.a;
    BLATTRAND(.38,.26,UV*vec2(textureSize(blatt,0)))
    ROUGHNESS=art==3 ? .55 : 0.;
    BELICHTE_LAUB
}
