import * as T from 'three'
import type { Air } from './air'
import { Surfaces, surface } from './surface'
import { glassPars } from './glass'
import { fallen } from './litter'

// Three tells programs apart by the whole text of this hook, and compares
// that text whenever single and repeated models take turns. A number does.
const hooks = new Map<string, string>()
const known = new WeakMap<object, string>()
T.Material.prototype.customProgramCacheKey = function () {
  let key = known.get(this.onBeforeCompile)
  if (!key) {
    const text = this.onBeforeCompile.toString()
    key = hooks.get(text) ?? String(hooks.size)
    hooks.set(text, key)
    known.set(this.onBeforeCompile, key)
  }
  return key
}

export { Skin } from './skin'

export const cells = 4
const glints = `
  #include <envmap_fragment>
  #if defined(RELIEF) && !defined(WINDOWS)
  {
    // Specular light from the sun, and the sky and the ground mirrored in
    // smooth, wet and metal surfaces. Rough limewash barely takes any.
    float nv=saturate(dot(normal,geometryViewDir));
    float up=2.*nv*dot(normal,zenith)-dot(geometryViewDir,zenith);
    vec3 env=mix(hemisphereLights[0].groundColor,hemisphereLights[0].skyColor,smoothstep(-.25,.55,up));
    float sm=(1.-sRough)*(1.-sRough);
    float edge=1.-nv;edge*=edge*edge*edge;
    vec3 fresnel=sF0+(max(vec3(sm),sF0)-sF0)*edge;
    outgoingLight+=reflectedLight.directSpecular+env*fresnel*(sm*sCavity*sCavity*(.3+.4*uWet));
  }
  #endif
  #if defined(RELIEF) && RELIEF > 1
    // Light from the nearest windows reaches the actual surfaces of a
    // passer-by, hinge or roof. Other windows use the baked pool below.
    outgoingLight+=vWarm*vec3(.853,.398,.129)*(diffuseColor.rgb+vec3(.022));
  #endif
  #ifdef WINDOWS
  if(vPane>.5 && vColor.g>vColor.r && vColor.b>vColor.r && vColor.b<.12){
    vec2 lu=(fract(vMapUv*4.)-.009)/.982;
    vec3 q0=dFdx(-vViewPosition),q1=dFdy(-vViewPosition);
    vec2 st0=dFdx(vMapUv),st1=dFdy(vMapUv);
    float det=st0.x*st1.y-st0.y*st1.x;
    if(abs(det)>1e-14){
      vec3 Tg=(st1.y*q0-st0.y*q1)/det,Bg=(st0.x*q1-st1.x*q0)/det;
      vec3 n=dot(normal,vViewPosition)<0.?-normal:normal;
      vec3 centre=-vViewPosition-Tg*(.2455*(lu.x-.5))+Bg*(.2455*(.5-lu.y));
      vec3 world=cameraPosition+(vec4(centre,0.)*viewMatrix).xyz;
      float seed=gHash(floor(world.xz*2.5+.5)+floor(world.y*2.5+.5)*vec2(7.13,3.71));
      outgoingLight=gWindow(lu,Tg,Bg,n,normalize(-vViewPosition),smoothstep(.033,.04,vColor.r),seed,uLamplight);
    }
  }
  #endif
`

