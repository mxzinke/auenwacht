shader_type spatial;
render_mode world_vertex_coords, unshaded, cull_disabled;
#define SCHATTEN
#include "baum.gdshaderinc"
void fragment(){
    ALPHA=UV.x>0. ? texture(blatt,UV).a : 1.;
    ALPHA_SCISSOR_THRESHOLD=.39;
}
