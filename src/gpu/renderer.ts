import * as T from 'three'
import { Arena, Buffers, type Tally, type Bundle, type Stream } from './buffers'
import { theCard, type Card } from './device'
import { Trait } from './compose'
import { Textures, type Plate } from './textures'
import { Program, programFor, stateOf, writer, type Frame, type Layout, type State, type Write } from './program'
import { Stopwatch } from './stopwatch'
import { kernelFor, type Kernel, type Recipe, type Values } from './kernel'

/** Draws a scene of three.js with WebGPU. three.js keeps the objects, their
 * places and their shapes; everything that reaches the graphics card goes
 * through here.
 *
 * Orders pile up in one batch per picture. Passes into the same target run
 * on without a break, loose values and new vertices are sent off before the
 * batch, so nothing ever interrupts a pass. */

type Mesh = T.Mesh<T.BufferGeometry, T.Material | T.Material[]> & Partial<T.InstancedMesh>
/** Reads the value of a uniform for the current draw. */
type Read = () => unknown
interface Slot {
  at: number
  read: Read
  write: Write
}
interface Bound {
  name: string
  shadow: boolean
  read: () => T.Texture | null | undefined
}

/** A material with one set of switches, ready to draw. */
interface Paint {
  material: T.Material
  version: number
  program: Program
  slots: Slot[]
  sheets: Bound[]
  /** The pass it was last filled in for, and where its values lie there. */
  stamp: number
  at: number
  state: State
  binding: Binding
  bindings: Map<string, Binding>
  layouts: WeakMap<T.BufferGeometry, Wires>
}
interface Binding {
  group: GPUBindGroup
  layout: GPUPipelineLayout
  id: number
}
/** Which buffer goes where for one shape and one program. */
interface Wires {
  layout: Layout
  /** Name of the attribute, or null for the bundle of all of them. */
  names: (string | null)[]
  bundled: string[]
}
interface Item {
  object: Mesh
  geometry: T.BufferGeometry
  material: T.Material
  group: T.GeometryGroup | null
  z: number
}

const matrix = new T.Matrix4(),
  normal = new T.Matrix3(),
  sphere = new T.Sphere(),
  frustum = new T.Frustum(),
  spot = new T.Vector3()
/** Buffers a pipeline may read at once. */
const MOST = 8
const byPaint = (a: Item, b: Item) =>
  a.object.renderOrder - b.object.renderOrder ||
  a.material.id - b.material.id ||
  a.z - b.z ||
  a.object.id - b.object.id
const byDepth = (a: Item, b: Item) =>
  a.object.renderOrder - b.object.renderOrder || b.z - a.z || a.object.id - b.object.id

/** Lamps of the scene, in the space of the camera. */
class Lamps {
  sun?: T.DirectionalLight
  sky?: T.HemisphereLight
  readonly direction = new T.Vector3()
  readonly colour = new T.Color()
  readonly up = new T.Vector3()
  readonly above = new T.Color()
  readonly below = new T.Color()
  readonly matrices = [new T.Matrix4()]
  clear() {
    this.sun = this.sky = undefined
  }
  place(camera: T.Camera) {
    const { sun, sky } = this
    if (sun) {
      this.direction.setFromMatrixPosition(sun.matrixWorld)
      this.direction
        .sub(spot.setFromMatrixPosition(sun.target.matrixWorld))
        .transformDirection(camera.matrixWorldInverse)
      this.colour.copy(sun.color).multiplyScalar(sun.intensity)
      this.matrices[0] = sun.shadow.matrix
    }
    if (sky) {
      this.up.setFromMatrixPosition(sky.matrixWorld).transformDirection(camera.matrixWorldInverse)
      this.above.copy(sky.color).multiplyScalar(sky.intensity)
      this.below.copy(sky.groundColor).multiplyScalar(sky.intensity)
    }
  }
}

export class Renderer {
  card!: Card
  readonly info = {
    autoReset: true,
    render: { calls: 0, triangles: 0, frame: 0 },
    /** Batches sent although the picture was not finished. */
    splits: 0,
    passes: 0,
    reset() {
      this.render.calls = this.render.triangles = this.splits = this.passes = 0
    },
    programs: [] as Program[],
  }
  capabilities!: { maxTextureSize: number }
  /** Names and times the passes, if somebody wants to know. */
  watch?: Stopwatch
  /** For the clock: what is being drawn. */
  label = ''
  buffers!: Buffers
  textures!: Textures
  private arena!: Arena
  private screen!: GPUCanvasContext
  private readonly lamps = new Lamps()
  private readonly blank = new T.Color(0, 0, 0)
  private paints = new WeakMap<T.Material, Map<number, Paint>>()
  private bundles = new WeakMap<T.BufferGeometry, Bundle>()
  private readonly layouts = new Map<string, Layout>()
  private readonly frames = new Map<string, Frame>()
  private readonly groupLayouts = new Map<
    string,
    { group: GPUBindGroupLayout; pipeline: GPUPipelineLayout; id: number }
  >()
  private nothing!: GPUBuffer
  private exact!: GPUSampler
  private ratio = 1
  private width = 1
  private height = 1

  private order?: GPUCommandEncoder
  private pass?: GPURenderPassEncoder
  private batch = 0
  private stamp = 0
  private target: T.RenderTarget | null = null
  private frame!: Frame
  private wipe = false
  private wiped = new T.Color()
  private wipedAlpha = 0

