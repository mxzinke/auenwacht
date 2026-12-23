import * as T from 'three'
import type { Renderer } from '../gpu/renderer'

/** The sun's shadow in two halves. Houses, woods and hills stand still:
 * their map is drawn a slice at a time into a spare one and swapped in when
 * it is complete. People, beasts, sails and flags are drawn on top of a
 * copy of it in every picture. */

interface Shot {
  light: T.DirectionalLight
  map: T.RenderTarget
  frustum: T.Frustum
}

const weight = (o: T.Object3D) => {
  const m = o as T.Mesh
  const g = m.geometry as T.InstancedBufferGeometry
  const n = Math.min(g.index?.count ?? g.attributes.position?.count ?? 0, g.drawRange.count)
  // Leaves, the only casters with a cutout of their own, cost far more.
  return 200 + n * ((o as T.InstancedMesh).isInstancedMesh ? (o as T.InstancedMesh).count : 1)
}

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
  private front: Shot
  private back: Shot
  private frame?: T.RenderTarget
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
  /** Finished maps so far, for the pictures that only follow a change. */
  version = 0
  constructor(
    private readonly r: Renderer,
    private readonly sun: T.DirectionalLight
  ) {
    const shot = (): Shot => {
      const light = new T.DirectionalLight()
      light.shadow.camera.near = sun.shadow.camera.near
      light.shadow.camera.far = sun.shadow.camera.far
      light.shadow.camera.layers.enableAll()
      return { light, map: undefined as unknown as T.RenderTarget, frustum: new T.Frustum() }
    }
    this.front = shot()
    this.back = shot()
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
  configure(size: number) {
    if (size === this.size && this.frame) return
    this.size = size
    this.release()
    this.touch(true)
  }
  private target() {
    const map = new T.RenderTarget(this.size, this.size, { count: 0 })
    const depth = new T.DepthTexture(this.size, this.size)
    depth.compareFunction = T.LessEqualCompare
    depth.minFilter = depth.magFilter = T.LinearFilter
    // Steps of a few millimetres at half the bytes. Chips with a memory of
    // their own are quicker with whole words.
    if (this.r.card.tiles) depth.userData.format = 'depth16unorm'
    map.depthTexture = depth
    return map
  }
  private submit(shot: Shot, map: T.RenderTarget, list: T.Object3D[], camera: T.Camera, clear: boolean) {
    if (list.length || clear) this.r.cast(list, shot.light.shadow.camera, shot.frustum, map, clear, camera)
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
  /** Draw what `prepare` asked for, before anything else of the picture. */
  draw(scene: T.Object3D, camera: T.Camera) {
    if (!this.due) return
    this.due = false
    this.r.label = 'shadow'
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
    own.mapSize.set(this.size, this.restless ? (this.r.info.render.frame % 32) * 5.588238 : 0)
    const actors: T.Object3D[] = []
    if (this.casting) {
      this.actors?.traverseVisible(o => {
        if (o.castShadow && (o as T.Mesh).isMesh) actors.push(o)
      })
      for (const o of this.movers) if (o.parent && o.visible) actors.push(o)
    }
    // Without anybody on the road the map of the land is the whole shadow.
    if (!this.casting) {
      own.map = this.front.map as never
      return
    }
    if (!changed && !actors.length && this.drawn === 0) return
    this.r.copyDepth(this.front.map, this.frame)
    this.submit(this.front, this.frame, actors, camera, false)
    this.drawn = actors.length
    own.map = this.frame as never
  }
  private release() {
    for (const map of [this.front.map, this.back.map, this.frame]) {
      map?.depthTexture?.dispose()
      map?.dispose()
    }
    this.frame = undefined
    this.front.map = this.back.map = undefined as unknown as T.RenderTarget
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
