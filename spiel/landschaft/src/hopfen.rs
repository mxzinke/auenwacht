//! Hops: up the poles of a garden, and over the front of a brew house. A column of leaves stands in three pieces one over the other, each
//! an instance of its own, so that it climbs piece by piece and comes down pole by pole. Its cones, its yellow and its fall go by the
//! season (ranke.gdshader), how high it is and which poles are bare by the rules.
use crate::{
    beet::{Pflanze, Sorte, rankenstoff},
    boden::Boden,
    korn::{naeher, waechst},
    netz::Netz,
    wald::ort,
};
use godot::{
    classes::{ArrayMesh, MultiMesh, MultiMeshInstance3D, Texture2D, geometry_instance_3d::ShadowCastingSetting as Wurf, multi_mesh::TransformFormat},
    prelude::*,
};
use regeln::{Bau, Land, Ware, Welt, Zufall};
use std::f32::consts::{PI, TAU};

const NAH: f32 = 46.;
const FERN: f32 = 420.;
const WURF: f32 = 140.;
/// Three of these make a column.
const STUECK: f32 = 1.24;
/// Where they come out and wither, in sixteenths of the year from March on, see `Sorte::zeiten`.
const LAUB: [f32; 4] = [0.5, 1., 10., 11.6];
const DOLDEN: [f32; 4] = [5., 6.5, 10.2, 11.2];
const LIEGT: [f32; 4] = [-1., -0.9, 40., 41.];
const NIE: [f32; 4] = [50., 51., 52., 53.];
const KOPF: usize = 2;
const TRIEB: usize = 3;
const HAUFEN: usize = 4;
const BODEN: usize = 5;
const WAND: usize = 6;
const SORTEN: [Sorte; 7] = [
    Sorte { form: |p, nah| saeule(p, nah, 0), zeiten: [LAUB, DOLDEN, NIE, NIE] },
    Sorte { form: |p, nah| saeule(p, nah, 1), zeiten: [LAUB, DOLDEN, NIE, NIE] },
    Sorte { form: |p, nah| saeule(p, nah, KOPF), zeiten: [LAUB, DOLDEN, NIE, NIE] },
    Sorte { form: trieb, zeiten: [[0.9, 1.5, 3.4, 4.6], NIE, NIE, NIE] },
    Sorte { form: haufen, zeiten: [LIEGT, NIE, NIE, NIE] },
    Sorte { form: boden, zeiten: [[0.4, 2.4, 10.4, 12.4], NIE, NIE, NIE] },
    Sorte { form: wand, zeiten: [[1., 3.6, 10., 11.6], DOLDEN, NIE, NIE] },
];
const GRUEN: [f32; 3] = [0.082, 0.152, 0.042];
const HELL: [f32; 3] = [0.275, 0.325, 0.130];

