//! Vines on their terraces: leaves, grapes and rods by the season, cut in March and picked stock by stock in October. The old wood, the
//! stakes and the walls belong to the building (zimmerei::wein). Built like the hops beside it, with a sheet of its own.
use crate::{
    beet::{Pflanze, Sorte, rankenstoff},
    boden::Boden,
    hopfen::{fuelle, karte_von, mal, rund, versteckt},
    korn::naeher,
};
use godot::{
    classes::{ArrayMesh, MultiMesh, MultiMeshInstance3D, Texture2D, geometry_instance_3d::ShadowCastingSetting as Wurf, multi_mesh::TransformFormat},
    prelude::*,
};
use regeln::{Bau, Land, Welt, Zufall, wein::LESE};
use std::{f32::consts::TAU, ops::Range};

const NAH: f32 = 46.;
const FERN: f32 = 420.;
const WURF: f32 = 140.;
const LAUB: usize = 0;
const TRAUBE: usize = 1;
const SPITZEN: usize = 2;
const RUTEN: usize = 3;
const ZAPFEN: usize = 4;
const SCHNITT: usize = 5;
const KRAUT: usize = 6;
const FALL: usize = 7;
/// What still shows beyond `NAH`. Every place there draws one of each, so weeds and cuttings stay out.
const WEITHIN: Range<usize> = LAUB..RUTEN + 1;
const NIE: [f32; 4] = [50., 51., 52., 53.];
/// Wood: the wind leaves it alone, and snow hardly stays on it.
const HOLZ: [f32; 4] = [-1., -0.9, 40., 41.];
/// Sixteenths of the year from March on, see `Sorte::zeiten`. In October the leaves turn, some yellow, some red, before all go brown.
const SORTEN: [Sorte; 8] = [
    Sorte { form: laub, zeiten: [[1.9, 4.4, 10.5, 11.5], NIE, [8.9, 9.7, 10.7, 11.4], [9.0, 9.9, 10.6, 11.3]] },
    // Green berries in August, blue ones from the middle of September.
    Sorte { form: traube, zeiten: [NIE, [6.1, 7.0, 8.2, 8.9], [8.1, 8.9, 11.0, 11.4], NIE] },
    Sorte { form: spitzen, zeiten: [NIE, [1.0, 1.7, 2.6, 3.6], NIE, NIE] },
    Sorte { form: ruten, zeiten: [NIE, HOLZ, NIE, NIE] },
    Sorte { form: zapfen, zeiten: [NIE, HOLZ, NIE, NIE] },
    Sorte { form: schnittholz, zeiten: [NIE, HOLZ, NIE, NIE] },
    Sorte { form: kraut, zeiten: [[0.4, 2.4, 10.4, 12.4], NIE, NIE, NIE] },
    Sorte { form: gefallen, zeiten: [NIE, [9.7, 11.0, 11.9, 12.8], NIE, NIE] },
];
const GRUEN: [f32; 3] = [0.100, 0.162, 0.036];
const GELB: [f32; 3] = [0.52, 0.325, 0.045];
const ROT: [f32; 3] = [0.40, 0.075, 0.030];
/// Over field 7, which has its own colours.
const GOLD: [f32; 3] = [0.240, 0.198, 0.064];
const KUPFER: [f32; 3] = [0.205, 0.066, 0.036];
const UNREIF: [f32; 3] = [0.20, 0.29, 0.085];
const BLAU: [f32; 3] = [0.090, 0.058, 0.142];
/// The fields of wein.png, see hopfen.rs.
const BILD: [[f32; 4]; 8] = [
    [-0.44, -0.46, 0.44, 0.45],
    [-0.43, -0.40, 0.475, 0.48],
    [-0.41, -0.45, 0.42, 0.44],
    [-0.43, -0.25, 0.40, 0.47],
    [-0.24, -0.50, 0.21, 0.30],
    [-0.50, -0.50, 0.50, 0.10],
    [-0.50, -0.50, 0.45, -0.20],
    [-0.47, -0.42, 0.42, 0.48],
];
fn karte(p: &mut Pflanze, teil: usize, feld: usize, m: Vector3, normal: Vector3, gross: f32, ton: [f32; 3]) {
    karte_von(p, &BILD, teil, feld, m, normal, gross, ton);
}