/** Light of the eight nearest windows, soft enough to be taken at the corners. */
const candlelight = `
  vWarm=0.;
  #if defined(RELIEF) && RELIEF > 1
  if(uLamplight>.016 && -mvPosition.z<40.){
    vec3 here=(vec4(mvPosition.xyz,0.)*viewMatrix).xyz+cameraPosition,N=(vec4(transformedNormal,0.)*viewMatrix).xyz;
    for(int i=0;i<8;i++){
      vec3 toFire=uCandles[i].xyz-here;
      float d2=dot(toFire,toFire);
      if(d2<5.24)vWarm+=uCandles[i].w*clamp(dot(N,toFire)*inversesqrt(d2+.0001)+.09,0.,1.)*(1.-smoothstep(.64,5.24,d2))/(.41+d2);
    }
    vWarm=uLamplight*min(vWarm,2.4);
  }
  #endif
`
/** Rain, soot, sun, moss and splashed earth on everything that stands still. */
const weathered = `
  float id=floor(vMapUv.y*4.)*4.+floor(vMapUv.x*4.);
  vec3 zenith=viewMatrix[1].xyz;
  if(id==1.||id==8.){
    // Oak weathers to a grey brown. Keep its warmth, lose the orange.
    float l=dot(diffuseColor.rgb,vec3(.3,.59,.11));
    diffuseColor.rgb=mix(diffuseColor.rgb,l*vec3(1.1,.97,.8),.2)*vec3(1.05,1.,.92);
  }
  // Which way the visible side faces: many roof sheets are wound
  // downwards and only drawn from above thanks to the double side.
  float facing=gl_FrontFacing?vPlace.w:1.-vPlace.w;
  #ifndef WINDOWS
  {
    vec2 across=vPlace.xz+vPlace.zx*vec2(.31,-.27);
    vec4 broad=texture2D(uStains,across*.083+vPlace.y*vec2(.047,.061));
    vec4 close=texture2D(uStains,vec2(across.x+across.y,vPlace.y*.62)*.41);
    float mineral=float(id==2.||id==3.||id==12.),shingle=float(id>3.&&id<7.);
    vec3 c=diffuseColor.rgb*(1.+((broad.r-.5)*.34+(close.g-.5)*.3)*vec3(1.,.93,.82));
    #if defined(RELIEF) && RELIEF > 1
    // Rain runs down limewash and stone in long grey streaks, thickest
    // under the eaves and the sills.
    float run=texture2D(uStains,vec2((across.x+across.y)*1.9,vPlace.y*.05+broad.b*.2)).b;
    c*=1.-smoothstep(.58,.8,run)*float(id==2.||id==3.)*(.5+.5*smoothstep(.3,.9,vPlace.w))*vec3(.2,.19,.16);
    #endif
    // Moss on stone only where it faces the sky, dull olive, ragged.
    // Ridge tiles lie flat on top and shed the water: little moss there.
    float moss=smoothstep(.5,.85,broad.g*.62+close.r*.5)*(shingle*.6*(1.-.8*smoothstep(.93,.985,vPlace.w))+mineral*smoothstep(.65,.95,vPlace.w));
    c=mix(c,mix(vec3(.1,.095,.04),vec3(.112,.148,.045),shingle)*(.6+close.g),moss*.6);
    c*=1.-(.24+.14*shingle)*uWet*(1.-.5*mineral);
    // Splashed earth and the scuff of feet along the foot of every
    // wall, barrel and post. Soaked darker after rain.
    float foot=(1.-smoothstep(.02,.42+.25*close.r,vBase))*smoothstep(.15,.5,1.-abs(vPlace.w*2.-1.));
    diffuseColor.rgb=mix(c,c*.55+vec3(.115,.091,.063)*(.8+.4*broad.g),foot*(.55+.25*uWet));
    // Awnings, laundry and banners ripple in a strong wind.
    if(id==7. && uWind.z>.45)
      diffuseColor.rgb*=1.+.55*(uWind.z-.45)*(sin(dot(vPlace.xz,uWind.xy)*5.3+vPlace.y*3.1-uTime*(9.+8.*uWind.z))
        +.5*sin(dot(vPlace.xz,vec2(-uWind.y,uWind.x))*7.-uTime*13.));
  }
  #endif
`
/** Worn cloth, leather and skin are never one flat colour. */
const worn = `
  float id=floor(vMapUv.y*4.)*4.+floor(vMapUv.x*4.);
  vec3 zenith=viewMatrix[1].xyz;
  float facing=-1.;
  if(id==1.||id==8.){
    float l=dot(diffuseColor.rgb,vec3(.3,.59,.11));
    diffuseColor.rgb=mix(diffuseColor.rgb,l*vec3(1.1,.97,.8),.2)*vec3(1.05,1.,.92);
  }
  {
    vec4 weave=texture2D(uStains,vec2(vPlace.x+vPlace.z*.8,vPlace.y-vPlace.z*.3)*.83);
    vec4 fold=texture2D(uStains,vec2(vPlace.x-vPlace.z,vPlace.y*.22)*.41+.3);
    diffuseColor.rgb*=vec3(.74,.73,.72)+.32*weave.g+vec3(.3,.29,.27)*fold.r;
    // Hair and fur: a soft sheen at the rim and light that wraps round.
    if(id==6.){sSheen=.6;sWrap=.24;}
  }
`
/** Fallen leaves catch on roofs, wall tops and ledges in autumn. They
 * slide off the taut cloth of the stalls. */
