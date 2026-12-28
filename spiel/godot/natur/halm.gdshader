shader_type spatial;
render_mode world_vertex_coords,cull_disabled,vertex_lighting,ambient_light_disabled,specular_disabled;
#include "res://natur/fuge.gdshaderinc"
#include "wiese.gdshaderinc"
uniform sampler2D wege : repeat_disable,filter_linear;
uniform sampler2D grund : repeat_disable,filter_linear;
uniform sampler2D erze : repeat_disable,filter_linear;
uniform sampler2D liegt : repeat_disable,filter_linear;
uniform float reicht=48.;

#include "res://natur/sonne.gdshaderinc"
void vertex(){
    vec3 fuss=MODEL_MATRIX[3].xyz;
    float wurf=fract(dot(fuss.xz,vec2(.736,.367)));
    // Gone in the distance and under snow. Whoever is, needs to ask nothing else.
    float k=1.-smoothstep(.66,1.,distance(CAMERA_POSITION_WORLD,fuss)/reicht+.12*wurf);
    k*=1.-smoothstep(.3,.9,schnee);
    vec2 p=LANDORT(fuss.xz);
    vec4 weg=vec4(0.), hof=vec4(0.), g=vec4(0.);
    vec2 q=vec2(0.);
    if (k>0.) {
        weg=textureLod(wege,p,0.);
        q=FEINORT(fuss.xz,seite_bei(fuss.xz));
        hof=textureLod(grund,q,0.);
        g=textureLod(garten,p,0.);
        vec2 ader=textureLod(erze,p,0.).ga;
        float rand=.05+wurf*.30;
        // Shorter towards the path, short on the green between the houses.
        k*=1.-smoothstep(rand,rand+.10,max(weg.r,hof.r*.8));
        k*=1.-smoothstep(.0,.2,max(ader.x,ader.y)-wurf*.7);
        k*=(1.-.52*g.g)*(1.-.5*g.r)*(1.+.55*g.a);
        k*=1.-.7*smoothstep(.2,.5,weg.b);
        k*=1.-.92*textureLod(liegt,q,0.).r;
    }
    // Trodden, mown, snowed in or too far away: nothing left to paint.
    if (k<=0.) VERTEX=fuss;
    else {
        float h=VERTEX.y-fuss.y;
        VERTEX=mix(fuss,VERTEX,clamp(k*1.6,0.,1.));
        VERTEX.y=fuss.y+h*k;
        vec2 biegt=wiegt(fuss.xz,1.72,1.43)*.075*UV.x*UV.x*k;
        VERTEX.xz+=biegt;
        VERTEX.y-=dot(biegt,biegt)*1.2;
        // Same tint as the ground, so that the last blades leave no edge.
        vec3 c=wiesenton(fuss.xz,g)*(.90+.2*wurf);
        c*=mix(vec3(.66,.70,.66),vec3(1.42,1.34,1.10),UV.x);
        c=geschaut(c,fuss.xz);
        COLOR.rgb*=c*(1.-.42*weg.b)*wolkenschatten(fuss.xz)*(1.-.24*nass)*(1.-.5*max(hof.a*(1.-hof.g),weg.g*(1.-smoothstep(.0,.10,hof.r))));
    }
    NORMAL=sonnenlicht;
}
void fragment(){
    AO=FUGE;
    SPECULAR=0.;
    FOG=dunstig(VERTEX,INV_VIEW_MATRIX,sonnenlicht);
    NORMAL=mat3(VIEW_MATRIX)*vec3(0.,1.,0.);
    ALBEDO=mond(COLOR.rgb);
    ROUGHNESS=1.;
    BELICHTE
}
