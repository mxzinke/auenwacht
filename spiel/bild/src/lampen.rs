//! Lamps and fires for our shaders: where each stands and which of them reach a cell of the valley, see luftlicht.gdshaderinc.
//! Godot asks at every point of the picture for lamps of every kind; ours look up one cell, and by day not even that.
use godot::classes::{Image, ImageTexture, MeshInstance3D, OmniLight3D, RenderingServer, image, light_3d::Param};
use godot::prelude::*;
use std::cell::RefCell;

/// As many as one point of the map can name.
const HOECHSTENS: usize = 255;
const ZELLEN: usize = 64;
const ZELLE: f32 = 4.;
/// Each cell names its eight brightest, in two points.
const JE_ZELLE: usize = 8;
/// What Godot's own materials cover. Its lamps shine on nothing else.
const VON_GODOT: u32 = 1 << 17;

thread_local!(static ALLE: RefCell<Vec<Gd<OmniLight3D>>> = const { RefCell::new(Vec::new()) });

/// Every lamp has to be named once.
pub fn melde(lampe: &mut Gd<OmniLight3D>) {
    lampe.set_cull_mask(VON_GODOT);
    ALLE.with_borrow_mut(|a| a.push(lampe.clone()));
}
/// Something in one of Godot's own materials that stands in lamplight.
pub fn bescheint(teil: &mut Gd<MeshInstance3D>) {
    teil.set_layer_mask(1 | VON_GODOT);
}

struct Schein {
    ort: Vector3,
    weit: f32,
    farbe: Vector3,
    fall: f32,
}
impl Schein {
    /// How bright it is in the middle of a cell. None: it does not get there.
    fn in_zelle(&self, x: usize, z: usize) -> Option<f32> {
        let mitte = |k: usize| (k as f32 + 0.5 - ZELLEN as f32 / 2.) * ZELLE;
        let (dx, dz) = ((self.ort.x - mitte(x)).abs(), (self.ort.z - mitte(z)).abs());
        let rand = (dx - ZELLE / 2.).max(0.).hypot((dz - ZELLE / 2.).max(0.));
        (rand < self.weit).then(|| (self.farbe.x + self.farbe.y + self.farbe.z) * (1. - rand / self.weit) / dx.hypot(dz).max(1.).powf(self.fall))
    }
}
/// The map: for each cell the numbers of its lamps from 1 on, the brightest first.
fn karte(alle: &[Schein]) -> Vec<u8> {
    let mut zellen: Vec<Vec<(f32, u8)>> = vec![vec![]; ZELLEN * ZELLEN];
    for (nr, s) in alle.iter().enumerate() {
        let von_bis = |o: f32| {
            let k = |x: f32| ((x / ZELLE).floor() + ZELLEN as f32 / 2.).clamp(0., ZELLEN as f32 - 1.) as usize;
            k(o - s.weit)..=k(o + s.weit)
        };
        for z in von_bis(s.ort.z) {
            for x in von_bis(s.ort.x) {
                if let Some(hell) = s.in_zelle(x, z) {
                    zellen[z * ZELLEN + x].push((hell, nr as u8 + 1));
                }
            }
        }
    }
    let mut aus = vec![0; ZELLEN * ZELLEN * JE_ZELLE];
    for (z, aus) in zellen.iter_mut().zip(aus.chunks_exact_mut(JE_ZELLE)) {
        z.sort_by(|a, b| b.0.total_cmp(&a.0));
        z.iter().zip(aus).for_each(|((_, nr), a)| *a = *nr);
    }
    aus
}

