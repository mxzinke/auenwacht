import * as T from 'three'
import type { Renderer } from '../gpu/renderer'
import { strip, restore } from './transfer'
import type { Land } from './land'
import { mirrorLayer } from './visibility'
import { tau, Random } from './random'
import { skyDome, type Air } from './air'
import { gustField } from './climate'

/** One seamless field of wave derivatives. Two rotated readings at distinct
 * speeds give a changing normal without evaluating a noise stack per pixel. */
function waveField() {
  const n = 256,
    mask = n - 1
  const waves = new Float32Array(n * n)
  const r = new Random(9348)
  for (let i = 0; i < 32; i++) {
    const a = Math.round(r.n(1, 4 + i * 0.35)),
      b = Math.round(r.n(-3, 4 + i * 0.69))
    const offset = r.n(-3.14, 3.14)
    for (let j = 0; j < n; j++)
      for (let k = 0; k < n; k++)
        waves[j * n + k] += Math.sin(((j * a + k * b) * tau) / n + offset) * Math.exp(-i * 0.043)
  }
  const bytes = new Uint8ClampedArray(n * n * 4)
  for (let j = 0; j < n; j++)
    for (let k = 0; k < n; k++) {
      const p = j * n + k
      const a = waves[j * n + ((k + 1) & mask)] - waves[j * n + ((k - 1) & mask)]
      const b = waves[((j + 1) & mask) * n + k] - waves[((j - 1) & mask) * n + k]
      bytes[p * 4] = 128 + a * 59
      bytes[p * 4 + 1] = 128 + b * 69
      bytes[p * 4 + 2] = 128 + waves[p] * 28
      bytes[p * 4 + 3] = r.n(0, 255)
    }
  return new Uint8Array(bytes.buffer)
}
function waves(data: Uint8Array) {
  const t = new T.DataTexture(data, 256, 256)
  t.wrapS = t.wrapT = T.RepeatWrapping
  t.magFilter = T.LinearFilter
  t.minFilter = T.LinearMipmapLinearFilter
  t.generateMipmaps = true
  t.needsUpdate = true
  return t
}

