// The ground is laid in tiles, coarser the further off they are (gelaende.rs). Between AB and BIS metres from the eye every second corner slides
// onto its neighbour. Once all of a tile has done so it looks just like the next coarser mesh, and only then that one takes its place.
const vec3 AB=vec3(100.,220.,420.);
const vec3 BIS=vec3(130.,270.,520.);
// alpha: which of the meshes this is. `ziel`: where the corner goes, and the brook there. `flach`: x and z of the normal there.
void gelaende(inout vec3 ecke,inout vec3 normale,inout vec4 farbe,vec4 ziel,vec4 flach,vec3 auge) {
    float s=floor(farbe.a*255.+.5);
    if (s>2.) return;
    vec3 hier=step(vec3(-.5,.5,1.5),vec3(s))*step(vec3(s),vec3(.5,1.5,2.5));
    float ab=dot(AB,hier);
    float t=clamp((distance(ecke,auge)-ab)/(dot(BIS,hier)-ab),0.,1.);
    if (t<=0.) return;
    ecke+=ziel.xyz*t;
    farbe.r+=ziel.w*t;
    normale=normalize(mix(normale,vec3(flach.x,sqrt(max(0.,1.-dot(flach.xy,flach.xy))),flach.y),t));
}
