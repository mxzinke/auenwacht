// Broad planes of rock with few cracks and moss on the ledges.
uniform sampler2D gestein : repeat_enable,filter_linear_mipmap;
vec4 dreiseitig(vec3 p,vec3 n){
    vec3 w=n*n;
    w*=w;
    w/=dot(w,vec3(1.));
    return texture(gestein,p.zy)*w.x+texture(gestein,p.xz)*w.y+texture(gestein,p.xy)*w.z;
}
float rauh(vec3 p){ return texture(gestein,p.xz*.21).a-.5; }
vec3 steinfarbe(vec3 p,vec3 n,float moosig){
    vec4 a=dreiseitig(p*.105,n);
    vec4 b=dreiseitig(p*.43+.3,n);
    float hell=.62*a.r+.38*b.r;
    vec3 c=mix(vec3(.165,.156,.160),vec3(.405,.368,.325),smoothstep(.36,.68,hell+.06*n.y));
    c=mix(c,c*vec3(1.16,1.0,.80),smoothstep(.45,.7,a.a));
    c*=(1.-.50*a.g)*(1.-.28*b.g)*(.90+.22*b.b);
    float moos=smoothstep(.62,.95,n.y+.42*(a.a-.5)+.30*(b.a-.5))*moosig;
    return mix(c,vec3(.105,.135,.036)*(.7+.6*b.b),moos*.85);
}
