import * as T from 'three'
import type { Point } from '../state'
import type { Lot } from '../engine'
import type { Land } from './land'

/** Soft marks on the grass where the chosen house may stand, green for rich
 * ground and straw-coloured for the rest. Near the pointer they are clear,
 * farther out they only hint at the building land. */
export class LotMarks {
  readonly group = new T.Group()
  private mesh?: T.Mesh
  private shown?: readonly Lot[]
  private readonly at = { value: new T.Vector3() }
  private readonly light = { value: 1 }
  private readonly paint = new T.ShaderMaterial({
    transparent: true,
    depthWrite: false,
    polygonOffset: true,
    polygonOffsetFactor: -2,
    polygonOffsetUnits: -4,
    uniforms: { uAt: this.at, uLight: this.light },
    vertexShader: `
      attribute vec3 mark;
      varying vec3 vMark;
      varying vec2 vPlace;
      void main(){
        vMark=mark;vPlace=position.xz;
        gl_Position=projectionMatrix*viewMatrix*vec4(position,1.);
      }`,
    fragmentShader: `
      uniform vec3 uAt;uniform float uLight;
      varying vec3 vMark;
      varying vec2 vPlace;
      void main(){
        float r=length(vMark.xy);
        float disc=smoothstep(1.,.72,r)*(.55+.45*smoothstep(.35,.85,r));
        float near=uAt.z>0.?mix(.28,1.,smoothstep(13.,3.,distance(vPlace,uAt.xy))):.8;
        vec3 c=mix(vec3(.93,.8,.42),vec3(.46,.86,.32),vMark.z);
        gl_FragColor=vec4(c*uLight,disc*near*mix(.36,.52,vMark.z));
      }`,
  })
  constructor(private land: Land) {
    this.group.visible = false
  }
  /** The places to mark, or none. */
  show(lots: readonly Lot[] | undefined, at: Point | null, night: number) {
    this.group.visible = !!lots?.length
    this.at.value.set(at?.[0] ?? 0, at?.[1] ?? 0, at ? 1 : 0)
    this.light.value = 1 - 0.62 * night
    if (!lots?.length || lots === this.shown) return
    this.shown = lots
    this.mesh?.geometry.dispose()
    // One mark a step is enough. Narrow banks need every single one.
    const whole = lots.filter(l => Number.isInteger(l.at[0]) && Number.isInteger(l.at[1]))
    const list = whole.length > 30 ? whole : lots
    const n = list.length,
      place = new Float32Array(n * 12),
      mark = new Float32Array(n * 12),
      index = new Uint32Array(n * 6)
    const r = 0.27
    list.forEach((l, i) => {
      ;[
        [-1, -1],
        [-1, 1],
        [1, 1],
        [1, -1],
      ].forEach(([u, v], k) => {
        const x = l.at[0] + u * r,
          z = l.at[1] + v * r
        place.set([x, this.land.y(x, z) + 0.045, z], i * 12 + k * 3)
        mark.set([u, v, l.good ? 1 : 0], i * 12 + k * 3)
      })
      index.set(
        [0, 1, 2, 0, 2, 3].map(k => i * 4 + k),
        i * 6
      )
    })
    const geo = new T.BufferGeometry()
    geo.setAttribute('position', new T.BufferAttribute(place, 3))
    geo.setAttribute('mark', new T.BufferAttribute(mark, 3))
    geo.setIndex(new T.BufferAttribute(index, 1))
    if (this.mesh) this.mesh.geometry = geo
    else {
      this.mesh = new T.Mesh(geo, this.paint)
      this.mesh.layers.set(1)
      this.mesh.renderOrder = 2
      this.group.add(this.mesh)
    }
  }
  dispose() {
    this.mesh?.geometry.dispose()
    this.paint.dispose()
  }
}
