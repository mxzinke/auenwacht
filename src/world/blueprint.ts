import * as T from 'three'
import { beside, between, dist, type Fort, type Kind, type Point } from '../state'
import { fort, watchtower } from './castle'
import { house, sails } from './houses'
import type { Land } from './land'
import type { Estimate } from '../engine'

/** One shared ghost mesh per active tool. It lives in the moving layer and
 * never changes the cached terrain or participates in picking. */
export class Blueprint {
  readonly group = new T.Group()
  private readonly tint: T.MeshLambertMaterial
  private model = ''
  private readonly parts: T.Group[] = []
  private geo?: T.BufferGeometry
  private sail?: T.Mesh
  constructor(
    mat: T.MeshLambertMaterial,
    private land: Land,
    private side: number
  ) {
    this.tint = mat.clone()
    this.tint.transparent = true
    this.tint.forceSinglePass = true
    this.tint.opacity = 0.68
    this.group.visible = false
  }
  hide() {
    this.group.visible = false
  }
  show(
    kind: Kind | Fort,
    p: Point,
    from: Point | null,
    estimate: Estimate | undefined,
    invalid: boolean,
    facing?: number,
    frontage = 1
  ) {
    const wall = kind === 'stone' || kind === 'timber' || kind === 'gate'
    const d = from ? dist(p, from) : 0
    if (wall && (!from || d < 0.3 || d > (kind === 'gate' ? 6 : 25))) return this.hide()
    const slot = estimate?.slot ?? 10
    const key = kind + '#' + (wall ? 0 : slot)
    this.group.visible = true
    this.tint.color.setHex(invalid ? 0xff8167 : 0xd9ffce)
    this.tint.emissive.setHex(invalid ? 0xa71808 : estimate?.blocked.length ? 0x8e5e0a : 0x238750)
    if (key !== this.model) {
      this.disposeGeometry()
      this.model = key
      const kit = wall
        ? fort(
            {
              id: 1,
              a: [0, 0],
              b: [kind === 'gate' ? 3 : 2, 0],
              kind,
              hp: 1,
              open: false,
              iron: false,
              cauldron: false,
              quiet_after: 0,
            },
            this.side
          )
        : kind === 'tower'
          ? watchtower(this.side)
          : house(kind, slot, this.side)
      this.geo = kit.geometry()
      this.sail = undefined
      if (kit.sails) {
        this.sail = sails().mesh(this.tint, false, false)
        this.sail.position.set(...kit.sails)
        this.sail.rotation.z = 0.54
        this.sail.layers.set(1)
      }
    }
    const count = kind === 'gable' ? frontage : !wall || kind === 'gate' ? 1 : Math.max(1, Math.round(d / 2))
    while (this.parts.length < count) {
      const o = new T.Group(),
        mesh = new T.Mesh(this.geo!, this.tint)
      mesh.layers.set(1)
      o.add(mesh)
      if (this.sail) o.add(this.sail)
      this.parts.push(o)
      this.group.add(o)
    }
    this.parts.forEach((o, i) => {
      o.visible = i < count
      if (!o.visible) return
      const at = wall ? between(from!, p, (i + 0.5) / count) : kind === 'gable' ? beside(p, facing ?? 0, i) : p
      o.position.set(at[0], this.land.y(...at) + 0.035, at[1])
      if (wall) {
        o.scale.x = d / (count * (kind === 'gate' ? 3 : 2))
        o.rotation.y = Math.atan2(from![1] - p[1], p[0] - from![0])
      } else {
        o.rotation.y =
          facing === undefined ? (estimate?.building?.bearing ?? 0.184 + this.side * Math.PI) : (facing * Math.PI) / 4
      }
    })
  }
  private disposeGeometry() {
    this.group.clear()
    this.parts.length = 0
    this.geo?.dispose()
    this.sail?.geometry.dispose()
  }
  dispose() {
    this.disposeGeometry()
    this.tint.dispose()
  }
}
