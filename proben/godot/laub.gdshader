shader_type spatial;
render_mode world_vertex_coords, cull_disabled;
#include "wind.gdshaderinc"
uniform sampler2D bild : source_color, filter_linear_mipmap_anisotropic;

void vertex() {
	VERTEX = beuge(VERTEX, MODEL_MATRIX[3].xyz, (VERTEX.y - MODEL_MATRIX[3].y) / MODEL_MATRIX[1].y);
}
void fragment() {
	// The normals belong to the whole plant, not to the single leaf.
	NORMAL = FRONT_FACING ? NORMAL : -NORMAL;
	vec4 f = texture(bild, UV);
	ALBEDO = f.rgb * COLOR.rgb / 0.6;
	ALPHA = f.a;
	ALPHA_SCISSOR_THRESHOLD = 0.43;
	ROUGHNESS = 0.75;
	SPECULAR = 0.25;
}
