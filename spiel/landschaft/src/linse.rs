//! The far distance softens. Godot's own lens works through the whole picture four times and needs the depth settled once more for it;
//! here only the rows that are far enough away are touched.
use godot::classes::{
    CameraAttributesPractical, CompositorEffect, ICompositorEffect, RdSamplerState, RdShaderFile, RdUniform, RenderData, RenderSceneBuffersRd, RenderingDevice, RenderingServer,
    UniformSetCacheRd,
    compositor_effect::EffectCallbackType,
    rendering_device::{DataFormat, SamplerFilter, TextureSamples, TextureUsageBits, UniformType},
    rendering_server::ViewportMsaa,
};
use godot::prelude::*;
use std::sync::Mutex;

#[derive(Clone, Copy, PartialEq)]
pub struct Weite {
    /// Metres in front of the eye where it begins and where it is softest.
    pub ab: f32,
    pub bis: f32,
    /// What is nearer than this softens as well. 0: nothing is that near.
    pub vorn: f32,
    /// How much of the height of the picture is touched, from above.
    pub anteil: f32,
    pub nah: f32,
    pub fern: f32,
}
/// One copy of the scene before Godot draws the panels. The GPU answers a few frames later.
type Foto = Box<dyn Fn(&[u8], Vector2i) + Send + Sync>;
static FOTO: Mutex<Option<Foto>> = Mutex::new(None);
pub fn foto(f: Option<Foto>) {
    *FOTO.lock().unwrap_or_else(|e| e.into_inner()) = f;
}
fn knipse(puffer: &mut Gd<RenderSceneBuffersRd>, chip: &mut Gd<RenderingDevice>, werk: &Werk, f: Foto) {
    // The scene itself cannot be read back. With zero radius the lens's second pass
    // is a linear resize. Only this small copy goes back across the bus.
    let seite = puffer.get_internal_size();
    let ratio = (seite.x as f32 / seite.y.max(1) as f32).clamp(0.75, 3.);
    let gross = Vector2i::new((240. * ratio).round().max(384.) as i32, (384. / ratio).round().max(240.) as i32);
    let wozu = TextureUsageBits::STORAGE_BIT | TextureUsageBits::CAN_COPY_FROM_BIT;
    let bild = puffer.create_texture("linse", "dorfbild", DataFormat::R16G16B16A16_SFLOAT, wozu.ord() as u32, TextureSamples::SAMPLES_1, gross, 1, 1, true, false);
    let (stoff, weg) = werk.schritte[2];
    let was = array![&teil(UniformType::SAMPLER_WITH_TEXTURE, 0, &[werk.linse, puffer.get_color_texture()]), &teil(UniformType::IMAGE, 1, &[bild])];
    let mut wie = PackedByteArray::new();
    for z in [2 * gross.x, 2 * gross.y, 0, 0, 0, 0, 0, 0, 0] {
        wie.extend(z.to_le_bytes());
    }
    let liste = chip.compute_list_begin();
    chip.compute_list_bind_compute_pipeline(liste, weg);
    chip.compute_list_bind_uniform_set(liste, UniformSetCacheRd::get_cache(stoff, 0, &was), 0);
    chip.compute_list_set_push_constant(liste, &wie, wie.len() as u32);
    chip.compute_list_dispatch(liste, (gross.x + 7) as u32 / 8, (gross.y + 7) as u32 / 8, 1);
    chip.compute_list_end();
    let da = Callable::from_sync_fn("Dorfbild", move |args| {
        if let Some(d) = args.first().and_then(|a| a.try_to::<PackedByteArray>().ok()) {
            f(d.as_slice(), gross);
        }
    });
    chip.texture_get_data_async(bild, 0, &da);
}

/// The hook may run on another thread than the camera.
static WEITE: Mutex<Option<Weite>> = Mutex::new(None);
/// True when it has changed.
pub fn stelle(w: Option<Weite>) -> bool {
    std::mem::replace(&mut *WEITE.lock().unwrap(), w) != w
}
/// Godot's own lens as it would be set now, to compare. Ours rests as long as the camera has one.
pub fn godots() -> Option<Gd<CameraAttributesPractical>> {
    let w = (*WEITE.lock().unwrap())?;
    let mut l = CameraAttributesPractical::new_gd();
    l.set_dof_blur_far_enabled(true);
    l.set_dof_blur_amount(WEICH * 1080. / 64.);
    l.set_dof_blur_far_distance(w.ab);
    l.set_dof_blur_far_transition(w.bis - w.ab);
    Some(l)
}
/// How far the blur reaches, as a part of the height of the picture: the same on every screen, and also where the chip enlarges a smaller one.
const WEICH: f32 = 0.0045;
/// To try out: so many times as much.
static STAERKE: Mutex<f32> = Mutex::new(1.);
pub fn staerke() -> std::sync::MutexGuard<'static, f32> {
    STAERKE.lock().unwrap_or_else(|e| e.into_inner())
}

struct Werk {
    schritte: Vec<(Rid, Rid)>,
    linse: Rid,
}
#[derive(GodotClass)]
#[class(base=CompositorEffect, internal)]
pub struct Linse {
    werk: Option<Werk>,
    base: Base<CompositorEffect>,
}

