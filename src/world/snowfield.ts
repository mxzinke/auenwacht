import * as T from 'three'
import type { Land } from './land'
import { snowGlow, snowNormal, snowPars } from './snow'
import { snowHead } from './sward'

const cell = 14

/** A real layer of snow around the view on the finer settings: up to the
 * knee in the open, trodden down on the lanes, heaped along their edges
 * and thin under the eaves. The ground below it is painted to match, so
 * the layer may end anywhere without a seam. */
export class Snowfield extends T.Group {
  private readonly heights: T.DataTexture
  private readonly material = new T.MeshLambertMaterial()
  private geometry?: T.PlaneGeometry
  private spacing = 0
  private readonly rich = { value: 2 }
  constructor(private readonly land: Land) {
    super()
    const { widthSegments: w, heightSegments: h } = land.terrain.geometry.parameters
    this.heights = new T.DataTexture(new Float32Array((w + 1) * (h + 1)), w + 1, h + 1, T.RedFormat, T.FloatType)
    this.level()
    this.material.onBeforeCompile = shader => {
      Object.assign(shader.uniforms, land.air!.uniforms, {
        uHeights: { value: this.heights },
        uFine: { value: land.fine },
        uRich: this.rich,
      })
      const lead = 'uniform sampler2D uClouds;\n' + snowHead
      shader.vertexShader =
        'varying vec3 vSnow;uniform highp sampler2D uHeights;\n#define LOOK(s,p) textureLod(s,p,0.)\n' +
        lead +
        snowPars +
        `
        float soil(ivec2 p){return texelFetch(uHeights,clamp(p,ivec2(0),textureSize(uHeights,0)-1),0).r;}
        /** The ground exactly as its triangles run. */
        float soilAt(vec2 p){
          vec2 q=(p-uField.xy)*uSpan*vec2(textureSize(uHeights,0)-1);
          ivec2 c=ivec2(floor(q));
          vec2 f=fract(q);
          float b=soil(c+ivec2(0,1)),e=soil(c+ivec2(1,0));
          if(f.x+f.y<1.){float a=soil(c);return a+(e-a)*f.x+(b-a)*f.y;}
          float o=soil(c+ivec2(1));
          return o+(b-o)*(1.-f.x)+(e-o)*(1.-f.y);
        }
        ` +
        shader.vertexShader.replace(
          '#include <begin_vertex>',
          `#include <begin_vertex>
          vec2 at=(modelMatrix*vec4(position,1.)).xz;
          float base=soilAt(at),d=uGround.y;
          vec4 s=snowAt(at,d,false);
          float h=s.x-snowBare(s,d,at)*.3-.015;
          if(uTopRange.z>.5){
            // Nothing piles up under a roof, on a doorstep or through a floor.
            vec4 over=vec4(roofAt(at+vec2(.3,.1)),roofAt(at-vec2(.3,.1)),roofAt(at+vec2(-.1,.3)),roofAt(at+vec2(.1,-.3)))-base;
            h*=1.-dot(smoothstep(vec4(.05),vec4(.3),over),vec4(.25));
            h-=.1*step(.12,roofAt(at)-base);
          }
          // Thin snow is painted, only a closed cover has a body.
          h-=(1.-smoothstep(.34,.5,d))*.12+(1.-smoothstep(.1,.3,base))*.4;
          transformed.y=base+h-modelMatrix[3].y;
          vSnow=vec3(at.x,base+h,at.y);`
        )
      shader.fragmentShader =
        'varying vec3 vSnow;uniform sampler2D uFine;uniform float uRich;\n#define LOOK(s,p) texture2D(s,p)\n' +
        lead +
        snowPars +
        shader.fragmentShader
          .replace(
            '#include <map_fragment>',
            `
            vec2 ground=vSnow.xz;
            float grain=texture2D(uFine,ground*.134).a-.5;
            vec4 lies=snowAt(ground,uGround.y,vViewPosition.z<30.);
            snowHeight=lies.x;
            diffuseColor.rgb=snowTint(lies,ground,grain);`
          )
          .replace('#include <normal_fragment_begin>', '#include <normal_fragment_begin>\n' + snowNormal('vSnow'))
          .replace('#include <emissivemap_fragment>', snowGlow('1.', 'vSnow', 'uGloom'))
    }
  }
  /** Copy the ground after it was laid or levelled. */
  level() {
    const at = this.land.terrain.geometry.attributes.position
    const out = this.heights.image.data as Float32Array
    for (let i = 0; i < out.length; i++) out[i] = at.getY(i)
    this.heights.needsUpdate = true
  }
  private lay(spacing: number) {
    if (spacing === this.spacing) return
    this.spacing = spacing
    this.clear()
    this.geometry?.dispose()
    const n = Math.round(cell / spacing)
    const geo = (this.geometry = new T.PlaneGeometry(cell, cell, n, n))
    geo.rotateX(-Math.PI / 2)
    geo.boundingSphere = new T.Sphere(new T.Vector3(), cell * 0.75)
    for (let i = 0; i < 49; i++) {
      const m = new T.Mesh(geo, this.material)
      m.receiveShadow = true
      m.raycast = () => {}
      this.add(m)
    }
  }
  /** Seven by seven fields around the point looked at. */
  follow(x: number, z: number, distance: number, depth: number, level: number) {
    this.visible = level >= 2 && depth > 0.36 && distance < 60
    if (!this.visible) return
    this.rich.value = level
    this.lay(level > 2 ? 0.2 : 0.28)
    const cx = Math.floor(x / cell),
      cz = Math.floor(z / cell)
    const { x0, z0, w, h } = this.land.g
    this.children.forEach((m, i) => {
      const at = [(cx + (i % 7) - 2.5) * cell, (cz + Math.floor(i / 7) - 2.5) * cell]
      m.visible = at[0] > x0 && at[0] < x0 + w && at[1] > z0 && at[1] < z0 + h
      if (!m.visible || (m.position.x === at[0] && m.position.z === at[1])) return
      m.position.set(at[0], this.land.y(at[0], at[1]), at[1])
      m.updateMatrixWorld()
    })
  }
  dispose() {
    this.geometry?.dispose()
    this.heights.dispose()
    this.material.dispose()
  }
}