const littered = `
  if(id!=7.){
    float ledge=max(vRoof,.75*smoothstep(.8,.97,facing));
    // They gather in hollows of the wind, single ones lie further out.
    float heap=clamp(ledge*uGround.z*(2.3*texture2D(uStains,vPlace.xz*.31+vPlace.y*.11).r-.85),0.,1.);
    vec2 q=vPlace.xz*10.;
    float far=smoothstep(.35,1.1,length(fwidth(q)));
    diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.42,.23,.07),heap*mix(.25,.6,far));
    if(heap>.01&&far<1.){
      vec4 one=fallen(q,heap*1.9,false);
      diffuseColor.rgb=mix(diffuseColor.rgb,one.rgb,one.a*(1.-far));
    }
  }
`
/** uSnow is the depth of snow, 0 to 1. It settles on roofs and on the tops
 * of walls in patches first. Roofs carry a soft blanket with the tiles
 * faintly showing through; the tops of small things, walls and stones only
 * a patchy dusting. */
const snowed = `
  {
    float roof=vRoof>0.?step(.4,facing):0.;
    float top=FIGURE?vRoof:smoothstep(.72,.86,facing);
    vec2 at=FIGURE?vec2(0.):vPlace.xz;
    // The lips of the tiles at the top as seen from the sky blend in.
    if(!FIGURE && uTopRange.z>.5 && facing>.3 && id>3. && id<7.){
      vec4 t=texture2D(uTop,(uTopMatrix*vec4(vPlace.x,0.,vPlace.z,1.)).xy*.5+.5);
      float gap=uTopRange.x-dot(t,vec4(255./256.,255./65536.,255./16777216.,1./16777216.))*uTopRange.y-vPlace.y;
      top=max(top,.6*(1.-smoothstep(.1,.2,abs(gap))));
    }
    vec4 fine=texture2D(uStains,at*2.1+vPlace.y*.9);
    float lumps=texture2D(uStains,at*.61+vPlace.y*.13).g;
    // What is left of a thin fall clings to the joints between the
    // tiles and frays along them; a soft edge would look like fog.
    float lie=texture2D(uStains,at*.19+vPlace.y*.07).r*.7+(fine.g-.5)*.34
      +(dot(diffuseColor.rgb,vec3(.5,.35,.15))-.12)*.9*step(.01,roof);
    float settled=uSnow<.75?smoothstep(.0,.07,uSnow*1.6-lie+.04):1.;
    // A thin veil, thicker in soft patches; the thing shows through.
    float dusting=(.2+.28*smoothstep(.3,.75,fine.r*.6+lumps*.4))*min(1.,uSnow*1.6);
    snowy=settled*max(roof*(.8+.2*smoothstep(.25,.6,lumps)),top*dusting*(1.-roof));
    diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.665,.675,.69)*(.95+.08*lumps),snowy);
    if(vCap>.5){
      float soft=texture2D(uStains,(vPlace.xz+vPlace.zx*vec2(.43,-.38))*.113+vPlace.y*.057).g-.5;
      diffuseColor.rgb=vec3(.665,.675,.69)*(1.+.1*soft);
      snowy=1.;
    }
  }
`
/** Blankets of snow on the roofs, see shingles.ts. They rise out of the
 * tiles in patches, thick places first, and sink back the same way: no roof
 * turns white or bare from one day to the next. */
