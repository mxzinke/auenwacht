import * as T from 'three'
import type { Land } from './land'
import type { Snowfield } from './snowfield'
import type { Renderer } from '../gpu/renderer'
import type { Recipe } from '../gpu/kernel'
import { Notes, Pool, Tally } from '../gpu/buffers'
import { translucent, type FloraPaint } from './canopy'
import { Random, tau } from './random'
import { eyeLayer } from './visibility'
import type { Level } from './quality'

/** The short grass of the meadows near the eye. The ground map knows where
 * grass grows, how green it is and where feet and wheels have worn it down;
 * the blades only read it. A few hundred equal squares are laid out around
 * the eye in every picture, so nothing has to be planted or stored, and the
 * blades sink into the painted ground before they become finer than a pixel.
 *
 * The graphics card goes through all blades of these squares once, bends
 * those that stand in view and writes them down. Only they are drawn. */

const side = 2,
  blades = 2112,
  /** Blades one group works through. */
  hand = 64,
  most = 700,
  /** Blades in view at most. */
  crop = 150000
/** How far from the eye the last blades stand, by the level of the flora. */
const reaches = [18, 24, 31, 38]

/** One square of blades in random order: any first part of them is a
 * thinner lawn of the same kind. */
function square() {
  const r = new Random(5147)
  const all = new Float32Array(blades * 4)
  // Tufts of a handful, with single blades between them. The tufts are
  // dealt out in turn, so a thinner lawn loses blades and not tufts.
  const tufts = Array.from({ length: 330 }, () => [r.n(0, side), r.n(0, side)])
  for (let i = 0; i < blades; i++) {
    const [u, v] = tufts[i % tufts.length],
      loose = r.chance(0.3) ? 0.3 : 0.055
    all.set([u + r.n(-loose, loose), v + r.n(-loose, loose), r.n(0, tau), r.n(0.55, 1.25)], i * 4)
  }
  return all
}

