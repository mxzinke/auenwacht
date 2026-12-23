import { HouseKit, lantern } from './details'
import { Kit, type Vec } from './kit'
import { Skin } from './materials'
import { Dark, Gold, Ink, Oak, Wood, banner, tint } from './palette'
import { bucket, ladder, log, rope, rough } from './props'
import { Random, tau } from './random'
import { hewn, limb } from './sculpt'
import { roofPlane } from './shingles'
import { bell, type Stage } from './church'
import { STEPS, scaffold, yard } from './rising'
import { mix } from '../state'

/* Gothic minster, the great work of the march. Local layout, west front to +Z:
 *
 *   west towers  z  2.65 .. 3.95, x ±0.55 .. ±1.85, belfry to 6.4, spires to ~10
 *   nave         z -1.0 .. 2.65, walls at x ±0.75 to 3.9, ridge 5.45
 *   aisles       x ±0.75 .. ±1.65, eave 2.0, flying buttresses over them
 *   choir        z -2.9 .. -1.0 and a five sided apse around z -2.9
 *
 * Stages: foundation, choir, nave, towers, bells and spires. */

const wall = 0xe4d8be,
  dressed = 0xf1e9d6,
  shade = 0xcdbd9c,
  footing = 0xa39886,
  slate = 0x4c5d72,
  lead = 0x667079,
  glass = [0x2f4fa8, 0xa82a36, 0xdba941, 0x3a7d4c, 0x6a4596, 0x2f4fa8]

const nave = { z0: -1.0, z1: 2.65, half: 0.75, eave: 3.9, ridge: 5.45 },
  aisle = { half: 1.65, eave: 2.0, top: 2.78 },
  tower = { z0: 2.65, z1: 3.95, x: 1.2, half: 0.65, shaft: 5.0, belfry: 6.35, spire: 9.9 },
  choir = { z0: -2.9, eave: 3.7, ridge: 5.2 },
  bays = [2.2, 1.3, 0.4, -0.5],
  floor = 0.26

/** Ashlar wall between two points on the plan, standing from y0 to y1. */
function wallRun(m: Kit, a: [number, number], b: [number, number], y0: number, y1: number, t: number, col = wall) {
  const l = Math.hypot(b[0] - a[0], b[1] - a[1])
  m.at((a[0] + b[0]) / 2, 0, (a[1] + b[1]) / 2, Math.atan2(b[0] - a[0], b[1] - a[1]), () =>
    m.box(0, (y0 + y1) / 2, 0, t, y1 - y0, l, col, Skin.Stone, y0 < 0.5 ? 0.72 : 0.92)
  )
}
/** A moulded string course along a run. */
function course(m: Kit, a: [number, number], b: [number, number], y: number, out: number) {
  const l = Math.hypot(b[0] - a[0], b[1] - a[1])
  m.at((a[0] + b[0]) / 2, 0, (a[1] + b[1]) / 2, Math.atan2(b[0] - a[0], b[1] - a[1]), () => {
    m.box(0, y, 0, out, 0.07, l + 0.04, dressed, Skin.Plaster)
    m.box(0, y - 0.055, 0, out - 0.05, 0.04, l, shade, Skin.Plaster)
  })
}

/** A pointed lancet of stained glass in a moulded surround, facing +Z. */
function lancet(m: HouseKit, x: number, y: number, z: number, w: number, h: number, seed: number, rich: boolean) {
  const r = new Random(seed)
  const half = w / 2,
    spring = y + h - w * 0.85
  m.at(x, 0, z, 0, () => {
    // The dark reveal behind the glass.
    m.box(0, (y + y + h) / 2 - w * 0.2, -0.01, w + 0.04, h - w * 0.4, 0.02, Ink)
    const point = (t: number, s = 1): Vec => {
      // Two arcs struck from the opposite springing points.
      const a = t * (Math.PI / 3)
      const cx = -half * s + w * s
      return [cx - Math.cos(a) * w * s, spring + Math.sin(a) * w * 0.98, 0]
    }
    const lights = rich ? 2 : 1
    const rows = Math.max(3, Math.round((spring - y) / (rich ? 0.12 : 0.2)))
    for (let k = 0; k < lights; k++) {
      const a = -half + (k * w) / lights + 0.012,
        b = a + w / lights - 0.024
      for (let j = 0; j < rows; j++) {
        const lo = y + ((spring - y) * j) / rows + 0.006,
          hi = y + ((spring - y) * (j + 1)) / rows - 0.006
        m.face(
          [
            [a, lo, 0.004],
            [b, lo, 0.004],
            [b, hi, 0.004],
            [a, hi, 0.004],
          ],
          r.pick(glass),
          Skin.Glass,
          [
            [0.3, 0.75],
            [0.7, 0.75],
            [0.7, 0.35],
            [0.3, 0.35],
          ]
        )
      }
    }
    // The head: a fan of panes under the pointed arch.
    const n = rich ? 6 : 4
    for (let i = 0; i < n; i++) {
      const t0 = i / n,
        t1 = (i + 1) / n
      const p = (t: number): Vec => (t <= 0.5 ? point(t * 2, 1) : point((1 - t) * 2, -1))
      m.face(
        [[0, spring, 0.004], p(t0), p(t1)].map(v => [v[0], v[1], 0.004] as Vec),
        glass[(seed + i) % 5],
        Skin.Glass,
        [
          [0.5, 0.5],
          [0.4, 0.3],
          [0.6, 0.3],
        ]
      )
    }
    // Jambs, arch stones, sill and the mullion.
    for (const s of [-1, 1])
      m.box(s * (half + 0.035), (y + spring) / 2, 0.02, 0.07, spring - y, 0.06, dressed, Skin.Plaster)
    const steps = 6
    for (const s of [-1, 1])
      for (let i = 0; i < steps; i++) {
        const a = point(i / steps, s),
          b = point((i + 1) / steps, s)
        const out = (v: Vec): Vec => [v[0] + s * 0.035 * Math.cos((i / steps) * (Math.PI / 3)), v[1] + 0.02, 0.02]
        m.beam(out(a), out(b), 0.07, dressed, 0.06, Skin.Plaster)
      }
    m.box(0, y - 0.03, 0.03, w + 0.16, 0.06, 0.09, dressed, Skin.Plaster)
    if (rich) {
      m.box(0, (y + spring) / 2, 0.012, 0.025, spring - y, 0.02, dressed, Skin.Plaster)
      m.blob(0, spring + w * 0.42, 0.014, w * 0.13, w * 0.13, 0.01, dressed)
    }
  })
}

