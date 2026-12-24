import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_view_bindings::{globals, view},
};

struct Art { wasser: f32, a: f32, b: f32, c: f32 }
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> art: Art;

fn streu(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2(0.1031, 0.1130));
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x * 7.13);
}
fn rauschen(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = p - i;
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(streu(i), streu(i + vec2(1.0, 0.0)), u.x), mix(streu(i + vec2(0.0, 1.0)), streu(i + vec2(1.0, 1.0)), u.x), u.y);
}
/// Height of the ripples; the slope comes from three samples.
fn wellen(p: vec2<f32>, t: f32) -> f32 {
    return 0.5 * rauschen(p * 1.7 + vec2(t * 0.35, t * 0.21))
         + 0.3 * rauschen(p * 4.1 - vec2(t * 0.42, -t * 0.3))
         + 0.2 * rauschen(p * 9.3 + vec2(-t * 0.6, t * 0.5));
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) vorn: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, vorn);
    let p = in.world_position.xz;
    let fern = distance(view.world_position, in.world_position.xyz);
    if art.wasser > 0.5 {
        let t = globals.time;
        let e = 0.06;
        let h = wellen(p, t);
        let dx = wellen(p + vec2(e, 0.0), t) - h;
        let dz = wellen(p + vec2(0.0, e), t) - h;
        let k = 0.55 / (1.0 + fern * 0.05);
        pbr.N = normalize(vec3(-dx * k / e * 0.35, 1.0, -dz * k / e * 0.35));
    } else {
        // Fine grain that the map of the whole valley is too coarse for.
        let nah = 1.0 - smoothstep(12.0, 45.0, fern);
        let korn = rauschen(p * 23.0) * 0.5 + rauschen(p * 61.0) * 0.5;
        let breit = rauschen(p * 3.1);
        pbr.material.base_color = vec4(pbr.material.base_color.rgb * (1.0 + (korn - 0.5) * 0.42 * nah + (breit - 0.5) * 0.16), 1.0);
        let e = 0.012;
        let h0 = rauschen(p * 23.0);
        let gx = rauschen((p + vec2(e, 0.0)) * 23.0) - h0;
        let gz = rauschen((p + vec2(0.0, e)) * 23.0) - h0;
        pbr.N = normalize(pbr.N - vec3(gx, 0.0, gz) * 0.9 * nah);
    }
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
