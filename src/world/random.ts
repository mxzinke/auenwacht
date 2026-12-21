import { mix } from '../state'

export const tau = Math.PI * 2
export class Random {
  constructor(public seed: number) {}
  next() {
    this.seed = (Math.imul(this.seed, 1664525) + 1013904223) >>> 0
    return this.seed / 4294967296
  }
  n(lo: number, hi: number) {
    return mix(lo, hi, this.next())
  }
  pick<T>(array: T[]): T {
    return array[Math.floor(this.next() * array.length)]
  }
  chance(p: number) {
    return this.next() < p
  }
}
export function hash(x: number, z: number) {
  let s = Math.imul(x, 0x1f1f1f1f) ^ Math.imul(z, 0x5f356495)
  s = Math.imul(s ^ (s >>> 15), 0x2c1b3c6d)
  s = Math.imul(s ^ (s >>> 12), 0x297a2d39)
  return ((s ^ (s >>> 15)) >>> 0) / 4294967295
}
export const smooth = (t: number) => t * t * (3 - 2 * t)
export function noise(x: number, z: number) {
  const i = Math.floor(x),
    j = Math.floor(z),
    a = smooth(x - i),
    b = smooth(z - j)
  return mix(mix(hash(i, j), hash(i + 1, j), a), mix(hash(i, j + 1), hash(i + 1, j + 1), a), b)
}
