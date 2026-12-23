/** Leaves on the ground, on roofs and on ledges. */
export const fallen = `
/** One fallen leaf in every square of a grid, each turned and tinted its own
 * way. Returns the tint and how much of the ground it hides. */
vec4 fallen(vec2 p,float much,float dry){
  vec2 cell=floor(p);
  float h=fract(sin(dot(cell,vec2(12.9898,78.233)))*43758.5453);
  float k=fract(h*57.31),a=h*6.283,c=cos(a),s=sin(a);
  vec2 f=mat2(c,s,-s,c)*(fract(p)-.5-(vec2(fract(h*17.),fract(h*31.))-.5)*.3);
  // A blade with a pointed tip and a pale rib.
  float along=clamp(f.x*1.7+.5,0.,1.);
  float width=(.26+.09*fract(h*43.))*sqrt(along)*(1.-along*along)*(1.+.22*sin(along*22.));
  float soft=max(.02,fwidth(p.x)+fwidth(p.y));
  float lies=(1.-smoothstep(width-soft*.5,width+soft*.5,abs(f.y)))*step(.001,along)*step(along,.999)*step(fract(h*91.7),much);
  vec3 tint=k<.18?vec3(.44,.11,.04):k<.48?vec3(.58,.25,.05):k<.68?vec3(.58,.38,.09):vec3(.31,.18,.08);
  tint*=.62+.5*fract(h*7.7);
  tint*=1.+.35*(1.-smoothstep(.0,.035,abs(f.y)));
  // Last year's leaves, grey-brown, take over from the fresh ones.
  tint=mix(tint,vec3(.36,.25,.14)*(.7+.5*k),.75*dry);
  return vec4(tint,lies);
}
vec4 fallen(vec2 p,float much,bool dry){
  return fallen(p,much,dry?1.:0.);
}
`
