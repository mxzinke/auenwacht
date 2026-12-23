import { grades, type Quality } from './quality'

export function graphics(gl: WebGLRenderingContext | WebGL2RenderingContext) {
  const info = gl.getExtension('WEBGL_debug_renderer_info')
  return String(gl.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : gl.RENDERER))
}

function key() {
  return 'auenwacht.probe.3.' + Math.round((innerWidth * innerHeight * devicePixelRatio ** 2) / 500000)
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

/** Milliseconds this graphics chip needs for a fixed, small piece of work.
 * Browsers hide the name of the chip, and “Apple GPU” may be a telephone or
 * a workstation. A moment of real work tells them apart. */
export function effort(gl: WebGL2RenderingContext) {
  const program = gl.createProgram()
  for (const [type, text] of [
    [gl.VERTEX_SHADER, 'void main(){gl_Position=vec4(vec2(gl_VertexID&1,gl_VertexID>>1)*4.-1.,0.,1.);}'],
    [
      gl.FRAGMENT_SHADER,
      'precision highp float;out vec4 c;void main(){vec4 a=gl_FragCoord.xyxy*.013;for(int i=0;i<96;i++)a=fract(a.yzwx*a+a.wxyz*1.31+.17);c=a;}',
    ],
  ] as const) {
    const shader = gl.createShader(type)!
    gl.shaderSource(shader, '#version 300 es\n' + text)
    gl.compileShader(shader)
    gl.attachShader(program, shader)
  }
  gl.linkProgram(program)
  gl.useProgram(program)
  const size = 512,
    texture = gl.createTexture()
  gl.bindTexture(gl.TEXTURE_2D, texture)
  gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, size, size)
  gl.bindFramebuffer(gl.FRAMEBUFFER, gl.createFramebuffer())
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0)
  gl.viewport(0, 0, size, size)
  const pixel = new Uint8Array(4)
  const run = (times: number) => {
    const start = performance.now()
    for (let i = 0; i < times; i++) gl.drawArrays(gl.TRIANGLES, 0, 3)
    gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel)
    return (performance.now() - start) / times
  }
  // The first draws compile, wake the chip and raise its clock.
  run(1)
  // Some browsers round their clock to a millisecond. Only a stretch many
  // times as long says anything, or the slowest chip would look infinitely fast.
  let times = 2,
    best = Infinity
  const start = performance.now()
  for (let turn = 0; turn < 40; turn++) {
    const each = run(times)
    if (each * times >= 12) best = Math.min(best, each)
    else times *= each * times < 4 ? 4 : 2
    const spent = performance.now() - start
    if (spent > (best < Infinity ? 160 : 600)) break
  }
  return best
}

/** The most `effort` a grade allows on a Full HD screen. An Intel HD 530
 * needs 2.0 and takes 24, 32, 43 and 56 ms for the heaviest view of the four
 * grades (scripts/gpu.mjs). The pace may still give up some pixels. */
const allowance = [Infinity, 1.38, 1, 0.56]
export function suitable(effort: number, screen: number): Quality {
  // About a third of a picture is work for every pixel of the screen.
  const load = effort * (0.65 + 0.35 * Math.min(3, screen / 2.07))
  let best: Quality = 'low'
  for (const [i, q] of grades.entries()) if (load <= allowance[i]) best = q
  return best
}

export function suggested(): Quality {
  try {
    const q = localStorage.getItem(key()) as Quality
    if (grades.includes(q)) return q
  } catch {
    /* Storage is optional. */
  }
  const canvas = document.createElement('canvas')
  const gl = canvas.getContext('webgl2', { antialias: false, powerPreference: 'high-performance' })
  if (!gl) return 'low'
  try {
    if (/swiftshader|llvmpipe|softpipe|software|basic render/i.test(graphics(gl))) return 'low'
    return suitable(effort(gl), (innerWidth * innerHeight * devicePixelRatio ** 2) / 1e6)
  } catch {
    return 'low'
  } finally {
    gl.getExtension('WEBGL_lose_context')?.loseContext()
  }
}