/** The rose: glass wheel, tracery spokes, a ring of trefoil lights. */
function rose(m: HouseKit, x: number, y: number, z: number, r: number, rich: boolean, side: number) {
  const n = rich ? 16 : 10
  m.at(x, y, z, 0, () => {
    const ring = (r0: number, r1: number, k: number, dz: number, col: number, skin = Skin.Plaster) => {
      for (let i = 0; i < k; i++) {
        const a = (i * tau) / k,
          b = ((i + 1) * tau) / k
        const p = (t: number, s: number): Vec => [Math.cos(t) * s, Math.sin(t) * s, dz]
        m.quad(p(a, r0), p(b, r0), p(b, r1), p(a, r1), col, skin)
      }
    }
    ring(0, r * 1.02, n * 2, -0.01, Ink, Skin.Plain)
    for (let i = 0; i < n; i++) {
      const a = (i * tau) / n + 0.02,
        b = ((i + 1) * tau) / n - 0.02
      const p = (t: number, s: number): Vec => [Math.cos(t) * s, Math.sin(t) * s, 0.004]
      m.face([p(a, r * 0.3), p(b, r * 0.3), p(b, r * 0.9), p(a, r * 0.9)], glass[i % 5], Skin.Glass, [
        [0.35, 0.8],
        [0.65, 0.8],
        [0.65, 0.35],
        [0.35, 0.35],
      ])
      if (rich)
        m.face([p(a, r * 0.16), p(b, r * 0.16), p(b, r * 0.27), p(a, r * 0.27)], glass[(i + 2) % 5], Skin.Glass)
    }
    for (let i = 0; i < 8; i++) {
      const a = (i * tau) / 8,
        b = ((i + 1) * tau) / 8
      m.face(
        [
          [0, 0, 0.005],
          [Math.cos(a) * r * 0.15, Math.sin(a) * r * 0.15, 0.005],
          [Math.cos(b) * r * 0.15, Math.sin(b) * r * 0.15, 0.005],
        ],
        i % 2 ? banner(side) : glass[2],
        Skin.Glass
      )
    }
    for (let i = 0; i < n; i++) {
      const a = (i * tau) / n
      m.beam(
        [Math.cos(a) * r * 0.28, Math.sin(a) * r * 0.28, 0.02],
        [Math.cos(a) * r * 0.92, Math.sin(a) * r * 0.92, 0.02],
        0.03,
        dressed,
        0.035,
        Skin.Plaster
      )
      if (rich)
        m.blob(
          Math.cos(a + tau / (2 * n)) * r * 0.86,
          Math.sin(a + tau / (2 * n)) * r * 0.86,
          0.02,
          0.03,
          0.03,
          0.015,
          dressed
        )
    }
    ring(r * 0.27, r * 0.31, n, 0.022, dressed)
    ring(r * 0.9, r * 1.04, n * 2, 0.028, dressed)
    ring(r * 1.04, r * 1.14, n * 2, 0.012, shade)
    // The mouldings return into the wall.
    for (let i = 0; i < n * 2; i++) {
      const a = (i * tau) / (n * 2),
        b = ((i + 1) * tau) / (n * 2)
      m.quad(
        [Math.cos(a) * r * 1.04, Math.sin(a) * r * 1.04, 0.028],
        [Math.cos(b) * r * 1.04, Math.sin(b) * r * 1.04, 0.028],
        [Math.cos(b) * r * 1.04, Math.sin(b) * r * 1.04, -0.04],
        [Math.cos(a) * r * 1.04, Math.sin(a) * r * 1.04, -0.04],
        tint(shade, 0.85)
      )
    }
  })
}

/** A slender pinnacle: shaft, little gables, a spirelet with crockets. */
function pinnacle(m: Kit, x: number, y: number, z: number, s: number, rich: boolean) {
  m.at(x, y, z, 0, () => {
    m.box(0, 0.18 * s, 0, 0.16 * s, 0.36 * s, 0.16 * s, dressed, Skin.Stone)
    m.box(0, 0.37 * s, 0, 0.2 * s, 0.04 * s, 0.2 * s, shade, Skin.Plaster)
    m.at(0, 0, 0, tau / 8, () => m.cylinder(0, 0.39 * s, 0, 0.12 * s, 0.004, 0.5 * s, dressed, 4, Skin.Stone, 0.95))
    if (rich)
      for (let i = 0; i < 4; i++) {
        const a = (i * tau) / 4
        for (const t of [0.3, 0.62]) {
          const k = 0.085 * s * (1 - t)
          m.blob(Math.sin(a) * k, (0.39 + t * 0.5) * s, Math.cos(a) * k, 0.022 * s, 0.02 * s, 0.022 * s, dressed)
        }
      }
    m.blob(0, 0.91 * s, 0, 0.035 * s, 0.045 * s, 0.035 * s, dressed)
  })
}

/** A stepped buttress against a wall facing +Z at the origin. */
function buttress(m: Kit, h: number, w: number, d: number, rich: boolean, cap = true) {
  m.box(0, h * 0.3, d / 2, w + 0.04, h * 0.6 + 0.6, d, wall, Skin.Stone, 0.8)
  m.box(0, h * 0.6, d * 0.36 - 0.01, w, h * 0.0 + 0.02, d * 0.72 + 0.02, shade, Skin.Plaster)
  m.box(0, h * 0.8, d * 0.36, w - 0.02, h * 0.4, d * 0.72, wall, Skin.Stone, 0.95)
  // Weathered set-offs.
  for (const [y, dd] of [
    [h * 0.6, d],
    [h, d * 0.72],
  ] as const)
    m.quad(
      [-w / 2, y, dd],
      [w / 2, y, dd],
      [w / 2, y + 0.12, dd - 0.16],
      [-w / 2, y + 0.12, dd - 0.16],
      dressed,
      Skin.Plaster
    )
  if (cap) pinnacle(m, 0, h, d * 0.3, 1, rich)
}

