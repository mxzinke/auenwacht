shader_type spatial;
render_mode world_vertex_coords,cull_disabled,vertex_lighting,ambient_light_disabled,specular_disabled;
#include "res://natur/fuge.gdshaderinc"
#include "mond.gdshaderinc"
#include "res://natur/seiten.gdshaderinc"
uniform sampler2D wege : repeat_disable,filter_linear;
uniform sampler2D grund : repeat_disable,filter_linear;
uniform sampler2D strassen : repeat_disable,filter_linear;
uniform sampler2D borke : source_color,repeat_enable,filter_linear_mipmap;
uniform sampler2D feld : repeat_enable,filter_linear_mipmap;
#include "res://natur/sonne.gdshaderinc"
void vertex(){
    vec3 fuss=MODEL_MATRIX[3].xyz;
    vec2 p=FEINORT(fuss.xz,seite_bei(fuss.xz));
    vec4 weg=textureLod(wege,LANDORT(fuss.xz),0.);
    if(weg.b<.36 || weg.r>.08 || textureLod(grund,p,0.).r>.01 || max(textureLod(strassen,p,0.).r,textureLod(strassen,p,0.).g)>.25) VERTEX=fuss;
    // The whole length keeps clear of walls, fences and roads, not only its middle.
    float eng=0.;
    for (int i=0;i<6;i++) {
        vec2 q=fuss.xz+MODEL_MATRIX[0].xz*(float(i)*.62-1.67);
        q=FEINORT(q,seite_bei(q));
        vec4 hof=textureLod(grund,q,0.);
        vec4 bau=textureLod(strassen,q,0.);
        eng=max(eng,max(max(hof.r,hof.b*4.),max(bau.r,max(bau.g,bau.a*5.))));
    }
    if(eng>.5) VERTEX=fuss;
    // What stands brings its own.
    if(UV.x>-7. && COLOR.a>.5) UV.y=dot(VERTEX.xz,normalize(MODEL_MATRIX[0].xz))*.48;
    SONNENWAERTS_WELT
}
void fragment(){
    SEITE
    AO=FUGE;
    SPECULAR=0.;
    // Below -7 lies bare wood: -9 is the heart, -8 the rim, rings between. Below -20 earth, between roots.
    vec3 rinde=UV.x<-20. ? COLOR.rgb*(.25+.9*texture(feld,UV*.43).r+.9*texture(feld,UV*1.7).g) : UV.x<-7. ? COLOR.rgb*(.84+.16*sin((UV.x+9.)*44.)) : COLOR.rgb*(.54+texture(borke,UV).r*1.5);
    float oben=(mat3(INV_VIEW_MATRIX)*NORMAL).y;
    ALBEDO=mond(mix(rinde*(1.-.36*nass),schneeton(),smoothstep(.31,.87,oben)*schnee));
    ROUGHNESS=1.;
    BELICHTE
}
