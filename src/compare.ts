import * as T from 'three'
import type { World } from './world/world'
import { eyeLayer, sunLayer } from './world/visibility'

/** WebGL 2 against WebGPU with the town of the game: the same triangles,
 * the same number of draws and the same light, once through each door.
 * Everything here is written by hand, so neither side pays for a library. */

const W = 1920,
  H = 1080,
  SHADOW = 2048,
  FRAMES = 40

interface Draw {
  /** Into the shared buffers, in vertices, indices and instances. */
  base: number
  first: number
  count: number
  instance: number
  instances: number
  matrix: Float32Array
}
interface Stage {
  vertices: Float32Array
  indices: Uint32Array
  instances: Float32Array
  eye: Draw[]
  sun: Draw[]
  view: Float32Array
  light: Float32Array
  triangles: number
}
export interface Row {
  name: string
  /** Milliseconds of the program for one picture. */
  cpu: number
  /** Milliseconds from the first order to the finished picture. */
  whole: number
}

function collect(world: World): Stage {
  const known = new Map<string, { base: number; first: number; count: number }>()
  const vertices: number[][] = [],
    indices: Uint32Array[] = [],
    matrices: Float32Array[] = []
  let v = 0,
    n = 0,
    m = 0,
    triangles = 0
  const eye: Draw[] = [],
    sun: Draw[] = []
  const visit = (o: T.Object3D) => {
    if (!o.visible) return
    const mesh = o as T.InstancedMesh,
      g = mesh.geometry as T.InstancedBufferGeometry | undefined,
      paint = mesh.material as T.Material
    const seen = o.layers.isEnabled(0) || o.layers.isEnabled(eyeLayer),
      cast = o.castShadow && (o.layers.isEnabled(sunLayer) || o.layers.isEnabled(0))
    const plain = mesh.isMesh && g?.attributes.position && !g.isInstancedBufferGeometry && !Array.isArray(paint)
    if (plain && (seen || cast) && !(paint as T.ShaderMaterial).isShaderMaterial) {
      const p = g!.attributes.position,
        normal = g!.attributes.normal,
        total = g!.index?.count ?? p.count,
        from = g!.drawRange.start,
        count = Math.min(total - from, g!.drawRange.count)
      const key = g!.uuid + ':' + from + ':' + count
      let part = known.get(key)
      if (!part && count > 0) {
        const data: number[] = new Array(p.count * 6)
        for (let i = 0; i < p.count; i++) {
          data[i * 6] = p.getX(i)
          data[i * 6 + 1] = p.getY(i)
          data[i * 6 + 2] = p.getZ(i)
          data[i * 6 + 3] = normal?.getX(i) ?? 0
          data[i * 6 + 4] = normal?.getY(i) ?? 1
          data[i * 6 + 5] = normal?.getZ(i) ?? 0
        }
        const list = new Uint32Array(count)
        for (let i = 0; i < count; i++) list[i] = g!.index ? g!.index.getX(from + i) : from + i
        vertices.push(data)
        indices.push(list)
        part = { base: v, first: n, count }
        v += p.count
        n += count
        known.set(key, part)
      }
      const instances = mesh.isInstancedMesh ? mesh.count : 1
      if (part && instances > 0) {
        const all = new Float32Array(instances * 16)
        if (mesh.isInstancedMesh) all.set((mesh.instanceMatrix.array as Float32Array).subarray(0, instances * 16))
        else new T.Matrix4().toArray(all)
        matrices.push(all)
        const draw = { ...part, instance: m, instances, matrix: new Float32Array(mesh.matrixWorld.elements) }
        m += instances
        if (seen) eye.push(draw)
        if (cast) sun.push(draw)
        triangles += ((seen ? 1 : 0) + (cast ? 1 : 0)) * (part.count / 3) * instances
      }
    }
    for (const child of o.children) visit(child)
  }
  visit(world.scene)
  const flat = new Float32Array(v * 6)
  let at = 0
  for (const part of vertices) {
    flat.set(part, at)
    at += part.length
  }
  const join = <A extends Float32Array | Uint32Array>(into: A, parts: A[]) => {
    let at = 0
    for (const part of parts) {
      into.set(part, at)
      at += part.length
    }
    return into
  }
  const camera = world.camera,
    view = new T.Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse)
  const c = world.goal,
    lamp = new T.OrthographicCamera(-45, 45, 45, -45, 1, 160)
  lamp.position.set(c.x + 40, 70, c.z + 30)
  lamp.lookAt(c.x, 0, c.z)
  lamp.updateMatrixWorld()
  const light = new T.Matrix4().multiplyMatrices(lamp.projectionMatrix, lamp.matrixWorldInverse)
  return {
    vertices: flat,
    indices: join(new Uint32Array(n), indices),
    instances: join(new Float32Array(m * 16), matrices),
    eye,
    sun,
    view: new Float32Array(view.elements),
    light: new Float32Array(light.elements),
    triangles,
  }
}

