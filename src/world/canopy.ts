import * as T from 'three'
import { barkMap } from './bark'
import boughs from '../art/boughs.webp'
import { gustField } from './climate'
import { Random } from './random'

/** Soft value noise for leaves letting go, one patch of the crown at a time. */
function speckle() {
  const n = 64,
    r = new Random(4417)
  const data = new Uint8Array(n * n * 4)
  for (let i = 0; i < data.length; i++) data[i] = r.n(0, 255)
  const t = new T.DataTexture(data, n, n)
  t.wrapS = t.wrapT = T.RepeatWrapping
  t.magFilter = T.LinearFilter
  t.minFilter = T.LinearFilter
  t.needsUpdate = true
  return t
}

// A single spray sheet supplies both the visible branches and the precise
// cutout shadows. The four quadrants use the same local leaf coordinates.
const foliage = `
  varying float vCluster;
  varying vec2 vSpray;
  varying float vTree;
  varying vec3 vLocal;
  uniform float uBreeze,uSway;
  uniform vec4 uLeaf;
  bool gone=false;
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
  vLocal=position;
  #ifdef USE_INSTANCING
    vTree=fract(sin(dot(instanceMatrix[3].xz,vec2(12.9898,78.233)))*43758.5453);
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
const translucent = T.ShaderChunk.lights_lambert_pars_fragment.replace(
  /float dotNL = [^;]+;\s*vec3 irradiance = dotNL \* directLight\.color;/,
  `float facing=dot(geometryNormal,directLight.direction);
   vec3 irradiance=saturate(facing)*directLight.color;
   if(LEAF){
     float ahead=pow(saturate(-dot(geometryViewDir,directLight.direction)),3.);
     irradiance+=directLight.color*vec3(1.3,1.12,.52)*(.36*saturate(-facing)+.13+.85*ahead);
   }`
)
/** Seasons of the crown. Runs after the vertex and instance colours. */
const seasons = `
  // Deciduous crowns: they turn, brown and let go in autumn, tree by
  // tree; in spring they bud sparsely and fill out. In winter the phase
  // is past its end.
  bool broadleaf=(vCluster>.5&&vCluster<2.5)||vCluster>3.5;
  if(broadleaf&&(uLeaf.x>=0.||uLeaf.y>=0.)){
    float h=vTree;
    vec3 c=diffuseColor.rgb;
    float lum=dot(c,vec3(.3,.59,.11));
    vec2 across=dFdx(vMapUv),down=dFdy(vMapUv);
    float n=texture2D(uSpeck,vLocal.xz*.83+vLocal.y*.31+h*7.).r*.62+texture2D(uSpeck,vLocal.zy*2.1+h*3.).g*.38;
    if(uLeaf.x>=0.){
      float turn=smoothstep(0.,1.,(uLeaf.x+.12-.36*h)/.32);
      float drop=smoothstep(0.,1.,(uLeaf.x-.26-.26*h)/.55)*.98;
      float k=fract(h*7.13);
      vec3 hue=c;
      hue=mix(hue,lum*vec3(1.9,.52,.24),step(k,.24)*.85);
      hue=mix(hue,lum*vec3(1.45,1.02,.3),step(.78,k)*.7);
      // Leaves do not all turn at once: the sunny side of the crown first.
      // Patch by patch, so a turning crown is green and gold, not brown.
      float ripe=smoothstep(.42,.58,turn+.55*(n-.5)+.06*(vLocal.y-3.));
      vec3 green=lum*vec3(.66,1.16,.38);
      c=mix(green,hue,ripe);
      c=mix(c,lum*vec3(1.06,.74,.46)*.82,drop*.55);
      gone=n<drop;
    }
    if(uLeaf.y>=0.){
      float grown=smoothstep(0.,1.,(uLeaf.y-.03-.14*h)/.32);
      c=mix(lum*vec3(1.08,1.26,.5)*1.12,c,.25+.75*grown);
      gone=n>.2+.85*grown;
    }
    if(gone){
      // The leaf is down, its twig stays. Thin wood keeps its strength in
      // the distance: more cover than the filtered line would give it.
      if(vCluster<1.5||vMapUv.x>1.)discard;
      vec4 twig=textureGrad(map,vMapUv,across,down);
      if(twig.a<.32)discard;
      c=mix(twig.rgb/twig.a*(.3+.25*n),vec3(.6,.62,.66),uLeaf.z*.35*smoothstep(.5,.7,n));
      diffuseColor.a=1.;
    }
    diffuseColor.rgb=c;
  }
  #ifdef BOUGH_COLOUR
  // Snow on the fir boughs comes with the winter, not all at once.
  if(abs(vCluster-3.)<.5&&vColor.b>.68&&vColor.r>.6){
    float n=texture2D(uSpeck,vLocal.xz*1.3+vLocal.y*.7).r;
    if(n>uLeaf.z*1.25-.05)discard;
  }
  #endif
