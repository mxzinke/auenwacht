//! The contact shade under eaves, bushes and people, reckoned from the depth alone. Godot's own is the same picture, but it makes every solid
//! thing paint its normals beforehand, a pass with all its pictures, and settles those: three times what the shade itself costs.
//! On the way falls off which way everything faces, for the light on the edges.
use crate::linse::teil;
use godot::classes::{
    Environment, RdSamplerState, RdShaderFile, RenderData, RenderSceneBuffersRd, RenderingDevice, RenderingServer, UniformSetCacheRd,
    rendering_device::{DataFormat, SamplerFilter, SamplerRepeatMode, TextureSamples, TextureUsageBits, UniformType},
    rendering_server::ViewportMsaa,
};
use godot::prelude::*;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

const RADIUS: f32 = 1.6;
const STEIL: f32 = 1.35;
static AN: AtomicBool = AtomicBool::new(true);
/// The bits of a number, for the hook may run on another thread.
static KRAFT: AtomicU32 = AtomicU32::new(0);

/// Turns the shade on or off.
pub fn schalte(an: bool) {
    AN.store(an, Relaxed);
}
/// Godot's own is told as well, to compare.
pub fn kraft(luft: &mut Gd<Environment>, wie: f32) {
    KRAFT.store(wie.to_bits(), Relaxed);
    luft.set_ssao_radius(RADIUS);
    luft.set_ssao_power(STEIL);
    luft.set_ssao_intensity(wie);
}

/// Belongs to the hook that works with it, and goes with it.
pub struct Werk {
    /// Depth, depth of an unsmoothed picture, gather, soften, mix, edges.
    schritte: Vec<(Rid, Rid)>,
    linse: Rid,
    spiegel: Rid,
}
impl Drop for Werk {
    fn drop(&mut self) {
        let Some(chip) = RenderingServer::singleton().get_rendering_device() else { return };
        // What was made from a shader goes with it. The hook may be dropped on another thread than the one that draws.
        self.schritte.iter().map(|s| s.0).chain([self.linse, self.spiegel]).for_each(|s| crate::linse::gib_frei(&chip, s));
    }
}
fn werk(chip: &mut Gd<RenderingDevice>) -> Option<Werk> {
    let datei = try_load::<RdShaderFile>("res://natur/fugen.glsl").ok()?;
    let schritte: Option<Vec<_>> = ["tiefe", "tiefe_ungeglaettet", "sammeln", "weich", "mischen", "kante"]
        .iter()
        .map(|n| {
            let stoff = chip.shader_create_from_spirv(&datei.get_spirv_ex().version(*n).done()?);
            Some((stoff, chip.compute_pipeline_create(stoff)))
        })
        .collect();
    let mut wie = RdSamplerState::new_gd();
    wie.set_min_filter(SamplerFilter::LINEAR);
    wie.set_mag_filter(SamplerFilter::LINEAR);
    let linse = chip.sampler_create(&wie);
    wie.set_repeat_u(SamplerRepeatMode::MIRRORED_REPEAT);
    wie.set_repeat_v(SamplerRepeatMode::MIRRORED_REPEAT);
    Some(Werk { schritte: schritte?, linse, spiegel: chip.sampler_create(&wie) })
}

pub const ORT: &str = "fugen";
pub const TIEFE: &str = "tiefe";
pub const NORMALEN: &str = "normalen";
pub const SCHATTEN: &str = "schatten";
pub const KANTEN: &str = "kanten";

