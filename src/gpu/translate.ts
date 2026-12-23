/** The shaders are written in GLSL and composed from the chunks of three.js.
 * WebGPU wants WGSL: crates/shader does that, in a small module of its own. */
export interface Field {
  name: string
  kind: 'float' | 'int' | 'uint' | 'bool' | 'vec2' | 'vec3' | 'vec4' | 'ivec2' | 'mat3' | 'mat4' | (string & {})
  /** 0 for a single value. */
  count: number
  /** In bytes. */
  at: number
}
export interface Sheet {
  name: string
  kind: string
  slot: number
  stages: number
}
export interface Input {
  name: string
  kind: string
  slot: number
}
export interface Text {
  vertex: string
  fragment: string
  fields: Field[]
  size: number
  object: Field[]
  object_size: number
  sheets: Sheet[]
  inputs: Input[]
  colours: number
}

interface Door {
  memory: WebAssembly.Memory
  room(length: number): number
  translate(at: number, vertex: number, fragment: number): number
  done(at: number, length: number): void
}
let door: Door | undefined
let opening: Promise<void> | undefined
export function openTranslator() {
  return (opening ??= (async () => {
    const answer = await fetch(new URL('../wasm/shader.wasm', import.meta.url))
    const { instance } = await WebAssembly.instantiate(await answer.arrayBuffer())
    door = instance.exports as unknown as Door
  })())
}

const encoder = new TextEncoder(),
  decoder = new TextDecoder()
export function translate(vertex: string, fragment: string): Text {
  if (!door) throw new Error('openTranslator first')
  const v = encoder.encode(vertex),
    f = encoder.encode(fragment)
  const at = door.room(v.length + f.length)
  const into = new Uint8Array(door.memory.buffer, at, v.length + f.length)
  into.set(v)
  into.set(f, v.length)
  const out = door.translate(at, v.length, f.length)
  const [length, bad] = new Uint32Array(door.memory.buffer.slice(out, out + 8))
  const body = decoder.decode(new Uint8Array(door.memory.buffer, out + 8, length))
  door.done(out, length)
  if (bad) throw new Error('Shader: ' + body.slice(0, 4000))
  return JSON.parse(body) as Text
}
