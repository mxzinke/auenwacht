import * as T from 'three'
import { barkMap } from './bark'
import boughs from '../art/boughs.webp'
import { gustField } from './climate'
import { fieldGlsl, SPREAD, STALK } from './fieldyear'

// A single spray sheet supplies both the visible branches and the precise
// cutout shadows. The four quadrants use the same local leaf coordinates.
const foliage = `
  varying float vCluster;
  varying vec2 vSpray;
  varying float vTree;
  varying vec2 vBare;
  uniform float uBreeze,uSway;
  uniform vec4 uLeaf;
`
/** The year of a crown, at no cost per pixel. Each part built with an
 * anchor (kit.ts) grows from its point and shrinks back into it: leaves,
 * the bare twigs they cover, blossom, fruit and snow on the firs. A part
 * that is not there falls to a point and covers no pixel at all. The shadow
 * runs the same code, so it always matches. uLeaf.x is the fraction of the
 * year from the first day of spring, uLeaf.z the snow lying. Kinds: 2
 * leaves, 3 bare twigs, 4 blossom, 5 fruit, 6 snow on firs, 7 the leaves of
 * hops and vines; the fraction tells how late they come. */
const annual = `
  vBare=vec2(-1.,0.);
  float kind=floor(anchor.w+.01);
  if(kind>1.5){
    float lead=anchor.w-kind;
    vec3 pivot=position+anchor.xyz;
    float h=vTree;
    float r=fract(sin(dot(pivot,vec3(12.9898,78.233,37.719))+h*17.17)*43758.5453);
    // The year turns in midwinter, when every crown is bare: from there
    // on 'spring' counts towards the buds, 'autumn' is over.
    float f=uLeaf.x,spring=f<.85?f:f-1.,autumn=f<.85?f:0.;
    float low=clamp(pivot.y*.2,0.,1.),inner=1.-clamp(length(pivot.xz)*.6,0.,1.);
    // Buds break tree by tree, birch before beech before oak, and in each
    // crown first on the outside and low down.
    float burst=kind>6.5?.01+.17*lead+.02*r:-.02+.05*lead+.03*h+.022*low+.014*inner+.02*r;
    float grown=clamp((spring-burst)/.055,0.,1.);
    // In autumn the colour moves from tree to tree, the top of each crown
    // first; the leaves let go one spray after another.
    float turn=.52+.035*lead+.09*fract(h*13.7)+.025*r-.012*low;
    float fall=clamp((autumn-turn-.05-.1*fract(r*31.3))/.012,0.,1.);
    float leaf=sqrt(grown)*(1.-fall);
    float size=leaf;
    if(kind>2.5&&kind<3.5){
      // Bare twigs stay until the leaves around them have closed up.
      size=1.-smoothstep(.75,1.,leaf);
      vBare=vec2(.17+.15*r,uLeaf.z*.35*smoothstep(.5,.7,r));
    } else if(kind>3.5&&kind<4.5){
      size=sqrt(clamp((spring-burst+.012)/.025,0.,1.)*(1.-clamp((spring-burst-.07)/.03,0.,1.)));
    } else if(kind>4.5&&kind<5.5){
      size=smoothstep(.06,.3,spring)*(1.-clamp((f-.64-.08*r)/.01,0.,1.));
    } else if(kind>5.5&&kind<6.5){
      size=smoothstep(r*.9-.1,r*.9+.1,uLeaf.z*1.25);
    }
    transformed+=anchor.xyz*(1.-size);
    #ifdef BOUGH_COLOUR
    vec3 c=vColor.rgb;
    float lum=dot(c,vec3(.3,.59,.11));
    if(kind<2.5||kind>6.5){
      // Young leaves are small and pale; they darken over the weeks.
      float young=1.-clamp((spring-burst-.015)/.12,0.,1.);
      c=mix(c,lum*vec3(1.08,1.26,.5)*1.12,young*.75);
      float ripe=clamp((autumn-turn)/.045,0.,1.),k=fract(h*7.13);
      // Birch turns gold, oak copper; now and then a crown goes red.
      float glow=lum*1.3;
      vec3 hue=glow*mix(vec3(2.,1.55,.3),vec3(2.3,.9,.22),lead);
      hue=mix(hue,glow*vec3(2.3,.62,.25),step(k,.24)*.85);
      hue=mix(hue,glow*vec3(2.05,1.5,.32),step(.78,k)*.7);
      c=mix(c,hue,ripe);
      c=mix(c,lum*vec3(1.06,.74,.46)*.82,clamp((autumn-turn-.04)/.07,0.,1.)*.55);
    } else if(kind<3.5){
      // A green haze over the twigs, just before the buds break.
      c=mix(vec3(1.),vec3(.8,1.15,.55),.6*clamp((spring-burst+.03)/.03,0.,1.)*(1.-fall));
    } else if(kind>4.5&&kind<5.5){
      c=mix(lum*vec3(.75,1.25,.4)*1.3,c,smoothstep(.3,.5,f));
    }
    vColor.rgb=c;
    #endif
  }
`
const bend = `
  #include <begin_vertex>
  vCluster=0.;
  // Sprays that vanish with their leaves lie one sheet further right.
  vec2 quarter=vec2(fract(uv.x),uv.y)*4.;
  vec2 section=floor(quarter);
  vec2 local=clamp((quarter-section-.009)/.982,0.,1.);
  vSpray=vec2(0.);
  if(section.y==2. && section.x>0.) {
    vCluster=section.x;
    vSpray=section.x==3.?vec2(local.x,1.-local.y)+1.:local;
  } else if(section.y==3. && section.x>=2.) {
    vCluster=section.x+2.;
    vSpray=local+vec2(float(section.x==2.),float(section.x==3.));
  }
  vSpray=vSpray*.49+.01+floor(vSpray*.9999)*.01;
  if(section.y==0. && section.x>0.) {
    vCluster=-section.x;
    vSpray=local;
  }
  vTree=.5;
  #ifdef USE_INSTANCING
    vTree=fract(sin(dot(instanceMatrix[3].xz,vec2(12.9898,78.233)))*43758.5453);
  #endif
  ${annual}
  #ifdef USE_INSTANCING
    if(uSway>.0 && position.y>.0){
      // A broad gust front passes over neighbouring trees along the wind.
      // Local flex trails behind the trunk, the finer twigs flutter. In a
      // gale the whole crown leans over and stays there.
      vec3 world=mat3(instanceMatrix)*position;
      vec2 foot=instanceMatrix[3].xz;
      float time=uBreeze;
      float strength=uWind.z;
      vec3 along=vec3(uWind.x,0.,uWind.y),across=vec3(-uWind.y,0.,uWind.x);
      float phase=dot(foot,vec2(.254,.107))-time*2.35;
      float rise=clamp(position.y*.207,0.,1.3);
      float gust=gustAt(foot);
      float air=(.24+.765*gust)*(.45+1.6*strength);
      float tilt=sin(.61*dot(foot,vec2(.61,.458))-time*(1.6+2.2*strength)+rise*.83);
      float lean=smoothstep(.5,.95,strength);
      float sway=air*rise*rise*(.213+.119*tilt)+strength*strength*rise*rise*(.2+.25*gust)+lean*rise*rise*(.3+.55*gust);
      vec3 motion=along*sway-vec3(0.,sway*.061,0.)+across*(.062*rise*sin(phase*1.41+position.y*.7)*(.6+strength));
      if(vCluster>1.5){
        float flick=sin(dot(world,vec3(3.47,1.51,-3.76))-time*(6.379+5.*strength)+phase);
        float soften=smoothstep(.04,.77,vCluster==3.?local.y:1.-local.y);
        float tip=soften*air*(.032*rise+.076);
        motion+=tip*(along*(.39+.61*flick)+vec3(0.,.88*flick,0.)+across*.69*cos(phase*2.-time*3.1+world.x*4.3));
      }
      // Inverse rotation: all trees face a common wind regardless of yaw.
      vec3 localWind=vec3(dot(normalize(instanceMatrix[0].xyz),motion),
                         dot(normalize(instanceMatrix[1].xyz),motion),
                         dot(normalize(instanceMatrix[2].xyz),motion));
      transformed+=localWind*uSway;
    }
  #endif
`
const clearSight = `
  #ifdef USE_INSTANCING
  float focus=abs(uFocus);
  if(focus>0. && focus<(uFocus<0.?39.:27.)) {
    mat4 eye=modelViewMatrix*instanceMatrix;
    vec3 root=eye[3].xyz;
    vec3 canopy=root+eye[1].xyz*5.26;
    float r=length(instanceMatrix[0].xyz);
    float reach=(-root.z-.5*eye[1].z)/focus;
    float clear=uFocus<0.?1.05: .48;
    float side=abs(root.x);
    if(reach<(uFocus<0.?.963:.782) && root.y<clear && canopy.y>-.36 && side<clear+1.51*r)
      transformed=vec3(0.);
  }
  #endif
`
/** Sun through a leaf is warmer than sun on a leaf. Light that arrives
 * from behind glows towards the viewer, so autumn crowns catch fire. */
