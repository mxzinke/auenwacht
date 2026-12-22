/** How the snow lies, shared by the painted ground and the real layer of
 * snow over it, so both agree where one ends and the other begins.
 * Needs snowHead and uClouds. */
export const snowPars = `
/** Lanes at a place: x wheel tracks, y trodden, z rising towards a lane. */
vec3 lanesAt(vec2 p){
  vec2 q=(p-uClose.xy)*uClose.zw;
  vec2 rim=min(q,1.-q);
  float near=clamp(min(rim.x,rim.y)*30.,0.,1.);
  vec3 far=LOOK(uRuts,(p-uField.xy)*uSpan).rgb;
  return near>0.?mix(far,LOOK(uLanes,q).rgb,near):far;
}
float snowHash(vec2 p){return fract(sin(dot(p,vec2(41.31,289.17)))*4758.5453);}
/** One print of a boot in about every second hand's breadth. */
float prints(vec2 p){
  vec2 q=p*3.4,c=floor(q),f=fract(q)-.5;
  float h=snowHash(c),k=snowHash(c+7.3);
  f+=(vec2(k,fract(h*7.7))-.5)*.3;
  float s=sin(h*6.28),o=cos(h*6.28);
  f=vec2(f.x*o-f.y*s,(f.x*s+f.y*o)*2.1);
  return smoothstep(.4,.22,length(f))*step(.3,k);
}
/** x height over the ground in metres of the game, y how much of a lane,
 * z wheel track, w how far feet have packed it. */
vec4 snowAt(vec2 p,float d,bool fine){
  // Nobody walks or drives along a ruler.
  vec3 t=lanesAt(p+(LOOK(uClouds,p*.071+.9).rg-.5)*.55);
  float wide=LOOK(uClouds,p*.037+.37).r-.5;
  float close=LOOK(uClouds,p*.21+.11).g-.5;
  float b=t.z+close*.24*step(.01,t.z);
  float lane=smoothstep(.62,.93,b);
  float bank=smoothstep(.12,.5,b)*(1.-smoothstep(.56,.84,b));
  float full=.24*d;
  float h=full*(.82+.9*wide+.35*close);
  h=mix(h,full*.3,lane)+full*bank*(.42+.5*close);
  // The runners and wheels cut in where the wood sledges go.
  float track=smoothstep(.25,.75,t.x+close*.2);
  h-=track*full*.3;
  if(fine)h-=prints(p)*(.012+.05*full)*max(lane*.9,smoothstep(.02,.3,b)*.5)*(1.-track);
  return vec4(h,lane,track,bank);
}
/** Earth that looks through: everywhere in thin snow, last in the lanes. */
float snowBare(vec4 s,float d,vec2 p){
  float n=LOOK(uClouds,p*.33+.53).r*.6+LOOK(uClouds,p*.93+.2).g*.4;
  float worn=s.y*(1.-smoothstep(.3,.62,d+(n-.5)*.9));
  float cut=s.z*s.y*(1.-smoothstep(.36,.8,d+(n-.5)*1.5))*.9;
  return clamp(max(worn,cut),0.,1.);
}
/** Colour of the snow itself. Trodden snow is greyer and a little brown. */
vec3 snowTint(vec4 s,vec2 p,float grain){
  float soft=LOOK(uClouds,p*.093+.7).g-.5;
  vec3 fresh=vec3(.665,.675,.69)*(1.+.1*soft+.1*grain);
  vec3 packed=mix(vec3(.5,.485,.46),vec3(.4,.36,.315),smoothstep(.4,.75,LOOK(uClouds,p*.27+.4).r+.25*grain));
  packed*=1.+.35*grain;
  packed=mix(packed,vec3(.3,.26,.22),s.z*.6);
  // The heaps along a lane catch the light, also where nothing is modelled.
  return mix(fresh,packed,s.y)*(1.+.07*s.w);
}
/** The colour pass has sampled the centre already. Only look up its neighbours. */
float snowHeight;
vec2 snowSlope(vec2 p,float d,bool fine){
  const float e=.055;
  float h=snowHeight;
  return vec2(snowAt(p+vec2(e,0.),d,fine).x-h,snowAt(p+vec2(0.,e),d,fine).x-h)/e;
}
`

/** Bends the normal over heaps, tracks and prints while they are large
 * enough on the screen to be seen. The simpler settings only see paint. */
export function snowNormal(at: string, amount = '1.') {
  return `
  {
    float far=1.-smoothstep(38.,75.,vViewPosition.z);
    if(far>0.&&uRich>1.5&&uGround.y>.02&&${amount}>.02){
      vec2 lean=snowSlope(${at}.xz,uGround.y,vViewPosition.z<30.);
      normal=normalize(normal-mat3(viewMatrix)*vec3(lean.x,0.,lean.y)*1.5*far*${amount});
    }
  }
`
}
/** Snow lights its own shadows a little and throws single sparks. */
export function snowGlow(amount: string, at: string, gloom: string) {
  return `
  totalEmissiveRadiance+=diffuseColor.rgb*vec3(.15,.165,.19)*${amount}*(1.-${gloom});
  if(uRich>1.5&&${amount}>.5&&vViewPosition.z<34.){
    vec2 flake=floor(${at}.xz*46.);
    float h=snowHash(flake);
    float turn=fract(h*71.+dot(normalize(${at}-cameraPosition),vec3(23.,17.,29.)));
    totalEmissiveRadiance+=uSunlight*step(.985,h)*smoothstep(.9,1.,turn)*.9*(1.-smoothstep(16.,34.,vViewPosition.z))*(1.-${gloom});
  }
`
}