/// The fields of hopfen.png, painted by pinsel.py: four across, two down. Left, below, right, above, what is painted of them, from -0.5 to 0.5.
const BILD: [[f32; 4]; 8] = [
    [-0.39, -0.42, 0.44, 0.40],
    [-0.46, -0.47, 0.41, 0.44],
    [-0.36, -0.45, 0.40, 0.49],
    [-0.39, -0.46, 0.40, 0.50],
    [-0.24, -0.50, 0.24, 0.29],
    [-0.50, -0.50, 0.50, 0.14],
    [-0.50, -0.50, 0.50, 0.01],
    [-0.38, -0.35, 0.39, 0.44],
];
/// One field turned to the eye, `gross` metres from edge to edge. What hangs (2, 3) hangs from `m` and is one of the two in its field, what
/// stands (4 to 6) stands on it.
fn karte(p: &mut Pflanze, teil: usize, feld: usize, m: Vector3, normal: Vector3, gross: f32, ton: [f32; 3]) {
    karte_von(p, &BILD, teil, feld, m, normal, gross, ton);
}
/// The same from any sheet laid out like this one.
#[allow(clippy::too_many_arguments)]
pub(crate) fn karte_von(p: &mut Pflanze, bild: &[[f32; 4]; 8], teil: usize, feld: usize, m: Vector3, normal: Vector3, gross: f32, ton: [f32; 3]) {
    let [mut l, u, mut r, o] = bild[feld];
    let (mut mitte, mut hoch, mut roll) = (0., 0., p.z.zwischen(-0.5, 0.5));
    if let 2 | 3 = feld {
        (l, r, mitte) = if p.z.zahl() < 0.5 { (l, 0., -0.24) } else { (0., r, 0.26) };
        (hoch, roll) = (0.46, roll * 0.5);
    } else if let 4..=6 = feld {
        (hoch, roll) = (-0.5, 0.);
    }
    let (s, c) = roll.sin_cos();
    let seite = if feld < 2 && p.z.zahl() < 0.5 { -1. } else { 1. };
    let k = [(l, o), (r, o), (r, u), (l, u)].map(|(x, y)| {
        let uv = Vector2::new(((feld % 4) as f32 + 0.5 + x) * 0.25, ((feld / 4) as f32 + 0.5 - y) * 0.5);
        let (x, y) = ((x - mitte) * seite, y - hoch);
        (uv, Vector2::new(x * c - y * s, x * s + y * c) * gross)
    });
    p.karte(teil, m, normal, k, ton);
}
pub(crate) fn rund(a: f32) -> Vector3 {
    Vector3::new(a.sin(), 0., a.cos())
}
pub(crate) fn mal(c: [f32; 3], k: f32) -> [f32; 3] {
    c.map(|x| x * k)
}
/// A piece of the column: slim at the foot, broad at the head, where shoots hang over on all sides. Dark within, bright without.
fn saeule(p: &mut Pflanze, nah: bool, stueck: usize) {
    let y = Vector3::UP;
    // How far from the pole at the lower end and at the upper one.
    let (unten, oben) = [(0.06, 0.13), (0.12, 0.18), (0.19, 0.23)][stueck];
    if nah {
        // The bines themselves, wound with the sun.
        for r in 0..2 {
            let q = |i: i32| {
                let t = i as f32 / 7.;
                rund(-t * 5.2 + r as f32 * PI) * 0.062 + y * (STUECK * t - 0.02)
            };
            (0..7).for_each(|i| p.halm(0, q(i), q(i + 1), 0.011, 0., [0.12, 0.13, 0.05]));
        }
        for i in 0..5 {
            let t = (i as f32 + 0.5) / 5.;
            if stueck == 1 || (stueck == 0) == (i > 1) {
                karte(p, 0, i % 2, y * (STUECK * t) + rund(i as f32 * 2.4) * 0.05, y, 0.62, mal(GRUEN, 0.82));
            }
        }
    }
    let n = match (nah, stueck) {
        (true, 0) => 13,
        (true, 1) => 17,
        (true, _) => 22,
        (false, 0) => 4,
        (false, 1) => 5,
        (false, _) => 7,
    };
    for i in 0..n {
        let t = (i as f32 + p.z.zwischen(0.2, 0.8)) / n as f32;
        let d = rund(i as f32 * 2.4 + stueck as f32);
        let weit = (unten + (oben - unten) * t) * p.z.zwischen(0.75, 1.3) * if nah { 1. } else { 0.7 };
        let gross = if nah { p.z.zwischen(0.42, 0.58) } else { 0.76 } * [0.82, 1., 1.12][stueck];
        let feld = [0, 1, 7][i % 3];
        // Down there little light arrives; without this the side away from the sun turns black.
        let hell = p.z.zwischen(0.8, 1.22) * [1.3, 1.1, 1.][stueck] * if nah { 1. } else { 0.86 };
        karte(p, 0, feld, y * (0.03 + STUECK * t * 0.98) + d * weit, y * 1.1 + d, gross, mal(GRUEN, hell));
    }
    // Shoots that found nothing to climb.
    let haengt = if nah { [1, 6, 11][stueck] } else { [0, 1, 3][stueck] };
    for i in 0..haengt {
        let t = (i as f32 + 0.6) / haengt as f32;
        let d = rund(i as f32 * 2.4 + 0.9);
        let hell = p.z.zwischen(0.95, 1.35);
        let gross = p.z.zwischen(0.55, 0.85);
        let ab = p.z.zwischen(0.06, 0.17);
        karte(p, 0, 2, y * (STUECK * (0.30 + 0.70 * t)) + d * (oben + ab), y * 0.3 + d, gross, mal(GRUEN, hell));
    }
    let dolden = if nah { [1, 6, 13][stueck] } else { [0, 3, 6][stueck] };
    for i in 0..dolden {
        let t = (i as f32 + 0.5) / dolden as f32;
        let d = rund(i as f32 * 2.4 + 2.1);
        let hell = p.z.zwischen(0.85, 1.2);
        let gross = p.z.zwischen(0.50, 0.66) * if nah { 1. } else { 1.2 };
        let ab = p.z.zwischen(0.09, 0.19);
        karte(p, 1, 3, y * (STUECK * (0.24 + 0.74 * t)) + d * (unten + (oben - unten) * t + ab), y * 0.4 + d, gross, mal(HELL, hell));
    }
}
/// April: a handful of shoots at the foot of the pole.
fn trieb(p: &mut Pflanze, nah: bool) {
    for i in 0..if nah { 5 } else { 1 } {
        let d = rund(i as f32 * 2.4);
        let gross = p.z.zwischen(0.42, 0.72);
        karte(p, 0, 4, d * if nah { 0.13 } else { 0. } - Vector3::UP * 0.02, Vector3::UP + d * 0.4, gross, [0.16, 0.19, 0.075]);
    }
}
/// What lies there once the pole is bare.
fn haufen(p: &mut Pflanze, nah: bool) {
    for i in 0..if nah { 6 } else { 2 } {
        let d = rund(i as f32 * 2.4);
        let gross = if nah { p.z.zwischen(0.5, 0.72) } else { 0.8 };
        let hell = p.z.zwischen(0.8, 1.2);
        karte(p, 0, 6, d * if nah { 0.17 } else { 0.05 } - Vector3::UP * 0.03, Vector3::UP + d * 0.5, gross, mal([0.150, 0.160, 0.062], hell));
    }
}
fn boden(p: &mut Pflanze, nah: bool) {
    for i in 0..if nah { 3 } else { 1 } {
        let d = rund(i as f32 * 2.1);
        let gross = p.z.zwischen(0.36, 0.62);
        karte(p, 0, 5, d * if nah { 0.15 } else { 0. } + Vector3::UP * 0.01, Vector3::UP, gross, [0.27, 0.30, 0.22]);
    }
}
/// A tuft on a wall. Its instance has z away from the wall.
fn wand(p: &mut Pflanze, nah: bool) {
    let aus = Vector3::BACK;
    for i in 0..if nah { 6 } else { 2 } {
        let m = rund(i as f32 * 2.4);
        let m = Vector3::new(m.x * 0.13, m.z * 0.15, 0.07 + 0.02 * i as f32);
        let gross = if nah { p.z.zwischen(0.36, 0.52) } else { 0.6 };
        let hell = p.z.zwischen(0.75, 1.25);
        karte(p, 0, [0, 1, 7][i % 3], m, aus + Vector3::UP * 0.6, gross, mal(GRUEN, hell));
    }
    for i in 0..if nah { 3 } else { 1 } {
        let hell = p.z.zwischen(0.95, 1.25);
        karte(p, 1, 3, Vector3::new(0.15 * i as f32 - 0.15, 0.10 - 0.07 * (i % 2) as f32, 0.23), aus, if nah { 0.50 } else { 0.55 }, mal(HELL, hell));
    }
    if nah {
        karte(p, 0, 2, Vector3::new(0.05, 0., 0.17), aus, 0.5, mal(GRUEN, 1.2));
    }
}