  // What the pass is set to, to say nothing twice.
  private pipeline?: GPURenderPipeline
  private group?: GPUBindGroup
  private readonly offsets = [-1, -1]
  private readonly bound: (GPUBuffer | null)[] = []
  private index?: GPUBuffer

  // What is being drawn, for the readers of uniforms.
  private camera!: T.Camera
  private fog: T.Fog | null = null
  private readonly places = new WeakMap<T.Object3D, { stamp: number; at: number }>()
  private space = 0
  private readonly solid: T.RenderTarget[] = []

  /** Tests of rules and pages need no picture, and a processor takes
   * minutes to get ready for one. */
  private readonly blind = typeof localStorage !== 'undefined' && !!localStorage.getItem('auenwacht.blind')

  constructor(readonly canvas: HTMLCanvasElement | OffscreenCanvas) {
    this.renew()
  }
  /** Start over on the current card, also after the last one was lost. All
   * shapes and pictures go up again when they are next seen. */
  renew() {
    this.order = this.pass = undefined
    this.card = theCard()
    this.paints = new WeakMap()
    this.bundles = new WeakMap()
    this.groupLayouts.clear()
    this.info.programs.length = 0
    this.batch++
    const { device, screen } = this.card
    this.exact = device.createSampler()
    this.capabilities = { maxTextureSize: device.limits.maxTextureDimension2D }
    this.arena = new Arena(this.card)
    this.buffers = new Buffers(
      this.card,
      () => this.batch,
      () => {
        this.info.splits++
        this.flush()
      }
    )
    this.textures = new Textures(this.card, this.buffers.trash)
    this.nothing = device.createBuffer({ size: 256, usage: GPUBufferUsage.VERTEX })
    this.screen = this.canvas.getContext('webgpu') as GPUCanvasContext
    this.screen.configure({
      device,
      format: screen,
      alphaMode: 'opaque',
      usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.COPY_SRC,
    })
    this.target = null
    this.frame = this.frameOf(null)
  }

  // ------------------------------------------------------------- the screen

  setPixelRatio(ratio: number) {
    this.ratio = ratio
  }
  setSize(w: number, h: number, _style = false) {
    this.width = Math.floor(w * this.ratio)
    this.height = Math.floor(h * this.ratio)
    if (this.canvas.width === this.width && this.canvas.height === this.height) return
    this.flush()
    this.canvas.width = this.width
    this.canvas.height = this.height
  }
  getDrawingBufferSize(into: T.Vector2) {
    return into.set(this.width, this.height)
  }

  // --------------------------------------------------------- passes, batches

  getRenderTarget() {
    return this.target
  }
  setRenderTarget(target: T.RenderTarget | null) {
    if (target === this.target) return
    this.close()
    this.target = target
    this.wipe = false
    this.frame = this.frameOf(target)
  }
  /** Start the current target afresh with this colour. */
  clear(colour?: T.Color, alpha = 0) {
    this.close()
    this.wipe = true
    this.wiped.copy(colour ?? this.blank)
    this.wipedAlpha = alpha
  }
  private frameOf(target: T.RenderTarget | null, beside?: T.RenderTarget): Frame {
    const formats = (o: T.RenderTarget) => o.textures.map(t => this.textures.sheet(o, t).format)
    const colours = [...(target ? formats(target) : [this.card.screen]), ...(beside ? formats(beside) : [])]
    const depth = target && (target.depthBuffer || target.depthTexture) ? this.depthOf(target).format : undefined
    const key = colours.join() + depth + !target
    let f = this.frames.get(key)
    if (!f) this.frames.set(key, (f = { id: this.frames.size, colours, depth, screen: !target }))
    return f
  }
  /** Depth of a target that nobody reads later. */
  private depthOf(target: T.RenderTarget) {
    if (target.depthTexture) return this.textures.sheet(target, target.depthTexture)
    const held = target as T.RenderTarget & { ownDepth?: T.DepthTexture }
    if (!held.ownDepth) {
      held.ownDepth = new T.DepthTexture(1, 1)
      this.solid.push(target)
    }
    return this.textures.sheet(target, held.ownDepth)
  }
  private open(beside?: T.RenderTarget) {
    const { target } = this,
      order = this.orders()
    const load = this.wipe ? 'clear' : 'load'
    const sheets = (o: T.RenderTarget) => o.textures.map(t => this.textures.sheet(o, t).view)
    const views = [
      ...(target ? sheets(target) : [this.screen.getCurrentTexture().createView()]),
      ...(beside ? sheets(beside) : []),
    ]
    const { r, g, b } = this.wiped
    const pass = order.beginRenderPass({
      colorAttachments: views.map(view => ({
        view,
        loadOp: load,
        storeOp: 'store',
        clearValue: [r, g, b, this.wipedAlpha],
      })),
      ...(this.frame.depth
        ? {
            depthStencilAttachment: {
              view: this.depthOf(target!).view,
              depthLoadOp: load,
              // What nobody reads later never has to leave the chip.
              depthStoreOp: target!.depthTexture ? 'store' : 'discard',
              depthClearValue: 1,
            },
          }
        : {}),
      ...this.watch?.stamps(this.label),
    })
    this.wipe = false
    this.info.passes++
    this.pass = pass
    this.pipeline = this.group = this.index = undefined
    this.bound.length = 0
    this.view()
    return pass
  }
  private waiting = false
  private orders() {
    if (!this.waiting) {
      // Whoever forgets to flush still gets the picture before it is shown.
      this.waiting = true
      queueMicrotask(() => {
        this.waiting = false
        this.flush()
      })
    }
    return (this.order ??= this.card.device.createCommandEncoder())
  }
  private view() {
    const { target, pass } = this
    if (!target || !pass) return
    const v = target.viewport
    if (v.z !== target.width || v.w !== target.height || v.x || v.y) pass.setViewport(v.x, v.y, v.z, v.w, 0, 1)
    else pass.setViewport(0, 0, target.width, target.height, 0, 1)
    const s = target.scissor
    if (target.scissorTest) pass.setScissorRect(s.x, s.y, s.z, s.w)
    else pass.setScissorRect(0, 0, target.width, target.height)
  }
  private close() {
    if (this.wipe) this.open()
    this.pass?.end()
    this.pass = undefined
  }
  /** Send everything off. */
  flush() {
    this.close()
    this.batch++
    this.stamp++
    this.space++
    this.arena.send()
    if (this.order) {
      this.watch?.collect(this.order)
      this.card.device.queue.submit([this.order.finish()])
      this.watch?.read()
    }
    this.order = undefined
    this.buffers.sweep()
  }
  /** Resolves when the card has finished all orders so far. */
  finished() {
    this.flush()
    return this.card.device.queue.onSubmittedWorkDone()
  }

