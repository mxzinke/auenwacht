//! Hands the depth and the picture of everything solid to the shaders that look through something. Without this Godot
//! settles the smoothed edges a second time and copies both, for something that already exists.
use godot::classes::{
    CompositorEffect, ICompositorEffect, Image, ImageTexture, MeshInstance3D, ProjectSettings, RenderData, RenderSceneBuffersRd, RenderingServer, ResourceLoader, ShaderInclude, Texture2Drd, Viewport,
    VisibleOnScreenNotifier3D, compositor_effect::EffectCallbackType, image::Format, rendering_server::ViewportMsaa, viewport::Msaa,
};
use godot::prelude::*;
use std::cell::RefCell;

#[derive(GodotClass)]
#[class(base=CompositorEffect, internal)]
pub struct Vorab {
    farbe: bool,
    bild: Option<Gd<Texture2Drd>>,
    neu: Option<Rid>,
    base: Base<CompositorEffect>,
}

#[godot_api]
impl ICompositorEffect for Vorab {
    fn init(base: Base<CompositorEffect>) -> Self {
        Self { farbe: false, bild: None, neu: None, base }
    }
    fn render_callback(&mut self, _wann: i32, was: Option<Gd<RenderData>>) {
        let Some(puffer) = was.and_then(|w| w.get_render_scene_buffers()).and_then(|p| p.try_cast::<RenderSceneBuffersRd>().ok()) else { return };
        if puffer.get_msaa_3d() == ViewportMsaa::DISABLED {
            return;
        }
        let fertig = if self.farbe { puffer.get_color_texture() } else { puffer.get_depth_texture() };
        if self.bild.as_ref().is_none_or(|b| b.get_texture_rd_rid() != fertig) {
            self.neu = Some(fertig);
        }
        // Only water asks for the picture. The end of the frame settles it again with the water in it.
        if self.farbe && WASSER.with_borrow(|w| w.iter().any(|w| Gd::<VisibleOnScreenNotifier3D>::try_from_instance_id(*w).is_ok_and(|w| w.is_inside_tree() && w.is_on_screen()))) {
            if let Some(mut chip) = RenderingServer::singleton().get_rendering_device() {
                chip.texture_resolve_multisample(puffer.get_color_texture_ex().msaa(true).done(), fertig);
            }
        }
    }
}

impl Vorab {
    /// Until there is something to hand on everything behind the water is dark and far away.
    fn zeigt(&self) {
        let name = if self.farbe { "vorabbild" } else { "vorabtiefe" };
        let bild = self.bild.as_ref().map(|b| b.to_variant()).unwrap_or_else(|| {
            let leer = Image::create_empty(4, 4, false, Format::RGBA8);
            leer.and_then(|b| ImageTexture::create_from_image(&b)).to_variant()
        });
        RenderingServer::singleton().global_shader_parameter_set(name, &bild);
    }
}

// Only the numbers: what is kept here outlives Godot.
thread_local!(static HAKEN: RefCell<Vec<InstanceId>> = const { RefCell::new(Vec::new()) });
thread_local!(static WASSER: RefCell<Vec<InstanceId>> = const { RefCell::new(Vec::new()) });

fn alle(mut f: impl FnMut(&mut Vorab)) {
    HAKEN.with_borrow(|h| h.iter().filter_map(|h| Gd::<Vorab>::try_from_instance_id(*h).ok()).for_each(|mut h| f(&mut h.bind_mut())));
}

/// Watches when this piece of water comes in sight. To be called with every new shape.
pub fn wasser(stueck: &mut Gd<MeshInstance3D>) {
    let da = (0..stueck.get_child_count()).find_map(|i| stueck.get_child(i)?.try_cast().ok());
    let mut n = da.unwrap_or_else(|| {
        let n = VisibleOnScreenNotifier3D::new_alloc();
        stueck.add_child(&n);
        WASSER.with_borrow_mut(|w| {
            w.retain(|w| w.lookup_validity());
            w.push(n.instance_id());
        });
        n
    });
    n.set_aabb(stueck.get_aabb());
}

/// Whether this very game draws on a thread of its own. Then Godot would call the hooks from there, where nothing of ours may be touched.
pub fn nebenher() -> bool {
    static WIE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *WIE.get_or_init(|| ProjectSettings::singleton().get_setting_with_override("rendering/driver/threads/thread_model").try_to::<i64>().is_ok_and(|w| w == 2))
}

pub fn haken() -> Array<Gd<CompositorEffect>> {
    if nebenher() {
        return Array::new();
    }
    let neu = [(false, EffectCallbackType::PRE_OPAQUE), (true, EffectCallbackType::PRE_TRANSPARENT)].map(|(farbe, wann)| {
        let mut v = Vorab::new_gd();
        v.set_effect_callback_type(wann);
        v.bind_mut().farbe = farbe;
        v.bind().zeigt();
        v
    });
    HAKEN.set(neu.iter().map(|v| v.instance_id()).collect());
    static EINMAL: std::sync::Once = std::sync::Once::new();
    EINMAL.call_once(|| {
        // In the middle of a frame a change would take the picture from those who are about to draw with it.
        RenderingServer::singleton().signals().frame_post_draw().connect(|| {
            alle(|v| {
                if let Some(neu) = v.neu.take() {
                    let mut bild = Texture2Drd::new_gd();
                    bild.set_texture_rd_rid(neu);
                    let alt = v.bild.replace(bild);
                    v.zeigt();
                    drop(alt);
                }
            })
        });
    });
    neu.into_iter().map(|v| v.upcast()).collect()
}

/// With another size or another smoothing the chip lays out new pictures and the old ones are gone. The next frame finds the new ones.
fn vergiss() {
    alle(|v| {
        let alt = v.bild.take();
        v.neu = None;
        v.zeigt();
        drop(alt);
    });
}

/// Smooths the edges. Without it the depth is still being written to while the water is drawn: then the shaders need Godot's copy,
/// with `kopie` they take it in any case.
pub fn glaette(fenster: &mut Gd<Viewport>, wie: Msaa, kopie: bool) {
    static EINMAL: std::sync::Once = std::sync::Once::new();
    EINMAL.call_once(|| {
        fenster.signals().size_changed().connect(vergiss);
    });
    if fenster.get_msaa_3d() != wie {
        vergiss();
        fenster.set_msaa_3d(wie);
    }
    // The shaders hold it, and are compiled anew when its text changes.
    let Some(mut teil) = ResourceLoader::singleton().load("res://natur/vorab.gdshaderinc").and_then(|r| r.try_cast::<ShaderInclude>().ok()) else { return };
    let alt = teil.get_code().to_string();
    let neu = alt.trim_start_matches("#define VORAB\n");
    let neu = if wie == Msaa::DISABLED || kopie || nebenher() { neu.to_string() } else { format!("#define VORAB\n{neu}") };
    if neu != alt {
        teil.set_code(&neu);
    }
}
