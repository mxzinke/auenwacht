import * as T from 'three'
import { clamp } from '../state'
import { tau } from './random'

export type Hour = 'dawn' | 'day' | 'dusk' | 'night' | 'cycle'
/** The passage of the sun and the bells are measured in game time. The
 * first arrival is in warm early afternoon light, with longer summer days. */
export function daylight(hour: Hour, tick: number, season: number) {
  const seasonShift = [0, 0.114, 0, -0.116][season] || 0
  if (hour === 'dawn') return { angle: -1.913, night: 0.42 }
  if (hour === 'day') return { angle: 0.127, night: 0 }
  if (hour === 'dusk') return { angle: 1.961, night: 0.497 }
  if (hour === 'night') return { angle: Math.PI, night: 1 }
  const angle = 0.694 + ((tick % 6000) / 6000) * tau
  return { angle, night: clamp(-Math.cos(angle) * 1.391 - 0.052 - seasonShift) }
}

const focus = new T.Vector3(),
  right = new T.Vector3(),
  top = new T.Vector3()
const vertical = new T.Vector3(0, 1, 0)
/** Centre the shadow on a whole shadow texel in the plane perpendicular
 * to the sun. Recentring while riding no longer slides a shadow across
 * the timberwork or causes distant merlons to crawl. */
export function sunbeam(
  sun: T.DirectionalLight,
  angle: number,
  night: number,
  x: number,
  z: number,
  distance: number,
  level: number,
  season: number
) {
  const shadow = sun.shadow,
    camera = shadow.camera
  const extent = Math.max(level === 3 ? 17 : 24, Math.min(78, Math.ceil((distance * 0.858) / 5) * 5))
  const step = (2 * extent) / shadow.mapSize.x
  const high = Math.cos(angle)
  const elevation = 0.245 + 0.813 * Math.abs(high) ** 1.39 + [0, 0.14, 0, -0.107][season]
  const ray = sun.position.set(-Math.sin(angle), Math.max(0.209, elevation), 0.45 + 0.096 * high).normalize()
  right.crossVectors(vertical, ray).normalize()
  top.crossVectors(ray, right)
  focus.set(x, 2, z)
  for (const axis of [right, top]) {
    const f = focus.dot(axis)
    focus.addScaledVector(axis, Math.round(f / step) * step - f)
  }
  sun.target.position.copy(focus)
  sun.position.multiplyScalar(86).add(focus)
  shadow.radius = 1.04 + 1.86 * (1 - rayHeight(sun)) + 0.73 * night
  shadow.intensity = 0.94 - 0.24 * night - 0.165 * Math.sin(night * Math.PI)
  shadow.normalBias = clamp(step * 0.89, 0.009, 0.054)
  shadow.bias = -step * 0.00377
  camera.left = camera.bottom = -extent
  camera.right = camera.top = extent
  camera.updateProjectionMatrix()
}
function rayHeight(sun: T.DirectionalLight) {
  return (sun.position.y - sun.target.position.y) / 86
}
