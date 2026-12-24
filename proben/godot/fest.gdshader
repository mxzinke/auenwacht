shader_type spatial;
render_mode world_vertex_coords, cull_disabled;
#include "wind.gdshaderinc"
uniform sampler2D bild : source_color, hint_default_white, filter_linear_mipmap_anisotropic;
uniform float hell = 1.0;

void vertex() {
	VERTEX = beuge(VERTEX, MODEL_MATRIX[3].xyz, (VERTEX.y - MODEL_MATRIX[3].y) / MODEL_MATRIX[1].y);
}
void fragment() {
	ALBEDO = texture(bild, UV).rgb * COLOR.rgb * hell;
	ROUGHNESS = 0.9;
	SPECULAR = 0.2;
}
