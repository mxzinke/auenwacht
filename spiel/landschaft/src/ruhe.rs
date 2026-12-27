//! Calms the picture where the chip enlarges a smaller one: a trace of softness before the enlargement, see ruhe.glsl.
//! Whoever has every point painted never comes through here.
use crate::linse::{gib_frei, teil};
use godot::classes::{
    CompositorEffect, ICompositorEffect, RdShaderFile, RenderData, RenderSceneBuffersRd, RenderingDevice, RenderingServer, UniformSetCacheRd,
    compositor_effect::EffectCallbackType,
    rendering_device::{DataFormat, TextureSamples, TextureUsageBits, UniformType},
};
use godot::prelude::*;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// How much of a point comes from its neighbours, in percent. 0: the pass is left out.
pub static ANTEIL: AtomicU32 = AtomicU32::new(40);

#[derive(GodotClass)]
#[class(base=CompositorEffect, internal)]
pub struct Ruhe {
    werk: Option<[(Rid, Rid); 2]>,
    base: Base<CompositorEffect>,
}
impl Drop for Ruhe {
    fn drop(&mut self) {
        let (Some(w), Some(chip)) = (self.werk.take(), RenderingServer::singleton().get_rendering_device()) else { return };
        // What was made from a shader goes with it.
        w.iter().for_each(|s| gib_frei(&chip, s.0));
    }
}
#[godot_api]
impl ICompositorEffect for Ruhe {
    fn init(base: Base<CompositorEffect>) -> Self {
        Self { werk: None, base }
    }
    fn render_callback(&mut self, _wann: i32, was: Option<Gd<RenderData>>) {
        let anteil = ANTEIL.load(Relaxed);
        let Some(mut puffer) = was.and_then(|w| w.get_render_scene_buffers()).and_then(|p| p.try_cast::<RenderSceneBuffersRd>().ok()) else { return };
        let gross = puffer.get_internal_size();
        if anteil == 0 || gross == puffer.get_target_size() {
            return;
        }
        let Some(mut chip) = RenderingServer::singleton().get_rendering_device() else { return };
        if self.werk.is_none() {
            self.werk = werk(&mut chip);
        }
        let Some(werk) = &self.werk else { return };
        let kladde = puffer.create_texture(
            "ruhe",
            "kladde",
            DataFormat::A2B10G10R10_UNORM_PACK32,
            TextureUsageBits::STORAGE_BIT.ord() as u32,
            TextureSamples::SAMPLES_1,
            gross,
            1,
            1,
            true,
            false,
        );
        let mut wie = PackedByteArray::new();
        [gross.x, gross.y].iter().for_each(|z| wie.extend(z.to_le_bytes()));
        [anteil as f32 * 0.01, 0.].iter().for_each(|z| wie.extend(z.to_le_bytes()));
        let stuecke = array![&teil(UniformType::IMAGE, 0, &[puffer.get_color_texture()]), &teil(UniformType::IMAGE, 1, &[kladde])];
        let liste = chip.compute_list_begin();
        for (stoff, weg) in *werk {
            chip.compute_list_bind_compute_pipeline(liste, weg);
            chip.compute_list_bind_uniform_set(liste, UniformSetCacheRd::get_cache(stoff, 0, &stuecke), 0);
            chip.compute_list_set_push_constant(liste, &wie, wie.len() as u32);
            chip.compute_list_dispatch(liste, (gross.x + 7) as u32 / 8, (gross.y + 7) as u32 / 8, 1);
            chip.compute_list_add_barrier(liste);
        }
        chip.compute_list_end();
    }
}
fn werk(chip: &mut Gd<RenderingDevice>) -> Option<[(Rid, Rid); 2]> {
    let datei = try_load::<RdShaderFile>("res://natur/ruhe.glsl").ok()?;
    let mut schritt = |name: &str| {
        let stoff = chip.shader_create_from_spirv(&datei.get_spirv_ex().version(name).done()?);
        Some((stoff, chip.compute_pipeline_create(stoff)))
    };
    Some([schritt("sammeln")?, schritt("zurueck")?])
}
pub fn haken() -> Gd<CompositorEffect> {
    let mut r = Ruhe::new_gd();
    r.set_effect_callback_type(EffectCallbackType::POST_TRANSPARENT);
    r.upcast()
}