/// Where hops grow. Everything in the frame of the house or garden.
pub struct Ort {
    pub id: u32,
    pub lage: Transform3D,
    pub wo: Wo,
}
#[derive(Clone, Copy)]
pub enum Wo {
    /// Foot and top of each pole, and which picking bares it.
    Stangen(&'static [([f32; 3], [f32; 3], usize)]),
    /// Places along the wall and the way out from it.
    Wand(&'static [([f32; 3], [f32; 3])]),
}
struct Pflanzung {
    id: u32,
    lage: Transform3D,
    knoten: Vec<(Gd<MultiMesh>, Gd<MultiMeshInstance3D>, std::ops::Range<usize>)>,
    ist: Stand,
}
/// How high it stands, how many poles are bare, and whether what came down still lies there.
#[derive(Clone, Copy, PartialEq, Default)]
struct Stand {
    hoch: f32,
    kahl: f32,
    liegt: f32,
}
pub struct Hopfen {
    wurzel: Gd<Node3D>,
    /// Each of `SORTEN` from close by, then all of a garden and that of a wall from afar.
    nah: Vec<Gd<ArrayMesh>>,
    fern: [Gd<ArrayMesh>; 2],
    alle: Vec<Pflanzung>,
    offen: f32,
    zeit: f64,
}
/// How much of the pole is climbed by this time of the year.
fn hoehe(tag: f32) -> f32 {
    let k = [(1.2, 0.05), (2.7, 0.24), (4., 0.5), (5.4, 0.9), (6., 1.)];
    if tag <= k[0].0 {
        return k[0].1;
    }
    k.windows(2).find(|p| tag < p[1].0).map_or(1., |p| p[0].1 + (p[1].1 - p[0].1) * (tag - p[0].0) / (p[1].0 - p[0].0))
}
fn soll(w: &Welt, b: &Bau) -> Stand {
    let soviel = (0.1 * (w.im_jahr() + 1) as f32).min(1.);
    let hoch = if b.garben > 0 { 1. } else { (b.wuchs / soviel).min(1.) * hoehe(w.jahresgang() * 16.) };
    Stand { hoch: if b.wuchs > 0. { hoch } else { 0. }, kahl: b.garben.saturating_sub(b.reif) as f32 / Ware::Hopfen.last() as f32, liegt: (b.garben > 0) as u8 as f32 }
}
/// The number an instance carries to stand there at this size: the shader unearths it by `stand.z`, which is one half here.
pub(crate) fn versteckt(gross: f32) -> f32 {
    let t = 0.5 - ((1. - 2. * gross.clamp(0., 1.)).asin() / 3.).sin();
    (0.5 - 0.1 * t) / 0.9
}
fn puffer(o: &Ort, land: &Land, s: Stand, was: &std::ops::Range<usize>) -> PackedFloat32Array {
    let mut daten: Vec<f32> = vec![];
    let mitte = o.lage.origin;
    let mut setze = |sorte: usize, p: Vector3, k: Basis, gross: f32, wurf: f32| {
        if was.contains(&sorte) && gross > 0.01 {
            let p = p - mitte;
            for (j, h) in [p.x, p.y, p.z].into_iter().enumerate() {
                daten.extend(k.rows[j].to_array());
                daten.push(h);
            }
            daten.extend([versteckt(gross), wurf, 0., sorte as f32]);
        }
    };
    let mut z = Zufall(0x40bf ^ (o.id as u64 + 7) * 0x9e37);
    // On the ground there, wherever the slope has it.
    let fuss = |p: [f32; 3]| {
        let q = o.lage * Vector3::new(p[0], 0., p[2]);
        ort(land, [q.x, q.z])
    };
    let dreht = |a: f32| Basis::from_axis_angle(Vector3::UP, a);
    match o.wo {
        Wo::Wand(orte) => {
            for &(p, aus) in orte {
                let aus = o.lage.basis * Vector3::from_array(aus);
                setze(WAND, o.lage * Vector3::from_array(p), dreht(aus.x.atan2(aus.z)), z.zwischen(0.8, 1.), z.zahl());
            }
        }
        Wo::Stangen(stangen) => {
            for &(unten, oben, nr) in stangen {
                let f = fuss(unten);
                let achse = o.lage.basis * (Vector3::from_array(oben) - Vector3::from_array(unten));
                // Pulled down in the time it takes to pick it.
                let da = 1. - (s.kahl - nr as f32).clamp(0., 1.);
                let hoch = s.hoch * z.zwischen(0.90, 1.) * 3.;
                for i in 0..3 {
                    let (a, wurf) = (z.zahl() * TAU, z.zwischen(0.3, 0.75));
                    setze(i, f + achse * (0.03 + i as f32 * STUECK / achse.length()), dreht(a), (hoch - i as f32).clamp(0., 1.) * da, wurf);
                }
                setze(TRIEB, f + Vector3::UP * 0.10, dreht(z.zahl() * TAU), if s.hoch > 0. { 1. } else { 0. }, z.zahl());
                let (a, wurf) = (z.zahl() * TAU, z.zahl());
                setze(HAUFEN, f + rund(a) * 0.24 + Vector3::UP * 0.04, dreht(a), s.liegt * (1. - da) * 0.95, wurf);
            }
            // Thick along the rows, where nobody walks, thin between them.
            for i in 0..72 {
                let gang = i % 3 == 0;
                let x = if gang { z.zwischen(-2.9, 2.9) } else { (i / 3 % 3) as f32 * 2. - 2. + z.zwischen(-0.38, 0.38) };
                let p = fuss([x, 0., z.zwischen(-2.8, 2.8)]);
                setze(BODEN, p, dreht(z.zahl() * TAU), if gang { z.zwischen(0.35, 0.65) } else { z.zwischen(0.6, 1.) }, z.zahl());
            }
        }
    }
    PackedFloat32Array::from(daten.as_slice())
}
impl Hopfen {
    pub fn neu(eltern: &mut Gd<Node3D>, boden: &Boden) -> Self {
        let mut stoff = rankenstoff(boden, &SORTEN);
        stoff.set_shader_parameter("blatt", &load::<Texture2D>("res://natur/hopfen.png").to_variant());
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Hopfen");
        eltern.add_child(&wurzel);
        let form = |was: std::ops::Range<usize>, nah| -> Netz { Pflanze::netz(&SORTEN, was, nah) };
        Self {
            wurzel,
            nah: (0..SORTEN.len()).map(|s| form(s..s + 1, true).fertig(&stoff)).collect(),
            fern: [form(0..WAND, false).fertig(&stoff), form(WAND..WAND + 1, false).fertig(&stoff)],
            alle: vec![],
            offen: 0.,
            zeit: f64::MIN,
        }
    }
    fn neue(&mut self, o: &Ort, land: &Land, ist: Stand) -> Pflanzung {
        // The form, from where to where it shows, whose shadow it is, and the kinds in it.
        let stufen = match o.wo {
            Wo::Wand(_) => vec![(&self.nah[WAND], 0., NAH, false, WAND..WAND + 1), (&self.fern[1], NAH, FERN, false, WAND..WAND + 1)],
            Wo::Stangen(_) => {
                let mut v: Vec<_> = (0..WAND).map(|s| (&self.nah[s], 0., NAH, false, s..s + 1)).collect();
                v.push((&self.fern[0], NAH, FERN, false, 0..WAND));
                v.push((&self.fern[0], 0., WURF, true, 0..KOPF + 1));
                v
            }
        };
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
            // All of them share one middle, or for a moment neither would show, see `eine_mitte` in formen.rs.
            k.set_custom_aabb(Aabb::new(Vector3::new(-5., -3., -5.), Vector3::new(10., 10., 10.)));
            k.set_instance_shader_parameter("stand", &Vector4::new(1., 0., 0.5, 1.).to_variant());
            self.wurzel.clone().add_child(&k);
            (m, k, was)
        });
        Pflanzung { id: o.id, lage: o.lage, knoten: knoten.collect(), ist }
    }
    pub fn sofort(&mut self) {
        self.alle.drain(..).flat_map(|x| x.knoten).for_each(|mut k| k.1.queue_free());
    }
    /// `orte`: whatever stands and is finished. `eben`: the land has changed somewhere.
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
            let ziel = w.bau(o.id).filter(|_| matches!(o.wo, Wo::Stangen(_))).map_or(Stand::default(), |b| soll(w, b));
            let Some(x) = alle.iter_mut().find(|x| x.id == o.id) else {
                alle.push(self.neue(o, &w.land, ziel));
                continue;
            };
            let alt = x.ist;
            let hoch = if ziel.hoch < alt.hoch { naeher(alt.hoch, ziel.hoch, 0.3, 0.4, dt) } else { waechst(alt.hoch, ziel.hoch, dt) };
            x.ist = Stand {
                hoch,
                // The bare ones stay bare until the rest has gone too.
                kahl: if ziel.kahl > alt.kahl {
                    naeher(alt.kahl, ziel.kahl, 0.4, 0.4, dt)
                } else if hoch > 0.01 && ziel.hoch == 0. {
                    alt.kahl
                } else {
                    ziel.kahl
                },
                liegt: naeher(alt.liegt, ziel.liegt, 0.3, 0.4, dt),
            };
            if x.ist != alt || eben {
                x.knoten.iter_mut().for_each(|(m, _, was)| fuelle(m, &puffer(o, &w.land, x.ist, was)));
            }
        }
        self.alle = alle;
    }
}
pub(crate) fn fuelle(m: &mut Gd<MultiMesh>, daten: &PackedFloat32Array) {
    let n = daten.len() as i32 / 16;
    if m.get_instance_count() != n {
        m.set_instance_count(n);
    }
    if n > 0 {
        m.set_buffer(daten);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hopfen_bleibt_bezahlbar() {
        let d = |was, nah| Pflanze::netz(&SORTEN, was, nah).dreiecke();
        for s in 0..SORTEN.len() {
            assert!(d(s..s + 1, true) < 140, "{s} {}", d(s..s + 1, true));
        }
        assert!(d(0..WAND, false) < 90, "{}", d(0..WAND, false));
    }
    #[test]
    fn steht_so_gross_da_wie_verlangt() {
        for g in [0.1, 0.35, 0.5, 0.9, 1.] {
            let t = ((0.5 - versteckt(g) * 0.9) / 0.1).clamp(0., 1.);
            assert!((t * t * (3. - 2. * t) - g).abs() < 1e-3, "{g}");
        }
    }
}
