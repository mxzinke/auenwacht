// Paints the two sheets of src/art/surfaces.webp and relief.webp. Runs only
// in scripts/atlas.mjs, never in the game.
import { Random, noise, smooth, tau } from '../../src/world/random'
import { clamp } from '../../src/state'
import { Skin } from '../../src/world/skin'
import scans from './scans.webp'
import reliefSheet from './scans-relief.webp'

const cells = 4
// Scanned CC0 surfaces, prepared as painted cells by scripts/surfaces.sh:
// old oak, planks, lime plaster, rubble, rock, thatch and wool. In this
// order they stand for Skin.Wood, Board, Plaster, Stone, Rock, Straw and
// Fabric. Numbers, so the atlas module may import this one.
/** Atlas cell of each sheet slot; -1 leaves the painted cell (the dressed
 * ashlar of the plinths reads better than any scan). */
const scanned = [1, 8, 2, -1, 12, 6, 7]
/** How deep the relief of a painted cell is taken from its brightness. */
const depth = [0, 1.05, 0.9, 1.35, 1.0, 0.85, 0.62, 0.19, 1.1, 0, 0, 0, 1.25, 0, 0, 0]

function paintAtlas() {
  const cell = 512
  const canvas = document.createElement('canvas')
  canvas.width = canvas.height = cell * cells
  const g = canvas.getContext('2d', { willReadFrequently: true })!
  const rng = new Random(412)
  const gray = (v: number) => 'rgb(' + v + ' ' + v + ' ' + v + ')'
  const tile = (i: Skin, brush: () => void) => {
    g.save()
    g.translate((i % cells) * cell, Math.floor(i / cells) * cell)
    g.beginPath()
    g.rect(0, 0, cell, cell)
    g.clip()
    g.fillStyle = 'white'
    g.fillRect(0, 0, cell, cell)
    brush()
    if (i !== Skin.Plain && ![Skin.Fir, Skin.Spray, Skin.Beech, Skin.Birch].includes(i)) {
      for (let j = 0; j < 5200; j++) {
        g.fillStyle = rng.chance(0.5) ? 'rgba(47,32,14,.06)' : 'rgba(255,255,255,.09)'
        g.fillRect(rng.n(0, cell), rng.n(0, cell), rng.n(1, 5), rng.n(1, 3))
      }
    }
    g.restore()
  }
  tile(Skin.Plain, () => {})
  /** Each texel from a small formula: long fibres that part around the
   * knots, dark late wood, a few seasoning cracks. */
  const pixels = (at: (u: number, v: number) => [number, number]) => {
    const t = g.getTransform()
    const image = g.createImageData(cell, cell),
      d = image.data
    for (let y = 0, i = 0; y < cell; y++)
      for (let x = 0; x < cell; x++, i += 4) {
        const [value, warm] = at(x / cell, y / cell)
        d[i] = clamp(value * (1 + warm * 0.1)) * 255
        d[i + 1] = clamp(value) * 255
        d[i + 2] = clamp(value * (1 - warm * 0.17)) * 255
        d[i + 3] = 255
      }
    g.putImageData(image, t.e, t.f)
  }
  const plank = (seed: number, knots: number) => {
    const k = new Random(seed)
    const eyes = Array.from({ length: knots }, () => [k.n(0.08, 0.92), k.n(0.1, 0.9), k.n(0.6, 1.25)])
    const cracks = Array.from({ length: 5 }, () => [k.n(0, 1), k.n(0.05, 0.95), k.n(0.09, 0.32)])
    return (u: number, v: number): [number, number] => {
      let y = v + 0.016 * Math.sin(u * 5 + seed) + 0.03 * (noise(u * 3 + seed, v * 4) - 0.5)
      let heart = 0
      for (const [a, b, size] of eyes) {
        const dx = (u - a) / (0.075 * size),
          dy = (v - b) / (0.034 * size)
        const q = dx * dx + dy * dy
        y += (v - b) * 0.95 * Math.exp(-q * 0.36)
        heart = Math.max(heart, 1 - smooth(clamp(q * 0.7)))
        if (q < 1.4) y += 0.06 * Math.sqrt(q) * (1 - q / 1.4)
      }
      const ring = 0.5 + 0.5 * Math.sin((y * 21 + 1.4 * noise(u * 2.3, y * 7 + seed)) * tau)
      const fibre = noise(u * 17 + seed, y * 190),
        fine = noise(u * 46, y * 430 + seed)
      let value = 0.92 - 0.24 * ring ** 2.6 - 0.2 * (fibre - 0.4) - 0.1 * (fine - 0.5)
      value *= 0.9 + 0.17 * noise(u * 2 + seed, v * 3)
      for (const [a, b, l] of cracks) {
        const along = clamp(1 - Math.abs(u - a) / l)
        const off = Math.abs(y - b - 0.008 * Math.sin(u * 31))
        value -= 0.5 * along * clamp(1 - off / (0.0045 * along + 0.0006))
      }
      return [value * (1 - 0.52 * heart), 0.35 + 0.65 * ring + heart]
    }
  }
  tile(Skin.Wood, () => pixels(plank(7, 5)))
  tile(Skin.Board, () => {
    const boards = Array.from({ length: 7 }, (_, i) => plank(31 + i * 17, i % 3 === 0 ? 2 : 1))
    const shade = [0.94, 1.03, 0.88, 1, 0.92, 1.06, 0.9]
    pixels((u, v) => {
      const i = Math.min(6, Math.floor(v * 7)),
        f = v * 7 - i
      const [value, warm] = boards[i](u, 0.2 + f * 0.36)
      const edge = Math.min(f, 1 - f) + 0.012 * noise(u * 30, i)
      const joint = smooth(clamp((edge - 0.018) / 0.05))
      let k = value * shade[i] * (0.2 + 0.8 * joint) + (f < 0.13 ? 0.11 * joint * (1 - f / 0.13) : 0)
      for (const x of [0.045, 0.955]) {
        const q = Math.hypot((u - x) * 7, f - 0.5)
        if (q < 0.085) k = q < 0.06 ? 0.3 : k * 0.62
      }
      return [k, warm]
    })
  })
  tile(Skin.Plaster, () => {
    pixels((u, v) => {
      const cloud = noise(u * 5, v * 5) * 0.6 + noise(u * 13, v * 11) * 0.4
      const trowel = noise(u * 34 + v * 9, v * 58 - u * 6)
      return [0.99 - 0.13 * (cloud - 0.3) - 0.1 * (trowel - 0.35) - 0.05 * noise(u * 190, v * 190), 0.5 * cloud]
    })
    // Hairlines wander off from the corners of the timber.
    for (let i = 0; i < 7; i++) {
      let x = rng.n(0, cell),
        y = rng.chance(0.5) ? rng.n(0, 40) : rng.n(cell - 60, cell),
        a = y < cell / 2 ? rng.n(0.8, 2.3) : rng.n(-2.3, -0.8)
      g.lineCap = 'round'
      for (let j = 0; j < 22; j++) {
        const nx = x + Math.cos(a) * 7,
          ny = y + Math.sin(a) * 7
        g.strokeStyle = 'rgba(82,60,40,' + (0.52 - j * 0.02) + ')'
        g.lineWidth = 1.7 - j * 0.06
        g.beginPath()
        g.moveTo(x, y)
        g.lineTo(nx, ny)
        g.stroke()
        x = nx
        y = ny
        a += rng.n(-0.7, 0.7)
      }
    }
    const fade = g.createLinearGradient(0, 0, 0, cell)
    fade.addColorStop(0, '#614a3260')
    fade.addColorStop(0.21, '#ad957106')
    fade.addColorStop(0.84, '#af987306')
    fade.addColorStop(1, '#563c2550')
    g.fillStyle = fade
    g.fillRect(0, 0, cell, cell)
  })
  tile(Skin.Stone, () => {
    g.fillStyle = '#8d8678'
    g.fillRect(0, 0, cell, cell)
    const h = cell / 9
    for (let j = 0; j < 9; j++) {
      for (let x = rng.n(-90, 0); x < cell;) {
        const w = rng.n(58, 136),
          y = j * h
        const v = rng.n(192, 244),
          warm = rng.n(-7, 12)
        const paint = (k: number) =>
          'rgb(' + (v + k + warm) + ' ' + (v + k + warm * 0.35) + ' ' + (v + k - warm) + ')'
        // Hammered ashlar: uneven outline, a lit upper lip, a dark bed.
        const pts: [number, number][] = []
        const inset = 2.4
        const side = (x0: number, y0: number, x1: number, y1: number) => {
          for (let t = 0; t < 1; t += 0.2)
            pts.push([x0 + (x1 - x0) * t + rng.n(-1.5, 1.5), y0 + (y1 - y0) * t + rng.n(-1.5, 1.5)])
        }
        side(x + inset + 3, y + inset, x + w - inset - 3, y + inset)
        side(x + w - inset, y + inset + 3, x + w - inset, y + h - inset - 3)
        side(x + w - inset - 3, y + h - inset, x + inset + 3, y + h - inset)
        side(x + inset, y + h - inset - 3, x + inset, y + inset + 3)
        const shape = new Path2D()
        pts.forEach(([a, b], n) => (n ? shape.lineTo(a, b) : shape.moveTo(a, b)))
        shape.closePath()
        const grad = g.createLinearGradient(x, y, x + w * 0.12, y + h)
        grad.addColorStop(0, paint(18))
        grad.addColorStop(0.2, paint(2))
        grad.addColorStop(0.8, paint(-9))
        grad.addColorStop(1, paint(-34))
        g.fillStyle = grad
        g.fill(shape)
        g.save()
        g.clip(shape)
        for (let i = 0; i < 26; i++) {
          g.fillStyle = rng.chance(0.55) ? 'rgba(74,62,50,.13)' : 'rgba(255,250,232,.18)'
          g.beginPath()
          g.ellipse(x + rng.n(0, w), y + rng.n(0, h), rng.n(1, 9), rng.n(1, 4), rng.n(-0.6, 0.6), 0, tau)
          g.fill()
        }
        if (rng.chance(0.2)) {
          g.fillStyle = 'rgba(112,124,66,.27)'
          for (let i = 0; i < 9; i++) {
            g.beginPath()
            g.arc(x + rng.n(0, w), y + h - rng.n(0, 14), rng.n(3, 9), 0, tau)
            g.fill()
          }
        }
        g.restore()
        x += w
      }
    }
  })
  /** Fired clay and split slate, texel by texel: every piece has its own
   * firing, flashed darker at one end, pitted with pores, chipped at the
   * lip and spotted with pale crusts of lichen. The relief of the roof is
   * read from the same picture, so the pores and chips catch the light. */
  for (const type of [Skin.Slate, Skin.Tile])
    tile(type, () => {
      const slate = type === Skin.Slate
      const h = cell / (slate ? 15 : 13),
        w = cell / (slate ? 13 : 15)
      const hash = (a: number, b: number) => {
        const x = Math.sin(a * 127.1 + b * 311.7) * 43758.5453
        return x - Math.floor(x)
      }
      pixels((u, v) => {
        const px = u * cell,
          py = v * cell
        const k = Math.ceil((cell - py) / h - 1e-6),
          top = cell - k * h
        const shift = -w * (Math.round(top / h) % 2) * 0.5
        const c = Math.floor((px - shift) / w)
        const x = (px - shift) / w - c,
          y = (py - top) / h
        const id = hash(k, c),
          id2 = hash(c + 7, k - 3)
        let value = id < 0.14 ? 0.62 + 0.12 * id2 : id > 0.9 ? 1.04 + 0.08 * id2 : 0.84 + 0.2 * id2
        let warm = (hash(k + 3, c * 2) - 0.5) * 0.9 + (slate ? 0 : 0.12)
        // The rounded back of a clay tile, the split face of a slate.
        if (slate) {
          value *= 1 - 0.22 * (1 - y) ** 3 - 0.18 * y ** 6
          value *= 0.93 + 0.07 * Math.sin(py * 1.7 + 3 * noise(px * 0.05, py * 0.4 + id * 9))
          warm -= 0.4
        } else {
          const across = 2 * x - 1
          value *= 1 - 0.2 * across * across - 0.16 * (1 - y) ** 4
        }
        // Flashed in the kiln: one end darker and browner.
        const flash = noise(x * 2.2 + id * 13, y * 1.6 + id2 * 7)
        value *= 0.9 + 0.2 * flash
        warm += slate ? 0 : (0.5 - flash) * 0.9
        // Pores and grit.
        const grain = hash(px, py)
        if (grain < (slate ? 0.02 : 0.035)) value *= 0.84 + 0.1 * hash(py, px)
        else value *= 0.96 + 0.08 * grain
        // Chipped lip, and the dark line where the piece above overlaps.
        if (y > 0.9 && hash(Math.floor(px / 3), k) < 0.25) value *= 1.12
        if (y < 0.05 || x < 0.02 || x > 0.98) value *= 0.72
        // Crusts of lichen, pale and cool, a few to a tile.
        const lx = x * w,
          ly = y * h
        for (let j = 0; j < 2; j++) {
          if (hash(id * 31 + j, id2) > 0.22) continue
          const cx = hash(j, id * 17) * w,
            cy = (0.35 + 0.6 * hash(id2 * 13, j)) * h,
            r = 1.5 + 5 * hash(id + j, 3)
          const d = Math.hypot(lx - cx, ly - cy) / r + 0.35 * (noise(px * 0.6, py * 0.6) - 0.5)
          if (d < 1) {
            value = value * 0.6 + 0.36 * (d > 0.7 ? 1.03 : 0.95)
            warm = warm * 0.4 - 0.5
          }
        }
        return [value, warm]
      })
    })
  tile(Skin.Straw, () => {
    for (let i = 0; i < 2600; i++) {
      g.fillStyle = gray(rng.n(130, 300))
      g.fillRect(rng.n(0, cell), rng.n(-80, cell), rng.n(0.7, 3), rng.n(30, 115))
    }
    for (let j = 1; j < 5; j++) {
      g.fillStyle = 'rgba(77,42,19,.3)'
      g.fillRect(0, (j * cell) / 5, cell, 5)
    }
  })
  tile(Skin.Fabric, () => {
    for (let j = 0; j < cell; j += 5) {
      g.fillStyle = '#ddd7c8'
      g.fillRect(0, j, cell, 1)
      g.fillRect(j, 0, 1, cell)
    }
    for (let i = 0; i < 4; i++) {
      g.fillStyle = 'rgba(0,0,0,.08)'
      g.fillRect((i * cell) / 4, 0, 4, cell)
    }
  })
  // Paint leaves as layered strokes with a subtle light edge. A single
  // broad-leaf spray has a strong central branch and a broken outline.
  const leaflet = (x: number, y: number, d: number, a: number, light: number) => {
    const sx = Math.cos(a) * d,
      sy = Math.sin(a) * d
    g.fillStyle = gray(light)
    g.beginPath()
    g.moveTo(x - sx, y - sy)
    g.quadraticCurveTo(x + sy * 0.89, y - sx * 0.93, x + sx, y + sy)
    g.quadraticCurveTo(x - sy * 0.77, y + sx * 0.75, x - sx, y - sy)
    g.fill()
    g.strokeStyle = 'rgba(255,253,218,.26)'
    g.lineWidth = d * 0.094
    g.beginPath()
    g.moveTo(x - sx * 0.8, y - sy * 0.8)
    g.lineTo(x + sx * 0.8, y + sy * 0.8)
    g.stroke()
  }
  tile(Skin.Leaves, () => {
    g.fillStyle = '#b8bbaf'
    g.fillRect(0, 0, cell, cell)
    for (let i = 0; i < 249; i++) {
      const x = rng.n(0, cell),
        y = rng.n(0, cell),
        a = rng.n(-2.6, 0.4),
        value = rng.n(163, 219)
      for (let j = 0; j < 20; j++) {
        const s = rng.n(0, 6.28),
          w = rng.n(0, 21)
        leaflet(x + Math.sin(s) * w, y + Math.cos(s) * w, rng.n(2, 7.3), a + rng.n(-0.7, 0.7), value + rng.n(-24, 22))
      }
    }
  })
  // What is left when the leaves are down: the same sprays as in
  // boughs.webp, stalk at the foot, as bare twigs. Oak zigzags, beech
  // reaches out straight with long buds, birch hangs in fine strands.
  const bare = (skin: Skin, seed: number, wood: number[], crook: number, droop: number, fine: number) =>
    tile(skin, () => {
      g.clearRect(0, 0, cell, cell)
      g.lineCap = 'round'
      const r = new Random(seed)
      const grow = (x: number, y: number, angle: number, length: number, width: number, depth: number) => {
        const steps = 7
        for (let i = 0; i < steps; i++) {
          angle += r.n(-crook, crook) + (depth < 3 ? Math.sin(angle) * droop : 0)
          const u = x + (Math.sin(angle) * length) / steps,
            v = y - (Math.cos(angle) * length) / steps
          if (u < 8 || u > cell - 8 || v < 8 || v > cell - 4) return
          const w = width * (1 - (0.55 * i) / steps)
          // Lit from above: a dark line below, a pale one on top.
          for (const [dy, k, thick] of [
            [0.6, 0.62, 1],
            [-w * 0.2, 1.12, 0.55],
          ]) {
            const l = k * r.n(0.9, 1.1)
            g.strokeStyle = 'rgb(' + wood.map(c => Math.min(255, Math.round(c * l))).join(' ') + ')'
            g.lineWidth = Math.max(1.6, w * thick)
            g.beginPath()
            g.moveTo(x, y + dy)
            g.lineTo(u, v + dy)
            g.stroke()
          }
          x = u
          y = v
          if (depth && i > 0 && i < steps - 1) {
            const side = i % 2 ? 1 : -1
            grow(x, y, angle + side * r.n(0.45, 0.95), length * r.n(0.42, 0.66), w * 0.62, depth - 1)
          }
          if (!depth && i % 2) {
            // Buds wait for spring.
            const a = angle + (i % 4 === 1 ? 0.7 : -0.7)
            g.lineWidth = fine
            g.beginPath()
            g.moveTo(x, y)
            g.lineTo(x + Math.sin(a) * 5, y - Math.cos(a) * 5)
            g.stroke()
          }
        }
      }
      grow(cell / 2, cell - 6, 0, cell * 0.86, 11, 3)
      for (const s of [-1, 1]) grow(cell / 2, cell * 0.83, s * 0.72, cell * 0.6, 8, 2)
    })
  bare(Skin.Spray, 71, [128, 104, 84], 0.24, 0, 3.4)
  bare(Skin.Beech, 72, [134, 116, 102], 0.12, 0.02, 2.8)
  bare(Skin.Birch, 73, [118, 84, 74], 0.1, 0.1, 2.2)
  tile(Skin.Fir, () => {
    g.clearRect(0, 0, cell, cell)
    // An axial spruce branch with drooping lateral twigs.
    const line = (x: number, y: number, u: number, v: number, w: number, c: number) => {
      g.lineWidth = w
      g.strokeStyle = gray(c)
      g.beginPath()
      g.moveTo(x, y)
      g.lineTo(u, v)
      g.stroke()
    }
    const mid = cell / 2
    for (let j = 0; j < 28; j++) {
      const t = j / 28,
        y = 7 + t * cell * 0.85
      for (const s of [-1, 1]) {
        const end = mid + (1 - t * 0.86) * s * cell * rng.n(0.261, 0.453)
        const z = Math.min(cell - 28, y + rng.n(22, 57))
        const c = rng.n(157, 243)
        line(mid, y, end, z, 4.6, c)
        for (let l = 0; l < 18; l++) {
          const a = l / 18
          const x = mid + (end - mid) * a,
            b = y + (z - y) * a
          const k = rng.n(-0.46, 1)
          line(x, b, x + s * 11 * k, Math.min(cell - 12, b + rng.n(6, 31)), rng.n(2, 5.2), c + rng.n(-39, 49))
        }
      }
    }
    line(mid, 4, mid, cell * 0.96, 6, 171)
  })
  tile(Skin.Rock, () =>
    pixels((u, v) => {
      // Broken beds and lichen on weathered limestone.
      const bend = v + 0.05 * noise(u * 4, v * 3) + 0.02 * noise(u * 15, v * 12)
      const bed = noise(3, bend * 17) * 0.6 + noise(9, bend * 43) * 0.4
      const rough = noise(u * 21, v * 26) * 0.55 + noise(u * 63, v * 71) * 0.45
      const split = Math.abs(noise(u * 5.5 + 3, v * 7) - 0.5)
      return [0.94 - 0.24 * bed - 0.24 * (rough - 0.4) - 0.34 * clamp(1 - split / 0.022), 0.6 * noise(u * 4, v * 4)]
    })
  )
  tile(Skin.Glass, () => {
    const glass = g.createLinearGradient(0, 0, 0, cell)
    glass.addColorStop(0, '#e3efff')
    glass.addColorStop(1, '#737888')
    g.fillStyle = glass
    g.fillRect(0, 0, cell, cell)
  })
  return canvas
}

