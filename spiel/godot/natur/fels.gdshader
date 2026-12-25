shader_type spatial;
render_mode world_vertex_coords,cull_disabled,specular_disabled;
#include "wiese.gdshaderinc"
#include "gestein.gdshaderinc"
uniform sampler2D wege : repeat_disable,filter_linear;
uniform sampler2D grund : repeat_disable,filter_linear;
uniform sampler2D strassen : repeat_disable,filter_linear;
uniform sampler2D erze : repeat_disable,filter_linear;
varying vec3 ort;
varying vec3 flanke;
varying float ueber;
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
    // Beds and cracks stand out from the stone, not only painted on: the light finds them.
    float nah=1.-smoothstep(25.,70.,-VERTEX.z);
    if (nah>.01) {
        vec4 grob=dreiseitig(ort*.21,n);
        vec4 fein=dreiseitig(ort*.67+.3,n);
        // Level beds, each a little further out than the one above.
        float bank=fract(ort.y*1.05+.10*grob.r+.12*sin(ort.x*.9+ort.z*.7));
        float hoch=(.10*grob.r-.09*grob.g+.028*fein.r-.022*fein.g+.05*smoothstep(.0,.16,bank)*(1.-.6*bank))*nah;
        vec3 dx=dFdx(ort),dy=dFdy(ort);
        vec3 a=cross(dy,n),b=cross(n,dx);
        float det=dot(dx,a);
        n=normalize(abs(det)*n-sign(det)*(dFdx(hoch)*a+dFdy(hoch)*b)*1.05);
    }
    vec3 stein=steinfarbe(ort,n,.55)*COLOR.rgb;
    // Grass and moss climb a hand's breadth.
    stein*=.62+.38*smoothstep(-.05,.45,ueber);
    NORMAL=mat3(VIEW_MATRIX)*n;
    ALBEDO=mond(mix(stein*(1.-nass*.26),schneeton(),schnee*smoothstep(.30,.72,n.y+.12*rauh(ort))));
    ROUGHNESS=.97;
}