export const translucent = T.ShaderChunk.lights_lambert_pars_fragment.replace(
  /float dotNL = [^;]+;\s*vec3 irradiance = dotNL \* directLight\.color;/,
  `float facing=dot(geometryNormal,directLight.direction);
   vec3 irradiance=saturate(facing)*directLight.color;
   if(LEAF){
     float ahead=pow(saturate(-dot(geometryViewDir,directLight.direction)),3.);
     irradiance+=directLight.color*vec3(1.3,1.12,.52)*(.36*saturate(-facing)+.13+.85*ahead);
   }`
)
const sampleSpray = `
  vec2 across=dFdx(vMapUv),down=dFdy(vMapUv);
  if(vCluster>1.5 && uReady>.5 && vBare.x>0.) {
    // A bare spray: the wood of its twigs, frosted by the snow.
    vec4 twig=textureGrad(map,vMapUv,across,down);
    diffuseColor=vec4(mix(twig.rgb/max(twig.a,.01)*vBare.x,vec3(.6,.62,.66),vBare.y),step(.32,twig.a));
  } else if(vCluster>1.5 && uReady>.5) {
    // A touch sharper than the filter would have it: needles stay needles.
    vec4 leaf=texture2D(uBranches,vSpray,-.8);
    // The branch tint comes from the season and species. Retain the fine
    // value structure, ridges of the needles and the dark wood of the twigs.
    float value=.069+1.583*leaf.g;
    float hue=.35;
    // Dark between the needles, light on their young tips.
    if(vCluster==3.){value=.1+3.7*leaf.g*leaf.g;hue=1.1;}
    if(vCluster>4.5)value*=.786;
    diffuseColor*=vec4(vec3(value)*(1.+hue*(leaf.rgb-leaf.g)),leaf.a);
  } else if(vCluster<-.5){
    vec3 ribs=texture2D(uBark,vSpray).rgb;
    float grain=vCluster < -2.5?.24+.77*ribs.g:vCluster< -1.5?ribs.b*ribs.b:.064+1.26*ribs.r;
    float moss=smoothstep(.57,.786,ribs.g)*(.2+.8*(1.-smoothstep(.07,.21,vSpray.y)));
    diffuseColor.rgb*=mix(vec3(grain),vec3(.69,.94,.46)*grain,moss);
  } else {
    #include <map_fragment>
  }
`
/** The year of the meadow and the fields, in the vertex shader like the
 * crowns: grass goes pale and thin over the winter, flowers open one by
 * one, the corn rises green, turns gold, is cut in a front across each
 * field and the stubble waits under the snow for the new sowing. */
