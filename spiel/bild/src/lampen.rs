//! Lamps and fires for our shaders: where each stands and which of them reach a cell of the valley, see luftlicht.gdshaderinc.
//! Godot asks at every point of the picture for lamps of every kind; ours look up one cell, and by day not even that.
use crate::merk::{Merk, Merken as _};
use godot::classes::{Image, ImageTexture, MeshInstance3D, OmniLight3D, RenderingServer, image, light_3d::Param};
use godot::prelude::*;
use landschaft::karte::Gegend;
use std::cell::RefCell;

/// As many as one point of the map can name.
const HOECHSTENS: usize = 255;
const ZELLE: f32 = 4.;
/// Each cell names its eight brightest, in two points.
const JE_ZELLE: usize = 8;
/// What Godot's own materials cover. Its lamps shine on nothing else.
const VON_GODOT: u32 = 1 << 17;

struct Lampe {
    licht: Gd<OmniLight3D>,
    /// A candle behind glass, and where it burns, seen from the light. A lantern on the way has no place: no moth finds it.
    kerze: bool,
    flamme: Option<Vector3>,
}
thread_local!(static ALLE: RefCell<Vec<Lampe>> = const { RefCell::new(Vec::new()) });
thread_local!(static HAENGT: Merk<Vec<Gd<MeshInstance3D>>> = const { Merk::neu(Vec::new()) });

/// Every lamp has to be named once.
pub fn melde(lampe: &mut Gd<OmniLight3D>) {
    lampe.set_cull_mask(VON_GODOT);
    ALLE.with_borrow_mut(|a| a.push(Lampe { licht: lampe.clone(), kerze: false, flamme: None }));
}
/// The lamp just named is a candle in a lantern: it trembles a little, and if it hangs still, moths come.
pub fn kerze(lampe: &Gd<OmniLight3D>, flamme: Option<Vector3>) {
    ALLE.with_borrow_mut(|a| {
        if let Some(l) = a.iter_mut().rev().find(|l| l.licht == *lampe) {
            (l.kerze, l.flamme) = (true, flamme);
        }
    });
}
/// Where lanterns burn, no further than that from the eye.
pub fn kerzen(auge: Vector3, weit: f32) -> Vec<Vector3> {
    ALLE.with_borrow(|a| {
        let da = a.iter().filter(|l| l.flamme.is_some() && l.licht.is_instance_valid() && l.licht.is_visible_in_tree() && l.licht.get_param(Param::ENERGY) > 0.5);
        da.filter_map(|l| Some(l.licht.get_global_transform() * l.flamme?)).filter(|p| p.distance_squared_to(auge) < weit * weit).collect()
    })
}
/// A lantern on a hook. It swings: with the wind, and in it to and fro.
pub fn haengt(knoten: &Gd<MeshInstance3D>) {
    HAENGT.with_borrow_mut(|h| h.push(knoten.clone()));
}
fn schaukelt([x, z]: [f32; 2], t: f32) -> Quaternion {
    let stark = x.hypot(z).min(3.);
    let achse = crate::formen::richtung(Vector3::new(z, 0., -x), Vector3::RIGHT);
    let weit = 0.012 * t.sin() + 0.055 * stark * (1. + 0.9 * t.sin() + 0.35 * (t * 0.31).sin());
    let quer = 0.02 * stark * (t * 0.83 + 1.).sin();
    Quaternion::from_axis_angle(achse, weit) * Quaternion::from_axis_angle(achse.cross(Vector3::UP), quer)
}
/// A number from 0 to 1 that belongs to a place.
pub fn los(x: f32, z: f32) -> f32 {
    (x * 0.731 + z * 1.413).rem_euclid(1.)
}
/// How bright a lantern is at this point of the evening: one after the other is lit, each in a few breaths, and in the
/// morning they go out the same way.
pub fn angezuendet(abend: f32, los: f32) -> f32 {
    ((abend - 0.8 * los) / 0.1).clamp(0., 1.)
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
    fn in_zelle(&self, g: Gegend, x: usize, z: usize) -> Option<f32> {
        let mitte = |k: usize, a: usize| (k as f32 + 0.5) * ZELLE + g.ecke[a];
        let (dx, dz) = ((self.ort.x - mitte(x, 0)).abs(), (self.ort.z - mitte(z, 1)).abs());
        let rand = (dx - ZELLE / 2.).max(0.).hypot((dz - ZELLE / 2.).max(0.));
        (rand < self.weit).then(|| (self.farbe.x + self.farbe.y + self.farbe.z) * (1. - rand / self.weit) / dx.hypot(dz).max(1.).powf(self.fall))
    }
}
/// The map: for each cell the numbers of its lamps from 1 on, the brightest first.
fn karte(g: Gegend, alle: &[Schein]) -> Vec<u8> {
    let zellen = g.n / ZELLE as usize;
    let mut faelle: Vec<(usize, f32, u8)> = vec![];
    for (nr, s) in alle.iter().enumerate() {
        let von_bis = |o: f32, a: usize| {
            let k = |x: f32| ((x - g.ecke[a]) / ZELLE).floor().clamp(0., zellen as f32 - 1.) as usize;
            k(o - s.weit)..=k(o + s.weit)
        };
        for z in von_bis(s.ort.z, 1) {
            for x in von_bis(s.ort.x, 0) {
                if let Some(hell) = s.in_zelle(g, x, z) {
                    faelle.push((z * zellen + x, hell, nr as u8 + 1));
                }
            }
        }
    }
    faelle.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)));
    let mut aus = vec![0; zellen * zellen * JE_ZELLE];
    for zelle in faelle.chunk_by(|a, b| a.0 == b.0) {
        zelle.iter().zip(&mut aus[zelle[0].0 * JE_ZELLE..][..JE_ZELLE]).for_each(|(f, a)| *a = f.2);
    }
    aus
}