/** Steep slate saddle over an axis along Z, lead on the ridge. */
function saddle(m: HouseKit, z0: number, z1: number, half: number, eave: number, ridge: number, rich: boolean) {
  const over = 0.12
  const k = (ridge - eave) / half
  for (const s of [-1, 1]) {
    const a: Vec = [s * (half + over), eave - over * k, z0],
      b: Vec = [s * (half + over), eave - over * k, z1],
      c: Vec = [0, ridge, z1],
      d: Vec = [0, ridge, z0]
    const [p, q, r, t] = s > 0 ? [b, a, d, c] : [a, b, c, d]
    for (let i = 0; i < 6; i++) {
      const u = (v: Vec, w: Vec, f: number): Vec => [
        v[0] + (w[0] - v[0]) * f,
        v[1] + (w[1] - v[1]) * f,
        v[2] + (w[2] - v[2]) * f,
      ]
      m.quad(
        u(p, q, i / 6),
        u(p, q, (i + 1) / 6),
        u(t, r, (i + 1) / 6),
        u(t, r, i / 6),
        tint(slate, 0.96 + 0.06 * (i % 2)),
        Skin.Slate,
        [0.78, 0.78, 1.05, 1.05]
      )
    }
    roofPlane(m, p, q, r, t, slate, Skin.Slate, s + 7)
    m.beam(
      [s * (half + over), eave - over * k - 0.03, z0],
      [s * (half + over), eave - over * k - 0.03, z1],
      0.06,
      Dark,
      0.07
    )
  }
  m.beam([0, ridge + 0.02, z0 - 0.02], [0, ridge + 0.02, z1 + 0.02], 0.09, lead, 0.07, Skin.Plain)
  if (rich) {
    // A cresting of little lead lilies along the ridge.
    const n = Math.round((z1 - z0) / 0.32)
    for (let i = 0; i <= n; i++) {
      const z = z0 + ((z1 - z0) * i) / n
      m.box(0, ridge + 0.1, z, 0.025, 0.12, 0.025, lead)
      m.blob(0, ridge + 0.17, z, 0.03, 0.035, 0.03, tint(lead, 1.1))
    }
  }
}

/** The west towers: buttressed shaft, open belfry, a spire of stone. */
function westTower(m: HouseKit, s: number, rich: boolean, side: number, bells: boolean) {
  const { half, shaft, belfry, spire } = tower
  const cz = (tower.z0 + tower.z1) / 2
  m.at(s * tower.x, 0, cz, 0, () => {
    m.box(0, (floor - 0.55) / 2, 0, half * 2 + 0.16, floor + 0.55, half * 2 + 0.16, footing, Skin.Stone, 0.6)
    m.box(0, (floor + shaft) / 2, 0, half * 2, shaft - floor, half * 2, wall, Skin.Stone, 0.85)
    for (const y of [aisle.eave, 3.6, shaft])
      m.box(0, y, 0, half * 2 + 0.07, 0.07, half * 2 + 0.07, dressed, Skin.Plaster)
    // Angle buttresses climb the corners and end in pinnacles at the belfry.
    for (const sx of [-1, 1])
      for (const sz of [-1, 1])
        for (const turn of [0, 1]) {
          const x = sx * (half - 0.16),
            z = sz * half
          if (sz < 0 && turn === 0) continue
          m.at(
            turn ? sx * half : x,
            0,
            turn ? sz * (half - 0.16) : z,
            turn ? (sx > 0 ? Math.PI / 2 : -Math.PI / 2) : sz > 0 ? 0 : Math.PI,
            () => buttress(m, shaft - 0.2, 0.2, 0.3, rich, turn === 1 && sz > 0)
          )
        }
    // Lights in the shaft, larger towards the bells.
    for (let j = 0; j < 4; j++)
      m.at(0, 0, 0, (j * tau) / 4, () => {
        if (j === 2) return
        lancet(m, 0, 2.55, half + 0.005, 0.2, 0.55, 30 + j + s, false)
        lancet(m, 0, 3.85, half + 0.005, 0.24, 0.8, 40 + j + s, rich)
      })
    // Belfry: tall paired openings with louvres, a gable over each face.
    for (let j = 0; j < 4; j++)
      m.at(0, 0, 0, (j * tau) / 4, () => {
        for (const x of [-0.24, 0.24]) {
          m.box(x, (shaft + belfry) / 2, half - 0.1, 0.26, belfry - shaft, 0.02, 0x161210)
          for (let i = 0; i < 6; i++)
            m.at(x, shaft + 0.24 + i * 0.12, half - 0.05, 0, () =>
              m.quad(
                [-0.12, 0.05, -0.04],
                [0.12, 0.05, -0.04],
                [0.12, -0.02, 0.03],
                [-0.12, -0.02, 0.03],
                tint(Wood, 0.75 + 0.06 * (i % 2)),
                Skin.Board
              )
            )
        }
        m.box(-half + 0.08, (shaft + belfry) / 2, half - 0.04, 0.16, belfry - shaft, 0.1, wall, Skin.Stone)
        m.box(half - 0.08, (shaft + belfry) / 2, half - 0.04, 0.16, belfry - shaft, 0.1, wall, Skin.Stone)
        m.box(0, (shaft + belfry) / 2, half - 0.04, 0.2, belfry - shaft, 0.1, wall, Skin.Stone)
        m.box(0, belfry - 0.2, half - 0.04, half * 2, 0.4, 0.1, wall, Skin.Stone)
        for (const x of [-0.24, 0.24])
          for (const q of [-1, 1])
            m.beam(
              [x + q * 0.14, belfry - 0.42, half + 0.03],
              [x, belfry - 0.22, half + 0.03],
              0.05,
              dressed,
              0.05,
              Skin.Plaster
            )
        // Wimperg: a pierced gable with crockets over the pair.
        m.face(
          [
            [-half + 0.05, belfry, half + 0.03],
            [half - 0.05, belfry, half + 0.03],
            [0, belfry + 0.62, half + 0.03],
          ],
          wall,
          Skin.Stone
        )
        for (const q of [-1, 1]) {
          m.beam(
            [q * (half - 0.02), belfry - 0.02, half + 0.05],
            [0, belfry + 0.66, half + 0.05],
            0.06,
            dressed,
            0.06,
            Skin.Plaster
          )
          if (rich)
            for (let i = 1; i < 4; i++)
              m.blob(
                q * (half - 0.02) * (1 - i / 4),
                belfry + 0.66 * (i / 4) + 0.04,
                half + 0.06,
                0.03,
                0.03,
                0.03,
                dressed
              )
        }
        m.blob(0, belfry + 0.72, half + 0.05, 0.04, 0.06, 0.04, dressed)
        const ring: Vec = [0, belfry + 0.28, half + 0.035]
        for (let i = 0; i < 10; i++) {
          const a = (i * tau) / 10,
            b = ((i + 1) * tau) / 10
          m.beam(
            [ring[0] + Math.cos(a) * 0.11, ring[1] + Math.sin(a) * 0.11, ring[2]],
            [ring[0] + Math.cos(b) * 0.11, ring[1] + Math.sin(b) * 0.11, ring[2]],
            0.025,
            dressed,
            0.02,
            Skin.Plaster
          )
        }
        m.box(0, belfry + 0.28, half + 0.03, 0.18, 0.18, 0.005, Ink)
      })
    m.box(0, belfry + 0.04, 0, half * 2 + 0.12, 0.08, half * 2 + 0.12, dressed, Skin.Plaster)
    // A pierced parapet and the octagonal spire.
    for (let j = 0; j < 4; j++)
      m.at(0, 0, 0, (j * tau) / 4, () => {
        for (let i = 0; i < 5; i++)
          m.box(-half + 0.13 + i * 0.26, belfry + 0.18, half + 0.02, 0.06, 0.2, 0.06, dressed, Skin.Plaster)
        m.box(0, belfry + 0.3, half + 0.02, half * 2 + 0.1, 0.05, 0.08, dressed, Skin.Plaster)
      })
    for (const sx of [-1, 1])
      for (const sz of [-1, 1]) pinnacle(m, sx * (half - 0.05), belfry + 0.08, sz * (half - 0.05), 1.25, rich)
    const base = belfry + 0.08,
      r0 = half * 0.86
    m.at(0, 0, 0, tau / 16, () => {
      m.cylinder(0, base, 0, r0, r0 * 0.96, 0.5, wall, 8, Skin.Stone, 0.9)
      for (let i = 0; i < 8; i++) {
        const a = (i * tau) / 8 + tau / 16
        m.box(Math.sin(a) * r0 * 0.97, base + 0.22, Math.cos(a) * r0 * 0.97, 0.06, 0.4, 0.06, dressed, Skin.Plaster)
      }
      m.cylinder(0, base + 0.5, 0, r0 * 1.02, 0.02, spire - base - 0.5, tint(wall, 1.02), 8, Skin.Stone, 0.9)
      // Crockets climb the eight arrises, a finial crowns them.
      const n = rich ? 9 : 5
      for (let i = 0; i < 8; i++) {
        const a = (i * tau) / 8
        for (let k = 1; k < n; k++) {
          const t = k / n
          const rr = mix(r0 * 1.02, 0.02, t) + 0.02
          m.blob(
            Math.sin(a) * rr,
            base + 0.5 + (spire - base - 0.5) * t,
            Math.cos(a) * rr,
            0.035,
            0.03,
            0.035,
            dressed
          )
        }
      }
      // Bands of tracery show as darker lines on the spire.
      for (const t of [0.22, 0.48, 0.72]) {
        const rr = mix(r0 * 1.02, 0.02, t) + 0.006
        m.cylinder(0, base + 0.5 + (spire - base - 0.5) * t, 0, rr, rr * 0.97, 0.05, shade, 8, Skin.Plaster, 1, false)
      }
    })
    m.blob(0, spire + 0.05, 0, 0.07, 0.11, 0.07, dressed)
    for (let i = 0; i < 4; i++) {
      const a = (i * tau) / 4
      m.blob(Math.sin(a) * 0.08, spire + 0.12, Math.cos(a) * 0.08, 0.05, 0.03, 0.05, dressed)
    }
    m.box(0, spire + 0.4, 0, 0.035, 0.5, 0.035, Gold)
    m.box(0, spire + 0.5, 0, 0.22, 0.035, 0.035, Gold)
    m.blob(0, spire + 0.22, 0, 0.06, 0.06, 0.06, Gold, 0.85, 0.02, Skin.Plain, true)
    if (bells) {
      m.box(0, shaft + 0.86, 0, half * 1.6, 0.06, 0.08, Oak, Skin.Wood)
      bell(m, -0.2, shaft + 0.84, 0, 0.16)
      bell(m, 0.22, shaft + 0.84, 0, 0.12)
    }
    void side
  })
}