pub struct Lampen {
    daten: Gd<ImageTexture>,
    karte: Gd<ImageTexture>,
    brennt: bool,
}
impl Lampen {
    pub fn neu() -> Self {
        let bild = |b: usize, h: usize, wie| ImageTexture::create_from_image(&Image::create_empty(b as i32, h as i32, false, wie).unwrap()).unwrap();
        let s = Self { daten: bild(2, HOECHSTENS + 1, image::Format::RGBAF), karte: bild(ZELLEN * 2, ZELLEN, image::Format::RGBA8), brennt: false };
        let mut rs = RenderingServer::singleton();
        rs.global_shader_parameter_set("lampen", &s.daten.to_variant());
        rs.global_shader_parameter_set("lampenkarte", &s.karte.to_variant());
        rs.global_shader_parameter_set("lampenzahl", &0f32.to_variant());
        s
    }
    /// True if any shines.
    pub fn zeige(&mut self, auge: Vector3) {
        let mut alle: Vec<(f32, Schein)> = ALLE.with_borrow_mut(|a| {
            a.retain(|l| l.is_instance_valid());
            a.iter().filter_map(|l| schein(l, auge)).collect()
        });
        if alle.is_empty() && !self.brennt {
            return;
        }
        self.brennt = !alle.is_empty();
        RenderingServer::singleton().global_shader_parameter_set("lampenzahl", &(alle.len() as f32).to_variant());
        if !self.brennt {
            return;
        }
        alle.sort_by(|a, b| a.0.total_cmp(&b.0));
        let alle: Vec<Schein> = alle.into_iter().take(HOECHSTENS).map(|a| a.1).collect();
        let mut zahlen = vec![0f32; (HOECHSTENS + 1) * 8];
        for (s, z) in alle.iter().zip(zahlen[8..].chunks_exact_mut(8)) {
            z.copy_from_slice(&[s.ort.x, s.ort.y, s.ort.z, 1. / s.weit, s.farbe.x, s.farbe.y, s.farbe.z, s.fall]);
        }
        let bytes: PackedByteArray = zahlen.iter().flat_map(|z| z.to_le_bytes()).collect();
        if let Some(b) = Image::create_from_data(2, HOECHSTENS as i32 + 1, false, image::Format::RGBAF, &bytes) {
            self.daten.update(&b);
        }
        if let Some(b) = Image::create_from_data(ZELLEN as i32 * 2, ZELLEN as i32, false, image::Format::RGBA8, &PackedByteArray::from(karte(&alle))) {
            self.karte.update(&b);
        }
    }
}
/// How far from the eye it stands, and what it gives. Fades with the distance as Godot fades its own.
fn schein(l: &Gd<OmniLight3D>, auge: Vector3) -> Option<(f32, Schein)> {
    if !l.is_visible_in_tree() {
        return None;
    }
    let ort = l.get_global_position();
    let fern = ort.distance_to(auge);
    let mut kraft = l.get_param(Param::ENERGY);
    if l.is_distance_fade_enabled() {
        let t = ((fern - l.get_distance_fade_begin()) / l.get_distance_fade_length()).clamp(0., 1.);
        kraft *= 1. - t * t * (3. - 2. * t);
    }
    let weit = l.get_param(Param::RANGE);
    if kraft < 0.003 || weit < 0.01 {
        return None;
    }
    let f = l.get_color().srgb_to_linear();
    Some((fern, Schein { ort, weit, farbe: Vector3::new(f.r, f.g, f.b) * kraft, fall: l.get_param(Param::ATTENUATION) }))
}

#[cfg(test)]
mod proben {
    use super::*;
    #[test]
    fn jede_zelle_kennt_ihre_hellsten_lampen() {
        let s = |x: f32, z: f32, hell: f32| Schein { ort: Vector3::new(x, 1., z), weit: 6., farbe: Vector3::ONE * hell, fall: 1. };
        let mut alle: Vec<Schein> = (0..9).map(|k| s(1., 1., 1. + k as f32)).collect();
        alle.push(s(-100., 50., 1.));
        let k = karte(&alle);
        let zelle = |x: f32, z: f32| {
            let i = ((z / ZELLE).floor() as usize + 32) * ZELLEN + ((x / ZELLE).floor() + 32.) as usize;
            &k[i * JE_ZELLE..][..JE_ZELLE]
        };
        assert_eq!(zelle(1., 1.), [9, 8, 7, 6, 5, 4, 3, 2], "nine shine here, the weakest is left out");
        assert_eq!(zelle(30., 1.), [0; 8]);
        assert_eq!(&k[((12 + 32) * ZELLEN + 7) * JE_ZELLE..][..2], [10, 0]);
    }
}