const blanket = `#include <begin_vertex>
        if(uv.x>=1.){
          float lift=(uv.x-1.)*5.,first=.17+.27*(1.-clamp((lift-.72)*2.,0.,1.));
          if(uSnow<.17)transformed=vec3(0.);
          else transformed.y+=lift*(.095*smoothstep(first,first+.09,uSnow)+.16*smoothstep(.46,1.,uSnow));
        }
`
const kits = new WeakMap<
  T.Material,
  { surfaces: Surfaces; relief: { value: T.Texture | null }; glass: T.MeshLambertMaterial }
>()
export const surfacesOf = (material: T.Material) => kits.get(material)!.surfaces
/** Panes are drawn as a second group with their own program, so only the
 * glass pays for the rooms behind it. */
export const glassOf = (material: T.Material) => kits.get(material)?.glass

/** Scanned and painted surfaces, relief, the answer of every skin to the
 * light and the glass of the windows share one material. */
export function paintKit(
  lamplight = { value: 0 },
  frost = { value: 0 },
  candles = Array.from({ length: 8 }, () => new T.Vector4(0, 0, 0, 0)),
  air?: Air
) {
  const atlas = new T.Texture()
  atlas.colorSpace = T.SRGBColorSpace
  atlas.flipY = false
  atlas.anisotropy = 4
  const material = new T.MeshLambertMaterial({ vertexColors: true, side: T.DoubleSide, map: atlas })
  const surfaces = new Surfaces(atlas)
  const relief = { value: null as T.Texture | null }
  const wet = air?.uniforms.uWet ?? { value: 0 }
  const glass = material.clone()
  kits.set(material, { surfaces, relief, glass })
  material.defines = {}
  // The pane shares one buffer and shader with the rest of the house. The
  // window bars and frames still occlude the light at every camera angle.
  material.onBeforeCompile = shader => {
    shader.uniforms.uLamplight = lamplight
    shader.uniforms.uSnow = frost
    shader.uniforms.uCandles = { value: candles }
    shader.uniforms.uStains = air?.uniforms.uClouds ?? { value: null }
    shader.uniforms.uWind = air?.uniforms.uWind ?? { value: new T.Vector4() }
    shader.uniforms.uGround = air?.uniforms.uGround ?? { value: new T.Vector4() }
    shader.uniforms.uTop = air?.uniforms.uTop ?? { value: null }
    shader.uniforms.uTopMatrix = air?.uniforms.uTopMatrix ?? { value: new T.Matrix4() }
    shader.uniforms.uTopRange = air?.uniforms.uTopRange ?? { value: new T.Vector3() }
    for (const k of ['uTime', 'uSun', 'uSunlight', 'uMist', 'uZenith', 'uNight'] as const)
      shader.uniforms[k] = air?.uniforms[k] ?? { value: k === 'uTime' || k === 'uNight' ? 0 : new T.Color() }
    // Pick the pane at the vertices. At an antialiased edge the interpolated
    // fragment UV may extrapolate into another cell of the texture atlas.
    shader.vertexShader =
      '#ifdef TOWN\nattribute float aBase;\n#endif\n' +
      'uniform vec4 uCandles[8]; uniform float uSnow,uLamplight; varying float vPane,vRoof,vBase,vCap,vWarm; varying vec4 vPlace;\n' +
      shader.vertexShader
        .replace(
          '#include <begin_vertex>',
          `${blanket}
        vCap=step(1.,uv.x);
        #ifdef TOWN
          vBase=aBase;
        #else
          vBase=position.y;
        #endif
        #ifdef USE_INSTANCING
          vPlace=vec4(position,-1.);
        #else
          vPlace=vec4((modelMatrix*vec4(position,1.)).xyz,.5+.5*normal.y);
        #endif`
        )
        .replace(
          '#include <uv_vertex>',
          '#include <uv_vertex>\n vPane = all(equal(floor(uv*4.), vec2(1.,3.))) ? 1. : 0.; vRoof=(uv.y>.25 && uv.y<.5 && uv.x<.75)?abs(normal.y):0.;' +
            // Hair and straw hats on figures take snow on top only, never underneath.
            '\n #ifdef USE_INSTANCING\n vRoof*=step(0.,normal.y);\n #endif'
        )
        .replace('#include <fog_vertex>', '#include <fog_vertex>\n' + candlelight)
    const figure = !!(shader as unknown as { instancing: boolean }).instancing
    const season = (shader.defines as Record<string, number> | undefined)?.SEASON ?? 0
    shader.fragmentShader =
      `#define FIGURE ${figure}\n` +
      'uniform vec4 uWind,uGround; uniform sampler2D uStains; uniform float uLamplight,uSnow,uTime,uNight; uniform vec3 uSun,uSunlight,uMist,uZenith; float snowy=0.; varying float vPane,vRoof,vBase,vCap,vWarm; varying vec4 vPlace;\n' +
      fallen +
      glassPars +
      'uniform sampler2D uTop; uniform mat4 uTopMatrix; uniform vec3 uTopRange;\n' +
      shader.fragmentShader
        .replace('#include <envmap_fragment>', glints)
        // Under snow the shingles lose their relief: one soft, even surface.
        .replace(
          '#include <normal_fragment_maps>',
          season === 2
            ? '#include <normal_fragment_maps>\n normal=vCap>.5?normalize(vNormal):normalize(mix(normal,zenith,snowy*.95));'
            : '#include <normal_fragment_maps>'
        )
        .replace(
          '#include <color_fragment>',
          '#include <color_fragment>\n' +
            (figure ? worn : weathered) +
            (season === 2 ? snowed : season === 1 && !figure ? littered : '')
        )
        .replace(
          '#include <emissivemap_fragment>',
          `
      #include <emissivemap_fragment>
      // Snow throws light into its own shadows: less contrast, less blue.
      totalEmissiveRadiance += diffuseColor.rgb*vec3(.15,.165,.19)*snowy*(1.-uLamplight);
      vec2 pane = vMapUv * 4. - vec2(1.,3.);
      if(vPane>.5){
        float core = max(.42,.92-.68*length(pane-.5));
        totalEmissiveRadiance += vec3(3.3,1.42,.35)*core*uLamplight;
      }`
        )
    surface(shader, relief, wet)
  }
  glass.onBeforeCompile = material.onBeforeCompile
  return material
}