/** The west front between the towers: portal, gallery, rose and gable. */
function front(m: HouseKit, rich: boolean, side: number) {
  const z = tower.z1 - 0.08,
    hw = tower.x - tower.half
  wallRun(m, [-hw, z], [hw, z], floor, nave.eave + 0.1, 0.2)
  m.box(0, (floor - 0.55) / 2, z, hw * 2, floor + 0.55, 0.3, footing, Skin.Stone, 0.6)
  // Gable over the nave with a cross.
  m.face(
    [
      [-hw, nave.eave + 0.1, z + 0.1],
      [hw, nave.eave + 0.1, z + 0.1],
      [0, nave.ridge + 0.15, z + 0.1],
    ],
    wall,
    Skin.Stone
  )
  for (const q of [-1, 1])
    m.beam(
      [q * (hw + 0.05), nave.eave + 0.05, z + 0.12],
      [0, nave.ridge + 0.2, z + 0.12],
      0.1,
      dressed,
      0.1,
      Skin.Plaster
    )
  m.box(0, nave.ridge + 0.4, z + 0.1, 0.05, 0.42, 0.05, dressed)
  m.box(0, nave.ridge + 0.48, z + 0.1, 0.22, 0.05, 0.05, dressed)
  lancet(m, 0, nave.eave - 0.25, z + 0.1, 0.16, 0.5, 9, false)
  rose(m, 0, 3.05, z + 0.11, 0.46, rich, side)
  // A gallery of little arches under the rose.
  for (let i = 0; i < 5; i++) {
    const x = -0.4 + i * 0.2
    m.box(x, 2.32, z + 0.12, 0.13, 0.26, 0.01, Ink)
    m.box(x - 0.1, 2.33, z + 0.13, 0.035, 0.3, 0.035, dressed, Skin.Plaster)
    m.beam([x - 0.08, 2.46, z + 0.13], [x, 2.53, z + 0.13], 0.03, dressed, 0.03, Skin.Plaster)
    m.beam([x + 0.08, 2.46, z + 0.13], [x, 2.53, z + 0.13], 0.03, dressed, 0.03, Skin.Plaster)
  }
  m.box(0.5, 2.33, z + 0.13, 0.035, 0.3, 0.035, dressed, Skin.Plaster)
  m.box(0, 2.18, z + 0.13, hw * 2, 0.05, 0.1, dressed, Skin.Plaster)
  m.box(0, 2.6, z + 0.13, hw * 2, 0.05, 0.1, dressed, Skin.Plaster)
  // The portal: receding pointed orders, a wimperg, the oak doors.
  const pz = z + 0.1
  const orders = rich ? 4 : 2
  for (let i = orders - 1; i >= 0; i--) {
    const w = 0.4 + i * 0.07,
      d = pz + 0.06 * (orders - i)
    const spring = floor + 1.05
    for (const s of [-1, 1])
      m.box(s * w, (floor + spring) / 2, d, 0.07, spring - floor, 0.07, i % 2 ? shade : dressed, Skin.Plaster)
    const steps = 6
    for (const s of [-1, 1])
      for (let k = 0; k < steps; k++) {
        const a = (k / steps) * (Math.PI / 3),
          b = ((k + 1) / steps) * (Math.PI / 3)
        const p = (t: number): Vec => [s * (w - (1 - Math.cos(t)) * 2 * w), spring + Math.sin(t) * 2 * w * 0.82, d]
        m.beam(p(a), p(b), 0.07, i % 2 ? shade : dressed, 0.07, Skin.Plaster)
      }
    m.box(0, floor + 0.2, d - 0.05, w * 2 + 0.1, 0.4, 0.06, wall, Skin.Stone)
  }
  m.box(0, floor + 0.55, pz + 0.03, 0.72, 1.1, 0.04, 0x5a3b24, Skin.Board)
  m.box(0, floor + 0.55, pz + 0.055, 0.03, 1.08, 0.02, Dark)
  for (const y of [0.3, 0.75, 1.15]) m.box(0, floor + y, pz + 0.06, 0.66, 0.035, 0.015, 0x3a3634)
  m.face(
    [
      [-0.38, floor + 1.12, pz + 0.04],
      [0.38, floor + 1.12, pz + 0.04],
      [0, floor + 1.62, pz + 0.04],
    ],
    tint(wall, 0.92),
    Skin.Stone
  )
  m.blob(0, floor + 1.3, pz + 0.06, 0.07, 0.11, 0.03, dressed)
  for (const q of [-1, 1])
    m.beam([q * 0.7, floor + 1.15, pz + 0.3], [0, floor + 2.15, pz + 0.3], 0.08, dressed, 0.08, Skin.Plaster)
  m.face(
    [
      [-0.66, floor + 1.15, pz + 0.27],
      [0.66, floor + 1.15, pz + 0.27],
      [0, floor + 2.1, pz + 0.27],
    ],
    wall,
    Skin.Stone
  )
  m.blob(0, floor + 2.25, pz + 0.3, 0.05, 0.08, 0.05, dressed)
  for (const q of [-1, 1]) pinnacle(m, q * 0.72, floor + 0.9, pz + 0.3, 0.9, rich)
  lantern(m, 0.55, floor + 0.95, pz + 0.15)
  // Steps up to the doors.
  for (let i = 0; i < 3; i++)
    m.box(
      0,
      floor - 0.06 - i * 0.09,
      pz + 0.42 + i * 0.16,
      1.5 + i * 0.2,
      0.1,
      0.18,
      tint(footing, 1.1 - i * 0.05),
      Skin.Stone
    )
}

