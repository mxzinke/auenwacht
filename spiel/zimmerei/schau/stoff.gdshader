shader_type spatial;
uniform sampler2D farbe : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D relief : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D rau : repeat_enable, filter_linear_mipmap_anisotropic;
uniform float kachel = 2.;
uniform bool muster = true;
uniform float stand = 1.;
uniform float licht = 0.;
void fragment() {
  if (UV2.x > stand + 0.0001) discard;
  vec2 ort = UV/kachel;
  ALBEDO = pow((COLOR.rgb + vec3(0.055))/1.055,vec3(2.4)) * 3. * COLOR.a;
  ROUGHNESS = 0.8;
  if(muster){
  ALBEDO *= texture(farbe,ort).rgb;
  NORMAL_MAP = texture(relief,ort).rgb;
  ROUGHNESS = texture(rau,ort).r;
  }
  EMISSION = vec3(1.,0.4,0.09)*licht;
}
