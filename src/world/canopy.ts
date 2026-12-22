import * as T from 'three'
import { barkMap } from './bark'
import boughs from '../art/boughs.png'

// A single spray sheet supplies both the visible branches and the precise
// cutout shadows. The four quadrants use the same local leaf coordinates.
const foliage = `
  varying float vCluster;
  varying vec2 vSpray;
  uniform float uBreeze,uSway;
`
const bend = `
  #include <begin_vertex>
  vCluster=0.;
  vec2 section=floor(uv*4.);
  vec2 local=clamp((uv*4.-section-.009)/.982,0.,1.);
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
  #ifdef USE_INSTANCING
    if(uSway>.0 && position.y>.0){
      // A broad gust front passes over neighbouring trees. Local flex
      // trails behind the trunk, and the finer twigs flutter independently.
      vec3 world=mat3(instanceMatrix)*position;
      vec2 foot=instanceMatrix[3].xz;
      float time=uBreeze;
      float phase=dot(foot,vec2(.254,.107))-time*2.35;
      float rise=clamp(position.y*.207,0.,1.3);
      float gust=smoothstep(-.53,.96,sin(phase+.19*sin(foot.y*.39-time))+.55*sin(.54*phase+foot.y*.162-time*.72));
      float air=(.24+.765*gust);
      float tilt=sin(.61*dot(foot,vec2(.61,.458))-time*2.+rise*.83);
      float sway=air*rise*rise*(.213+.119*tilt);
      vec3 motion=vec3(sway,-sway*.061,sway*.315+.062*rise*sin(phase*1.41+position.y*.7));
      if(vCluster>1.5){
        float flick=sin(dot(world,vec3(3.47,1.51,-3.76))-time*6.379+phase);
        float soften=smoothstep(.04,.77,vCluster==3.?local.y:1.-local.y);
        float tip=soften*air*(.032*rise+.076);
        motion+=tip*vec3(.39+.61*flick,.88*flick,.69*cos(phase*2.-time*3.1+world.x*4.3));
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
const sampleSpray = `
  if(vCluster>1.5 && uReady>.5) {
    vec4 leaf=texture2D(uBranches,vSpray);
    // The branch tint comes from the season and species. Retain the fine
    // value structure, ridges of the needles and the dark wood of the twigs.
    float value=.069+1.583*leaf.g;
    if(vCluster==3.)value*=1.16;
    if(vCluster>4.5)value*=.786;
    diffuseColor*=vec4(vec3(value)*(1.+.35*(leaf.rgb-leaf.g)),leaf.a);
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
  readonly depth: T.MeshDepthMaterial
  readonly simple = new T.MeshLambertMaterial({ vertexColors: true, side: T.DoubleSide })
  readonly meadow = new T.MeshLambertMaterial({ vertexColors: true, side: T.DoubleSide })
  private readonly bark = barkMap()
  private readonly twigs = new T.TextureLoader().load(boughs, () => {
    this.ready.value = 1
  })
  constructor(mat: T.MeshLambertMaterial) {
    this.meadow.onBeforeCompile = shader => {
      shader.uniforms.uBreeze = this.breeze
      shader.uniforms.uSway = this.sway
      shader.vertexShader =
        'uniform float uBreeze,uSway;\n' +
        shader.vertexShader.replace(
          '#include <begin_vertex>',
          `
        #include <begin_vertex>
        #ifdef USE_INSTANCING
          vec2 foot=instanceMatrix[3].xz;
          float p=dot(foot,vec2(.254,.107))-uBreeze*2.35;
          float gust=smoothstep(-.53,.96,sin(p+.19*sin(foot.y*.39-uBreeze))+.55*sin(.54*p+foot.y*.162-uBreeze*.72));
          float flex=clamp(position.y*1.4,0.,1.);
          float across=uSway*flex*flex*(.031+gust*.156)*(.71+.29*sin(p*3.+foot.y*.49-uBreeze*2.2));
          vec3 delta=vec3(across,-across*.16,across*.32);
          transformed+=vec3(dot(normalize(instanceMatrix[0].xyz),delta),delta.y,dot(normalize(instanceMatrix[2].xyz),delta));
        #endif
      `
        )
      shader.fragmentShader = shader.fragmentShader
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
    for (const paint of [this.leaves, this.depth]) {
      const shadow = paint === this.depth
      paint.customProgramCacheKey = () => (shadow ? 'bough-shadow' : 'bough-colour')
      paint.onBeforeCompile = shader => {
        shader.uniforms.uBranches = { value: this.twigs }
        shader.uniforms.uBark = { value: this.bark }
        shader.uniforms.uReady = this.ready
        shader.uniforms.uBreeze = this.breeze
        shader.uniforms.uSway = this.sway
        if (!shadow) shader.uniforms.uFocus = this.focus
        shader.vertexShader =
          foliage +
          (shadow ? '' : 'uniform float uFocus;\n') +
          shader.vertexShader.replace('#include <begin_vertex>', bend + (shadow ? '' : clearSight))
        shader.fragmentShader =
          foliage +
          'uniform sampler2D uBranches,uBark;uniform float uReady;\n' +
          shader.fragmentShader.replace('#include <map_fragment>', sampleSpray)
        if (!shadow)
          shader.fragmentShader = shader.fragmentShader
            .replace('#include <lights_lambert_pars_fragment>', translucent.replace('LEAF', 'vCluster>1.5'))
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
    this.twigs.dispose()
    this.leaves.dispose()
    this.depth.dispose()
    this.simple.dispose()
    this.meadow.dispose()
  }
}
