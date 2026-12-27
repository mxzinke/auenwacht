// The pale streak behind an arrow in flight. It ends at the nock and is never thinner than a pixel.
shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_never, shadows_disabled;
global uniform float tageslicht;
void vertex(){
    vec3 hin=MODEL_MATRIX[2].xyz;
    vec3 p=MODEL_MATRIX[3].xyz-hin*(1.-UV.x)+hin*.08;
    vec3 blick=p-INV_VIEW_MATRIX[3].xyz;
    float weit=max(length(blick),.01);
    vec3 quer=cross(hin,blick);
    float l=length(quer);
    quer=l>.0001 ? quer/l : vec3(1.,0.,0.);
    float pixel=2.*weit/(abs(PROJECTION_MATRIX[1][1])*VIEWPORT_SIZE.y);
    p+=quer*(UV.y-.5)*2.*max(.014,pixel*1.1);
    POSITION=PROJECTION_MATRIX*VIEW_MATRIX*vec4(p,1.);
}
void fragment(){
    float rand=1.-abs(UV.y-.5)*2.;
    ALBEDO=vec3(.94,.90,.80)*mix(.30,1.,tageslicht);
    ALPHA=.62*UV.x*UV.x*smoothstep(0.,.6,rand);
}
