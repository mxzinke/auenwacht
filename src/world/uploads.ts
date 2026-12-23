import * as T from 'three'

/** Everything that changed since the last picture goes to the graphics card
 * before the first stroke of the next one. Three sends each buffer right
 * before the draw that reads it, and on tablets and Apple's chips an upload
 * in the middle of a pass ends that pass: the whole target is written to
 * memory and read back, up to a hundred times a picture.
 *
 * The same empty stage also draws the sun's shadow first, or it would cut
 * the picture that asks for it in two. */

type Source = T.BufferAttribute | T.InterleavedBuffer

/** Textures filled anew for this picture, such as the poses of the people. */
export const sheets = new Set<T.Texture>()

export class Uploads {
  readonly stage = new T.Scene()
  private readonly camera = new T.OrthographicCamera()
  /** An object with such a paint is made ready, but never drawn. */
  private readonly unseen = new T.MeshBasicMaterial({ visible: false })
  private readonly known = new WeakMap<Source, number>()
  private readonly due: T.Mesh[] = []
  private readonly paints: (T.Material | T.Material[])[] = []
  private readonly culled: boolean[] = []
  constructor(
    private readonly r: T.WebGLRenderer,
    private readonly scene: T.Scene
  ) {
    this.stage.matrixWorldAutoUpdate = false
    this.camera.layers.enableAll()
  }
  /** Whether it has changed. What nobody has looked at yet stays with three,
   * so the far side of the valley is not loaded before it is seen. */
  private changed(a: T.BufferAttribute | T.InterleavedBufferAttribute | T.GLBufferAttribute | null | undefined) {
    if (!a) return false
    const source = ((a as T.InterleavedBufferAttribute).data ?? a) as Source,
      before = this.known.get(source)
    if (before === source.version) return false
    this.known.set(source, source.version)
    return before !== undefined
  }
  private visit(o: T.Object3D) {
    if (!o.visible) return
    const m = o as T.InstancedMesh
    if (m.geometry) {
      const g = m.geometry
      let dirty = this.changed(g.index)
      // No early way out: every version has to be noted.
      for (const name in g.attributes) if (this.changed(g.attributes[name])) dirty = true
      if (m.isInstancedMesh) {
        if (this.changed(m.instanceMatrix)) dirty = true
        if (this.changed(m.instanceColor)) dirty = true
      }
      if (dirty) this.due.push(m)
    }
    for (const child of o.children) this.visit(child)
  }
  /** Call once all lists of this picture are filled. */
  send() {
    const { r, due, paints, culled } = this
    for (const t of sheets) r.initTexture(t)
    sheets.clear()
    this.visit(this.scene)
    const sorted = r.sortObjects
    for (const o of due) {
      paints.push(o.material)
      culled.push(o.frustumCulled)
      o.material = this.unseen
      o.frustumCulled = false
    }
    // Lent, not added: their parents stay who they are.
    this.stage.children = due
    r.sortObjects = false
    try {
      r.render(this.stage, this.camera)
    } finally {
      r.sortObjects = sorted
      this.stage.children = []
      due.forEach((o, i) => {
        o.material = paints[i]
        o.frustumCulled = culled[i]
      })
      due.length = paints.length = culled.length = 0
    }
  }
  dispose() {
    this.unseen.dispose()
  }
}
