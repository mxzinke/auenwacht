//! Hands the depth and the picture of everything solid to the shaders that look through something. Without this Godot
//! settles the smoothed edges a second time and copies both, for something that already exists.
use crate::{fugen, netz::Netz};
use godot::classes::{
    CompositorEffect, ICompositorEffect, Image, ImageTexture, MeshInstance3D, ProjectSettings, RenderData, RenderSceneBuffersRd, RenderingServer, ResourceLoader, ShaderInclude,
    Texture2Drd, Viewport,
    compositor_effect::EffectCallbackType,
    image::Format,
    rendering_device::Features,
    rendering_device::{DataFormat, TextureSamples, TextureUsageBits},
    rendering_server::ViewportMsaa,
    viewport::{Msaa, Scaling3DMode},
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
    /// Stands between everything solid and the water, and only while water is in sight.
    wasser: bool,
    werk: Option<fugen::Werk>,
    blaetter: Vec<Blatt>,
    base: Base<CompositorEffect>,
}

#[godot_api]
impl ICompositorEffect for Vorab {
    fn init(base: Base<CompositorEffect>) -> Self {
        Self { stufe: "", wasser: false, werk: None, blaetter: vec![], base }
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
        let glatt = puffer.get_msaa_3d() != ViewportMsaa::DISABLED;
        if self.wasser {
            // Only water asks for the picture. The end of the frame settles it again with the water in it. Our own Godot has done it already.
            if glatt
                && !eigenes()
                && let Some(mut chip) = RenderingServer::singleton().get_rendering_device()
            {
                chip.texture_resolve_multisample(puffer.get_color_texture_ex().msaa(true).done(), puffer.get_color_texture());
            }
            return;
        }
        schein(&mut puffer);
        fugen::rechne(&mut self.werk, &was, &mut puffer);
        for b in &mut self.blaetter {
            let fertig = match b.name {
                BILD if !glatt => continue,
                BILD => festes(&mut puffer),
                TIEFE => puffer.get_texture(fugen::ORT, fugen::TIEFE),
                NORMALEN => puffer.get_texture(fugen::ORT, fugen::NORMALEN),
                KANTEN => puffer.get_texture(fugen::ORT, fugen::KANTEN),
                _ => puffer.get_texture(fugen::ORT, fugen::SCHATTEN),
            };
            if b.bild.as_ref().is_none_or(|b| b.get_texture_rd_rid() != fertig) {
                b.neu = Some(fertig);
            }
        }
    }
}

/// Where the picture of everything solid lies when the water is drawn. Our own Godot settles the edges right where the last pass ends,
/// so the finished picture is being painted on by then, and what is solid needs a place of its own.
fn festes(puffer: &mut Gd<RenderSceneBuffersRd>) -> Rid {
    let bild = puffer.get_color_texture();
    let Some(mut chip) = RenderingServer::singleton().get_rendering_device().filter(|_| eigenes()) else { return bild };
    let (ort, name) = ("render_buffers", "color_opaque");
    if puffer.has_texture(ort, name) {
        return puffer.get_texture(ort, name);
    }
    let Some(art) = chip.texture_get_format(bild).map(|f| f.get_format()) else { return bild };
    let wozu = TextureUsageBits::SAMPLING_BIT | TextureUsageBits::COLOR_ATTACHMENT_BIT | TextureUsageBits::CAN_COPY_TO_BIT;
    let gross = puffer.get_internal_size();
    puffer.create_texture(ort, name, art, wozu.ord() as u32, TextureSamples::SAMPLES_1, gross, 1, 1, true, false)
}

