import * as T from 'three'
import { between, dist, type Fort, type Point, type Stake } from '../state'
import { fort } from './castle'
import type { Land } from './land'

const kinds: Fort[] = ['timber', 'stone', 'gate']
/** Length of each model, stretched to the length of its stake. */
const lengths: Record<Fort, number> = { timber: 2, stone: 2, gate: 3 }

/** The town wall before it stands: a pale model while the lord decides, then
 * pegs and a cord until the masons arrive. */
export class Stakes {
  readonly group = new T.Group()
  private readonly tint: T.MeshLambertMaterial
  private readonly pegs: T.MeshLambertMaterial
  private readonly plan = new T.Group()
  private readonly survey = new T.Group()
  private planned?: readonly Stake[]
  private marked = ''
  private models?: Record<Fort, T.BufferGeometry>
  private readonly peg = new T.CylinderGeometry(0.045, 0.03, 0.85, 5).translate(0, 0.32, 0)
  private readonly cord = new T.BoxGeometry(1, 0.022, 0.022)
  constructor(
    mat: T.MeshLambertMaterial,
    private land: Land,
    private side: number
  ) {
    this.tint = mat.clone()
    this.tint.transparent = true
    this.tint.forceSinglePass = true
    this.tint.opacity = 0.72
    this.tint.color.setHex(0xe6ffd8)
    this.tint.emissive.setHex(0x1f5c37)
    this.pegs = new T.MeshLambertMaterial({ color: 0xd8c08c })
    this.group.add(this.plan, this.survey)
  }
  private clear(g: T.Group) {
    for (const o of [...g.children]) {
      g.remove(o)
      ;(o as T.InstancedMesh).dispose()
    }
  }
  private lay(
    into: T.Group,
    geo: T.BufferGeometry,
    mat: T.Material,
    n: number,
    place: (i: number, at: T.Object3D) => void
  ) {
    if (!n) return
    const mesh = new T.InstancedMesh(geo, mat, n)
    const at = new T.Object3D()
    for (let i = 0; i < n; i++) {
      at.position.set(0, 0, 0)
      at.rotation.set(0, 0, 0)
      at.scale.set(1, 1, 1)
      place(i, at)
      at.updateMatrix()
      mesh.setMatrixAt(i, at.matrix)
    }
    mesh.layers.set(1)
    mesh.computeBoundingSphere()
    into.add(mesh)
  }
  /** The proposal under discussion, or nothing. */
  propose(stakes: readonly Stake[] | undefined) {
    if (stakes === this.planned) return
    this.planned = stakes
    this.clear(this.plan)
    if (!stakes) return
    this.models ??= Object.fromEntries(
      kinds.map(kind => {
        const w = { id: 1, a: [0, 0] as Point, b: [lengths[kind], 0] as Point, kind, hp: 1, quiet_after: 0 }
        return [kind, fort({ ...w, open: true, iron: false, cauldron: false }, this.side).geometry()]
      })
    ) as Record<Fort, T.BufferGeometry>
    for (const kind of kinds) {
      const all = stakes.filter(s => s.kind === kind)
      this.lay(this.plan, this.models[kind], this.tint, all.length, (i, o) => {
        const { a, b } = all[i],
          at = between(a, b, 0.5)
        o.position.set(at[0], this.land.y(...at) + 0.03, at[1])
        o.rotation.y = Math.atan2(a[1] - b[1], b[0] - a[0])
        o.scale.x = dist(a, b) / lengths[kind]
      })
    }
  }
  /** What the masons still have to build. */
  mark(stakes: readonly Stake[]) {
    const key = stakes.length + ':' + (stakes[0]?.a ?? '') + (stakes.at(-1)?.b ?? '')
    if (key === this.marked) return
    this.marked = key
    this.clear(this.survey)
    const open = stakes.filter(s => s.over == null)
    this.lay(this.survey, this.peg, this.pegs, open.length, (i, o) => {
      const { a } = open[i]
      o.position.set(a[0], this.land.y(...a), a[1])
    })
    this.lay(this.survey, this.cord, this.pegs, open.length, (i, o) => {
      const { a, b } = open[i],
        ya = this.land.y(...a) + 0.62,
        yb = this.land.y(...b) + 0.62,
        d = dist(a, b)
      o.position.set((a[0] + b[0]) / 2, (ya + yb) / 2, (a[1] + b[1]) / 2)
      o.rotation.order = 'YZX'
      o.rotation.set(0, Math.atan2(a[1] - b[1], b[0] - a[0]), Math.atan2(yb - ya, d))
      o.scale.x = Math.hypot(d, yb - ya)
    })
  }
  dispose() {
    this.clear(this.plan)
    this.clear(this.survey)
    for (const g of Object.values(this.models ?? {})) g.dispose()
    this.peg.dispose()
    this.cord.dispose()
    this.tint.dispose()
    this.pegs.dispose()
  }
}