  // ------------------------------------------- passes and work of our own

  /** Bind what a kernel reads and writes. */
  private outfit(k: Kernel, reads: T.Texture[], writes: Plate[], stores: Stream[]) {
    const plates = reads.map(t => this.textures.plate(t))
    let key = ''
    for (const p of plates) key += p.id + ' '
    for (const p of writes) key += p.id + ' '
    for (const s of stores) key += s.id + ' '
    return k.group(key, () => [
      ...(k.size ? [{ buffer: this.arena.buffer, size: k.size }] : []),
      ...plates.flatMap((p, i) => (k.reads[i][1] === 'exact' ? [p.view] : [p.view, p.sampler])),
      ...writes.map(p => p.view),
      ...stores.map(s => ({ buffer: s.buffer })),
    ])
  }
  private loose(k: Kernel, values: Values) {
    if (!k.size) return []
    const at = this.arena.take(k.size)
    k.fill(this.arena.floats, this.arena.ints, at, values)
    return [at]
  }
  /** Paint every pixel of `into` with this recipe, and of the target
   * `beside` it in the same go. */
  sweep(recipe: Recipe, into: T.RenderTarget | null, reads: T.Texture[], values: Values, beside?: T.RenderTarget) {
    if (this.card.lost || this.blind) return
    if (this.arena.full) this.flush()
    this.label = recipe.name
    this.setRenderTarget(into)
    this.clear()
    const k = kernelFor(this.card, recipe)
    const frame = beside ? this.frameOf(into, beside) : this.frame
    if (this.waits && !k.ready(frame)) return void this.waits.push(k.prepare(frame))
    const group = this.outfit(k, reads, [], []),
      offsets = this.loose(k, values)
    const pass = this.open(beside)
    pass.setPipeline(k.pipeline(frame))
    pass.setBindGroup(0, group, offsets)
    pass.draw(3)
    this.pipeline = this.group = undefined
    // Nothing else fits a pass with company.
    if (beside) this.close()
    this.info.render.calls++
  }
  /** Let `x` × `y` groups work through this recipe. */
  compute(
    recipe: Recipe,
    x: number,
    y: number,
    reads: T.Texture[],
    values: Values,
    writes: T.RenderTarget[] = [],
    notes: T.BufferAttribute[] = []
  ) {
    if (this.card.lost || this.blind) return
    if (this.arena.full) this.flush()
    // New contents first: they may have to send off what is written.
    const stores = notes.map(a => this.buffers.stream(a, 'notes'))
    const k = kernelFor(this.card, recipe)
    if (this.waits && !k.ready()) return void this.waits.push(k.prepare())
    this.close()
    const order = this.orders()
    const sheets = writes.flatMap(t => t.textures.map(own => this.textures.sheet(t, own)))
    const group = this.outfit(k, reads, sheets, stores),
      offsets = this.loose(k, values)
    const pass = order.beginComputePass(this.watch?.stamps(recipe.name))
    pass.setPipeline(k.computing)
    pass.setBindGroup(0, group, offsets)
    pass.dispatchWorkgroups(x, y)
    pass.end()
    for (const s of stores) s.used = this.batch
    this.info.passes++
  }

  // -------------------------------------------------------------- materials

