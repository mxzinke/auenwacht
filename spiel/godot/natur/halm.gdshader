shader_type spatial;
render_mode world_vertex_coords,cull_disabled,specular_disabled;
#include "wiese.gdshaderinc"
uniform sampler2D wege : repeat_disable,filter_linear;
uniform sampler2D grund : repeat_disable,filter_linear;
uniform sampler2D erze : repeat_disable,filter_linear;
uniform sampler2D liegt : repeat_disable,filter_linear;
uniform float reicht=48.;

void vertex(){
    vec3 fuss=MODEL_MATRIX[3].xyz;
    vec2 p=fuss.xz/256.+.5;
    vec4 weg=textureLod(wege,p,0.);
    vec4 hof=textureLod(grund,p,0.);
    vec2 ader=textureLod(erze,p,0.).ga;
    vec4 g=textureLod(garten,p,0.);
    float wurf=fract(dot(fuss.xz,vec2(.736,.367)));
    float rand=.05+wurf*.30;
    // Shorter towards the path, short on the green between the houses, gone in the distance.
    float k=1.-smoothstep(rand,rand+.10,max(weg.r,hof.r*.8));
    k*=1.-smoothstep(.1,.4,weg.g);
    k*=1.-smoothstep(.0,.2,max(ader.x,ader.y)-wurf*.7);
    k*=(1.-.52*g.g)*(1.-.5*g.r)*(1.+.55*g.a);
    k*=1.-smoothstep(.66,1.,distance(CAMERA_POSITION_WORLD,fuss)/reicht+.12*wurf);
    k*=1.-smoothstep(.3,.9,schnee);
    k*=1.-.7*smoothstep(.2,.5,weg.b);
    k*=1.-.92*textureLod(liegt,p,0.).r;
    float h=VERTEX.y-fuss.y;
    VERTEX=mix(fuss,VERTEX,clamp(k*1.6,0.,1.));
    VERTEX.y=fuss.y+h*k;
    float a=TIME*1.72+dot(fuss.xz,vec2(1.17,.82));
    VERTEX.xz+=wind*(sin(a)+.21*sin(a*3.1))*.055*UV.x*UV.x*k;
    // Same tint as the ground, so that the last blades leave no edge.
    vec3 c=wiesenton(fuss.xz,g)*(.90+.2*wurf);
    c*=mix(vec3(.66,.70,.66),vec3(1.42,1.34,1.10),UV.x);
    c=geschaut(c,fuss.xz);
    COLOR.rgb*=c*(1.-.42*weg.b)*wolkenschatten(fuss.xz)*(1.-.24*nass)*(1.-.5*hof.a*(1.-hof.g));
}
void fragment(){
    SPECULAR=0.;
    NORMAL=mat3(VIEW_MATRIX)*vec3(0.,1.,0.);
    ALBEDO=mond(COLOR.rgb);
    ROUGHNESS=1.;
}
