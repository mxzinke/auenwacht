import { clamp } from '../state'

/** Keeps the picture fluid on the actual machine. A slow stretch lowers the
 * number of pixels in small steps. It returns to full sharpness when there
 * is room again, but not to a size that has just proved too heavy. */
export class Pace {
  fixed = false
  scale = 1
  /** Even the smallest picture is slow: the look itself is too rich. */
  exhausted = false
  private mean = 1 / 60
  private longFrame = false
  private slow = 0
  private easy = 0
  private ceiling = 1
  private patience = 8
  reset() {
    this.scale = this.ceiling = 1
    this.exhausted = false
    this.mean = 1 / 60
    this.longFrame = false
    this.slow = this.easy = 0
    this.patience = 8
  }
  /** Returns true when the size of the picture should change. */
  observe(dt: number) {
    // A hidden tab or a loading pause says nothing about the machine.
    if (this.fixed || dt <= 0) return false
    // One long task (a newly loaded pack) is transient. A series of
    // quarter-second frames in a battle still needs to lower resolution.
    const previous = this.longFrame
    this.longFrame = dt > 0.25
    if (this.longFrame && !previous) return false
    dt = Math.min(0.06, dt)
    this.mean += (dt - this.mean) * 0.08
    this.slow = this.mean > 0.0215 ? this.slow + dt : 0
    this.easy = this.mean < 0.0178 ? this.easy + dt : 0
    if (this.slow > (this.mean > 0.028 ? 0.45 : 0.85)) {
      this.slow = 0
      if (this.scale <= 0.6) {
        this.exhausted = this.mean > 0.023
        return false
      }
      this.ceiling = this.scale
      this.scale = clamp(this.scale * clamp(Math.sqrt(0.0167 / this.mean), 0.75, 0.93), 0.6, 1)
      this.patience = Math.min(90, this.patience * 1.7)
      this.mean = 1 / 55
      return true
    }
    if (this.easy > this.patience && this.scale < 1) {
      this.easy = 0
      const next = Math.min(1, this.scale * 1.09)
      if (next >= this.ceiling && this.patience < 60) this.patience = 60
      this.scale = next
      return true
    }
    return false
  }
}
