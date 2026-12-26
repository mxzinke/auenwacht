//! Hands the depth and the picture of everything solid to the shaders that look through something. Without this Godot
//! settles the smoothed edges a second time and copies both, for something that already exists.
use crate::fugen;
use godot::classes::{
    CompositorEffect, ICompositorEffect, Image, ImageTexture, MeshInstance3D, ProjectSettings, RenderData, RenderSceneBuffersRd, RenderingServer, ResourceLoader, ShaderInclude,
    Texture2Drd, Viewport, VisibleOnScreenNotifier3D,
    compositor_effect::EffectCallbackType,
    image::Format,
    rendering_device::{DataFormat, TextureSamples, TextureUsageBits},
    rendering_server::ViewportMsaa,
    viewport::Msaa,
};
use godot::prelude::*;
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// One picture that is handed on, by the name the shaders know it by.
struct Blatt {
    name: &'static str,
    bild: Option<Gd<Texture2Drd>>,
    neu: Option<Rid>,
}

#[derive(GodotClass)]
#[class(base=CompositorEffect, internal)]
pub struct Vorab {
    /// Only says how far the picture has come, while it is being measured.
    stufe: &'static str,
    farbe: bool,
    werk: Option<fugen::Werk>,
    blaetter: Vec<Blatt>,
    base: Base<CompositorEffect>,
}

#[godot_api]
impl ICompositorEffect for Vorab {
    fn init(base: Base<CompositorEffect>) -> Self {
        Self { stufe: "", farbe: false, werk: None, blaetter: vec![], base }
    }
    fn render_callback(&mut self, _wann: i32, was: Option<Gd<RenderData>>) {
        if !self.stufe.is_empty() {
            if let Some(mut chip) = RenderingServer::singleton().get_rendering_device() {
                chip.capture_timestamp(self.stufe);
            }
            return;
        }
        let Some(was) = was else { return };
        let Some(mut puffer) = was.get_render_scene_buffers().and_then(|p| p.try_cast::<RenderSceneBuffersRd>().ok()) else { return };
        if !self.farbe {
            schein(&mut puffer);
            fugen::rechne(&mut self.werk, &was, &mut puffer);
        } else if puffer.get_msaa_3d() == ViewportMsaa::DISABLED {
            return;
        }
        for b in &mut self.blaetter {
            let fertig = match b.name {
                BILD => puffer.get_color_texture(),
                TIEFE => puffer.get_texture(fugen::ORT, fugen::TIEFE),
                NORMALEN => puffer.get_texture(fugen::ORT, fugen::NORMALEN),
                _ => puffer.get_texture(fugen::ORT, fugen::SCHATTEN),
            };
            if b.bild.as_ref().is_none_or(|b| b.get_texture_rd_rid() != fertig) {
                b.neu = Some(fertig);
            }
        }
        // Only water asks for the picture. The end of the frame settles it again with the water in it.
        if self.farbe && NASS.load(Relaxed) {
            if let Some(mut chip) = RenderingServer::singleton().get_rendering_device() {
                chip.texture_resolve_multisample(puffer.get_color_texture_ex().msaa(true).done(), puffer.get_color_texture());
            }
        }
    }
}

/// Lays out the pictures for the bloom before Godot does, the first one a step smaller. Godot starts with half the picture although
/// nothing of that step is ever shown, and that alone is two thirds of the whole bloom. The strengths in licht.rs are moved by one.
fn schein(puffer: &mut Gd<RenderSceneBuffersRd>) {
    let (ort, gross) = ("render_buffers", puffer.get_internal_size());
    if GROSS.load(Relaxed) || puffer.has_texture(ort, "blur_0") || gross.x.min(gross.y) < 64 {
        return;
    }
    let stufen = (gross.x.max(gross.y) as u32).ilog2() + 1;
    let wozu = TextureUsageBits::SAMPLING_BIT | TextureUsageBits::STORAGE_BIT | TextureUsageBits::CAN_COPY_TO_BIT;
    for (name, durch) in [("blur_0", 0), ("blur_1", 2)] {
        puffer.create_texture(ort, name, DataFormat::R16G16B16A16_SFLOAT, wozu.ord() as u32, TextureSamples::SAMPLES_1, gross / (1 << durch), 1, stufen - durch, true, false);
    }
}

// Only to compare: the bloom as Godot lays it out.
pub(crate) static GROSS: AtomicBool = AtomicBool::new(false);

/// The steps of a picture in their order, each named by what has just been done when it is reached.
pub const STUFEN: [&str; 5] = ["Schatten und Tiefe", "Kontaktschatten und Festes", "Himmel", "Auflösen", "Laub, Wasser und Kanten"];

/// Lets the chip note the time after each step. That alone costs a little.
pub fn stoppe(an: bool) {
    alle(|v| {
        if !v.stufe.is_empty() {
            v.base_mut().set_enabled(an);
        }
    });
}