/** Depth of the houses alone. Their paint is dear, so nothing may be
 * painted that another wall hides afterwards. */
export function primer(frost: { value: number }) {
  const m = new T.MeshBasicMaterial({
    colorWrite: false,
    side: T.DoubleSide,
    polygonOffset: true,
    polygonOffsetFactor: 0.5,
    polygonOffsetUnits: 32,
  })
  m.onBeforeCompile = shader => {
    shader.uniforms.uSnow = frost
    shader.vertexShader = 'uniform float uSnow;\n' + shader.vertexShader.replace('#include <begin_vertex>', blanket)
  }
  return m
}

/** 0 bare, 1 leaves lie on the roofs, 2 snow. Each has a program of its own,
 * so that summer does not carry the weight of winter in every pixel. */
export type Cover = 0 | 1 | 2
function programs(craft: number, software: boolean, cover: Cover) {
  const level = craft >= 2 ? 2 : craft >= 1 && !software ? 1 : 0
  const defines: Record<string, number | string> = {}
  if (level) {
    defines.RELIEF = level
    defines.RELIEF_DEPTH = craft === 3 ? '1.' : craft === 2 ? '.8' : '.6'
  }
  if (cover) defines.SEASON = cover
  return { house: defines, pane: craft >= 1 ? { ...defines, WINDOWS: 1 } : defines }
}
/** Relief, specular light and the painted rooms behind the windows grow
 * with the level of craft. The lowest level keeps the plain shader. */
