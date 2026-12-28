shader_type spatial;
// Ridges and clods of the ploughed field. Not cut out like the garden's mounds: they go under the ground at the edge, and a whole field of them must cost little.
render_mode world_vertex_coords,cull_disabled,vertex_lighting,ambient_light_disabled,specular_disabled;
#include "wiese.gdshaderinc"
#include "krume.gdshaderinc"
// Light from the windows, as it falls on the ground.
uniform sampler2D lichtkarte : filter_linear,repeat_disable;
// See korn.rs: w is how far on the reapers' way it is dug.
instance uniform vec4 stand=vec4(0.);
varying float fenster;
varying vec3 ort;
// Along the row.
varying flat vec2 lang;

#include "res://natur/sonne.gdshaderinc"
void vertex(){
    vec3 fuss=MODEL_MATRIX[3].xyz;
    vec3 p=VERTEX-fuss;
    // The last metre and a half rises behind the spade.
    float grab=smoothstep(0.,1.5,stand.w-INSTANCE_CUSTOM.x*.98);
    p*=vec3(.4+.6*grab,grab,.4+.6*grab);
    // A closed cover hides them, only the ground below still shows the furrows.
    p.y-=(1.-grab)*.08+smoothstep(.60,.95,schnee)*.14;
    VERTEX=fuss+p;
    ort=VERTEX;
    lang=normalize(MODEL_MATRIX[2].xz)*1.4;
    fenster=tageslicht<1. ? textureLod(lichtkarte,FEINORT(VERTEX.xz,seite_bei(VERTEX.xz)),0.).r : 0.;
    COLOR.rgb*=wolkenschatten(fuss.xz)*(1.-.22*nass);
    SONNENWAERTS_WELT
}
void fragment(){
    SEITE
    SPECULAR=0.;
    ROUGHNESS=.9;
    vec3 k=krumig(ort,lang);
    vec3 c=COLOR.rgb*k.x;
    NORMAL=normalize(mix(mat3(VIEW_MATRIX)*vec3(0.,1.,0.),FRONT_FACING ? NORMAL : -NORMAL,.75));
    ALBEDO=mond(mix(c,schneeton(),k.y));
    if (tageslicht<1.) EMISSION=fensterlicht(fenster,c);
    BELICHTE_LAUB
}
