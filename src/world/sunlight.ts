import * as T from 'three'
import { clamp } from '../state'
import { tau } from './random'
import { annual } from './climate'

/** The filter of the sun's shadow, a few samples turned from pixel to pixel
 * and, where pictures are gathered over time, from picture to picture: the
 * second size of the map carries that turn, see shade.ts.
 *
 * At the highest level the edge hardens towards the contact. The map only
 * answers comparisons, so the distance to the occluder is probed at a few
 * depths above the receiver: a post casts a sharp foot and a soft tip, an
 * eave a soft edge far down the wall. Encoded in the radius as
 * 100 x (texels per metre x 10) + base radius. */
const pcf = /vec2 texelSize = vec2\( 1\.0 \) \/ shadowMapSize;\s*vec2 radius = [\s\S]*?\) \* 0\.2;/
const chunk = T.ShaderChunk.shadowmap_pars_fragment
if (!pcf.test(chunk)) throw new Error('shadow filter')
T.ShaderChunk.shadowmap_pars_fragment = chunk.replace(
  pcf,
  `float texel=1./shadowMapSize.x;
    float phi=interleavedGradientNoise(gl_FragCoord.xy+shadowMapSize.y)*PI2;
    vec2 turn=vec2(cos(phi),sin(phi))*texel;
    #define SHADE(A,B,R,Z) textureLod(shadowMap,vec3(shadowCoord.xy+vec2(A*turn.x-(B)*turn.y,A*turn.y+(B)*turn.x)*(R),Z),0.)
    float wide=shadowRadius,lit=0.;
    if(shadowRadius>99.5){
      float spread=floor(shadowRadius*.01),base=shadowRadius-spread*100.;
      spread*=.1;
      float probe=base+2.5*spread;
      lit=SHADE(.42,0.,probe,shadowCoord.z)+SHADE((-.8),.12,probe,shadowCoord.z);
      wide=base;
      if(lit<1.99){
        float n0=2.001-lit;
        float n1=2.-SHADE(.42,0.,probe,shadowCoord.z-.006)-SHADE((-.8),.12,probe,shadowCoord.z-.006);
        float n2=2.-SHADE(.42,0.,probe,shadowCoord.z-.02)-SHADE((-.8),.12,probe,shadowCoord.z-.02);
        wide+=spread*(.35+(1.6*n1+4.*n2)/n0);
      }
    }
    shadow=lit>1.99?1.:.25*(SHADE(.3536,0.,wide,shadowCoord.z)+SHADE((-.4516),.4136,wide,shadowCoord.z)
      +SHADE(.0692,-.7876,wide,shadowCoord.z)+SHADE(.569,.7424,wide,shadowCoord.z));`
)

/** The passage of the sun and the bells are measured in game time. The
 * first arrival is in warm early afternoon light, with longer summer days.
 * `season` runs on through the year (0 first day of spring, 4 the next). */
export function daylight(tick: number, season: number) {
  const seasonShift = annual([0, 0.114, 0, -0.116], season)
  const angle = 0.694 + ((tick % 6000) / 6000) * tau
  return { angle, night: clamp(-Math.cos(angle) * 1.391 - 0.052 - seasonShift) }
}

const focus = new T.Vector3(),
  right = new T.Vector3(),
  top = new T.Vector3()
const vertical = new T.Vector3(0, 1, 0)
/** Turn the sun to its place in the sky, looking at x, z. */
export function aim(sun: T.DirectionalLight, angle: number, x: number, z: number, season: number, step = 0) {
  const high = Math.cos(angle)
  const elevation = 0.245 + 0.813 * Math.abs(high) ** 1.39 + annual([0, 0.14, 0, -0.107], season)
  const ray = sun.position.set(-Math.sin(angle), Math.max(0.209, elevation), 0.45 + 0.096 * high).normalize()
  focus.set(x, 2, z)
  if (step) {
    right.crossVectors(vertical, ray).normalize()
    top.crossVectors(ray, right)
    for (const axis of [right, top]) {
      const f = focus.dot(axis)
      focus.addScaledVector(axis, Math.round(f / step) * step - f)
    }
  }
  sun.target.position.copy(focus)
  sun.position.multiplyScalar(86).add(focus)
}
/** How deep a shadow is by day, at dusk and at night. */
export const depthOfShade = (night: number) => 0.94 - 0.24 * night - 0.165 * Math.sin(night * Math.PI)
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
  aim(sun, angle, x, z, season, step)
  const soft = 1.04 + 1.86 * (1 - rayHeight(sun)) + 0.73 * night
  shadow.radius = soft
  if (level === 3) shadow.radius += 100 * Math.max(1, Math.round((10 * 0.021) / step))
  // The soft edge reads a few texels to every side. Lift the surface by as
  // much, or round backs and shoulders shade themselves in a woven pattern.
  shadow.normalBias = clamp(step * (0.4 + 0.95 * soft), 0.009, 0.075)
  shadow.bias = -step * 0.00377
  camera.left = camera.bottom = -extent
  camera.right = camera.top = extent
  camera.updateProjectionMatrix()
}
function rayHeight(sun: T.DirectionalLight) {
  return (sun.position.y - sun.target.position.y) / 86
}

const tone = new T.Color()
/** A painter's daylight: the sun a little warmer and stronger, the open
 * sky in the shade a little cooler, the ground throwing back its colour. */
export function grade(sun: T.DirectionalLight, sky: T.HemisphereLight, night: number, cloud: number) {
  const day = clamp(1 - night * 1.6) * (1 - 0.75 * cloud)
  sun.intensity *= 1 + 0.16 * day
  sun.color.multiply(tone.setRGB(1 + 0.05 * day, 1 - 0.003 * day, 1 - 0.1 * day))
  sky.intensity *= 1 - 0.09 * day
  sky.color.multiply(tone.setRGB(1 - 0.035 * day, 1 - 0.01 * day, 1 + 0.03 * day))
  sky.groundColor.multiply(tone.setRGB(1 + 0.22 * day, 1 + 0.2 * day, 1 + 0.06 * day))
}