/** The nave with its aisles, clerestory, flying buttresses and roofs. */
function body(m: HouseKit, rich: boolean) {
  const { z0, z1, half, eave, ridge } = nave
  for (const s of [-1, 1]) {
    // Aisle wall with its windows, the clerestory above the arcade.
    wallRun(m, [s * aisle.half, z0], [s * aisle.half, z1], floor, aisle.eave, 0.16)
    wallRun(m, [s * half, z0], [s * half, z1], aisle.eave - 0.2, eave, 0.14)
    m.box(
      s * (aisle.half + 0.02),
      (floor - 0.55) / 2,
      (z0 + z1) / 2,
      0.32,
      floor + 0.55,
      z1 - z0,
      footing,
      Skin.Stone,
      0.6
    )
    course(m, [s * aisle.half, z0], [s * aisle.half, z1], 0.62, 0.24)
    course(m, [s * half, z0], [s * half, z1], eave - 0.05, 0.22)
    for (const z of bays) {
      // Arcade piers inside: seen while the roofs are not yet on.
      m.cylinder(s * half, floor, z - 0.45, 0.11, 0.11, aisle.eave - floor - 0.1, shade, 8, Skin.Stone, 0.8)
      m.at(s * (aisle.half + 0.08), 0, z, s > 0 ? Math.PI / 2 : -Math.PI / 2, () => {
        lancet(m, 0, 0.78, 0, 0.32, 1.0, Math.round(z * 10) + s, rich)
      })
      m.at(s * (half + 0.075), 0, z - 0.2, s > 0 ? Math.PI / 2 : -Math.PI / 2, () =>
        lancet(m, 0, 2.92, 0, 0.2, 0.75, 7 + Math.round(z * 3) + s, rich)
      )
      m.at(s * (half + 0.075), 0, z + 0.2, s > 0 ? Math.PI / 2 : -Math.PI / 2, () =>
        lancet(m, 0, 2.92, 0, 0.2, 0.75, 9 + Math.round(z * 3) + s, rich)
      )
      // Buttress pier against the aisle, flyer over it to the clerestory.
      const bz = z - 0.45
      if (bz < z0 + 0.05) continue
      m.at(s * aisle.half, 0, bz, s > 0 ? Math.PI / 2 : -Math.PI / 2, () => buttress(m, 2.55, 0.22, 0.42, rich))
      const foot: Vec = [s * (aisle.half + 0.18), 2.62, bz],
        head: Vec = [s * (half + 0.08), 3.55, bz]
      m.beam(foot, head, 0.15, wall, 0.14, Skin.Stone)
      m.beam([foot[0], foot[1] + 0.09, bz], [head[0], head[1] + 0.09, bz], 0.17, dressed, 0.05, Skin.Plaster)
      // The arch under the flyer.
      const n = 5
      for (let i = 0; i < n; i++) {
        const t0 = i / n,
          t1 = (i + 1) / n
        const p = (t: number): Vec => [
          mix(foot[0], head[0], t),
          mix(foot[1], head[1], t) - 0.32 * Math.sin(Math.PI * t) - 0.1,
          bz,
        ]
        m.beam(p(t0), p(t1), 0.13, shade, 0.1, Skin.Stone)
      }
    }
    // Lean-to over the aisle.
    const a: Vec = [s * (aisle.half + 0.12), aisle.eave - 0.06, z0],
      b: Vec = [s * (aisle.half + 0.12), aisle.eave - 0.06, z1],
      c: Vec = [s * (half + 0.07), aisle.top, z1],
      d: Vec = [s * (half + 0.07), aisle.top, z0]
    const [p, q, r, t] = s > 0 ? [b, a, d, c] : [a, b, c, d]
    for (let i = 0; i < 4; i++) {
      const u = (v: Vec, w: Vec, f: number): Vec => [
        v[0] + (w[0] - v[0]) * f,
        v[1] + (w[1] - v[1]) * f,
        v[2] + (w[2] - v[2]) * f,
      ]
      m.quad(
        u(p, q, i / 4),
        u(p, q, (i + 1) / 4),
        u(t, r, (i + 1) / 4),
        u(t, r, i / 4),
        slate,
        Skin.Slate,
        [0.8, 0.8, 1.04, 1.04]
      )
    }
    roofPlane(m, p, q, r, t, slate, Skin.Slate, s + 3)
    m.beam([a[0], a[1] - 0.03, z0], [a[0], a[1] - 0.03, z1], 0.06, Dark, 0.07)
    m.beam([d[0], d[1] + 0.02, z0], [d[0], d[1] + 0.02, z1], 0.05, lead, 0.05, Skin.Plain)
  }
  // A stone floor for the days when the vault is still open to the sky.
  m.box(0, floor - 0.02, (z0 + z1) / 2, aisle.half * 2, 0.04, z1 - z0, 0xb9ab90, Skin.Stone, 1)
  saddle(m, z0, z1 - 0.02, half, eave, ridge, rich)
}

