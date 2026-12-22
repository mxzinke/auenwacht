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
  /** Bumped whenever the map is drawn again. */
  version = 0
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
    const shown = hide.map(o => o.visible)
    for (const o of hide) o.visible = false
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
    this.pixels ??= new Uint8Array(this.size * this.size * 4)
    renderer.readRenderTargetPixels(this.target, 0, 0, this.size, this.size, this.pixels)
    renderer.setRenderTarget(before)
    renderer.setClearColor(clear, alpha)
    renderer.shadowMap.needsUpdate = shadows
    scene.background = background
    scene.fog = fog
    scene.overrideMaterial = overrideMaterial
    hide.forEach((o, i) => (o.visible = shown[i]))
    this.range.z = 1
    this.version++
  }
  private decode(k: number) {
    const px = this.pixels!
    if (px[k] === 255 && px[k + 1] === 255 && px[k + 2] === 255) return -99
    const depth = px[k] / 256 + px[k + 1] / 65536 + px[k + 2] / 16777216 + px[k + 3] / 4278190080
    return this.range.x - depth * this.range.y
  }
  /** Every texel where a roof, wall walk or tower ends in a drop to the
   * ground: the edge point, its height, and the outward direction. */
  edges(
    ground: (x: number, z: number) => number,
    visit: (x: number, y: number, z: number, dx: number, dz: number) => void
  ) {
    if (!this.pixels || !this.range.z) return
    const n = this.size
    const [x0, z0, w, h] = this.area
    const heights = new Float32Array(n * n)
    for (let i = 0; i < n * n; i++) heights[i] = this.decode(i * 4)
    const tx = w / n,
      tz = h / n
    for (let j = 1; j < n - 1; j++)
      for (let i = 1; i < n - 1; i++) {
        const k = j * n + i,
          top = heights[k]
        if (top < -50) continue
        // Rows run from the far side of the map (larger z) to the near.
        let dx = 0,
          dz = 0
        if (top - heights[k + 1] > 0.8) dx += 1
        if (top - heights[k - 1] > 0.8) dx -= 1
        if (top - heights[k + n] > 0.8) dz -= 1
        if (top - heights[k - n] > 0.8) dz += 1
        if (!dx && !dz) continue
        const x = x0 + (i + 0.5) * tx,
          z = z0 + h - (j + 0.5) * tz
        if (top < ground(x, z) + 1.6) continue
        const l = Math.hypot(dx, dz)
        visit(x + (dx / l) * tx * 0.5, top, z + (dz / l) * tz * 0.5, dx / l, dz / l)
      }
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