const pause = () => new Promise(resolve => setTimeout(resolve, 60))
async function timed(name: string, frame: (i: number) => void, finished: () => unknown): Promise<Row> {
  for (let i = 0; i < 6; i++) frame(i)
  await finished()
  let best = Infinity,
    cpu = Infinity
  for (let turn = 0; turn < 3; turn++) {
    const start = performance.now()
    for (let i = 0; i < FRAMES; i++) frame(i)
    const sent = performance.now()
    await finished()
    best = Math.min(best, (performance.now() - start) / FRAMES)
    cpu = Math.min(cpu, (sent - start) / FRAMES)
    await pause()
  }
  return { name, cpu, whole: best }
}

const flakes = 3400,
  many = 60000

async function old(s: Stage, rows: Row[]) {
  const canvas = document.createElement('canvas'),
    gl = canvas.getContext('webgl2', { antialias: false, powerPreference: 'high-performance' })
  if (!gl) return
  gl.getExtension('EXT_color_buffer_float')
  const build = (vertex: string, fragment: string) => {
    const p = gl.createProgram()
    for (const [type, text] of [
      [gl.VERTEX_SHADER, vertex],
      [gl.FRAGMENT_SHADER, fragment],
    ] as const) {
      const shader = gl.createShader(type)!
      gl.shaderSource(shader, '#version 300 es\nprecision highp float;precision highp sampler2DShadow;\n' + text)
      gl.compileShader(shader)
      gl.attachShader(p, shader)
    }
    gl.linkProgram(p)
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw Error(gl.getProgramInfoLog(p) ?? 'program')
    return p
  }
  const inputs = `layout(location=0) in vec3 p;layout(location=1) in vec3 n;layout(location=2) in mat4 m;uniform mat4 view,model;`
  const dark = build(inputs + 'void main(){gl_Position=view*model*m*vec4(p,1.);}', 'void main(){}')
  const paint = build(
    inputs +
      'uniform mat4 light;out vec3 N;out vec4 L;void main(){vec4 w=model*m*vec4(p,1.);N=mat3(model)*mat3(m)*n;L=light*w;gl_Position=view*w;}',
    `in vec3 N;in vec4 L;uniform sampler2DShadow map;out vec4 c;
     void main(){vec3 q=L.xyz*.5+.5;q.z-=.002;float s=0.;
     for(int i=0;i<4;i++)s+=texture(map,q+vec3(vec2(i&1,i>>1)-.5,0.)/${SHADOW}.);
     vec3 u=normalize(N);float d=max(0.,dot(u,vec3(.46,.8,.35)));
     c=vec4(vec3(.7,.6,.45)*(d*s*.25*1.6+.3+.2*u.y),1.);}`
  )
  const buffer = (target: number, data: ArrayBufferView) => {
    const b = gl.createBuffer()
    gl.bindBuffer(target, b)
    gl.bufferData(target, data, gl.STATIC_DRAW)
    return b
  }
  const vb = buffer(gl.ARRAY_BUFFER, s.vertices),
    mb = buffer(gl.ARRAY_BUFFER, s.instances)
  gl.bindVertexArray(null)
  const ib = buffer(gl.ELEMENT_ARRAY_BUFFER, s.indices)
  const prepare = (list: Draw[]) =>
    list.map(d => {
      const vao = gl.createVertexArray()
      gl.bindVertexArray(vao)
      gl.bindBuffer(gl.ARRAY_BUFFER, vb)
      gl.enableVertexAttribArray(0)
      gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 24, d.base * 24)
      gl.enableVertexAttribArray(1)
      gl.vertexAttribPointer(1, 3, gl.FLOAT, false, 24, d.base * 24 + 12)
      gl.bindBuffer(gl.ARRAY_BUFFER, mb)
      for (let i = 0; i < 4; i++) {
        gl.enableVertexAttribArray(2 + i)
        gl.vertexAttribPointer(2 + i, 4, gl.FLOAT, false, 64, d.instance * 64 + i * 16)
        gl.vertexAttribDivisor(2 + i, 1)
      }
      gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, ib)
      return { d, vao }
    })
  const eye = prepare(s.eye),
    sun = prepare(s.sun)
  const texture = (format: number, w: number, h: number) => {
    const t = gl.createTexture()
    gl.bindTexture(gl.TEXTURE_2D, t)
    gl.texStorage2D(gl.TEXTURE_2D, 1, format, w, h)
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST)
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST)
    return t
  }
  const map = texture(gl.DEPTH_COMPONENT32F, SHADOW, SHADOW)
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE)
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_FUNC, gl.LEQUAL)
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR)
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR)
  const shade = gl.createFramebuffer()
  gl.bindFramebuffer(gl.FRAMEBUFFER, shade)
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, map, 0)
  const colour = texture(gl.RGBA16F, W, H),
    depth = texture(gl.DEPTH_COMPONENT32F, W, H),
    picture = gl.createFramebuffer()
  gl.bindFramebuffer(gl.FRAMEBUFFER, picture)
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, colour, 0)
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, depth, 0)
  gl.enable(gl.DEPTH_TEST)
  const where = (p: WebGLProgram, name: string) => gl.getUniformLocation(p, name)
  const at = {
      dark: [where(dark, 'view'), where(dark, 'model')],
      paint: [where(paint, 'view'), where(paint, 'model')],
    },
    beam = where(paint, 'light')
  const submit = (list: typeof eye, model: WebGLUniformLocation | null) => {
    for (const { d, vao } of list) {
      gl.uniformMatrix4fv(model, false, d.matrix)
      gl.bindVertexArray(vao)
      gl.drawElementsInstanced(gl.TRIANGLES, d.count, gl.UNSIGNED_INT, d.first * 4, d.instances)
    }
  }
  const cast = () => {
    gl.bindFramebuffer(gl.FRAMEBUFFER, shade)
    gl.viewport(0, 0, SHADOW, SHADOW)
    gl.clear(gl.DEPTH_BUFFER_BIT)
    gl.useProgram(dark)
    gl.uniformMatrix4fv(at.dark[0], false, s.light)
    submit(sun, at.dark[1])
  }
  const show = () => {
    gl.bindFramebuffer(gl.FRAMEBUFFER, picture)
    gl.viewport(0, 0, W, H)
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT)
    gl.useProgram(paint)
    gl.uniformMatrix4fv(at.paint[0], false, s.view)
    gl.uniformMatrix4fv(beam, false, s.light)
    gl.bindTexture(gl.TEXTURE_2D, map)
    submit(eye, at.paint[1])
  }
  // As in the game: every flake finds its own place in the vertex shader.
  const snow = build(
    `uniform mat4 view;uniform float t;out vec2 q;
     float h(float n){return fract(sin(n)*43758.5453);}
     void main(){float i=float(gl_InstanceID);vec3 r=vec3(h(i),h(i+.37),h(i+.71));
     vec3 p=mod(r*vec3(40.,18.,40.)+vec3(t*.6,-t*1.4,t*.3)+vec3(sin(t+r.x*9.),0.,cos(t+r.z*9.))*.3,vec3(40.,18.,40.))-vec3(20.,0.,20.);
     q=vec2(gl_VertexID&1,gl_VertexID>>1)*2.-1.;vec4 e=view*vec4(p,1.);e.xy+=q*vec2(.03,.05);gl_Position=e;}`,
    'in vec2 q;out vec4 c;void main(){c=vec4(1.,1.,1.,smoothstep(1.,.2,length(q))*.8);}'
  )
  const own = where(snow, 'view'),
    clock = where(snow, 't'),
    none = gl.createVertexArray()
  const fall = (count: number, i: number) => {
    gl.bindFramebuffer(gl.FRAMEBUFFER, picture)
    gl.viewport(0, 0, W, H)
    gl.useProgram(snow)
    gl.uniformMatrix4fv(own, false, s.view)
    gl.uniform1f(clock, i / 60)
    gl.bindVertexArray(none)
    gl.enable(gl.BLEND)
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA)
    gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, count)
    gl.disable(gl.BLEND)
  }
  const pixel = new Float32Array(4)
  const finished = () => {
    gl.bindFramebuffer(gl.FRAMEBUFFER, picture)
    gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.FLOAT, pixel)
  }
  rows.push(await timed('WebGL 2 · Schatten', cast, finished))
  rows.push(await timed('WebGL 2 · Stadt', show, finished))
  rows.push(await timed('WebGL 2 · ' + flakes + ' Flocken', i => fall(flakes, i), finished))
  rows.push(await timed('WebGL 2 · ' + many + ' Flocken', i => fall(many, i), finished))
  gl.getExtension('WEBGL_lose_context')?.loseContext()
}