const meadowYear = `
  vSoil=0.;vField=vec4(0.);vTurn=0.;
  float kind=floor(anchor.w+.01);
  if(kind>6.5){
    float lead=anchor.w-kind;
    vec3 pivot=position+anchor.xyz;
    vec2 foot=position.xz;
    #ifdef USE_INSTANCING
      foot=instanceMatrix[3].xz;
    #endif
    float hi=fract(sin(dot(floor(foot*4.),vec2(12.9898,78.233)))*43758.5453);
    float f=uLeaf.x,spring=f<.85?f:f-1.;
    // Dormant from late autumn until the grass greens after the thaw.
    float rest=f>.5?smoothstep(.7,.8,f):1.-smoothstep(0.,.08,f);
    float cut=f>.5?clamp((f-.57-.05*fract(foot.x*.16)-.03*hi)/.008,0.,1.):0.;
    float ripe=f<.5?smoothstep(.3,.42,f):1.-smoothstep(.85,.98,f);
    vec3 c=vColor.rgb;
    float lum=dot(c,vec3(.3,.59,.11));
    vec2 size=vec2(1.);
    if(kind<7.5){
      float keep=clamp((mix(1.2,.3,rest)-hi)*6.,0.,1.);
      size=vec2(mix(1.,.69,rest),mix(1.,.5,rest))*keep;
      c*=mix(vec3(1.),vec3(.86,.43,.21),rest);
    } else if(kind<9.5){
      float open=.02+.07*lead+.05*hi,close=.52+.26*hi;
      float stalk=smoothstep(open-.05,open,spring)*(1.-smoothstep(close+.02,close+.05,spring));
      float bloom=smoothstep(open,open+.04,spring)*(1.-smoothstep(close,close+.03,spring));
      if(kind<8.5){
        // The head rides on its stalk and opens around its own heart.
        transformed=vec3(pivot.x,pivot.y*stalk,pivot.z)+(transformed-pivot)*bloom;
        pivot=transformed;
      } else {
        pivot=vec3(0.);
        size=vec2(step(.001,stalk),stalk);
      }
    } else if(kind<10.5){
      float tall=f<.5?.14+.61*smoothstep(0.,.25,f)+.25*smoothstep(.22,.32,f):1.;
      #ifdef USE_INSTANCING
        // A farm stalk knows its cell (fieldyear.ts): the plough takes last
        // year's stubble, the corn comes up behind the harrow and falls to
        // the scythe where the farmhands are.
        float sx=length(instanceMatrix[0].xyz);
        if(sx<${(STALK + SPREAD + 0.004).toFixed(4)}){
          vec2 cell=fieldCell(sx);
          float sown=fieldWhen(HARROW,cell)+.012;
          float up=smoothstep(sown,sown+.025,f);
          float turned=step(fieldWhen(PLOUGH,cell),f);
          tall=f<.5?mix(1.,up*(.12+.63*smoothstep(sown,.27,f))+.25*smoothstep(.24,.34,f),turned):1.;
          cut=f<.5?1.-turned:clamp((f-fieldWhen(MOW,cell))/.002,0.,1.);
          ripe=f<.5?max(ripe,1.-turned):1.;
        }
      #endif
      size=vec2(1.,mix(tall,.15,cut));
      c=mix(lum*vec3(.36,.74,.2),c,ripe);
      c=mix(c,lum*vec3(1.25,1.1,.8),cut*ripe*.7);
      c*=mix(vec3(1.),vec3(.8,.85,1.),rest*.6);
    } else if(kind<12.5){
      size=vec2(spring<0.?0.:smoothstep(0.,.06,spring)*mix(.4,1.,smoothstep(0.,.2,spring))*(1.-clamp((f-.6-.15*hi)/.01,0.,1.)));
    } else if(kind<13.5){
      vSoil=1.;
      vField=vec4(position.xz,cut*ripe,1.-smoothstep(.05,.2,spring)*(1.-cut*ripe));
      if(lead>.25){
        // The farm's field, its middle at the anchor: last year's stubble
        // until the plough comes, dark fresh furrows, the harrow's crumb.
        vec2 p=-anchor.xz;
        float turned=step(fieldWhen(PLOUGH,p),f),harrowed=step(fieldWhen(HARROW,p),f);
        float sown=fieldWhen(HARROW,p)+.012;
        cut=f<.5?1.-turned:clamp((f-fieldWhen(MOW,p))/.002,0.,1.);
        // Green only under the young corn, never on the bare tilth.
        ripe=f<.5?1.-smoothstep(sown,sown+.12,f)*(1.-ripe):1.;
        float bare=f<.5?mix(mix(.35,1.,turned),.6,harrowed)*(1.-smoothstep(sown+.02,sown+.14,f)):1.-smoothstep(.05,.2,spring)*(1.-cut*ripe);
        vField=vec4(p,cut*ripe,bare);
        vTurn=f<.5?turned*(1.-smoothstep(fieldWhen(PLOUGH,p),fieldWhen(PLOUGH,p)+.07,f))*(1.-.5*harrowed):0.;
      }
      c=mix(vec3(.205,.314,.036),c,ripe);
      c=mix(c,vec3(.42,.34,.21),cut*ripe*.8);
      c=mix(c,vec3(.39,.31,.24),rest*(1.-ripe));
    } else if(lead>.005){
      // A stook on the farm's field: bound behind the scythe, carted away.
      float o=(lead-.01)/.98;
      float when=BIND.x+(BIND.y-BIND.x)*o,gone=CART.x+(CART.y-CART.x)*o;
      size=vec2(step(.5,f)*smoothstep(when,when+.002,f)*(1.-smoothstep(gone,gone+.002,f)));
    } else {
      size=vec2(f>.5?smoothstep(.6,.64,f):1.-smoothstep(0.,.04,f));
    }
    transformed=pivot+(transformed-pivot)*size.xyx;
    vColor.rgb=c;
  }
`
/** The ploughland up close: furrows along the field, clods, pale rows of
 * cut stalks after the harvest, and snow that fills the furrows first. */
