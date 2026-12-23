import * as T from 'three'

/** Many cheap pictures make one fine one. The scene is drawn small, each
 * time shifted by a fraction of a pixel, and gathered at the size of the
 * screen. Edges, leaves and soft shadows settle within a few frames. */

/** Low discrepancy: every stretch of the sequence covers the pixel evenly. */
export function halton(i: number, base: number) {
  let f = 1,
    r = 0
  while (i > 0) {
    f /= base
    r += f * (i % base)
    i = Math.floor(i / base)
  }
  return r
}

/** See passes.ts, where the same is written for the picture as a whole. */
export const packing = `
vec3 pack(vec3 c){
  c=sqrt(c/(1.+max(c.r,max(c.g,c.b))));
  return vec3(dot(c,vec3(.25,.5,.25)),dot(c,vec3(.5,0.,-.5))+.5,dot(c,vec3(-.25,.5,-.25))+.5);
}`

/** Rain, smoke and sparks are gone in the next picture: they leave a mark in
 * the alpha channel, and the gathering forgets such pixels quickly. */
export function fleeting<M extends T.Material>(m: M) {
  const add = m.blending === T.AdditiveBlending
  m.blending = T.CustomBlending
  m.blendSrc = m.premultipliedAlpha ? T.OneFactor : T.SrcAlphaFactor
  m.blendDst = add ? T.OneFactor : T.OneMinusSrcAlphaFactor
  m.blendSrcAlpha = T.ZeroFactor
  m.blendDstAlpha = T.OneMinusSrcAlphaFactor
  return m
}