/** Choir and five-sided apse, tall windows between buttresses. */
function choirPart(m: HouseKit, rich: boolean) {
  const { z0, eave, ridge } = choir,
    half = nave.half
  const z1 = nave.z0
  for (const s of [-1, 1]) {
    wallRun(m, [s * half, z0], [s * half, z1], floor, eave, 0.16)
    m.box(s * (half + 0.02), (floor - 0.55) / 2, (z0 + z1) / 2, 0.3, floor + 0.55, z1 - z0, footing, Skin.Stone, 0.6)
    course(m, [s * half, z0], [s * half, z1], 1.05, 0.24)
    course(m, [s * half, z0], [s * half, z1], eave - 0.05, 0.22)
    for (const z of [-1.45, -2.35]) {
      m.at(s * (half + 0.08), 0, z, s > 0 ? Math.PI / 2 : -Math.PI / 2, () =>
        lancet(m, 0, 1.2, 0, 0.3, 1.95, Math.round(z * 7) + s, rich)
      )
    }
    for (const z of [-1.0, -1.9, -2.85])
      m.at(s * half, 0, z, s > 0 ? Math.PI / 2 : -Math.PI / 2, () => buttress(m, eave - 0.5, 0.2, 0.42, rich))
  }
  // The apse: half an octagon.
  const r = half / Math.cos(Math.PI / 8)
  const corner = (i: number): [number, number] => {
    const a = Math.PI / 2 + (i * Math.PI) / 4
    return [
      Math.cos(a) * r * (i === 0 || i === 4 ? Math.cos(Math.PI / 8) / Math.cos(Math.PI / 8) : 1),
      z0 - Math.sin(a) * r * 0 - Math.abs(Math.sin(a)) * 0,
    ]
  }
  void corner
  const pts: [number, number][] = []
  for (let i = 0; i <= 4; i++) {
    const a = Math.PI + (i * Math.PI) / 4
    pts.push([Math.cos(a) * half * (i === 0 || i === 4 ? 1 : 1.0), z0 + Math.sin(a) * half * 1.05])
  }
  for (let i = 0; i < 4; i++) {
    const a = pts[i],
      b = pts[i + 1]
    wallRun(m, a, b, floor, eave, 0.16)
    const mx = (a[0] + b[0]) / 2,
      mz = (a[1] + b[1]) / 2
    const yaw = Math.atan2(b[0] - a[0], b[1] - a[1]) + Math.PI / 2
    m.at(mx + Math.sin(yaw) * 0.08, 0, mz + Math.cos(yaw) * 0.08, yaw, () =>
      lancet(m, 0, 1.2, 0, 0.26, 1.95, 60 + i, rich)
    )
    if (i > 0) {
      const yawB = Math.atan2(a[0], a[1] - z0)
      m.at(a[0], 0, a[1], yawB, () => buttress(m, eave - 0.5, 0.2, 0.42, rich))
    }
  }
  m.box(0, (floor - 0.55) / 2, z0 - 0.35, half * 2, floor + 0.55, 0.7, footing, Skin.Stone, 0.6)
  // Roof: the saddle runs on and ends in a half cone of slates.
  saddle(m, z0, z1, half, eave, ridge, rich)
  const over = 0.12
  const apex: Vec = [0, ridge, z0]
  for (let i = 0; i < 4; i++) {
    const a = pts[i],
      b = pts[i + 1]
    const out = (p: [number, number]): Vec => {
      const dx = p[0],
        dz = p[1] - z0
      const l = Math.hypot(dx, dz) || 1
      const k = (ridge - eave) / half
      return [dx + (dx / l) * over, eave - over * k, p[1] + (dz / l) * over]
    }
    m.tri(out(b), out(a), apex, slate, Skin.Slate, [0.8, 0.8, 1.05])
    m.beam(out(a), out(b), 0.06, Dark, 0.07)
    m.beam(out(a), apex, 0.05, lead, 0.05, Skin.Plain)
  }
  m.box(0, floor - 0.02, (z0 + z1) / 2, half * 2, 0.04, z1 - z0, 0xb9ab90, Skin.Stone, 1)
  // A slender ridge turret where choir and nave meet.
  m.at(0, ridge - 0.1, z1 + 0.1, 0, () => {
    m.at(0, 0, 0, tau / 16, () => {
      m.cylinder(0, 0, 0, 0.16, 0.15, 0.55, tint(lead, 0.95), 8, Skin.Plain)
      m.cylinder(0, 0.55, 0, 0.18, 0.005, 1.1, tint(lead, 1.05), 8, Skin.Slate)
    })
    for (let i = 0; i < 8; i++) {
      const a = (i * tau) / 8
      m.box(Math.sin(a) * 0.15, 0.3, Math.cos(a) * 0.15, 0.04, 0.32, 0.04, Ink)
    }
    m.box(0, 1.85, 0, 0.025, 0.3, 0.025, Gold)
    m.box(0, 1.9, 0, 0.13, 0.025, 0.025, Gold)
  })
}

