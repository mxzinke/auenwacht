shader_type spatial;
// Lamps and torches light the dust, the sky is in its colour already.
render_mode cull_disabled, depth_draw_never, ambient_light_disabled, specular_disabled, shadows_disabled;
global uniform float tageslicht;
global uniform vec3 sonnenlicht;
uniform sampler2D rausch : filter_linear_mipmap,repeat_enable;
varying vec4 ton;
varying flat int art;
varying flat vec3 los;
varying flat vec3 faengt; // what it throws back of a torch
void vertex(){
    art=int(INSTANCE_CUSTOM.x);
    float t=INSTANCE_CUSTOM.y/max(.01,INSTANCE_CUSTOM.z);
    float r=INSTANCE_CUSTOM.w;
    vec2 d=VERTEX.xy;
    vec3 mitte=(VIEW_MATRIX*MODEL_MATRIX[3]).xyz;
    float a=1.-smoothstep(.42,1.,t);
    los=vec3(fract(float(INSTANCE_ID)*vec2(.618,.382)),t);
    vec3 licht=mix(vec3(.12,.22,.46),vec3(1.),tageslicht);
    vec3 trueb=mix(vec3(.15,.19,.28),vec3(1.),tageslicht);
    faengt=vec3(0.);
    if(art<4 || art==9 || art==10){
        // Road dust, flour, breath and snow dust.
        r*=.6+2.2*t;
        float gegen=max(dot(sonnenlicht,-INV_VIEW_MATRIX[2].xyz),0.);
        float gold=(1.-smoothstep(.15,.55,sonnenlicht.y))*tageslicht;
        vec3 c=art==0 ? vec3(.71,.49,.25) : (art==1 ? vec3(1.,.84,.53) : vec3(.78,.89,1.));
        ton=vec4(c*licht+vec3(1.48,.78,.26)*gold*(.18+gegen*gegen),a*smoothstep(0.,.11,t)*(art==2 ? .085 : .46)); // Breath is a haze, not a ball of wool.
        if(art==2){
            // Breath has no colour of its own: grey in the dark, and warm before a lantern.
            faengt=vec3(.62,.60,.58);
            ton.rgb=c*trueb+vec3(1.48,.78,.26)*gold*(.18+gegen*gegen);
        }
        if(art==10){
            // Steam off hot water: tall wisps that never close into a ball.
            d.y*=1.7;
            faengt=vec3(.62,.60,.58);
            ton=vec4(vec3(.86,.90,.94)*trueb+vec3(1.48,.78,.26)*gold*(.18+gegen*gegen),a*smoothstep(0.,.35,t)*.15);
        }
        if(art==9){
            // Kicked up in a fight: a low burst that hides the foot for a moment.
            d.y*=.86;
            faengt=vec3(.50,.40,.29);
            ton=vec4(faengt*trueb+vec3(.62,.36,.15)*gold*(.15+gegen*gegen),a*smoothstep(0.,.06,t)*.36);
        }
        if(art==0){
            // What feet stir up stays low and thin; only step after step makes it a trail.
            r*=1.+.55*fract(float(INSTANCE_ID)*.618);
            d.y*=.5;
            faengt=vec3(.52,.40,.27);
            ton=vec4(faengt*trueb+vec3(.62,.36,.15)*gold*(.15+gegen*gegen),a*smoothstep(0.,.2,t)*.17);
        }
    } else if(art==4){
        ton=vec4(5.,1.43-.87*t,.075,a);
        d.y*=1.52;
    } else if(art==7){
        ton=vec4(.95,.69,.38,a*smoothstep(0.,.16,t));
        d.x*=.18+.82*abs(sin(TIME*42.+float(INSTANCE_ID)));
        float lage=float(INSTANCE_ID)*2.4+.9*sin(INSTANCE_CUSTOM.y*6.+float(INSTANCE_ID));
        d=mat2(vec2(cos(lage),sin(lage)),vec2(-sin(lage),cos(lage)))*d;
    } else if(art==8){
        ton=vec4(licht*vec3(1.35,.86,.27),a);
        d.x*=1.77;
    } else if(art==11){
        ton=vec4(trueb*vec3(1.25,1.17,1.02),a*.5);
        d.y*=3.;
    } else {
        d.y*=art==6 ? 4.1 : 1.8;
        ton=vec4(licht*vec3(.62,1.12,1.42),a*.82);
    }
    POSITION=PROJECTION_MATRIX*vec4(mitte+vec3(d*r,0.),1.);
}
void light(){
    // From all sides alike: a cloud has no face.
    if(!LIGHT_IS_DIRECTIONAL) DIFFUSE_LIGHT+=ATTENUATION*LIGHT_COLOR*.16;
}
void fragment(){
    vec2 d=abs(UV-.5);
    float f=1.-smoothstep(.14,.49,length(d));
    if(art<4 || art==9 || art==10){
        // No two puffs alike, and each one comes apart as it drifts.
        float w=los.x*6.283;
        vec2 u=mat2(vec2(cos(w),sin(w)),vec2(-sin(w),cos(w)))*(UV-.5);
        float grob=texture(rausch,u*.45+los.xy).r;
        float fein=texture(rausch,u*.95+los.yx+(grob-.5)*.4+los.z*.12).r;
        float huelle=1.-smoothstep(.05,1.,length(d)*2.+(grob-.5)*.8);
        if(art==9){
            // Knocked loose, not blown up: ragged from the first moment, in rags at the end.
            float fetzen=texture(rausch,u*2.1+los.xy*3.+(fein-.5)*.5).r;
            huelle=1.-smoothstep(.0,.96,length(u)*2.+(grob-.5)*1.7+(fetzen-.5)*.7);
            huelle*=smoothstep(.5,.38,max(d.x,d.y));
            fein=mix(fein,fetzen,.5);
        }
        if(art==10) huelle*=.72+.56*(texture(rausch,u*1.7+los.yx*2.-vec2(0.,los.z*.2)).r-.5)*2.;
        f=smoothstep(.08+.42*los.z,(art==9 ? .86 : .62)+.42*los.z,huelle*(.4+1.1*(grob*.4+fein*.6)));
    }
    if(art==7){
        // A moth: broad wings before, small ones behind, a dark body between them.
        vec2 p=vec2(d.x,UV.y-.5);
        float vorn=length(mat2(vec2(.88,.48),vec2(-.48,.88))*(p-vec2(.21,-.10))*vec2(4.2,7.6));
        float hinten=length((p-vec2(.13,.10))*vec2(7.2,7.));
        float leib=length(p*vec2(26.,5.4));
        f=1.-smoothstep(.86,1.04,min(min(vorn,hinten),leib));
        f*=mix(.62,1.,smoothstep(.75,.45,vorn)*step(vorn,hinten)+.3*step(hinten,vorn));
        if(leib<1.) f*=.8;
    }
    ALBEDO=faengt;
    EMISSION=ton.rgb;
    ALPHA=f*ton.a;
}
