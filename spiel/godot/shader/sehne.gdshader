// The string of a bow in the frame of the bow: from notch to notch over the point where it is pulled. See sehne.rs.
shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled;
global uniform float tageslicht;
instance uniform vec3 zug=vec3(0.,0.,-.193);
void vertex(){
    vec3 a=vec3(0.,.67,-.193);
    vec3 b=vec3(0.,-.67,-.193);
    vec3 p=(MODEL_MATRIX*vec4(UV.x<.5 ? mix(a,zug,UV.x*2.) : mix(zug,b,UV.x*2.-1.),1.)).xyz;
    vec3 blick=p-INV_VIEW_MATRIX[3].xyz;
    float weit=max(length(blick),.01);
    vec3 quer=cross(MODEL_MATRIX[1].xyz,blick);
    float l=length(quer);
    quer=l>.0001 ? quer/l : vec3(1.,0.,0.);
    float pixel=2.*weit/(abs(PROJECTION_MATRIX[1][1])*VIEWPORT_SIZE.y);
    p+=quer*(UV.y-.5)*max(.005,pixel*.9);
    POSITION=PROJECTION_MATRIX*VIEW_MATRIX*vec4(p,1.);
}
void fragment(){
    ALBEDO=vec3(.62,.54,.40)*mix(.10,1.,tageslicht);
}
