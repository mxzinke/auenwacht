shader_type spatial;
render_mode cull_disabled,vertex_lighting,ambient_light_disabled,specular_disabled;
#include "res://natur/fuge.gdshaderinc"
uniform sampler2D tuch : source_color, filter_linear_mipmap,repeat_enable;
uniform sampler2D relief : hint_normal, filter_linear_mipmap,repeat_enable;
instance uniform float blass=0.;
// The dye of this one person, for the cloth on top and the one below, as a factor on the painted colour.
instance uniform vec3 farbe_oben=vec3(1.);
instance uniform vec3 farbe_unten=vec3(1.);
// On a head only what is painted in this colour takes the dye: the hood, not the hair.
instance uniform vec3 kopf_alt=vec3(0.);
#include "res://natur/stand.gdshaderinc"
// Every pair of eyes blinks at its own time. While somebody talks, the mouth moves.
instance uniform float person=0.;
instance uniform float spricht=0.;
// Whoever has stood in a raid keeps a scar.
instance uniform float narbe=0.;
// Below zero the eyes are shut: asleep or dead. See Figur::beginne.
// How wet the clothes are, 0 to 1.
instance uniform float trieft=0.;
// How much blood is on them, 0 to 1.
instance uniform float blutet=0.;
varying float lid;
varying float mund;

#include "res://natur/sonne.gdshaderinc"
void vertex() {
    float t=TIME+person*7.31;
    float takt=3.1+1.9*fract(person*.618);
    float f=mod(t,takt);
    // Now and then twice in a row.
    float zwei=step(.7,fract(floor(t/takt)*.37+person));
    lid=max(1.-smoothstep(.0,.075,abs(f-.09)),zwei*(1.-smoothstep(.0,.075,abs(f-.37))));
    lid=spricht<-.5 ? 1. : lid;
    mund=max(spricht,0.)*max(0.,sin(t*8.7)*.6+sin(t*13.9+person)*.55)*smoothstep(-.35,.1,sin(t*1.9+person));
    SONNENWAERTS
}