/** Slopes in red and green, the shade of the hollows in blue. */
function carve(sheet: HTMLCanvasElement, scan: Uint8ClampedArray) {
  const n = sheet.width,
    cell = n / cells
  const data = sheet.getContext('2d', { willReadFrequently: true })!.getImageData(0, 0, n, n).data
  const image = new ImageData(n, n),
    out = image.data
  const blur = new Float32Array(cell * cell),
    line = new Float32Array(cell * cell)
  for (let j = 0; j < cells * cells; j++) {
    const x0 = (j % cells) * cell,
      y0 = Math.floor(j / cells) * cell
    const slot = scanned.indexOf(j)
    if (slot >= 0) {
      // 512 texels per scanned cell. Stretch when the atlas is larger.
      const sx = (slot % 4) * 512,
        sy = Math.floor(slot / 4) * 512,
        k = 512 / cell
      for (let y = 0; y < cell; y++)
        for (let x = 0; x < cell; x++) {
          const s = ((sy + Math.floor(y * k)) * 2048 + sx + Math.floor(x * k)) * 4
          const i = ((y0 + y) * n + x0 + x) * 4
          const ao = scan[s + 2]
          out[i] = scan[s]
          out[i + 1] = scan[s + 1]
          out[i + 2] = ao
          out[i + 3] = 255
        }
      continue
    }
    // Painted cells: brightness stands in for height. A wide blur tells
    // the hollows, where dust and shade gather, from the ridges.
    const value = (x: number, y: number) => data[((y0 + y) * n + x0 + x) * 4 + 1]
    // The painted speckle is colour, not relief: take slopes from a
    // lightly smoothed height so it does not turn into pockmarks.
    const soft = new Float32Array(cell * cell)
    for (let y = 0; y < cell; y++)
      for (let x = 0; x < cell; x++) {
        let sum = 0
        for (let v = -1; v <= 1; v++)
          for (let u = -1; u <= 1; u++)
            sum += value(Math.min(cell - 1, Math.max(0, x + u)), Math.min(cell - 1, Math.max(0, y + v)))
        soft[y * cell + x] = sum / 9
      }
    const r = 5
    for (let y = 0; y < cell; y++) {
      let sum = 0
      for (let x = -r; x <= r; x++) sum += value(Math.min(cell - 1, Math.max(0, x)), y)
      for (let x = 0; x < cell; x++) {
        line[y * cell + x] = sum / (2 * r + 1)
        sum += value(Math.min(cell - 1, x + r + 1), y) - value(Math.max(0, x - r), y)
      }
    }
    for (let x = 0; x < cell; x++) {
      let sum = 0
      for (let y = -r; y <= r; y++) sum += line[Math.min(cell - 1, Math.max(0, y)) * cell + x]
      for (let y = 0; y < cell; y++) {
        blur[y * cell + x] = sum / (2 * r + 1)
        sum += line[Math.min(cell - 1, y + r + 1) * cell + x] - line[Math.max(0, y - r) * cell + x]
      }
    }
    const k = depth[j] * 0.0036
    for (let y = 0; y < cell; y++)
      for (let x = 0; x < cell; x++) {
        const i = ((y0 + y) * n + x0 + x) * 4
        let dx = 0,
          dy = 0
        if (k && x > 1 && y > 1 && x < cell - 2 && y < cell - 2) {
          const c = y * cell + x
          dx = (soft[c - 1] - soft[c + 1] + 0.54 * (soft[c - 2] - soft[c + 2])) * k * 1.3
          dy = (soft[c + cell] - soft[c - cell] + 0.54 * (soft[c + 2 * cell] - soft[c - 2 * cell])) * k * 1.3
        }
        const l = 127.5 / Math.sqrt(1 + dx * dx + dy * dy)
        const hollow = k ? Math.max(0, blur[y * cell + x] - data[i + 1]) : 0
        const ao = 255 - Math.min(150, hollow * 2.2 * depth[j])
        out[i] = 128 + dx * l
        out[i + 1] = 128 + dy * l
        out[i + 2] = ao
        out[i + 3] = 255
      }
  }
  return image
}