function waterShape(land: Land) {
  const { w, h, x0, z0 } = land.g
  const factor = land.march ? 1 : 2
  const geo = new T.PlaneGeometry(w - 1, h - 1, (w - 1) * factor, (h - 1) * factor)
  geo.rotateX(-Math.PI / 2)
  geo.translate(x0 + (w - 1) / 2, 0.05, z0 + (h - 1) / 2)
  const p = geo.getAttribute('position'),
    depth = new Float32Array(p.count)
  for (let i = 0; i < p.count; i++) depth[i] = 0.05 - land.y(p.getX(i), p.getZ(i))
  geo.setAttribute('depth', new T.BufferAttribute(depth, 1))
  const indices: number[] = [],
    idx = geo.index!.array
  for (let i = 0; i < idx.length; i += 3) {
    if (Math.max(depth[idx[i]], depth[idx[i + 1]], depth[idx[i + 2]]) > -0.18)
      indices.push(idx[i], idx[i + 1], idx[i + 2])
  }
  geo.setIndex(indices)
  return geo
}
export function waterSeed(land: Land) {
  return { shape: strip(waterShape(land)), waves: waveField() }
}
export function water(land: Land, air: Air, seed?: ReturnType<typeof waterSeed>) {
  const { w, h, x0, z0 } = land.g
  const geo = seed ? restore(seed.shape) : waterShape(land)
  const mat = new T.ShaderMaterial({
    uniforms: {
      ...air.uniforms,
      uTime: { value: 0 },
      uDetail: { value: 1 },
      uLight: { value: 1 },
      uWaves: { value: waves(seed?.waves ?? waveField()) },
      uGlass: { value: null },
      uMirror: { value: new T.Matrix4() },
      uReflect: { value: 0 },
      uFar: { value: new T.Vector2() },
      uBounds: { value: new T.Vector4(x0, z0, w - 1, h - 1) },
      uGround: { value: land.terrain.material.map },
      uCanopy: { value: land.shore },
      uBridge: { value: land.river },
    },
    vertexShader: `
    attribute float depth;
    uniform float uTime,uDetail;
    uniform vec4 uWind;
    varying float vDepth;
    varying vec3 vSurface;
    void main(){
      vSurface=position;
      float breeze=sin(position.x*1.217+position.z*2.7-uTime*1.43)+.58*sin(position.z*4.77-uTime*1.7);
      float y=(.008+.022*uWind.z)*breeze*smoothstep(.03,.87,depth)*min(1.,uDetail*.53);
      vSurface.y+=y;
      vDepth=depth+y;
      gl_Position=projectionMatrix*modelViewMatrix*vec4(vSurface,1.);
    }`,
    fragmentShader: `
    uniform sampler2D uWaves, uGlass, uGround, uCanopy, uClouds;
    uniform mat4 uMirror;
    uniform vec4 uBounds;
    uniform vec4 uCover;
    ${gustField}
    uniform vec3 uSun,uSunlight,uMist;
    uniform vec2 uFar;
    uniform float uLight,uTime,uDetail,uReflect,uNight,uRain;
    uniform bool uBridge;
    varying float vDepth;
    varying vec3 vSurface;
    ${skyDome}
    float rings(vec2 p,float t){
      float s=0.;
      for(int i=0;i<2;i++){
        vec2 q=p*(1.9+float(i)*.8)+float(i)*7.3;
        vec2 cell=floor(q),f=fract(q)-.5;
        float h=fract(sin(dot(cell,vec2(12.9898,78.233)))*43758.5453);
        float k=fract(t*1.1+h);
        f-=(vec2(h,fract(h*17.))-.5)*.5;
        s+=(1.-smoothstep(.0,.055,abs(length(f)-k*.4)))*(1.-k);
      }
      return s;
    }

    // An alternate sky and canopy for the lighter settings and for the
    // extreme outer edge of the mirror, where refraction can leave the frame.
    vec3 grove(vec2 p, vec3 ray, vec3 sky, vec2 curl){
      vec2 slope=ray.xz/max(.173,ray.y);
      float shade=0.;
      float samples=uDetail<.5?4.:8.;
      for(int i=1;i<=8;i++){
        if(float(i)>samples)break;
        float h=7.6*float(i)/samples;
        vec2 q=p+slope*h+curl*.38;
        float z=texture2D(uCanopy,(q-uBounds.xy)/uBounds.zw).r*12.;
        shade=max(shade,smoothstep(-.653,.782,z-h));
      }
      vec3 colour=mix(sky,vec3(.03,.066,.032)*uLight*(1.15+curl.x),shade*.814);
      if(uBridge){
        vec2 b=p-vec2(16.,2.5);
        for(int i=1;i<=5;i++){
          float h=float(i)*.426;
          vec2 pos=b+slope*h;
          float span=abs(mod(pos.x+1.645,3.29)-1.645);
          float arch=sqrt(max(0.,1.-span*span*.44))*1.205-.215;
          if(abs(pos.y)<1.17&&abs(pos.x)<5.2&&h<1.48+.53*cos(pos.x*.314)&&h>arch)
            colour=vec3(.085,.108,.103)*uLight;
        }
      }
      return colour;
    }
    void main(){
      vec2 p=vSurface.xz;
      vec3 eye=cameraPosition-vSurface;
      float distanceToEye=length(eye);
      eye=normalize(eye);
      float t=uTime;
      vec2 current=vec2(1.,.32);
      // Cat's paws: the wind roughens the lake in patches that travel with it.
      // Between them, and on a still morning, it lies smooth like glass.
      float blow=smoothstep(.05,.75,uWind.z);
      // The front is the one that bends the grass; the noise frays its edge.
      float front=gustAt(p),paws=max(front*.8,pawsAt(p,front))+.7*(texture2D(uClouds,p*.031-current*t*.004).g-.5);
      float gust=mix(.14,.7,blow)+(.35+.75*blow)*smoothstep(.42,.72,paws);
      float relief=smoothstep(.01,.71,vDepth);
      float clear=1.-smoothstep(27.,98.,distanceToEye);
      vec4 a=texture2D(uWaves,mat2(.79,.613,-.613,.79)*(p*.065-current*.046*t));
      vec4 b=texture2D(uWaves,mat2(.36,-.933,.933,.36)*p*vec2(.153,.089)-vec2(.037,-.048)*t);
      vec2 ripples=(a.xy-.50)+.53*(b.yx-.50);
      if(uDetail>1.5){
        vec4 c=texture2D(uWaves,p*vec2(.274,.346)-vec2(.131,.072)*t+(a.xy-.5)*.032);
        ripples+=(c.rg-.5)*.321*clear;
        // Short chop runs before the wind, its crests lying across it.
        vec2 run=vec2(dot(p,uWind.xy),dot(p,vec2(-uWind.y,uWind.x)));
        vec4 chop=texture2D(uWaves,run*vec2(.62,.21)-vec2(uWind.w*.21,0.)+(b.xy-.5)*.06);
        vec2 shove=(chop.rg-.5)*clear*smoothstep(.3,1.3,gust)*1.3;
        ripples+=uWind.xy*shove.x+vec2(-uWind.y,uWind.x)*shove.y;
      }
      vec2 drift=ripples*(.045+.12*gust)*(.56+.44*relief);
      vec3 normal=normalize(vec3(drift.x,1.,drift.y));
      vec3 ray=reflect(-eye,normal);
      float fresnel=pow(1.-clamp(dot(eye,normal),.0,1.),3.);
      vec3 sky=heaven(normalize(vec3(ray.x,max(ray.y,.03),ray.z)),t)*vec3(.86,.93,.97);
      vec3 reflection=sky;
      if(uReflect>.5){
        vec4 q=uMirror*vec4(vSurface,1.);
        vec2 uv=.5+.5*q.xy/q.w;
        uv+=drift*vec2(.126,.268)*(.46+.52*relief);
        float edge=min(min(uv.x,1.-uv.x),min(uv.y,1.-uv.y));
        vec3 image=texture2D(uGlass,uv).rgb;
        float horizon=smoothstep(.008,.193,length(image-uMist));
        reflection=mix(sky,image,smoothstep(-.002,.049,edge)*horizon);
      }else reflection=grove(p,ray,sky,ripples);
      float depth=max(.0,vDepth+.014*(a.z+b.z-.95));
      // The visible bed is the sand and gravel of this actual beach.
      // Refraction increases with the column of water above it.
      vec2 bottom=(p-uBounds.xy+(drift*2.1-.22*eye.xz)*min(depth,1.))/uBounds.zw;
      vec3 gravel=texture2D(uGround,bottom).rgb;
      float keel=texture2D(uCanopy,bottom).g;
      vec3 shoal=mix(gravel*vec3(.696,.862,.81),vec3(.052,.168,.128),smoothstep(.0,.74,depth));
      vec3 deep=vec3(.009,.062,.076)*(.817+.217*a.z+.159*b.b);
      vec3 body=mix(shoal,deep,smoothstep(.31,1.569,depth))*(1.-keel*.33);
      if(uDetail>1.5){
        float caustic=exp(-19.*abs(a.z+.193*b.z-.611));
        float lace=exp(-16.*abs(b.y+.279*a.r-.644));
        body+=vec3(.074,.141,.116)*caustic*(.53+lace)*smoothstep(.025,.19,depth)*(1.-smoothstep(.32,1.363,depth));
      }
      if(uBridge)body*=1.-.565*(1.-smoothstep(1.213,1.81,abs(p.y-2.27)))*(1.-smoothstep(5.1,5.63,abs(p.x-16.14)));
      body*=uLight;
      float mirror=(.167+.227*relief+.552*fresnel)*(.6+.4*smoothstep(.01,.316,depth));
      vec3 colour=mix(body,reflection,min(.915,mirror));
      // The low sun lays a broken road of light across the lake.
      vec3 facet=normalize(vec3(drift.x*2.3,1.,drift.y*2.3));
      float gleam=max(0.,dot(reflect(-eye,facet),uSun));
      float road=pow(gleam,340.)*5.5+pow(gleam,38.)*.3;
      colour+=uSunlight*road*(.35+.65*clear)*(1.-uNight*.55)*(.3+.7*uLight);
      // Small waves run up the gravel and leave a torn seam of foam behind.
      float lace=texture2D(uClouds,p*.107+drift*.29).g;
      float torn=smoothstep(.5,.72,lace+.18*(a.z-.5));
      float swash=fract(t*.16+lace*1.7);
      float reach=mix(.24,.035,smoothstep(0.,.7,swash));
      float hem=(1.-smoothstep(.0,.05,abs(depth-reach-.05*(b.z-.5))))*(1.-smoothstep(.55,1.,swash));
      hem=max(hem*(.35+.65*blow),(1.-smoothstep(.0,.05,abs(depth-.05)))*.5);
      colour=mix(colour,vec3(.62,.68,.66)*uLight,hem*torn*.62);
      if(uRain>.02)colour+=uMist*rings(p,t)*uRain*.34*clear;
      colour=mix(colour,uMist,smoothstep(uFar.x,uFar.y,distanceToEye));
      gl_FragColor=vec4(colour,.92);
      #include <tonemapping_fragment>
      #include <colorspace_fragment>
    }`,
  })
  return new T.Mesh(geo, mat)
}

