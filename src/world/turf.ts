import * as T from 'three'
import type { Land } from './land'
import type { Snowfield } from './snowfield'
import { soil } from './snowfield'
import { translucent, type FloraPaint } from './canopy'
import { gustField } from './climate'
import { Random, tau } from './random'
import { eyeLayer } from './visibility'
import type { Level } from './quality'

/** The short grass of the meadows near the eye. The ground map knows where
 * grass grows, how green it is and where feet and wheels have worn it down;
 * the blades only read it. A few hundred equal squares are laid out around
 * the eye in every picture, so nothing has to be planted or stored, and the
 * blades sink into the painted ground before they become finer than a pixel. */

const side = 2,
  blades = 2100,
  /** The squares far away are drawn with this part of their blades. */
  sparse = 0.42,
  most = 700
/** How far from the eye the last blades stand, by the level of the flora. */
const reaches = [18, 24, 31, 38]

/** One square of blades in random order: any first part of them is a
 * thinner lawn of the same kind. */
function square() {
  const r = new Random(5147)
  const at = new Float32Array(blades * 4 * 3),
    blade = new Float32Array(blades * 4 * 4),
    index = new Uint16Array(blades * 6)
  // Tufts of a handful, with single blades between them. The tufts are
  // dealt out in turn, so a thinner lawn loses blades and not tufts.
  const tufts = Array.from({ length: 330 }, () => [r.n(0, side), r.n(0, side)])
  for (let i = 0; i < blades; i++) {
    const [u, v] = tufts[i % tufts.length],
      loose = r.chance(0.3) ? 0.3 : 0.055
    const x = u + r.n(-loose, loose),
      z = v + r.n(-loose, loose),
      turn = r.n(0, tau),
      high = r.n(0.55, 1.25)
    for (let k = 0; k < 4; k++) {
      const n = i * 4 + k
      // Two feet, one shoulder, one tip.
      at.set([x, [0, 0, 0.56, 1][k], z], n * 3)
      blade.set([[-1, 1, 0.62, 0][k], turn, high, (i + 0.5) / blades], n * 4)
    }
    index.set(
      [0, 1, 2, 0, 2, 3].map(k => i * 4 + k),
      i * 6
    )
  }
  return { at, blade, index }
}

const head = `
${gustField}
attribute vec4 blade,plot;
uniform sampler2D uPaint,uFoliage,uClouds,uLamps;
uniform vec4 uYear,uField,uGround,uLeaf;
uniform vec3 uGlow,uPools[16];
uniform vec2 uSpan;
uniform float uReach,uPixel,uSway,uWet;
varying vec3 vTurf,vLamp;
${soil}
`
const grow = `
  vec2 local=position.xz;
  if(plot.z>1.5)local=${side.toFixed(1)}-local;
  if(mod(plot.z,2.)>.5)local=vec2(local.y,${side.toFixed(1)}-local.x);
  vec2 root=plot.xy+local;
  vec2 where=(root-uField.xy)*uSpan;
  vec3 paint=textureLod(uPaint,where,.6).rgb;
  float y=soilAt(root);
  // The ground is level enough within a step; its slope tilts the light.
  const float e=.4;
  vec2 fall=vec2(soilAt(root+vec2(e,0.))-y,soilAt(root+vec2(0.,e))-y)/e;
  vec3 above=normalize(vec3(-fall.x,1.,-fall.y));
  float away=distance(cameraPosition,vec3(root.x,y,root.y));
  float green=smoothstep(.012,.075,paint.g-paint.r);
  vec4 wide=textureLod(uClouds,root*.0121+.2,0.),fine=textureLod(uClouds,root*.083,0.);
  // Thinner towards the edge of the circle, but each blade a little wider.
  float dense=(1.-smoothstep(.3,1.,away/uReach))*mix(.45,1.,smoothstep(.25,.6,fine.g))*green;
  float stands=clamp((dense-blade.w)*9.,0.,1.)*step(.14,y)*(1.-smoothstep(.45,.8,length(fall)));
  // Dormant from late autumn until it greens after the thaw, then buried.
  float f=uLeaf.x,rest=f>.5?smoothstep(.7,.82,f):1.-smoothstep(0.,.1,f);
  float tall=(.05+.1*fine.r)*blade.z*mix(1.,.62,rest)*mix(.55,1.,green)*stands;
  tall=max(0.,tall-uGround.y*.32);
  float up=position.y;
  float gust=gustAt(root),flex=up*up;
  vec2 way=vec2(sin(blade.y),cos(blade.y));
  float push=uSway*(.12+.62*gust)*(.45+1.5*uWind.z)*(.72+.28*sin(dot(root,vec2(1.7,1.3))+uWind.w*4.1+blade.y));
  vec2 lean=way*(.22+.35*fine.b)*flex+uWind.xy*push*flex;
  float wide1=max(.0105,uPixel*away*.62)*(1.+.7*smoothstep(.2,.8,away/uReach));
  vec3 grown=vec3(root.x,y-.012*step(up,.01),root.y);
  if(tall>.004){
    grown.xz+=vec2(way.y,-way.x)*blade.x*wide1*.5+lean*tall;
    grown.y+=up*tall*(1.-.24*dot(lean,lean));
  }
  // The colours of the ground itself, see cover in sward.ts.
  vec3 tone=paint*mix(vec3(1.),vec3(.94,.976,.93),uYear.x);
  tone*=mix(vec3(1.),vec3(1.262,.901,.72),clamp(.35+.6*fine.b,0.,1.)*uYear.y);
  tone*=mix(vec3(1.),mix(vec3(.80,.95,.98),vec3(1.21,1.07,.80),wide.r),mix(.8,.2,uYear.z));
  tone*=1.-textureLod(uFoliage,where,0.).g*mix(.45,1.,uYear.w)*vec3(.547,.478,.359);
  tone*=1.-uWet*.2;
  float own=fract(blade.w*431.7);
  tone*=mix(vec3(1.),mix(vec3(.86,.98,.9),vec3(1.13,1.08,.84),own),.8);
  vTurf=tone*mix(.8,1.45,up)*(1.+uWind.z*.3*(gust-.4)*(.4+up));
  vLamp=vec3(0.);
  if(uGlow.r+uPools[0].z>0.){
    float torch=0.;
    for(int i=0;i<16;i++){
      if(uPools[i].z<=0.)break;
      vec2 off=root-uPools[i].xy;
      float lit=max(0.,1.-dot(off,off)*uPools[i].z);
      torch+=lit*lit;
    }
    vLamp=uGlow*textureLod(uLamps,where,0.).rgb+vec3(1.,.36,.07)*torch*.62/(1.+.55*torch);
    vLamp*=1.36;
  }
  vec3 objectNormal=normalize(above+vec3(way.x,0.,way.y)*.28);
`

