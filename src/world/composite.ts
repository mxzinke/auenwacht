import * as T from 'three'
import { actorLayer, eyeLayer } from './visibility'
import type { Detail } from './quality'

const vertexShader = `
varying vec2 vUV;
void main(){
  vUV=uv;
  gl_Position=vec4(position.xy,0.,1.);
}`

// The landscape, architecture and trees keep their *depth* when the camera
// stops. Moving people still pass behind towers and in front of trees.
const finish = `
uniform sampler2D plate;
uniform sampler2D zMap;
uniform vec2 px;
uniform vec2 range;
uniform float lens;
uniform float detail;
varying vec2 vUV;
float zAt(vec2 uv) {
  float z=texture2D(zMap,uv).r;
  return range.x*range.y / (range.y - z*(range.y-range.x));
}
void main() {
  vec2 uv=vUV;
  float d=zAt(uv);
  vec3 c=texture2D(plate,uv).rgb;
  float ao=0.;
  float radius=clamp(.004/d*54.,.002,.013);
  if(detail>.5){
    vec2 sampleDir=vec2(1.,0.);
    int taps=detail>2.5?22:detail>1.5?16:10;
    for(int i=0;i<22;i++) {
      if(i>=taps)break;
      float u=(float(i)+1.)/float(taps);
      vec2 offset=sampleDir*radius*(.29+u)*vec2(px.x/px.y,1.);
      float gradient=(d-zAt(uv+offset));
      float rangeWeight=1.-smoothstep(.26,2.1,abs(gradient));
      ao+=smoothstep(.074,.36,gradient)*rangeWeight*10./float(taps);
      sampleDir=mat2(-.737,.675,-.675,-.737)*sampleDir;
    }
  }
  c*=1.-min(.29,ao*.045);
  float blur=clamp(smoothstep(lens*1.18,lens*1.65,d)*1.6+smoothstep(lens*.28,lens*.66,lens-d)*1.44,0.,1.45);
  if(blur>.01 && detail>.5) {
    vec2 q=px*(.63+blur*.84);
    vec3 neighbours=texture2D(plate,uv+q).rgb+texture2D(plate,uv-q).rgb+
      texture2D(plate,uv+vec2(-q.x,q.y)).rgb+texture2D(plate,uv+vec2(q.x,-q.y)).rgb;
    c=mix(c,neighbours*.25,min(.76,blur*.58));
  }
  if(detail>1.5&&blur<.18) {
    vec3 sides=texture2D(plate,uv+vec2(px.x,0.)).rgb+texture2D(plate,uv-vec2(px.x,0.)).rgb+
       texture2D(plate,uv+vec2(0.,px.y)).rgb+texture2D(plate,uv-vec2(0.,px.y)).rgb;
    c+=clamp(c-sides*.25,-.052,.052)*.205;
  }
  float luma=dot(c,vec3(.21,.72,.07));
  c=mix(vec3(luma),c,1.067);
  // Golden highlights, cooler shadows, gentle lens falloff.
  c=mix(c*vec3(.97,1.,1.067)+vec3(.007,.009,.012),c*vec3(1.122,1.063,.99),smoothstep(.01,.46,luma));
  c*=1.061-.39*dot(uv-.5,uv-.5);
  gl_FragColor=sRGBTransferOETF(vec4(max(c,vec3(0.)),1.));
}`
const blit = `
varying vec2 vUV;
uniform sampler2D plate;
uniform sampler2D zMap;
void main(){
  gl_FragColor=texture2D(plate,vUV);
  gl_FragDepth=texture2D(zMap,vUV).r;
}`