  private traits(o: Mesh, g: T.BufferGeometry, m: T.Material) {
    const p = m as T.MeshLambertMaterial
    let t = this.setting
    if (o.isInstancedMesh) {
      t |= Trait.Instanced
      if (o.instanceColor) t |= Trait.Tinted
    }
    const { normal, color } = g.attributes
    if (normal) t |= Trait.Normals
    if (color && color.itemSize === 4 && p.vertexColors) t |= Trait.Alpha
    if (p.map) t |= Trait.Map
    if (p.alphaMap) t |= Trait.AlphaMap
    return t
  }
  private setting = 0
  private paint(m: T.Material, traits: number): Paint {
    let all = this.paints.get(m)
    if (!all) {
      this.paints.set(m, (all = new Map()))
      m.addEventListener('dispose', this.forget)
    }
    let p = all.get(traits)
    if (!p || p.version !== m.version) {
      const { program, uniforms } = programFor(this.card, m, traits)
      const known = this.info.programs
      if (!known.includes(program)) known.push(program)
      p = {
        material: m,
        version: m.version,
        program,
        slots: program.text.fields.flatMap(f => {
          if (f.name.startsWith('hole')) return []
          const read = this.reader(f.name, m, uniforms)
          return [{ at: f.at / 4, read, write: lampWriters[f.name] ?? writer(f) }]
        }),
        sheets: program.text.sheets.map(s => ({
          name: s.name,
          shadow: s.kind.endsWith('Shadow'),
          read: this.reader(s.name, m, uniforms) as Bound['read'],
        })),
        stamp: -1,
        at: 0,
        state: stateOf(m),
        binding: undefined as unknown as Binding,
        bindings: new Map(),
        layouts: new WeakMap(),
      }
      all.set(traits, p)
    }
    return p
  }
  private readonly forget = (event: { target: T.Material }) => {
    event.target.removeEventListener('dispose', this.forget)
    this.paints.delete(event.target)
  }
  /** Where the value of a uniform comes from. */
  private reader(name: string, material: T.Material, uniforms: Record<string, T.IUniform>): Read {
    const own = uniforms[name]
    // The entry itself may be swapped, so look it up again every time.
    if (own) return () => uniforms[name].value
    const m = material as T.MeshLambertMaterial,
      { lamps } = this
    const tint = new T.Color()
    const turned = (map: 'map' | 'alphaMap' | 'emissiveMap' | 'normalMap') => () => {
      const t = m[map]!
      if (t.matrixAutoUpdate) t.updateMatrix()
      return t.matrix
    }
    const reads: Record<string, Read> = {
      projectionMatrix: () => this.camera.projectionMatrix,
      viewMatrix: () => this.camera.matrixWorldInverse,
      cameraPosition: () => spot.setFromMatrixPosition(this.camera.matrixWorld),
      isOrthographic: () => !!(this.camera as T.OrthographicCamera).isOrthographicCamera,
      fogColor: () => this.fog!.color,
      fogNear: () => this.fog!.near,
      fogFar: () => this.fog!.far,
      diffuse: () => m.color,
      opacity: () => m.opacity,
      emissive: () => tint.copy(m.emissive).multiplyScalar(m.emissiveIntensity),
      alphaTest: () => m.alphaTest,
      normalScale: () => m.normalScale,
      map: () => m.map,
      alphaMap: () => m.alphaMap,
      emissiveMap: () => m.emissiveMap,
      normalMap: () => m.normalMap,
      mapTransform: turned('map'),
      alphaMapTransform: turned('alphaMap'),
      emissiveMapTransform: turned('emissiveMap'),
      normalMapTransform: turned('normalMap'),
      ambientLightColor: () => black,
      directionalLights: () => lamps,
      hemisphereLights: () => lamps,
      directionalLightShadows: () => lamps.sun!.shadow,
      directionalShadowMatrix: () => lamps.matrices,
      directionalShadowMap: () => lamps.sun?.shadow.map?.depthTexture,
    }
    const read = reads[name]
    // Named but never set: nothing, as everywhere.
    return read ?? (() => undefined)
  }
  /** Fill in the values of a material for this pass and find its bindings. */
  private fill(p: Paint) {
    p.stamp = this.stamp
    p.state = stateOf(p.material)
    const { floats, ints } = this.arena
    const at = p.program.text.size ? this.arena.take(p.program.text.size) : 0
    p.at = at
    const word = at / 4
    floats.fill(0, word, word + p.program.text.size / 4)
    for (const s of p.slots) {
      const v = s.read()
      if (v !== null && v !== undefined) s.write(floats, ints, word + s.at, v as never)
    }
    let key = ''
    const plates: Plate[] = []
    for (const s of p.sheets) {
      const t = s.read()
      let plate = t ? this.textures.plate(t) : s.shadow ? this.textures.far : this.textures.white
      if (s.shadow && plate.sample !== 'depth') plate = this.textures.far
      plates.push(plate)
      key += plate.id + ' '
    }
    let b = p.bindings.get(key)
    if (!b) {
      // Pictures come and go; keep the last few combinations.
      if (p.bindings.size > 7) p.bindings.delete(p.bindings.keys().next().value!)
      p.bindings.set(key, (b = this.bind(p, plates)))
    }
    p.binding = b
  }
  private groupLayout(p: Paint, plates: Plate[]) {
    const { sheets } = p.program.text
    const uses = plates.map((plate, i) => {
      const shadow = p.sheets[i].shadow
      return shadow ? 'depth' : plate.format.startsWith('depth') ? 'unfilterable-float' : plate.sample
    })
    const key = sheets.map((s, i) => s.stages + uses[i]).join()
    let l = this.groupLayouts.get(key)
    if (!l) {
      const { device } = this.card
      const values = (binding: number): GPUBindGroupLayoutEntry => ({
        binding,
        visibility: GPUShaderStage.VERTEX | GPUShaderStage.FRAGMENT,
        buffer: { type: 'uniform', hasDynamicOffset: true },
      })
      const group = device.createBindGroupLayout({
        entries: [
          values(0),
          values(1),
          ...sheets.flatMap((s, i): GPUBindGroupLayoutEntry[] => [
            { binding: s.slot, visibility: s.stages, texture: { sampleType: uses[i] } },
            {
              binding: s.slot + 1,
              visibility: s.stages,
              sampler: {
                type: p.sheets[i].shadow ? 'comparison' : uses[i] === 'float' ? 'filtering' : 'non-filtering',
              },
            },
          ]),
        ],
      })
      l = { group, pipeline: device.createPipelineLayout({ bindGroupLayouts: [group] }), id: this.groupLayouts.size }
      this.groupLayouts.set(key, l)
    }
    return { ...l, uses }
  }
  private bind(p: Paint, plates: Plate[]): Binding {
    const { sheets, size, object_size } = p.program.text
    const { group: layout, pipeline, id, uses } = this.groupLayout(p, plates)
    const { buffer } = this.arena
    const group = this.card.device.createBindGroup({
      layout,
      entries: [
        { binding: 0, resource: { buffer, size: Math.max(256, size) } },
        { binding: 1, resource: { buffer, size: Math.max(256, object_size) } },
        ...sheets.flatMap((s, i): GPUBindGroupEntry[] => [
          { binding: s.slot, resource: plates[i].view },
          {
            binding: s.slot + 1,
            // Depth read as plain numbers cannot be compared or smoothed.
            resource: uses[i] === 'unfilterable-float' ? this.exact : plates[i].sampler,
          },
        ]),
      ],
    })
    return { group, layout: pipeline, id }
  }
  // ---------------------------------------------------------------- shapes