void fragment() {
    SEITE
    AO=FUGE;
    vec2 ort=UV;
    bool haut=UV.y>.75;
    float schwarz=0.;
    float wunde=0.;
    if (haut) {
        // Six heads share a tile; q runs over one painted head of 512 by 512.
        vec2 q=mod(fract(UV*4.)*512.,vec2(170.,256.))*vec2(512./170.,2.);
        float auge=abs(abs(q.x-256.)-60.);
        // The lid comes down: skin from below the eye, and a line of lashes.
        float zu=mix(172.,212.,lid);
        if (lid>.05 && auge<38. && q.y>174. && q.y<zu) ort.y+=(228.-q.y+(q.y-174.)*.1)/2048.*.5;
        schwarz=step(auge,31.)*lid*(1.-smoothstep(2.,6.,abs(q.y-zu+auge*auge*.006)));
        vec2 m=(q-vec2(256.,321.))/vec2(27.,4.+17.*mund);
        schwarz=max(schwarz,step(.08,mund)*(1.-smoothstep(.75,1.05,length(m))));
        // From the cheekbone down to the jaw, thin at both ends.
        vec2 weg=vec2(-22.,72.);
        vec2 von=q-vec2(178.,232.);
        float t=clamp(dot(von,weg)/dot(weg,weg),0.,1.);
        wunde=narbe*(1.-smoothstep(1.5,4.5+3.*sin(t*3.14),length(von-weg*t)+3.*(1.-sin(t*3.14))));
    }
    // At the rim of a triangle the values run past their ends. One such pixel, and the glow makes a halo of it.
    vec2 lage=clamp(UV2,0.,1.);
    vec3 gugel=kopf_alt.r>0. && !haut && distance(COLOR.rgb,kopf_alt)<.02 ? farbe_oben : vec3(1.);
    vec3 c=min(texture(tuch,ort).rgb*clamp(COLOR.rgb,0.,1.)*mix(vec3(1.),farbe_oben,lage.x)*mix(vec3(1.),farbe_unten,lage.y)*gugel,vec3(1.));
    c=mix(c,vec3(.075,.018,.014),schwarz);
    // The inside of a skirt or a sleeve lies in its own shade. Eyes are looked at from behind as well.
    if(!FRONT_FACING && !haut) c*=.42;
    c=mix(c,vec3(.50,.16,.12),wunde*.8);
    // Rain soaks in from the shoulders down, the cloth goes deep and heavy. On skin it only runs off.
    float nasser=0.;
    if (trieft>0.) {
        float oben=(mat3(INV_VIEW_MATRIX)*NORMAL).y;
        nasser=smoothstep(.0,.7,trieft*(1.05+.45*oben));
        c*=mix(vec3(1.),haut ? vec3(.93,.91,.90) : vec3(.52,.53,.57),nasser);
    }
    // Washed out and a little dusty.
    float grau=dot(c,vec3(.3,.5,.2));
    c=mix(c,mix(c,vec3(1.04,.97,.86)*(grau*.9+.03),.62),blass*(1.-.6*nasser));
    if(tageslicht<1.) {
        // Lift the moon-facing edge of a fold in reflected light only.
        vec3 n=mat3(INV_VIEW_MATRIX)*NORMAL;
        float saum=clamp(1.-abs(dot(NORMAL,VIEW)),0.,1.);
        float oben=smoothstep(-.4,.74,n.y);
        float mond=smoothstep(-.33,.81,dot(n,sonnenlicht));
        // Narrow, or a whole panel of a skirt seen aslant is one pale edge. Dark cloth gives back less.
        saum*=saum;
        vec3 kante=vec3(.11,.18,.24)*saum*saum*(.29+.71*mond)*min(c*2.4,vec3(1.));
        c=mix(c,c*(1.15+.37*oben)+kante+.035*oben,1.-tageslicht);
    }
    ALBEDO=c;
    vec2 falten=texture(relief,UV).rg;
    // One tells the edge light to stay away: on something as small as a head all is edge.
    ROUGHNESS=1.;
    if (haut) {
        // Light goes a little way into skin and comes back red.
        vec3 n=mat3(INV_VIEW_MATRIX)*NORMAL;
        float rand=clamp(1.-abs(dot(NORMAL,VIEW)),0.,1.);
        float sonne=clamp(dot(n,sonnenlicht)*.5+.62,0.,1.);
        EMISSION=c*vec3(.30,.105,.05)*sonne*(.55+.75*rand*rand)*mix(.22,1.,tageslicht);
    }
    SPECULAR=0.;
    if(COLOR.a<.5) {
        // Hammered steel mirrors a bright sky above a dark horizon.
        vec3 beule=normalize(NORMAL+.05*sin(vec3(UV.y,UV.x,UV.y+UV.x)*620.));
        vec3 r=mat3(INV_VIEW_MATRIX)*reflect(-VIEW,beule);
        float himmel=smoothstep(-.12,.62,r.y);
        float boden=smoothstep(.05,-.75,r.y);
        float glanz=pow(max(dot(r,sonnenlicht),0.),34.);
        ALBEDO=COLOR.rgb*(.16+.42*himmel+.13*boden)+glanz*vec3(.62,.58,.48)*mix(.3,1.,tageslicht);
        NORMAL=beule;
        falten=vec2(.5);
        ROUGHNESS=.4;
    }
    else if(COLOR.a<.85) {
        // Mail: rows of rings, each hanging in the one above. From afar only the grey of it is left.
        vec2 k=UV*vec2(430.,520.);
        k.x+=.5*mod(floor(k.y),2.);
        vec2 z=fract(k)-.5;
        float nah=1.-smoothstep(.25,.7,fwidth(k.y));
        float ring=1.-smoothstep(.09,.2,abs(length(z)-.36));
        float hell=mix(.62,mix(.24,.95,ring),nah);
        vec3 n=normalize(NORMAL+vec3(z.x,-z.y,0.)*ring*nah*.9);
        vec3 r=mat3(INV_VIEW_MATRIX)*reflect(-VIEW,n);
        float himmel=smoothstep(-.35,.75,r.y);
        ALBEDO=COLOR.rgb*vec3(1.1,1.,.88)*hell*(.5+.6*himmel)+pow(max(dot(r,sonnenlicht),0.),18.)*vec3(.34,.32,.27)*hell*mix(.3,1.,tageslicht);
        NORMAL=n;
        falten=vec2(.5);
        ROUGHNESS=.55;
    }
    if(blutet>0. && !haut && COLOR.a>.5) {
        // Blots no wider than a hand where the blades went in, frayed, darkest in the middle.
        vec2 f=UV*47.+person*vec2(1.7,2.3);
        vec2 z=f+.4*sin(f.yx*2.7+person)+.17*sin(f.yx*7.9+1.)+.07*sin(f*23.);
        float hof=(sin(z.x*1.31)*sin(z.y*1.13)+sin(z.x*.53+1.7)*sin(z.y*.61+person))*.5;
        float g=mix(.90,.36,blutet);
        float satt=smoothstep(g,g+.12,hof)*(1.-.4*trieft);
        ALBEDO=mix(ALBEDO,vec3(.070,.005,.004)*mix(1.,.55,smoothstep(g+.05,g+.35,hof)),satt*.88);
    }
    NORMAL=erhaben(NORMAL,TANGENT,BINORMAL,falten,1.);
    BELICHTE
}