/// A bush round its stake, broader along the row than across it, open below where the old wood shows. Dark within.
fn laub(p: &mut Pflanze, nah: bool) {
    let y = Vector3::UP;
    if nah {
        for i in 0..4 {
            karte(p, LAUB, i % 2, y * (0.72 + 0.22 * i as f32) + rund(i as f32 * 2.4) * 0.05, y, 0.58, mal(GRUEN, 0.72));
        }
    }
    let n = if nah { 27 } else { 8 };
    for i in 0..n {
        let t = (i as f32 + p.z.zwischen(0.2, 0.8)) / n as f32;
        let d = rund(i as f32 * 2.4);
        // Broadest a little over the middle.
        let weit = 0.17 + 0.24 * (t * 2.6 + 0.35).sin().max(0.);
        let m = y * (0.58 + 0.96 * t) + d * Vector3::new(1.22, 1., 0.80) * weit * p.z.zwischen(0.75, 1.2) * if nah { 1. } else { 0.75 };
        let gross = if nah { p.z.zwischen(0.44, 0.60) } else { 0.80 };
        let hell = p.z.zwischen(0.90, 1.14) * (0.90 + 0.24 * t);
        karte(p, 0, i % 2, m, y * 1.1 + d, gross, mal(GRUEN, hell));
        // In October each bush has bright leaves over the withering ones. Their colours are in the picture, here only gold or copper.
        if i % 3 > 0 {
            let (teil, c) = if i % 4 == 1 { (3, KUPFER) } else { (2, GOLD) };
            let hell = p.z.zwischen(0.8, 1.2);
            karte(p, teil, 7, m + d * 0.05, y * 1.1 + d, gross * 0.96, mal(c, hell));
        }
    }
    for i in 0..if nah { 10 } else { 2 } {
        let d = rund(i as f32 * 2.4 + 0.9);
        let (gross, hell) = (p.z.zwischen(0.50, 0.72), p.z.zwischen(1., 1.35));
        let hoch = p.z.zwischen(1.05, 1.5);
        karte(p, 0, 2, y * hoch + d * Vector3::new(0.42, 0., 0.32), y * 0.3 + d, gross, mal(GRUEN, hell));
    }
}
/// The bunches hang under the leaves, most of them towards the valley. Its instance has z down the slope.
fn traube(p: &mut Pflanze, nah: bool) {
    let n = if nah { 13 } else { 5 };
    for i in 0..n {
        let hinten = i % 4 == 3;
        let x = ((i as f32 * 0.618).fract() - 0.5) * 0.80;
        let tief = p.z.zwischen(0.24, 0.34) * (1. - 0.5 * (x * 1.6).powi(2));
        let m = Vector3::new(x, 0.72 + 0.46 * (i as f32 * 0.38).fract(), if hinten { -tief } else { tief });
        let (gross, hell) = (p.z.zwischen(0.40, 0.54) * if nah { 1. } else { 1.2 }, p.z.zwischen(0.8, 1.25));
        let normal = Vector3::UP * 0.5 + Vector3::new(x, 0., m.z * 2.);
        karte(p, 1, 3, m, normal, gross, mal(UNREIF, hell));
        // Some redder than the rest.
        let c = if i % 3 == 0 { [BLAU[0] * 1.6, BLAU[1], BLAU[2] * 0.85] } else { BLAU };
        karte(p, 2, 3, m, normal, gross * 1.06, mal(c, hell));
    }
}
fn spitzen(p: &mut Pflanze, nah: bool) {
    for i in 0..if nah { 5 } else { 2 } {
        let x = (i as f32 - 2.) * 0.12;
        let gross = p.z.zwischen(0.24, 0.40);
        karte(p, 1, 4, Vector3::new(x, 0.68 + 0.04 * (i % 2) as f32, 0.03), Vector3::UP, gross, [0.170, 0.215, 0.062]);
    }
}
/// Last year's rods from the head of the vine: up, and over where nobody tied them.
fn ruten(p: &mut Pflanze, nah: bool) {
    for i in 0..if nah { 9 } else { 3 } {
        let d = rund(i as f32 * 2.4 + 0.4) * Vector3::new(1.3, 1., 0.8);
        let a = Vector3::new(d.x * 0.10, 0.70 + 0.08 * (i % 3) as f32, d.z * 0.04);
        let m = a + d * p.z.zwischen(0.10, 0.22) + Vector3::UP * p.z.zwischen(0.35, 0.60);
        let e = m + d * p.z.zwischen(0.16, 0.36) + Vector3::UP * p.z.zwischen(-0.22, 0.24);
        let c = mal([0.235, 0.120, 0.058], p.z.zwischen(0.8, 1.3));
        let breit = if nah { 0.009 } else { 0.018 };
        p.halm(1, a, m, breit, 0., c);
        p.halm(1, m - (m - a) * 0.12, e, breit * 0.75, 0., c);
    }
}
/// What the knife leaves: two buds each.
fn zapfen(p: &mut Pflanze, _: bool) {
    for i in 0..6 {
        let d = rund(i as f32 * 2.4 + 0.4) * Vector3::new(1.3, 1., 0.8);
        let a = Vector3::new(d.x * 0.14, 0.68 + 0.05 * (i % 3) as f32, d.z * 0.04);
        let hoch = p.z.zwischen(0.09, 0.16);
        p.halm(1, a, a + d * 0.06 + Vector3::UP * hoch, 0.011, 0., [0.27, 0.145, 0.07]);
        p.halm(1, a + d * 0.055 + Vector3::UP * 0.10, a + d * 0.064 + Vector3::UP * 0.125, 0.009, 0., [0.62, 0.46, 0.27]);
    }
}
fn schnittholz(p: &mut Pflanze, _: bool) {
    for i in 0..3 {
        let gross = p.z.zwischen(0.62, 0.85);
        karte(p, 1, 6, rund(i as f32 * 2.1) * 0.13 - Vector3::UP * 0.02, Vector3::UP, gross, [0.31, 0.29, 0.27]);
    }
    // Some lie by themselves.
    for i in 0..7 {
        let (a, d) = (rund(i as f32 * 2.4) * p.z.zwischen(0.1, 0.4), rund(i as f32 * 1.7));
        let l = p.z.zwischen(0.12, 0.26);
        p.halm(1, a - d * l + Vector3::UP * 0.012, a + d * l + Vector3::UP * 0.02, 0.009, 0., [0.25, 0.13, 0.065]);
    }
}
fn kraut(p: &mut Pflanze, _: bool) {
    for i in 0..3 {
        let gross = p.z.zwischen(0.28, 0.52);
        karte(p, 0, 5, rund(i as f32 * 2.1) * 0.13 + Vector3::UP * 0.01, Vector3::UP, gross, [0.27, 0.30, 0.20]);
    }
}
/// Leaves on the ground, curled as they dry.
fn gefallen(p: &mut Pflanze, _: bool) {
    for i in 0..22 {
        let a = rund(i as f32 * 2.4) * (0.62 * ((i as f32 + 0.5) / 22.).sqrt()) + Vector3::UP * p.z.zwischen(0.012, 0.03);
        let (d, l) = (rund(p.z.zahl() * TAU), p.z.zwischen(0.05, 0.085));
        let c = [GELB, ROT, [0.24, 0.13, 0.055], [0.30, 0.17, 0.05]][i % 4];
        let hell = p.z.zwischen(0.6, 1.);
        p.halm(1, a, a + d * l + Vector3::UP * 0.012, 0.034, 0.012, mal(c, hell));
    }
}

