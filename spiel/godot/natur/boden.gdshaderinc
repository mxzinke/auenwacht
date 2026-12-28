// Meadow, ways, paving, beds and shores. boden.gdshader for all weathers, for dry ones boden_trocken.gdshader, by day boden_heiter.gdshader.
render_mode vertex_lighting,ambient_light_disabled,specular_disabled,diffuse_lambert;
// On ground in broad day a fire does not show. So boden_heiter.gdshader can do without all lamps.
#define TAGBLIND
#include "res://natur/fuge.gdshaderinc"
#include "wiese.gdshaderinc"
#include "res://natur/stand.gdshaderinc"
// Red: how far inside a path, green: contact shade under bushes and stones, blue: forest, alpha: rock and brooks.
uniform sampler2D wege : repeat_disable, filter_linear;
uniform sampler2D grund : repeat_disable, filter_linear;
uniform sampler2D wiese : source_color, filter_linear_mipmap_anisotropic,repeat_enable;
uniform sampler2D erde : source_color, filter_linear_mipmap_anisotropic,repeat_enable;
uniform sampler2D kies : source_color, filter_linear_mipmap_anisotropic,repeat_enable;
uniform sampler2D pflaster : source_color, filter_linear_mipmap_anisotropic,repeat_enable;
uniform sampler2D pflasterlage : filter_linear_mipmap,repeat_enable;
// Metres inside of paving, gravel and a dug bed; alpha: here a way crosses a brook.
uniform sampler2D strassen : repeat_disable, filter_linear;
uniform sampler2D gestein : repeat_enable,filter_linear_mipmap;
uniform sampler2D streu : repeat_enable,filter_linear_mipmap;
uniform sampler2D wellen : repeat_enable,filter_linear_mipmap;
uniform sampler2D lichtkarte : repeat_disable, filter_linear;
uniform sampler2D erze : repeat_disable, filter_linear;
// In the older valleys (GEMALT) the water of a brook is painted on the ground, otherwise it has a bed of its own.
uniform bool baeche=false;
varying vec2 ader;
varying float hoehe;
varying float wolke;
varying float steil;
// Which way a trail runs, for the steps in the snow; w: how much it is a lane with ruts and not a yard.
varying vec4 pfad;
// The colour of the meadow here; w: peat.
varying vec4 ton;
varying vec4 g;
// From a place to its page on the fine maps, the same for the whole tile.
varying flat vec2 aufschlag;
#include "res://natur/gelaende.gdshaderinc"
void vertex(){
    gelaende(VERTEX,NORMAL,COLOR,CUSTOM0,CUSTOM1,CAMERA_POSITION_WORLD);
    UV=VERTEX.xz;
    hoehe = VERTEX.y;
    steil=1.-NORMAL.y;
    vec2 ort=LANDORT(UV);
    aufschlag=seite_der_kachel(floor(COLOR.gb*255.+.5));
    // The chord along the path stays darker than the one across it.
    vec2 x=vec2(1.7/landweite,0.);
    float l=textureLod(wege,ort-x,0.).r;
    float r=textureLod(wege,ort+x,0.).r;
    float u=textureLod(wege,ort-x.yx,0.).r;
    float v=textureLod(wege,ort+x.yx,0.).r;
    // Beside the rut of a lane it is meadow on one side, and three steps on over there as well. In a yard it goes on.
    pfad=vec4(l-r,u-v,l+r-u-v,1.-smoothstep(.55,.92,min(l+r,u+v)));
    ader = textureLod(erze,ort,0.).ga;
    g=textureLod(garten,ort,0.);
    ton=wiesengrund(UV,g);
    wolke=wolkenschatten(UV);
}
// What stands up has a bright side and a dark one: the height here against the height a step towards the sun.
// For this and all that is soft the size is told: only the colours are worth looking up along the slant, which costs four times as much.
float relief(sampler2D bild,vec2 uv,float hier,float weit,float stufe){
    vec2 s=sonnenlicht.xz/max(length(sonnenlicht.xz),.001);
    return hier-textureLod(bild,uv+s*weit,stufe).a;
}
// The ground map keeps which part of a furrow lies at each of its points. Two neighbours in the same bed tell its direction.
// Tells how high it is there, and how far its side is turned to the sun.
vec2 furche(vec2 q,vec2 du,vec2 dv){
    ivec2 i=ivec2(floor(q));
    vec2 d=q-vec2(i)-.5;
    vec4 m=texelFetch(grund,i,0);
    ivec2 s=ivec2(d.x<0. ? -1 : 1,d.y<0. ? -1 : 1);
    vec4 x=texelFetch(grund,i+ivec2(s.x,0),0),y=texelFetch(grund,i+ivec2(0,s.y),0);
    vec2 r=vec2(x.a,y.a)-m.a;
    r-=round(r);
    // At the rim the neighbour may be no bed at all.
    r*=step(.99,vec2(x.g,y.g));
    float phase=m.a+dot(r,abs(d));
    // Furrows a point of the screen covers.
    float breit=max(length(du),length(dv))*1.7;
    if (m.g<.99) return vec2(.5,0.);
    vec2 welle=vec2(cos(phase*6.2832),-sin(phase*6.2832)*dot(r,-sonnenlicht.xz)*inversesqrt(max(dot(r,r)*dot(sonnenlicht.xz,sonnenlicht.xz),1e-8)));
    return vec2(.5,0.)+vec2(.5,1.)*welle*(1.-smoothstep(.30,.75,breit));
}
#include "res://natur/luftlicht.gdshaderinc"
#include "res://natur/spiegel.gdshaderinc"
#ifndef TROCKEN
#include "res://natur/tropfen.gdshaderinc"
#endif
void fragment(){
    AO=FUGE;
    SPECULAR=0.;
    FOG=dunstig(VERTEX,INV_VIEW_MATRIX,sonnenlicht);
    vec2 du=dFdx(UV);
    vec2 dv=dFdy(UV);
    // The mip level at one metre to a picture of 1024 points, further on with the logarithm of the scale.
    float stufe=10.+.25*log2(max(dot(du,du)*dot(dv,dv),1e-24));
    vec4 fleck=texture(feld,UV*.047);
    vec4 korn=texture(feld,UV*.19);
    // Ragged at two sizes, about -1 to 1.
    float rand=(korn.r-.5)*2.1+(korn.a-.5)*.9+(fleck.g-.5)*1.1;
    float funkeln=0.;
    vec2 fein=FEINORT(UV,aufschlag);
    vec4 weg=texture(wege,LANDORT(UV+(fleck.rg-.5)*1.075));
    vec4 hof=texture(grund,fein);
    vec4 halme=texture(wiese,UV*.148);
    // Low light rakes over the ground, at night and under clouds hardly anything stands out.
    float streif=mix(.35,1.,tageslicht)*(1.-.55*regen);
    float bueschel=relief(wiese,UV*.148,halme.a,.016,stufe-2.756)*streif;
    vec2 quer=mat2(vec2(.81,.59),vec2(-.59,.81))*UV*.053;
    vec4 weite_=textureLod(wiese,quer,stufe-4.238);
    vec3 gross=weite_.rgb;
    float horst=relief(wiese,quer,weite_.a,.011,stufe-4.238)*streif;
    // The blades keep the tint and only vary its brightness.
    vec3 gruen=ton.rgb*mix(vec3(1.),halme.rgb/HALME,.80)*mix(vec3(1.),gross/HALME,.34);
    // Tufts lean over each other: light on the side of the sun, cool deep green in between.
    float tiefe=clamp(.5+1.5*bueschel+1.1*horst+.55*(halme.a-.64),0.,1.);
    gruen*=mix(vec3(.60,.70,.74),vec3(1.34,1.26,1.02),tiefe);
    // Carpets of flowers. Single blossoms melt into one flat colour from above, so there they stand in clumps
    // and strips with green between, in the colour of the field.
    if (g.b>.02 && jahresgang>.02 && jahresgang<.62) {
        float fern=smoothstep(28.,75.,-VERTEX.z);
        float art=texture(feld,UV*.011+.2).g;
        float bluehen=g.b*blueht(art>.57 ? 11 : art<.41 ? 12 : 10,.5);
        vec3 bluete=art>.57 ? vec3(.62,.42,.045) : art<.41 ? vec3(.50,.030,.022) : vec3(.70,.69,.56);
        float dicht=smoothstep(.45,.95,bluehen+rand*.22)*min(bluehen*8.,1.);
        // As big as those on their stems.
        float punkt=textureGrad(streu,UV*.31,du*.31,dv*.31).r*(1.-.75*fern)*mix(smoothstep(.44,.62,korn.g+.3*(fleck.r-.5)),1.,fern);
        float buschig=textureGrad(streu,quer*1.15,du*.061,dv*.061).r*smoothstep(.36,.62,.6*gross.g/HALME.g+.4*fleck.g);
        gruen=mix(gruen,bluete,dicht*max(punkt*(art<.41 ? .42 : .62),fern*smoothstep(.08,.62,buschig)*.58));
    }
    vec3 c=gruen;
    float trampel=0.;
    float fest=0.;
    float nassstein=0.;
    float belegt=0.;
    float furchenhang=0.;
    // Of the paving: metres inside of it, and how high the stone stands at this point.
    float innen=-9.;
    float steinhoch=0.;
    // Along the water: here a broad beach of gravel, there the turf hangs down to it. Round a tarn only a narrow hem of peat.
    float strandweit=mix(mix(.30,1.02,smoothstep(.36,.64,.7*fleck.b+.3*fleck.r)),.48,ton.w);
    float ufer=1.-smoothstep(strandweit-.26,strandweit,hoehe+rand*.15);
    float gehalt=max(ader.x,ader.y);
    vec4 bau=texture(strassen,fein);
    // Most of the valley is meadow and wood. Only elsewhere earth and stones come through.
    vec4 schotter=vec4(0.);
    vec3 sand=vec3(0.);
    if (max(max(weg.r,hof.r),max(weg.a-.02,g.r-.10))>.008 || max(bau.r,max(bau.g,bau.b))>.35 || ufer>0. || gehalt>.01 || COLOR.r>.01) {
        schotter=textureGrad(kies,UV*.23,du*.23,dv*.23);
        vec4 krume=textureGrad(erde,UV*.21,du*.21,dv*.21);
        // Trodden earth, warm and never as pale as flour. Damp hollows are darker, the ridges dry first.
        vec2 s=sonnenlicht.xz/max(length(sonnenlicht.xz),.001);
        float korngrat=(krume.a-textureLod(erde,UV*.21+s*.006,stufe-2.252).a)*streif;
        float feucht=smoothstep(.34,.66,.55*fleck.b+.45*korn.g);
        sand=krume.rgb*mix(vec3(.80,.72,.60),vec3(.56,.47,.38),feucht)*(1.+1.5*korngrat);
    }
    // Forest floor: moss and needles in soft patches.
    float wald=smoothstep(.24,.66,weg.b+rand*.10);
    if (wald>0.) {
        vec3 moos=vec3(.052,.080,.018)*(.55+.55*halme.a);
        vec3 nadeln=vec3(.146,.098,.052)*(.66+.62*korn.a);
        c=mix(c,mix(moos,nadeln,smoothstep(.36,.66,.6*fleck.r+.4*korn.g)),wald*.86);
    }
    // Trodden turf is short and a little paler, only where everybody walks the dusty earth comes through.
    vec3 staub=sand*vec3(.40,.39,.38);
    c*=mix(vec3(1.),vec3(1.12,1.05,.90),smoothstep(.15,.60,g.r));
    c=mix(c,staub,smoothstep(.46,1.02,g.r+rand*.17-halme.a*.18)*.58);
    float fels=weg.a;
    if (fels>.03) {
        // Keep the height contribution below the horizontal one. On west-facing slopes they used to cancel, stretching cracks into stripes.
        vec2 schicht=mat2(vec2(.76,.65),vec2(-.65,.76))*UV+vec2(0.,.32)*hoehe;
        vec4 platte=texture(gestein,schicht*vec2(.025,.037));
        vec3 stein=mix(vec3(.190,.175,.168),vec3(.335,.300,.262),platte.r)*(.86+.22*schotter.a);
        // Close by it lies in ledges: light along the upper rim, dark where the next slab rests on it.
        vec4 gross=texture(gestein,schicht*vec2(.062,.10));
        vec4 scholle=texture(gestein,schicht*vec2(.21,.34)+.4);
        // Beds dip one way and are only bent by the noise: taken from the noise alone they drew the contour lines of a map.
        float hoch=schicht.y*.62+(gross.r-.5)*3.2+(scholle.r-.5)*1.1;
        float stufe=fract(hoch);
        float breit=clamp(fwidth(hoch)*1.4,.04,.5);
        // No ledge runs through the whole quarry, it breaks off and starts again a little further on.
        float scharf=(1.-smoothstep(.12,.45,breit))*smoothstep(.34,.60,texture(gestein,schicht*vec2(.043,.16)+floor(hoch)*.37).r+.25*(korn.r-.5));
        float falte=1.-smoothstep(.0,.16+breit,min(stufe,1.-stufe));
        float eigen=fract(sin(floor(hoch)*41.7)*17.3);
        stein*=.80+.20*smoothstep(.36,.62,scholle.r)+.26*(eigen-.5)*scharf;
        stein*=1.-.52*falte*scharf*step(.5,stufe);
        stein*=1.+.30*falte*scharf*step(stufe,.5);
        stein*=(1.-.55*scholle.g)*(.86+.28*scholle.b);
        stein=mix(stein,stein*vec3(.80,.94,.52),smoothstep(.50,.72,fleck.g+.25*korn.r-.12)*.7);
        stein=mix(stein,schotter.rgb*.95,smoothstep(.50,.72,korn.g)*.8*(1.-smoothstep(.06,.22,steil)));
        // Seen from afar: slabs, light on their backs, with dark clefts between and grass in the hollows.
        stein*=mix(.62,1.28,smoothstep(.32,.68,.40*platte.a+.35*gross.a+.25*scholle.a))*(1.-.5*smoothstep(.05,.45,platte.g));
        float mulde=smoothstep(.50,.36,platte.r+.10*rand)*(1.-smoothstep(.10,.3,steil));
        stein=mix(stein,gruen*.82,mulde*.72);
        c=mix(c,stein,smoothstep(.34,.60,fels+rand*.19));
    }
    if (ufer>0.) {
        vec4 grob=textureLod(kies,UV*.105+fleck.rg*.05,stufe-3.252);
        float unten=smoothstep(.04,-.10,hoehe);
        float lage=smoothstep(.44,.62,korn.g+.3*schotter.a-.12+.22*unten);
        vec3 strand=mix(sand*vec3(.60,.63,.66),schotter.rgb*vec3(.80,.76,.70),lage*.8);
        // Cobbles lie in the shallows, each with a shadow beside it.
        float rund=smoothstep(.44,.68,grob.a)*smoothstep(.60,.25,abs(hoehe+.16+.18*rand))*smoothstep(.40,.60,.6*fleck.g+.4*korn.b);
        float seite=grob.a-textureLod(kies,UV*.105+fleck.rg*.05+sonnenlicht.xz*.011,stufe-3.252).a;
        strand=mix(strand*(1.-.35*rund),grob.rgb*vec3(.66,.62,.56)*(.62+.76*korn.a)*(1.+1.3*seite),rund*.85);
        strand*=mix(vec3(1.),vec3(.40,.36,.34),ton.w)*(1.-.22*unten);
        // Farther out mud and weeds cover the stones, in patches.
        float schlick=smoothstep(-.28,-.95,hoehe+rand*.22);
        strand=mix(strand,mix(vec3(.080,.072,.044),vec3(.034,.066,.026),smoothstep(.40,.60,korn.a+.3*(fleck.g-.5))),schlick*.88);
        c=mix(c,strand,ufer);
        // The strip the waves keep wet.
        c*=1.-.46*(1.-smoothstep(.03,.17,hoehe+rand*.045))*(1.-unten);
    }
    float band=weg.r;
    // Two ruts run where the wheels go, always as far from the edge.
    float gleis=pfad.w*(1.-smoothstep(.02,.12,abs(band-.64+rand*.05)))*smoothstep(.45,.62,band);
    if (max(band,hof.r)>.008 || max(bau.r,max(bau.g,bau.b))>.35) {
        float saum=band*1.04+rand*.115-(halme.a-.45)*.16*(1.-band);
        float platz=smoothstep(.20,.60,hof.r+rand*.24-halme.a*.12)*(1.-hof.g);
        c=mix(c,staub*1.25,smoothstep(.07,.30,saum)*.80);
        // Through a ford it goes on under water, washed out.
        trampel=smoothstep(.22,.40,saum)*mix(1.,.42,smoothstep(.06,-.05,hoehe));
        vec3 wegfarbe=sand*vec3(.74,.73,.72)*(.86+.22*smoothstep(.3,.9,band)+.24*(fleck.r-.5));
        wegfarbe*=1.-.34*gleis*(.5+.9*korn.a);
        // Stones lie in it, most of them where no wheel and no foot pushes them aside.
        float liegen=smoothstep(.60,.76,schotter.a)*smoothstep(.56,.74,korn.r+.24*(1.-smoothstep(.40,.85,band))-.34*gleis);
        vec2 sonne=sonnenlicht.xz/max(length(sonnenlicht.xz),.001);
        // Well inside the paving nothing of the way is left to see.
        float steinchen=bau.r>.71 ? 0. : (schotter.a-textureLod(kies,UV*.23+sonne*.008,stufe-2.120).a)*streif;
        wegfarbe=mix(wegfarbe,mix(sand,schotter.rgb,.62)*vec3(.80,.74,.66)*(.72+.5*korn.a)*(1.+.9*steinchen),liegen*.85);
        wegfarbe*=1.-.30*smoothstep(.0,.35,-steinchen)*(1.-liegen);
        vec3 lehm=sand*vec3(.60,.57,.52)*(.92+.2*fleck.g);
        c=mix(c,mix(lehm,c,.16*step(.62,halme.a)),platz*.90);
        c=mix(c,wegfarbe,trampel);
        // The turf ends in a small edge that throws a shadow onto the way.
        c*=1.-.30*smoothstep(.16,.30,saum)*(1.-smoothstep(.30,.50,saum))*(.5+korn.a);
        if (max(bau.r,max(bau.g,bau.b))>.35) {
            // Where they work the turf is off and sand lies raked.
            float bett=smoothstep(-.10,.22,(bau.b-.5)*5.+rand*.10);
            c=mix(c,sand*vec3(.92,.88,.78)*(.84+.22*korn.a+.10*sin((UV.x+UV.y*.6)*19.+fleck.r*9.)),bett);
            float k=(bau.g-.5)*5.+rand*.16+(schotter.a-.5)*.42;
            float streu_=smoothstep(-.34,.20,k);
            vec3 grob=mix(sand*.92,schotter.rgb*vec3(1.16,1.06,.90),smoothstep(.16,.52,schotter.a+.24*(korn.g-.5)))*(.72+.24*fleck.r);
            // Wheels keep two lanes clear, the loose stones gather beside them.
            grob*=1.-.13*(1.-smoothstep(.06,.24,abs((bau.g-.5)*5.-.62+rand*.08)));
            c=mix(c,grob,streu_);
            innen=(bau.r-.5)*5.;
            if (innen>-.74) {
                vec2 pu=UV*.205;
                vec4 lage=textureGrad(pflasterlage,pu,du*.205,dv*.205);
                // Each stone lies whole or not at all, so the edge runs ragged into the grass.
                // More than a stone inside there is nothing to ask.
                float s=innen>1.05 ? 1. : (texture(strassen,FEINORT(UV+(lage.rg-.5)*1.084,aufschlag)).r-.5)*5.;
                float da=smoothstep(-.02,.05,s-mix(-.34,.20,lage.b));
                // Where a kerb stands the stones are cut to it: strasse.rs lets the map fall off steeply behind it.
                da*=smoothstep(-.74,-.64,innen);
                vec4 platte=textureGrad(pflaster,pu,du*.205,dv*.205);
                // Sand in the middle, where people walk, grass and moss in the joints here and there towards the edge.
                float moosig=smoothstep(.95,.25,innen+rand*.55)*smoothstep(.36,.60,korn.a+.35*(fleck.b-.5))*(1.-streu_);
                vec3 fuge=mix(staub*.60,mix(vec3(.058,.070,.026),gruen*.60,korn.g),moosig);
                vec3 stein=platte.rgb*vec3(.475,.415,.355)*(.92+.30*(fleck.g-.5));
                // No two stones came out of the same corner of the quarry.
                float wahl=fract(lage.b*7.3);
                stein*=mix(vec3(.72,.75,.80),vec3(1.10,1.06,1.),wahl);
                stein=mix(stein,stein*vec3(.80,.92,.62),.42*smoothstep(.55,.0,innen+rand*.4));
                // Its rim is bright towards the sun and dark behind, and each lies a little askew. The way to its middle tells which side
                // this is: a second look at the height towards the sun cost the whole valley 2 ms.
                stein*=clamp(1.+streif*dot(sonne,(.5-lage.rg)*(1.9-1.75*lage.a)+vec2(wahl,fract(lage.b*13.7))*.3-.15),.55,1.5);
                float liegt=smoothstep(.22,.56,platte.a);
                // The last stones have no joint around them, they lie in the sand and throw a little shadow on it.
                float reihe=smoothstep(-.34,-.04,innen);
                // Bare earth shows between them.
                c=mix(c,staub,smoothstep(-.42,.0,innen+rand*.2)*(1.-da)*.75);
                c*=1.-.45*da*(1.-reihe)*(1.-liegt);
                c=mix(c,mix(fuge,stein,liegt),da*max(liegt,reihe));
                steinhoch=da*lage.a;
                nassstein=da*liegt;
                belegt=da;
            }
            fest=max(streu_*.55,belegt);
            trampel=max(trampel,max(max(bett,streu_),belegt));
        }
        // The brook runs on under the bridge and through the ford.
        trampel=min(trampel,1.-bau.a);
        c=mix(c,schotter.rgb*.95,platz*hof.b);
        if (hof.g>.01) {
            // Dark crumbly soil in clear furrows.
            // Clods break the edge of each furrow, every one with a side to the sun.
            // The pebbles only just: too much of them and the field gets scales.
            vec4 krume=textureGrad(erde,UV*.47,du*.47,dv*.47);
            float scholle=.7*(krume.a-.5)+.3*(schotter.a-.5);
            vec2 rille=furche(UV*4.+aufschlag,du,dv);
            float damm=clamp(rille.x+.24*scholle+.20*rand,0.,1.);
            furchenhang=rille.y*hof.g*streif;
            vec3 acker=vec3(.120,.078,.048)*(.62+.62*damm)*(1.+.42*furchenhang)*(.62+.76*korn.a)*(.86+.3*fleck.g)*(1.+.12*scholle+.62*steinchen)*(.30+1.55*krume.g);
            c=mix(c,acker,smoothstep(.30,.62,hof.r+rand*.12)*hof.g*(1.-belegt));
        }
    }
#ifdef GEMALT
    float fliesst=0.;
    vec2 kraeuseln=vec2(0.);
#endif
    if (baeche && COLOR.r>.01) {
        // Feet tread a ford into it, they do not dam it.
        float furt=trampel*(1.-fest);
        float bett=COLOR.r*(1.-max(hof.r*hof.g,mix(trampel,trampel*.10,furt)));
        // Wet stones along the edge are darker than the dry ones above them.
        vec3 kiesbett=schotter.rgb*vec3(.62,.62,.58)*(.62+.7*schotter.a);
        float feuchtrand=smoothstep(.40,.62,bett+rand*.10);
        c=mix(c,kiesbett*(1.-.46*feuchtrand*(1.-ufer)),smoothstep(.24,.50,bett+rand*.14)*(1.-.9*ufer*smoothstep(.70,.25,hoehe)));
#ifdef GEMALT
        fliesst=smoothstep(.60,.70,bett+rand*.12);
        vec2 hang=(mat3(INV_VIEW_MATRIX)*NORMAL).xz;
        // Blend two short descents so the flow follows bends without stretching.
        float zeit=fract(TIME*.54);
        vec4 a=textureGrad(wellen,UV*.33-hang*zeit,du*.33,dv*.33);
        vec4 b=textureGrad(wellen,UV*.33-hang*fract(zeit+.5),du*.33,dv*.33);
        vec4 welle=mix(a,b,abs(2.*zeit-1.));
        kraeuseln=welle.rg-.5;
        // The bed shows through, bent by the current, and drowns in green where it is deep.
        vec3 sohle=textureGrad(kies,(UV+kraeuseln*.22)*.31,du*.31,dv*.31).rgb*vec3(.40,.42,.30);
        float tief=smoothstep(.66,.98,bett+rand*.06)*(1.-.7*furt);
        vec3 strom=mix(sohle,vec3(.018,.056,.052),.30+.62*tief)*(.82+.36*welle.b);
        // White water where it falls, and a thin hem along the stones.
        float schaum=smoothstep(.60,.82,welle.b+.9*steil)*smoothstep(.10,.34,steil);
        schaum=max(schaum,.42*(1.-smoothstep(.0,.35,abs(fliesst-.42)))*smoothstep(.50,.66,welle.b));
        strom=mix(strom,vec3(.52,.58,.56),schaum*.8);
        c=mix(c,strom,fliesst*.97);
#endif
    }
    // The moor of a wide land: black pools with a hem of bare peat, and bog moss around them. See strich.rs.
    float tuempel=0.;
    if (landweite>300. && ton.w>.55) {
        float tief=textureLod(strichart,LANDORT(UV),0.).a+rand*.05;
        float frei=(1.-.9*max(trampel,smoothstep(.1,.4,hof.r)))*(1.-g.g)*(1.-smoothstep(.1,.4,fels))*(1.-smoothstep(.02,.2,gehalt));
        tief*=frei;
        vec3 moos=mix(vec3(.105,.118,.022),vec3(.128,.052,.030),smoothstep(.46,.62,fleck.b))*(.45+.85*halme.a);
        c=mix(c,moos,smoothstep(.16,.32,tief)*.62);
        c=mix(c,vec3(.036,.026,.017)*(.6+.8*korn.r),smoothstep(.37,.47,tief)*.9);
        tuempel=smoothstep(.49,.53,tief);
        c=mix(c,mix(vec3(.022,.015,.008),vec3(.006,.006,.006),smoothstep(.52,.66,tief)),tuempel);
    }
    if(gehalt>.01){
        vec3 erz=mix(vec3(.030,.030,.036),vec3(.235,.098,.052),step(ader.y,ader.x));
        float staub=smoothstep(.20,.62,gehalt+rand*.22)*smoothstep(.0,.32,gehalt);
        c=mix(c,erz*(.5+1.1*schotter.a+.31*fleck.g),staub*.86*(1.-max(hof.r,trampel)));
    }
    // Bare earth drinks it and goes deep brown, turf hardly.
    float erdig=max(trampel,smoothstep(.2,.6,hof.r))*(1.-.6*nassstein);
    c *= 1.-nass*(.20+.18*korn.r+.24*erdig)*(.59+.41*tageslicht);
    if (jahresgang>.48 || weg.b>.30) {
        vec4 streuung=textureGrad(streu,UV*.27,du*.27,dv*.27);
        float herbstlaub=smoothstep(.495,.63,jahresgang);
        float laub=herbstlaub*smoothstep(.10,.42,weg.b+.10*rand);
        float ton_laub=streuung.b;
        vec3 blatt=ton_laub<.33 ? vec3(.40,.062,.016) : ton_laub<.53 ? vec3(.74,.40,.035) :
            ton_laub<.72 ? vec3(.28,.105,.040) : vec3(.66,.185,.024);
        c=mix(c,vec3(.20,.105,.042)*(.6+.62*korn.a),wald*smoothstep(.21,.57,streuung.g)*.5*(1.-trampel));
        c=mix(c,blatt,laub*smoothstep(.27,.78,streuung.g)*(1.-hof.r)*(1.-.75*trampel));
        if (schnee>0.) {
            float gang=max(trampel,.50*hof.r*(1.-hof.g));
            float rutte=1.-gleis*(1.-belegt);
            float sohle=0.;
            if (band>.32 && belegt<.5) {
                // Suppress tracks where a crossing flattens or folds the mapping.
                vec2 dx=dFdx(pfad.xy);
                vec2 dz=dFdy(pfad.xy);
                vec2 spurweite=abs(vec2(dx.x*dv.y-dz.x*du.y,dz.y*du.x-dx.y*dv.x))/max(.000001,abs(du.x*dv.y-dv.x*du.y));
                // Centre two lanes across the track. Follow the dominant axis along it.
                vec2 achse=pfad.z>0. ? vec2(1.,0.) : vec2(0.,1.);
                float seite=dot(pfad.xy,achse.yx);
                vec2 tritt=vec2(dot(UV,achse),seite*1.12+(fleck.r-.5)*.24);
                sohle=textureGrad(streu,tritt*.2+vec2(0.,.5),du*.2,dv*.2).a;
                sohle*=smoothstep(.38,.94,band)*smoothstep(.10,.52,abs(pfad.z))*smoothstep(.41,.78,dot(spurweite,achse.yx))*(1.-belegt);
            }
            float weiss=schnee*(1.-gang*(.64-.10*rutte+.20*fest+.30*sohle));
            // Over the gravel beside it people come and go as well. Swept snow lies on the trodden hem.
            float strasse=0.;
            float abstand=(bau.r-.5)*5.;
            if (abstand>-1.9) {
                float kiesig=(bau.g-.5)*5.;
                strasse=max(belegt,smoothstep(-1.9,-1.2,abstand)*(1.-smoothstep(-.30,.20,kiesig)));
                // The street is swept: it stays white along the edges, in the joints and where nobody steps.
                float rest=max(smoothstep(1.,.05,max(abstand,kiesig+.6)+rand*.45),smoothstep(.56,.70,.6*fleck.b+.4*korn.g));
                rest=max(rest,smoothstep(.25,.60,korn.r+.3*fleck.g)*.92*(1.-smoothstep(.45,.80,steinhoch)));
                weiss=mix(weiss,schnee*(.18+.70*rest),strasse);
            }
            // Tufts and stones look out where the cover is thin.
            float weich=smoothstep(.24,.80,weiss+rand*.10-(halme.a-.4)*.12);
            // The first frost is rime on every blade, not a veil over the meadow.
            float voll=smoothstep(.62,.97,schnee);
            // No blades grow on a way: there it gathers in the joints and in the grain of the sand.
            float sitz=mix(halme.a,.62+.8*(korn.r-.5)-.45*steinhoch,max(belegt,trampel));
            float reif=.72*smoothstep(.42,.86,weiss*.80+(sitz-.45)*1.05+rand*.16+(fleck.g-.5)*.45);
            // From far off single patches are only noise: there it lies in wide soft fields that grow into each other.
            float fernsicht=smoothstep(30.,85.,-VERTEX.z);
            // Under deep snow nobody sees it, and then it is not asked for.
            if (voll<1.) {
                float breit=texture(feld,UV*.0085).g;
                float feldweiss=.72*smoothstep(.04,.80,weiss*.80+(breit-.5)*.62+(fleck.g-.5)*.10);
                weich=mix(mix(reif,feldweiss,fernsicht),weich,voll);
            }
            vec3 flocke=schneeton()*mix(vec3(.65,.69,.76),vec3(.88,.89,.91),weich)*(.80+.38*fleck.g);
            // The west wind draws long drifts, and small ripples across them.
            vec2 zug=vec2(dot(UV,vec2(.94,.34)),dot(UV,vec2(-.34,.94)));
            vec2 licht=sonnenlicht.xz/max(length(sonnenlicht.xz),.001);
            vec2 schritt=vec2(dot(licht,vec2(.94,.34)),dot(licht,vec2(-.34,.94)));
            vec2 lang=zug*vec2(.021,.058);
            float wehe=texture(feld,lang).g-texture(feld,lang+schritt*vec2(.021,.058)*.9).g;
            vec2 kurz=zug*vec2(.17,.062);
            float riffel=(texture(feld,kurz).g-texture(feld,kurz+schritt*vec2(.17,.062)*.28).g)*smoothstep(.35,.65,fleck.b+.15);
            float hell=clamp(wehe*3.4+riffel*1.5+.5*furchenhang,-.5,.5)*(1.-.7*gang);
            flocke*=mix(vec3(1.),hell>0. ? vec3(1.30,1.24,1.12) : vec3(.40,.52,.74),abs(hell));
            // Dry stalks stand out of it.
            float stoppel=smoothstep(.60,.86,halme.a+(fleck.r-.5)*.7)*(1.-gang);
            flocke=mix(flocke,vec3(.30,.235,.14),stoppel*.42);
            flocke=mix(vec3(.39,.42,.44)*(.62+.3*fleck.g+.42*halme.a),flocke,max(smoothstep(.45,.74,schnee),1.-tageslicht));
            // Feet mix the snow into the sand.
            c=mix(c,vec3(.225,.205,.188)*(.8+.4*korn.r),schnee*gang*mix(.62,.12,strasse));
            // The wind keeps the ice of the pools half bare.
            weich*=1.-tuempel*(.30+.62*smoothstep(.42,.60,.6*fleck.g+.4*korn.b));
            c=mix(c,vec3(.150,.185,.205)*(.7+.6*korn.a),tuempel*schnee*.85);
            c=mix(c,flocke,weich);
            c*=1.-schnee*(.34*sohle+.10*gang*(1.-rutte));
        }
    }
    c *= (.93+.14*fleck.r)*(1.-.22*weg.b*(1.-.55*schnee))*wolke;
    // Contact shade under bushes and stones, not in the furrows.
    c *= 1.-.80*max(hof.a*(1.-hof.g),weg.g*(1.-smoothstep(.0,.10,hof.r)))*(1.-.62*trampel)*(1.-.6*schnee);
    c=geschaut(c,UV);
    ALBEDO = mond(c);
    if (schnee>.5 && tageslicht>.3) {
        // Single crystals flash as the view moves.
        vec2 zelle=UV*34.;
        float nahe=1.-smoothstep(.25,.9,max(length(du),length(dv))*34.);
        if (nahe>0.) {
            vec2 k=floor(zelle);
            float w=fract(sin(dot(k,vec2(12.9898,78.233)))*43758.5453);
            float blitz=smoothstep(.93,1.,sin(w*628.+dot(VIEW,vec3(31.,23.,17.))*2.));
            blitz*=step(.90,fract(w*17.3))*(1.-smoothstep(.12,.42,length(zelle-k-.5)));
            funkeln=blitz*nahe*(1.-trampel)*(1.-TRUEB)*smoothstep(.3,1.,tageslicht);
        }
    }
    EMISSION=vec3(.55,.58,.62)*funkeln*wolke;
    if (tageslicht < 1.) EMISSION+=fensterlicht(texture(lichtkarte,fein).r,mix(c,vec3(c.g)*vec3(1.,.95,.55),schnee));
    if (tuempel>.01 && schnee<.95) {
        // Still water: hardly a wrinkle, the darker the steeper one looks into it.
        vec3 auge=mat3(INV_VIEW_MATRIX)*VIEW;
        vec2 kraus=textureLod(wellen,UV*.21+TIME*.02,stufe-2.3).rg-.5;
        vec3 spiegel=reflect(-auge,normalize(vec3(kraus.x*.05,1.,kraus.y*.05)));
        vec3 himmel=himmelsbild(spiegel,sonnenlicht,tageslicht,regen,0.);
        // Peat stains it brown: from above hardly any blue comes back.
        float flach=pow(1.-max(auge.y,0.),2.);
        himmel=mix(vec3(dot(himmel,vec3(.3,.5,.2)))*vec3(.95,.92,.84),himmel,max(.25+.6*flach,1.-tageslicht));
        EMISSION+=tuempel*(1.-schnee)*himmel*(.11+.85*flach)*(1.-.4*weg.b);
    }
    // Small puddles stay in the ruts after a shower.
    if (nass*nassstein>.02) {
        vec3 auge=mat3(INV_VIEW_MATRIX)*VIEW;
        float glanz=pow(1.-max(auge.y,0.),3.);
        EMISSION+=nass*nassstein*(.35+.65*korn.r)*glanz*himmelsbild(reflect(-auge,vec3(0.,1.,0.)),sonnenlicht,tageslicht,regen,0.)*.7;
        // At night the lantern lies on every wet stone.
        if (tageslicht<.9) EMISSION+=nass*nassstein*(.20+.80*korn.r)*(1.-tageslicht)*.16*lampenlicht((INV_VIEW_MATRIX*vec4(VERTEX,1.)).xyz,normalize(reflect(-auge,vec3(0.,1.,0.))+vec3(0.,.5,0.)));
    }
#ifndef TROCKEN
    // None on the bed of a brook or the lake: those are under water already.
    float trocken=(1.-smoothstep(.10,.30,COLOR.r))*smoothstep(.02,.08,hoehe);
    if (nass>.12 && max(band,hof.r)>.30 && hof.g<.2 && trocken>0.) {
        float rinne=pfad.w*(1.-smoothstep(.02,.14,abs(band-.64+rand*.05)));
        // How deep the hollow is: it fills from the bottom and dries from the rim.
        float mulde=.62*korn.r+.24*fleck.g+.13*rinne+.13*nass;
        // Between stones it stands in the joints first and only the deepest hollows cover them.
        mulde+=belegt*(.10-.17*steinhoch);
        float da=max(smoothstep(.40,.62,band),smoothstep(.50,.85,hof.r))*(1.-.45*fest*(1.-.8*belegt))*smoothstep(.10,.30,nass)*trocken;
        float wasser=smoothstep(.735,.775,mulde)*da;
        // Around each one a hem of mud.
        ALBEDO*=(1.-.34*smoothstep(.62,.73,mulde)*da)*(1.-wasser*.55);
        if (wasser>.004) {
            vec3 auge=mat3(INV_VIEW_MATRIX)*VIEW;
            vec2 kraus=textureGrad(wellen,UV*.63+TIME*.14,du*.63,dv*.63).rg-.5;
            // Single rings only as long as one can tell them apart.
            float nahe=1.-smoothstep(.02,.07,max(length(du),length(dv)));
            float tropft=regen>.015 && nahe>0. ? ringe(UV*1.6,TIME,regen)*nahe : 0.;
            vec3 n=normalize(vec3(kraus.x*(.05+regen*.3)+tropft*.2,1.,kraus.y*(.05+regen*.3)+tropft*.3));
            vec3 spiegel=reflect(-auge,n);
            float glanz=smoothstep(.95,.999,dot(spiegel,sonnenlicht));
            // One looks down on them from above: the sky lies on them, broken by the drops, and more of it the flatter one looks.
            vec3 reflex=himmelsbild(spiegel,sonnenlicht,tageslicht,regen,0.)*(.62+.75*(1.-auge.y))*(1.+.6*regen)+vec3(1.,.74,.35)*glanz*glanz*(1.-TRUEB);
            reflex=reflex*mix(1.,.45,texture(grund,FEINORT(UV+clamp(spiegel.xz*3.07,-.9,.9),aufschlag)).r)+vec3(.30,.34,.36)*tropft*(.12+.88*tageslicht);
            // Lanterns and lit windows lie in them as well.
            if (tageslicht<.99) reflex+=lampenlicht((INV_VIEW_MATRIX*vec4(VERTEX,1.)).xyz,normalize(spiegel+vec3(0.,.4,0.)))*.35;
            EMISSION=EMISSION*(1.-.6*wasser)+wasser*reflex*(.72-.42*weg.b);
        }
    }
#endif
#ifdef GEMALT
    fliesst*=1.-schnee;
    if (fliesst>.01) {
        // The sky lies on it, the sun breaks in the ripples.
        vec3 auge=mat3(INV_VIEW_MATRIX)*VIEW;
        vec3 n=normalize(vec3(kraeuseln.x*.55,1.,kraeuseln.y*.55));
        float fresnel=.05+.70*pow(1.-clamp(dot(n,auge),0.,1.),3.);
        float funke=pow(max(0.,dot(reflect(-auge,n),sonnenlicht)),90.)*(1.-TRUEB)*tageslicht;
        EMISSION+=fliesst*wolke*(himmelsbild(reflect(-auge,n),sonnenlicht,tageslicht,regen,0.)*fresnel*(.95-.45*weg.b)+vec3(1.,.90,.70)*funke*.55);
    }
#endif
    // The normal stays that of the mesh: the depth pass, which wants only that, then has nothing to work out here.
    ROUGHNESS = 1.;
    HIMMELSGABE
}