const AUFLOESEN: &str = "rendering/anti_aliasing/quality/msaa_3d_resolve_in_pass";
const VEREINT: &str = "rendering/renderer/merge_transparent_pass";
/// Whether this Godot carries the change from spiel/eigenes-godot: it settles the edges at the end of a pass, and draws everything in one
/// pass as long as no hook stands in between.
pub fn eigenes() -> bool {
    static DA: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *DA.get_or_init(|| ProjectSettings::singleton().has_setting(VEREINT))
}
/// Only to compare: takes either half of that change away.
pub fn durchgaenge(aufloesen: bool, vereint: bool) {
    if eigenes() {
        let mut p = ProjectSettings::singleton();
        p.set_setting(AUFLOESEN, &aufloesen.to_variant());
        p.set_setting(VEREINT, &vereint.to_variant());
    }
}
/// Whether water is in sight, and how many boxes there are to look for.
pub fn nass() -> (bool, usize) {
    (im_blick(), WASSER.with_borrow(|w| w.iter().map(|w| w.1.len()).sum()))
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
const KANTEN: &str = "vorabkanten";

impl Vorab {
    /// Until there is something to hand on everything behind the water is dark and far away.
    fn zeigt(&self) {
        for b in &self.blaetter {
            let bild = b.bild.as_ref().map(|b| b.to_variant()).unwrap_or_else(|| {
                let mut leer = Image::create_empty(4, 4, false, Format::RGBA8);
                let nichts = match b.name {
                    SCHATTEN => Color::WHITE,
                    KANTEN => Color::from_rgb(0.5, 0., 0.),
                    _ => Color::TRANSPARENT_BLACK,
                };
                leer.iter_mut().for_each(|l| l.fill(nichts));
                leer.and_then(|b| ImageTexture::create_from_image(&b)).to_variant()
            });
            RenderingServer::singleton().global_shader_parameter_set(b.name, &bild);
        }
    }
}

// Only the numbers: what is kept here outlives Godot.
thread_local!(static HAKEN: RefCell<Vec<InstanceId>> = const { RefCell::new(Vec::new()) });
// Every piece of water with the boxes it fills.
thread_local!(static WASSER: RefCell<Vec<(InstanceId, Vec<Aabb>)>> = const { RefCell::new(Vec::new()) });
/// Whether any water is in sight.
static NASS: AtomicBool = AtomicBool::new(true);

fn alle(mut f: impl FnMut(&mut Vorab)) {
    HAKEN.with_borrow(|h| h.iter().filter_map(|h| Gd::<Vorab>::try_from_instance_id(*h).ok()).for_each(|mut h| f(&mut h.bind_mut())));
}

/// Watches when this piece of water comes in sight. It winds through a box far bigger than itself, so it is told where in there it is.
pub fn wasser(stueck: &Gd<MeshInstance3D>, form: &Netz) {
    WASSER.with_borrow_mut(|w| {
        w.retain(|w| w.0.lookup_validity() && w.0 != stueck.instance_id());
        w.push((stueck.instance_id(), form.kaesten(4.)));
    });
}
/// Whether the camera has any of it in front of it, in this very picture: Godot's own watcher only knows about the one before.
fn im_blick() -> bool {
    WASSER.with_borrow(|alle| {
        let mut da = alle.iter().filter_map(|(w, k)| Some((Gd::<MeshInstance3D>::try_from_instance_id(*w).ok().filter(|w| w.is_visible_in_tree())?, k))).peekable();
        let Some(kamera) = da.peek().and_then(|w| w.0.get_viewport()).and_then(|v| v.get_camera_3d()) else { return false };
        let (rand, sieht) = (kamera.get_frustum().iter_shared().collect::<Vec<_>>(), kamera.get_cull_mask());
        da.filter(|(w, _)| w.get_layer_mask() & sieht != 0).any(|(w, kaesten)| {
            let wo = w.get_global_transform();
            // A little more than it is, so that Godot never draws what is not awaited here.
            let da = |k: Aabb| {
                let ecken = (wo * k).grow(0.5).corners();
                rand.iter().all(|r| ecken.iter().any(|e| !r.is_point_over(*e)))
            };
            // First all of it at once: in a wide land most of the water is far away.
            kaesten.iter().copied().reduce(Aabb::merge).is_some_and(da) && kaesten.iter().any(|k| da(*k))
        })
    })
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
        .chain([(&[TIEFE, NORMALEN, SCHATTEN, KANTEN, BILD][..], W::PRE_OPAQUE, ""), (&[], W::PRE_TRANSPARENT, "")])
        .map(|(namen, wann, stufe)| {
            let mut v = Vorab::new_gd();
            v.set_effect_callback_type(wann);
            v.set_enabled(stufe.is_empty());
            let mut h = v.bind_mut();
            (h.wasser, h.stufe) = (stufe.is_empty() && namen.is_empty(), stufe);
            h.blaetter = namen.iter().map(|&name| Blatt { name, bild: None, neu: None }).collect();
            h.zeigt();
            drop(h);
            v
        })
        .collect();
    HAKEN.set(neu.iter().map(|v| v.instance_id()).collect());
    NASS.store(true, Relaxed);
    static EINMAL: std::sync::Once = std::sync::Once::new();
    EINMAL.call_once(|| {
        RenderingServer::singleton().signals().frame_pre_draw().connect(|| {
            let nass = im_blick();
            if NASS.swap(nass, Relaxed) != nass {
                alle(|v| {
                    if v.wasser {
                        v.base_mut().set_enabled(nass);
                    }
                });
            }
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

/// How much of the width and the height is painted while the chip puts the picture together from several.
pub const TEIL: f32 = 0.67;
/// Whether the chip can put a picture together from several, each painted smaller and a little beside the last one. Only a Mac has that built in.
/// With ZEITLICH set the way that every chip knows takes its place, to look at it here.
pub fn zeitlich_moeglich() -> bool {
    static DA: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *DA.get_or_init(|| metallisch() || godot::classes::Os::singleton().has_environment("ZEITLICH"))
}
fn metallisch() -> bool {
    RenderingServer::singleton().get_rendering_device().is_some_and(|c| c.has_feature(Features::METALFX_TEMPORAL))
}
/// Paints two thirds and lets the chip make the full size out of it, or paints every point. That smooths the edges as well, so `glaette` has nothing to do then.
pub fn zeitlich(fenster: &mut Gd<Viewport>, an: bool) {
    let (wie, teil) = match an {
        false => (Scaling3DMode::BILINEAR, 1.),
        true if metallisch() => (Scaling3DMode::METALFX_TEMPORAL, TEIL),
        true => (Scaling3DMode::FSR2, TEIL),
    };
    if fenster.get_scaling_3d_mode() != wie {
        vergiss();
        fenster.set_scaling_3d_mode(wie);
        fenster.set_scaling_3d_scale(teil);
        fenster.set_texture_mipmap_bias(0.);
    }
}

/// Whether the chip can enlarge a single picture well by itself. Only a Mac has that built in.
pub fn raeumlich_moeglich() -> bool {
    static DA: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *DA.get_or_init(|| RenderingServer::singleton().get_rendering_device().is_some_and(|c| c.has_feature(Features::METALFX_SPATIAL)))
}
/// Paints `teil` of the size and enlarges each picture on its own, without a look at the last one: rain and snow stay whole.
/// Godot sharpens the textures for a smaller picture. That is meant for several laid over each other, here it is taken back.
pub fn raeumlich(fenster: &mut Gd<Viewport>, teil: f32) {
    let wie = if raeumlich_moeglich() { Scaling3DMode::METALFX_SPATIAL } else { Scaling3DMode::FSR };
    if fenster.get_scaling_3d_mode() != wie || fenster.get_scaling_3d_scale() != teil {
        vergiss();
        fenster.set_scaling_3d_mode(wie);
        fenster.set_scaling_3d_scale(teil);
        fenster.set_texture_mipmap_bias(-teil.log2());
    }
}

/// Whether the chip can work out a picture between two painted ones. That takes our own Godot, and a Mac with macOS 26.
/// With GODOT_FRAME_INTERPOLATION_PROBE set to "warp" every chip can, badly, to try out everything around it.
pub fn zwischenbilder_moeglich() -> bool {
    static DA: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *DA.get_or_init(|| {
        let mut r = RenderingServer::singleton();
        r.has_method("is_frame_interpolation_supported") && r.call("is_frame_interpolation_supported", &[]).try_to().unwrap_or(false)
    })
}
/// Every other picture is worked out by the chip. The game runs at half the pace then, the sheets and the mouse at the full one.
pub fn zwischenbilder(fenster: &Gd<Viewport>, an: bool) {
    if zwischenbilder_moeglich() {
        RenderingServer::singleton().call("viewport_set_frame_interpolation", vslice![fenster.get_viewport_rid(), an]);
    }
}
/// The next picture shows another place. Nothing lies between it and the last one.
pub fn schnitt(fenster: &Gd<Viewport>) {
    if zwischenbilder_moeglich() {
        RenderingServer::singleton().call("viewport_reset_frame_interpolation", vslice![fenster.get_viewport_rid()]);
    }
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
