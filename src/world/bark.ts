import * as T from 'three'
import { Kit, type Vec } from './kit'
import { Skin } from './materials'
import { Random, tau, noise } from './random'
import { clamp } from '../state'

/** One continuous piece of bark, from the buried root flare to the narrow
 * leading shoot. The lobes die back up the bole and the path bends at each
 * fork. Keep the final point on the axis so the twig joins the crown. */
export function trunk(
  k: Kit,
  spine: Vec[],
  r: number,
  wood: number,
  rings: number,
  type: 'oak' | 'beech' | 'birch' | 'fir'
) {
  if (rings >= 8) {
    // Smooth only the wood above the collar. Preserve the buried end and
    // use a clamped, height-ordered corner cut, even on a steep slope.
    const shaped: Vec[] = [spine[0], spine[1]]
    for (let i = 2; i < spine.length; i++) {
      const a = spine[i - 1],
        b = spine[i]
      for (const ratio of [0.234, 0.766])
        shaped.push([
          a[0] * (1 - ratio) + b[0] * ratio,
          a[1] * (1 - ratio) + b[1] * ratio,
          a[2] * (1 - ratio) + b[2] * ratio,
        ])
    }
    shaped.push(spine[spine.length - 1])
    spine = shaped
  }
  const skin = type === 'birch' ? Skin.Plaster : type === 'beech' ? Skin.Stone : Skin.Wood
  const spread = type === 'oak' ? 1.26 : type === 'birch' ? 0.614 : 0.94
  const build = (p: Vec, i: number) => {
    const y = p[1],
      h = y / spine[spine.length - 1][1]
    const flare = clamp(1.0 - y / 0.571) ** 2 * spread
    const radius = r * (0.081 + 0.919 * Math.pow(1 - clamp(h), 0.874))
    const spin = 0.412 * h + 0.13 * Math.sin(y * 3.1)
    return Array.from({ length: rings }, (_, j) => {
      const a = (j * tau) / rings + spin
      const root = Math.max(0, Math.sin(5 * a + 0.5 * Math.cos(a * 2))) ** 4
      const fold = 0.178 * Math.sin(5 * a + 0.36 * y) + 0.053 * Math.cos(9 * a + y * 0.34)
      const d = radius * (1 + 0.55 * fold + flare * (0.21 + root * 0.85))
      const q: Vec = [p[0] + Math.sin(a) * d, y, p[2] + Math.cos(a) * d]
      const n: Vec = [Math.sin(a), 0.061 + 0.47 * flare, Math.cos(a)]
      return {
        q,
        n,
        v: clamp((y + 0.372) / 5.65),
        c:
          clamp(0.24 + (y + 0.069) * 1.356, 0.312, 1.04) *
          (1 + fold - 0.24 * flare * (1 - root)) *
          (i === 0 ? 0.73 : 1),
      }
    })
  }
  let bottom = build(spine[0], 0)
  for (let i = 1; i < spine.length; i++) {
    const top = build(spine[i], i)
    for (let j = 0; j < rings; j++) {
      const n = (j + 1) % rings
      const u = j / rings,
        v = (j + 1) / rings
      const q = [bottom[j], bottom[n], top[n], top[j]]
      k.face(
        q.map(s => s.q),
        wood,
        skin,
        [
          [u, q[0].v],
          [v, q[1].v],
          [v, q[2].v],
          [u, q[3].v],
        ],
        q.map(s => s.c),
        q.map(s => s.n)
      )
    }
    bottom = top
  }
}

/** Red carries the fine fissures of oak and spruce. Green holds lichen,
 * blue the horizontal dark scars that distinguish a silver birch. */
export function barkMap() {
  const w = 256,
    h = 512,
    r = new Random(70362)
  const data = new Uint8ClampedArray(w * h * 4)
  const index = (x: number, y: number) => ((Math.round(y) & 511) * w + (Math.round(x) & 255)) * 4
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      const n = index(x, y)
      const p = x + 4.4 * noise(x * 0.045, y * 0.031) + 5 * Math.sin(0.014 * y + 0.57)
      const smooth = noise(x * 0.024, y * 0.021)
      const grain = noise(p * 0.29, y * 0.052)
      data[n] = 46 + 42 * smooth + 91 * grain + 76 * noise(p * 0.119, y * 0.028) + r.n(-14, 12)
      data[n + 1] = 65 + 95 * noise(x * 0.028, y * 0.036) + 83 * noise(x * 0.137, y * 0.192) + r.n(-12, 11)
      data[n + 2] = 168 + 40 * smooth + 47 * noise(x * 0.031, y * 0.74) + r.n(-17, 11)
      data[n + 3] = 255
    }
  for (let i = 0; i < 510; i++) {
    const x = r.n(0, w),
      z = r.n(0, h),
      length = r.n(4, 77),
      f = r.n(0.4, 1.4)
    for (let j = 0; j < length; j++) {
      const u = x + 2.6 * Math.sin(0.093 * (j + z)) + 1.9 * Math.sin(x + j * 0.17)
      const q = Math.sin((Math.PI * j) / length)
      const t = index(u, z + j)
      data[t] *= 1 - q * 0.42 * f
      data[index(u + 1, z + j)] += q * 38 * f
    }
  }
  for (let i = 0; i < 282; i++) {
    const x = r.n(0, w),
      z = r.n(0, h),
      length = r.n(4, 27),
      height = i % 8 ? 1 : r.n(2, 7)
    for (let j = 0; j < length; j++) {
      const u = z + 1.9 * Math.cos(0.091 * (j + x))
      const d = height * Math.sin((Math.PI * j) / length)
      for (let m = -d; m <= d; m++) data[index(x + j, u + m) + 2] *= height > 1 ? r.n(0.116, 0.36) : r.n(0.44, 0.741)
    }
  }
  const map = new T.DataTexture(new Uint8Array(data.buffer), w, h)
  map.wrapS = map.wrapT = T.RepeatWrapping
  map.magFilter = T.LinearFilter
  map.minFilter = T.LinearMipmapLinearFilter
  map.generateMipmaps = true
  map.needsUpdate = true
  return map
}
