import * as T from 'three'

/** A company behind a house, a wall, a rock or a dense tree keeps a thin
 * line around its hidden part. Grass, flowers, bushes and fences never
 * draw one: only meshes on the occluder layer go into the solid depth.
 *
 *   solid  half size depth of the occluders alone (composite.ts)
 *   mask   every marked figure: hidden share per side, chosen, distance
 *   line   the outer edge of the mask, only where a solid is in front
 *          and nothing nearer (a bush, another soldier) covers it */
export const shared = {
  uSolid: { value: null as T.Texture | null },
  range: { value: new T.Vector2(0.21, 310) },
}

const mask = {
  vertexShader: `
uniform sampler2D uSolid;
uniform vec2 range;
varying float vShare;
varying float vMetres;
float metres(float z){return range.x*range.y/(range.y-z*(range.y-range.x));}
float hiddenAt(mat4 m,vec3 p){
  vec4 c=projectionMatrix*viewMatrix*m*vec4(p,1.);
  vec2 n=c.xy/c.w;
  if(abs(n.x)>1.||abs(n.y)>1.||c.w<=0.)return 0.;
  // The solid must stand clearly in front: grass, a gate post or the
  // soldier's own hand never count.
  return step(metres(texture2D(uSolid,n*.5+.5).r),c.w-.3);
}
void main(){
  mat4 m=modelMatrix*instanceMatrix;
  // Hip, chest, both shoulders and the head. Hidden legs alone never
  // draw a line, a branch in front of the face neither.
  float share=(hiddenAt(m,vec3(0.,.47,0.))+hiddenAt(m,vec3(0.,.6,0.))+hiddenAt(m,vec3(.12,.68,0.))
    +hiddenAt(m,vec3(-.12,.68,0.))+hiddenAt(m,vec3(0.,.86,0.)))*.2;
  vShare=smoothstep(.5,.95,share);
  vec4 c=projectionMatrix*viewMatrix*m*vec4(position,1.);
  vMetres=c.w;
  gl_Position=vShare>0.?c:vec4(2.,2.,2.,1.);
}`,
  fragmentShader: `
uniform vec3 uTag;
varying float vShare;
varying float vMetres;
void main(){
  gl_FragColor=vec4(uTag.xy*vShare,uTag.z,vMetres);
}`,
}

/** Side 0 or 1; chosen companies get a clearer line. */
export function marker(side: number, chosen: boolean) {
  return new T.ShaderMaterial({
    ...mask,
    uniforms: {
      ...shared,
      uTag: { value: new T.Vector3(side ? 0 : 1, side ? 1 : 0, chosen ? 1 : 0) },
    },
    depthTest: true,
    depthWrite: true,
    blending: T.NoBlending,
  })
}

/** For the light pass in composite.ts, with OUTLINE defined. Rings of
 * taps around a pixel outside the mask: a light line of about 2 px (2.5 px
 * for chosen companies) and a very thin dark seam beyond it, so the line
 * carries on bright meadow and dark timber alike. Inside stays empty. */
export const line = `
#ifdef OUTLINE
uniform sampler2D uMask,uSolid;
uniform vec4 uInkBounds;
uniform vec2 uMaskPx,uReach;
uniform vec3 uInkA,uInkB;
uniform float uInkFade;
const vec2 ring[8]=vec2[8](vec2(1.,0.),vec2(.7071,.7071),vec2(0.,1.),vec2(-.7071,.7071),
  vec2(-1.,0.),vec2(-.7071,-.7071),vec2(0.,-1.),vec2(.7071,-.7071));
float maskNear(vec4 m){return m.a>0.?m.a:1e5;}
vec4 outline(float z){
  if(any(lessThan(vUV,uInkBounds.xy))||any(greaterThan(vUV,uInkBounds.zw)))return vec4(0.);
  vec4 here=texture2D(uMask,vUV);
  if(here.a>0.)return vec4(0.);
  // core: within 2 px, 2.5 px when chosen; seam: the ring just beyond.
  vec3 core=vec3(0.),seam=vec3(0.);
  float near=1e5;
  vec2 px=uMaskPx*uReach.x;
  for(int i=0;i<8;i++){
    vec4 a=texture2D(uMask,vUV+ring[i]*px);
    vec4 b=texture2D(uMask,vUV+ring[i]*px*2.);
    vec4 c=texture2D(uMask,vUV+ring[i]*px*2.6);
    vec4 d=texture2D(uMask,vUV+ring[i]*px*3.3);
    core=max(core,max(a.rgb,b.rgb));
    core=max(core,c.rgb*c.b);
    seam=max(seam,max(c.rgb*(1.-c.b),d.rgb));
    near=min(near,min(min(maskNear(a),maskNear(b)),min(maskNear(c),maskNear(d))));
  }
  float strength=max(core.r,core.g),edge=max(seam.r,seam.g);
  if(strength+edge<=0.)return vec4(0.);
  // A solid stands in front of the figure here, and nothing clearly
  // nearer: no line over a bush or a soldier in front of the wall. Leaves
  // sway in the picture but not in the solid depth, hence the margin.
  float solid=metres(texture2D(uSolid,vUV).r),front=metres(z);
  float hidden=step(solid,near-.3)*step(solid-1.,front)*uInkFade;
  if(strength>0.){
    float chosen=core.b;
    vec3 ink=core.r>=core.g?uInkA:uInkB;
    ink=mix(ink,vec3(1.),.18+.22*chosen);
    return vec4(ink,strength*hidden*mix(.82,.97,chosen));
  }
  return vec4(vec3(.025,.03,.045),edge*hidden*.55);
}
#endif
`
