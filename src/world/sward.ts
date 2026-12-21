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
  // Grey limestone bedding breaks through on steep, exposed faces.
  float bluff=smoothstep(.082,.42,1.-normalize(vUp).y+.15*(gravel.a-.43));
  float seam=vMeadow.y*1.67+ground.x*.22+ground.y*.082+.44*gravel.a+.29*blade.b;
  float split=abs(fract(seam)-.48);
  float layered=.69+smoothstep(.0,.082,split)*.26+.16*cos(seam*3.141592);
  vec3 shelf=vec3(.223,.217,.207)*layered*(.76+gravel.g*.51+stroke*.67);
  colour=mix(colour,shelf,bluff);
  colour*=1.+vRelief.y*vec3(.26,.178,.081)-vRelief.x*vec3(.38,.275,.154);
  // Old snow survives on the highest, upward-facing ridges.
  float snow=smoothstep(9.54,13.4,vMeadow.y+(gravel.a-.5)*2.1)*(1.-rock*.76);
  diffuseColor.rgb=mix(colour,vec3(.764,.808,.85)*(.9+.52*stroke),snow);
  diffuseColor.rgb*=1.-texture2D(uFoliage,vMapUv).g*vec3(.547,.478,.359);
`
