import * as T from 'three'
import { clamp } from '../state'
import { smooth, tau } from './random'
import type { Aperture } from './stands'

export interface Hearth {
  at: T.Vector3
  home: { lowered: boolean; busy?: boolean }
  /** Belongs to the craft and goes out when the work stops. */
  work?: boolean
  size?: number
}

const reach = new T.Sphere()
const seen = (p: T.Vector3, r: number, view?: Aperture) => {
  if (!view) return true
  if (p.distanceToSquared(view.eye) > (view.far + r) ** 2) return false
  reach.set(p, r)
  return view.view.intersectsSphere(reach) || view.reflected?.intersectsSphere(reach)
}

/** A single set of soft quads faces the current lens, even on the water.
 * Smoke is translucent. Lamps add light and never obscure another lamp. */
export class Hearths extends T.Mesh<T.InstancedBufferGeometry, T.MeshBasicMaterial> {
  private center!: T.InstancedBufferAttribute
  private strength!: T.InstancedBufferAttribute
  constructor(texture: T.Texture, glow = false) {
    const geometry = new T.InstancedBufferGeometry(),
      plane = new T.PlaneGeometry(1, 1)
    geometry.setIndex(plane.index)
    geometry.setAttribute('position', plane.attributes.position)
    geometry.setAttribute('uv', plane.attributes.uv)
    const material = new T.MeshBasicMaterial({
      color: glow ? 0xff9a32 : 0xfaf0d7,
      depthWrite: false,
      transparent: true,
      map: texture,
      blending: glow ? T.AdditiveBlending : T.NormalBlending,
    })
    material.onBeforeCompile = shader => {
      shader.vertexShader =
        'attribute vec4 centerSize; attribute float strength; varying float vHaze;\n' +
        shader.vertexShader.replace(
          '#include <project_vertex>',
          `vec4 mvPosition=modelViewMatrix*vec4(centerSize.xyz,1.);
         mvPosition.xy+=position.xy*centerSize.w;
         gl_Position=projectionMatrix*mvPosition;
         vHaze=strength;`
        )
      shader.fragmentShader =
        'varying float vHaze;\n' +
        shader.fragmentShader.replace('#include <map_fragment>', '#include <map_fragment>\n diffuseColor.a*=vHaze;')
    }
    super(geometry, material)
    this.frustumCulled = false
    this.visible = false
    this.layers.set(1)
    this.renderOrder = glow ? 2 : 1
  }
  private reserve(n: number) {
    if (!n) {
      this.visible = false
      return false
    }
    if (!this.strength || this.strength.count < n) {
      this.geometry.dispose()
      const cap = Math.max(16, 2 ** Math.ceil(Math.log2(n)))
      this.center = new T.InstancedBufferAttribute(new Float32Array(4 * cap), 4).setUsage(T.DynamicDrawUsage)
      this.strength = new T.InstancedBufferAttribute(new Float32Array(cap), 1).setUsage(T.DynamicDrawUsage)
      this.geometry.setAttribute('centerSize', this.center)
      this.geometry.setAttribute('strength', this.strength)
    }
    return true
  }
  private show(n: number) {
    this.visible = n > 0
    this.geometry.instanceCount = n
    if (!n) return
    for (const a of [this.center, this.strength]) {
      a.clearUpdateRanges()
      a.addUpdateRange(0, n * a.itemSize)
      a.needsUpdate = true
    }
  }
  light(lamps: Hearth[], t: number, bright: number, view?: Aperture) {
    if (!this.reserve(bright > 0 ? lamps.length : 0)) return
    let i = 0
    for (const { at, home, work } of lamps) {
      if (home.lowered || (work && !home.busy) || !seen(at, 0.77, view)) continue
      const pulse = 1 + 0.061 * Math.sin(t * 7.31 + at.x * 4.86) + 0.034 * Math.sin(t * 16.72 + at.z * 6.327)
      this.center.setXYZW(i, at.x, at.y, at.z, 0.866 * pulse)
      this.strength.setX(i++, bright * 0.14 * pulse)
    }
    this.show(i)
  }
  smoke(chimneys: Hearth[], t: number, breeze: number, view?: Aperture, wind?: T.Vector4) {
    if (!this.reserve(chimneys.length * 6)) return
    let i = 0
    // The shared wind, if given: its direction, and a gale tears the plume
    // off the chimney flat and fast.
    const ax = wind ? wind.x * 1.048 : 1,
      az = wind ? wind.y * 1.048 : 0.315
    const flat = wind ? smooth(clamp((wind.z - 0.35) / 0.5)) : 0
    for (const { at, home, work, size = 1 } of chimneys) {
      if (home.lowered || (work && !home.busy) || !seen(at, 4.6, view)) continue
      const { x, y, z } = at
      const seed = x * 0.439 + z * 0.268
      for (let j = 0; j < 6; j++) {
        const v = (t * 0.219 * (1 + 1.4 * flat) + j / 6 + seed) % 1
        const rise = v < 0 ? v + 1 : v
        // Sample an earlier gust higher up the plume. All chimneys share
        // the direction and frequency of the wind that bends the treetops.
        const past = t - rise * 1.17
        const phase = x * 0.254 + z * 0.107 - past * 2.35
        const gust = smooth(
          clamp(
            (0.53 +
              Math.sin(phase + 0.19 * Math.sin(z * 0.39 - past)) +
              0.55 * Math.sin(0.54 * phase + z * 0.162 - past * 0.72)) /
              1.49
          )
        )
        const drift =
          (rise * rise + flat * (rise * 2.6 - rise * rise)) * (1.09 + (0.39 + gust * 1.27) * Math.max(breeze, flat))
        const roll = rise * Math.sin(1.84 * t + seed + j) * 0.128
        this.center.setXYZW(
          i,
          x + ax * drift + roll,
          y + rise * 2.33 * Math.sqrt(size) * (1 - 0.72 * flat),
          z + az * drift + 0.145 * Math.sin(seed + rise * tau) - roll,
          (0.371 + rise * 1.02 * (1 + 0.9 * flat)) * size
        )
        this.strength.setX(i++, 0.469 * (1 - rise) * Math.min(1.3, 0.6 + 0.4 * size) * (1 - 0.3 * flat))
      }
    }
    this.show(i)
  }
}
