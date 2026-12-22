import * as T from 'three'
import scans from '../art/surfaces.webp'
import reliefSheet from '../art/relief.webp'

/** Scanned CC0 surfaces, prepared as painted cells (see .local/tools in the
 * workshop notes): old oak, planks, lime plaster, rubble, rock, thatch and
 * wool. Their order in both sheets. */
// Skin.Wood, Board, Plaster, Stone, Rock, Straw and Fabric. Numbers, so the
// atlas module may import this one.
/** Atlas cell of each sheet slot; -1 leaves the painted cell (the dressed
 * ashlar of the plinths reads better than any scan). */
const scanned = [1, 8, 2, -1, 12, 6, 7]
const cells = 4
/** How each skin answers the light: base roughness, and how deep the
 * relief of a painted cell is taken from its brightness. */
const roughness = [0.62, 0.8, 0.93, 0.74, 0.44, 0.6, 0.86, 0.97, 0.78, 0.6, 0.6, 0.66, 0.72, 0.08, 0.6, 0.6]
const depth = [0, 1.05, 0.9, 1.35, 1.0, 0.85, 0.62, 0.19, 1.1, 0, 0, 0, 1.25, 0, 0, 0]

function picture(src: string) {
  const image = new Image()
  image.decoding = 'async'
  image.src = src
  return image.decode().then(() => image)
}

/** The scanned cells replace the painted ones in the colour atlas as soon
 * as they are decoded. Relief, cavity and roughness share one sheet with
 * the exact seams of the atlas. */
export class Surfaces {
  readonly ready: Promise<void>
  /** Counts finished changes of the atlas, so the picture can be redrawn. */
  version = 0
  private sheet?: Uint8ClampedArray
  private map?: T.DataTexture
  constructor(private readonly atlas: T.CanvasTexture) {
    this.ready = Promise.all([picture(scans), picture(reliefSheet)])
      .then(([colour, relief]) => {
        const canvas = atlas.image as HTMLCanvasElement
        const g = canvas.getContext('2d', { willReadFrequently: true })!
        const cell = canvas.width / cells
        scanned.forEach((skin, i) => {
          if (skin < 0) return
          // Limewash keeps most of its painted calm; the scan only adds grain.
          g.globalAlpha = skin === 2 ? 0.55 : 1
          g.drawImage(
            colour,
            (i % 4) * 512,
            Math.floor(i / 4) * 512,
            512,
            512,
            (skin % cells) * cell,
            Math.floor(skin / cells) * cell,
            cell,
            cell
          )
        })
        g.globalAlpha = 1
        atlas.needsUpdate = true
        const c = document.createElement('canvas')
        c.width = relief.width
        c.height = relief.height
        const r = c.getContext('2d', { willReadFrequently: true })!
        r.drawImage(relief, 0, 0)
        this.sheet = r.getImageData(0, 0, c.width, c.height).data
        if (this.map) this.fill(this.map)
        this.version++
      })
      .catch(() => {})
  }
  /** Built on first use, only for the levels that show relief. */
  relief() {
    if (this.map) return this.map
    const n = (this.atlas.image as HTMLCanvasElement).width
    const map = new T.DataTexture(new Uint8Array(n * n * 4), n, n, T.RGBAFormat)
    map.magFilter = T.LinearFilter
    map.minFilter = T.LinearMipmapLinearFilter
    map.generateMipmaps = true
    map.anisotropy = this.atlas.anisotropy
    this.fill(map)
    return (this.map = map)
  }
  private fill(map: T.DataTexture) {
    const sheet = this.atlas.image as HTMLCanvasElement
    const n = sheet.width,
      cell = n / cells
    const data = sheet.getContext('2d', { willReadFrequently: true })!.getImageData(0, 0, n, n).data
    const out = map.image.data as Uint8Array
    const blur = new Float32Array(cell * cell),
      line = new Float32Array(cell * cell)
    for (let j = 0; j < cells * cells; j++) {
      const x0 = (j % cells) * cell,
        y0 = Math.floor(j / cells) * cell
      const scan = this.sheet ? scanned.indexOf(j) : -1
      const rough = roughness[j] * 255
      if (scan >= 0) {
        // 512 texels per scanned cell. Stretch when the atlas is larger.
        const sx = (scan % 4) * 512,
          sy = Math.floor(scan / 4) * 512,
          k = 512 / cell
        for (let y = 0; y < cell; y++)
          for (let x = 0; x < cell; x++) {
            const s = ((sy + Math.floor(y * k)) * 2048 + sx + Math.floor(x * k)) * 4
            const i = ((y0 + y) * n + x0 + x) * 4
            const ao = this.sheet![s + 2]
            out[i] = this.sheet![s]
            out[i + 1] = this.sheet![s + 1]
            out[i + 2] = ao
            out[i + 3] = Math.min(255, rough + (255 - ao) * 0.25)
          }
        continue
      }
      // Painted cells: brightness stands in for height. A wide blur tells
      // the hollows, where dust and shade gather, from the ridges.
      const value = (x: number, y: number) => data[((y0 + y) * n + x0 + x) * 4 + 1]
      // The painted speckle is colour, not relief: take slopes from a
      // lightly smoothed height so it does not turn into pockmarks.
      const soft = new Float32Array(cell * cell)
      for (let y = 0; y < cell; y++)
        for (let x = 0; x < cell; x++) {
          let sum = 0
          for (let v = -1; v <= 1; v++)
            for (let u = -1; u <= 1; u++)
              sum += value(Math.min(cell - 1, Math.max(0, x + u)), Math.min(cell - 1, Math.max(0, y + v)))
          soft[y * cell + x] = sum / 9
        }
      const r = 5
      for (let y = 0; y < cell; y++) {
        let sum = 0
        for (let x = -r; x <= r; x++) sum += value(Math.min(cell - 1, Math.max(0, x)), y)
        for (let x = 0; x < cell; x++) {
          line[y * cell + x] = sum / (2 * r + 1)
          sum += value(Math.min(cell - 1, x + r + 1), y) - value(Math.max(0, x - r), y)
        }
      }
      for (let x = 0; x < cell; x++) {
        let sum = 0
        for (let y = -r; y <= r; y++) sum += line[Math.min(cell - 1, Math.max(0, y)) * cell + x]
        for (let y = 0; y < cell; y++) {
          blur[y * cell + x] = sum / (2 * r + 1)
          sum += line[Math.min(cell - 1, y + r + 1) * cell + x] - line[Math.max(0, y - r) * cell + x]
        }
      }
      const k = depth[j] * 0.0036
      for (let y = 0; y < cell; y++)
        for (let x = 0; x < cell; x++) {
          const i = ((y0 + y) * n + x0 + x) * 4
          let dx = 0,
            dy = 0
          if (k && x > 1 && y > 1 && x < cell - 2 && y < cell - 2) {
            const c = y * cell + x
            dx = (soft[c - 1] - soft[c + 1] + 0.54 * (soft[c - 2] - soft[c + 2])) * k * 1.3
            dy = (soft[c + cell] - soft[c - cell] + 0.54 * (soft[c + 2 * cell] - soft[c - 2 * cell])) * k * 1.3
          }
          const l = 127.5 / Math.sqrt(1 + dx * dx + dy * dy)
          const hollow = k ? Math.max(0, blur[y * cell + x] - data[i + 1]) : 0
          const ao = 255 - Math.min(150, hollow * 2.2 * depth[j])
          out[i] = 128 + dx * l
          out[i + 1] = 128 + dy * l
          out[i + 2] = ao
          out[i + 3] = Math.min(255, rough + (255 - ao) * 0.3)
        }
    }
    map.needsUpdate = true
  }
  dispose() {
    this.map?.dispose()
  }
}

