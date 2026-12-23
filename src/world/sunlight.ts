import * as T from 'three'
import { clamp } from '../state'
import { tau } from './random'

/** Contact hardening for the sun's shadow at the highest level. The shadow
 * map only answers comparisons, so the distance to the occluder is probed
 * at a few depths above the receiver: a post casts a sharp foot and a soft
 * tip, an eave a soft edge far down the wall. Encoded in the radius as
 * 100 x (texels per metre x 10) + base radius. */
const pcf =
  /shadow = \(\s*texture\( shadowMap, vec3\( shadowCoord\.xy \+ vogelDiskSample\( 0, 5, phi \) \* radius, shadowCoord\.z \) \) \+[\s\S]*?\) \* 0\.2;/
const chunk = T.ShaderChunk.shadowmap_pars_fragment
if (pcf.test(chunk))
  T.ShaderChunk.shadowmap_pars_fragment = chunk.replace(
    pcf,
    match => `if(shadowRadius>99.5){
      float spread=floor(shadowRadius/100.)*.1,base=shadowRadius-floor(shadowRadius/100.)*100.;
      vec2 probe=vogelDiskSample(0,4,phi)*texelSize*(base+2.5*spread);
      float n0=0.,n1=0.,n2=0.;
      for(int i=0;i<2;i++){
        vec2 at=shadowCoord.xy+(i==0?probe:-probe);
        n0+=1.-texture(shadowMap,vec3(at,shadowCoord.z));
        n1+=1.-texture(shadowMap,vec3(at,shadowCoord.z-.006));
        n2+=1.-texture(shadowMap,vec3(at,shadowCoord.z-.02));
      }
      float far=n0>0.?.35+1.6*n1/n0+4.*n2/n0:1.;
      vec2 wide=(base+spread*far)*texelSize;
      shadow=0.;
      for(int i=0;i<8;i++)shadow+=texture(shadowMap,vec3(shadowCoord.xy+vogelDiskSample(i,8,phi)*wide,shadowCoord.z));
      shadow*=.125;
    } else {
      ${match}
    }`
  )

/** The passage of the sun and the bells are measured in game time. The
 * first arrival is in warm early afternoon light, with longer summer days. */
export function daylight(tick: number, season: number) {
  const seasonShift = [0, 0.114, 0, -0.116][season] || 0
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
  const elevation = 0.245 + 0.813 * Math.abs(high) ** 1.39 + [0, 0.14, 0, -0.107][season]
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