/** Crane on a treadwheel: the mast, the jib with its block and the great
 * wheel that men walk to lift the stone. The wheel turns while they work. */
export function hoist(m: HouseKit, x: number, z: number, h: number, idle: boolean, s = 1, y0 = 0, yaw = 0) {
  m.at(x, y0, z, yaw, () => {
    const pole = (a: Vec, b: Vec, r: number, c = 0x7a5a3a) =>
      limb(
        m,
        [
          { p: a, r },
          { p: b, r: r * 0.85 },
        ],
        6,
        c,
        Skin.Wood
      )
    for (const q of [-1, 1]) {
      m.beam([-0.6 * s, 0.04, q * 0.1 * s], [0.6 * s, 0.04, q * 0.1 * s], 0.09 * s, tint(Oak, 0.8))
      m.beam([q * 0.1 * s, 0.1 * s, -0.6 * s], [q * 0.1 * s, 0.1 * s, 0.6 * s], 0.09 * s, tint(Oak, 0.8))
    }
    pole([0, 0, 0], [0, h, 0], 0.07 * s)
    for (let i = 0; i < 4; i++) {
      const a = (i * tau) / 4 + tau / 8
      pole([Math.sin(a) * 0.55 * s, 0.05, Math.cos(a) * 0.55 * s], [0, h * 0.45, 0], 0.04 * s)
    }
    // The jib leans out towards the wall, with a pulley at its head.
    const tip: Vec = [-1.25 * s, h + 0.35 * s, 0]
    pole([0.45 * s, h - 0.12 * s, 0], tip, 0.05 * s)
    pole([0, h * 0.72, 0], [-0.7 * s, h + 0.22 * s, 0], 0.035 * s)
    m.box(0, h, 0, 0.16 * s, 0.1 * s, 0.16 * s, Dark)
    m.cylinder(tip[0], tip[1] - 0.08 * s, 0, 0.07 * s, 0.07 * s, 0.05 * s, Oak, 8)
    const hang = idle ? h * 0.2 : h * 0.55
    rope(m, [tip[0], tip[1] - 0.08 * s, 0], [tip[0], hang + 0.18 * s, 0], 0.01 * s)
    rope(m, [tip[0], tip[1], 0], [0, h * 0.42, 0.22 * s], 0.01 * s)
    hewn(m, tip[0], hang - 0.02, 0, 0.32 * s, 0.2 * s, 0.24 * s, 0.2, 0xd8ccb2, 3)
    m.box(tip[0], hang + 0.2 * s, 0, 0.05 * s, 0.05 * s, 0.03 * s, 0x3e3c3e)
    // Trestles for the wheel beside the mast.
    const wz = 0.55 * s,
      wy = 0.72 * s
    for (const q of [-1, 1]) {
      m.beam([0.6 * s, 0, wz + q * 0.28 * s], [0.25 * s, wy + 0.05, wz + q * 0.28 * s], 0.05 * s, Wood)
      m.beam([-0.1 * s, 0, wz + q * 0.28 * s], [0.25 * s, wy + 0.05, wz + q * 0.28 * s], 0.05 * s, Wood)
    }
  })
  const wx = x + Math.cos(yaw) * 0.25 * s + Math.sin(yaw) * 0.55 * s,
    wz = z - Math.sin(yaw) * 0.25 * s + Math.cos(yaw) * 0.55 * s
  m.motor(
    wx,
    y0 + 0.72 * s,
    wz,
    'spin',
    k =>
      k.at(0, 0, 0, Math.PI / 2, () => {
        const r = 0.66 * s,
          n = 16
        k.tube([-0.3 * s, 0, 0], [0.3 * s, 0, 0], 0.04 * s, 0.04 * s, tint(Oak, 0.85), Skin.Wood, 8)
        for (const q of [-1, 1]) {
          for (let i = 0; i < n; i++) {
            const a = (i * tau) / n,
              b = ((i + 1) * tau) / n
            k.beam(
              [q * 0.2 * s, Math.cos(a) * r, Math.sin(a) * r],
              [q * 0.2 * s, Math.cos(b) * r, Math.sin(b) * r],
              0.05 * s,
              Oak,
              0.06 * s
            )
          }
          for (let i = 0; i < 6; i++) {
            const a = (i * tau) / 6
            k.beam([q * 0.2 * s, 0, 0], [q * 0.2 * s, Math.cos(a) * r, Math.sin(a) * r], 0.035 * s, Wood)
          }
        }
        for (let i = 0; i < n; i++) {
          const a = ((i + 0.5) * tau) / n
          k.box(
            0,
            Math.cos(a) * r * 0.97,
            Math.sin(a) * r * 0.97,
            0.42 * s,
            0.025 * s,
            0.1 * s,
            tint(0xa98258, 0.9 + 0.1 * (i % 2)),
            Skin.Board
          )
        }
      }),
    { axis: 2, rate: 0.6 }
  )
}

/** Pegs and lines on the plan before the first stone is laid. */
function stakes(m: HouseKit) {
  const plan: [number, number][] = [
    [-aisle.half, nave.z0],
    [-aisle.half, tower.z1],
    [aisle.half + 0.2, tower.z1],
    [aisle.half, nave.z0],
    [nave.half, nave.z0],
    [nave.half, choir.z0],
    [0, choir.z0 - nave.half],
    [-nave.half, choir.z0],
    [-nave.half, nave.z0],
  ]
  for (let i = 0; i < plan.length; i++) {
    const a = plan[i],
      b = plan[(i + 1) % plan.length]
    m.beam([a[0], -0.1, a[1]], [a[0], 0.32, a[1]], 0.045, Wood)
    m.tube([a[0], 0.28, a[1]], [b[0], 0.28, b[1]], 0.005, 0.005, 0xe8dcc0, Skin.Plain, 3)
  }
}

