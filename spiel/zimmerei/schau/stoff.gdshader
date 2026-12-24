shader_type spatial;
uniform sampler2D farbe : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D relief : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D rau : repeat_enable, filter_linear_mipmap_anisotropic;
uniform float kachel = 2.;
uniform bool muster = true;
uniform float stand = 1.;
uniform float licht = 0.;
uniform bool winter = false;
varying float oben;
void vertex() {
  oben = (MODEL_MATRIX * vec4(NORMAL,0.)).y;
}
void fragment() {
  if (UV2.x > stand + 0.0001) discard;
  vec2 ort = UV/kachel;
  ALBEDO = COLOR.rgb * 3. * COLOR.a;
  ROUGHNESS = 0.8;
  if(muster){
  ALBEDO *= texture(farbe,ort).rgb;
  NORMAL_MAP = texture(relief,ort).rgb;
  ROUGHNESS = texture(rau,ort).r;
  }
  if (winter) ALBEDO = mix(ALBEDO, vec3(.82,.87,.93), smoothstep(.35,.6,oben));
  EMISSION = vec3(1.,0.4,0.09)*licht;
}