export class Turf extends T.Group {
  private readonly material = new T.MeshLambertMaterial({ side: T.DoubleSide })
  private readonly rings: { mesh: T.Mesh<T.InstancedBufferGeometry>; plots: T.InstancedBufferAttribute }[]
  private readonly reach = { value: 0 }
  private readonly pixel = { value: 0.001 }
  private readonly glow = { value: new T.Color() }
  private readonly frustum = new T.Frustum()
  private readonly combined = new T.Matrix4()
  private readonly ball = new T.Sphere(new T.Vector3(), side * 0.8)
  constructor(
    private readonly land: Land,
    snowfield: Snowfield,
    paint: FloraPaint
  ) {
    super()
    const { at, blade, index } = square()
    this.rings = [1, sparse].map(part => {
      const g = new T.InstancedBufferGeometry()
      g.setAttribute('position', new T.BufferAttribute(at, 3))
      g.setAttribute('blade', new T.BufferAttribute(blade, 4))
      g.setIndex(new T.BufferAttribute(index.subarray(0, Math.floor(blades * part) * 6), 1))
      const plots = new T.InstancedBufferAttribute(new Float32Array(most * 4), 4).setUsage(T.DynamicDrawUsage)
      g.setAttribute('plot', plots)
      g.instanceCount = 0
      const mesh = new T.Mesh(g, this.material)
      mesh.name = 'turf'
      mesh.frustumCulled = false
      mesh.receiveShadow = true
      mesh.layers.set(eyeLayer)
      this.add(mesh)
      return { mesh, plots }
    })
    const { material } = land.terrain
    this.material.onBeforeCompile = shader => {
      Object.assign(shader.uniforms, land.air!.uniforms, {
        uHeights: { value: snowfield.heights },
        uPaint: { value: material.map },
        uFoliage: { value: land.shore },
        uLamps: { value: material.emissiveMap },
        uPools: land.pools,
        uYear: land.year,
        uLeaf: paint.leaf,
        uSway: paint.sway,
        uGlow: this.glow,
        uReach: this.reach,
        uPixel: this.pixel,
      })
      shader.vertexShader =
        head +
        shader.vertexShader
          .replace('#include <beginnormal_vertex>', grow)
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
  /** Lay out the squares the camera can see. `pixel` is its size at one metre. */
  follow(camera: T.PerspectiveCamera, level: Level, pixel: number, snow: number) {
    const { x, y, z } = camera.position,
      reach = (this.reach.value = reaches[level])
    const over = y - this.land.y(x, z)
    this.visible = over < reach * 0.95 && snow < 0.5
    if (!this.visible) return
    this.pixel.value = pixel
    const { emissive, emissiveIntensity } = this.land.terrain.material
    this.glow.value.copy(emissive).multiplyScalar(emissiveIntensity)
    this.frustum.setFromProjectionMatrix(
      this.combined.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse)
    )
    const { x0, z0, w, h } = this.land.g
    const from = (v: number, low: number) => Math.max(Math.ceil(low / side), Math.floor((v - reach) / side)),
      to = (v: number, high: number) => Math.min(Math.floor(high / side) - 1, Math.floor((v + reach) / side))
    const counts = [0, 0]
    for (let j = from(z, z0), last = to(z, z0 + h - 1); j <= last; j++)
      for (let i = from(x, x0), end = to(x, x0 + w - 1); i <= end; i++) {
        const c = this.ball.center.set((i + 0.5) * side, 0, (j + 0.5) * side)
        c.y = this.land.y(c.x, c.z)
        const away = c.distanceTo(camera.position)
        if (c.y < 0 || away > reach + side * 0.7 || !this.frustum.intersectsSphere(this.ball)) continue
        // Where the shader leaves less than the sparse part, draw no more.
        const ring = away - side * 0.7 > reach * 0.62 ? 1 : 0
        if (counts[ring] >= most) continue
        const turn = Math.abs((i * 7 + j * 13 + ((i * j) % 5)) % 4)
        this.rings[ring].plots.setXYZW(counts[ring]++, i * side, j * side, turn, 0)
      }
    this.rings.forEach(({ mesh, plots }, k) => {
      mesh.geometry.instanceCount = counts[k]
      mesh.visible = counts[k] > 0
      plots.clearUpdateRanges()
      plots.addUpdateRange(0, counts[k] * 4)
      plots.needsUpdate = true
    })
  }
  dispose() {
    for (const { mesh } of this.rings) mesh.geometry.dispose()
    this.material.dispose()
  }
}