  private source(o: Mesh, g: T.BufferGeometry, name: string) {
    if (name === 'instanceMatrix') return o.instanceMatrix as T.BufferAttribute | undefined
    if (name === 'instanceColor') return o.instanceColor as T.BufferAttribute | null | undefined
    return g.attributes[name] as T.BufferAttribute | undefined
  }
  /** Decide once how a shape feeds a program. */
  private wire(p: Paint, o: Mesh, g: T.BufferGeometry): Wires {
    const { inputs } = p.program.text
    const groups = new Map<string, { slot: number; offset: number; format: GPUVertexFormat }[]>()
    for (const i of inputs) {
      const column = /^(.*)_([0-3])$/.exec(i.name)
      const name = column ? column[1] : i.name
      const list = groups.get(name) ?? groups.set(name, []).get(name)!
      list.push({ slot: i.slot, offset: column ? 16 * +column[2] : 0, format: 'float32x4' })
    }
    const single = [...groups.keys()]
    const bundled =
      single.length > MOST
        ? single.filter(n => {
            const a = g.attributes[n] as T.InstancedBufferAttribute | undefined
            return a && !a.isInstancedBufferAttribute
          })
        : []
    const names: (string | null)[] = single.filter(n => !bundled.includes(n))
    const buffers: GPUVertexBufferLayout[] = names.map(n => {
      const a = this.source(o, g, n!),
        parts = groups.get(n!)!
      // An attribute the shape does not have reads as nothing.
      if (!a)
        return {
          arrayStride: 0,
          attributes: parts.map(e => ({ shaderLocation: e.slot, offset: 0, format: 'float32x4' as const })),
        }
      const s = this.buffers.stream(a, n!)
      return {
        arrayStride: s.stride,
        stepMode: (a as T.InstancedBufferAttribute).isInstancedBufferAttribute ? 'instance' : 'vertex',
        attributes: parts.map(e => ({
          shaderLocation: e.slot,
          offset: e.offset,
          format: parts.length > 1 ? e.format : s.format,
        })),
      }
    })
    if (bundled.length) {
      const b = this.bundle(g, bundled)
      names.push(null)
      buffers.push({
        arrayStride: b.stream.stride,
        attributes: bundled.map(n => ({
          shaderLocation: groups.get(n)![0].slot,
          offset: b.at.get(n)!.offset,
          format: b.at.get(n)!.format,
        })),
      })
    }
    const key = JSON.stringify(buffers)
    let layout = this.layouts.get(key)
    if (!layout) this.layouts.set(key, (layout = { id: this.layouts.size, buffers }))
    if (!this.shapes.has(g)) {
      this.shapes.add(g)
      g.addEventListener('dispose', this.release)
    }
    return { layout, names, bundled }
  }
  private readonly shapes = new WeakSet<T.BufferGeometry>()
  private bundle(g: T.BufferGeometry, names: string[]) {
    const old = this.bundles.get(g),
      next = this.buffers.bundle(g, names, old)
    if (next !== old) this.bundles.set(g, next)
    return next
  }
  private readonly release = (event: { target: T.BufferGeometry }) => {
    const g = event.target
    g.removeEventListener('dispose', this.release)
    this.shapes.delete(g)
    this.buffers.drop(g.index)
    this.buffers.drop(g.indirect as unknown as T.BufferAttribute)
    for (const a of Object.values(g.attributes)) this.buffers.drop(a as T.BufferAttribute)
    const b = this.bundles.get(g)
    if (b) this.buffers.trash.push(b.stream.buffer)
    this.bundles.delete(g)
  }
  private readonly releaseCrowd = (event: { target: T.InstancedMesh }) => {
    const m = event.target
    m.removeEventListener('dispose', this.releaseCrowd)
    this.crowds.delete(m)
    this.buffers.drop(m.instanceMatrix)
    this.buffers.drop(m.instanceColor)
  }
  private readonly crowds = new WeakSet<T.Object3D>()

