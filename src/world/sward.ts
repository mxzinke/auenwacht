import * as T from 'three'
import { Random, tau } from './random'
import { gustField } from './climate'
import type { Road } from './land'
import { snowGlow, snowNormal } from './snow'

type Field = { x0: number; z0: number; w: number; h: number }

/** Wheel ruts in red, the trodden middle of every lane in green, and in
 * blue a slope that rises towards the lanes, for the heaps along them.
 * One sheet in the layout of the land's own map, and a second, far finer
 * one of the town, where the eye is. */
export class Ruts {
  readonly texture: T.CanvasTexture
  readonly close: T.CanvasTexture
  /** Corner of the finer sheet and one over its size. */
  readonly window = new T.Vector4(0, 0, 1, 1)
  private key = ''
  constructor(size = 2048) {
    this.texture = this.sheet(1024, 860)
    this.close = this.sheet(size, size)
  }
  private sheet(w: number, h: number) {
    const canvas = document.createElement('canvas')
    canvas.width = w
    canvas.height = h
    const t = new T.CanvasTexture(canvas)
    t.flipY = false
    t.minFilter = T.LinearFilter
    t.generateMipmaps = false
    return t
  }
  /** The first roads belong to the land, the others to its towns. */
  draw(roads: Road[], own: number, g: Field) {
    let key = g.x0 + ',' + g.z0 + ':' + roads.length
    for (const r of roads) key += ',' + (r.a[0] + r.b[1] * 3 + r.width * 7).toFixed(2)
    if (key === this.key) return
    this.key = key
    this.paint(this.texture, roads, { x0: g.x0, z0: g.z0, w: g.w - 1, h: g.h - 1 })
    const ends = roads.slice(own).flatMap(r => [r.a, r.b])
    const xs = ends.map(p => p[0]),
      zs = ends.map(p => p[1])
    // Room for a few more houses, so that not every one moves the window.
    const low = (v: number[]) => Math.floor((Math.min(...v, 1e3) - 6) / 10) * 10,
      high = (v: number[]) => Math.ceil((Math.max(...v, -1e3) + 6) / 10) * 10
    const near = ends.length
      ? { x0: low(xs), z0: low(zs), w: Math.min(130, high(xs) - low(xs)), h: Math.min(130, high(zs) - low(zs)) }
      : { x0: 0, z0: 0, w: 1, h: 1 }
    this.window.set(near.x0, near.z0, 1 / near.w, 1 / near.h)
    this.paint(this.close, roads, near)
  }
  private paint(sheet: T.CanvasTexture, roads: Road[], g: Field) {
    const canvas = sheet.image as HTMLCanvasElement
    const c = canvas.getContext('2d')!
    c.resetTransform()
    c.globalCompositeOperation = 'source-over'
    c.fillStyle = '#000'
    c.fillRect(0, 0, canvas.width, canvas.height)
    const sx = canvas.width / g.w,
      sz = canvas.height / g.h
    c.setTransform(sx, 0, 0, sz, -g.x0 * sx, -g.z0 * sz)
    c.lineCap = c.lineJoin = 'round'
    // Where lanes meet, the stronger one counts: no blots at the joints.
    c.globalCompositeOperation = 'lighten'
    const seen = roads.filter(
      ({ a, b }) =>
        Math.max(a[0], b[0]) > g.x0 - 3 &&
        Math.max(a[1], b[1]) > g.z0 - 3 &&
        Math.min(a[0], b[0]) < g.x0 + g.w + 3 &&
        Math.min(a[1], b[1]) < g.z0 + g.h + 3 &&
        Math.hypot(b[0] - a[0], b[1] - a[1]) > 0.002
    )
    const hex = (n: number) => Math.round(n).toString(16).padStart(2, '0')
    for (const { a, b, width: w, paved } of seen) {
      const steps = 10
      for (let i = 1; i <= steps; i++) {
        const t = i / steps
        c.strokeStyle = '#0000' + hex(255 * t)
        c.lineWidth = Math.max(0.1, w * 0.8 + 1.5 * (1 - t))
        this.line(c, a, b, 0, 0)
      }
      // Feet tread the whole middle of the lane.
      for (const [wide, k] of [
        [0.9, 0.4],
        [0.72, 0.55],
        [0.5, 0.7],
      ]) {
        c.strokeStyle = '#00' + hex(255 * k * (paved ? 0.5 : 1)) + '00'
        c.lineWidth = w * wide
        this.line(c, a, b, 0, 0)
      }
    }
    for (const { a, b, width: w, paved } of seen) {
      if (paved || w <= 1.01) continue
      // Two wheel tracks, soft at the sides.
      const d = Math.hypot(b[0] - a[0], b[1] - a[1])
      const ux = -(a[1] - b[1]) / d,
        uz = (a[0] - b[0]) / d
      for (const s of [-0.305, 0.305])
        for (const [wide, k] of [
          [0.3, 0.3],
          [0.21, 0.6],
          [0.12, 0.9],
        ]) {
          c.strokeStyle = '#' + hex(255 * k) + '0000'
          c.lineWidth = wide
          this.line(c, a, b, ux * s, uz * s)
        }
    }
    sheet.needsUpdate = true
  }
  private line(c: CanvasRenderingContext2D, a: Road['a'], b: Road['b'], ox: number, oz: number) {
    c.beginPath()
    c.moveTo(a[0] + ox, a[1] + oz)
    c.lineTo(b[0] + ox, b[1] + oz)
    c.stroke()
  }
  dispose() {
    this.texture.dispose()
    this.close.dispose()
  }
}

