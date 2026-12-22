import * as T from 'three'
import { Random, tau } from './random'
import { gustField } from './climate'

/** Declarations the ground chunks below need beyond those of the land. */
export const swardHead = `
uniform vec4 uGround,uCover;
uniform vec2 uSpan;
uniform vec3 uSunlight;
uniform float uTime;
${gustField}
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
  colour*=1.+leaves*uWind.z*.32*(gustAt(ground)-.4)*(1.-bluff);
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
    float k=fract(lf.r*3.7+lf.a*2.3);
    vec3 leaf=k<.33?vec3(.5,.11,.035):k<.7?vec3(.68,.27,.04):vec3(.66,.43,.07);
    leaf*=.48+.6*lf.a/.8;
    leaf=mix(leaf,vec3(.36,.25,.14)*(.8+.4*lf.a),annual<1.5||annual>2.5?.75:0.);
    colour=mix(colour,leaf,carpet*.82);
  }
  // Snow lies first in the grass, last on the stones and in the lanes,
  // which turn to slush and ruts instead.
  float depth=uGround.y;
  float snowed=0.;
  if(depth>.002){
    float lie=clamp(.19+leaves*.63+(blade.a+gravel.r-1.)*.37+.061*vMeadow.y-.52*rock,.11,.95);
    float drift=texture2D(uClouds,ground*.041+.37).r*.62+gravel.a*.38;
    snowed=smoothstep(.0,.22,depth*1.45-(1.-lie)*.75-drift*.55+.3);
    float lane=(1.-leaves)*(1.-bluff)*(1.-rock);
    vec3 fresh=vec3(.79,.85,.91)*(.9+.34*stroke);
    vec3 slush=mix(colour*.55,vec3(.47,.46,.44),.5)*(.82+.4*stroke+.25*(gravel.g-.5));
    float muddy=lane*smoothstep(.35,.6,blade.g*.5+gravel.r*.5+.2-depth*.25);
    colour=mix(colour*(1.-.24*min(1.,depth*3.)),mix(fresh,slush,muddy),snowed);
  }
  // Old snow survives on the highest, upward-facing ridges.
  float snow=smoothstep(9.54,13.4,vMeadow.y+(gravel.a-.5)*2.1)*(1.-rock*.76);
  diffuseColor.rgb=mix(colour,vec3(.764,.808,.85)*(.9+.52*stroke),snow);
  diffuseColor.rgb*=1.-texture2D(uFoliage,vMapUv).g*vec3(.547,.478,.359);
  // Rain soaks the earth; puddles grow slowly in the ruts of the lanes and
  // in the hollows, and shrink again long after the last drop.
  vec4 dip=texture2D(uClouds,ground*.093+.61);
  float pool=uGround.x;
  float hollow=dip.r*.7+dip.g*.3+.05*pool-.035*leaves;
  puddle=step(.01,pool)*(1.-leaves*(.9-.4*pool))*(1.-bluff)*(1.-smoothstep(.02,.06,steep))*smoothstep(.8-.085*pool,.83-.085*pool,hollow+(blade.b-.5)*.03)*step(.12,vMeadow.y)*(1.-snowed);
  diffuseColor.rgb*=1.-uWet*(.2+.17*(1.-leaves))*(1.-snow)*(1.-snowed);
  diffuseColor.rgb*=1.-.8*puddle;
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
    // Still water mirrors the sky and its clouds; falling drops ring it.
    vec3 look=normalize(vMeadow-cameraPosition);
    vec3 ring=uGround.w>.02&&uRich>.5?drops(vMeadow.xz,uTime)*uGround.w:vec3(0.);
    vec3 ray=reflect(look,normalize(vec3(ring.x*.35,1.,ring.y*.35)));
    vec3 sky=mix(uMist,uZenith,pow(clamp(ray.y,0.,1.),.5));
    vec2 q=ray.xz/(ray.y+.16);
    float cloud=texture2D(uClouds,q*.115+uTime*vec2(.0021,.0009)).r*.62+texture2D(uClouds,q*.31+.31).g*.38;
    sky=mix(sky,uMist*.66+uSunlight*.3,smoothstep(uCover.x,uCover.x+.24,cloud)*.85);
    float fresnel=.12+.88*pow(1.-clamp(-look.y,0.,1.),4.);
    float edge=smoothstep(.0,.5,puddle);
    totalEmissiveRadiance+=sky*edge*fresnel*.62+uMist*ring.z*.3*edge;
  }
`
