import * as T from 'three'
import colours from '../art/surfaces.webp'
import relief from '../art/relief.webp'

/** How each skin answers the light: its base roughness. Hollows add to it. */
const roughness = [0.62, 0.8, 0.93, 0.74, 0.44, 0.6, 0.86, 0.97, 0.78, 0.6, 0.6, 0.66, 0.72, 0.08, 0.6, 0.6]

async function picture(src: string) {
  const image = new Image()
  image.decoding = 'async'
  image.src = src
  await image.decode()
  // Decoded beside the main thread. Uploading an <img> would decode it again.
  return createImageBitmap(image, { premultiplyAlpha: 'none', colorSpaceConversion: 'none' }).catch(() => image)
}

/** The two finished sheets with a cell per skin: colour, and relief with
 * the shade of the hollows. scripts/atlas.mjs paints them from formulas
 * and scans, which took a second and a half at every start before. */
export class Surfaces {
  private readonly loads: Promise<void>[]
  /** Counts finished changes of the sheets, so the picture can be redrawn. */
  version = 0
  private map?: T.Texture
  constructor(private readonly atlas: T.Texture) {
    this.loads = [this.load(atlas, colours)]
  }
  /** Settles when every sheet asked for so far is in place. */
  get ready() {
    return Promise.all(this.loads)
  }
  /** What the graphics card has to hold before the first full draw. */
  get sheets() {
    return this.map ? [this.atlas, this.map] : [this.atlas]
  }
  private async load(texture: T.Texture, src: string) {
    const image = await picture(src)
    // The storage on the graphics card is as large as the first picture.
    texture.dispose()
    texture.image = image
    texture.needsUpdate = true
    this.version++
  }
  /** Fetched on first use, only for the levels that show relief. */
  relief() {
    if (this.map) return this.map
    const map = new T.Texture()
    map.flipY = false
    map.anisotropy = this.atlas.anisotropy
    // Flat until it arrives.
    map.image = new ImageData(new Uint8ClampedArray([128, 128, 255, 255]), 1, 1)
    map.needsUpdate = true
    this.loads.push(this.load(map, relief))
    return (this.map = map)
  }
  dispose() {
    this.map?.dispose()
  }
}

/** Declarations for any Lambert shader that is extended by surface(). */
export const surfacePars = `
uniform sampler2D uRelief;
const float ROUGH[16]=float[16](${roughness.map(r => r.toFixed(2)).join()});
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
const carved = `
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
  sRough=min(1.,ROUGH[int(id)]+(1.-rel.z)*.3);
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
    .replace('#include <normal_fragment_maps>', carved)
}