/** Declarations for any Lambert shader that is extended by surface(). */
export const surfacePars = `
uniform sampler2D uRelief;
uniform float uWet;
float sRough=.8,sSheen=0.,sMetal=0.,sWrap=0.,sSkin=0.,sCavity=1.,sFine=1.;
vec3 sF0=vec3(.04);
vec3 sGGX(vec3 L,vec3 V,vec3 N,vec3 f0,float rough){
  float a=max(rough*rough,.003),a2=a*a;
  vec3 H=normalize(L+V);
  float nl=saturate(dot(N,L)),nv=saturate(dot(N,V))+1e-4,nh=saturate(dot(N,H)),vh=saturate(dot(V,H));
  float d=nh*nh*(a2-1.)+1.;
  float k=a*.5;
  return (f0+(1.-f0)*pow(1.-vh,5.))*(a2/(PI*d*d))*(.25/((nl*(1.-k)+k)*(nv*(1.-k)+k)));
}
`

/** Light answers differently on oak, limewash, slate, wool, skin and iron.
 * Diffuse light wraps around soft cloth and skin, specular light follows
 * a GGX lobe with the roughness of the sheet. */
const direct = `
varying vec3 vViewPosition;
struct LambertMaterial { vec3 diffuseColor; float specularStrength; };
void RE_Direct_Lambert(const in IncidentLight directLight,const in vec3 geometryPosition,const in vec3 geometryNormal,const in vec3 geometryViewDir,const in vec3 geometryClearcoatNormal,const in LambertMaterial material,inout ReflectedLight reflectedLight){
  float nl=dot(geometryNormal,directLight.direction);
  float lit=saturate(nl);
  vec3 irradiance=directLight.color*saturate((nl+sWrap)/((1.+sWrap)*(1.+sWrap)));
  // Light that enters skin returns warm and a little to the side.
  irradiance+=directLight.color*vec3(.3,.11,.05)*sSkin*saturate(1.-abs(nl+.1)*1.6);
  reflectedLight.directDiffuse+=irradiance*BRDF_Lambert(material.diffuseColor)*mix(1.,sCavity,.4)*(1.-.72*sMetal);
  #ifdef RELIEF
  reflectedLight.directSpecular+=directLight.color*lit*sCavity*sGGX(directLight.direction,geometryViewDir,geometryNormal,sF0,sRough);
  float nv=saturate(dot(geometryNormal,geometryViewDir));
  reflectedLight.directSpecular+=directLight.color*material.diffuseColor*sSheen*pow(1.-nv,4.)*saturate(nl*.6+.4)*.55;
  #endif
}
void RE_IndirectDiffuse_Lambert(const in vec3 irradiance,const in vec3 geometryPosition,const in vec3 geometryNormal,const in vec3 geometryViewDir,const in vec3 geometryClearcoatNormal,const in LambertMaterial material,inout ReflectedLight reflectedLight){
  reflectedLight.indirectDiffuse+=irradiance*BRDF_Lambert(material.diffuseColor)*sCavity*(1.-.6*sMetal);
}
#define RE_Direct RE_Direct_Lambert
#define RE_IndirectDiffuse RE_IndirectDiffuse_Lambert
`