/// Only the thread that draws may give memory of the chip back, and that need not be this one.
pub fn gib_frei(chip: &Gd<RenderingDevice>, stueck: Rid) {
    RenderingServer::singleton().call_on_render_thread(&chip.callable("free_rid").bind(&[stueck.to_variant()]));
}
impl Drop for Linse {
    fn drop(&mut self) {
        let (Some(w), Some(chip)) = (self.werk.take(), RenderingServer::singleton().get_rendering_device()) else { return };
        // What was made from a shader goes with it.
        w.schritte.iter().map(|s| s.0).chain([w.linse]).for_each(|s| gib_frei(&chip, s));
    }
}
#[godot_api]
impl ICompositorEffect for Linse {
    fn init(base: Base<CompositorEffect>) -> Self {
        Self { werk: None, base }
    }
    fn render_callback(&mut self, _wann: i32, was: Option<Gd<RenderData>>) {
        let foto = FOTO.lock().unwrap_or_else(|e| e.into_inner()).take();
        let weite = *WEITE.lock().unwrap();
        if foto.is_none() && weite.is_none() {
            return;
        }
        let Some(mut puffer) = was.and_then(|w| w.get_render_scene_buffers()).and_then(|p| p.try_cast::<RenderSceneBuffersRd>().ok()) else { return };
        let Some(mut chip) = RenderingServer::singleton().get_rendering_device() else { return };
        if self.werk.is_none() {
            self.werk = werk(&mut chip);
        }
        let Some(werk) = &self.werk else { return };
        if let Some(f) = foto {
            knipse(&mut puffer, &mut chip, werk, f);
        }
        let Some(w) = weite else { return };
        let gross = puffer.get_internal_size();
        let glatt = puffer.get_msaa_3d() != ViewportMsaa::DISABLED;
        let halb = ["eins", "zwei"].map(|name| {
            let wozu = TextureUsageBits::SAMPLING_BIT | TextureUsageBits::STORAGE_BIT;
            puffer.create_texture("linse", name, DataFormat::R16G16B16A16_SFLOAT, wozu.ord() as u32, TextureSamples::SAMPLES_1, gross / 2, 1, 1, true, false)
        });
        let (bild, tiefe) = (puffer.get_color_texture(), puffer.get_depth_texture_ex().msaa(glatt).done());
        // Two rows more, so that nothing below them is looked at that was not worked out.
        let zeilen = (((gross.y as f32 * w.anteil) as i32 + 16) & !15).min(gross.y);
        let mut wie = PackedByteArray::new();
        for z in [gross.x, gross.y, zeilen] {
            wie.extend(z.to_le_bytes());
        }
        for z in [WEICH * gross.y as f32 * *staerke(), w.ab, w.bis, w.nah, w.fern, w.vorn] {
            wie.extend(z.to_le_bytes());
        }
        let liste = chip.compute_list_begin();
        for (i, (von, nach, mass)) in [(bild, halb[0], gross / 2), (halb[0], halb[1], gross / 2), (halb[1], bild, gross)].into_iter().enumerate() {
            let (stoff, weg) = werk.schritte[[[1, 2, 4], [0, 2, 3]][glatt as usize][i]];
            let mut was = array![&teil(UniformType::SAMPLER_WITH_TEXTURE, 0, &[werk.linse, von]), &teil(UniformType::IMAGE, 1, &[nach])];
            if i != 1 {
                was.push(&teil(UniformType::SAMPLER_WITH_TEXTURE, 2, &[werk.linse, tiefe]));
            }
            chip.compute_list_bind_compute_pipeline(liste, weg);
            chip.compute_list_bind_uniform_set(liste, UniformSetCacheRd::get_cache(stoff, 0, &was), 0);
            chip.compute_list_set_push_constant(liste, &wie, wie.len() as u32);
            let hoch = if i == 2 { zeilen } else { (zeilen / 2 + 4).min(mass.y) };
            chip.compute_list_dispatch(liste, (mass.x + 7) as u32 / 8, (hoch + 7) as u32 / 8, 1);
            chip.compute_list_add_barrier(liste);
        }
        chip.compute_list_end();
    }
}
pub(crate) fn teil(art: UniformType, wo: i32, was: &[Rid]) -> Gd<RdUniform> {
    let mut u = RdUniform::new_gd();
    u.set_uniform_type(art);
    u.set_binding(wo);
    was.iter().for_each(|r| u.add_id(*r));
    u
}
fn werk(chip: &mut Gd<RenderingDevice>) -> Option<Werk> {
    let datei = try_load::<RdShaderFile>("res://natur/linse.glsl").ok()?;
    let schritte: Option<Vec<_>> = ["sammeln", "sammeln_ungeglaettet", "weich", "mischen", "mischen_ungeglaettet"]
        .iter()
        .map(|n| {
            let stoff = chip.shader_create_from_spirv(&datei.get_spirv_ex().version(*n).done()?);
            Some((stoff, chip.compute_pipeline_create(stoff)))
        })
        .collect();
    let mut wie = RdSamplerState::new_gd();
    wie.set_min_filter(SamplerFilter::LINEAR);
    wie.set_mag_filter(SamplerFilter::LINEAR);
    Some(Werk { schritte: schritte?, linse: chip.sampler_create(&wie) })
}
pub fn haken() -> Gd<CompositorEffect> {
    let mut l = Linse::new_gd();
    l.set_effect_callback_type(EffectCallbackType::POST_TRANSPARENT);
    l.upcast()
}