  // ----------------------------------------------------------------- a draw

  /** Matrices of an object as this camera sees it. */
  private place(o: Mesh) {
    let p = this.places.get(o)
    if (!p) this.places.set(o, (p = { stamp: -1, at: 0 }))
    if (p.stamp === this.space) return p.at
    p.stamp = this.space
    p.at = this.arena.take(256)
    return p.at
  }
  private draw(o: Mesh, g: T.BufferGeometry, m: T.Material, group: T.GeometryGroup | null) {
    if (this.blind) return
    if (this.arena.full) this.flush()
    const instanced = o.isInstancedMesh,
      many = g as T.InstancedBufferGeometry
    const instances = instanced ? o.count! : many.isInstancedBufferGeometry ? Math.min(many.instanceCount, 1e9) : 1
    const tally = many.indirect as unknown as Tally | null
    if (!instances) return
    const { index } = g,
      range = g.drawRange
    const all = index ? index.count : (g.attributes.position?.count ?? 0)
    let first = range.start,
      last = range.start + range.count
    if (group) {
      first = Math.max(first, group.start)
      last = Math.min(last, group.start + group.count)
    }
    last = Math.min(last, all)
    const count = last - first
    if (!(count > 0)) return
    if (instanced && !this.crowds.has(o)) {
      this.crowds.add(o)
      ;(o as unknown as T.InstancedMesh).addEventListener('dispose', this.releaseCrowd)
    }

    const p = this.paint(m, this.traits(o, g, m))
    if (p.stamp !== this.stamp) this.fill(p)
    let wires = p.layouts.get(g)
    if (!wires) p.layouts.set(g, (wires = this.wire(p, o, g)))
    // New vertices first: they may have to send off what is written.
    const streams = wires.names.map(n =>
      n === null
        ? this.bundle(g, wires.bundled).stream
        : ((a = this.source(o, g, n)) => (a ? this.buffers.stream(a, n) : null))()
    )
    const list = index ? this.buffers.stream(index, 'index') : null
    if (p.stamp !== this.stamp) this.fill(p)

    const turned = o.matrixWorld.determinant() < 0,
      { program, binding, state } = p
    const wait = this.waits && program.prepare(wires.layout, this.frame, binding.layout, binding.id, state, turned)
    if (wait) return void this.waits!.push(wait)
    const pass = this.pass ?? this.open()
    const pipeline = program.pipeline(wires.layout, this.frame, binding.layout, binding.id, state, turned)
    if (pipeline !== this.pipeline) pass.setPipeline((this.pipeline = pipeline))
    const { object } = p.program.text
    let at = 0
    if (object.length) {
      at = this.place(o)
      this.matrices(o, at / 4, object)
    }
    if (this.group !== p.binding.group || this.offsets[0] !== p.at || this.offsets[1] !== at) {
      this.group = p.binding.group
      this.offsets[0] = p.at
      this.offsets[1] = at
      pass.setBindGroup(0, p.binding.group, this.offsets)
    }
    streams.forEach((s, i) => {
      const buffer = s ? s.buffer : this.nothing
      if (s) s.used = this.batch
      if (this.bound[i] !== buffer) pass.setVertexBuffer(i, (this.bound[i] = buffer))
    })
    if (list) {
      list.used = this.batch
      if (this.index !== list.buffer)
        pass.setIndexBuffer((this.index = list.buffer), index!.array instanceof Uint32Array ? 'uint32' : 'uint16')
      if (tally) {
        const s = this.buffers.stream(tally, 'tally')
        s.used = this.batch
        pass.drawIndexedIndirect(s.buffer, 0)
      } else pass.drawIndexed(count, instances, first)
    } else pass.draw(count, instances, first)
    this.info.render.calls++
    this.info.render.triangles += (count / 3) * instances
  }
  private matrices(o: Mesh, word: number, fields: Program['text']['object']) {
    const { floats, ints } = this.arena
    for (const f of fields) {
      const at = word + f.at / 4
      switch (f.name) {
        case 'modelMatrix':
          floats.set(o.matrixWorld.elements, at)
          break
        case 'modelViewMatrix':
          floats.set(matrix.multiplyMatrices(this.camera.matrixWorldInverse, o.matrixWorld).elements, at)
          break
        case 'normalMatrix': {
          const e = normal.getNormalMatrix(
            matrix.multiplyMatrices(this.camera.matrixWorldInverse, o.matrixWorld)
          ).elements
          for (let c = 0; c < 3; c++) for (let r = 0; r < 3; r++) floats[at + 4 * c + r] = e[3 * c + r]
          break
        }
        case 'receiveShadow':
          ints[at] = o.receiveShadow ? 1 : 0
      }
    }
  }

  // --------------------------------------------------------------- a scene