const tilth = `
  float grit(vec2 p){
    vec2 i=floor(p),f=fract(p);f*=f*(3.-2.*f);
    vec4 h=fract(sin(vec4(dot(i,vec2(127.1,311.7)),dot(i+vec2(1.,0.),vec2(127.1,311.7)),dot(i+vec2(0.,1.),vec2(127.1,311.7)),dot(i+1.,vec2(127.1,311.7))))*43758.5453);
    return mix(mix(h.x,h.y,f.x),mix(h.z,h.w,f.x),f.y);
  }
  vec3 tilled(vec3 c,out float ridge){
    vec2 p=vField.xy;
    float bare=vField.w,cut=vField.z;
    float broad=grit(p*1.3),clod=grit(p*9.)*.6+grit(p*23.)*.4;
    // Furrows never run quite straight behind an ox.
    float lane=(p.y+.05*(broad-.5))/.24;
    float clear=1.-smoothstep(.25,.7,fwidth(lane));
    float wave=lane*6.2832,high=(.5+.5*cos(wave))*clear+.5*(1.-clear);
    ridge=-sin(wave)*clear*.5*bare+(clod-.5)*.5*clear;
    c*=mix(1.,.62+.5*high,bare)*(.78+.44*clod)*(.88+.24*broad);
    // Freshly turned earth is dark and damp until the wind dries it.
    c*=1.-.4*vTurn*(.7+.3*high);
    // Stubble stands on the ridges in short broken strokes.
    float stalk=smoothstep(.5,.8,grit(vec2(p.x*34.,floor(lane+.5)*7.+p.y*9.)))*smoothstep(.45,.85,high);
    c=mix(c,vec3(.62,.47,.2)*(.75+.5*broad),stalk*cut*.75);
    float lies=smoothstep(.0,.35,uLeaf.z*1.5-(high*.45+clod*.35+broad*.2)*.9);
    // The plough buries the snow; it settles on the new furrows only later.
    return mix(c,vec3(.86,.9,.97),lies*step(.01,uLeaf.z)*(1.-.9*vTurn));
  }
`
export class FloraPaint {
  readonly leaves: T.MeshLambertMaterial
  readonly focus = { value: 0 }
  readonly ready = { value: 0 }
  readonly breeze = { value: 0 }
  readonly sway = { value: 0 }
  /** Shared with the air: wind towards x, z, strength and gust clock. */
  readonly wind: { value: T.Vector4 }
  /** Fraction of the year from the first day of spring, share of the crowns
   * in leaf, snow lying. */
  readonly leaf = { value: new T.Vector4(0.3, 1, 0, 0) }
  readonly depth: T.MeshDepthMaterial
  /** Depth of the leaves as the eye sees them, drawn ahead of their colour. */
  readonly first: T.MeshDepthMaterial
  readonly simple = new T.MeshLambertMaterial({ vertexColors: true, side: T.DoubleSide })
  readonly meadow = new T.MeshLambertMaterial({ vertexColors: true, side: T.DoubleSide })
  private readonly bark = barkMap()
  private readonly twigs = new T.Texture()
  private disposed = false
  readonly decoded = this.decode()
  private async decode() {
    // ImageBitmap ignores the WebGL flip and premultiplication switches.
    // Decode the leaf mask in the orientation needed by both passes.
    let image: ImageBitmap | HTMLImageElement
    try {
      const file = await fetch(boughs)
      if (!file.ok) throw Error(file.statusText)
      image = await createImageBitmap(await file.blob(), {
        imageOrientation: 'none',
        premultiplyAlpha: 'none',
        colorSpaceConversion: 'none',
      })
    } catch {
      const fallback = new Image()
      fallback.src = boughs
      try {
        await fallback.decode()
      } catch {
        return
      }
      image = fallback
    }
    if (this.disposed) {
      if ('close' in image) image.close()
      return
    }
    this.twigs.image = image
    this.twigs.needsUpdate = true
    this.ready.value = 1
  }
  constructor(mat: T.MeshLambertMaterial, wind = { value: new T.Vector4(1, 0, 0.15, 0) }) {
    this.wind = wind
    this.meadow.onBeforeCompile = shader => {
      shader.uniforms.uBreeze = this.breeze
      shader.uniforms.uSway = this.sway
      shader.uniforms.uWind = this.wind
      shader.uniforms.uLeaf = this.leaf
      shader.vertexShader =
        'uniform float uBreeze,uSway;uniform vec4 uLeaf;attribute vec4 anchor;varying float vGust,vSoil,vTurn;varying vec4 vField;\n' +
        gustField +
        fieldGlsl +
        shader.vertexShader.replace(
          '#include <begin_vertex>',
          `
        #include <begin_vertex>
        ${meadowYear}
        vGust=0.;
        #ifdef USE_INSTANCING
          vec2 foot=instanceMatrix[3].xz;
          float p=dot(foot,vec2(.254,.107))-uBreeze*2.35;
          float gust=gustAt(foot);
          vGust=gust*uWind.z+pawsAt(foot,gust)*smoothstep(.45,.9,uWind.z);
          float flex=clamp(position.y*1.4,0.,1.);
          float across=uSway*flex*flex*(.031+gust*.156)*(.45+1.5*uWind.z)*(.71+.29*sin(p*3.+foot.y*.49-uBreeze*2.2));
          vec3 delta=vec3(uWind.x*across,-across*.16,uWind.y*across);
          transformed+=vec3(dot(normalize(instanceMatrix[0].xyz),delta),delta.y,dot(normalize(instanceMatrix[2].xyz),delta));
        #endif
      `
        )
      shader.fragmentShader = (
        'uniform vec4 uLeaf;varying float vGust,vSoil,vTurn;varying vec4 vField;\n' +
        tilth +
        shader.fragmentShader
      )
        .replace(
          '#include <color_fragment>',
          `#include <color_fragment>
          diffuseColor.rgb*=1.+.3*vGust+.25*vGust*vGust;
          float ridge=0.;
          if(vSoil>.5)diffuseColor.rgb=tilled(diffuseColor.rgb,ridge);`
        )
        .replace('#include <lights_lambert_pars_fragment>', translucent.replace('LEAF', 'vSoil<.5'))
        .replace(
          '#include <normal_fragment_begin>',
          `
        #include <normal_fragment_begin>
        if(!gl_FrontFacing)normal=-normal;
        normal=normalize(normal*.48+mat3(viewMatrix)*vec3(0.,.86,ridge));
      `
        )
    }
    this.twigs.flipY = false
    this.twigs.anisotropy = 2
    this.leaves = mat.clone()
    this.leaves.alphaTest = 0.434
    this.depth = new T.MeshDepthMaterial({
      depthPacking: T.RGBADepthPacking,
      map: mat.map,
      alphaTest: 0.47,
      side: T.DoubleSide,
    })
    this.first = this.depth.clone()
    this.first.alphaTest = this.leaves.alphaTest
    this.first.colorWrite = false
    this.first.polygonOffset = true
    this.first.polygonOffsetFactor = 0.5
    this.first.polygonOffsetUnits = 32
    for (const paint of [this.leaves, this.depth, this.first]) {
      const shadow = paint !== this.leaves,
        seen = paint !== this.depth
      paint.customProgramCacheKey = () => (!shadow ? 'bough-colour' : seen ? 'bough-first' : 'bough-shadow')
      paint.onBeforeCompile = shader => {
        shader.uniforms.uBranches = { value: this.twigs }
        shader.uniforms.uBark = { value: this.bark }
        shader.uniforms.uReady = this.ready
        shader.uniforms.uBreeze = this.breeze
        shader.uniforms.uSway = this.sway
        shader.uniforms.uWind = this.wind
        shader.uniforms.uLeaf = this.leaf
        if (seen) shader.uniforms.uFocus = this.focus
        shader.vertexShader =
          (shadow ? '' : '#define BOUGH_COLOUR\n') +
          'attribute vec4 anchor;\n' +
          foliage +
          gustField +
          (seen ? 'uniform float uFocus;\n' : '') +
          shader.vertexShader.replace('#include <begin_vertex>', bend + (seen ? clearSight : ''))
        shader.fragmentShader =
          (shadow ? '' : '#define BOUGH_COLOUR\n') +
          foliage +
          'uniform sampler2D uBranches,uBark;uniform float uReady;\n' +
          shader.fragmentShader.replace('#include <map_fragment>', sampleSpray)
        // Depth alone needs to know where a leaf ends, and nothing else.
        // Shapes without leaves lend this paint their own missing picture.
        const least = paint.alphaTest.toFixed(3)
        if (shadow)
          shader.fragmentShader =
            foliage +
            `uniform sampler2D map,uBranches;uniform float uReady;
            #ifdef USE_MAP
            varying vec2 vMapUv;
            #endif
            void main(){
              #ifdef USE_MAP
              if(vCluster>1.5&&uReady>.5){
                if(vBare.x>0.){if(texture2D(map,vMapUv).a<.32)discard;}
                else if(texture2D(uBranches,vSpray${seen ? ',-.8' : ''}).a<${least})discard;
              } else if(vCluster>-.5&&texture2D(map,vMapUv).a<${least})discard;
              #endif
              gl_FragColor=vec4(1.);
            }`
        if (!shadow)
          shader.fragmentShader = shader.fragmentShader
            .replace(
              '#include <lights_lambert_pars_fragment>',
              translucent.replace('LEAF', 'vCluster>.5&&vBare.x<0.')
            )
            .replace(
              '#include <normal_fragment_begin>',
              `
          #include <normal_fragment_begin>
          if(vCluster>.5 && !gl_FrontFacing)normal=-normal;
        `
            )
      }
    }
  }
  dispose() {
    this.bark.dispose()
    this.disposed = true
    if (typeof ImageBitmap !== 'undefined' && this.twigs.image instanceof ImageBitmap) this.twigs.image.close()
    this.twigs.dispose()
    this.leaves.dispose()
    this.depth.dispose()
    this.first.dispose()
    this.simple.dispose()
    this.meadow.dispose()
  }
}