const grow: Recipe = {
  name: 'turf',
  values: {
    uView: 'mat4x4f',
    uEye: 'vec3f',
    uReach: 'f32',
    uField: 'vec4f',
    uGround: 'vec4f',
    uYear: 'vec4f',
    uLeaf: 'vec4f',
    uWind: 'vec4f',
    uGlow: 'vec3f',
    uPixel: 'f32',
    uSpan: 'vec2f',
    uSway: 'f32',
    uWet: 'f32',
    uPools: 'array<vec4f,16>',
  },
  reads: { heights: 'exact', paint: 'smooth', foliage: 'smooth', clouds: 'smooth', lamps: 'smooth' },
  stores: {
    lawn: { type: 'array<vec4f>' },
    plots: { type: 'array<vec4f>' },
    tally: { type: 'array<atomic<u32>>', write: true },
    foot: { type: 'array<vec4f>', write: true },
    form: { type: 'array<vec4f>', write: true },
    tone: { type: 'array<vec4f>', write: true },
    glow: { type: 'array<vec4f>', write: true },
  },
  code: `
fn soil(p:vec2i,edge:vec2i)->f32{return textureLoad(heights,clamp(p,vec2i(0),edge),0).r;}
/* The ground exactly as its triangles run, and which way it falls. */
fn ground(p:vec2f)->vec3f{
  let edge=vec2i(textureDimensions(heights))-1;let q=(p-u.uField.xy)*u.uSpan*vec2f(edge);
  let c=vec2i(floor(q));let f=fract(q);
  let b=soil(c+vec2i(0,1),edge);let e=soil(c+vec2i(1,0),edge);let each=u.uSpan*vec2f(edge);
  if(f.x+f.y<1.){
    let a=soil(c,edge);
    return vec3f(a+(e-a)*f.x+(b-a)*f.y,(e-a)*each.x,(b-a)*each.y);
  }
  let o=soil(c+1,edge);
  return vec3f(o+(b-o)*(1.-f.x)+(e-o)*(1.-f.y),(o-b)*each.x,(o-e)*each.y);
}
fn gustAt(p:vec2f)->f32{
  let d=u.uWind.xy;let along=dot(p,d)*.3-u.uWind.w;let across=dot(p,vec2f(-d.y,d.x));
  return smoothstep(-.6,1.1,sin(along+.33*sin(across*.11-u.uWind.w*.37))+.55*sin(.47*along+across*.083-u.uWind.w*.29));
}
@compute @workgroup_size(${hand}) fn main(@builtin(workgroup_id) id:vec3u,@builtin(local_invocation_index) i:u32){
  let plot=plots[id.y];let n=id.x*${hand}u+i;let rank=(f32(n)+.5)/${blades}.;
  if(rank>plot.w){return;}
  let blade=lawn[n];
  var local=blade.xy;
  if(plot.z>1.5){local=${side}.-local;}
  if((i32(plot.z)&1)==1){local=vec2f(local.y,${side}.-local.x);}
  let root=plot.xy+local;let at=(root-u.uField.xy)*u.uSpan;
  let own=textureSampleLevel(paint,paint_s,at,.6).rgb;
  let green=smoothstep(.012,.075,own.g-own.r);
  if(green<=rank){return;}
  let g=ground(root);
  let y=g.x;let away=distance(u.uEye,vec3f(root.x,y,root.y));
  let there=u.uView*vec4f(root.x,y+.08,root.y,1.);
  if(any(abs(there.xy)>vec2f(there.w*1.02+.15))||there.w<0.||y<.14){return;}
  let fine=textureSampleLevel(clouds,clouds_s,root*.083,0.);
  // Thinner towards the edge of the circle, but each blade a little wider.
  let dense=(1.-smoothstep(.3,1.,away/u.uReach))*mix(.45,1.,smoothstep(.25,.6,fine.g))*green;
  let stands=clamp((dense-rank)*9.,0.,1.)*(1.-smoothstep(.45,.8,length(g.yz)));
  // Dormant from late autumn until it greens after the thaw, then buried.
  let f=u.uLeaf.x;let rest=select(1.-smoothstep(0.,.1,f),smoothstep(.7,.82,f),f>.5);
  let tall=(.05+.1*fine.r)*blade.w*mix(1.,.62,rest)*mix(.55,1.,green)*stands-u.uGround.y*.32;
  if(tall<=.004){return;}
  let slot=atomicAdd(&tally[1],1u);
  if(slot>=${crop}u){return;}
  let gust=gustAt(root);let way=vec2f(sin(blade.z),cos(blade.z));
  let push=u.uSway*(.12+.62*gust)*(.45+1.5*u.uWind.z)*(.72+.28*sin(dot(root,vec2f(1.7,1.3))+u.uWind.w*4.1+blade.z));
  let lean=(way*(.22+.35*fine.b)+u.uWind.xy*push)*tall;
  let wide=max(.0105,u.uPixel*away*.62)*(1.+.7*smoothstep(.2,.8,away/u.uReach))*.5;
  foot[slot]=vec4f(root.x,y,root.y,tall);
  form[slot]=vec4f(lean,vec2f(way.y,-way.x)*wide);
  // The colours of the ground itself, see cover in sward.ts.
  var hue=own*mix(vec3f(1.),vec3f(.94,.976,.93),u.uYear.x);
  hue*=mix(vec3f(1.),vec3f(1.262,.901,.72),clamp(.35+.6*fine.b,0.,1.)*u.uYear.y);
  let broad=textureSampleLevel(clouds,clouds_s,root*.0121+.2,0.).r;
  hue*=mix(vec3f(1.),mix(vec3f(.80,.95,.98),vec3f(1.21,1.07,.80),broad),mix(.8,.2,u.uYear.z));
  hue*=1.-textureSampleLevel(foliage,foliage_s,at,0.).g*mix(.45,1.,u.uYear.w)*vec3f(.547,.478,.359);
  hue*=1.-u.uWet*.2;
  hue*=mix(vec3f(1.),mix(vec3f(.86,.98,.9),vec3f(1.13,1.08,.84),fract(rank*431.7)),.8);
  tone[slot]=vec4f(hue,u.uWind.z*.3*(gust-.4));
  var lit=vec3f(0.);
  if(u.uGlow.r+u.uPools[0].z>0.){
    var torch=0.;
    for(var k=0;k<16;k++){
      let p=u.uPools[k];
      if(p.z<=0.){break;}
      let off=root-p.xy;let near=max(0.,1.-dot(off,off)*p.z);
      torch+=near*near;
    }
    lit=1.36*(u.uGlow*textureSampleLevel(lamps,lamps_s,at,0.).rgb+vec3f(1.,.36,.07)*torch*.62/(1.+.55*torch));
  }
  // The slope tilts the light. Two axes fit into one number, the third
  // follows from them.
  let up=normalize(normalize(vec3f(-g.y,1.,-g.z))+vec3f(way.x,0.,way.y)*.28);
  let flat=round((up.xz*.5+.5)*4095.);
  glow[slot]=vec4f(lit,flat.x+flat.y*4096.);
}`,
}

