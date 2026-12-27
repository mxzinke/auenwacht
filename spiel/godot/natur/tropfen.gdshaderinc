// Rings that raindrops open on whatever water stands or runs, 0 to 1. p in metres, t in seconds, kraft how hard it rains, 0 to 1.
// Every drop falls somewhere else: cells of two sizes, each drop with its own place, hour and reach.
float ringe(vec2 p,float t,float kraft){
    float ring=0.;
    for (int s=0; s<2; s++) {
        vec2 netz_=(s==0?p:mat2(vec2(.79,.61),vec2(-.61,.79))*p)*(s==0?1.05:1.72)+float(s)*17.3;
        vec2 z=floor(netz_);
        vec3 w=fract(sin(vec3(dot(z,vec2(127.1,311.7)),dot(z,vec2(269.5,183.3)),dot(z,vec2(419.2,371.9))))*43758.5);
        float takt=t*(1.3+w.x*.7)+w.z*9.;
        float r=fract(takt);
        // Each time round it lands elsewhere, and now and then not at all.
        vec3 v=fract(w*vec3(1.,1.37,1.91)+floor(takt)*vec3(.618,.754,.569));
        float weit=.16+.14*v.z;
        vec2 o=vec2(weit)+(1.-2.*weit)*v.xy;
        float d=length(fract(netz_)-o);
        ring=max(ring,(1.-smoothstep(0.,.045,abs(d-r*weit)))*(1.-r)*(1.-r)*step(v.z,.35+.65*kraft)*min(kraft*1.4,1.)*(s==0?1.:.7));
    }
    return ring;
}