/// How high the ground lies where vines stand, from the slope alone.
pub type Hoch = fn([f32; 2], &dyn Fn([f32; 2]) -> f32) -> f32;
pub struct Ort {
    pub id: u32,
    pub lage: Transform3D,
    /// Every vine in the frame of the vineyard, with the place the rules pick it from.
    pub stoecke: &'static [([f32; 2], u8)],
    pub boden: Hoch,
}
struct Pflanzung {
    id: u32,
    lage: Transform3D,
    knoten: Vec<(Gd<MultiMesh>, Gd<MultiMeshInstance3D>, Range<usize>)>,
    ist: Stand,
}
#[derive(Clone, Copy, PartialEq, Default)]
struct Stand {
    /// Autumns behind it.
    alter: u16,
    /// How many barrels hang there at the beginning of the harvest, and how many are picked.
    voll: u16,
    leer: f32,
    /// Row by row: how much of the old rods is off, how far the new ones have come, and whether the cuttings still lie there.
    schnitt: [f32; 3],
    neu: f32,
    liegt: f32,
}
pub struct Reben {
    wurzel: Gd<Node3D>,
    nah: Vec<Gd<ArrayMesh>>,
    fern: Gd<ArrayMesh>,
    alle: Vec<Pflanzung>,
    offen: f32,
    zeit: f64,
}
fn soll(w: &Welt, b: &Bau) -> Stand {
    let (lese, tag) = (w.im_jahr() >= LESE, w.jahresgang() * 16.);
    // In October the rules have counted this autumn already.
    let alter = b.wein.herbste.saturating_sub(lese as u16);
    Stand {
        alter: alter.min(2),
        voll: if lese { b.garben } else { [0, 4, 9][alter.min(2) as usize] },
        leer: if lese { b.garben.saturating_sub(b.reif) as f32 } else { 0. },
        schnitt: [0, 1, 2].map(|r| (b.wein.schnitt >> r & 1) as f32),
        // By June the new ones hide behind their leaves anyway. In steps, or it would be planted anew all spring.
        neu: (((tag - 3.) / 3.).clamp(0., 1.) * 8.).round() / 8.,
        liegt: if tag < 3.4 { 1. } else { 0. },
    }
}
/// The picking that takes a place: the rules go round in sevens (Welt::weingang).
fn wievielter(nr: u8) -> u16 {
    nr as u16 * 13 % 15
}
fn puffer(o: &Ort, land: &Land, s: Stand, was: &Range<usize>) -> PackedFloat32Array {
    let mut daten: Vec<f32> = vec![];
    let hang = |[x, z]: [f32; 2]| {
        let q = o.lage * Vector3::new(x, 0., z);
        land.y([q.x, q.z]) - o.lage.origin.y
    };
    let mut setze = |sorte: usize, [x, z]: [f32; 2], hoch: f32, dreh: f32, gross: f32, wurf: f32| {
        if was.contains(&sorte) && gross > 0.01 {
            let p = o.lage.basis * Vector3::new(x, (o.boden)([x, z], &hang) + hoch, z);
            // Every other one is the mirror image, so that no neighbours have their red in the same place.
            let quer = if wurf < 0.5 { -1. } else { 1. };
            let k = o.lage.basis * Basis::from_axis_angle(Vector3::UP, dreh) * Basis::from_scale(Vector3::new(quer, 1., 1.));
            for (j, h) in [p.x, p.y, p.z].into_iter().enumerate() {
                daten.extend(k.rows[j].to_array());
                daten.push(h);
            }
            daten.extend([versteckt(gross), wurf, 0., sorte as f32]);
        }
    };
    let mut z = Zufall(0x3e1b ^ (o.id as u64 + 5) * 0x9e37);
    let jung = [0.50, 0.76, 1.][s.alter.min(2) as usize];
    for &(p, nr) in o.stoecke {
        let mut los = || z.zahl();
        let gross = jung * (0.88 + 0.12 * los());
        setze(LAUB, p, 0., (los() - 0.5) * 0.7 + if los() < 0.5 { 0. } else { TAU / 2. }, gross, los());
        let k = wievielter(nr);
        // Nobody knows which places are left when there are fewer barrels than places: those go with an earlier one.
        let haengt = if s.voll == 0 { 0. } else { 1. - (s.leer - (k % s.voll) as f32).clamp(0., 1.) };
        let traegt = s.alter > 1 || k < 8;
        setze(TRAUBE, p, 0., (los() - 0.5) * 0.5, if traegt { haengt * gross } else { 0. }, los());
        setze(SPITZEN, p, 0., los() * 0.6, gross, los());
        let ab = s.schnitt[(nr / 5) as usize % 3];
        let (a, wurf) = (los() * TAU, los());
        setze(RUTEN, p, 0., a, gross * (1. - ab).max(s.neu), wurf);
        setze(ZAPFEN, p, 0., a, gross * ab, wurf);
        let (seite, a, wurf) = (los() * 0.5 - 0.25, los() * TAU, los());
        setze(SCHNITT, [p[0] + seite, p[1] + 0.62 + 0.3 * los()], 0.01, a, ab * s.liegt * (0.5 + 0.5 * jung), wurf);
        for r in 0..2 {
            let q = [p[0] + (los() - 0.5) * 1.1, p[1] + if r == 0 { -0.35 } else { 0.75 } + (los() - 0.5) * 0.3];
            setze(FALL, q, 0.005, los() * TAU, jung, los());
        }
    }
    for i in 0..45 {
        // Most of it at the foot of the walls and along the upper edge, where the hoe does not reach.
        let reihe = (i % 3) as f32 * 2.5 - 2.78;
        let q = [z.zwischen(-5.2, 5.2), reihe + [0.40, -0.95, -0.80][i / 3 % 3] + z.zwischen(-0.09, 0.09)];
        setze(KRAUT, q, 0., z.zahl() * TAU, z.zwischen(0.45, 0.95), z.zahl());
    }
    PackedFloat32Array::from(daten.as_slice())
}
impl Reben {
    pub fn neu(eltern: &mut Gd<Node3D>, boden: &Boden) -> Self {
        let mut stoff = rankenstoff(boden, &SORTEN);
        stoff.set_shader_parameter("blatt", &load::<Texture2D>("res://natur/wein.png").to_variant());
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Reben");
        eltern.add_child(&wurzel);
        Self {
            wurzel,
            nah: (0..SORTEN.len()).map(|s| Pflanze::netz(&SORTEN, s..s + 1, true).fertig(&stoff)).collect(),
            fern: Pflanze::netz(&SORTEN, WEITHIN, false).fertig(&stoff),
            alle: vec![],
            offen: 0.,
            zeit: f64::MIN,
        }
    }
    fn neue(&mut self, o: &Ort, land: &Land, ist: Stand) -> Pflanzung {
        let mut stufen: Vec<_> = (0..SORTEN.len()).map(|s| (&self.nah[s], 0., NAH, false, s..s + 1)).collect();
        stufen.push((&self.fern, NAH, FERN, false, WEITHIN));
        // Few large cards would draw one straight edge of shade across every vine, so from near all of the leaves cast it.
        stufen.push((&self.nah[LAUB], 0., NAH, true, LAUB..LAUB + 1));
        stufen.push((&self.fern, NAH, WURF, true, LAUB..LAUB + 1));
        let knoten = stufen.into_iter().map(|(form, von, bis, schatten, was)| {
            let mut m = MultiMesh::new_gd();
            m.set_transform_format(TransformFormat::TRANSFORM_3D);
            m.set_use_custom_data(true);
            m.set_mesh(form);
            fuelle(&mut m, &puffer(o, land, ist, &was));
            let mut k = MultiMeshInstance3D::new_alloc();
            k.set_multimesh(&m);
            k.set_cast_shadows_setting(if schatten { Wurf::SHADOWS_ONLY } else { Wurf::OFF });
            k.set_position(o.lage.origin);
            k.set_visibility_range_begin(von);
            k.set_visibility_range_end(bis);
            // One middle for all of them, see hopfen.rs.
            k.set_custom_aabb(Aabb::new(Vector3::new(-7., -5., -7.), Vector3::new(14., 12., 14.)));
            k.set_instance_shader_parameter("stand", &Vector4::new(1., 0., 0.5, 1.).to_variant());
            self.wurzel.clone().add_child(&k);
            (m, k, was)
        });
        let mut neu = Pflanzung { id: o.id, lage: o.lage, knoten: knoten.collect(), ist };
        neu.blende();
        neu
    }
    pub fn sofort(&mut self) {
        self.alle.drain(..).flat_map(|x| x.knoten).for_each(|mut k| k.1.queue_free());
    }
    /// `eben`: the land has changed somewhere.
    pub fn zeige(&mut self, w: &Welt, orte: &[Ort], eben: bool, dt: f32) {
        self.offen += dt;
        if self.offen < 0.1 && !eben && !self.alle.is_empty() {
            return;
        }
        let mut dt = std::mem::take(&mut self.offen);
        if (w.zeit - std::mem::replace(&mut self.zeit, w.zeit)).abs() > 60. {
            dt = 1e3;
        }
        let mut alle = std::mem::take(&mut self.alle);
        alle.retain_mut(|x| {
            let bleibt = orte.iter().any(|o| o.id == x.id && o.lage == x.lage);
            if !bleibt {
                x.knoten.iter_mut().for_each(|k| k.1.queue_free());
            }
            bleibt
        });
        for o in orte {
            let Some(ziel) = w.bau(o.id).map(|b| soll(w, b)) else { continue };
            let Some(x) = alle.iter_mut().find(|x| x.id == o.id) else {
                alle.push(self.neue(o, &w.land, ziel));
                continue;
            };
            let alt = x.ist;
            let hin = |a: f32, b: f32| if b > a { naeher(a, b, 0.4, 0.4, dt) } else { b };
            x.ist = Stand {
                leer: hin(alt.leer, ziel.leer),
                schnitt: [0, 1, 2].map(|r| hin(alt.schnitt[r], ziel.schnitt[r])),
                liegt: naeher(alt.liegt, ziel.liegt, 0.3, 0.4, dt),
                ..ziel
            };
            if x.ist != alt || eben {
                x.knoten.iter_mut().for_each(|(m, _, was)| fuelle(m, &puffer(o, &w.land, x.ist, was)));
                x.blende();
            }
        }
        self.alle = alle;
    }
}
impl Pflanzung {
    /// What has no instance needs no draw.
    fn blende(&mut self) {
        self.knoten.iter_mut().for_each(|(m, k, _)| k.set_visible(m.get_instance_count() > 0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wein_bleibt_bezahlbar() {
        let d = |was, nah| Pflanze::netz(&SORTEN, was, nah).dreiecke();
        for s in 0..SORTEN.len() {
            assert!(d(s..s + 1, true) < 140);
        }
        assert!(d(WEITHIN, false) < 75, "{}", d(WEITHIN, false));
    }
    #[test]
    fn jeder_stock_wird_genau_einmal_gelesen() {
        let mut da = [false; 15];
        (0..15).for_each(|n| da[wievielter(n) as usize] = true);
        assert!(da.iter().all(|d| *d));
        // As the rules choose them: the k-th picking takes place 7k.
        assert!((0..15u16).all(|k| wievielter((7 * k % 15) as u8) == k));
    }
}