/// To be called when the depth is there and nothing else is painted yet.
pub fn rechne(w: &mut Option<Werk>, was: &Gd<RenderData>, puffer: &mut Gd<RenderSceneBuffersRd>) {
    let Some(mut chip) = RenderingServer::singleton().get_rendering_device() else { return };
    let Some(lage) = was.get_render_scene_data() else { return };
    if w.is_none() {
        *w = werk(&mut chip);
    }
    let Some(w) = w else { return };
    let gross = puffer.get_internal_size();
    let klein = (gross + Vector2i::new(3, 3)) / 4;
    let glatt = puffer.get_msaa_3d() != ViewportMsaa::DISABLED;
    let wozu = (TextureUsageBits::SAMPLING_BIT | TextureUsageBits::STORAGE_BIT | TextureUsageBits::CAN_COPY_TO_BIT).ord() as u32;
    let neu = !puffer.has_texture(ORT, SCHATTEN);
    let mut blatt = |name: &str, art: DataFormat, mass: Vector2i, lagen: u32| puffer.create_texture(ORT, name, art, wozu, TextureSamples::SAMPLES_1, mass, lagen, 1, true, false);
    let tiefe = blatt(TIEFE, DataFormat::R32_SFLOAT, gross, 1);
    let normalen = blatt(NORMALEN, DataFormat::R8G8_UNORM, gross, 1);
    let fern = blatt("fern", DataFormat::R16_SFLOAT, klein, 4);
    let eins = blatt("eins", DataFormat::R8G8_UNORM, klein, 4);
    let zwei = blatt("zwei", DataFormat::R8G8_UNORM, klein, 4);
    let schatten = blatt(SCHATTEN, DataFormat::R8_UNORM, gross, 1);
    let halb = (gross + Vector2i::ONE) / 2;
    let kanten = blatt(KANTEN, DataFormat::R8G8_UNORM, halb, 1);
    let an = AN.load(Relaxed);
    if neu || !an {
        chip.texture_clear(schatten, Color::WHITE, 0, 1, 0, 1);
    }
    // It comes with the depth the way the chip keeps it.
    let p = lage.get_cam_projection();
    let mut wie = PackedByteArray::new();
    for z in [gross.x, gross.y, klein.x, klein.y] {
        wie.extend(z.to_le_bytes());
    }
    for z in [1. / p.cols[0].x, 1. / p.cols[1].y.abs(), p.cols[2].z, p.cols[3].z, RADIUS, f32::from_bits(KRAFT.load(Relaxed)), STEIL, 0.5, 0.06, 0.02] {
        wie.extend(z.to_le_bytes());
    }
    use UniformType as U;
    let von = puffer.get_depth_texture_ex().msaa(glatt).done();
    let bild = |wo: i32, was: Rid| teil(U::IMAGE, wo, &[was]);
    let sicht = |wo: i32, linse: Rid, was: Rid| teil(U::SAMPLER_WITH_TEXTURE, wo, &[linse, was]);
    let flach = |v: Vector2i| [(v.x + 7) as u32 / 8, (v.y + 7) as u32 / 8];
    let mut liste = vec![
        (if glatt { 0 } else { 1 }, array![&sicht(0, w.linse, von), &bild(1, tiefe), &bild(2, normalen), &bild(3, fern)], flach(gross), 1),
        (5, array![&sicht(0, w.linse, tiefe), &sicht(1, w.linse, normalen), &bild(2, kanten)], flach(halb), 1),
    ];
    if an {
        liste.extend([
            (2, array![&sicht(0, w.spiegel, fern), &sicht(1, w.linse, normalen), &bild(2, eins)], flach(klein), 4),
            (3, array![&sicht(0, w.spiegel, eins), &bild(1, zwei)], flach(klein), 4),
            (3, array![&sicht(0, w.spiegel, zwei), &bild(1, eins)], flach(klein), 4),
            (4, array![&sicht(0, w.linse, eins), &bild(1, schatten)], flach(gross), 1),
        ]);
    }
    let l = chip.compute_list_begin();
    for (nr, teile, [x, y], z) in liste {
        let (stoff, weg) = w.schritte[nr];
        chip.compute_list_bind_compute_pipeline(l, weg);
        chip.compute_list_bind_uniform_set(l, UniformSetCacheRd::get_cache(stoff, 0, &teile), 0);
        chip.compute_list_set_push_constant(l, &wie, wie.len() as u32);
        chip.compute_list_dispatch(l, x, y, z);
        chip.compute_list_add_barrier(l);
    }
    chip.compute_list_end();
}