export function surfaceLevel(
  material: T.Material,
  craft: number,
  software: boolean,
  cover: Cover,
  ...copies: T.Material[]
) {
  const { surfaces, relief, glass } = kits.get(material)!
  const { house, pane } = programs(craft, software, cover)
  if (house.RELIEF) relief.value = surfaces.relief()
  for (const m of [material, glass, ...copies]) {
    const want = m === glass ? pane : m.userData.town ? { ...house, TOWN: 1 } : house
    if (JSON.stringify(want) !== JSON.stringify(m.defines)) {
      m.defines = { ...want }
      m.needsUpdate = true
    }
  }
}
/** The same paint for whole quarters, whose houses share one mesh: how high
 * above its own ground a corner lies then comes with the corner. */
export function townPaint(material: T.Material) {
  const copy = material.clone()
  copy.onBeforeCompile = material.onBeforeCompile
  copy.userData.town = true
  return copy
}
/** Small stand-ins that keep the programs of the other seasons compiled. The
 * first snow must not stop the picture. */
export function wardrobe(material: T.Material, craft: number, software: boolean) {
  const group = new T.Group(),
    { glass } = kits.get(material)!,
    block = new T.BoxGeometry()
  block.setAttribute('color', new T.Float32BufferAttribute(new Float32Array(72), 3))
  for (const cover of [0, 1, 2] as const) {
    const { house, pane } = programs(craft, software, cover)
    for (const [from, defines] of [
      [material, house],
      [material, { ...house, TOWN: 1 }],
      [glass, pane],
    ] as const) {
      const copy = from.clone()
      copy.onBeforeCompile = from.onBeforeCompile
      copy.defines = { ...defines }
      const things = [new T.Mesh(block, copy)]
      if (defines === house) {
        const plain = new T.InstancedMesh(block, copy, 1),
          tinted = new T.InstancedMesh(block, copy, 1)
        tinted.setColorAt(0, new T.Color())
        things.push(plain, tinted)
      }
      for (const m of things) m.receiveShadow = true
      group.add(...things)
    }
  }
  return group
}

/** Woven pennants for the stag, the red keep and an unclaimed passage. */
export function heraldry(side: number) {
  const canvas = document.createElement('canvas')
  canvas.width = 256
  canvas.height = 144
  const p = canvas.getContext('2d')!
  p.fillStyle = ['#13548a', '#9f262c', '#d6bd89'][side]
  p.fillRect(0, 0, 256, 144)
  p.fillStyle = side === 2 ? '#845a27' : '#ffce67'
  for (const y of [6, 133]) p.fillRect(0, y, 256, 4)
  p.fillRect(6, 0, 4, 144)
  p.save()
  p.translate(103, 70)
  p.fillStyle = side === 2 ? '#795127' : '#ffe6a0'
  if (side === 0) {
    for (let i = 0; i < 2; i++) {
      p.fill(new Path2D('M0 13 Q-49 -7 -53 -42 Q-41 -22 -35 -25 L-34 -43 Q-28 -27 -22 -18 L-11 -33 Q-14 -11 0 0 Z'))
      p.scale(-1, 1)
    }
    p.fill(new Path2D('M-34 2 L-9 5 L0 0 L9 5 L34 2 L11 18 L5 38 L-5 38 L-11 18 Z'))
  } else if (side === 1) {
    p.fill(new Path2D('M-42 32V-28H-27V-17H-18V-39H-6V-28H6V-39H18V-17H27V-28H42V32H11V12Q0 -5 -11 12V32Z'))
  } else {
    for (let i = 0; i < 4; i++) {
      p.fill(new Path2D('M0 -46L12 -14L0 0L-12 -14Z'))
      p.rotate(Math.PI / 2)
    }
  }
  p.restore()
  p.globalAlpha = 0.07
  for (let i = 0; i < 144; i += 3) {
    p.fillStyle = '#ffddb7'
    p.fillRect(0, i, 256, 1)
  }
  const tex = new T.CanvasTexture(canvas)
  tex.colorSpace = T.SRGBColorSpace
  return tex
}