/** Declarations the ground chunks below need beyond those of the land. */
export const swardHead = `
uniform vec4 uGround,uCover,uField,uClose;
uniform vec2 uSpan;
uniform vec3 uSunlight;
uniform float uTime,uGloom;
uniform sampler2D uRuts,uLanes,uTop;
uniform mat4 uTopMatrix;
uniform vec3 uTopRange;
float deep;
/** Height of the first surface from above, as packed by the roof map. */
float roofAt(vec2 xz){
  vec4 c=uTopMatrix*vec4(xz.x,0.,xz.y,1.);
  vec4 v=texture2D(uTop,c.xy*.5+.5);
  return uTopRange.x-dot(v,vec4(255./256.,255./65536.,255./16777216.,1./16777216.))*uTopRange.y;
}
${gustField}
/** One fallen leaf in every square of a grid, each turned and tinted its own
 * way. Returns the tint and how much of the ground it hides. */
vec4 fallen(vec2 p,float much,bool dry){
  vec2 cell=floor(p);
  float h=fract(sin(dot(cell,vec2(12.9898,78.233)))*43758.5453);
  float k=fract(h*57.31),a=h*6.283,c=cos(a),s=sin(a);
  vec2 f=mat2(c,s,-s,c)*(fract(p)-.5-(vec2(fract(h*17.),fract(h*31.))-.5)*.3);
  // A blade with a pointed tip and a pale rib.
  float along=clamp(f.x*1.7+.5,0.,1.);
  float width=(.26+.09*fract(h*43.))*sqrt(along)*(1.-along*along)*(1.+.22*sin(along*22.));
  float soft=max(.02,fwidth(p.x)+fwidth(p.y));
  float lies=(1.-smoothstep(width-soft*.5,width+soft*.5,abs(f.y)))*step(.001,along)*step(along,.999)*step(fract(h*91.7),much);
  vec3 tint=k<.18?vec3(.44,.11,.04):k<.48?vec3(.58,.25,.05):k<.68?vec3(.58,.38,.09):vec3(.31,.18,.08);
  tint*=.62+.5*fract(h*7.7);
  tint*=1.+.35*(1.-smoothstep(.0,.035,abs(f.y)));
  if(dry)tint=mix(tint,vec3(.36,.25,.14)*(.7+.5*k),.75);
  return vec4(tint,lies);
}
/** Rings where drops hit a puddle: xy bend the mirror, z lights the crest. */
vec3 drops(vec2 p,float t){
  vec3 r=vec3(0.);
  for(int i=0;i<2;i++){
    vec2 q=p*(2.7+float(i)*1.3)+float(i)*7.3;
    vec2 cell=floor(q),f=fract(q)-.5;
    float h=fract(sin(dot(cell,vec2(12.9898,78.233)))*43758.5453);
    float k=fract(t*1.35+h);
    f-=(vec2(h,fract(h*17.))-.5)*.5;
    float d=length(f);
    float w=(1.-smoothstep(.0,.07,abs(d-k*.44)))*(1.-k)*(1.-k);
    r.xy+=f/max(d,.01)*w*.6;
    r.z+=w;
  }
  return r;
}
`

