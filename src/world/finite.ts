import * as T from 'three'

/** One number that is none spreads through every filter behind it and ends
 * as a black patch. Drivers for Apple's chips treat such numbers differently
 * from all others, so no shader relies on min, max or clamp to drop them.
 * The bits tell them apart even where a compiler assumes finite numbers. */
export const finite = `
bool broken(highp vec4 c){
  return any(equal(floatBitsToUint(c)&uvec4(0x7f800000u),uvec4(0x7f800000u)));
}`

function change(chunk: keyof typeof T.ShaderChunk, from: string, to: string) {
  if (!T.ShaderChunk[chunk].includes(from)) throw new Error('shader ' + chunk)
  T.ShaderChunk[chunk] = T.ShaderChunk[chunk].replace(from, to)
}
// Opposite normals can cancel out between two corners of a triangle.
change(
  'normal_fragment_begin',
  'normalize( vNormal )',
  'dot(vNormal,vNormal)>1e-12?normalize(vNormal):vec3(0.,0.,1.)'
)
// Seen from the side the tangent frame collapses to almost nothing.
change(
  'normalmap_pars_fragment',
  '( det == 0.0 ) ? 0.0 : inversesqrt( det )',
  'det > 1e-24 ? inversesqrt( det ) : 0.'
)
// A point without an answer to the light keeps its own colour in half shade.
// Half precision ends at 65504, and a blend may still add to it.
change(
  'opaque_fragment',
  'gl_FragColor = vec4( outgoingLight, diffuseColor.a );',
  `gl_FragColor=broken(vec4(outgoingLight,1.))?vec4(diffuseColor.rgb*.35,diffuseColor.a):vec4(min(outgoingLight,vec3(4000.)),diffuseColor.a);`
)
T.ShaderChunk.common += finite
// Houses and crowns are drawn twice, first for their depth alone. Both
// programs have to put every corner in exactly the same place.
T.ShaderChunk.clipping_planes_pars_vertex += '\ninvariant gl_Position;\n'
