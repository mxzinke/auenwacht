import * as T from 'three'
import { Random } from './random'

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
}
export const cells = 4
export function paintAtlas() {
  const cell = 336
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
      for (let j = 0; j < 3200; j++) {
        g.fillStyle = rng.chance(0.4) ? 'rgba(47,32,14,.062)' : 'rgba(255,255,255,.132)'
        g.fillRect(rng.n(0, cell), rng.n(0, cell), rng.n(1, 5), rng.n(1, 3))
      }
    }
    g.restore()
  }
  tile(Skin.Plain, () => {})
  const grain = () => {
    g.fillStyle = gray(236)
    g.fillRect(0, 0, cell, cell)
    for (let i = 0; i < 165; i++) {
      const y = rng.n(0, cell),
        x = rng.n(-230, cell)
      g.strokeStyle = gray(rng.n(149, 300))
      g.lineWidth = rng.n(0.45, 2.4)
      g.beginPath()
      g.moveTo(x, y)
      g.bezierCurveTo(x + 65, y + rng.n(-10, 10), x + 125, y + rng.n(-12, 12), x + rng.n(143, 400), y)
      g.stroke()
    }
  }
  tile(Skin.Wood, grain)
  tile(Skin.Board, () => {
    grain()
    for (let i = 0; i <= cell; i += cell / 7) {
      g.fillStyle = '#695b49'
      g.fillRect(0, i, cell, 3)
      g.fillStyle = 'white'
      g.fillRect(0, i + 3, cell, 2)
      g.fillStyle = '#524d41'
      for (const x of [18, cell - 18]) {
        g.beginPath()
        g.arc(x, i + 16, 3, 0, Math.PI * 2)
        g.fill()
      }
    }
  })
  tile(Skin.Plaster, () => {
    for (let i = 0; i < 320; i++) {
      g.fillStyle = 'rgba(132,105,73,' + rng.n(0.012, 0.06) + ')'
      g.beginPath()
      g.arc(rng.n(0, cell), rng.n(0, cell), rng.n(1, 29), 0, Math.PI * 2)
      g.fill()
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
    g.fillStyle = '#9f998d'
    g.fillRect(0, 0, cell, cell)
    const h = cell / 10
    for (let j = 0; j < 10; j++) {
      const y = j * h
      for (let x = rng.n(-64, 0); x < cell;) {
        const w = rng.n(42, 94)
        const v = rng.n(205, 253)
        const grad = g.createLinearGradient(x, y, x, y + h)
        grad.addColorStop(0, gray(v - 34))
        grad.addColorStop(0.16, gray(v - 8))
        grad.addColorStop(0.86, gray(v))
        grad.addColorStop(1, gray(v + 24))
        g.fillStyle = grad
        g.beginPath()
        g.roundRect(x + 1.6, y + 1, w - 3, h - 2, rng.n(2, 7))
        g.fill()
        g.fillStyle = 'rgba(0,0,0,.066)'
        g.fillRect(x + 2, y + 5, 4, h - 9)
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
          const v = rng.n(188, 260)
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
  tile(Skin.Leaves, () => {
    g.fillStyle = '#c8c8bc'
    g.fillRect(0, 0, cell, cell)
    for (let i = 0; i < 1580; i++) {
      const x = rng.n(0, cell),
        y = rng.n(0, cell),
        r = rng.n(3, 19)
      g.beginPath()
      g.ellipse(x, y, r, r * 0.79, rng.n(-0.7, 0.7), 0, Math.PI * 2)
      g.fillStyle = gray(rng.n(126, 290))
      g.fill()
    }
  })
  tile(Skin.Spray, () => {
    g.clearRect(0, 0, cell, cell)
    for (let i = 0; i < 29; i++) {
      const az = rng.n(-1.192, 1.192),
        dist = rng.n(0.12, 0.45)
      const x = cell * (0.5 + Math.sin(az) * dist),
        y = cell * (0.84 - Math.cos(az) * dist * 1.63)
      g.lineWidth = rng.n(2, 6)
      g.strokeStyle = '#767668'
      g.beginPath()
      g.moveTo(cell * 0.5, cell * 0.95)
      g.lineTo(x, y)
      g.stroke()
      for (let j = 0; j < 90; j++) {
        const d = rng.n(0.18, 1.02),
          r = rng.n(4, 15)
        const a = cell * 0.5 + (x - cell * 0.5) * d + rng.n(-30, 30),
          b = cell * 0.86 + (y - cell * 0.86) * d + rng.n(-33, 33)
        if (a < 18 || a > cell - 18 || b < 18 || b > cell - 18) continue
        g.beginPath()
        g.ellipse(a, b, r, 0.59 * r, rng.n(-1.2, 1.2), 0, 2 * Math.PI)
        g.fillStyle = gray(rng.n(145, 290))
        g.fill()
      }
    }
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
    for (let j = 0; j < 42; j++) {
      const t = j / 42,
        y = 7 + t * cell * 0.85
      for (const s of [-1, 1]) {
        const end = mid + (1 - t * 0.86) * s * cell * rng.n(0.309, 0.481)
        const z = y + rng.n(34, 76)
        const c = rng.n(157, 243)
        line(mid, y, end, z, 4.6, c)
        for (let l = 0; l < 25; l++) {
          const a = l / 25
          const x = mid + (end - mid) * a,
            b = y + (z - y) * a
          const k = rng.n(-0.46, 1)
          line(x, b, x + s * 11 * k, b + rng.n(12, 40), rng.n(2, 6), c + rng.n(-39, 49))
        }
      }
    }
    line(mid, 4, mid, cell * 0.96, 6, 171)
  })
  tile(Skin.Rock, () => {
    g.fillStyle = '#d5d3cf'
    g.fillRect(0, 0, cell, cell)
    for (let i = 0; i < 1240; i++) {
      const x = rng.n(0, cell),
        y = rng.n(0, cell)
      g.fillStyle = rng.chance(0.28) ? 'rgba(80,71,63,.18)' : 'rgba(249,241,221,.19)'
      g.fillRect(x, y, rng.n(4, 57), rng.n(1, 7))
    }
  })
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

export function paintKit(lamplight = { value: 0 }, frost = { value: 0 }) {
  const material = new T.MeshLambertMaterial({ vertexColors: true, side: T.DoubleSide, map: paintAtlas() })
  // The pane shares one buffer and shader with the rest of the house. The
  // window bars and frames still occlude the light at every camera angle.
  material.onBeforeCompile = shader => {
    shader.uniforms.uLamplight = lamplight
    shader.uniforms.uSnow = frost
    // Pick the pane at the vertices. At an antialiased edge the interpolated
    // fragment UV may extrapolate into another cell of the texture atlas.
    shader.vertexShader =
      'varying float vPane,vRoof;\n' +
      shader.vertexShader.replace(
        '#include <uv_vertex>',
        '#include <uv_vertex>\n vPane = all(equal(floor(uv*4.), vec2(1.,3.))) ? 1. : 0.; vRoof=(uv.y>.25 && uv.y<.5 && uv.x<.75)?abs(normal.y):0.;'
      )
    shader.fragmentShader =
      'uniform float uLamplight,uSnow; varying float vPane,vRoof;\n' +
      shader.fragmentShader
        .replace(
          '#include <color_fragment>',
          `
        #include <color_fragment>
        if(uSnow>.5 && vRoof>.16){
          float frost=clamp(.541+.428*sampledDiffuseColor.g,.491,.921);
          float edge=smoothstep(.12,.75,vRoof);
          diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.67,.756,.86)*(.69+.31*sampledDiffuseColor.g),edge*frost);
        }
      `
        )
        .replace(
          '#include <emissivemap_fragment>',
          `
      #include <emissivemap_fragment>
      vec2 pane = vMapUv * 4. - vec2(1.,3.);
      if(vPane>.5){
        float core = max(.42,.92-.68*length(pane-.5));
        totalEmissiveRadiance += vec3(1.47,.60,.132)*core*uLamplight;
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