/** One small, seamless texture shared by all landscapes. Red stores
 * meadow strokes and green holds stones and grit. Two independent grain
 * fields break up repetition. No landscape-sized close-up image. */
export function groundDetail(prepared?: Uint8Array) {
  if (prepared) return detailMap(prepared, 512)
  const N = 512,
    r = new Random(739029)
  const data = new Uint8ClampedArray(N * N * 4)
  const at = (x: number, z: number) => ((Math.floor(z) & 511) * N + (Math.floor(x) & 511)) << 2
  for (let i = 0; i < data.length; i += 4) {
    data[i] = r.n(109, 139)
    data[i + 1] = r.n(99, 160)
    data[i + 2] = r.n(40, 215)
    data[i + 3] = r.n(54, 201)
  }
  for (let i = 0; i < 32000; i++) {
    const x = r.n(0, N),
      z = r.n(0, N),
      a = r.n(0, tau),
      c = Math.cos(a),
      s = Math.sin(a)
    const n = r.n(2, 7)
    for (let j = 0; j < n; j++) {
      const p = at(x + c * j, z + s * j)
      data[p] = data[p] * 0.42 + 0.58 * (68 + (125 * j) / n)
      data[p + 2] = data[p + 2] * 0.74 + 0.26 * (95 + (119 * j) / n)
      const shadow = at(x + c * j + 1, z + s * j + 1)
      data[shadow] -= r.n(2, 13)
    }
  }
  for (let i = 0; i < 3700; i++) {
    const x = r.n(0, N),
      z = r.n(0, N)
    const size = r.n(0.55, 2.77),
      h = r.n(0.58, 0.98) * size
    const c = r.n(101, 193)
    for (let j = -3; j <= 3; j++)
      for (let k = -3; k <= 3; k++) {
        const d = (j / h) ** 2 + (k / size) ** 2
        if (d > 1.17) continue
        const p = at(x + k, z + j)
        data[p + 1] = d > 0.93 ? 77 : c - (j + k) * 8
        data[at(x + k + 0.925, z + j + 1) + 1] *= 0.736
      }
  }
  // Subtle variations at the scale of a handful of grass.
  for (let i = 0; i < 2210; i++) {
    const x = r.n(0, N),
      z = r.n(0, N),
      s = r.n(2, 11),
      c = r.n(-65, 67)
    for (let j = -s; j < s; j++)
      for (let k = -s; k < s; k++) {
        const q = Math.max(0, 1 - (j * j + k * k) / (s * s))
        const p = at(x + j, z + k)
        data[p + 3] += q * c
        data[p] += q * c * 0.24
        data[p + 1] += q * c * 0.155
      }
  }
  return detailMap(new Uint8Array(data.buffer), N)
}
function detailMap(data: Uint8Array, N: number) {
  const tex = new T.DataTexture(data, N, N, T.RGBAFormat)
  tex.magFilter = T.LinearFilter
  tex.minFilter = T.LinearMipmapLinearFilter
  tex.wrapS = tex.wrapT = T.RepeatWrapping
  tex.generateMipmaps = true
  tex.needsUpdate = true
  return tex
}

