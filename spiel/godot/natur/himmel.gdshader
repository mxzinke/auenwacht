shader_type sky;
global uniform float tageslicht;
global uniform vec3 sonnenlicht;
global uniform float regen;
global uniform vec2 wind;
uniform sampler2D windbild : repeat_enable,filter_linear_mipmap;
// What the sky and the ground send back into the shade, from above, from the rim and from below.
uniform vec3 oben=vec3(.4);
uniform vec3 rand=vec3(.3);
uniform vec3 unten=vec3(.15);
uniform vec3 schein=vec3(0.);
uniform sampler2D feld : repeat_enable,filter_linear_mipmap;
// Billows of heaped cloud, flat below and round on top.
float ballen(vec2 p,float h){
    float gross=textureLod(feld,p*vec2(.5,.9),1.).g;
    float rund=textureLod(feld,p*vec2(1.,1.8),0.).b;
    return smoothstep(.0,.05,h)*(gross*.75+rund*.62)-.55*smoothstep(.16,.62,h);
}
void sky(){
    if (AT_CUBEMAP_PASS) {
        float y=EYEDIR.y;
        vec3 l=mix(rand,oben,smoothstep(.02,.75,y));
        l=mix(l,unten,smoothstep(.02,-.35,y));
        // The half of the sky where the sun or the moon stands is brighter, and so are the clouds.
        l+=schein*pow(clamp(dot(EYEDIR,sonnenlicht)*.5+.5,0.,1.),5.)*smoothstep(-.25,.1,y);
        l*=1.+.30*smoothstep(.45,.75,ballen(vec2(atan(EYEDIR.x,EYEDIR.z)/6.28318*2.,y*.62),max(y,0.)))*step(0.,y);
        COLOR=l;
    } else {
    float h=max(EYEDIR.y,0.);
    float d=clamp(dot(EYEDIR,sonnenlicht),0.,1.);
    float abend=1.-smoothstep(.07,.53,sonnenlicht.y);
    vec3 blass=mix(vec3(.56,.78,.98),vec3(1.,.56,.27),abend);
    vec3 tag=mix(blass,vec3(.10,.36,.70),smoothstep(.0,.30,h));
    vec2 p=vec2(atan(EYEDIR.x,EYEDIR.z)/6.28318*2.+TIME*.0011,h*.62);
    float w=ballen(p,h);
    float licht=ballen(p+vec2(.012*sign(sonnenlicht.x),.030),h+.03);
    float dicht=smoothstep(.65,.755,w+.10*smoothstep(.10,.34,h));
    vec3 wolke=mix(vec3(1.75,1.64,1.44),vec3(.66,.74,.90),smoothstep(-.03,.10,licht-.64)*.85);
    wolke=mix(wolke,wolke*vec3(1.08,.72,.50),abend);
    tag=mix(tag,wolke,dicht*(1.-.35*smoothstep(.0,.05,.05-h)));
    vec3 nacht=mix(vec3(.030,.048,.110),vec3(.006,.010,.040),h);
    vec2 g=EYEDIR.xz/(1.+h)*184.;
    vec2 r=textureLod(windbild,(floor(g)+.5)/1024.,0.).ba;
    vec2 abstand=fract(g)-.18-.64*r;
    float stern=1.-smoothstep(.018,.138,length(abstand));
    nacht+=vec3(.62,.70,1.)*stern*smoothstep(.81,.98,r.x)*smoothstep(.06,.41,h)*(1.-dicht);
    nacht=mix(nacht,vec3(.060,.075,.140),dicht*.6);
    nacht+=vec3(.16,.22,.36)*pow(d,188.);
    vec3 disk=mix(vec3(.62,.74,1.),vec3(1.,.78,.44),tageslicht);
    COLOR=mix(nacht,tag,tageslicht)+disk*(smoothstep(.9997,.9999,d)*3.+pow(d,88.)*.64);
    float west=pow(max(0.,-EYEDIR.x)*smoothstep(0.,.6,-sonnenlicht.x),5.)*(1.-smoothstep(.02,.42,h));
    COLOR+=vec3(.80,.28,.09)*west*(1.-smoothstep(.09,.43,sonnenlicht.y))*smoothstep(0.,.18,tageslicht);
    COLOR=mix(COLOR,vec3(.52,.55,.58)*(.06+tageslicht)*(.85+.3*w),regen*.8);
    }
}
