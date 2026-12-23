// Coarser index lists over the same vertices: node lods.mjs <stem> <tris>...
// reads <stem>.pos (float32 xyz), <stem>.nrm (float32 xyz), <stem>.idx (uint32)
// and writes <stem>.<tris>.idx. Seams may close up in the coarse levels.
import { readFileSync, writeFileSync } from 'node:fs'
import { MeshoptSimplifier as S } from 'meshoptimizer'
const [stem, ...targets] = process.argv.slice(2)
// the Buffer may sit inside a larger pooled ArrayBuffer: copy exactly
const bytes = p => {
  const b = readFileSync(p)
  return b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength)
}
const f32 = p => new Float32Array(bytes(p))
const pos = f32(stem + '.pos'),
  nrm = f32(stem + '.nrm'),
  idx = new Uint32Array(bytes(stem + '.idx'))
await S.ready
for (const t of targets.map(Number)) {
  let [out, err] = S.simplifyWithAttributes(idx, pos, 3, nrm, 3, [0.4, 0.4, 0.4], null, t * 3, 0.2, ['Permissive'])
  if (out.length > t * 3 * 1.15) [out, err] = S.simplifySloppy(idx, pos, 3, null, t * 3, 0.2)
  writeFileSync(`${stem}.${t}.idx`, Buffer.from(out.buffer))
  console.log(t, out.length / 3, err.toFixed(4))
}
