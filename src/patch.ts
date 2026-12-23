/** The difference between two states, see crates/lan/src/delta.rs: a list
 * with one entry replaces a value, an object changes parts of it. */
export type Patch = [unknown] | { k: Record<string, Patch>; x?: string[]; n?: number }

/** The changed state. The old one stays as it is, and whatever has not
 * changed is shared between both. */
export function patched<T>(old: T, patch: Patch): T {
  if (Array.isArray(patch)) return patch[0] as T
  if (Array.isArray(old)) {
    const list: unknown[] = patch.n === undefined ? old.slice() : old.slice(0, patch.n)
    if (patch.n !== undefined) list.length = patch.n
    for (const i in patch.k) list[Number(i)] = patched((old as unknown[])[Number(i)], patch.k[i])
    return list as T
  }
  const whole = { ...(old as Record<string, unknown>) }
  for (const key of patch.x ?? []) delete whole[key]
  for (const key in patch.k) whole[key] = patched((old as Record<string, unknown>)[key], patch.k[key])
  return whole as T
}
