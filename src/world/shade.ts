import * as T from 'three'

/** The sun's shadow in two halves. Houses, woods and hills stand still:
 * their map is drawn a slice at a time into a spare one and swapped in when
 * it is complete. People, beasts, sails and flags are drawn on top of a
 * copy of it in every picture. */

const everything = { test: () => false } as unknown as T.Layers
const whole = new T.Vector4(0, 0, 1, 1)
const single = new T.Vector2(1, 1)

interface Shot {
  light: T.DirectionalLight
  map: T.WebGLRenderTarget
  frustum: T.Frustum
}
type Hook = (lights: T.Light[], scene: T.Object3D, camera: T.Camera) => void

const weight = (o: T.Object3D) => {
  const m = o as T.Mesh
  const g = m.geometry as T.InstancedBufferGeometry
  const n = Math.min(g.index?.count ?? g.attributes.position?.count ?? 0, g.drawRange.count)
  // Leaves, the only casters with a cutout of their own, cost far more.
  return 200 + n * ((o as T.InstancedMesh).isInstancedMesh ? (o as T.InstancedMesh).count : 1)
}

const idle = { shadow: { autoUpdate: false, needsUpdate: false } }
export class SunShade {
  /** Which layers hold the casters that stand still. */
  readonly layers = new T.Layers()
  /** People and beasts. */
  actors?: T.Object3D
  casting = true
  slices = 1
  /** Pictures are gathered over time, so the grain may change with each. */
  restless = false
  size = 2048
  private basic = false
  private front: Shot
  private back: Shot
  private frame?: T.WebGLRenderTarget
  private queue: T.Object3D[] = []
  private movers: T.Object3D[] = []
  private next = 0
  private share = 0
  private running = false
  private started = false
  private touched = true
  private urgent = true
  private due = false
  private drawn = -1
  private readonly direct: Hook
  /** Finished maps so far, for the pictures that only follow a change. */
  version = 0
  constructor(
    private readonly r: T.WebGLRenderer,
    private readonly sun: T.DirectionalLight,
    scene: T.Scene,
    /** Drawn before anything else, so that a shadow never interrupts a picture. */
    early: T.Object3D
  ) {
    const shot = (): Shot => {
      const light = new T.DirectionalLight()
      light.shadow.camera.near = sun.shadow.camera.near
      light.shadow.camera.far = sun.shadow.camera.far
      light.shadow.camera.layers.enableAll()
      return { light, map: undefined as unknown as T.WebGLRenderTarget, frustum: new T.Frustum() }
    }
    this.front = shot()
    this.back = shot()
    const maps = r.shadowMap as unknown as { render: Hook }
    this.direct = maps.render.bind(r.shadowMap)
    maps.render = (lights, s, camera) => {
      if (s === early) {
        if (this.due) this.draw(scene, camera)
        return
      }
      // Stages for warming up shaders bring their own small sun.
      if (s !== scene) return this.direct(lights, s, camera)
      if (this.due && lights.includes(sun)) this.draw(s, camera)
    }
  }
  /** The frame into which the people of this picture cast their shadow. */
  get frustum() {
    return this.front.frustum
  }
  get ready() {
    return this.version > 0
  }
  /** Something that casts a shadow has changed; draw a new map soon, or at once. */
  touch(now = false) {
    this.touched = true
    if (now) {
      this.urgent = true
      this.running = false
    }
  }
  /** Casters have come and gone: nothing demolished may linger in the list. */
  restart() {
    this.touched = true
    this.running = false
  }
  /** A map is being drawn, a slice in every picture. */
  get busy() {
    return this.running
  }
  get wanting() {
    return this.touched && !this.running
  }
  /** Start a new map for this position of the sun. The caller has turned
   * `ghost` into place and fills the lists of trees with `frustum` next. */
  begin(place: (ghost: T.DirectionalLight) => void) {
    const { light, frustum } = this.back
    light.shadow.mapSize.set(this.size, this.size)
    place(light)
    light.updateMatrixWorld()
    light.target.updateMatrixWorld()
    light.shadow.updateMatrices(light)
    frustum.copy(light.shadow.getFrustum())
    this.touched = false
    this.running = true
    this.started = false
    return frustum
  }
  /** Ask for the actors of this picture and the next slice of the land. */
  prepare() {
    this.due = this.running || this.casting
    return this.due
  }
  configure(size: number, basic: boolean) {
    if (size === this.size && basic === this.basic && this.frame) return
    this.size = size
    this.basic = basic
    this.release()
    this.touch(true)
  }
  private target() {
    const map = new T.WebGLRenderTarget(this.size, this.size, { format: T.RedFormat, type: T.UnsignedByteType })
    const depth = new T.DepthTexture(this.size, this.size, T.UnsignedIntType)
    depth.format = T.DepthFormat
    depth.compareFunction = this.basic ? null : T.LessEqualCompare
    depth.minFilter = depth.magFilter = this.basic ? T.NearestFilter : T.LinearFilter
    map.depthTexture = depth
    return map
  }
  private readonly stage = { visible: true, layers: everything, children: [] as T.Object3D[] }
  private submit(shot: Shot, map: T.WebGLRenderTarget, list: T.Object3D[], camera: T.Camera, clear: boolean) {
    const r = this.r,
      wipe = r.clear,
      { light, frustum } = shot
    if (!list.length && !clear) return
    this.stage.children = list
    const proxy = {
      isDirectionalLight: true,
      shadow: {
        autoUpdate: true,
        needsUpdate: true,
        mapSize: light.shadow.mapSize,
        map,
        camera: light.shadow.camera,
        getFrameExtents: () => single,
        getViewportCount: () => 1,
        getViewport: () => whole,
        getCamera: () => light.shadow.camera,
        getFrustum: () => frustum,
        updateMatrices: () => {},
      },
    }
    if (!clear) r.clear = () => {}
    r.shadowMap.needsUpdate = true
    try {
      this.direct([proxy as unknown as T.Light], this.stage as unknown as T.Object3D, camera)
    } finally {
      r.clear = wipe
      r.shadowMap.needsUpdate = false
      this.stage.children = []
    }
  }
  private collect(scene: T.Object3D) {
    this.queue.length = this.movers.length = 0
    const visit = (o: T.Object3D) => {
      if (!o.visible || o === this.actors) return
      if ((o as T.Mesh).isMesh && o.castShadow && o.layers.test(this.layers)) {
        ;(o.userData.moves ? this.movers : this.queue).push(o)
        return
      }
      for (const child of o.children) visit(child)
    }
    visit(scene)
    let total = 0
    for (const o of this.queue) total += weight(o)
    this.share = total / Math.max(1, this.slices)
    this.next = 0
  }
  private kind?: T.ShadowMapType
  private draw(scene: T.Object3D, camera: T.Camera) {
    this.due = false
    const r = this.r
    if (this.kind !== r.shadowMap.type) {
      // A new way of filtering: three repaints all materials on this
      // occasion, for which it has to see the whole scene, not our stage.
      this.kind = r.shadowMap.type
      r.shadowMap.needsUpdate = true
      this.direct([idle as unknown as T.Light], scene, camera)
      r.shadowMap.needsUpdate = false
    }
    this.frame ??= this.target()
    this.front.map ??= this.target()
    this.back.map ??= this.target()
    let changed = false
    if (this.running) {
      const first = !this.started
      if (first) this.collect(scene)
      this.started = true
      const from = this.next
      let budget = this.urgent || !this.ready ? Infinity : this.share
      while (this.next < this.queue.length && budget > 0) budget -= weight(this.queue[this.next++])
      this.submit(this.back, this.back.map, this.queue.slice(from, this.next), camera, first)
      if (this.next >= this.queue.length) {
        this.running = this.urgent = false
        ;[this.front, this.back] = [this.back, this.front]
        this.version++
        const { shadow } = this.front.light,
          own = this.sun.shadow
        own.matrix.copy(shadow.matrix)
        own.radius = shadow.radius
        own.bias = shadow.bias
        own.normalBias = shadow.normalBias
        changed = true
      }
    }
    if (!this.ready) return
    const own = this.sun.shadow
    // The filter reads the first size only; the second turns its samples.
    own.mapSize.set(this.size, this.restless ? (r.info.render.frame % 32) * 5.588238 : 0)
    const actors: T.Object3D[] = []
    if (this.casting) {
      this.actors?.traverseVisible(o => {
        if (o.castShadow && (o as T.Mesh).isMesh) actors.push(o)
      })
      for (const o of this.movers) if (o.parent && o.visible) actors.push(o)
    }
    // Without anybody on the road the map of the land is the whole shadow.
    if (!this.casting) {
      own.map = this.front.map
      return
    }
    if (!changed && !actors.length && this.drawn === 0) return
    this.copy(this.front.map, this.frame)
    this.submit(this.front, this.frame, actors, camera, false)
    this.drawn = actors.length
    own.map = this.frame
    r.shadowMap.needsUpdate = false
  }
  private copy(from: T.WebGLRenderTarget, to: T.WebGLRenderTarget) {
    const r = this.r,
      gl = r.getContext() as WebGL2RenderingContext,
      before = r.getRenderTarget()
    const buffer = (t: T.WebGLRenderTarget) => {
      r.setRenderTarget(t)
      return (r.properties.get(t) as { __webglFramebuffer: WebGLFramebuffer }).__webglFramebuffer
    }
    const source = buffer(from),
      target = buffer(to)
    r.state.bindFramebuffer(gl.READ_FRAMEBUFFER, source)
    r.state.bindFramebuffer(gl.DRAW_FRAMEBUFFER, target)
    r.state.buffers.depth.setMask(true)
    r.state.setScissorTest(false)
    gl.blitFramebuffer(0, 0, this.size, this.size, 0, 0, this.size, this.size, gl.DEPTH_BUFFER_BIT, gl.NEAREST)
    r.state.bindFramebuffer(gl.READ_FRAMEBUFFER, null)
    r.setRenderTarget(before)
  }
  private release() {
    for (const map of [this.front.map, this.back.map, this.frame]) {
      map?.depthTexture?.dispose()
      map?.dispose()
    }
    this.frame = undefined
    this.front.map = this.back.map = undefined as unknown as T.WebGLRenderTarget
    this.sun.shadow.map = null
    this.running = false
    this.drawn = -1
    this.version = 0
  }
  /** The context is back, but its maps are blank. */
  restore() {
    this.release()
    this.touch(true)
  }
  dispose() {
    this.release()
  }
}
