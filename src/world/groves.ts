import { hash, Random } from './random'
import type { Land } from './land'
import type { Level } from './quality'

/** One stable seed list per district. Planting a new forester's house
 * should neither move a single distant oak nor resample the whole map. */
export const district = (x: number, z: number) => Math.floor(x / 11) * 100 + Math.floor(z / 11)
interface Plot {
  giants: number[]
  sward: number[]
  shade: number[]
}

export class Groves {
  tile?: number
  private plots = new Map<number, Plot>()
  private last?: Map<number, string>
  constructor(land: Land, level: Level) {
    const { g, march } = land
    const plot = (x: number, z: number) => {
      const key = district(x, z)
      let entry = this.plots.get(key)
      if (!entry) this.plots.set(key, (entry = { giants: [], sward: [], shade: [] }))
      return entry
    }
    const rnd = new Random(1451)
    for (let iz = g.z0 + 0.4; iz < g.z0 + g.h - 1; iz += 1.72) {
      for (let ix = g.x0 + 0.5; ix < g.x0 + g.w - 1; ix += 1.72) {
        rnd.seed = hash(Math.round(ix * 10) + 87, Math.round(iz * 10)) * 0xffffffff
        const x = ix + rnd.n(-0.67, 0.67),
          z = iz + rnd.n(-0.693, 0.693)
        plot(x, z).giants.push(x, z, rnd.seed)
      }
    }
    const count = (march ? [34000, 93700, 168000, 296000] : [6500, 17400, 31500, 56400])[level]
    for (let i = 0; i < count; i++) {
      rnd.seed = hash(i, 1703) * 0xffffffff
      const x = march ? rnd.n(g.x0 + 7, g.x0 + g.w - 7) : rnd.n(-32, 64)
      const z = march ? rnd.n(g.z0 + 7, g.z0 + g.h - 7) : rnd.n(-31, 36)
      plot(x, z).sward.push(i)
    }
  }
  changed(next: Map<number, string>) {
    const last = this.last
    this.last = next
    if (!last) return
    const dirty = new Set<number>()
    for (const [key, value] of next) if (last.get(key) !== value) dirty.add(key)
    for (const key of last.keys()) if (!next.has(key)) dirty.add(key)
    return dirty
  }
  *work(dirty?: Set<number>) {
    for (const [key, tile] of this.plots) {
      if (dirty && !dirty.has(key)) continue
      this.tile = key
      tile.shade.length = 0
      yield tile
    }
    this.tile = undefined
  }
  shadow(land: Land, dirty?: Set<number>) {
    // Crowns and outcrops extend by less than half an eleven-step district.
    // Redraw the neighbouring districts too, then commit just the changed
    // footprints plus their overhang. Overlapping crowns keep their order.
    const sources = new Set<number>()
    if (dirty)
      for (const key of dirty)
        for (let x = -1; x <= 1; x++) for (let z = -1; z <= 1; z++) sources.add(key + x * 100 + z)
    for (const [k, { shade }] of this.plots) {
      if (dirty && !sources.has(k)) continue
      for (let i = 0; i < shade.length; i += 4) land.crown(shade[i], shade[i + 1], shade[i + 2], shade[i + 3])
    }
    land.keepShade(dirty)
  }
}
