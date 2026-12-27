//! Calms the picture where the chip enlarges a smaller one: a trace of softness before the enlargement, see ruhe.glsl.
//! Whoever has every point painted never comes through here. Our own Godot does the same while it maps the tones, for a fifth of the cost,
//! and says so with a setting the official one does not have. There this pass is left out, else the picture would be softened twice.
use crate::linse::{gib_frei, teil};
use godot::classes::{
    CompositorEffect, ICompositorEffect, ProjectSettings, RdShaderFile, RenderData, RenderSceneBuffersRd, RenderingDevice, RenderingServer, UniformSetCacheRd,
    compositor_effect::EffectCallbackType, rendering_device::UniformType,
};
use godot::prelude::*;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// How much of a point comes from its neighbours, in percent. 0: the pass is left out.
pub static ANTEIL: AtomicU32 = AtomicU32::new(40);

#[derive(GodotClass)]
#[class(base=CompositorEffect, internal)]
pub struct Ruhe {
    werk: Option<(Rid, Rid)>,
    base: Base<CompositorEffect>,
}
impl Drop for Ruhe {
    fn drop(&mut self) {
        let (Some(w), Some(chip)) = (self.werk.take(), RenderingServer::singleton().get_rendering_device()) else { return };
        // What was made from a shader goes with it.
        gib_frei(&chip, w.0);
    }
}
#[godot_api]
impl ICompositorEffect for Ruhe {
    fn init(base: Base<CompositorEffect>) -> Self {
        Self { werk: None, base }
    }
    fn render_callback(&mut self, _wann: i32, was: Option<Gd<RenderData>>) {
        let anteil = ANTEIL.load(Relaxed);
        let Some(puffer) = was.and_then(|w| w.get_render_scene_buffers()).and_then(|p| p.try_cast::<RenderSceneBuffersRd>().ok()) else { return };
        let gross = puffer.get_internal_size();
        if anteil == 0 || gross == puffer.get_target_size() {
            return;
        }
        let Some(mut chip) = RenderingServer::singleton().get_rendering_device() else { return };
        if self.werk.is_none() {
            self.werk = werk(&mut chip);
        }
        let Some((stoff, weg)) = self.werk else { return };
        let stuecke = array![&teil(UniformType::IMAGE, 0, &[puffer.get_color_texture()])];
        let liste = chip.compute_list_begin();
        chip.compute_list_bind_compute_pipeline(liste, weg);
        chip.compute_list_bind_uniform_set(liste, UniformSetCacheRd::get_cache(stoff, 0, &stuecke), 0);
        // The black tiles, then the white ones.
        for weiss in 0..2_i32 {
            let mut wie = PackedByteArray::new();
            [gross.x, gross.y].iter().for_each(|z| wie.extend(z.to_le_bytes()));
            wie.extend((anteil as f32 * 0.01).to_le_bytes());
            wie.extend(weiss.to_le_bytes());
            chip.compute_list_set_push_constant(liste, &wie, wie.len() as u32);
            chip.compute_list_dispatch(liste, (gross.x + 15) as u32 / 16, (gross.y + 7) as u32 / 8, 1);
            chip.compute_list_add_barrier(liste);
        }
        chip.compute_list_end();
    }
}
fn werk(chip: &mut Gd<RenderingDevice>) -> Option<(Rid, Rid)> {
    let datei = try_load::<RdShaderFile>("res://natur/ruhe.glsl").ok()?;
    let stoff = chip.shader_create_from_spirv(&datei.get_spirv()?);
    Some((stoff, chip.compute_pipeline_create(stoff)))
}
/// None where the engine sees to it itself.
pub fn haken() -> Option<Gd<CompositorEffect>> {
    if ProjectSettings::singleton().has_setting("rendering/scaling_3d/calm_before_upscaling") {
        return None;
    }
    let mut r = Ruhe::new_gd();
    r.set_effect_callback_type(EffectCallbackType::POST_TRANSPARENT);
    Some(r.upcast())
}