const TIEFE: &str = "vorabtiefe";
const NORMALEN: &str = "vorabnormalen";
const BILD: &str = "vorabbild";
const SCHATTEN: &str = "vorabschatten";

impl Vorab {
    /// Until there is something to hand on everything behind the water is dark and far away.
    fn zeigt(&self) {
        for b in &self.blaetter {
            let bild = b.bild.as_ref().map(|b| b.to_variant()).unwrap_or_else(|| {
                let mut leer = Image::create_empty(4, 4, false, Format::RGBA8);
                if b.name == SCHATTEN {
                    leer.iter_mut().for_each(|l| l.fill(Color::WHITE));
                }
                leer.and_then(|b| ImageTexture::create_from_image(&b)).to_variant()
            });
            RenderingServer::singleton().global_shader_parameter_set(b.name, &bild);
        }
    }
}

// Only the numbers: what is kept here outlives Godot.
thread_local!(static HAKEN: RefCell<Vec<InstanceId>> = const { RefCell::new(Vec::new()) });
thread_local!(static WASSER: RefCell<Vec<InstanceId>> = const { RefCell::new(Vec::new()) });
/// Whether any water is in sight. The hooks may run on another thread than the valley, and must not ask it anything.
static NASS: AtomicBool = AtomicBool::new(true);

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

/// Whether this very game draws on a thread of its own. Then Godot calls the hooks from there: they touch nothing but the chip and what is made for it.
pub fn nebenher() -> bool {
    static WIE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *WIE.get_or_init(|| ProjectSettings::singleton().get_setting_with_override("rendering/driver/threads/thread_model").try_to::<i64>().is_ok_and(|w| w == 2))
}

pub fn haken() -> Array<Gd<CompositorEffect>> {
    use EffectCallbackType as W;
    let uhr = [W::PRE_OPAQUE, W::POST_OPAQUE, W::POST_SKY, W::PRE_TRANSPARENT, W::POST_TRANSPARENT].into_iter().zip(STUFEN).map(|(w, s)| (&[][..], w, s));
    let neu: Vec<_> = uhr
        .chain([(&[TIEFE, NORMALEN, SCHATTEN][..], W::PRE_OPAQUE, ""), (&[BILD], W::PRE_TRANSPARENT, "")])
        .map(|(namen, wann, stufe)| {
            let mut v = Vorab::new_gd();
            v.set_effect_callback_type(wann);
            v.set_enabled(stufe.is_empty());
            let mut h = v.bind_mut();
            (h.farbe, h.stufe) = (namen == [BILD], stufe);
            h.blaetter = namen.iter().map(|&name| Blatt { name, bild: None, neu: None }).collect();
            h.zeigt();
            drop(h);
            v
        })
        .collect();
    HAKEN.set(neu.iter().map(|v| v.instance_id()).collect());
    static EINMAL: std::sync::Once = std::sync::Once::new();
    EINMAL.call_once(|| {
        RenderingServer::singleton().signals().frame_pre_draw().connect(|| {
            let da = |w: &InstanceId| Gd::<VisibleOnScreenNotifier3D>::try_from_instance_id(*w).is_ok_and(|w| w.is_inside_tree() && w.is_on_screen());
            NASS.store(WASSER.with_borrow(|w| w.iter().any(da)), Relaxed);
        });
        // In the middle of a frame a change would take the picture from those who are about to draw with it.
        RenderingServer::singleton().signals().frame_post_draw().connect(|| {
            alle(|v| {
                let neu = v.blaetter.iter_mut().filter_map(|b| {
                    let neu = b.neu.take()?;
                    let mut bild = Texture2Drd::new_gd();
                    bild.set_texture_rd_rid(neu);
                    Some(b.bild.replace(bild))
                });
                let alt: Vec<_> = neu.collect();
                if !alt.is_empty() {
                    v.zeigt();
                }
            })
        });
    });
    neu.into_iter().map(|v| v.upcast()).collect()
}

/// With another size or another smoothing the chip lays out new pictures and the old ones are gone. The next frame finds the new ones.
fn vergiss() {
    alle(|v| {
        let alt: Vec<_> = v.blaetter.iter_mut().map(|b| (b.neu.take(), b.bild.take())).collect();
        v.zeigt();
        drop(alt);
    });
}

/// Smooths the edges. With `kopie` the shaders look at the depth and the picture the way Godot hands them out.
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
    // Godot's own depth and picture only to compare. An unsmoothed picture is still being painted on.
    let kopf = match (kopie, wie == Msaa::DISABLED) {
        (true, _) => "",
        (_, true) => "#define VORAB\n",
        _ => "#define VORAB\n#define VORABBILD\n",
    };
    let neu = format!("{kopf}{}", alt.trim_start_matches("#define VORAB\n").trim_start_matches("#define VORABBILD\n"));
    if neu != alt {
        teil.set_code(&neu);
    }
}
