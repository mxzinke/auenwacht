// Broad planes of rock with few cracks and moss on the ledges.
uniform sampler2D gestein : repeat_enable,filter_linear_mipmap;
// How the same picture falls off, see pinsel.py.
uniform sampler2D gesteinshang : repeat_enable,filter_linear_mipmap;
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
    c*=(1.-.50*a.g)*(1.-.18*b.g)*(.90+.22*b.b);
    float moos=smoothstep(.62,.95,n.y+.42*(a.a-.5)+.30*(b.a-.5))*moosig;
    return mix(c,vec3(.105,.135,.036)*(.7+.6*b.b),moos*.85);
}
vec3 hang(vec3 p,vec3 n){
    vec3 w=n*n;
    w*=w;
    w/=dot(w,vec3(1.));
    vec2 a=texture(gesteinshang,p.zy).rg-.5,b=texture(gesteinshang,p.xz).rg-.5,c=texture(gesteinshang,p.xy).rg-.5;
    return vec3(0.,a.y,a.x)*w.x+vec3(b.x,0.,b.y)*w.y+vec3(c,0.)*w.z;
}
// Beds and cracks stand out from the stone, not only painted on: the light finds them.
vec3 felsrelief(vec3 p,vec3 n,float nah){
    // 1024 points across the picture, an eighth of a step for each.
    vec3 h=(hang(p*.21,n)*.21+hang(p*.67+.3,n)*.67*.15)*128.;
    // Level beds, each a little further out than the one above, with a groove between them.
    float bank=fract(p.y*1.05+.12*sin(p.x*.9+p.z*.7));
    vec2 t=clamp(vec2(bank,1.-bank)/.15,0.,1.);
    vec2 steil=6.*t*(1.-t)/.15;
    h.y+=(.05*steil.x-.05*steil.y)*1.05;
    h*=nah;
    return normalize(n-(h-n*dot(h,n)));
}
// Snow asks the block how steep it is, not each crack: it closes those.
float felsschnee(vec3 p,vec3 glatt,vec3 n){
    return smoothstep(.34,.70,.8*glatt.y+.2*n.y+.24*rauh(p));
}
