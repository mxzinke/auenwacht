import bevy_pbr::render::{
    mesh_functions,
    view_transformations::position_world_to_clip,
};
@if(PREPASS_PIPELINE)
import bevy_pbr::prepass::io::{Vertex, VertexOutput, decompress_vertex};
@if(PREPASS_PIPELINE)
import bevy_render::globals::Globals;
@else
import bevy_pbr::render::{
    mesh_view_bindings::globals,
    forward_io::{Vertex, VertexOutput, decompress_vertex},
};

@if(PREPASS_PIPELINE)
@group(0) @binding(1) var<uniform> globals: Globals;

struct Wind { staerke: f32, hoehe: f32, a: f32, b: f32 }
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> wind: Wind;

fn beuge(p: vec3<f32>, fuss: vec3<f32>, lokal: vec3<f32>) -> vec3<f32> {
    let t = globals.time;
    let h = clamp(lokal.y / wind.hoehe, 0.0, 1.0);
    let welle = dot(fuss.xz, vec2(0.254, 0.107)) - t * 0.9;
    let boe = 0.55 + 0.45 * sin(welle) * sin(welle * 0.37 + 1.7);
    let flattern = sin(t * 3.1 + dot(p, vec3(3.7, 2.9, 4.3))) * 0.18;
    let weg = wind.staerke * h * h * boe * (0.7 + 0.3 * sin(welle * 3.0) + flattern);
    return p + vec3(weg, -weg * 0.12, weg * 0.35);
}

@vertex
fn vertex(roh: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let v = decompress_vertex(roh, roh.instance_index);
    let welt = mesh_functions::get_world_from_local(roh.instance_index);
    var p = mesh_functions::mesh_position_local_to_world(welt, vec4<f32>(v.position, 1.0));
    p = vec4(beuge(p.xyz, welt[3].xyz, v.position), 1.0);
    out.world_position = p;
    out.position = position_world_to_clip(p.xyz);
@if(PREPASS_PIPELINE && UNCLIPPED_DEPTH_ORTHO_EMULATION) {
    out.unclipped_depth = out.position.z;
    out.position.z = min(out.position.z, 1.0);
}
@if(VERTEX_NORMALS && (!PREPASS_PIPELINE || NORMAL_PREPASS_OR_DEFERRED_PREPASS))
    out.world_normal = mesh_functions::mesh_normal_local_to_world(v.normal, roh.instance_index);
@if(VERTEX_UVS_A)
    out.uv = v.uv;
@if(VERTEX_COLORS)
    out.color = v.color;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = roh.instance_index;
@if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(roh.instance_index, welt[3]);
    return out;
}
