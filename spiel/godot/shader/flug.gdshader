shader_type particles;
render_mode disable_force, disable_velocity;
global uniform vec2 wind;
// CUSTOM contains kind, elapsed time, lifetime and diameter in metres.
void start(){
    if (RESTART_CUSTOM) ACTIVE=false;
}
void process(){
    CUSTOM.y+=DELTA;
    if(CUSTOM.y>=CUSTOM.z) ACTIVE=false;
    int art=int(CUSTOM.x);
    float t=CUSTOM.y;
    if(art==5 || art==6 || art==8 || art==11){
        VELOCITY.y-=9.81*DELTA;
    } else if(art!=7) {
        VELOCITY.xz+=wind*DELTA*.30;
        if(art==4) VELOCITY.y-=.91*DELTA;
        if(art==9) VELOCITY*=exp(-3.4*DELTA);
    }
    TRANSFORM[3].xyz+=VELOCITY*DELTA;
    if(art==7){
        float a=t*3.4+float(INDEX)*4.8;
        // Round the light, but never twice the same way: it swerves, drops and comes back.
        float b=a*2.73+float(INDEX)*1.9;
        TRANSFORM[3].xyz+=DELTA*vec3(cos(a)*1.14+cos(b)*.7,.45*cos(2.4*a)+.35*sin(b*1.3),sin(a)*1.14-sin(b)*.7);
    }
}