`
const sampleSpray = `
  if(vCluster>1.5 && uReady>.5) {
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
export class FloraPaint {
  readonly leaves: T.MeshLambertMaterial
  readonly focus = { value: 0 }
  readonly ready = { value: 0 }
  readonly breeze = { value: 0 }
  readonly sway = { value: 0 }
  /** Shared with the air: wind towards x, z, strength and gust clock. */
  readonly wind: { value: T.Vector4 }
  /** Autumn phase, 2 in winter or -1, spring phase or -1, snow on the boughs. */
  readonly leaf = { value: new T.Vector4(-1, -1, 0, 0) }
  private readonly speck = speckle()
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
      shader.vertexShader =
        'uniform float uBreeze,uSway;varying float vGust;\n' +
        gustField +
        shader.vertexShader.replace(
          '#include <begin_vertex>',
          `
        #include <begin_vertex>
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
      shader.fragmentShader = ('varying float vGust;\n' + shader.fragmentShader)
        .replace(
          '#include <color_fragment>',
          '#include <color_fragment>\n diffuseColor.rgb*=1.+.3*vGust+.25*vGust*vGust;'
        )
        .replace('#include <lights_lambert_pars_fragment>', translucent.replace('LEAF', 'true'))
        .replace(
          '#include <normal_fragment_begin>',
          `
        #include <normal_fragment_begin>
        if(!gl_FrontFacing)normal=-normal;
        normal=normalize(normal*.48+mat3(viewMatrix)*vec3(0.,.86,0.));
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
    this.first.polygonOffsetUnits = 2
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
        shader.uniforms.uSpeck = { value: this.speck }
        if (seen) shader.uniforms.uFocus = this.focus
        shader.vertexShader =
          foliage +
          gustField +
          (seen ? 'uniform float uFocus;\n' : '') +
          shader.vertexShader.replace('#include <begin_vertex>', bend + (seen ? clearSight : ''))
        shader.fragmentShader =
          (shadow ? '' : '#define BOUGH_COLOUR\n') +
          foliage +
          'uniform sampler2D uBranches,uBark,uSpeck;uniform float uReady;\n' +
          (shadow
            ? shader.fragmentShader.replace('#include <map_fragment>', sampleSpray + seasons)
            : shader.fragmentShader
                .replace('#include <map_fragment>', sampleSpray)
                .replace('#include <color_fragment>', '#include <color_fragment>\n' + seasons))
        // Depth alone needs to know where a leaf ends, and nothing else.
        if (shadow)
          shader.fragmentShader =
            foliage +
            `uniform sampler2D map,uBranches;uniform float uReady;varying vec2 vMapUv;
            void main(){
              if(vCluster>1.5&&uReady>.5){if(texture2D(uBranches,vSpray${seen ? ',-.8' : ''}).a<${paint.alphaTest.toFixed(3)})discard;}
              else if(vCluster>-.5&&texture2D(map,vMapUv).a<${paint.alphaTest.toFixed(3)})discard;
              gl_FragColor=vec4(1.);
            }`
        if (!shadow)
          shader.fragmentShader = shader.fragmentShader
            .replace('#include <lights_lambert_pars_fragment>', translucent.replace('LEAF', 'vCluster>.5&&!gone'))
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
    this.speck.dispose()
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
