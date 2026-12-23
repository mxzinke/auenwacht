import { openCard, theCard, type Card } from '../gpu/device'
import { grades, type Quality } from './quality'

function key() {
  return 'auenwacht.probe.4.' + Math.round((innerWidth * innerHeight * devicePixelRatio ** 2) / 500000)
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
export async function effort({ device }: Card) {
  const module = device.createShaderModule({
    code: `@vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
  return vec4f(vec2f(f32(i & 1u), f32(i >> 1u)) * 4. - 1., 0., 1.);
}
@fragment fn fragment(@builtin(position) at: vec4f) -> @location(0) vec4f {
  var a = at.xyxy * .013;
  for (var i = 0; i < 96; i++) { a = fract(a.yzwx * a + a.wxyz * 1.31 + .17); }
  return a;
}`,
  })
  const pipeline = await device.createRenderPipelineAsync({
    layout: 'auto',
    vertex: { module },
    fragment: { module, targets: [{ format: 'rgba8unorm' }] },
  })
  const texture = device.createTexture({
    size: [512, 512],
    format: 'rgba8unorm',
    usage: GPUTextureUsage.RENDER_ATTACHMENT,
  })
  const view = texture.createView()
  const run = async (times: number) => {
    const start = performance.now()
    const order = device.createCommandEncoder()
    const pass = order.beginRenderPass({ colorAttachments: [{ view, loadOp: 'clear', storeOp: 'store' }] })
    pass.setPipeline(pipeline)
    for (let i = 0; i < times; i++) pass.draw(3)
    pass.end()
    device.queue.submit([order.finish()])
    await device.queue.onSubmittedWorkDone()
    return (performance.now() - start) / times
  }
  // The first draws compile, wake the chip and raise its clock.
  await run(1)
  // Some browsers round their clock to a millisecond. Only a stretch many
  // times as long says anything, or the slowest chip would look infinitely fast.
  let times = 2,
    best = Infinity
  const start = performance.now()
  for (let turn = 0; turn < 40; turn++) {
    const each = await run(times)
    if (each * times >= 12) best = Math.min(best, each)
    else times *= each * times < 4 ? 4 : 2
    const spent = performance.now() - start
    if (spent > (best < Infinity ? 160 : 600)) break
  }
  texture.destroy()
  return best
}

/** The most `effort` a grade allows on a Full HD screen. An Intel HD 530
 * needs 2.0 and takes 26, 36, 50 and 68 ms for the heaviest view of the four
 * grades (scripts/gpu.mjs). Nothing gives up pixels later, so the first guess
 * leaves some room. */
const allowance = [Infinity, 1.15, 0.8, 0.46]
export function suitable(effort: number, screen: number): Quality {
  // About half of a picture is work for every pixel of the screen.
  const load = effort * (0.5 + 0.5 * Math.min(4.3, screen / 2.07))
  let best: Quality = 'low'
  for (const [i, q] of grades.entries()) if (load <= allowance[i]) best = q
  return best
}

function remembered(): Quality | undefined {
  try {
    const q = localStorage.getItem(key()) as Quality
    if (grades.includes(q)) return q
  } catch {
    /* Storage is optional. */
  }
}
let measured: Quality = 'low'
/** Open the graphics device and, on the first visit, see what it can do. */
export async function measure() {
  const card = await openCard()
  if (card.software || remembered()) return
  const work = await effort(card).catch(() => Infinity)
  measured = suitable(work, (innerWidth * innerHeight * devicePixelRatio ** 2) / 1e6)
}
/** The grade for this device, once `measure` is through. */
export function suggested(): Quality {
  if (theCard().software) return 'low'
  return remembered() ?? measured
}