export function minster(side: number, ornate: boolean, stage?: Stage) {
  const m = new HouseKit()
  const done = stage?.done ?? 5,
    step = stage?.step ?? 0,
    idle = stage?.idle ?? false
  front(m, ornate, side)
  for (const s of [-1, 1]) westTower(m, s, ornate, side, done >= 5 || (done === 4 && step >= 4))
  body(m, ornate)
  choirPart(m, ornate)
  if (!stage) return m
  // What the master builder has finished stands, the rest is cut back to
  // the height his masons have reached.
  const f = Math.min(STEPS, step) / STEPS,
    base = 0.3
  const found = done === 0 ? mix(0.02, base, f) : base
  const choirTop = done >= 2 ? 99 : done === 1 ? mix(base, choir.ridge + 0.3, f) : found
  const naveTop = done >= 3 ? 99 : done === 2 ? mix(base, nave.ridge + 0.6, f) : found
  const towerTop =
    done >= 4 ? mix(tower.belfry + 0.1, tower.spire + 1, f) : done === 3 ? mix(base, tower.belfry + 0.1, f) : found
  const level = (x: number, z: number) =>
    z > tower.z0 + 0.05 && Math.abs(x) > tower.x - tower.half - 0.02 ? towerTop : z >= nave.z0 ? naveTop : choirTop
  m.clip(level)
  const work = m.work.splice(0)
  for (const w of work)
    m.work.push((k, royal) => {
      const from = k.mark()
      w(k, royal)
      k.clip(level, from)
    })
  m.lights.length = 0
  if (done === 0 && step === 0) stakes(m)
  // A wall of boards closes the finished choir while the nave goes up.
  if (done === 2)
    rough(() => {
      for (let i = 0; i < 9; i++) {
        const x = -nave.half + (i + 0.5) * ((nave.half * 2) / 9)
        m.box(
          x,
          (base + choir.eave) / 2,
          nave.z0 - 0.02,
          (nave.half * 2) / 9 - 0.01,
          choir.eave - base,
          0.04,
          tint(0x8a6a48, 0.85 + 0.1 * (i % 3)),
          Skin.Board,
          0.8
        )
      }
    })
  // Scaffolds where the masons are, the crane beside them.
  const top = (h: number) => Math.min(h, 99) + 0.05
  if (done === 1 && choirTop > 0.8) {
    m.at(0, 0, 0, Math.PI / 2, () =>
      scaffold(m, nave.z0 - 0.2, choir.z0 + 0.3, nave.half + 0.42, top(Math.min(choirTop, choir.eave)), 0.12, 3)
    )
    hoist(m, 2.2, -2.0, Math.min(6, choirTop + 1.4), idle, 1)
  }
  if (done === 2 && naveTop > 0.8) {
    m.at(0, 0, 0, Math.PI / 2, () =>
      scaffold(m, nave.z0 + 0.1, nave.z1 - 0.1, aisle.half + 0.45, top(Math.min(naveTop, aisle.eave + 0.6)), 0.12, 5)
    )
    if (naveTop > aisle.eave + 0.4)
      m.at(0, 0, 0, -Math.PI / 2, () =>
        scaffold(m, -nave.z1 + 0.2, -nave.z0 - 0.2, nave.half + 0.15, top(Math.min(naveTop, nave.eave)), 0.12, 6)
      )
    hoist(m, 2.75, 0.85, Math.min(6.4, naveTop + 1.4), idle, 1.1)
  }
  if (done === 3 && towerTop > 0.8)
    for (const s of [-1, 1]) {
      m.at(s * tower.x, 0, tower.z1, 0, () => scaffold(m, -tower.half, tower.half, 0, top(towerTop), 0.12, 7 + s))
      m.at(s * (tower.x + tower.half), 0, (tower.z0 + tower.z1) / 2, s > 0 ? Math.PI / 2 : -Math.PI / 2, () =>
        scaffold(m, -tower.half + 0.1, tower.half - 0.1, 0, top(towerTop), 0.12, 9 + s)
      )
    }
  if (done === 3) hoist(m, 2.9, 2.6, Math.min(7, towerTop + 1.2), idle, 1.15)
  if (done === 4)
    for (const s of [-1, 1]) {
      // Light scaffolds ride up the spires, a small crane stands on the north tower.
      const y = tower.belfry + 0.1
      const h = Math.min(towerTop, tower.spire) - y
      if (h > 0.3)
        for (let i = 0; i < 4; i++) {
          const a = (i * tau) / 4 + tau / 8
          limb(
            m,
            [
              { p: [s * tower.x + Math.sin(a) * 0.62, y, (tower.z0 + tower.z1) / 2 + Math.cos(a) * 0.62], r: 0.025 },
              {
                p: [s * tower.x + Math.sin(a) * 0.3, y + h + 0.3, (tower.z0 + tower.z1) / 2 + Math.cos(a) * 0.3],
                r: 0.02,
              },
            ],
            5,
            0x8a6a48,
            Skin.Wood
          )
        }
      if (s < 0) hoist(m, s * tower.x, (tower.z0 + tower.z1) / 2, Math.min(2.2, h + 1), idle, 0.6, y, Math.PI / 2)
    }
  // Stone, timber and lime in the yard, covered when nothing moves.
  yard(m, -2.55, 1.2, idle, 4)
  yard(m, -2.3, -1.8, idle, 9)
  m.at(2.55, 0, -0.4, Math.PI / 2, () => {
    for (let j = 0; j < 2; j++)
      for (let i = 0; i < 4 - j; i++)
        log(
          m,
          [-0.7, 0.1 + j * 0.18, (i - 1.5 + j * 0.5) * 0.2],
          [0.7, 0.1 + j * 0.18, (i - 1.5 + j * 0.5) * 0.2],
          0.09,
          i + j * 7,
          8
        )
  })
  if (!idle) {
    ladder(m, [2.05, 0, 2.2], [1.95, 1.6, 1.95], 0.28)
    bucket(m, 2.3, 0, 1.7, 1)
  }
  return m
}
export { Kit }
