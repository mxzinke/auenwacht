import * as T from 'three'
import { occluderLayer } from './visibility'

/** Only the depth at a soldier and up to four pixels around him can
 * contribute to an outline. Keep the original depth projection and
 * the complete shadow pass, even when it runs inside the depth pass. */
export class InkWindow {
  readonly uv = new T.Vector4()
  private matrix = new T.Matrix4()
  private sphere = new T.Sphere()
  private cameraSpace = new T.Matrix4()
  private volume = new T.Frustum()
  private skipped: T.Mesh[] = []
  private depth = 0
  fit(scene: T.Scene, camera: T.PerspectiveCamera, width: number, height: number) {
    const p = camera.projectionMatrix.elements
    let l = 1,
      r = 0,
      b = 1,
      t = 0,
      far = 0
    scene.traverseVisible(o => {
      if (!(o instanceof T.InstancedMesh) || !o.layers.isEnabled(2)) return
      this.cameraSpace.multiplyMatrices(camera.matrixWorldInverse, o.matrixWorld)
      if (!o.geometry.boundingSphere) o.geometry.computeBoundingSphere()
      for (let i = 0; i < o.count; i++) {
        o.getMatrixAt(i, this.matrix)
        const s = this.sphere
          .copy(o.geometry.boundingSphere!)
          .applyMatrix4(this.matrix)
          .applyMatrix4(this.cameraSpace)
        const { x, y, z } = s.center,
          d = -z,
          a = s.radius
        far = Math.max(far, d + a)
        if (d <= a) {
          l = b = 0
          r = t = 1
          continue
        }
        // Project a box containing the sphere, including off-axis views.
        const x0 = (x - a) * p[0],
          x1 = (x + a) * p[0],
          y0 = (y - a) * p[5],
          y1 = (y + a) * p[5]
        l = Math.min(l, 0.5 + 0.5 * (x0 / (x0 < 0 ? d - a : d + a) - p[8]))
        r = Math.max(r, 0.5 + 0.5 * (x1 / (x1 > 0 ? d - a : d + a) - p[8]))
        b = Math.min(b, 0.5 + 0.5 * (y0 / (y0 < 0 ? d - a : d + a) - p[9]))
        t = Math.max(t, 0.5 + 0.5 * (y1 / (y1 > 0 ? d - a : d + a) - p[9]))
      }
    })
    if (!far) return false
    const down = (v: number) => Math.max(0, Math.floor(v * 32) / 32)
    const up = (v: number) => Math.min(1, Math.ceil(v * 32) / 32)
    this.uv.set(down(l - 8 / width), down(b - 8 / height), up(r + 8 / width), up(t + 8 / height))
    this.depth = Math.ceil(far + 1)
    return this.uv.z > this.uv.x && this.uv.w > this.uv.y
  }
  get key() {
    return this.uv.toArray().join(',') + ':' + this.depth
  }
  narrow(scene: T.Scene, camera: T.PerspectiveCamera) {
    const { x, y, z, w } = this.uv
    const m = this.matrix.makeScale(1 / (z - x), 1 / (w - y), 1)
    m.setPosition((1 - x - z) / (z - x), (1 - y - w) / (w - y), 0)
    this.volume.setFromProjectionMatrix(m.multiply(camera.projectionMatrix).multiply(camera.matrixWorldInverse))
    this.volume.planes[4].setComponents(0, 0, 1, this.depth).applyMatrix4(camera.matrixWorld)
    scene.traverseVisible(o => {
      if (!(o instanceof T.Mesh) || !o.layers.isEnabled(occluderLayer)) return
      if (o instanceof T.InstancedMesh) {
        if (!o.geometry.boundingSphere) o.geometry.computeBoundingSphere()
        for (let i = 0; i < o.count; i++) {
          o.getMatrixAt(i, m)
          if (
            this.volume.intersectsSphere(
              this.sphere.copy(o.geometry.boundingSphere!).applyMatrix4(m).applyMatrix4(o.matrixWorld)
            )
          )
            return
        }
      } else if (this.volume.intersectsObject(o)) return
      o.layers.disable(occluderLayer)
      this.skipped.push(o)
    })
  }
  restore() {
    for (const o of this.skipped) o.layers.enable(occluderLayer)
    this.skipped.length = 0
  }
}
