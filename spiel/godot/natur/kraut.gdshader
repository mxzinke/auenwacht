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
uniform sampler2D reisig : filter_linear_mipmap,repeat_disable;
// Of what stands on the meadow, by its picture: width, height, how far both cards stand off the root; and the painted part.
uniform vec4 wuchs[16];
uniform vec4 zuschnitt[16];
varying vec3 ton;
// Fly agaric, cep and chanterelle: their caps. The numbers from 16 on, see PILZE in kraut.rs.
const vec3 HUETE[3]=vec3[](vec3(.52,.030,.018),vec3(.215,.098,.036),vec3(.60,.300,.035));
const vec3 STIELE[3]=vec3[](vec3(.62,.58,.48),vec3(.46,.37,.24),vec3(.55,.33,.08));
varying flat int pilz;
// 1 herbs with the tint of the meadow, 2 mushrooms, 3 bushes.
varying flat int art;
varying flat float rispe;
// Cotton grass: the same heads in the moor of a wide land, white from May into July.
varying flat float wolle;
varying flat float schilf;
// Plain tufts have no petals to spare from the tint.
varying flat float gras;
varying flat float rose;
// How much of its blossoms, heads or cobs is there. Of a bush: how many of its leaves are down.
varying flat float bluht;
// Of a bush: whether it blossoms white before all others, and which twigs show when it is bare.
varying flat float weissdorn;
varying flat float zweig;
// A bare bush. The same as trieb() in baum.gdshaderinc: snow lies on top of the twigs, and from afar they carry their own light.
vec4 reiser(vec2 uv,vec2 quer,vec2 laengs,vec3 farbe) {
    vec3 daten=textureGrad(reisig,uv,quer,laengs).rgb;
    vec2 stoff=daten.gb/max(.015,daten.r);
    vec3 g=vec3(.80,.755,.72)*(.31+stoff.x*stoff.x*1.43)*mix(1.,.60,schnee);
    return vec4(mix(g*farbe,vec3(.86,.92,1.),.92*schnee*smoothstep(.34,.70,stoff.y)),daten.r*mix(1.55,2.29,smoothstep(.25,.7,daten.r)));
}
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
    pilz=int(INSTANCE_CUSTOM.x+.5)-16;
    if (INSTANCE_CUSTOM.x>0. && pilz<0) {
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
    art=nr<4. ? 3 : (nr>=8. && nr<=12.) || nr==14. || nr==15. || nr==7. ? 1 : 2;
    rispe=float(nr==9.);
    schilf=float(nr==14.);
    gras=float(nr==8.);
    rose=float(nr==15.);
    float h=max(0.,VERTEX.y-fuss.y);
    float wurf=fract(dot(fuss.xz,vec2(.736,.367)));
    // Of a bush each tuft for itself: its leaves unfold and fall with those of the trees. All four corners still stand in its middle.
    float los=UV2==vec2(0.) ? .5 : fract(dot(VERTEX-fuss,vec3(7.3,5.7,9.1))+wurf*7.);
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
            k*=(1.-.45*g.g)*grashoch();
            if (nr>=10.) k*=smoothstep(.0,.10,jahresgang)*(1.-smoothstep(.62,.74,jahresgang));
        }
        // Fern unrolls in spring and lies down brown after the first frosts, lilies come up from the ground of the lake and sink again.
        if (nr==7.) k*=(.25+.75*smoothstep(.03,.15,jahresgang+.03*wurf))*(1.-.5*smoothstep(.64,.76,jahresgang+.03*wurf));
        // After the first rains of autumn they shoot up, and frost takes them.
        if (art==2) k=(1.-smoothstep(.1,.3,weg.r))*smoothstep(.45,.56,jahresgang+.10*wurf)*(1.-smoothstep(.70,.77,jahresgang+.03*wurf))*(1.-schnee);
        if (nr==15.) k*=smoothstep(.10,.22,jahresgang+.04*wurf)*(1.-smoothstep(.62,.72,jahresgang+.04*wurf));
    }
    bluht=nr>=9. ? blueht(int(nr),wurf) : 1.;
    weissdorn=0.;
    zweig=0.;
    float weg_da=art==3 ? distance(fuss,CAMERA_POSITION_WORLD) : 0.;
    float fern=smoothstep(70.,100.,weg_da);
    if (art==3 && fern<1.) {
        vec2 weg2=vec2(0.);
        for (int i=0;i<4;i++) weg2+=weicht(VERTEX.xz,gaenger[i].xy)+weicht(VERTEX.xz,gaenger[i].zw)+weicht(VERTEX.xz,gaenger2[i].xy)+weicht(VERTEX.xz,gaenger2[i].zw);
        VERTEX.xz+=weg2;
        VERTEX.y=mix(VERTEX.y,fuss.y,min(.45,length(weg2)*.6));
    } else if (rose==0. && distance(fuss,CAMERA_POSITION_WORLD)<30.) {
        vec3 t=zertreten(fuss.xz,gaenger,gaenger2,.75)*(1.-.6*schilf);
        VERTEX.xz+=t.xy*h*.8;
        VERTEX.y=mix(VERTEX.y,fuss.y+.06*h,min(.8,t.z*1.4));
    }
    vec3 hoch=vec3(0.,1.,0.);
    if (art==3) bluht=max(smoothstep(.690,.760,jahresgang+.03*los),1.-smoothstep(.030,.100,jahresgang-.02*los));
    if (UV2!=vec2(0.)) {
        float gross=length(MODEL_MATRIX[0].xyz)*k;
        // A bare bush is thinner: some tufts go with their last leaves, the others spread their twigs.
        gross*=1.-bluht*(COLOR.a<.6 ? step(.42,los) : -.12);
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
    // A lily hangs on its stem: it drifts a little and rides the ripples.
    if (rose>0.) {
        VERTEX.xz+=wiegt(fuss.xz,.53,.4)*.045;
        VERTEX.y+=.006*(1.+sin(TIME*1.7+dot(VERTEX.xz,vec2(1.3,1.7))))*min(1.,.4+length(wind));
    }
    // A bush has its own colours and needs none of the meadow.
    if (art!=3) {
        vec4 grundton=wiesengrund(fuss.xz,g);
        ton=grundton.rgb;
        wolle=landweite>300. ? smoothstep(.70,.95,grundton.w)*smoothstep(.07,.12,jahresgang)*(1.-smoothstep(.42,.52,jahresgang)) : 0.;
        // Reed stands dry and yellow from the late autumn until the new shoots come.
        if (nr==14.) ton=mix(ton,vec3(.265,.185,.072),max(smoothstep(.55,.72,jahresgang),1.-smoothstep(.04,.17,jahresgang)));
        // Bracken turns first of all, and its rust stays until the snow.
        if (nr==7.) ton=mix(ton,mix(vec3(.225,.112,.024),vec3(.150,.066,.022),smoothstep(.60,.74,jahresgang)),max(smoothstep(.47,.62,jahresgang+.05*wurf),1.-smoothstep(.02,.08,jahresgang)));
        if (nr==15.) ton=mix(vec3(.044,.116,.030),vec3(.170,.120,.030),smoothstep(.50,.66,jahresgang+.05*wurf));
        ton=geschaut(ton,fuss.xz);
    } else { ton=vec3(0.); wolle=0.; }
    float schatten=wolkenschatten(fuss.xz)*(1.-.30*weg.b);
    if (art==3) {
        // From across the land a bush is two or three points: there its own shade would leave nothing but a black dot.
        COLOR.rgb=mix(COLOR.rgb,max(COLOR.rgb*1.2,vec3(.125,.200,.043)),smoothstep(240.,400.,weg_da));
        float herbst=smoothstep(.48,.64,jahresgang);
        vec3 bunt=mix(vec3(.42,.085,.022),vec3(.50,.27,.035),wurf);
        COLOR.rgb=mix(COLOR.rgb,bunt*(COLOR.g*7.),herbst*.8);
        COLOR.rgb=mix(COLOR.rgb,vec3(.105,.092,.066),smoothstep(.69,.77,jahresgang)*.85);
        zweig=fract(los*2.);
        float frueh=1.-smoothstep(.08,.22,jahresgang);
        COLOR.rgb*=mix(vec3(1.),vec3(1.25,1.30,.95),frueh);
        weissdorn=step(.62,fract(wurf*5.3))*smoothstep(.07,.13,jahresgang)*(1.-smoothstep(.19,.26,jahresgang));
    }
    COLOR.rgb*=(.86+.26*wurf)*schatten*(1.-.22*nass);
    // On a slope the foot of a broad clump would hang in the air.
    if (schilf>0.) {
        VERTEX.xz=fuss.xz+(VERTEX.xz-fuss.xz)*mix(.52,1.,min(h,1.));
        VERTEX.y-=.10;
    }
    // Rain weighs it down.
    if (art==1 && rose+schilf==0.) VERTEX.y-=.14*nass*h;
    // Snow buries what is low, the reed stands in it.
    if (art!=3) VERTEX.y-=schnee*(schilf>0. ? .04 : .45)*h;
    SONNENWAERTS_WELT
}
void fragment(){
    SEITE
    SPECULAR=0.;
    vec4 f=texture(blatt,UV);
    vec3 c=f.rgb;
    if (art==1) {
        // Stems and blades take the colour of the meadow, petals keep theirs.
        float gruen=max(smoothstep(-.01,.05,c.g-max(c.b*1.6,c.r*.86)),gras*.8);
        // What comes and goes with the season; the brown foot of the stalks stays.
        float zier=(1.-gruen)*smoothstep(.07,.15,max(c.r,c.b));
        // The red of a poppy is deep, not pink.
        c*=1.-.35*smoothstep(.25,.5,c.r-2.*c.g);
        // Seed heads are last week's grass: the meadow a shade drier, never white.
        vec3 halb=mix(ton*1.5,vec3(.235,.185,.085),.45)*(.35+1.1*dot(c,vec3(.3,.5,.2)));
        halb=mix(halb,vec3(.60,.59,.54)*(.45+.9*dot(c,vec3(.3,.5,.2))),wolle);
        vec3 halm=ton*dot(c,vec3(.8,3.0,.4))*(1.35-.45*gras);
        // Cobs are dark brown velvet, in winter they burst and turn to wool.
        vec3 kolben=mix(c*vec3(.30,.34,.40),vec3(.25,.155,.065),.75*smoothstep(.72,.90,jahresgang));
        c=mix(mix(mix(c*.92,kolben,schilf),halb,rispe),halm,gruen*.86);
        // On a pad there is a pad under the blossom, elsewhere air.
        if (rose>0.) c=mix(c,ton*1.5,zier*(1.-bluht));
        else f.a*=1.-zier*(1.-bluht);
    }
    if (art==2) {
        vec2 e=(fract(UV*4.)-.5)*2.5;
        vec2 z=e*3.1+7.;
        float punkt=1.-smoothstep(.20,.30,length(fract(z)-.5+.25*(fract(floor(z.yx)*vec2(.37,.61))-.5)));
        c=mix(HUETE[pilz]*(1.12-.5*dot(e,e)),vec3(.72,.68,.58),pilz==0 ? punkt : 0.);
        c=mix(c,STIELE[pilz]*(COLOR.a>.9 ? 1. : .8),smoothstep(.3,.6,COLOR.a));
        f.a=1.;
    }
    if (art==3) {
        // Leaf by leaf, the dark ones first.
        f.a*=smoothstep(-.02,.10,sqrt(f.g)+.05-1.15*bluht);
        c=mix(vec3(.31),c,.78)*3.0;
    }
    vec3 laub=COLOR.rgb;
    // The moon has no red to give: autumn leaves turn grey blue at night.
    if (art==3) laub=mix(vec3(.6,.95,1.05)*dot(laub,vec3(.22,.62,.16))*.8,laub,.25+.75*tageslicht);
    c*=laub;
    c=mix(c,vec3(.56,.54,.43)*(.4+.9*f.g),weissdorn*smoothstep(.26,.40,f.g));
    float kahl=0.;
    // Measured out here: within the branch the chip may take another size for the depth than for the colour.
    vec2 quer=dFdx(UV)*2., laengs=dFdy(UV)*2.;
    if (art==3 && bluht>0. && f.a<.4) {
        vec2 feld_=fract(UV*4.);
        vec4 z=reiser(.5*vec2(zweig<.5 ? feld_.x : 2.-feld_.x,feld_.y),quer,laengs,vec3(.150,.098,.056)*(.8+.5*zweig));
        f.a=z.a*smoothstep(.0,.3,bluht);
        c=z.rgb;
        kahl=1.;
    }
    ALPHA=f.a;
    BLATTRAND(.38,.26,UV*vec2(textureSize(blatt,0)))
    // Mostly holes, these need no light. Not thrown away here but by Godot at the end: it still measures the edge, and beside a point
    // that is gone depth and colour did not agree on it. What had depth and no colour was a black dot.
    if (f.a>=.12) {
        NORMAL=FRONT_FACING ? NORMAL : -NORMAL;
        if (art==1) NORMAL=normalize(mat3(VIEW_MATRIX)*vec3(0.,1.,0.));
        vec3 n=mat3(INV_VIEW_MATRIX)*NORMAL;
        float oben=n.y;
        FOG=dunstig(VERTEX,INV_VIEW_MATRIX,sonnenlicht);
        // Rime takes the tips of the grass first, on a bush the leaves that look up.
        float spitze=1.-fract(UV.y*4.);
        ALBEDO=mond(mix(c,schneeton(),art==3 ? (1.-kahl)*schnee*smoothstep(.0,.7,oben)*mix(smoothstep(.12,.5,f.g),1.,.8*schnee) : min(.7,schnee*1.4)*smoothstep(.1,.9,spitze)*(1.-.92*schilf)));
        ROUGHNESS=art==3 ? .55 : 0.;
        BELICHTE_LAUB
    }
}