async function modern(s: Stage, rows: Row[]) {
  const gpu = (navigator as any).gpu
  const adapter = await gpu?.requestAdapter({ powerPreference: 'high-performance' })
  if (!adapter) return void rows.push({ name: 'WebGPU · gibt es hier nicht', cpu: NaN, whole: NaN })
  const device = await adapter.requestDevice({
    requiredLimits: {
      maxBufferSize: adapter.limits.maxBufferSize,
      maxStorageBufferBindingSize: adapter.limits.maxStorageBufferBindingSize,
    },
  })
  const problems: string[] = []
  device.onuncapturederror = (e: any) => problems.push(e.error.message)
  const U = { MAP: 1, COPY: 8, INDEX: 16, VERTEX: 32, UNIFORM: 64, STORAGE: 128 }
  const buffer = (data: ArrayBufferView, usage: number) => {
    const b = device.createBuffer({ size: Math.max(16, (data.byteLength + 3) & ~3), usage: usage | U.COPY })
    device.queue.writeBuffer(b, 0, data)
    return b
  }
  const vb = buffer(s.vertices, U.VERTEX),
    ib = buffer(s.indices, U.INDEX),
    mb = buffer(s.instances, U.VERTEX)
  const step = Math.max(256, device.limits.minUniformBufferOffsetAlignment)
  const models = (list: Draw[]) => {
    const data = new Float32Array((list.length * step) / 4)
    list.forEach((d, i) => data.set(d.matrix, (i * step) / 4))
    return buffer(data, U.UNIFORM)
  }
  const code = `
  struct Frame{view:mat4x4f,light:mat4x4f,t:vec4f}
  @group(0) @binding(0) var<uniform> f:Frame;
  @group(1) @binding(0) var<uniform> model:mat4x4f;
  @group(2) @binding(0) var map:texture_depth_2d;
  @group(2) @binding(1) var near:sampler_comparison;
  struct In{@location(0) p:vec3f,@location(1) n:vec3f,@location(2) a:vec4f,@location(3) b:vec4f,@location(4) c:vec4f,@location(5) d:vec4f}
  struct Out{@builtin(position) at:vec4f,@location(0) N:vec3f,@location(1) L:vec4f}
  fn clip(v:vec4f)->vec4f{return vec4f(v.xy,(v.z+v.w)*.5,v.w);}
  @vertex fn dark(i:In)->@builtin(position) vec4f{return clip(f.light*model*mat4x4f(i.a,i.b,i.c,i.d)*vec4f(i.p,1.));}
  @vertex fn put(i:In)->Out{var o:Out;let m=mat4x4f(i.a,i.b,i.c,i.d);let w=model*m*vec4f(i.p,1.);
    o.N=(model*m*vec4f(i.n,0.)).xyz;o.L=f.light*w;o.at=clip(f.view*w);return o;}
  @fragment fn paint(o:Out)->@location(0) vec4f{
    let q=vec3f(o.L.x*.5+.5,.5-o.L.y*.5,o.L.z*.5+.498);var s=0.;
    for(var i=0u;i<4u;i++){s+=textureSampleCompareLevel(map,near,q.xy+(vec2f(f32(i&1u),f32(i>>1u))-.5)/${SHADOW}.,q.z);}
    let u=normalize(o.N);let d=max(0.,dot(u,vec3f(.46,.8,.35)));
    return vec4f(vec3f(.7,.6,.45)*(d*s*.25*1.6+.3+.2*u.y),1.);}`
  const module = device.createShaderModule({ code })
  const layout = (entries: any[]) => device.createBindGroupLayout({ entries })
  const uniform = (dynamic: boolean) => ({
    binding: 0,
    visibility: 3,
    buffer: { type: 'uniform', hasDynamicOffset: dynamic, minBindingSize: dynamic ? 64 : 144 },
  })
  const L0 = layout([uniform(false)]),
    L1 = layout([uniform(true)]),
    L2 = layout([
      { binding: 0, visibility: 2, texture: { sampleType: 'depth' } },
      { binding: 1, visibility: 2, sampler: { type: 'comparison' } },
    ])
  const vertexBuffers = [
    {
      arrayStride: 24,
      attributes: [
        { shaderLocation: 0, offset: 0, format: 'float32x3' },
        { shaderLocation: 1, offset: 12, format: 'float32x3' },
      ],
    },
    {
      arrayStride: 64,
      stepMode: 'instance',
      attributes: [0, 1, 2, 3].map(i => ({ shaderLocation: 2 + i, offset: i * 16, format: 'float32x4' })),
    },
  ]
  const depthStencil = { format: 'depth32float', depthWriteEnabled: true, depthCompare: 'less-equal' }
  const pipe = (entry: string, fragment: boolean, layouts: any[]) =>
    device.createRenderPipelineAsync({
      layout: device.createPipelineLayout({ bindGroupLayouts: layouts }),
      vertex: { module, entryPoint: entry, buffers: vertexBuffers },
      ...(fragment ? { fragment: { module, entryPoint: 'paint', targets: [{ format: 'rgba16float' }] } } : {}),
      primitive: { topology: 'triangle-list' },
      depthStencil,
    })
  const dark = await pipe('dark', false, [L0, L1]),
    paint = await pipe('put', true, [L0, L1, L2])
  const T_ = { SAMPLE: 4, TARGET: 16 }
  const texture = (format: string, w: number, h: number) =>
    device.createTexture({ size: [w, h], format, usage: T_.SAMPLE | T_.TARGET }).createView()
  const map = texture('depth32float', SHADOW, SHADOW),
    colour = texture('rgba16float', W, H),
    depth = texture('depth32float', W, H)
  const frame = new Float32Array(36)
  frame.set(s.view)
  frame.set(s.light, 16)
  const fb = buffer(frame, U.UNIFORM)
  const group = (layout: any, entries: any[]) => device.createBindGroup({ layout, entries })
  const G0 = group(L0, [{ binding: 0, resource: { buffer: fb } }]),
    G2 = group(L2, [
      { binding: 0, resource: map },
      {
        binding: 1,
        resource: device.createSampler({ compare: 'less-equal', minFilter: 'linear', magFilter: 'linear' }),
      },
    ])
  const eyes = group(L1, [{ binding: 0, resource: { buffer: models(s.eye), size: 64 } }]),
    suns = group(L1, [{ binding: 0, resource: { buffer: models(s.sun), size: 64 } }])
  const submit = (pass: any, list: Draw[], own: any, pipeline: any, lit: boolean) => {
    pass.setPipeline(pipeline)
    pass.setBindGroup(0, G0)
    if (lit) pass.setBindGroup(2, G2)
    pass.setIndexBuffer(ib, 'uint32')
    for (let i = 0; i < list.length; i++) {
      const d = list[i]
      pass.setBindGroup(1, own, [i * step])
      pass.setVertexBuffer(0, vb, d.base * 24)
      pass.setVertexBuffer(1, mb, d.instance * 64)
      pass.drawIndexed(d.count, d.instances, d.first)
    }
  }
  const depthTo = (view: any) => ({ view, depthLoadOp: 'clear', depthStoreOp: 'store', depthClearValue: 1 })
  const run = (attachments: any, draw: (pass: any) => void) => {
    device.queue.writeBuffer(fb, 0, frame)
    const encoder = device.createCommandEncoder(),
      pass = encoder.beginRenderPass(attachments)
    draw(pass)
    pass.end()
    device.queue.submit([encoder.finish()])
  }
  const toMap = { colorAttachments: [], depthStencilAttachment: depthTo(map) }
  const toPicture = (loadOp: string) => ({
    colorAttachments: [{ view: colour, loadOp, storeOp: 'store', clearValue: [0, 0, 0, 1] }],
    depthStencilAttachment: { ...depthTo(depth), depthLoadOp: loadOp },
  })
  const record = (list: Draw[], own: any, pipeline: any, lit: boolean) => {
    const bundle = device.createRenderBundleEncoder({
      colorFormats: lit ? ['rgba16float'] : [],
      depthStencilFormat: 'depth32float',
    })
    submit(bundle, list, own, pipeline, lit)
    return [bundle.finish()]
  }
  const finished = () => device.queue.onSubmittedWorkDone()
  const clear = toPicture('clear'),
    keep = toPicture('load')
  rows.push(await timed('WebGPU · Schatten', () => run(toMap, p => submit(p, s.sun, suns, dark, false)), finished))
  rows.push(await timed('WebGPU · Stadt', () => run(clear, p => submit(p, s.eye, eyes, paint, true)), finished))
  const sunTape = record(s.sun, suns, dark, false),
    eyeTape = record(s.eye, eyes, paint, true)
  rows.push(
    await timed('WebGPU · Schatten, vorab notiert', () => run(toMap, p => p.executeBundles(sunTape)), finished)
  )
  rows.push(await timed('WebGPU · Stadt, vorab notiert', () => run(clear, p => p.executeBundles(eyeTape)), finished))

  // Snow twice: as today in the vertex shader, and moved by a compute shader.
  const body = `
  fn h(n:f32)->f32{return fract(sin(n)*43758.5453);}
  fn place(k:u32,t:f32)->vec3f{let i=f32(k);let r=vec3f(h(i),h(i+.37),h(i+.71));let room=vec3f(40.,18.,40.);
    let p=r*room+vec3f(t*.6,-t*1.4,t*.3)+vec3f(sin(t+r.x*9.),0.,cos(t+r.z*9.))*.3;
    return p-floor(p/room)*room-vec3f(20.,0.,20.);}`
  const snow = device.createShaderModule({
    code: `struct Frame{view:mat4x4f,light:mat4x4f,t:vec4f}
    @group(0) @binding(0) var<uniform> f:Frame;
    @group(1) @binding(0) var<storage,read> seen:array<vec4f>;
    ${body}
    struct Out{@builtin(position) at:vec4f,@location(0) q:vec2f}
    fn quad(p:vec3f,v:u32)->Out{var o:Out;o.q=vec2f(f32(v&1u),f32(v>>1u))*2.-1.;var e=f.view*vec4f(p,1.);
      e=vec4f(e.xy+o.q*vec2f(.03,.05),(e.z+e.w)*.5,e.w);o.at=e;return o;}
    @vertex fn own(@builtin(vertex_index) v:u32,@builtin(instance_index) i:u32)->Out{return quad(place(i,f.t.x),v);}
    @vertex fn given(@builtin(vertex_index) v:u32,@builtin(instance_index) i:u32)->Out{return quad(seen[i].xyz,v);}
    @fragment fn paint(o:Out)->@location(0) vec4f{return vec4f(1.,1.,1.,(1.-smoothstep(.2,1.,length(o.q)))*.8);}`,
  })
  const L3 = layout([{ binding: 0, visibility: 1, buffer: { type: 'read-only-storage' } }]),
    L4 = layout([{ binding: 0, visibility: 4, buffer: { type: 'uniform' } }]),
    L5 = layout([{ binding: 0, visibility: 4, buffer: { type: 'storage' } }])
  const drawn = (entry: string, layouts: any[]) =>
    device.createRenderPipelineAsync({
      layout: device.createPipelineLayout({ bindGroupLayouts: layouts }),
      vertex: { module: snow, entryPoint: entry },
      fragment: {
        module: snow,
        entryPoint: 'paint',
        targets: [
          {
            format: 'rgba16float',
            blend: {
              color: { srcFactor: 'src-alpha', dstFactor: 'one-minus-src-alpha' },
              alpha: { srcFactor: 'one', dstFactor: 'one' },
            },
          },
        ],
      },
      primitive: { topology: 'triangle-strip' },
      depthStencil,
    })
  const own = await drawn('own', [L0]),
    given = await drawn('given', [L0, L3])
  const move = await device.createComputePipelineAsync({
    layout: device.createPipelineLayout({ bindGroupLayouts: [L4, L5] }),
    compute: {
      module: device.createShaderModule({
        code: `struct Frame{view:mat4x4f,light:mat4x4f,t:vec4f}
        @group(0) @binding(0) var<uniform> f:Frame;@group(1) @binding(0) var<storage,read_write> all:array<vec4f>;
        ${body}
        @compute @workgroup_size(64) fn main(@builtin(global_invocation_id) g:vec3u){all[g.x]=vec4f(place(g.x,f.t.x),1.);}`,
      }),
      entryPoint: 'main',
    },
  })
  const places = device.createBuffer({ size: many * 16 + 1024, usage: U.STORAGE }),
    G3 = group(L3, [{ binding: 0, resource: { buffer: places } }]),
    G4 = group(L4, [{ binding: 0, resource: { buffer: fb } }]),
    G5 = group(L5, [{ binding: 0, resource: { buffer: places } }])
  const fall = (count: number, compute: boolean) => (i: number) => {
    frame[32] = i / 60
    device.queue.writeBuffer(fb, 0, frame)
    const encoder = device.createCommandEncoder()
    if (compute) {
      const pass = encoder.beginComputePass()
      pass.setPipeline(move)
      pass.setBindGroup(0, G4)
      pass.setBindGroup(1, G5)
      pass.dispatchWorkgroups(Math.ceil(count / 64))
      pass.end()
    }
    const pass = encoder.beginRenderPass(keep)
    pass.setPipeline(compute ? given : own)
    pass.setBindGroup(0, G0)
    if (compute) pass.setBindGroup(1, G3)
    pass.draw(4, count)
    pass.end()
    device.queue.submit([encoder.finish()])
  }
  for (const count of [flakes, many]) {
    rows.push(await timed('WebGPU · ' + count + ' Flocken', fall(count, false), finished))
    rows.push(await timed('WebGPU · ' + count + ' Flocken, Compute', fall(count, true), finished))
  }
  if (problems.length) rows.push({ name: 'WebGPU · ' + problems[0].slice(0, 300), cpu: NaN, whole: NaN })
  device.destroy()
}

export async function compare(world: World) {
  const stage = collect(world),
    rows: Row[] = []
  for (const side of [old, modern])
    try {
      await side(stage, rows)
    } catch (e) {
      rows.push({ name: String(e).slice(0, 300), cpu: NaN, whole: NaN })
    }
  return { rows, draws: [stage.sun.length, stage.eye.length], triangles: stage.triangles }
}
