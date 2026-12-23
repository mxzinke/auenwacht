/** How often the valley is worth painting. Every picture costs the same
 * battery whether anyone looks closely or not. While a hand is on the game,
 * the camera glides or a fight is on, the display rate stands. The start
 * screen and a valley nobody has touched for a while get 60 pictures, a
 * paused game 30. On battery the quiet moments get 30 as well. Safari cannot
 * tell whether it runs on one, but whoever plays with a finger mostly does. */

/** Below the shortest frame of a 144 Hz display. */
const FULL = 0.0068
/** Between one and two frames at 60 Hz: 60 pictures on 120 Hz displays. */
const SIXTY = 0.0125
/** Between two and three frames at 60 Hz, four at 120 Hz: 30 pictures. */
const THIRTY = 0.0285
/** A pointer or key in this window counts as someone playing. */
const TOUCHED = 3000
/** Watching the town without a hand on it. Shorter on battery. */
const IDLE = 45000
const IDLE_MOBILE = 20000

interface Battery extends EventTarget {
  charging: boolean
}

export interface Scene {
  /** Paused: the people only idle. */
  calm: boolean
  /** The start screen, the first thing anyone sees. */
  intro: boolean
  /** The camera follows someone or a fight is on. */
  lively: boolean
  /** The camera has reached its goal. */
  settled: boolean
}

export class Cadence {
  private touched = performance.now()
  private unplugged = false
  private readonly finger = matchMedia('(pointer: coarse)').matches
  constructor() {
    const touch = () => (this.touched = performance.now())
    for (const event of ['pointerdown', 'pointermove', 'wheel', 'keydown', 'touchstart'])
      addEventListener(event, touch, { capture: true, passive: true })
    const nav = navigator as Navigator & { getBattery?: () => Promise<Battery> }
    nav
      .getBattery?.()
      .then(battery => {
        const sync = () => (this.unplugged = !battery.charging)
        sync()
        battery.addEventListener('chargingchange', sync)
      })
      .catch(() => {})
  }
  /** Shortest interval between two pictures in seconds. */
  interval(now: number, scene: Scene) {
    const ceiling = this.unplugged ? SIXTY : FULL
    const quiet = now - this.touched
    if (quiet < TOUCHED || !scene.settled || scene.lively) return ceiling
    const mobile = this.unplugged || this.finger
    if (scene.calm) return THIRTY
    if (scene.intro || quiet > (mobile ? IDLE_MOBILE : IDLE)) return mobile ? THIRTY : SIXTY
    return ceiling
  }
  /** The reduced rate says nothing about what the machine could do. */
  static resting(interval: number) {
    return interval >= THIRTY
  }
}
