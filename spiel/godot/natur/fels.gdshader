shader_type spatial;
render_mode world_vertex_coords,cull_disabled,specular_disabled;
#include "res://natur/fuge.gdshaderinc"
global uniform vec3 sonnenlicht;
#include "wiese.gdshaderinc"
#include "gestein.gdshaderinc"
uniform sampler2D wege : repeat_disable,filter_linear;
uniform sampler2D grund : repeat_disable,filter_linear;
uniform sampler2D strassen : repeat_disable,filter_linear;
uniform sampler2D erze : repeat_disable,filter_linear;
varying vec3 ort;
varying vec3 flanke;
varying float ueber;
#include "res://natur/luftlicht.gdshaderinc"
void vertex(){
    vec3 fuss=MODEL_MATRIX[3].xyz;
    vec2 p=fuss.xz/256.+.5;
    vec4 weg=textureLod(wege,p,0.);
    vec4 hof=textureLod(grund,p,0.);
    vec4 bau=textureLod(strassen,p,0.);
    // Metres inside of a road; under a bridge nothing big grows either.
    float strasse=(max(bau.r,max(bau.g,bau.b))-.5)*5.;
    vec2 ader=textureLod(erze,p,0.).ga;
    float wurf=fract(dot(fuss.xz,vec2(.736,.367)));
    float k=1.-smoothstep(.10+wurf*.2,.22+wurf*.2,max(weg.r,weg.g));
    // A boulder keeps its whole width away from walls and fences.
    float dick=length(MODEL_MATRIX[0].xyz);
    float eng=0.;
    if (dick>.6) for (int i=0;i<8;i++) {
        float a=float(i)*.785;
        vec4 h=textureLod(grund,p+vec2(sin(a),cos(a))*dick*1.05/256.,0.);
        eng=max(eng,max(h.r,step(.008,h.b)));
    }
    if(eng>.5) k=0.;
    if(hof.b>.008 || hof.r>.22 || strasse>-.9 || bau.a>.1) k=0.;
    ueber=VERTEX.y-fuss.y;
    VERTEX=mix(fuss-vec3(0.,.2,0.),VERTEX,k);
    COLOR.rgb*=mix(vec3(.90,.93,1.),vec3(1.06,1.,.92),fract(wurf*7.3))*wolkenschatten(fuss.xz);
    COLOR.rgb*=mix(vec3(1.),mix(vec3(.16,.17,.20),vec3(1.10,.60,.40),step(ader.y,ader.x)),smoothstep(.06,.39,max(ader.x,ader.y)));
    ort=VERTEX;
    flanke=NORMAL;
}
void fragment(){
    SPECULAR=0.;
    vec3 n=normalize(FRONT_FACING ? NORMAL : -NORMAL);
    n=mat3(INV_VIEW_MATRIX)*n;
    vec3 glatt=n;
    float nah=1.-smoothstep(25.,70.,-VERTEX.z);
    if (nah>.01) n=felsrelief(ort,n,nah);
    vec3 stein=steinfarbe(ort,n,.55)*COLOR.rgb;
    // Grass and moss climb a hand's breadth.
    stein*=.62+.38*smoothstep(-.05,.45,ueber);
    float weiss=schnee*felsschnee(ort,glatt,n);
    NORMAL=mat3(VIEW_MATRIX)*normalize(mix(n,glatt,.8*weiss));
    ALBEDO=mond(mix(stein*(1.-nass*.26),schneeton(),weiss));
    vec3 rand=fugenwert(SCREEN_UV,VIEWPORT_SIZE);
    AO=rand.x;
    ROUGHNESS=.97;
    IRRADIANCE=himmelslicht(mat3(INV_VIEW_MATRIX)*NORMAL);
    KANTEN(rand,NORMAL,mat3(VIEW_MATRIX)*glatt)
}