const head = `
attribute vec4 aFoot,aForm,aTone,aGlow;
varying vec3 vTurf,vLamp;
`
const bend = `
  float up=position.y,flex=up*up;
  vec3 grown=aFoot.xyz;
  grown.xz+=aForm.zw*position.x+aForm.xy*flex;
  vec2 lean=aForm.xy/aFoot.w*flex;
  grown.y+=up*aFoot.w*(1.-.24*dot(lean,lean))-.012*step(up,.01);
  vTurf=aTone.rgb*mix(.8,1.45,up)*(1.+aTone.a*(.4+up));
  vLamp=aGlow.rgb;
  vec2 tilt=vec2(mod(aGlow.a,4096.),floor(aGlow.a/4096.))/2047.5-1.;
  vec3 objectNormal=vec3(tilt.x,sqrt(max(0.,1.-dot(tilt,tilt))),tilt.y);
`

export class Turf extends T.Group {
  private readonly material = new T.MeshLambertMaterial({ side: T.DoubleSide })
  private readonly mesh: T.Mesh<T.InstancedBufferGeometry>
  private readonly lawn = new Notes(square(), 4)
  private readonly plots = new Notes(new Float32Array(most * 4), 4)
  private readonly tally = new Tally(6)
  private readonly glow = new T.Color()
  private readonly frustum = new T.Frustum()
  private readonly combined = new T.Matrix4()
  private readonly ball = new T.Sphere(new T.Vector3(), side * 0.8)
  constructor(
    private readonly land: Land,
    private readonly snowfield: Snowfield,
    private readonly paint: FloraPaint
  ) {
    super()
    const g = new T.InstancedBufferGeometry()
    // Two feet, one shoulder, one tip.
    const corners = [-1, 0, 0, 1, 0, 0, 0.62, 0.56, 0, 0, 1, 0]
    g.setAttribute('position', new T.BufferAttribute(new Float32Array(corners), 3))
    g.setIndex([0, 1, 2, 0, 2, 3])
    for (const name of ['aFoot', 'aForm', 'aTone', 'aGlow']) g.setAttribute(name, new Pool(crop))
    g.setIndirect(this.tally as never)
    g.instanceCount = 1
    this.mesh = new T.Mesh(g, this.material)
    this.mesh.name = 'turf'
    this.mesh.frustumCulled = false
    this.mesh.receiveShadow = true
    this.mesh.layers.set(eyeLayer)
    this.add(this.mesh)
    this.material.onBeforeCompile = shader => {
      shader.vertexShader =
        head +
        shader.vertexShader
          .replace('#include <beginnormal_vertex>', bend)
          .replace('#include <begin_vertex>', 'vec3 transformed=grown;')
      shader.fragmentShader =
        'varying vec3 vTurf,vLamp;\n' +
        shader.fragmentShader
          .replace('#include <color_fragment>', 'diffuseColor.rgb=vTurf;')
          .replace('#include <lights_lambert_pars_fragment>', translucent.replace('LEAF', 'true'))
          .replace(
            '#include <normal_fragment_begin>',
            '#include <normal_fragment_begin>\nif(!gl_FrontFacing)normal=-normal;'
          )
          .replace(
            '#include <emissivemap_fragment>',
            '#include <emissivemap_fragment>\ntotalEmissiveRadiance+=vLamp*diffuseColor.rgb;'
          )
    }
  }
  /** Lay out the squares the camera can see and let their blades grow.
   * `pixel` is its size at one metre. */
  follow(r: Renderer, camera: T.PerspectiveCamera, level: Level, pixel: number, snow: number) {
    const { x, y, z } = camera.position,
      reach = reaches[level]
    const over = y - this.land.y(x, z)
    this.visible = over < reach * 0.95 && snow < 0.5
    if (!this.visible) return
    this.frustum.setFromProjectionMatrix(
      this.combined.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse)
    )
    const { x0, z0, w, h } = this.land.g
    const from = (v: number, low: number) => Math.max(Math.ceil(low / side), Math.floor((v - reach) / side)),
      to = (v: number, high: number) => Math.min(Math.floor(high / side) - 1, Math.floor((v + reach) / side))
    const list = this.plots.array as Float32Array
    let count = 0,
      full = 0
    for (let j = from(z, z0), last = to(z, z0 + h - 1); j <= last; j++)
      for (let i = from(x, x0), end = to(x, x0 + w - 1); i <= end; i++) {
        const c = this.ball.center.set((i + 0.5) * side, 0, (j + 0.5) * side)
        c.y = this.land.y(c.x, c.z)
        const away = c.distanceTo(camera.position)
        if (c.y < 0 || away > reach + side * 0.7 || !this.frustum.intersectsSphere(this.ball)) continue
        if (count >= most) continue
        // The part of the blades that can stand at this distance at all.
        const part = 1 - T.MathUtils.smoothstep((away - side * 0.8) / reach, 0.3, 1)
        if (part <= 0) continue
        list[count * 4] = i * side
        list[count * 4 + 1] = j * side
        list[count * 4 + 2] = Math.abs((i * 7 + j * 13 + ((i * j) % 5)) % 4)
        list[count * 4 + 3] = part
        full = Math.max(full, part)
        count++
      }
    this.visible = count > 0
    if (!count) return
    this.plots.clearUpdateRanges()
    this.plots.addUpdateRange(0, count * 4)
    this.plots.needsUpdate = this.tally.needsUpdate = true
    const air = this.land.air!.uniforms,
      { material } = this.land.terrain
    r.compute(
      grow,
      Math.ceil((full * blades) / hand),
      count,
      [this.snowfield.heights, material.map!, this.land.shore, air.uClouds.value, material.emissiveMap!],
      {
        uView: this.combined,
        uEye: camera.position,
        uReach: reach,
        uField: air.uField.value,
        uGround: air.uGround.value,
        uYear: this.land.year.value,
        uLeaf: this.paint.leaf.value,
        uWind: air.uWind.value,
        uGlow: this.glow.copy(material.emissive).multiplyScalar(material.emissiveIntensity),
        uPixel: pixel,
        uSpan: air.uSpan.value,
        uSway: this.paint.sway.value,
        uWet: air.uWet.value,
        uPools: this.land.pools.value,
      },
      [],
      [
        this.lawn,
        this.plots,
        this.tally,
        ...['aFoot', 'aForm', 'aTone', 'aGlow'].map(n => this.mesh.geometry.attributes[n] as T.BufferAttribute),
      ]
    )
  }
  dispose() {
    this.mesh.geometry.dispose()
    this.material.dispose()
  }
}
