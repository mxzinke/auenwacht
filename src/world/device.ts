import { grades, type Quality } from './quality'

export function graphics(gl: WebGLRenderingContext | WebGL2RenderingContext) {
  const info = gl.getExtension('WEBGL_debug_renderer_info')
  return String(gl.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : gl.RENDERER))
}

function key() {
  return 'auenwacht.probe.1.' + Math.round((innerWidth * innerHeight * devicePixelRatio ** 2) / 500000)
}

// Store only the choice for this display size. The hardware name and
// individual frame timings stay in the report until the page closes.
export function remember(q: Quality) {
  try {
    localStorage.setItem(key(), q)
  } catch {
    /* Storage is optional. */
  }
}

export function suggested(): Quality {
  try {
    const q = localStorage.getItem(key()) as Quality
    if (grades.includes(q)) return q
  } catch {
    /* Storage is optional. */
  }
  // Reuse the game's context, including its power preference.
  const canvas = document.querySelector<HTMLCanvasElement>('#view')
  const gl = canvas?.getContext('webgl2', { alpha: true, antialias: false, powerPreference: 'high-performance' })
  if (!gl) return 'low'
  const gpu = graphics(gl)
  if (/swiftshader|llvmpipe|softpipe|software|Intel.*(?:UHD|HD Graphics)/i.test(gpu)) return 'low'
  if (/Apple M\d|GeForce RTX|Radeon RX [6-9]\d{3}/i.test(gpu)) return 'high'
  return /Apple GPU|Iris|Intel.*Arc|Radeon|GeForce|Steam Deck/i.test(gpu) ? 'normal' : 'low'
}
