import * as T from 'three'
import { clamp } from '../state'
import { smooth } from './random'
import type { Roofline } from './roofline'
import type { Climate } from './climate'

const most = 2600,
  icicles = 1400,
  drips = 700

/** What happens at the edges of the roofs: in winter a rounded rim of
 * snow and icicles, in and after rain, and in the thaw, drops falling from
 * the eaves. The edges are read from the roof map whenever the buildings
 * change; nothing is allocated per frame. */
export class Eaves extends T.Group {
  private readonly rim: T.InstancedMesh
  private readonly ice: T.InstancedMesh
  private readonly drops: T.Mesh<T.InstancedBufferGeometry, T.ShaderMaterial>
  private readonly spots = new Float32Array(most * 5)
  private edgeCount = 0
  private version = -1
  private key = ''
  private readonly m = new T.Matrix4()
  private readonly q = new T.Quaternion()
  private readonly p = new T.Vector3()
  private readonly s = new T.Vector3()
  private readonly vertical = new T.Vector3(0, 1, 0)
  constructor() {
    super()
    // An upper half cylinder along x: the snow bulges over the edge.
    const roll = new T.CylinderGeometry(1, 1, 1, 6, 1, true, 0, Math.PI).rotateZ(Math.PI / 2)
    const snow = new T.MeshLambertMaterial({ color: 0xd6e2ee })
    this.rim = new T.InstancedMesh(roll, snow, most)
    // A cone hanging down from y 0.
    const cone = new T.ConeGeometry(1, 1, 4, 1, true).rotateX(Math.PI).translate(0, -0.5, 0)
    const ice = new T.MeshLambertMaterial({ color: 0xe0eef8, emissive: 0x1c2833 })
    this.ice = new T.InstancedMesh(cone, ice, icicles)
    for (const mesh of [this.rim, this.ice]) {
      mesh.count = 0
      mesh.frustumCulled = false
      mesh.visible = false
    }
    const geometry = new T.InstancedBufferGeometry()
    const plane = new T.PlaneGeometry(1, 1)
    geometry.setIndex(plane.index)
    geometry.setAttribute('position', plane.attributes.position)
    geometry.setAttribute('at', new T.InstancedBufferAttribute(new Float32Array(drips * 4), 4))
    geometry.instanceCount = 0
    this.drops = new T.Mesh(
      geometry,
      new T.ShaderMaterial({
        uniforms: { uTime: { value: 0 }, uShine: { value: new T.Color() }, uPixel: { value: 0.001 } },
        vertexShader: `
        attribute vec4 at;
        uniform float uTime,uPixel;
        varying vec2 vCorner;
        varying float vFade;
        void main(){
          // Each eave lets a drop go every second or two; it swells, falls
          // and is gone after a metre or two.
          float t=fract(uTime*(.55+.4*fract(at.w*7.1))+at.w);
          float fall=max(0.,t-.35)/.65;
          vec3 p=at.xyz-vec3(0.,4.9*fall*fall*.9+.02,0.);
          vec4 eye=viewMatrix*vec4(p,1.);
          float wide=max(.012,uPixel*-eye.z*.8);
          vCorner=position.xy*2.;
          vFade=(1.-smoothstep(.75,1.,fall))*smoothstep(.0,.1,t)*.012/wide;
          eye.xy+=vec2(position.x*wide*2.,(position.y+.3)*(wide*2.+fall*.16));
          gl_Position=projectionMatrix*eye;
        }`,
        fragmentShader: `
        uniform vec3 uShine;
        varying vec2 vCorner;
        varying float vFade;
        void main(){
          float a=(1.-abs(vCorner.x))*(1.-vCorner.y*vCorner.y)*vFade*.8;
          if(a<.01)discard;
          gl_FragColor=vec4(uShine,a);
        }`,
        transparent: true,
        depthWrite: false,
      })
    )
    this.drops.frustumCulled = false
    this.drops.layers.set(1)
    this.drops.renderOrder = 4
    this.drops.visible = false
    this.add(this.rim, this.ice, this.drops)
  }
  /** Read the edges of the roofs again after the buildings changed. */
  read(top: Roofline, ground: (x: number, z: number) => number) {
    if (top.version === this.version) return
    this.version = top.version
    let n = 0,
      seen = 0
    const spots = this.spots
    top.edges(ground, (x, y, z, dx, dz) => {
      // Every other texel is enough along an edge.
      if (seen++ % 2 || n >= most) return
      spots.set([x, y, z, dx, dz], n * 5)
      n++
    })
    this.edgeCount = n
    const at = this.drops.geometry.attributes.at as T.InstancedBufferAttribute
    for (let i = 0; i < drips; i++) {
      const k = ((i * 7919) % Math.max(1, n)) * 5
      at.setXYZW(
        i,
        spots[k] + spots[k + 3] * 0.05,
        spots[k + 1] - 0.03,
        spots[k + 2] + spots[k + 4] * 0.05,
        (i * 0.618) % 1
      )
    }
    at.needsUpdate = true
    this.key = ''
  }
  /** Size the snow and ice for the depth of the snow; let the eaves drip
   * while it rains, for a while after, and in the thaw. True when the
   * still picture must be drawn again. */
  follow(sky: Climate, time: number, level: number, shine: T.Color, pixel: number) {
    let changed = false
    const frozen = sky.season === 3
    const depth = sky.depth
    const melting = sky.season === 0 && depth > 0.05
    const icy = frozen ? smooth(clamp((depth - 0.3) / 0.4)) : melting ? smooth(clamp(depth / 0.3)) : 0
    const key = level < 2 ? 'none' : ((Math.round(depth * 12) + ':' + Math.round(icy * 8)) as string)
    if (key !== this.key) {
      this.key = key
      this.lay(level < 2 ? 0 : depth, level < 2 ? 0 : icy)
      changed = true
    }
    const wet = frozen ? 0 : Math.max(sky.rain, sky.wet * 0.7, melting ? 0.6 : 0)
    const n =
      level < 2
        ? 0
        : Math.floor(Math.min(drips, this.edgeCount) * smooth(clamp((wet - 0.15) / 0.5)) * (level > 2 ? 1 : 0.5))
    this.drops.geometry.instanceCount = n
    this.drops.visible = n > 0
    const u = this.drops.material.uniforms
    u.uTime.value = time
    u.uPixel.value = pixel
    u.uShine.value.copy(shine)
    return changed
  }
  private lay(depth: number, icy: number) {
    const spots = this.spots
    const thick = smooth(clamp((depth - 0.15) / 0.5))
    let r = 0
    if (thick > 0.01)
      for (let i = 0; i < this.edgeCount; i++) {
        const k = i * 5
        const dx = spots[k + 3],
          dz = spots[k + 4]
        this.p.set(spots[k] - dx * 0.03, spots[k + 1] + 0.015, spots[k + 2] - dz * 0.03)
        this.q.setFromAxisAngle(this.vertical, Math.atan2(dx, dz))
        const wobble = 0.8 + 0.4 * ((i * 0.618) % 1)
        this.s.set(0.66, 0.085 * thick * wobble, 0.1 * thick)
        this.rim.setMatrixAt(r++, this.m.compose(this.p, this.q, this.s))
      }
    this.rim.count = r
    this.rim.instanceMatrix.needsUpdate = true
    this.rim.visible = r > 0
    let c = 0
    if (icy > 0.01)
      for (let i = 0; i < this.edgeCount && c < icicles; i++) {
        const h = (Math.sin(i * 12.9898) * 43758.5453) % 1
        const f = h < 0 ? h + 1 : h
        // Icicles grow in runs, long where the roof drips most.
        const run = 0.5 + 0.5 * Math.sin(i * 0.37) * Math.sin(i * 0.071 + 1)
        if (f > 0.35 + 0.6 * run * icy) continue
        const k = i * 5
        this.p.set(spots[k] + spots[k + 3] * 0.02, spots[k + 1] - 0.01, spots[k + 2] + spots[k + 4] * 0.02)
        this.q.identity()
        const length = (0.06 + 0.42 * f * f * run) * icy
        this.s.set(0.022 + 0.02 * f, length, 0.022 + 0.02 * f)
        this.ice.setMatrixAt(c++, this.m.compose(this.p, this.q, this.s))
      }
    this.ice.count = c
    this.ice.instanceMatrix.needsUpdate = true
    this.ice.visible = c > 0
  }
  dispose() {
    for (const mesh of [this.rim, this.ice]) {
      mesh.geometry.dispose()
      ;(mesh.material as T.Material).dispose()
      mesh.dispose()
    }
    this.drops.geometry.dispose()
    this.drops.material.dispose()
  }
}
