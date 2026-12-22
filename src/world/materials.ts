import * as T from 'three'
import { Random, noise, smooth, tau } from './random'
import { clamp } from '../state'
import type { Air } from './air'

/** One continuous atlas per device. The textures describe relief, individual
 * buildings and even different beams get their colour from vertex paint. */
export enum Skin {
  Plain,
  Wood,
  Plaster,
  Stone,
  Slate,
  Tile,
  Straw,
  Fabric,
  Board,
  Leaves,
  Spray,
  Fir,
  Rock,
  Glass,
  Beech,
  Birch,
}
export const cells = 4
export function paintAtlas() {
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
    if (i !== Skin.Plain && i !== Skin.Fir && i !== Skin.Spray) {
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
  for (const type of [Skin.Slate, Skin.Tile])
    tile(type, () => {
      const slate = type === Skin.Slate
      const h = cell / (slate ? 15 : 13),
        w = cell / (slate ? 13 : 15)
      for (let y = cell; y >= -1; y -= h) {
        for (let x = -w * (Math.round(y / h) % 2) * 0.5; x < cell; x += w) {
          const v = rng.chance(0.1) ? rng.n(150, 180) : rng.n(192, 258)
          const grad = slate ? g.createLinearGradient(x, y, x, y + h) : g.createLinearGradient(x, y, x + w, y)
          grad.addColorStop(0, gray(v - 55))
          grad.addColorStop(0.22, gray(v + 5))
          grad.addColorStop(0.82, gray(v - 6))
          grad.addColorStop(1, gray(v - 42))
          g.fillStyle = grad
          g.strokeStyle = '#645954'
          g.lineWidth = 1.3
          g.beginPath()
          g.roundRect(x, y - 6, w, h + 6, [1, 1, slate ? 8 : 3, slate ? 8 : 3])
          g.fill()
          g.stroke()
          g.fillStyle = 'rgba(255,255,239,.5)'
          g.fillRect(x + 3, y + h - 4, w - 6, 1.3)
        }
      }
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
  tile(Skin.Spray, () => {
    g.clearRect(0, 0, cell, cell)
    const branch = (px: number, py: number, angle: number, d: number, depth: number, lum: number) => {
      const x = px + Math.sin(angle) * d,
        y = py - Math.cos(angle) * d
      if (x < 12 || x > cell - 12 || y < 8 || y > cell - 6) return
      g.strokeStyle = gray(depth > 1 ? 117 : 151)
      g.lineWidth = depth * 1.52 + 1
      g.beginPath()
      g.moveTo(px, py)
      g.quadraticCurveTo(px + (x - px) * 0.53, py + (y - py) * 0.38, x, y)
      g.stroke()
      if (depth > 0) {
        const n = depth === 2 ? 6 : 5
        for (let i = 0; i < n; i++) {
          const t = 0.259 + ((i + 0.63) * 0.74) / n
          const a = angle + (i % 2 === 0 ? -1 : 1) * rng.n(0.304, 1.076)
          branch(px + (x - px) * t, py + (y - py) * t, a, d * rng.n(0.45, 0.65), depth - 1, lum + rng.n(-13, 15))
        }
      }
      if (depth <= 1) {
        const n = depth === 1 ? 10 : 17
        for (let j = 0; j < n; j++) {
          const t = rng.n(0.26, 1.1),
            u = rng.n(-17, 17),
            v = rng.n(-18, 10)
          const bx = px + (x - px) * t + u,
            by = py + (y - py) * t + v
          if (bx < 14 || by < 15 || bx > cell - 14 || by > cell - 16) continue
          leaflet(bx, by, rng.n(5.3, 14), angle - 1.55 + u * 0.068, lum + rng.n(-31, 11) + j * 0.815 - v * 0.74)
        }
      }
    }
    for (const s of [-1, 1]) branch(cell * 0.494, cell * 0.917, s * 0.761, cell * 0.377, 2, 188)
    branch(cell * 0.51, cell * 0.9, 0.079, cell * 0.507, 2, 213)
  })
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
  const texture = new T.CanvasTexture(canvas)
  texture.colorSpace = T.SRGBColorSpace
  texture.flipY = false
  texture.anisotropy = 4
  return texture
}

/** A second sheet is made only for the two closest views. Different
 * materials need different depths, but share the albedo's exact seams. */
export function surfaceRelief(texture: T.Texture) {
  const sheet = texture.image as HTMLCanvasElement
  const n = sheet.width,
    cell = n / cells
  const data = sheet.getContext('2d', { willReadFrequently: true })!.getImageData(0, 0, n, n).data
  const result = new Uint8Array(n * n * 4)
  const weights = [0, 1.05, 0.9, 1.35, 1.29, 1.15, 0.62, 0.19, 1.1, 0, 0, 0, 1.25, 0.08, 0, 0]
  for (let j = 0; j < cells * cells; j++) {
    const k = weights[j] * 0.0036
    const x0 = (j % cells) * cell,
      y0 = Math.floor(j / cells) * cell
    for (let y = y0; y < y0 + cell; y++)
      for (let x = x0; x < x0 + cell; x++) {
        const i = (y * n + x) * 4
        let dx = 0,
          dy = 0
        if (k && x > x0 + 1 && y > y0 + 1 && x < x0 + cell - 2 && y < y0 + cell - 2) {
          dx = (data[i - 4] - data[i + 4] + 0.54 * (data[i - 8] - data[i + 8])) * k
          dy = (data[i - 4 * n] - data[i + 4 * n] + 0.54 * (data[i - 8 * n] - data[i + 8 * n])) * k
        }
        const l = 127.5 / Math.sqrt(1 + dx * dx + dy * dy)
        result[i] = 128 + dx * l
        result[i + 1] = 128 + dy * l
        result[i + 2] = 128 + Math.min(127, l)
        result[i + 3] = 255
      }
  }
  const map = new T.DataTexture(result, n, n, T.RGBAFormat)
  map.magFilter = T.LinearFilter
  map.minFilter = T.LinearMipmapLinearFilter
  map.anisotropy = texture.anisotropy
  map.generateMipmaps = true
  map.needsUpdate = true
  return map
}

const glints = `
  #include <envmap_fragment>
  // Light from the nearest windows reaches the actual surfaces of a
  // passer-by, hinge or roof. Other windows use the baked pool below.
  #ifdef USE_NORMALMAP
    if(uLamplight>.016 && dot(vViewPosition,vViewPosition)<1600.){
      vec3 here=cameraPosition-(vec4(vViewPosition,0.)*viewMatrix).xyz;
      vec3 N=normalize((vec4(normal,0.)*viewMatrix).xyz);
      float warmth=0.;
      for(int i=0;i<8;i++){
        vec3 toFire=uCandles[i].xyz-here;
        float d2=dot(toFire,toFire);
        if(d2<5.24){
          float incidence=clamp(dot(N,toFire)*inversesqrt(d2+.0001)+.09,0.,1.);
          warmth+=uCandles[i].w*incidence*(1.-smoothstep(.64,5.24,d2))/(.41+d2);
        }
      }
      outgoingLight+=uLamplight*min(warmth,2.4)*vec3(.853,.398,.129)*(diffuseColor.rgb+vec3(.022));
    }
  #endif
  #if NUM_DIR_LIGHTS > 0 && defined(USE_NORMALMAP)
   // Light reflected from the clear sky and the sun. Direct light already
   // accounts for the sun's shadow, including a moving canopy overhead.
   vec3 eye=normalize(vViewPosition);
   vec3 halfView=normalize(eye+directionalLights[0].direction);
   float rim=1.-clamp(dot(eye,normal),.0,1.);
   float silver=clamp(1.-11.*(max(diffuseColor.g,diffuseColor.b)-min(diffuseColor.g,diffuseColor.r)),0.,1.);
   float polished=vPlain*silver*smoothstep(.102,.25,diffuseColor.b);
   float strength=max(polished,vPane);
   float lustre=pow(max(0.,dot(halfView,normal)),mix(15.,52.,strength));
   vec3 sun=reflectedLight.directDiffuse/max(diffuseColor.rgb,vec3(.09));
   outgoingLight+=sun*lustre*(.013+.044*vRoof+gloss*.34+strength*1.5);
   outgoingLight+=vec3(.114,.162,.196)*(strength+gloss*uWet*1.6)*(.078+rim*rim);
   if(vPane>.5){
     vec3 reflected=transformDirectionByInverseViewMatrix(reflect(-eye,normal),viewMatrix);
     outgoingLight+=vec3(.085,.143,.178)*smoothstep(-.17,.54,reflected.y)*(.74+.26*rim)*(1.-uLamplight);
   }
  #endif
`

export function paintKit(
  lamplight = { value: 0 },
  frost = { value: 0 },
  candles = Array.from({ length: 8 }, () => new T.Vector4(0, 0, 0, 0)),
  air?: Air
) {
  const material = new T.MeshLambertMaterial({ vertexColors: true, side: T.DoubleSide, map: paintAtlas() })
  // The pane shares one buffer and shader with the rest of the house. The
  // window bars and frames still occlude the light at every camera angle.
  material.onBeforeCompile = shader => {
    shader.uniforms.uLamplight = lamplight
    shader.uniforms.uSnow = frost
    shader.uniforms.uCandles = { value: candles }
    shader.uniforms.uStains = air?.uniforms.uClouds ?? { value: null }
    shader.uniforms.uWet = air?.uniforms.uWet ?? { value: 0 }
    shader.uniforms.uWind = air?.uniforms.uWind ?? { value: new T.Vector4() }
    shader.uniforms.uTime = air?.uniforms.uTime ?? { value: 0 }
    shader.uniforms.uGround = air?.uniforms.uGround ?? { value: new T.Vector4() }
    shader.uniforms.uTop = air?.uniforms.uTop ?? { value: null }
    shader.uniforms.uTopMatrix = air?.uniforms.uTopMatrix ?? { value: new T.Matrix4() }
    shader.uniforms.uTopRange = air?.uniforms.uTopRange ?? { value: new T.Vector3() }
    // Pick the pane at the vertices. At an antialiased edge the interpolated
    // fragment UV may extrapolate into another cell of the texture atlas.
    shader.vertexShader =
      'varying float vPane,vRoof,vPlain; varying vec4 vPlace;\n' +
      shader.vertexShader
        .replace(
          '#include <begin_vertex>',
          `#include <begin_vertex>
        #ifdef USE_INSTANCING
          vPlace=vec4(position,-1.);
        #else
          vPlace=vec4((modelMatrix*vec4(position,1.)).xyz,.5+.5*normal.y);
        #endif`
        )
        .replace(
          '#include <uv_vertex>',
          '#include <uv_vertex>\n vPlain=all(equal(floor(uv*4.),vec2(0.)))?1.:0.; vPane = all(equal(floor(uv*4.), vec2(1.,3.))) ? 1. : 0.; vRoof=(uv.y>.25 && uv.y<.5 && uv.x<.75)?abs(normal.y):0.;'
        )
    shader.fragmentShader =
      'uniform vec4 uCandles[8],uWind,uGround; uniform sampler2D uStains; uniform float uLamplight,uSnow,uWet,uTime; float gloss,snowy=0.; varying float vPane,vRoof,vPlain; varying vec4 vPlace;\n' +
      'uniform sampler2D uTop; uniform mat4 uTopMatrix; uniform vec3 uTopRange;\n' +
      shader.fragmentShader
        .replace('#include <envmap_fragment>', glints)
        // Under snow the shingles lose their relief: one soft, even surface.
        .replace(
          '#include <normal_fragment_maps>',
          '#include <normal_fragment_maps>\n normal=normalize(mix(normal,normalize((viewMatrix*vec4(0.,1.,0.,0.)).xyz),snowy*.95));'
        )
        .replace(
          '#include <color_fragment>',
          `
        #include <color_fragment>
        gloss=.05+.3*uWet;
        if(vPlace.w>0.){
          // Rain, soot and sun have worked on every wall for years.
          vec2 across=vPlace.xz+vPlace.zx*vec2(.31,-.27);
          vec4 broad=texture2D(uStains,across*.083+vPlace.y*vec2(.047,.061));
          vec4 close=texture2D(uStains,vec2(across.x+across.y,vPlace.y*.62)*.41);
          vec2 sheet=floor(vMapUv*4.);
          float mineral=float(sheet==vec2(3.,0.)||sheet==vec2(0.,3.)||sheet==vec2(2.,0.));
          float worn=(broad.r-.5)*.34+(close.g-.5)*.3;
          diffuseColor.rgb*=1.+worn*vec3(1.,.93,.82);
          float shingle=float(sheet.y==1.&&sheet.x<3.);
          float moss=smoothstep(.56,.8,broad.g*.62+close.r*.5)*(shingle*.6+mineral*smoothstep(.62,.95,vPlace.w));
          diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.115,.15,.045)*(.6+close.g),moss*.62);
          gloss=mix(gloss,.2+.5*uWet,shingle)*(1.-moss*.8);
          diffuseColor.rgb*=1.-.24*uWet*(1.-.5*mineral);
          // Awnings, laundry and banners ripple in a strong wind.
          if(sheet==vec2(3.,1.) && uWind.z>.45){
            float flap=sin(dot(vPlace.xz,uWind.xy)*5.3+vPlace.y*3.1-uTime*(9.+8.*uWind.z))
              +.5*sin(dot(vPlace.xz,vec2(-uWind.y,uWind.x))*7.-uTime*13.);
            diffuseColor.rgb*=1.+.55*(uWind.z-.45)*flap;
          }
        }
        else if(vPlace.w<-.5){
          // Worn cloth, leather and skin are never one flat colour.
          vec4 weave=texture2D(uStains,vec2(vPlace.x+vPlace.z*.8,vPlace.y-vPlace.z*.3)*.83);
          vec4 fold=texture2D(uStains,vec2(vPlace.x-vPlace.z,vPlace.y*.22)*.41+.3);
          diffuseColor.rgb*=vec3(.74,.73,.72)+.32*weave.g+vec3(.3,.29,.27)*fold.r;
        }
        // uSnow is the depth of snow, 0 to 1. It settles on roofs and on
        // the tops of walls in patches first.
        // Which way the visible side faces: many roof sheets are wound
        // downwards and only drawn from above thanks to the double side.
        float facing=vPlace.w>0.?(gl_FrontFacing?vPlace.w:1.-vPlace.w):-1.;
        // Fallen leaves catch on roofs, wall tops and ledges in autumn.
        if(uGround.z>.03 && vPlace.w>0. && uSnow<.05){
          float ledge=max(vRoof,smoothstep(.8,.97,facing));
          vec4 lf=texture2D(uStains,vPlace.xz*1.9+vPlace.y*.37);
          float leaf=step(1.-uGround.z*.16*ledge,lf.r*.6+lf.g*.4+.12*ledge);
          diffuseColor.rgb=mix(diffuseColor.rgb,fract(lf.g*9.)>.5?vec3(.5,.17,.04):vec3(.6,.38,.07),leaf*.85);
        }
        // Roofs carry a soft blanket with the tiles faintly showing through;
        // the tops of small things, walls and stones only a patchy dusting.
        float roof=vRoof>0.?step(.4,facing):0.;
        float top=vPlace.w>0.?smoothstep(.72,.86,facing):vRoof;
        // The lips of the tiles at the top as seen from the sky blend in.
        if(uSnow>.005 && uTopRange.z>.5 && vPlace.w>0. && facing>.3){
          vec4 t=texture2D(uTop,(uTopMatrix*vec4(vPlace.x,0.,vPlace.z,1.)).xy*.5+.5);
          float gap=uTopRange.x-dot(t,vec4(255./256.,255./65536.,255./16777216.,1./16777216.))*uTopRange.y-vPlace.y;
          top=max(top,.6*(1.-smoothstep(.1,.2,abs(gap))));
        }
        if(uSnow>.005 && max(roof,top)>.05){
          vec2 at=vPlace.w>0.?vPlace.xz:vec2(0.);
          float lie=texture2D(uStains,at*.19+vPlace.y*.07).r;
          float settled=smoothstep(.0,.18,uSnow*1.5-lie*.7+.1);
          float lumps=texture2D(uStains,at*.61+vPlace.y*.13).g;
          float fine=texture2D(uStains,at*1.7+vPlace.y*.31).r*.6+lumps*.4;
          // A thin veil, thicker in soft patches; the thing shows through.
          float dusting=(.2+.28*smoothstep(.3,.75,fine))*min(1.,uSnow*1.6);
          float blanket=roof*(.8+.2*smoothstep(.25,.6,lumps));
          snowy=settled*max(blanket,top*dusting*(1.-roof));
          diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.72,.69,.64)*(.95+.08*lumps),snowy);
        }
      `
        )
        .replace(
          '#include <emissivemap_fragment>',
          `
      #include <emissivemap_fragment>
      // Snow throws light into its own shadows: less contrast, less blue.
      totalEmissiveRadiance += diffuseColor.rgb*snowy*.18*(1.-uLamplight);
      vec2 pane = vMapUv * 4. - vec2(1.,3.);
      if(vPane>.5){
        float core = max(.42,.92-.68*length(pane-.5));
        totalEmissiveRadiance += vec3(3.3,1.42,.35)*core*uLamplight;
      }`
        )
  }
  return material
}

/** Woven pennants for the stag, the red keep and an unclaimed passage. */
export function heraldry(side: number) {
  const canvas = document.createElement('canvas')
  canvas.width = 256
  canvas.height = 144
  const p = canvas.getContext('2d')!
  p.fillStyle = ['#13548a', '#9f262c', '#d6bd89'][side]
  p.fillRect(0, 0, 256, 144)
  p.fillStyle = side === 2 ? '#845a27' : '#ffce67'
  for (const y of [6, 133]) p.fillRect(0, y, 256, 4)
  p.fillRect(6, 0, 4, 144)
  p.save()
  p.translate(103, 70)
  p.fillStyle = side === 2 ? '#795127' : '#ffe6a0'
  if (side === 0) {
    for (let i = 0; i < 2; i++) {
      p.fill(new Path2D('M0 13 Q-49 -7 -53 -42 Q-41 -22 -35 -25 L-34 -43 Q-28 -27 -22 -18 L-11 -33 Q-14 -11 0 0 Z'))
      p.scale(-1, 1)
    }
    p.fill(new Path2D('M-34 2 L-9 5 L0 0 L9 5 L34 2 L11 18 L5 38 L-5 38 L-11 18 Z'))
  } else if (side === 1) {
    p.fill(new Path2D('M-42 32V-28H-27V-17H-18V-39H-6V-28H6V-39H18V-17H27V-28H42V32H11V12Q0 -5 -11 12V32Z'))
  } else {
    for (let i = 0; i < 4; i++) {
      p.fill(new Path2D('M0 -46L12 -14L0 0L-12 -14Z'))
      p.rotate(Math.PI / 2)
    }
  }
  p.restore()
  p.globalAlpha = 0.07
  for (let i = 0; i < 144; i += 3) {
    p.fillStyle = '#ffddb7'
    p.fillRect(0, i, 256, 1)
  }
  const tex = new T.CanvasTexture(canvas)
  tex.colorSpace = T.SRGBColorSpace
  return tex
}