export class Composite {
  private base: T.WebGLRenderTarget
  private colour: T.WebGLRenderTarget
  private quad: T.Mesh<T.PlaneGeometry, T.ShaderMaterial>
  private readonly lens = new T.Camera()
  private post: T.ShaderMaterial
  private copy: T.ShaderMaterial
  private readonly scene = new T.Scene()
  private key = ''
  private readonly resolution = new T.Vector2()
  readonly software: boolean
  constructor(private r: T.WebGLRenderer) {
    const gl = r.getContext()
    let device = gl.getParameter(gl.RENDERER) as string
    if (/^(WebKit WebGL|WebGL)$/i.test(device)) {
      const extension = gl.getExtension('WEBGL_debug_renderer_info')
      if (extension) device = gl.getParameter(extension.UNMASKED_RENDERER_WEBGL)
    }
    this.software = /swiftshader|llvmpipe|softpipe|software/i.test(device)
    this.base = new T.WebGLRenderTarget(1, 1, { depthTexture: new T.DepthTexture(1, 1, T.UnsignedIntType) })
    this.base.texture.colorSpace = T.SRGBColorSpace
    this.colour = new T.WebGLRenderTarget(1, 1, { depthBuffer: false })
    this.post = new T.ShaderMaterial({
      vertexShader,
      fragmentShader: finish,
      depthTest: false,
      depthWrite: false,
      uniforms: {
        plate: { value: this.base.texture },
        zMap: { value: this.base.depthTexture },
        px: { value: new T.Vector2() },
        range: { value: new T.Vector2() },
        lens: { value: 40 },
        detail: { value: 1 },
      },
    })
    this.copy = new T.ShaderMaterial({
      vertexShader,
      fragmentShader: blit,
      depthWrite: true,
      depthTest: true,
      depthFunc: T.AlwaysDepth,
      uniforms: { plate: { value: this.colour.texture }, zMap: { value: this.base.depthTexture } },
    })
    this.quad = new T.Mesh(new T.PlaneGeometry(2, 2), this.post)
    this.quad.frustumCulled = false
    this.scene.add(this.quad)
    r.autoClear = false
  }
  invalidate() {
    this.key = ''
  }
  animated(look: Detail) {
    return this.software
      ? look.flora === 3 || look.shade === 3
      : look.flora >= 2 || look.shade >= 2 || look.water === 3
  }
  private actors(scene: T.Scene, camera: T.PerspectiveCamera) {
    const sky = scene.background
    scene.background = null
    camera.layers.set(2)
    this.r.render(scene, camera)
    camera.layers.set(1)
    camera.layers.enable(actorLayer)
    this.r.render(scene, camera)
    scene.background = sky
    camera.layers.enableAll()
  }
  render(scene: T.Scene, camera: T.PerspectiveCamera, zoom: number, look: Detail, moving: boolean) {
    const r = this.r
    r.getDrawingBufferSize(this.resolution)
    const live = this.animated(look)
    const factor = moving && this.software ? 0.49 : 1
    const width = Math.round(this.resolution.x * factor),
      height = Math.round(this.resolution.y * factor)
    const key =
      camera.matrixWorld.elements.join(',') +
      ',' +
      width +
      ',' +
      height +
      ',' +
      look.shade +
      look.clarity +
      ',' +
      camera.fov
    if (live || this.key !== key) {
      this.key = key
      const msaa = !moving || !this.software
      const count = width * height
      const allow =
        look.clarity > 0 && (!this.software || look.clarity >= 2) && count <= (this.software ? 2200000 : 6200000)
      const samples = msaa && allow ? Math.min(r.capabilities.maxSamples, count > 4300000 ? 2 : 4) : 0
      if (this.base.samples !== samples) {
        this.base.dispose()
        this.base.samples = samples
      }
      this.base.setSize(width, height)
      if (!live) this.colour.setSize(width, height)
      const u = this.post.uniforms
      u.px.value.set(1 / width, 1 / height)
      u.range.value.set(camera.near, camera.far)
      u.lens.value = zoom
      u.detail.value = this.software && moving ? 0 : look.shade
      camera.layers.set(0)
      camera.layers.enable(eyeLayer)
      r.setRenderTarget(this.base)
      r.clear()
      r.render(scene, camera)
      if (live) this.actors(scene, camera)
      this.quad.material = this.post
      r.setRenderTarget(live ? null : this.colour)
      r.render(this.scene, this.lens)
      if (live) return
      r.setRenderTarget(null)
    }
    this.quad.material = this.copy
    r.clear()
    r.render(this.scene, this.lens)
    this.actors(scene, camera)
  }
  dispose() {
    this.quad.geometry.dispose()
    this.post.dispose()
    this.copy.dispose()
    this.base.dispose()
    this.colour.dispose()
  }
}
