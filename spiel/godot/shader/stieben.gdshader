shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_never;
global uniform float tageslicht;
global uniform vec3 sonnenlicht;
uniform sampler2D rausch : filter_linear_mipmap,repeat_enable;
varying vec4 ton;
varying flat int art;
varying flat vec3 los;
void vertex(){
    art=int(INSTANCE_CUSTOM.x);
    float t=INSTANCE_CUSTOM.y/max(.01,INSTANCE_CUSTOM.z);
    float r=INSTANCE_CUSTOM.w;
    vec2 d=VERTEX.xy;
    vec3 mitte=(VIEW_MATRIX*MODEL_MATRIX[3]).xyz;
    float a=1.-smoothstep(.42,1.,t);
    los=vec3(fract(float(INSTANCE_ID)*vec2(.618,.382)),t);
    vec3 licht=mix(vec3(.12,.22,.46),vec3(1.),tageslicht);
    if(art<4 || art==9){
        // Road dust, flour, breath and snow dust.
        r*=.6+2.2*t;
        float gegen=max(dot(sonnenlicht,-INV_VIEW_MATRIX[2].xyz),0.);
        float gold=(1.-smoothstep(.15,.55,sonnenlicht.y))*tageslicht;
        vec3 c=art==0 ? vec3(.71,.49,.25) : (art==1 ? vec3(1.,.84,.53) : vec3(.78,.89,1.));
        ton=vec4(c*licht+vec3(1.48,.78,.26)*gold*(.18+gegen*gegen),a*smoothstep(0.,.11,t)*(art==2 ? .19 : .46)); // Breath is a haze, not a ball of wool.
        if(art==9){
            // Kicked up in a fight: a low burst that hides the foot for a moment.
            d.y*=.62;
            ton=vec4(vec3(.50,.40,.29)*licht+vec3(.62,.36,.15)*gold*(.15+gegen*gegen),a*smoothstep(0.,.06,t)*.36);
        }
        if(art==0){
            // What feet stir up stays low and thin; only step after step makes it a trail.
            r*=1.+.55*fract(float(INSTANCE_ID)*.618);
            d.y*=.5;
            ton=vec4(vec3(.52,.40,.27)*licht+vec3(.62,.36,.15)*gold*(.15+gegen*gegen),a*smoothstep(0.,.2,t)*.17);
        }
    } else if(art==4){
        ton=vec4(5.,1.43-.87*t,.075,a);
        d.y*=1.52;
    } else if(art==7){
        ton=vec4(1.75,1.12,.42,a*smoothstep(0.,.16,t));
        d.x*=.18+.82*abs(sin(TIME*42.+float(INSTANCE_ID)));
    } else if(art==8){
        ton=vec4(licht*vec3(1.35,.86,.27),a);
        d.x*=1.77;
    } else {
        d.y*=art==6 ? 4.1 : 1.8;
        ton=vec4(licht*vec3(.62,1.12,1.42),a*.82);
    }
    POSITION=PROJECTION_MATRIX*vec4(mitte+vec3(d*r,0.),1.);
}
void fragment(){
    vec2 d=abs(UV-.5);
    float f=1.-smoothstep(.14,.49,length(d));
    if(art<4 || art==9){
        // No two puffs alike, and each one comes apart as it drifts.
        float grob=texture(rausch,UV*.45+los.xy).r;
        float fein=texture(rausch,UV*.95+los.yx+(grob-.5)*.4+los.z*.12).r;
        float huelle=1.-smoothstep(.05,1.,length(d)*2.+(grob-.5)*.8);
        f=smoothstep(.08+.42*los.z,.62+.42*los.z,huelle*(.4+1.1*(grob*.4+fein*.6)));
    }
    if(art==7) f=1.-smoothstep(.14,.24,length(vec2(d.x-.25,d.y+d.x*.42-.22)));
    ALBEDO=ton.rgb;
    ALPHA=f*ton.a;
}