/** One shared horizontal plane covers all the lakes. Its oblique near
 * clipping plane rejects the submerged bed. Only spend a mirror pass
 * when a visible piece of water is in front of the current camera. */
export class WaterMirror {
  private readonly target = new T.RenderTarget(1, 1, { depthBuffer: true, type: T.HalfFloatType })
  private readonly view = new T.PerspectiveCamera()
  private readonly frame = new T.Frustum()
  private readonly combined = new T.Matrix4()
  private readonly normal = new T.Vector3(0, 1, 0)
  private readonly point = new T.Vector3()
  private readonly plane = new T.Plane()
  private readonly wet: T.Box3[]
  private readonly clip = new T.Vector4()
  private readonly corner = new T.Vector4()
  private readonly crop = new T.Matrix4()
  private last = -10
  private facing = ''
  private lastEye = new T.Vector3()
  private lastRotation = new T.Quaternion()
  private projection = new T.Matrix4()
  private reused = false
  invalidate() {
    this.facing = ''
  }
  private repaint = false
  constructor(
    private mesh: ReturnType<typeof water>,
    private land: Land
  ) {
    this.view.layers.set(0)
    this.view.layers.enable(mirrorLayer)
    const vertices = mesh.geometry.attributes.position
    const areas = new Map<number, T.Box3>(),
      idx = mesh.geometry.index!.array
    const depth = mesh.geometry.attributes.depth
    for (let j = 0; j < idx.length; j += 3) {
      if (Math.max(depth.getX(idx[j]), depth.getX(idx[j + 1]), depth.getX(idx[j + 2])) < -0.025) continue
      const x = vertices.getX(idx[j]),
        z = vertices.getZ(idx[j])
      const key = Math.floor(x / 3) * 1024 + Math.floor(z / 3)
      let box = areas.get(key)
      if (!box) areas.set(key, (box = new T.Box3()))
      for (let k = 0; k < 3; k++) box.expandByPoint(this.point.fromBufferAttribute(vertices, idx[j + k]))
    }
    this.wet = Array.from(areas.values(), b => b.expandByScalar(0.024))
  }
  /** Crop the reflection at the actual visible banks. The shader continues
   * to address the full image. Align the cropped projection to texels and
   * leave a gutter for ripple displacement and bilinear sampling. */
  private banks(cam: T.PerspectiveCamera, mist: T.Fog, projection: T.Matrix4) {
    let l = 1,
      r = -1,
      b = 1,
      t = -1
    const p = this.corner
    for (const box of this.wet) {
      if (
        box.distanceToPoint(cam.position) > mist.far * 1.35 ||
        !this.frame.intersectsBox(box) ||
        this.land.hidesWater(cam.position, box)
      )
        continue
      for (let i = 0; i < 8; i++) {
        p.set(
          i & 1 ? box.min.x : box.max.x,
          i & 2 ? box.min.y : box.max.y,
          i & 4 ? box.min.z : box.max.z,
          1
        ).applyMatrix4(projection)
        if (p.w <= 0) {
          l = b = -1
          r = t = 1
          break
        }
        l = Math.min(l, p.x / p.w)
        r = Math.max(r, p.x / p.w)
        b = Math.min(b, p.y / p.w)
        t = Math.max(t, p.y / p.w)
      }
      if (l <= -1 && r >= 1 && b <= -1 && t >= 1) break
    }
    if (l > r || b > t) return false
    const { width: w, height: h } = this.target
    const x0 = Math.max(0, Math.floor(w * (0.5 + 0.5 * l - 0.014)) - 2)
    const x1 = Math.min(w, Math.ceil(w * (0.5 + 0.5 * r + 0.014)) + 2)
    const y0 = Math.max(0, Math.floor(h * (0.5 + 0.5 * b - 0.029)) - 2)
    const y1 = Math.min(h, Math.ceil(h * (0.5 + 0.5 * t + 0.029)) + 2)
    const width = x1 - x0,
      height = y1 - y0
    if (width <= 0 || height <= 0) return false
    this.target.scissorTest = true
    this.target.scissor.set(x0, y0, width, height)
    this.target.viewport.copy(this.target.scissor)
    this.crop.makeScale(w / width, h / height, 1)
    this.crop.setPosition((w - x1 - x0) / width, (h - y1 - y0) / height, 0)
    this.view.projectionMatrix.premultiply(this.crop)
    return true
  }
  /** `size` is that of the drawn picture, not of the screen. */
  prepare(size: T.Vector2, cam: T.PerspectiveCamera, mist: T.Fog, t: number, software: boolean) {
    const u = this.mesh.material.uniforms
    u.uTime.value = t
    u.uFar.value.set(mist.near, mist.far)
    u.uReflect.value = 0
    this.repaint = false
    const level = u.uDetail.value
    if (level < (software ? 3 : 2) || cam.position.y < 0.11) {
      if (this.target.width > 1) {
        this.target.setSize(1, 1)
        u.uGlass.value = null
        this.facing = ''
      }
      return
    }
    const m = this.view
    const scale = Math.min(
      software ? 0.46 : level < 3 ? 0.42 : 0.575,
      (software ? 696 : 1430) / Math.max(size.x, size.y)
    )
    const width = Math.ceil(size.x * scale),
      height = Math.ceil(size.y * scale)
    const signature =
      cam.matrixWorld.elements.join(',') +
      ':' +
      cam.fov +
      ':' +
      cam.aspect +
      ':' +
      width +
      ':' +
      height +
      ':' +
      (this.land.terrain.geometry.attributes.position as T.BufferAttribute).version
    this.repaint = this.facing !== signature || t < this.last || t - this.last > (software ? 0.59 : 0.041)
    if (this.facing === signature) {
      if (!this.target.scissorTest) return
      u.uReflect.value = 1
      return this.frame
    }
    // During gentle motion, reproject the previous mirror for one frame.
    // Keep uMirror paired with its texture. A cut, resize, changed shore,
    // fast turn or close pass over water always draws a fresh reflection.
    if (
      !software &&
      !this.reused &&
      this.facing &&
      this.target.scissorTest &&
      t > this.last &&
      t - this.last < 0.035 &&
      width === this.target.width &&
      height === this.target.height &&
      cam.projectionMatrix.equals(this.projection) &&
      cam.position.distanceToSquared(this.lastEye) < Math.min(0.09, 0.0009 * cam.position.y ** 2) &&
      Math.abs(cam.quaternion.dot(this.lastRotation)) > 0.99999
    ) {
      this.reused = true
      u.uReflect.value = 1
      return
    }
    this.reused = false
    this.lastEye.copy(cam.position)
    this.lastRotation.copy(cam.quaternion)
    this.projection.copy(cam.projectionMatrix)
    this.frame.setFromProjectionMatrix(this.combined.multiplyMatrices(cam.projectionMatrix, cam.matrixWorldInverse))
    this.facing = signature
    this.target.scissorTest = false
    m.position.copy(cam.position)
    m.position.y = 0.1 - m.position.y
    m.up.setFromMatrixColumn(cam.matrixWorld, 1).reflect(this.normal)
    m.lookAt(cam.getWorldDirection(this.point).reflect(this.normal).add(m.position))
    m.near = cam.near
    m.far = cam.far
    m.updateMatrixWorld()
    m.projectionMatrix.copy(cam.projectionMatrix)
    const p = m.projectionMatrix.elements
    const plane = this.plane.set(this.normal, -0.034).applyMatrix4(m.matrixWorldInverse)
    const c = this.clip.set(plane.normal.x, plane.normal.y, plane.normal.z, plane.constant)
    const corner = this.corner.set(
      (Math.sign(c.x) + p[8]) / p[0],
      (Math.sign(c.y) + p[9]) / p[5],
      -1,
      (1 + p[10]) / p[14]
    )
    const length = c.dot(corner)
    if (length < 0.00001) {
      this.repaint = false
      return
    }
    c.multiplyScalar(2 / length)
    p[2] = c.x
    p[6] = c.y
    p[10] = c.z + 1
    p[14] = c.w
    const projection = u.uMirror.value.multiplyMatrices(m.projectionMatrix, m.matrixWorldInverse)
    this.target.setSize(width, height)
    if (!this.banks(cam, mist, projection)) return
    m.projectionMatrixInverse.copy(m.projectionMatrix).invert()
    u.uReflect.value = 1
    u.uGlass.value = this.target.texture
    return this.frame.setFromProjectionMatrix(
      this.combined.multiplyMatrices(m.projectionMatrix, m.matrixWorldInverse)
    )
  }
  render(renderer: Renderer, scene: T.Scene) {
    if (!this.repaint) return
    this.repaint = false
    this.last = this.mesh.material.uniforms.uTime.value
    // Include sails, pennants, people and lanterns, but never the water
    // itself: there is no recursive reflection or texture feedback.
    this.mesh.visible = false
    this.view.layers.enable(1)
    renderer.label = 'mirror'
    renderer.setRenderTarget(this.target)
    renderer.clear(scene.background as T.Color, 1)
    renderer.render(scene, this.view)
    renderer.setRenderTarget(null)
    this.mesh.visible = true
  }
  dispose() {
    this.target.dispose()
    this.mesh.material.uniforms.uWaves.value.dispose()
  }
}