export const cover = `
  #include <map_fragment>
  vec2 ground=vMeadow.xz;
  float leaves=smoothstep(-.019,.051,diffuseColor.g-diffuseColor.r);
  float rock=smoothstep(.15,.55,1.-dot(normalize(vUp),vec3(0.,1.,0.)));
  vec4 blade=texture2D(uSward,ground*.1343);
  vec2 rough=mat2(.825,.565,-.565,.825)*ground*.0617;
  vec4 gravel=texture2D(uSward,rough);
  float amount=.68+uRich*.133;
  float stroke=mix(blade.g-.495,blade.r-.464,leaves);
  stroke+=mix(gravel.g-.494,gravel.r-.464,leaves)*.68+(gravel.a-.502)*.34;
  if(uRich>1.5){
     vec4 fines=texture2D(uSward,ground.yx*.302);
     stroke+=(fines.b-.49)*.16+(fines.a-.5)*.24;
  }
  diffuseColor.rgb*=max(vec3(.33),1.+amount*(vec3(stroke)*vec3(1.13,.983,.809)
        +leaves*(blade.a-.5)*vec3(.385,.189,-.16)));
  float annual=uSeason;
  vec3 colour=diffuseColor.rgb;
  if(annual>.5&&annual<1.5)colour*=mix(vec3(1.),vec3(.94,.976,.93),leaves);
  if(annual>1.5&&annual<2.5){
     float brown=leaves*clamp(.65+(gravel.r-.45)*.83+.18*vRelief.y,0.,1.);
     colour*=mix(vec3(1.),vec3(1.262,.901,.72),brown);
  }
  // Broad drifts of drier and lusher grass, as wide as a house.
  vec4 broad=texture2D(uClouds,ground*.0121+.2);
  colour*=mix(vec3(1.),mix(vec3(.80,.95,.98),vec3(1.21,1.07,.80),broad.r),leaves*(annual>2.5?.2:.8));
  // Weathered limestone breaks through on steep, exposed faces.
  // Each face reads the stone along its own plane, so nothing stretches.
  side=pow(abs(normalize(vUp)),vec3(5.));
  side/=side.x+side.y+side.z;
  vec3 rock3=vMeadow*vec3(1.,1.5,1.);
  #define STONE(p,q) (texture2D(uClouds,(p).zy*q+.13)*side.x+texture2D(uClouds,(p).xz*q)*side.y+texture2D(uClouds,(p).xy*q+.57)*side.z)
  vec4 slab=STONE(rock3,.047);
  vec4 chip=STONE(rock3,.173);
  crag=slab.r*.62+chip.g*.38;
  float steep=1.-normalize(vUp).y;
  bluff=smoothstep(.15,.37,steep+.24*(crag-.5)+.07*(gravel.a-.5));
  float cleft=(1.-smoothstep(.0,.07,abs(slab.g-.47)))*.5+(1.-smoothstep(.0,.06,abs(chip.r-.5)))*.38;
  float bed=texture2D(uClouds,vec2(dot(ground,vec2(.021,.013)),vMeadow.y*.17+crag*.07)).r-.5;
  vec3 shelf=mix(vec3(.13,.121,.112),vec3(.41,.372,.315),smoothstep(.22,.84,crag+.42*bed));
  shelf*=(1.-cleft*.6)*(.8+gravel.g*.42+stroke*.55);
  colour=mix(colour,shelf,bluff);
  colour*=1.+vRelief.y*vec3(.26,.178,.081)-vRelief.x*vec3(.38,.275,.154);
  // A gust front runs over the meadows as a paler wave of bent blades.
  float gust=gustAt(ground);
  colour*=1.+leaves*uWind.z*.26*(gust-.4)*(1.-bluff);
  // In a gale the bent blades show their pale undersides in running streaks.
  float paw=pawsAt(ground,gust)*leaves*(1.-bluff)*smoothstep(.45,.9,uWind.z);
  colour=mix(colour,colour*vec3(1.32,1.3,1.05)+vec3(.035,.04,.02),paw*.8);
  // Fallen leaves gather under the crowns and drift over the lanes.
  float shade=texture2D(uFoliage,vMapUv).g;
  if(uGround.z>.01){
    // Single leaves at a few centimetres, ragged drifts at a few metres.
    vec4 lf=texture2D(uSward,ground*.067+.13);
    vec4 heap=texture2D(uSward,ground.yx*.021+.71);
    // The wind blows the leaves off the round shadow of the crown, in
    // tongues along the lee side.
    vec2 lee=uWind.xy*.9;
    float under=max(shade,texture2D(uFoliage,vMapUv-lee*uSpan).g*.8);
    float ragged=(broad.g-.5)*1.2+(heap.a-.5)*1.4+(gravel.a-.5)*.5;
    float spread=under*1.15+ragged*.75-.12;
    float carpet=smoothstep(.05,.8,spread*uGround.z*1.6)*smoothstep(.28,.6,lf.b*.55+heap.r*.25+uGround.z*.3);
    carpet*=(1.-bluff)*(1.-rock);
    if(carpet>.01){
      bool dry=annual<1.5||annual>2.5;
      // Rotting leaves of the last weeks lie below, whole ones on top. From
      // far off both melt into the mean colour of the carpet.
      vec3 mould=dry?vec3(.3,.22,.13):vec3(.47,.24,.06);
      mould*=.7+.5*lf.a;
      vec2 q=ground*9.;
      float far=smoothstep(.35,1.1,length(fwidth(q)));
      vec3 floor0=mix(colour,mould,carpet*mix(.55,.72,far));
      if(far<1.){
        vec4 one=fallen(q,carpet*1.1,dry),two=fallen(mat2(.8,.6,-.6,.8)*q*1.27+7.3,carpet*1.1,dry);
        floor0=mix(floor0,two.rgb*.8,two.a*(1.-far));
        floor0=mix(floor0,one.rgb,one.a*(1.-far));
      }
      colour=floor0;
    }
  }
  // Snow lies first in the grass, last on the stones. The lanes stay earth
  // in a mild winter; in a hard one they are packed white and grey, with
  // the snow heaped along their edges.
  vec3 track=lanesAt(ground);
  float depth=uGround.y;
  snowed=0.;
  if(depth>.002){
    float lie=clamp(.19+leaves*.63+(blade.a+gravel.r-1.)*.37+.061*vMeadow.y-.52*rock,.11,.95);
    float drift=texture2D(uClouds,ground*.041+.37).r*.62+gravel.a*.38;
    snowed=smoothstep(.0,.22,depth*1.45-(1.-max(lie,.75*smoothstep(.35,.6,depth)*(1.-rock)))*.75-drift*.55+.3);
    // Bare under the eaves.
    // Four ragged looks upwards, or the edge shows the texels of the map.
    if(uTopRange.z>.5){
      vec2 frayed=(vec2(gravel.a,blade.b)-.5)*.5,arm=vec2(.23,.09);
      vec4 over=vec4(roofAt(ground+frayed+arm),roofAt(ground+frayed-arm),
                     roofAt(ground+frayed+vec2(-arm.y,arm.x)),roofAt(ground+frayed+vec2(arm.y,-arm.x)));
      snowed*=1.-.8*dot(smoothstep(vec4(.7),vec4(1.4),over-vMeadow.y),vec4(.25));
    }
    vec4 lies=snowAt(ground,depth,false);
    float bare=snowBare(lies,depth,ground);
    snowed*=1.-bare;
    // What looks through is trodden, wet earth.
    colour*=1.-min(1.,depth*3.)*.2;
    colour=mix(colour,vec3(.2,.145,.095)*(.75+.6*gravel.r),bare*min(1.,depth*3.)*.6);
    colour=mix(colour,snowTint(lies,ground,blade.a-.5),snowed);
  }
  // Old snow survives on the highest, upward-facing ridges.
  float snow=smoothstep(9.54,13.4,vMeadow.y+(gravel.a-.5)*2.1)*(1.-rock*.76);
  diffuseColor.rgb=mix(colour,vec3(.764,.808,.85)*(.9+.52*stroke),snow);
  diffuseColor.rgb*=1.-texture2D(uFoliage,vMapUv).g*vec3(.547,.478,.359);
  // Rain soaks the earth; puddles grow slowly in the wheel ruts and the
  // hollows, small at first, and shrink again long after the last drop.
  // A rim of dark, soaked earth surrounds each; only its middle mirrors.
  vec4 dip=texture2D(uClouds,ground*.17+.61);
  vec4 pit=texture2D(uClouds,ground.yx*.47+.23);
  float pool=uGround.x;
  float hollow=dip.r*.55+pit.g*.45+clamp(-vRelief.y*1.6,0.,.12)+track.x*.2+track.y*.04-.07*leaves+(blade.b-.5)*.025;
  float level=.85-.13*pool;
  float lay=step(.01,pool)*(1.-leaves*(.9-.4*pool))*(1.-bluff)*(1.-smoothstep(.02,.06,steep))*step(.12,vMeadow.y)*(1.-snowed);
  float soaked=lay*smoothstep(level-.07,level,hollow);
  puddle=lay*smoothstep(level,level+.012,hollow);
  deep=lay*smoothstep(level+.012,level+.06,hollow);
  diffuseColor.rgb*=1.-uWet*(.2+.17*(1.-leaves))*(1.-snow)*(1.-snowed);
  diffuseColor.rgb*=(1.-.32*soaked*uWet)*(1.-.45*puddle-.2*deep);
`
/** Real relief under the painted ground: ledges in the rock, soft tussocks
 * in the grass. The sun reads it like any other surface. */