pub struct Lampen {
    daten: Gd<ImageTexture>,
    karte: Gd<ImageTexture>,
    /// What lies on it. Most evenings it is the same picture after picture.
    gemalt: Vec<u8>,
    gegend: Gegend,
    brennt: bool,
    zeit: f32,
}
impl Lampen {
    pub fn neu(land: &regeln::Land) -> Self {
        let gegend = Gegend::von(land);
        let zellen = gegend.n / ZELLE as usize;
        let bild = |b: usize, h: usize, wie| ImageTexture::create_from_image(&Image::create_empty(b as i32, h as i32, false, wie).unwrap()).unwrap();
        let s =
            Self { daten: bild(2, HOECHSTENS + 1, image::Format::RGBAF), karte: bild(zellen * 2, zellen, image::Format::RGBA8), gemalt: vec![], gegend, brennt: false, zeit: 0. };
        let mut rs = RenderingServer::singleton();
        rs.global_shader_parameter_set("lampen", &s.daten.to_variant());
        rs.global_shader_parameter_set("lampenkarte", &s.karte.to_variant());
        rs.global_shader_parameter_set("lampenzahl", &0f32.to_variant());
        s
    }
    /// True if any shines.
    pub fn zeige(&mut self, auge: Vector3, wind: [f32; 2], dt: f32) {
        self.zeit = (self.zeit + dt) % 3600.;
        let zeit = self.zeit;
        HAENGT.with_borrow_mut(|h| {
            h.retain(|k| k.is_instance_valid());
            for k in h.iter_mut() {
                let Some(pfosten) = k.get_parent_node_3d().map(|p| p.get_global_transform()) else { continue };
                if pfosten.origin.distance_squared_to(auge) < 60. * 60. {
                    let b = Basis::from_quaternion(schaukelt(wind, zeit * 3.4 + 40. * los(pfosten.origin.x, pfosten.origin.z)));
                    let p = crate::formen::drehung(&pfosten.basis);
                    k.set_basis(p.transposed() * b * p);
                }
            }
        });
        let mut alle: Vec<(f32, Schein)> = ALLE.with_borrow_mut(|a| {
            a.retain(|l| l.licht.is_instance_valid());
            a.iter().filter_map(|l| schein(l, auge, zeit)).collect()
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
        let neu = karte(self.gegend, &alle);
        let zellen = self.gegend.n as i32 / ZELLE as i32;
        if neu != self.gemalt
            && let Some(b) = Image::create_from_data(zellen * 2, zellen, false, image::Format::RGBA8, &PackedByteArray::from(neu.as_slice()))
        {
            self.karte.update(&b);
            self.gemalt = neu;
        }
    }
}
/// How far from the eye it stands, and what it gives. Fades with the distance as Godot fades its own.
fn schein(lampe: &Lampe, auge: Vector3, zeit: f32) -> Option<(f32, Schein)> {
    let l = &lampe.licht;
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
    if lampe.kerze {
        // As the glass in glas.gdshader does.
        let t = zeit + 72. * los(ort.x, ort.z);
        kraft *= 1. + 0.05 * (t * 9.3).sin() + 0.04 * (t * 17.1).sin();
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
    fn eine_laterne_nach_der_anderen_geht_an() {
        let an = |abend: f32| (0..100).filter(|k| angezuendet(abend, *k as f32 / 100.) > 0.5).count();
        assert_eq!((an(0.), an(1.)), (0, 100));
        assert!((20..80).contains(&an(0.4)), "{}", an(0.4));
    }
    #[test]
    fn jede_zelle_kennt_ihre_hellsten_lampen() {
        let s = |x: f32, z: f32, hell: f32| Schein { ort: Vector3::new(x, 1., z), weit: 6., farbe: Vector3::ONE * hell, fall: 1. };
        let mut alle: Vec<Schein> = (0..9).map(|k| s(1., 1., 1. + k as f32)).collect();
        alle.push(s(-100., 50., 1.));
        const ZELLEN: usize = 64;
        let k = karte(Gegend::TAL, &alle);
        let zelle = |x: f32, z: f32| {
            let i = ((z / ZELLE).floor() as usize + 32) * ZELLEN + ((x / ZELLE).floor() + 32.) as usize;
            &k[i * JE_ZELLE..][..JE_ZELLE]
        };
        assert_eq!(zelle(1., 1.), [9, 8, 7, 6, 5, 4, 3, 2], "nine shine here, the weakest is left out");
        assert_eq!(zelle(30., 1.), [0; 8]);
        assert_eq!(&k[((12 + 32) * ZELLEN + 7) * JE_ZELLE..][..2], [10, 0]);
    }
}