async function picture(src: string) {
  const image = new Image()
  image.src = src
  await image.decode()
  return image
}

/** Both sheets as PNG data addresses: the scans laid over the painting. */
export async function bake() {
  const [colour, slopes] = await Promise.all([picture(scans), picture(reliefSheet)])
  const canvas = paintAtlas()
  const g = canvas.getContext('2d', { willReadFrequently: true })!
  const cell = canvas.width / cells
  scanned.forEach((skin, i) => {
    if (skin < 0) return
    // Limewash keeps most of its painted calm; the scan only adds grain.
    g.globalAlpha = skin === Skin.Plaster ? 0.55 : 1
    const x = (skin % cells) * cell,
      y = Math.floor(skin / cells) * cell
    g.drawImage(colour, (i % 4) * 512, Math.floor(i / 4) * 512, 512, 512, x, y, cell, cell)
  })
  g.globalAlpha = 1
  const c = document.createElement('canvas')
  c.width = slopes.width
  c.height = slopes.height
  const r = c.getContext('2d', { willReadFrequently: true })!
  r.drawImage(slopes, 0, 0)
  const image = carve(canvas, r.getImageData(0, 0, c.width, c.height).data)
  const colours = canvas.toDataURL('image/png')
  g.putImageData(image, 0, 0)
  return { surfaces: colours, relief: canvas.toDataURL('image/png') }
}
