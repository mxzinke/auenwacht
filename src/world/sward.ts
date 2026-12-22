import * as T from 'three'
import { Random, tau } from './random'

/** One small, seamless texture shared by all landscapes. Red stores
 * meadow strokes and green holds stones and grit. Two independent grain
 * fields break up repetition. No landscape-sized close-up image. */
export function groundDetail() {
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
  const tex = new T.DataTexture(new Uint8Array(data.buffer), N, N, T.RGBAFormat)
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
  if(annual>2.5){
     float frost=clamp(.19+leaves*.63+(blade.a+gravel.r-1.)*.37+.061*vMeadow.y-.52*rock,.11,.95);
     colour=mix(colour*.74,vec3(.71,.81,.87)*(.88+.43*stroke),frost);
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
  // Old snow survives on the highest, upward-facing ridges.
  float snow=smoothstep(9.54,13.4,vMeadow.y+(gravel.a-.5)*2.1)*(1.-rock*.76);
  diffuseColor.rgb=mix(colour,vec3(.764,.808,.85)*(.9+.52*stroke),snow);
  diffuseColor.rgb*=1.-texture2D(uFoliage,vMapUv).g*vec3(.547,.478,.359);
  // Rain soaks the earth and stands in the ruts of the lanes.
  vec4 dip=texture2D(uClouds,ground*.093+.61);
  puddle=uWet*(1.-leaves)*(1.-bluff)*(1.-smoothstep(.02,.06,steep))*smoothstep(.73,.79,dip.r*.7+dip.g*.3+.05*uWet)*step(.12,vMeadow.y);
  diffuseColor.rgb*=1.-uWet*(.2+.17*(1.-leaves))*(1.-snow);
  diffuseColor.rgb*=1.-.62*puddle;
`
/** Real relief under the painted ground: ledges in the rock, soft tussocks
 * in the grass. The sun reads it like any other surface. */
export const rise = `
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
`
export const sheen = `
  if(puddle>.01){
    vec3 look=normalize(vViewPosition);
    float grazing=pow(1.-clamp(dot(look,normal),0.,1.),2.5);
    totalEmissiveRadiance+=mix(uMist,uZenith,.35)*puddle*(.1+.6*grazing)*(.85+.3*texture2D(uClouds,vMeadow.xz*.05).r);
  }
`
