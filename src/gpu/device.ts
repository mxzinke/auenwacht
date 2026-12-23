import { openTranslator } from './translate'

/** One graphics device for the whole page. Chapters come and go, but the
 * shaders and pipelines they need stay ready. */
export interface Card {
  device: GPUDevice
  /** Name and family, as far as the browser gives them away. */
  name: string
  /** The processor paints. Everything is drawn plainer and smaller then. */
  software: boolean
  /** Format of the screen. */
  screen: GPUTextureFormat
  /** Float textures may be read between two points. */
  smoothFloats: boolean
  timed: boolean
  /** Shaders may count with half the bits. */
  halves: boolean
  /** Paints tile by tile and hides what lies behind by itself. */
  tiles: boolean
  /** Tests of rules and pages need no picture, and a processor takes minutes
   * to get ready for one. */
  blind: boolean
  lost: boolean
}
let card: Card | undefined
const waiting = new Set<(card: Card | null) => void>()

/** Called with null when the device is gone, and with the next one. */
export function watchCard(tell: (card: Card | null) => void) {
  waiting.add(tell)
  return () => waiting.delete(tell)
}
export const currentCard = () => card

const wishes: GPUFeatureName[] = ['timestamp-query', 'float32-filterable', 'shader-f16', 'rg11b10ufloat-renderable']

async function open(): Promise<Card> {
  const gpu = navigator.gpu
  if (!gpu) throw new Error('WebGPU fehlt')
  const adapter = await gpu.requestAdapter({ powerPreference: 'high-performance' })
  if (!adapter) throw new Error('WebGPU fehlt')
  const has = wishes.filter(f => adapter.features.has(f))
  const { maxTextureDimension2D, maxBufferSize } = adapter.limits
  const device = await adapter.requestDevice({
    requiredFeatures: has,
    requiredLimits: { maxTextureDimension2D, maxBufferSize },
  })
  const { vendor, architecture, device: chip, description } = adapter.info
  const name = [vendor, architecture, chip, description].filter(Boolean).join(' ')
  const next: Card = {
    device,
    name,
    software: adapter.info.isFallbackAdapter || /swiftshader|llvmpipe|basic render|software/i.test(name),
    screen: gpu.getPreferredCanvasFormat(),
    smoothFloats: has.includes('float32-filterable'),
    timed: has.includes('timestamp-query'),
    halves: has.includes('shader-f16'),
    tiles: /apple|qualcomm|adreno|arm|mali|powervr|img-tec/i.test(name),
    blind: !!localStorage.getItem('auenwacht.blind'),
    lost: false,
  }
  device.addEventListener('uncapturederror', e =>
    console.error('WebGPU:', (e as GPUUncapturedErrorEvent).error.message)
  )
  void device.lost.then(async info => {
    next.lost = true
    if (info.reason === 'destroyed' && card !== next) return
    console.warn('WebGPU verloren:', info.reason, info.message)
    for (const tell of waiting) tell(null)
    for (let wait = 200; ; wait = Math.min(4000, wait * 2)) {
      await new Promise(done => setTimeout(done, wait))
      try {
        card = await open()
        break
      } catch {
        /* The driver takes a while to come back. */
      }
    }
    for (const tell of waiting) tell(card)
  })
  return next
}

let opening: Promise<Card> | undefined
/** Resolves once the device and the shader translator are ready. Fails on
 * browsers without WebGPU. */
export function openCard(): Promise<Card> {
  return (opening ??= Promise.all([open(), openTranslator()]).then(([c]) => (card = c)))
}
/** The device, for everything that runs after `openCard`. */
export function theCard(): Card {
  if (!card) throw new Error('openCard first')
  return card
}