  private readonly opaque: Item[] = []
  private readonly clear_: Item[] = []
  private readonly pool: Item[] = []
  private pooled = 0
  private push(o: Mesh, g: T.BufferGeometry, m: T.Material, group: T.GeometryGroup | null, z: number) {
    const item = (this.pool[this.pooled++] ??= {} as Item)
    item.object = o
    item.geometry = g
    item.material = m
    item.group = group
    item.z = z
    ;(m.transparent ? this.clear_ : this.opaque).push(item)
  }
  private collect(o: T.Object3D, layers: T.Layers, override: T.Material | null) {
    if (!o.visible) return
    if (o.layers.test(layers)) {
      const m = o as Mesh
      if (m.isMesh) {
        const g = m.geometry,
          own = m as { boundingSphere?: T.Sphere | null; computeBoundingSphere?: () => void }
        if (own.boundingSphere === null) own.computeBoundingSphere!()
        else if (own.boundingSphere === undefined && g.boundingSphere === null) g.computeBoundingSphere()
        sphere.copy((own.boundingSphere ?? g.boundingSphere)!).applyMatrix4(m.matrixWorld)
        if (!m.frustumCulled || frustum.intersectsSphere(sphere)) {
          const paint = m.material,
            { x, y, z: deep } = sphere.center,
            e = matrixAll.elements
          const z = e[2] * x + e[6] * y + e[10] * deep + e[14]
          if (Array.isArray(paint)) {
            for (const group of g.groups) {
              const own = paint[group.materialIndex ?? 0]
              if (own?.visible) this.push(m, g, override ?? own, group, z)
            }
          } else if (paint.visible) this.push(m, g, override ?? paint, null, z)
        }
      } else if ((o as T.Light).isLight) {
        if ((o as T.DirectionalLight).isDirectionalLight) this.lamps.sun = o as T.DirectionalLight
        else if ((o as T.HemisphereLight).isHemisphereLight) this.lamps.sky = o as T.HemisphereLight
      }
    }
    for (const child of o.children) this.collect(child, layers, override)
  }
  render(scene: T.Object3D, camera: T.Camera) {
    if (this.card.lost) return
    const s = scene as T.Scene
    if (this.info.autoReset) this.info.reset()
    if (scene.matrixWorldAutoUpdate) scene.updateMatrixWorld()
    if (camera.parent === null && camera.matrixWorldAutoUpdate) camera.updateMatrixWorld()
    s.onBeforeRender?.(undefined as never, s, camera, undefined as never, undefined as never, undefined as never)
    matrixAll.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse)
    frustum.setFromProjectionMatrix(matrixAll, camera.coordinateSystem)
    const { opaque, clear_, lamps } = this
    opaque.length = clear_.length = this.pooled = 0
    lamps.clear()
    this.collect(scene, camera.layers, s.overrideMaterial ?? null)
    opaque.sort(byPaint)
    clear_.sort(byDepth)
    this.look(camera, (s.fog as T.Fog) ?? null)
    if (this.pass) this.view()
    for (const list of [opaque, clear_])
      for (const { object, geometry, material, group } of list) {
        object.onBeforeRender(undefined as never, s, camera, geometry, material, group as never)
        this.draw(object, geometry, material, group)
        object.onAfterRender(undefined as never, s, camera, geometry, material, group as never)
      }
    this.info.render.frame++
  }
  /** See the world through this camera from now on. */
  private look(camera: T.Camera, fog: T.Fog | null) {
    this.camera = camera
    this.fog = fog
    this.stamp++
    this.space++
    this.lamps.place(camera)
    this.setting = (fog ? Trait.Fog : 0) | (this.lamps.sun?.castShadow ? Trait.Shadow : 0)
  }

  // -------------------------------------------------------------- the shadow

  private readonly shades = new Map<T.Side, T.MeshDepthMaterial>()
  private readonly cutouts = new WeakMap<T.Material, T.MeshDepthMaterial>()
  /** What the sun sees of a paint: the backs of closed bodies, which hides
   * the grain of the map, and the holes in leaves. */
  private shade(o: Mesh, m: T.Material): T.Material {
    const p = m as T.MeshLambertMaterial
    const side =
      m.shadowSide ?? (m.side === T.FrontSide ? T.BackSide : m.side === T.BackSide ? T.FrontSide : T.DoubleSide)
    let d = o.customDepthMaterial as T.MeshDepthMaterial | undefined
    if (!d && m.alphaTest > 0 && (p.map || p.alphaMap)) {
      d = this.cutouts.get(m)
      if (!d) this.cutouts.set(m, (d = new T.MeshDepthMaterial()))
    }
    if (d) {
      d.side = side
      d.map = p.map
      d.alphaMap = p.alphaMap
      d.alphaTest = m.alphaTest
      return d
    }
    d = this.shades.get(side)
    if (!d) this.shades.set(side, (d = new T.MeshDepthMaterial({ side })))
    return d
  }
  /** Draw these casters into a map, seen by the sun's camera. */
  cast(
    list: readonly T.Object3D[],
    sun: T.Camera,
    bounds: T.Frustum,
    map: T.RenderTarget,
    fresh: boolean,
    eye: T.Camera
  ) {
    this.setRenderTarget(map)
    if (fresh) this.clear()
    this.look(sun, null)
    this.setting = 0
    for (const thing of list) {
      const o = thing as Mesh,
        g = o.geometry
      if (o.frustumCulled && !bounds.intersectsObject(o)) continue
      o.onBeforeShadow(undefined as never, o as never, eye, sun, g, undefined as never, undefined as never)
      if (Array.isArray(o.material)) {
        for (const group of g.groups) {
          const m = o.material[group.materialIndex ?? 0]
          if (m?.visible) this.draw(o, g, this.shade(o, m), group)
        }
      } else if (o.material.visible) this.draw(o, g, this.shade(o, o.material), null)
      o.onAfterShadow(undefined as never, o as never, eye, sun, g, undefined as never, undefined as never)
    }
  }
  /** Copy the depth of one map into another of the same size. */
  copyDepth(from: T.RenderTarget, to: T.RenderTarget) {
    this.close()
    const a = this.textures.sheet(from, from.depthTexture!),
      b = this.textures.sheet(to, to.depthTexture!)
    this.orders().copyTextureToTexture({ texture: a.texture }, { texture: b.texture }, [from.width, from.height])
  }

  // ------------------------------------------------------- ahead of its time

  /** Build everything these objects need for the current target, in the
   * background. Also what is hidden now. */
  compileAsync(scene: T.Object3D, camera: T.Camera, from: T.Object3D = scene): Promise<void> {
    const waits: (Promise<void> | undefined)[] = []
    this.lamps.clear()
    from.traverseVisible(o => {
      if ((o as T.DirectionalLight).isDirectionalLight) this.lamps.sun = o as T.DirectionalLight
      else if ((o as T.HemisphereLight).isHemisphereLight) this.lamps.sky = o as T.HemisphereLight
    })
    this.look(camera, ((from as T.Scene).fog as T.Fog) ?? null)
    scene.traverse(o => {
      const m = o as Mesh
      if (!m.isMesh) return
      for (const paint of Array.isArray(m.material) ? m.material : [m.material]) waits.push(this.ready(m, paint))
    })
    return Promise.all(waits).then(() => {})
  }
  private ready(o: Mesh, m: T.Material) {
    if (this.blind) return
    if (this.arena.full) this.flush()
    const g = o.geometry
    if (!g.attributes.position) return
    const p = this.paint(m, this.traits(o, g, m))
    if (p.stamp !== this.stamp) this.fill(p)
    let wires = p.layouts.get(g)
    if (!wires) p.layouts.set(g, (wires = this.wire(p, o, g)))
    return p.program.prepare(
      wires.layout,
      this.frame,
      p.binding.layout,
      p.binding.id,
      p.state,
      o.matrixWorld.determinant() < 0
    )
  }
  private waits?: Promise<void>[]
  /** Go through the motions of `work` without painting what is not built
   * yet. Resolves when everything it touched is ready. */
  rehearse(work: () => void): Promise<void> {
    const waits: Promise<void>[] = (this.waits = [])
    try {
      work()
    } finally {
      this.flush()
      this.waits = undefined
    }
    return Promise.all(waits).then(() => {})
  }
  initTexture(t: T.Texture) {
    this.textures.plate(t)
  }
  /** Read a target of one byte per channel back, without a stall. */
  async read(target: T.RenderTarget, into: Uint8Array) {
    const { width: w, height: h } = target,
      { device } = this.card
    const row = Math.ceil((w * 4) / 256) * 256
    const buffer = device.createBuffer({ size: row * h, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ })
    this.close()
    this.orders().copyTextureToBuffer(
      { texture: this.textures.sheet(target, target.texture).texture },
      { buffer, bytesPerRow: row },
      [w, h]
    )
    this.flush()
    await buffer.mapAsync(GPUMapMode.READ)
    const all = new Uint8Array(buffer.getMappedRange())
    for (let y = 0; y < h; y++) into.set(all.subarray(y * row, y * row + w * 4), y * w * 4)
    buffer.destroy()
  }
  /** Free everything that belongs to this renderer alone. */
  dispose() {
    this.flush()
    for (const target of this.solid) {
      const held = target as T.RenderTarget & { ownDepth?: T.DepthTexture }
      this.textures.drop(held.ownDepth)
      held.ownDepth = undefined
    }
    this.textures.drop(null)
    this.watch?.dispose()
    this.nothing.destroy()
    this.arena.buffer.destroy()
    for (const d of this.shades.values()) d.dispose()
    this.buffers.sweep()
  }
}
const matrixAll = new T.Matrix4(),
  black = new T.Color(0, 0, 0)

/** The lamps are structs, written member by member. */
const lampWriters: Record<string, Write> = {
  directionalLights: ((f, _, at, l: Lamps) => {
    f[at] = l.direction.x
    f[at + 1] = l.direction.y
    f[at + 2] = l.direction.z
    f[at + 4] = l.colour.r
    f[at + 5] = l.colour.g
    f[at + 6] = l.colour.b
  }) as Write,
  hemisphereLights: ((f, _, at, l: Lamps) => {
    f[at] = l.up.x
    f[at + 1] = l.up.y
    f[at + 2] = l.up.z
    f[at + 4] = l.above.r
    f[at + 5] = l.above.g
    f[at + 6] = l.above.b
    f[at + 8] = l.below.r
    f[at + 9] = l.below.g
    f[at + 10] = l.below.b
  }) as Write,
  directionalLightShadows: ((f, _, at, s: T.DirectionalLightShadow) => {
    f[at] = s.intensity
    f[at + 1] = s.bias
    f[at + 2] = s.normalBias
    f[at + 3] = s.radius
    f[at + 4] = s.mapSize.x
    f[at + 5] = s.mapSize.y
  }) as Write,
}
export type { Stream }
