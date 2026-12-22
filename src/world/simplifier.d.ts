declare module 'three/addons/libs/meshopt_simplifier.module.js' {
  export const MeshoptSimplifier: {
    ready: Promise<void>
    simplify: (
      indices: Uint16Array | Uint32Array,
      positions: Float32Array,
      stride: number,
      target: number,
      error: number,
      flags: string[]
    ) => [Uint16Array | Uint32Array, number]
  }
}
