import * as T from 'three'
import { fleeting } from './temporal'
import { clamp } from '../state'
import { tau } from './random'

/** Wind of the chimney plumes: mostly east, a little south. */
export const wind = new T.Vector3(0.954, 0, 0.3).normalize()

interface Puff {
  x: number
  y: number
  z: number
  vx: number
  vy: number
  vz: number
  born: number
  life: number
  from: number
  to: number
  r: number
  g: number
  b: number
  alpha: number
  drag: number
  drift: number
  spin: number
  hot: boolean
  /** Smoke that a fire lights from below brings its own colour. */
  own: boolean
}
const probe = new T.Sphere(),
  centre = new T.Vector3(),
  tone = new T.Color(),
  still: [number, number, number] = [0, 0, 0]

/** Soft quads facing the lens: smoke, dust and steam blend over the scene,
 * flashes and flames add light. Every puff lives on the painter's clock,
 * so a shot keeps smoking after the strike has left the simulation. */
export class Fumes extends T.Group {
  private readonly puffs: Puff[] = []
  /** Spent puffs wait here to be used again, so nothing is allocated per frame. */
  private readonly spare: Puff[] = []
  private readonly layers2: T.Mesh<T.InstancedBufferGeometry, T.MeshBasicMaterial>[]
  /** Strength of the shake the view should feel, set by impacts near it. */
  tremor = 0
  /** Light of the open sky and of the sun on a cloud of dust, set with the time of day. */
  readonly light = {
    uShade: { value: new T.Color(0.4, 0.42, 0.45) },
    uGleam: { value: new T.Color(0.6, 0.55, 0.45) },
    uSunward: { value: new T.Vector3(0, 1, 0) },
  }
  constructor(texture: T.Texture) {
    super()
    this.layers2 = [false, true].map(glow => {
      const geometry = new T.InstancedBufferGeometry(),
        plane = new T.PlaneGeometry(1, 1)
      geometry.setIndex(plane.index)
      geometry.setAttribute('position', plane.attributes.position)
      geometry.setAttribute('uv', plane.attributes.uv)
      const material = new T.MeshBasicMaterial({
        depthWrite: false,
        transparent: true,
        map: texture,
        blending: glow ? T.AdditiveBlending : T.NormalBlending,
      })
      material.onBeforeCompile = shader => {
        if (!glow) Object.assign(shader.uniforms, this.light)
        shader.vertexShader =
          'attribute vec4 centerSize; attribute vec4 paint; attribute float spin; varying vec4 vPaint; varying vec2 vBall;\n' +
          shader.vertexShader.replace(
            '#include <project_vertex>',
            `vec4 mvPosition=modelViewMatrix*vec4(centerSize.xyz,1.);
           float c=cos(spin),s=sin(spin);
           vBall=mat2(c,s,-s,c)*position.xy;
           mvPosition.xy+=vBall*centerSize.w;
           gl_Position=projectionMatrix*mvPosition;
           vPaint=paint;`
          )
        shader.fragmentShader =
          (glow ? '' : 'uniform vec3 uShade,uGleam,uSunward; varying vec2 vBall;\n') +
          'varying vec4 vPaint;\n' +
          shader.fragmentShader.replace(
            '#include <map_fragment>',
            '#include <map_fragment>\n diffuseColor.rgb*=vPaint.rgb; diffuseColor.a*=mod(vPaint.a,2.);' +
              // Each puff is a small ball: bright towards the sun, dull beneath.
              (glow
                ? ''
                : `
            if(vPaint.a<1.5){
              vec3 ball=vec3(vBall*2.6,0.); ball.z=sqrt(max(.04,1.-dot(ball,ball)));
              vec3 ray=(viewMatrix*vec4(uSunward,0.)).xyz,up=(viewMatrix*vec4(0.,1.,0.,0.)).xyz;
              diffuseColor.rgb*=uShade*(.86+.3*dot(ball,up))+uGleam*(.42+.95*max(0.,dot(ball,ray)));
            }`)
          )
      }
      const m = new T.Mesh(geometry, fleeting(material))
      m.frustumCulled = false
      m.visible = false
      m.layers.set(1)
      m.renderOrder = glow ? 3 : 2
      this.add(m)
      return m
    })
  }
  /** A puff that grows from `from` to `to` metres across `life` seconds. */
  puff(
    clock: number,
    x: number,
    y: number,
    z: number,
    v: [number, number, number],
    life: number,
    from: number,
    to: number,
    c: number,
    alpha: number,
    hot = false,
    drag = 1.5,
    drift = 0,
    own = false
  ) {
    if (this.puffs.length > 900) return
    const p = this.spare.pop() ?? ({} as Puff)
    tone.set(c)
    p.x = x
    p.y = y
    p.z = z
    p.vx = v[0]
    p.vy = v[1]
    p.vz = v[2]
    p.born = clock
    p.life = life
    p.from = from
    p.to = to
    p.r = tone.r
    p.g = tone.g
    p.b = tone.b
    p.alpha = alpha
    p.drag = drag
    p.drift = drift
    p.spin = Math.random() * tau
    p.hot = hot
    p.own = own
    this.puffs.push(p)
  }
  /** Muzzle flash and a slow bank of powder smoke rolling off downwind. */
  shot(clock: number, x: number, y: number, z: number, dx: number, dz: number) {
    for (let i = 0; i < 3; i++)
      this.puff(
        clock,
        x + dx * 0.12 * i,
        y,
        z + dz * 0.12 * i,
        [dx * 2, 0.05, dz * 2],
        0.1,
        0.18,
        0.42 - i * 0.08,
        0xffb24a,
        0.9,
        true,
        6
      )
    this.puff(clock, x, y, z, [0, 0, 0], 0.22, 0.6, 1, 0xff7a2a, 0.3, true)
    // Many small puffs of different greys: a cloud with a rolling edge.
    for (let i = 0; i < 30; i++) {
      const out = Math.random() ** 0.7 * 3.2,
        side = (Math.random() - 0.5) * (0.4 + out * 0.4),
        early = i < 10
      const grey = [0xf1eee6, 0xdedad1, 0xc9c4bb, 0xe8e3da][i % 4]
      this.puff(
        clock + (early ? 0 : Math.random() * 0.35),
        x + dx * 0.1,
        y + (Math.random() - 0.3) * 0.12,
        z + dz * 0.1,
        [dx * out - dz * side, 0.08 + Math.random() * 0.3, dz * out + dx * side],
        4 + Math.random() * 4,
        0.12 + Math.random() * 0.12,
        0.55 + Math.random() * 0.75 + out * 0.15,
        grey,
        0.62,
        false,
        1.6 + Math.random(),
        0.25 + Math.random() * 0.2
      )
    }
    for (let i = 0; i < 6; i++) {
      const a = Math.random() * tau
      this.puff(
        clock,
        x - dx * 0.4,
        y - 0.3,
        z - dz * 0.4,
        [Math.cos(a) * 0.8, 0.15, Math.sin(a) * 0.8],
        1.6,
        0.15,
        0.6,
        0xb19a78,
        0.45,
        false,
        3,
        0.1
      )
    }
  }
  /** A stone ball strikes: earth, chips of stone or wood, and dust. */
  impact(clock: number, x: number, y: number, z: number, wall: boolean) {
    for (let i = 0; i < 24; i++) {
      const a = Math.random() * tau,
        r = Math.random()
      this.puff(
        clock + Math.random() * 0.1,
        x,
        y,
        z,
        [Math.cos(a) * r * 1.6, 0.4 + Math.random() * 1.6, Math.sin(a) * r * 1.6],
        1.4 + Math.random() * 1.8,
        0.15 + Math.random() * 0.1,
        0.6 + Math.random() * 0.7,
        [0x9a7a52, 0x7f6448, 0xb4976e][i % 3] + (wall ? 0x202020 : 0),
        0.85,
        false,
        2.6,
        0.12
      )
    }
  }
  /** A gout of burning pitch: black smoke over short flames. */
  blaze(clock: number, x: number, y: number, z: number, size = 1) {
    for (let i = 0; i < 4; i++)
      this.puff(
        clock + i * 0.2,
        x + (Math.random() - 0.5) * 0.4 * size,
        y + 0.08,
        z + (Math.random() - 0.5) * 0.4 * size,
        [0, 0.6, 0],
        0.6 + Math.random() * 0.4,
        0.35 * size,
        0.65 * size,
        i % 2 ? 0xff8a2a : 0xffc65a,
        0.95,
        true,
        2
      )
    this.puff(clock, x, y + 0.05, z, [0, 0, 0], 1, 0.9 * size, 1.1 * size, 0xff6a20, 0.35, true)
    for (let i = 0; i < 4; i++)
      this.puff(
        clock + i * 0.22,
        x + (Math.random() - 0.5) * 0.3,
        y + 0.4,
        z + (Math.random() - 0.5) * 0.3,
        [(Math.random() - 0.5) * 0.2, 0.7, (Math.random() - 0.5) * 0.2],
        3 + Math.random(),
        0.4 * size,
        1.6 * size,
        [0x1c1916, 0x2b2622, 0x3a342e][i % 3],
        0.9,
        false,
        0.5,
        0.3
      )
  }
  steam(clock: number, x: number, y: number, z: number) {
    this.puff(clock, x, y, z, [0, 0.32, 0], 2.2, 0.12, 0.55, 0xf4f1ea, 0.5, false, 0.4, 0.12)
  }
  glow(clock: number, x: number, y: number, z: number, size: number, c = 0xff8a32, alpha = 0.6) {
    this.puff(clock, x, y, z, still, 0.001, size, size, c, alpha, true)
  }
  update(clock: number, dt: number, view?: T.Frustum) {
    const list = this.puffs
    const counts = [0, 0]
    for (const p of list) counts[+p.hot]++
    const attrs = this.layers2.map((m, j) => this.reserve(m, counts[j]))
    const at = [0, 0]
    let n = 0
    for (const p of list) {
      const age = Math.max(0, clock - p.born)
      if (age > p.life + 0.05 || p.life < 0.01) this.spare.push(p)
      else list[n++] = p
      if (age > p.life + 0.05 && p.life >= 0.01) continue
      if (clock < p.born) continue
      const f = clamp(age / Math.max(p.life, 0.001))
      // Exponential drag on the initial push, then a slow rise downwind.
      const k = (1 - Math.exp(-p.drag * age)) / p.drag
      const x = p.x + p.vx * k + wind.x * p.drift * age,
        y = p.y + p.vy * k + (p.hot ? 0 : 0.05 * age),
        z = p.z + p.vz * k + wind.z * p.drift * age
      const size = p.from + (p.to - p.from) * Math.sqrt(f)
      if (view && !view.intersectsSphere(probe.set(centre.set(x, y, z), size))) continue
      const fade = p.life < 0.01 ? 1 : p.hot ? 1 - f * f : Math.min(1, age * 6) * (1 - f) ** 1.4
      const j = +p.hot,
        a = attrs[j]
      if (!a) continue
      const i = at[j]++
      a.center.setXYZW(i, x, y, z, size)
      a.paint.setXYZW(i, p.r, p.g, p.b, p.alpha * fade)
      if (p.own) a.paint.setW(i, 2 + p.alpha * fade)
      a.spin.setX(i, p.spin + age * (p.hot ? 2 : 0.3))
    }
    list.length = n
    this.layers2.forEach((m, j) => this.show(m, at[j]))
    this.tremor *= Math.exp(-dt * 7)
  }
  private reserve(m: T.Mesh<T.InstancedBufferGeometry>, n: number) {
    if (!n) return null
    const g = m.geometry
    let center = g.getAttribute('centerSize') as T.InstancedBufferAttribute | undefined
    if (!center || center.count < n) {
      const cap = Math.max(32, 2 ** Math.ceil(Math.log2(n)))
      center = new T.InstancedBufferAttribute(new Float32Array(4 * cap), 4).setUsage(T.DynamicDrawUsage)
      g.setAttribute('centerSize', center)
      g.setAttribute(
        'paint',
        new T.InstancedBufferAttribute(new Float32Array(4 * cap), 4).setUsage(T.DynamicDrawUsage)
      )
      g.setAttribute('spin', new T.InstancedBufferAttribute(new Float32Array(cap), 1).setUsage(T.DynamicDrawUsage))
    }
    return {
      center,
      paint: g.getAttribute('paint') as T.InstancedBufferAttribute,
      spin: g.getAttribute('spin') as T.InstancedBufferAttribute,
    }
  }
  private show(m: T.Mesh<T.InstancedBufferGeometry>, n: number) {
    m.visible = n > 0
    m.geometry.instanceCount = n
    if (!n) return
    for (const key of ['centerSize', 'paint', 'spin']) {
      const a = m.geometry.getAttribute(key) as T.InstancedBufferAttribute
      a.clearUpdateRanges()
      a.addUpdateRange(0, n * a.itemSize)
      a.needsUpdate = true
    }
  }
  dispose() {
    for (const m of this.layers2) {
      m.geometry.dispose()
      m.material.dispose()
    }
  }
}
