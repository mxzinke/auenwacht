shader_type spatial;
render_mode world_vertex_coords,cull_disabled,specular_disabled;
#include "mond.gdshaderinc"
global uniform float schnee;
global uniform float nass;
uniform sampler2D wege : repeat_disable,filter_linear;
uniform sampler2D grund : repeat_disable,filter_linear;
uniform sampler2D erze : repeat_disable,filter_linear;
uniform sampler2D windbild : repeat_enable,filter_linear_mipmap;
uniform sampler2D kies : source_color,repeat_enable,filter_linear_mipmap;
varying vec3 ort;
varying vec3 flanke;
void vertex(){
    vec3 fuss=MODEL_MATRIX[3].xyz;
    vec2 p=fuss.xz/256.+.5;
    vec4 weg=textureLod(wege,p,0.);
    vec4 hof=textureLod(grund,p,0.);
    vec2 ader=textureLod(erze,p,0.).ga;
    if(hof.b>.02 || hof.r>.22 || weg.r>.21+fract(dot(fuss.xz,vec2(.736,.367)))*.23 || weg.g>.18) VERTEX=fuss;
    float los=fract(dot(fuss.xz,vec2(.237,.663)));
    COLOR.rgb*=mix(vec3(.74,.82,.91),vec3(1.,.92,.81),los);
    ort=VERTEX;
    flanke=NORMAL;
    COLOR.rgb*=mix(vec3(1.),mix(vec3(.11,.14,.18),vec3(1.38,.49,.21),step(ader.y,ader.x)),smoothstep(.06,.39,max(ader.x,ader.y)));
}
void fragment(){
    vec3 n=normalize(flanke);
    vec3 w=n*n;
    w*=w;
    w/=dot(w,vec3(1.));
    // Blend in world space so the grain keeps its scale all the way round the outcrop.
    vec3 p=ort*.245;
    vec4 m=texture(windbild,p.yz)*w.x+texture(windbild,p.xz)*w.y+texture(windbild,p.xy)*w.z;
    vec3 kiesel=texture(kies,p.yz*.65).rgb*w.x+texture(kies,p.xz*.65).rgb*w.y+texture(kies,p.xy*.65).rgb*w.z;
    float h=dot(ort,vec3(.29,2.38,-.24))+.59*m.r+.084*m.g;
    float schicht=fract(h);
    float spalt=1.-smoothstep(.014,.067+fwidth(h),abs(schicht-.31));
    spalt*=smoothstep(.24,.57,m.g)*(1.-smoothstep(.06,.46,fwidth(h)));
    float riss=(1.-smoothstep(.002,.021,abs(m.r+.12*m.g-.54)))*smoothstep(.37,.59,m.g);
    vec3 stein=vec3(.147,.135,.126)+kiesel*.28;
    stein*=.59+.34*m.r+.24*m.g+.18*schicht;
    stein+=vec3(.09,.076,.056)*smoothstep(.56,.73,m.r+.12*m.a);
    stein*=1.-.44*spalt-.33*riss;
    float flechte=smoothstep(.71,.81,m.g+.21*m.a)*smoothstep(.06,.39,n.y);
    float moos=smoothstep(.61,.80,.67*m.r+.49*m.g+.14*m.a)*max(smoothstep(.57,.96,n.y),spalt*.67);
    stein=mix(stein,vec3(.31,.32,.184),flechte*.69);
    stein=mix(stein,vec3(.090,.127,.046)*(.69+.56*m.a),moos*.92);
    NORMAL=mat3(VIEW_MATRIX)*normalize(n+vec3(0.,.115,0.));
    ALBEDO=mond(mix(stein*COLOR.rgb*(1.-nass*.29),vec3(.77,.85,.94),schnee*smoothstep(.24,.81,n.y+.18*m.r)));
    ROUGHNESS=1.;
}
