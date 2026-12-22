import * as T from 'three'

const above = 160,
  near = 1,
  far = 260

/** The first surface seen from straight above: roofs, wall walks, the
 * ground and the water. Drawn once whenever the buildings change, so that
 * rain splashes on the roofs, drops stop at the eaves and nothing falls
 * inside a house. Trees, people and the weather itself are left out. */
export class Roofline {
  private readonly target: T.WebGLRenderTarget
  private readonly camera = new T.OrthographicCamera(-1, 1, 1, -1, near, far)
  private readonly paint = new T.MeshDepthMaterial({ depthPacking: T.RGBADepthPacking, side: T.DoubleSide })
  /** World xz to the map's clip space. */
  readonly matrix = new T.Matrix4()
  /** Height of the camera minus near, the depth span, and 1 once drawn. */
  readonly range = new T.Vector3(above - near, far - near, 0)
  /** The map read back once per drawing, for questions asked on the CPU. */
  private pixels: Uint8Array | null = null
  private readonly size: number
  private readonly probe = new T.Vector3()
  private readonly area = [0, 0, 1, 1]
  /** Bumped whenever the map is drawn again, and once it has been read. */
  version = 0
  read = 0
  private reading = false
  /** Milliseconds the last drawing took, for measurements. */
  cost = 0
  constructor(size = 1024) {
    this.size = size
    this.target = new T.WebGLRenderTarget(size, size, {
      minFilter: T.NearestFilter,
      magFilter: T.NearestFilter,
      generateMipmaps: false,
      depthBuffer: true,
    })
    this.camera.up.set(0, 0, -1)
    this.camera.layers.set(0)
    this.camera.layers.enable(1)
  }
  get texture() {
    return this.target.texture
  }
  draw(renderer: T.WebGLRenderer, scene: T.Scene, hide: T.Object3D[], x0: number, z0: number, w: number, h: number) {
    const start = performance.now()
    const c = this.camera
    const cx = x0 + w / 2,
      cz = z0 + h / 2
    c.left = -w / 2
    c.right = w / 2
    c.top = h / 2
    c.bottom = -h / 2
    c.position.set(cx, above, cz)
    c.lookAt(cx, 0, cz)
    c.updateProjectionMatrix()
    c.updateMatrixWorld()
    this.matrix.multiplyMatrices(c.projectionMatrix, c.matrixWorldInverse)
    this.area.splice(0, 4, x0, z0, w, h)
    // Hidden helpers, such as the boxes for picking, draw nothing on screen
    // and must not stand in the map either.
    const unseen: T.Object3D[] = [...hide]
    scene.traverseVisible(o => {
      const m = (o as T.Mesh).material as T.Material | T.Material[] | undefined
      if (!m) return
      const first = Array.isArray(m) ? m[0] : m
      if (first && (!first.visible || !first.colorWrite)) unseen.push(o)
    })
    const shown = unseen.map(o => o.visible)
    for (const o of unseen) o.visible = false
    const { background, fog, overrideMaterial } = scene
    scene.background = null
    scene.fog = null
    scene.overrideMaterial = this.paint
    // The sun's shadows must not be redrawn from up here, without trees.
    const shadows = renderer.shadowMap.needsUpdate
    renderer.shadowMap.needsUpdate = false
    const before = renderer.getRenderTarget()
    const clear = renderer.getClearColor(new T.Color()),
      alpha = renderer.getClearAlpha()
    renderer.setRenderTarget(this.target)
    // Depth 1 unpacks to the deepest point: no surface at all.
    renderer.setClearColor(0xffffff, 1)
    renderer.clear()
    renderer.render(scene, c)
    renderer.setRenderTarget(before)
    renderer.setClearColor(clear, alpha)
    renderer.shadowMap.needsUpdate = shadows
    scene.background = background
    scene.fog = fog
    scene.overrideMaterial = overrideMaterial
    unseen.forEach((o, i) => (o.visible = shown[i]))
    this.range.z = 1
    this.version++
    this.cost = performance.now() - start
    this.fetch(renderer)
  }
  /** Copy the map to the CPU without stalling the picture: the GPU fills a
   * buffer in the background and hands it over a frame or two later. */
  private fetch(renderer: T.WebGLRenderer) {
    if (this.reading) return
    this.reading = true
    const version = this.version
    const n = this.size
    const into = new Uint8Array(n * n * 4)
    const done = () => {
      this.pixels = into
      this.read = version
      this.reading = false
      if (this.version !== version) this.fetch(renderer)
    }
    renderer
      .readRenderTargetPixelsAsync(this.target, 0, 0, n, n, into)
      .then(done)
      .catch(() => {
        renderer.readRenderTargetPixels(this.target, 0, 0, n, n, into)
        done()
      })
  }
  private decode(k: number) {
    const px = this.pixels!
    if (px[k] === 255 && px[k + 1] === 255 && px[k + 2] === 255) return -99
    const depth = px[k] / 256 + px[k + 1] / 65536 + px[k + 2] / 16777216 + px[k + 3] / 4278190080
    return this.range.x - depth * this.range.y
  }
  /** Rows j0 to j1 of the map: every texel where a roof ends over a drop
   * of a storey and the roof carries on inward for a metre, so poles,
   * sails, battlements and thin cloth are left out. Gives the edge point,
   * its height and the outward direction. */
  edges(
    j0: number,
    j1: number,
    ground: (x: number, z: number) => number,
    visit: (x: number, y: number, z: number, dx: number, dz: number) => void
  ) {
    if (!this.pixels) return
    const n = this.size
    const [x0, z0, w, h] = this.area
    const tx = w / n,
      tz = h / n
    const px = this.pixels
    const { x: lift, y: span } = this.range
    const at = (i: number, j: number) => {
      const k = (j * n + i) * 4
      return px[k] === 255 && px[k + 1] === 255 ? -99 : lift - ((px[k] * 256 + px[k + 1]) / 65536) * span
    }
    for (let j = Math.max(3, j0); j < Math.min(n - 3, j1); j++)
      for (let i = 3; i < n - 3; i++) {
        const top = at(i, j)
        if (top < -50) continue
        // Outward towards a drop; j grows towards smaller z.
        let di = 0,
          dj = 0
        if (top - at(i + 1, j) > 1.2) di++
        if (top - at(i - 1, j) > 1.2) di--
        if (top - at(i, j + 1) > 1.2) dj++
        if (top - at(i, j - 1) > 1.2) dj--
        if (!di && !dj) continue
        if (at(i - 2 * di, j - 2 * dj) < top - 0.12 || at(i - 3 * di, j - 3 * dj) < top - 0.12) continue
        // An eave runs on to both sides; the end of a beam does not.
        if (Math.abs(at(i - 2 * dj, j + 2 * di) - top) > 0.35 || Math.abs(at(i + 2 * dj, j - 2 * di) - top) > 0.35)
          continue
        const x = x0 + (i + 0.5) * tx,
          z = z0 + h - (j + 0.5) * tz
        if (top < ground(x, z) + 2.1) continue
        const l = Math.hypot(di, dj),
          dx = di / l,
          dz = -dj / l
        visit(x + dx * tx * 0.5, top, z + dz * tz * 0.5, dx, dz)
      }
  }
  get rows() {
    return this.size
  }
  /** Height of the first surface from above at x, z, or -99 for none. */
  heightAt(x: number, z: number) {
    const px = this.pixels
    if (!px || !this.range.z) return -99
    const p = this.probe.set(x, 0, z).applyMatrix4(this.matrix)
    const n = this.size
    const i = Math.floor((p.x * 0.5 + 0.5) * n),
      j = Math.floor((p.y * 0.5 + 0.5) * n)
    if (i < 0 || j < 0 || i >= n || j >= n) return -99
    return this.decode((j * n + i) * 4)
  }
  /** World metres per texel of the map, along x. */
  get texel() {
    return 2 / (this.matrix.elements[0] * this.size)
  }
  dispose() {
    this.target.dispose()
    this.paint.dispose()
  }
}
