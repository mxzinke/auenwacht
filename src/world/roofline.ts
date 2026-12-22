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
  constructor(size = 1024) {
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
    renderer.setRenderTarget(before)
    renderer.setClearColor(clear, alpha)
    renderer.shadowMap.needsUpdate = shadows
    scene.background = background
    scene.fog = fog
    scene.overrideMaterial = overrideMaterial
    hide.forEach((o, i) => (o.visible = shown[i]))
    this.range.z = 1
  }
  dispose() {
    this.target.dispose()
    this.paint.dispose()
  }
}