/** Relief from the sheet, with a tangent frame from the derivatives of
 * the view position and the atlas coordinates, so no extra attribute is
 * needed. Fine relief fades before a texel gets smaller than a pixel. */
const relief = `
#include <normal_fragment_maps>
#ifdef RELIEF
{
  vec2 cell=floor(vMapUv*4.);
  float id=cell.y*4.+cell.x;
  vec4 rel=texture2D(uRelief,vMapUv);
  vec3 q0=dFdx(-vViewPosition),q1=dFdy(-vViewPosition);
  vec2 st0=dFdx(vMapUv),st1=dFdy(vMapUv);
  vec3 N=normal;
  vec3 q1perp=cross(q1,N),q0perp=cross(N,q0);
  vec3 Tg=q1perp*st0.x+q0perp*st1.x,Bg=q1perp*st0.y+q0perp*st1.y;
  float det=max(dot(Tg,Tg),dot(Bg,Bg));
  float s=det==0.?0.:inversesqrt(det);
  float texel=max(length(st0),length(st1))*2048.;
  sFine=1.-smoothstep(1.2,7.,texel);
  vec2 nxy=(rel.xy*2.-1.)*RELIEF_DEPTH*(.35+.65*sFine)*(id==2.?.55:1.);
  nxy*=min(1.,.98/max(.001,length(nxy)));
  normal=normalize(Tg*(s*nxy.x)-Bg*(s*nxy.y)+N*sqrt(max(0.,1.-dot(nxy,nxy))));
  sCavity=mix(1.,rel.z,(.55+.45*sFine)*(id==2.?.45:1.));
  sRough=rel.w;
  // Wet surfaces gloss over, slate the most. Faces open to the sky first.
  float open=saturate(.35+.65*(vec4(normal,0.)*viewMatrix).y);
  float soak=uWet*open;
  sRough=mix(sRough,id==4.?.1:id==5.?.24:.42,soak*(id==7.||id==6.?.25:.85));
  if(id==7.){sWrap=.32;sSheen=.85;}
  if(id==0.){
    // Plain paint: iron and lead read as dark mirrors, skin is soft.
    vec3 c=diffuseColor.rgb;
    float hi=max(c.r,max(c.g,c.b)),lo=min(c.r,min(c.g,c.b));
    float grey=1.-smoothstep(.015,.06,hi-lo);
    sMetal=grey*smoothstep(.012,.05,hi)*(1.-smoothstep(.2,.42,hi));
    float skin=smoothstep(.06,.14,c.r-c.b)*smoothstep(.15,.3,c.r)*(1.-smoothstep(.35,.62,c.g/max(c.r,.001)-.15))*step(c.g,c.r);
    sSkin=vPlace.w<-.5?skin:0.;
    sWrap=mix(vPlace.w<-.5?.28:0.,.5,sSkin);
    sSheen=vPlace.w<-.5?.5*(1.-sSkin)*(1.-sMetal):0.;
    sRough=mix(mix(.62,.5,sSkin),.36,sMetal);
    sF0=mix(vec3(.04),c*2.2+.05,sMetal);
  }
}
#endif
`

/** Adds relief, roughness and the cloth and skin answers to any Lambert
 * shader. Skinned or instanced figures may call this on their own copy. */
export function surface(
  shader: T.WebGLProgramParametersWithUniforms,
  map: { value: T.Texture | null },
  wet: { value: number }
) {
  shader.uniforms.uRelief = map
  shader.uniforms.uWet = wet
  // Figures without a placed wall are treated as cloth, leather and skin.
  if (!shader.fragmentShader.includes('vPlace'))
    shader.fragmentShader = '#define vPlace vec4(0.,0.,0.,-1.)\n' + shader.fragmentShader
  shader.fragmentShader = shader.fragmentShader
    .replace('#include <lights_lambert_pars_fragment>', surfacePars + direct)
    .replace('#include <normal_fragment_maps>', relief)
}