export const rise =
  `
  #include <normal_fragment_begin>
  if(uRich>.5&&bluff>.02&&vViewPosition.z<95.){
    vec3 up=normalize(vUp),along=normalize(cross(up,vec3(.31,.17,.93))),over=cross(up,along);
    vec3 p=vMeadow*vec3(1.,1.5,1.);
    const float e=.34;
    #define LEDGE(p) dot(STONE(p,.079).rg,vec2(.62,.38))
    float here=LEDGE(p);
    vec3 slope=along*(LEDGE(p+along*e)-here)+over*(LEDGE(p+over*e)-here);
    normal=normalize(normal-mat3(viewMatrix)*slope*bluff*4.2*(1.-smoothstep(60.,95.,vViewPosition.z)));
  }
` + snowNormal('vMeadow', 'snowed')
export const sheen =
  snowGlow('snowed', 'vMeadow', 'uGloom') +
  `
  if(puddle>.01){
    // Still water mirrors the sky; roofs and walls nearby stand dark in it.
    // Falling drops ring it. The shallow edge only darkens.
    vec3 look=normalize(vMeadow-cameraPosition);
    vec3 ring=uGround.w>.02&&uRich>.5?drops(vMeadow.xz,uTime)*uGround.w:vec3(0.);
    vec3 ray=reflect(look,normalize(vec3(ring.x*.35,1.,ring.y*.35)));
    vec3 sky=mix(uMist,uZenith,pow(clamp(ray.y,0.,1.),.5));
    vec2 q=ray.xz/(ray.y+.16);
    float cloud=texture2D(uClouds,q*.115+uTime*vec2(.0021,.0009)).r*.62+texture2D(uClouds,q*.31+.31).g*.38;
    sky=mix(sky,uMist*.66+uSunlight*.3,smoothstep(uCover.x,uCover.x+.24,cloud)*.85);
    float wall=0.;
    if(uTopRange.z>.5&&uRich>.5){
      for(int i=1;i<=6;i++){
        vec3 p=vMeadow+ray*(float(i*i)*.42);
        wall=max(wall,step(p.y,roofAt(p.xz)-.05)*(1.-float(i)*.1));
      }
    }
    sky=mix(sky,uMist*.22+uSunlight*.05,wall*.85);
    float fresnel=.18+.82*pow(1.-clamp(-look.y,0.,1.),3.);
    totalEmissiveRadiance+=sky*deep*fresnel*.6+uMist*ring.z*.25*puddle;
  }
`
