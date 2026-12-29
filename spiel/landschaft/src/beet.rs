//! The gardens beside the houses: cabbage, dug mound by mound, planted, grown and cut head by head, and between it peas, leek,
//! flowers and lavender, each in its own time. In some stands a hive, and its bees fly to the flowers.
//! As with the corn a bed is planted once, everything that changes is a number for the shader.
use crate::{
    boden::{Aenderung, Boden},
    form::{busch, feld, radial},
    karte::{Gegend, Kacheln},
    korn::{naeher, waechst},
    netz::Netz,
    stoff,
    wald::ort,
};
use godot::{
    classes::{ArrayMesh, MultiMesh, MultiMeshInstance3D, ShaderMaterial, geometry_instance_3d::ShadowCastingSetting as Wurf, multi_mesh::TransformFormat},
    prelude::*,
};
use regeln::{
    Bau, Land, Welt, Zufall,
    hof::Zeug,
    kalender::{JE_MONAT, KOHL as KOHLTAG, WINTER},
    natur::Natur,
};
use std::{f32::consts::TAU, ops::Range};

/// Between two rows, and so between two furrows.
pub const REIHE: f32 = 0.72;
const NAH: f32 = 46.;
const FERN: f32 = 260.;
/// So far one sees a bee, how many there are to a garden, and the hole in the straw where they live, see `Zier::Bienenkorb`.
const BIENEN: f32 = 30.;
const VOLK: usize = 26;
const FLUGLOCH: [f32; 3] = [-0.2, 0.52, 0.24];

struct Beet {
    id: u32,
    ort: [f32; 2],
    knoten: Vec<Gd<MultiMeshInstance3D>>,
    sorten: Vec<(Gd<MultiMesh>, Range<usize>)>,
    /// See `soll`.
    ist: Vector4,
    kacheln: Kacheln,
    volk: Option<Volk>,
    /// How many houses stood when the hive was looked for.
    bauten: usize,
}
struct Volk {
    knoten: Gd<MultiMeshInstance3D>,
    /// How many of them are out, 0 to 1.
    wach: f32,
}
pub struct Beete {
    wurzel: Gd<Node3D>,
    /// Cabbage, the same from afar, all the rest from afar, then each of `SORTEN` from close by.
    formen: Vec<Gd<ArrayMesh>>,
    biene: Gd<ArrayMesh>,
    alle: Vec<Beet>,
    /// Seconds not yet grown, and when they last were looked at.
    offen: f32,
    zeit: f64,
}
pub const ERDE: Color = Color::from_rgba(0.115, 0.072, 0.040, 0.);

/// Alpha tells the plant from the mound it stands on, UV.x how far out in the mound a point lies.
fn huegel(n: &mut Netz, ecken: usize) {
    let mut ring = vec![];
    for (r, h, ton) in [(0.40, -0.07, 0.80), (0.28, 0.015, 0.92), (0.14, 0.06, 1.0)] {
        ring.push(
            (0..=ecken)
                .map(|j| {
                    let w = (j % ecken) as f32;
                    let d = radial(w * TAU / ecken as f32);
                    let c = Color::from_rgba(ERDE.r * ton, ERDE.g * ton, ERDE.b * ton, 0.);
                    n.punkt(d * r * (1. + 0.10 * (w * 2.3).sin()) + Vector3::UP * h, (Vector3::UP + d * (0.25 + 2. * r)).normalized(), c, Vector2::new(r / 0.4, 0.))
                })
                .collect::<Vec<_>>(),
        );
    }
    for w in ring.windows(2) {
        for j in 0..ecken {
            n.viereck(w[0][j], w[0][j + 1], w[1][j + 1], w[1][j]);
        }
    }
    let kuppe = n.punkt(Vector3::UP * 0.07, Vector3::UP, ERDE, Vector2::ZERO);
    for j in 0..ecken {
        n.dreieck(kuppe, ring[2][j + 1], ring[2][j]);
    }
}
/// A cabbage: a firm round head in a wreath of open leaves. Alpha 1 is what the knife takes: the head and the young leaves around it. The others stay in the bed.
fn kohl() -> Netz {
    let mut n = Netz::default();
    let y = Vector3::UP;
    huegel(&mut n, 9);
    for i in 0..12 {
        let a = i as f32 * 2.4;
        let d = radial(a);
        let quer = d.cross(y);
        // The old ones lie on the ground, the next stand open, the young ones close around the head.
        let (weit, hoch, breit, ton) = [(0.40, 0.085, 0.36, 0.62), (0.32, 0.20, 0.34, 0.80), (0.18, 0.29, 0.29, 1.08)][i / 4];
        let mut k = 0;
        for (t, u, h, b) in [(-0.46, 0.10, 0.04, 0.5), (0., 0.72, 0.72, 1.), (0.46, [1.14, 1.12, 0.42][i / 4], [0.80, 1.05, 1.12][i / 4], 0.70)] {
            for s in [-0.5, 0.5] {
                let p = d * weit * u + y * (hoch * h + 0.02) + quer * s * breit * b;
                let ton = ton * (0.66 + 0.5 * (t + 0.46));
                k = n.punkt(
                    p,
                    (y + d * 0.5 + quer * s).normalized(),
                    Color::from_rgba(ton * 0.88, ton, ton * 1.12, if i / 4 == 2 { 1. } else { 0.7 }),
                    Vector2::new(0.375 + s * b * 0.235, 0.375 - t * 0.25),
                );
            }
            if t > -0.4 {
                n.viereck(k - 3, k - 2, k, k - 1);
            }
        }
    }
    let r = 0.165;
    let mitte = y * 0.16;
    for i in 0..4 {
        for j in 0..=8 {
            let (w, h) = (j as f32 / 8. * TAU, i as f32 / 3. * 1.75);
            let d = radial(w) * h.sin() + y * h.cos();
            let ton = 0.86 + 0.52 * d.y;
            let k = n.punkt(mitte + d * r, d, Color::from_rgba(ton * 1.16, ton * 1.05, ton * 0.90, 1.), Vector2::new(0.375 + d.x * 0.09, 0.40 + d.z * 0.09));
            if i > 0 && j > 0 {
                n.viereck(k - 10, k - 9, k, k - 1);
            }
        }
    }
    n
}
/// The same from afar: the wreath as a dish, the head as a cap.
fn kohl_fern() -> Netz {
    let mut n = Netz::default();
    huegel(&mut n, 4);
    let uv = Vector2::new(0.332, 0.345);
    let blatt = |t: f32| Color::from_rgba(t * 0.88, t, t * 1.12, 0.7);
    let kopf = |t: f32| Color::from_rgba(t * 1.16, t * 1.05, t * 0.9, 1.);
    let mitte = n.punkt(Vector3::UP * 0.05, Vector3::UP, blatt(0.36), uv);
    let kappe = n.punkt(Vector3::UP * 0.32, Vector3::UP, kopf(1.2), uv);
    for j in 0..=8 {
        let d = radial(j as f32 * TAU / 8.);
        let r = if j % 2 == 0 { 0.43 } else { 0.33 };
        let a = n.punkt(d * r + Vector3::UP * 0.14, (Vector3::UP + d * 0.5).normalized(), blatt(0.80), uv);
        n.punkt(d * 0.165 + Vector3::UP * 0.17, (Vector3::UP * 0.6 + d).normalized(), kopf(0.74), uv);
        if j > 0 {
            n.dreieck(mitte, a - 2, a);
            n.dreieck(kappe, a - 1, a + 1);
        }
    }
    n
}

/// What stands in the rows beside the cabbage. One more kind is one more line here, and its number in `REIHEN`.
pub struct Sorte {
    /// Draws it, `nah` or from afar. Every piece says which of the four `zeiten` it follows.
    pub form: fn(&mut Pflanze, bool),
    /// Sixteenths of the year, 0 the first of March, 4 of June, 8 of September, 12 of December, whatever the calendar lives through
    /// of them: comes out, is full, fades, is gone. Beyond 16 it goes on into the next year. The first is the plant itself and withers brown, `HOLZ` stands from the digging on.
    pub zeiten: [[f32; 4]; 4],
}
const HOLZ: [f32; 4] = [-1., -0.9, 40., 41.];
const IMMER: [f32; 4] = [-0.4, -0.3, 40., 41.];
const NIE: [f32; 4] = [50., 51., 52., 53.];
const KOHL: usize = 9;
const ERBSE: usize = 0;
const BLUMEN: usize = 1;
const LAVENDEL: usize = 2;
const LAUCH: usize = 3;
#[rustfmt::skip]
const SORTEN: [Sorte; 4] = [
    // Peas climb a dead bough. Its pods are empty by the end of August, the boughs stay out for the next year.
    Sorte { form: erbse, zeiten: [[1.1, 4.4, 7.0, 8.4], HOLZ, [3.2, 3.9, 5.3, 6.2], [5.0, 6.2, 7.4, 8.2]] },
    // Columbines in May, marigolds and daisies until the frost, cornflowers when the corn is ripe.
    Sorte { form: blumen, zeiten: [[0.8, 3.0, 10.4, 11.7], [2.0, 2.7, 3.7, 4.4], [3.7, 4.7, 10.2, 11.3], [3.3, 4.1, 7.2, 8.4]] },
    Sorte { form: lavendel, zeiten: [IMMER, [3.7, 4.6, 6.8, 8.0], NIE, NIE] },
    // Sown in spring, it stands the winter through and is eaten by its end.
    Sorte { form: lauch, zeiten: [[1.6, 7.6, 16.0, 17.2], NIE, NIE, NIE] },
];
/// The five rows of a garden. No two neighbours have the same order.
const REIHEN: [[usize; 5]; 5] = [
    [ERBSE, KOHL, BLUMEN, KOHL, LAUCH],
    [KOHL, ERBSE, KOHL, LAVENDEL, KOHL],
    [LAVENDEL, KOHL, KOHL, ERBSE, BLUMEN],
    [KOHL, LAUCH, KOHL, KOHL, BLUMEN],
    [LAUCH, KOHL, ERBSE, KOHL, LAVENDEL],
];
/// Draws a kind. A piece says to which of its `zeiten` it belongs, everything is one colour or comes from the sheet of leaves.
pub struct Pflanze {
    n: Netz,
    pub z: Zufall,
    sorte: usize,
}
const GLATT: Vector2 = Vector2::new(-1., 0.);
impl Pflanze {
    /// One kind from close by, or several in one, each instance shows its own.
    pub fn netz(alle: &[Sorte], welche: Range<usize>, nah: bool) -> Netz {
        let mut p = Self { n: Netz::default(), z: Zufall(0x51f3 + 17), sorte: 0 };
        for s in welche {
            p.sorte = s;
            (alle[s].form)(&mut p, nah);
        }
        p.n
    }
    fn ton(&self, c: [f32; 3], teil: usize) -> Color {
        Color::from_rgba(c[0], c[1], c[2], (self.sorte * 4 + teil) as f32 / 32. + 1. / 64.)
    }
    /// A blade from `a` to `e`, broadest in between, folded along its middle and hanging by `beugt`.
    pub fn halm(&mut self, teil: usize, a: Vector3, e: Vector3, breit: f32, beugt: f32, c: [f32; 3]) {
        let weg = e - a;
        let quer = Vector3::new(weg.z, 0., -weg.x);
        let quer = if quer.length() < 0.01 { Vector3::RIGHT } else { quer.normalized() } * breit;
        let m = a + weg * 0.55 + Vector3::UP * beugt;
        let normal = (Vector3::UP * 0.8 + weg.normalized() * 0.4).normalized();
        let [dunkel, hell] = [0.72, 1.1].map(|k| self.ton(c.map(|x| x * k), teil));
        let p = [(a, dunkel, 0.), (m, hell, 1.), (e, hell, 0.), (m, hell, -1.)]
            .map(|(p, c, s)| self.n.punkt(p + quer * s, (normal + quer.normalized() * s * 0.5).normalized(), c, GLATT));
        self.n.viereck(p[0], p[1], p[2], p[3]);
    }
    /// A ball that always faces the eye.
    pub fn kugel(&mut self, teil: usize, m: Vector3, r: f32, c: [f32; 3]) {
        let c = self.ton(c, teil);
        let k = [(-1., 1.), (1., 1.), (1., -1.), (-1., -1.)].map(|(x, y)| self.n.ecke(m, Vector3::UP, c, Vector2::new(x - 4., y), Vector2::new(x, y) * r));
        self.n.viereck(k[0], k[1], k[2], k[3]);
    }
    /// A card from a sheet of its own that faces the eye: for each corner its place there and in metres around `m`.
    pub fn karte(&mut self, teil: usize, m: Vector3, normal: Vector3, ecken: [(Vector2, Vector2); 4], c: [f32; 3]) {
        let (c, normal) = (self.ton(c, teil), normal.normalized());
        let k = ecken.map(|(uv, e)| self.n.ecke(m, normal, c, uv, e));
        self.n.viereck(k[0], k[1], k[2], k[3]);
    }
    fn laub(&mut self, m: Vector3, normal: Vector3, gross: f32, c: [f32; 3]) {
        let (roll, c) = (self.z.zwischen(-0.9, 0.9), self.ton(c, 0));
        busch(&mut self.n, feld::BUSCH, m, normal.normalized(), gross, roll, c);
    }
    /// An open flower: a dish of petals around its eye.
    fn bluete(&mut self, teil: usize, m: Vector3, neigt: Vector3, r: f32, blatt: [f32; 3], auge: [f32; 3]) {
        let oben = (Vector3::UP + neigt).normalized();
        let x = oben.cross(Vector3::BACK).normalized();
        let y = oben.cross(x);
        let [rand, innen, auge] = [(blatt, 1.), (blatt, 0.7), (auge, 1.)].map(|(c, k)| self.ton(c.map(|x| x * k), teil));
        let mitte = self.n.punkt(m, oben, innen, GLATT);
        let kranz = (0..12).map(|i| {
            let (s, c) = (i as f32 * TAU / 12.).sin_cos();
            let r = if i % 2 == 0 { r } else { r * 0.84 };
            self.n.punkt(m + (x * s + y * c) * r + oben * r * 0.18, oben, rand, GLATT)
        });
        let kranz: Vec<i32> = kranz.collect();
        for i in 0..12 {
            self.n.dreieck(mitte, kranz[i], kranz[(i + 1) % 12]);
        }
        let e = [0, 1, 2, 3].map(|i| {
            let (s, c) = (i as f32 * TAU / 4.).sin_cos();
            self.n.punkt(m + (x * s + y * c) * r * 0.3 + oben * r * 0.2, oben, auge, GLATT)
        });
        self.n.viereck(e[0], e[1], e[2], e[3]);
    }
}
/// Peas up a dead bough, breast high.
fn erbse(p: &mut Pflanze, nah: bool) {
    let y = Vector3::UP;
    let holz = [0.20, 0.135, 0.085];
    for k in 0..if nah { 2 } else { 1 } {
        p.halm(1, y * -0.05, y * 1.5 + radial(k as f32 * 1.6) * 0.03, if nah { 0.018 } else { 0.03 }, 0., holz);
    }
    for i in 0..if nah { 9 } else { 3 } {
        let (t, d) = (i as f32 / 9., radial(i as f32 * 2.4));
        let a = y * (0.25 + 1.05 * t);
        p.halm(1, a, a + d * (0.30 - 0.14 * t) + y * 0.24, 0.011, 0., holz);
    }
    let n = if nah { 17 } else { 5 };
    for i in 0..n {
        let t = (i as f32 + 0.3) / n as f32;
        let d = radial(i as f32 * 2.4 + 0.5);
        let gross = if nah { 0.34 - 0.12 * t } else { 0.56 - 0.18 * t };
        let hell = p.z.zwischen(0.8, 1.15);
        p.laub(y * (0.12 + 1.28 * t) + d * (0.15 - 0.07 * t), y * 0.8 + d, gross, [0.085 * hell, 0.165 * hell, 0.055 * hell]);
    }
    for i in 0..if nah { 11 } else { 4 } {
        let (t, d) = (i as f32 / 11., radial(i as f32 * 2.4 + 1.7));
        let m = y * (0.35 + 0.95 * if nah { t } else { t * 2.8 }) + d * (0.22 - 0.09 * t);
        if !nah {
            p.kugel(2, m, 0.04, [0.80, 0.74, 0.74]);
        } else {
            // Two wings upright and a small keel under them.
            let quer = Vector3::new(d.z, 0., -d.x) * 0.012;
            p.halm(2, m - quer, m - quer * 2.4 + y * 0.045, 0.019, 0., [0.88, 0.84, 0.82]);
            p.halm(2, m + quer, m + quer * 2.4 + y * 0.045, 0.019, 0., [0.88, 0.84, 0.82]);
            p.halm(2, m, m + d * 0.028 - y * 0.004, 0.011, 0., [0.80, 0.52, 0.60]);
            p.halm(3, m, m - y * 0.12 + d * 0.02, 0.016, 0., [0.20, 0.34, 0.075]);
        }
    }
}
fn blumen(p: &mut Pflanze, nah: bool) {
    let y = Vector3::UP;
    for i in 0..if nah { 14 } else { 5 } {
        let d = radial(i as f32 * 2.4);
        let e = d * p.z.zwischen(0.13, 0.25) + y * p.z.zwischen(0.10, 0.26);
        p.halm(0, d * 0.03, e, if nah { 0.030 } else { 0.065 }, 0.04, [0.085, 0.165, 0.040]);
    }
    // Which of the three, how many, how high, how big, petals, eye.
    type Flor = (usize, usize, f32, f32, [f32; 3], [f32; 3]);
    let flor: [Flor; 4] = [
        (1, 5, 0.42, 0.050, [0.24, 0.10, 0.48], [0.75, 0.62, 0.55]),
        (2, 5, 0.34, 0.058, [0.90, 0.30, 0.025], [0.25, 0.08, 0.02]),
        (2, 4, 0.45, 0.052, [0.86, 0.84, 0.78], [0.80, 0.48, 0.03]),
        (3, 5, 0.52, 0.044, [0.085, 0.15, 0.72], [0.12, 0.05, 0.30]),
    ];
    for (k, (teil, zahl, hoch, r, blatt, auge)) in flor.into_iter().enumerate() {
        for i in 0..if nah { zahl } else { 2 } {
            let d = radial(i as f32 * 2.4 + k as f32 * 1.9);
            let m = d * p.z.zwischen(0.05, 0.27) + y * hoch * p.z.zwischen(0.8, 1.15);
            if nah {
                p.halm(teil, d * 0.04, m, 0.006, 0., [0.10, 0.18, 0.05]);
                p.bluete(teil, m, d * 0.5, r, blatt, auge);
            } else {
                p.kugel(teil, m, r * 1.35, blatt);
            }
        }
    }
}
/// A grey cushion all year, blue in high summer.
fn lavendel(p: &mut Pflanze, nah: bool) {
    let y = Vector3::UP;
    for i in 0..if nah { 26 } else { 7 } {
        let (t, d) = (i as f32 / 26., radial(i as f32 * 2.4));
        let e = d * p.z.zwischen(0.14, 0.27) + y * p.z.zwischen(0.14, 0.25);
        p.halm(0, d * 0.05, e, if nah { 0.013 } else { 0.05 }, 0.02 + 0.02 * t, [0.135, 0.175, 0.115]);
    }
    for i in 0..if nah { 18 } else { 6 } {
        let d = radial(i as f32 * 2.4 + 0.7);
        let e = d * p.z.zwischen(0.05, 0.31) + y * p.z.zwischen(0.34, 0.46);
        if nah {
            p.halm(1, d * 0.05 + y * 0.12, e, 0.005, 0., [0.13, 0.19, 0.09]);
        }
        let hell = p.z.zwischen(0.8, 1.25);
        p.halm(1, e - y * 0.03, e + d * 0.02 + y * 0.10, if nah { 0.016 } else { 0.035 }, 0., [0.20 * hell, 0.11 * hell, 0.44 * hell]);
    }
}
/// White below, blue green above, and a fan of blades that hang over.
fn lauch(p: &mut Pflanze, nah: bool) {
    let y = Vector3::UP;
    if nah {
        p.halm(0, y * -0.02, y * 0.24, 0.022, 0., [0.34, 0.38, 0.24]);
    }
    for i in 0..if nah { 8 } else { 4 } {
        let t = i as f32 / if nah { 8. } else { 4. };
        // All in one plane, right and left of each other, nearly.
        let d = radial(if i % 2 == 0 { 0. } else { TAU * 0.5 } + p.z.zwischen(-0.45, 0.45));
        let a = y * (0.10 + 0.12 * t);
        let m = a + d * (0.15 - 0.08 * t) + y * (0.20 + 0.12 * t);
        let breit = if nah { 0.022 } else { 0.04 };
        p.halm(0, a, m, breit, 0., [0.097, 0.162, 0.080]);
        p.halm(0, m - (m - a) * 0.35, m + d * 0.17 + y * (0.02 - 0.10 * (1. - t)), breit * 0.9, 0.03, [0.112, 0.182, 0.095]);
    }
}
/// What paints these kinds, each piece in its time.
pub fn rankenstoff(boden: &Boden, sorten: &[Sorte]) -> Gd<ShaderMaterial> {
    let mut m = stoff("ranke", &["blatt"]);
    boden.binde(&mut m);
    let zeiten: Vec<Vector4> = sorten.iter().flat_map(|s| s.zeiten).map(|[a, b, c, d]| Vector4::new(a, b, c, d)).collect();
    m.set_shader_parameter("zeiten", &PackedVector4Array::from(zeiten).to_variant());
    m
}
/// What stands at this place of the bed.
fn sorte(b: &Bau, i: usize) -> usize {
    REIHEN[b.saat as usize % 5][i / 10]
}
fn pflanzen(b: &Bau) -> Vec<[f32; 2]> {
    let mut z = Zufall(0xfeba30143172 ^ b.saat);
    let mut v = vec![];
    // Along the rows, the way somebody digs.
    for i in -2..=2 {
        for j in 0..10 {
            let j = if i % 2 == 0 { j } else { 9 - j };
            let q = b.garten([0., 0.]);
            let (s, c) = b.dreh.sin_cos();
            let (x, y) = (i as f32 * REIHE + z.zwischen(-0.04, 0.04), (j as f32 - 4.5) * 0.60 + z.zwischen(-0.07, 0.07));
            v.push([q[0] + x * c + y * s, q[1] - x * s + y * c]);
        }
    }
    v
}
/// One net and what it is planted with: from where to where it shows, and the kinds. Only what grows in this garden gets one.
fn stufen(b: &Bau) -> Vec<(usize, f32, f32, Range<usize>)> {
    let reihen = REIHEN[b.saat as usize % 5];
    let mut v = vec![(0, 0., NAH, KOHL..KOHL + 1), (1, NAH, FERN, KOHL..KOHL + 1), (2, NAH, FERN, 0..SORTEN.len())];
    v.extend((0..SORTEN.len()).filter(|s| reihen.contains(s)).map(|s| (3 + s, 0., NAH, s..s + 1)));
    v
}
fn puffer(b: &Bau, land: &Land, mitte: Vector3, was: &Range<usize>) -> PackedFloat32Array {
    let mut z = Zufall(0x7b ^ b.saat);
    let orte = pflanzen(b);
    // Nobody plants where the bees stand, nor over the roots of a tree that was there before the house.
    let mut besetzt: Vec<([f32; 2], f32)> = land.baeume.iter().filter(|t| b.im_garten(t.ort, 0.6)).map(|t| (t.ort, 0.35 + t.dicke())).collect();
    besetzt.extend(b.bienenbank().map(|k| (k, 0.75)));
    let mut daten = Vec::new();
    for (i, p) in orte.iter().enumerate() {
        let o = ort(land, *p) - mitte;
        let k = Basis::from_axis_angle(Vector3::UP, z.zahl() * TAU);
        let (a, c) = (z.zahl(), z.zahl());
        let s = sorte(b, i);
        if !was.contains(&s) || besetzt.iter().any(|&(o, weit)| regeln::abstand(o, *p) < weit) {
            continue;
        }
        for j in 0..3 {
            daten.extend(k.rows[j].to_array());
            daten.push(o.to_array()[j]);
        }
        daten.extend([(i as f32 + 0.5) / orte.len() as f32, a, c, s as f32]);
    }
    PackedFloat32Array::from(daten.as_slice())
}
/// How big the cabbages are, how many are cut, how much is dug, and how far the rest is for this time of the year.
fn soll(w: &Welt, b: &Bau) -> Vector4 {
    let gegraben = w.beet(b);
    // A young bed is behind: 0.13 is what a day adds, up to the harvest.
    let soviel = |im: u32| (0.13 * (im.min(KOHLTAG - 1) + 1) as f32).min(1.);
    let da = if w.im_jahr() < WINTER { (b.wuchs / soviel(w.im_jahr())).clamp(0., 1.) } else { 1. };
    // Seedlings go into the ground on the first of April.
    let april = soviel(JE_MONAT);
    let gross = 0.18 + 0.82 * ((b.wuchs - april) / (1. - april)).max(0.);
    let (hoch, weg) = match w.jahreszeit() {
        0 if w.im_jahr() < JE_MONAT => (0., 0.),
        // The ten loads of a full bed go one by one.
        2 if b.wuchs > 0.05 => (gross, 1. - (b.reif as f32 / (10. * b.wuchs + 0.3).floor().max(1.)).min(1.)),
        2 | 3 => (0., 1.),
        _ => (gross, 0.),
    };
    if gegraben > 0.98 { Vector4::new(hoch, weg, gegraben, da) } else { Vector4::new(0., weg, gegraben, 0.) }
}
impl Beete {
    pub fn neu(eltern: &mut Gd<Node3D>, boden: &Boden) -> Self {
        let mut m = stoff("kohl", &["blatt", "erde", "wiese"]);
        boden.binde(&mut m);
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Beete");
        eltern.add_child(&wurzel);
        let r = rankenstoff(boden, &SORTEN);
        let mut formen = vec![kohl().fertig(&m), kohl_fern().fertig(&m), Pflanze::netz(&SORTEN, 0..SORTEN.len(), false).fertig(&r)];
        formen.extend((0..SORTEN.len()).map(|s| Pflanze::netz(&SORTEN, s..s + 1, true).fertig(&r)));
        Self { wurzel, formen, biene: biene().fertig(&stoff("biene", &[])), alle: vec![], offen: 0., zeit: f64::MIN }
    }
    fn neues(&mut self, b: &Bau, land: &Land, ist: Vector4) -> Beet {
        let mitte = ort(land, b.garten([0., 0.]));
        let (mut knoten, mut sorten) = (vec![], vec![]);
        for (form, von, bis, was) in stufen(b) {
            let (m, mut k) = gruppe(&self.formen[form], &puffer(b, land, mitte, &was));
            k.set_position(mitte);
            k.set_visibility_range_begin(von);
            k.set_visibility_range_end(bis);
            k.set_instance_shader_parameter("stand", &ist.to_variant());
            self.wurzel.add_child(&k);
            knoten.push(k);
            sorten.push((m, was));
        }
        let kacheln = pflanzen(b).iter().filter_map(|p| Gegend::von(land).kachel(*p)).collect();
        Beet { id: b.id, ort: b.ort, knoten, sorten, ist, kacheln, volk: None, bauten: 0 }
    }
    /// The bees of this garden: each has its flower among those of the bed, and all the same hole in the straw.
    fn schwarm(&mut self, b: &Bau, w: &Welt) -> Option<Volk> {
        let korb = b.bienenbank().filter(|k| w.hof(b).iter().any(|s| s.was == Zeug::Bienenkorb && regeln::abstand(s.ort, *k) < 0.1))?;
        let (s, c) = b.dreh.sin_cos();
        let mitte = ort(&w.land, korb);
        let mut z = Zufall(b.saat ^ 0xb1e7e);
        let orte = pflanzen(b);
        let ziele: Vec<_> = (0..orte.len()).filter(|&i| [BLUMEN, LAVENDEL, ERBSE].contains(&sorte(b, i))).collect();
        let mut daten = vec![];
        for i in 0..VOLK {
            // Every third flies off over the fence.
            let p = if i % 3 == 2 { b.garten([z.zwischen(-1.6, 1.6), z.zwischen(-1.2, 1.2)]) } else { orte[ziele[z.unter(ziele.len())]] };
            let o = ort(&w.land, p) - mitte + Vector3::UP * if i % 3 == 2 { z.zwischen(1.6, 3.4) } else { z.zwischen(0.38, 0.62) };
            daten.extend([1., 0., 0., o.x, 0., 1., 0., o.y, 0., 0., 1., o.z, i as f32 / VOLK as f32, z.zahl(), z.zahl(), z.zahl()]);
        }
        let (_, mut k) = gruppe(&self.biene, &PackedFloat32Array::from(daten.as_slice()));
        k.set_position(mitte);
        k.set_visibility_range_end(BIENEN);
        let [x, y, t] = FLUGLOCH;
        k.set_instance_shader_parameter("loch", &Vector3::new(x * c + t * s, y, -x * s + t * c).to_variant());
        k.set_visible(false);
        self.wurzel.add_child(&k);
        Some(Volk { knoten: k, wach: 0. })
    }
    pub fn sofort(&mut self) {
        self.alle.drain(..).for_each(|mut x| {
            x.knoten.iter_mut().for_each(|k| k.queue_free());
            x.volk.into_iter().for_each(|mut v| v.knoten.queue_free());
        });
    }
    /// `wind`: how hard it blows.
    pub fn zeige(&mut self, w: &Welt, ebnen: Option<&Aenderung>, wind: f32, dt: f32) {
        let anfang = self.alle.is_empty();
        // Nothing here grows so fast that it needs every picture.
        self.offen += dt;
        if self.offen < 0.05 && !anfang && ebnen.is_none() {
            return;
        }
        let mut dt = std::mem::take(&mut self.offen);
        // Another day all at once: then the beds are as they are on it.
        if (w.zeit - std::mem::replace(&mut self.zeit, w.zeit)).abs() > 60. {
            dt = 1e3;
        }
        for b in &w.bauten {
            if w.beet(b) > 0. && !self.alle.iter().any(|x| x.id == b.id) {
                let ziel = soll(w, b);
                let x = self.neues(b, &w.land, if anfang { ziel } else { Vector4::ZERO });
                self.alle.push(x);
            }
        }
        // They stay at home in the rain, in the dark, in the cold and in a storm.
        let fliegt = if wind < 1.5 && Natur::Biene.da(w.himmel(), w.uhr()) { 1. } else { 0. };
        let mut alle = std::mem::take(&mut self.alle);
        alle.retain_mut(|x| {
            let b = w.bau(x.id).filter(|b| b.ort == x.ort);
            if let Some(b) = b.filter(|_| ebnen.is_some_and(|a| !a.kacheln.is_disjoint(&x.kacheln))) {
                let mitte = x.knoten[0].get_position();
                x.sorten.iter_mut().for_each(|(m, was)| m.set_buffer(&puffer(b, &w.land, mitte, was)));
            }
            let ziel = b.map_or(Vector4::ZERO, |b| soll(w, b));
            let alt = x.ist;
            let auf = |a: f32, b: f32| if b < a { naeher(a, b, 0.3, 0.4, dt) } else { waechst(a, b, dt) };
            x.ist = Vector4::new(auf(alt.x, ziel.x), naeher(alt.y, ziel.y, 0.03, 0.4, dt), naeher(alt.z, ziel.z, 0.12, 0.4, dt), auf(alt.w, ziel.w));
            if x.ist != alt {
                x.knoten.iter_mut().for_each(|k| k.set_instance_shader_parameter("stand", &x.ist.to_variant()));
            }
            let bleibt = x.ist.z > 0.001 || ziel.z > 0.;
            // Whether the hive still stands is worth asking only after somebody has built.
            if x.bauten != w.bauten.len() || !bleibt {
                x.bauten = w.bauten.len();
                x.volk.take().into_iter().for_each(|mut v| v.knoten.queue_free());
                x.volk = b.filter(|_| bleibt).and_then(|b| self.schwarm(b, w));
            }
            if let Some(v) = x.volk.as_mut().filter(|v| v.wach != fliegt) {
                v.wach = (v.wach + (fliegt - v.wach).clamp(-dt / 12., dt / 12.)).clamp(0., 1.);
                v.knoten.set_visible(v.wach > 0.);
                v.knoten.set_instance_shader_parameter("wach", &v.wach.to_variant());
            }
            if !bleibt {
                x.knoten.iter_mut().for_each(|k| k.queue_free());
            }
            bleibt
        });
        self.alle = alle;
    }
}
fn gruppe(form: &Gd<ArrayMesh>, daten: &PackedFloat32Array) -> (Gd<MultiMesh>, Gd<MultiMeshInstance3D>) {
    let mut m = MultiMesh::new_gd();
    m.set_transform_format(TransformFormat::TRANSFORM_3D);
    m.set_use_custom_data(true);
    m.set_mesh(form);
    m.set_instance_count(daten.len() as i32 / 16);
    m.set_buffer(daten);
    let mut k = MultiMeshInstance3D::new_alloc();
    k.set_multimesh(&m);
    k.set_cast_shadows_setting(Wurf::OFF);
    (m, k)
}
/// One card, biene.gdshader paints it and lets it fly.
fn biene() -> Netz {
    let mut n = Netz::default();
    let k = [(-1., 1.), (1., 1.), (1., -1.), (-1., -1.)].map(|(x, y)| n.punkt(Vector3::ZERO, Vector3::UP, Color::WHITE, Vector2::new(x, y)));
    n.viereck(k[0], k[1], k[2], k[3]);
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn beete_bleiben_im_garten_und_bezahlbar() {
        let mut w = Welt::neu(3);
        let id = w.stelle_hin(regeln::Art::Wohnhaus, [40., 10.], 0.7);
        let b = w.bau(id).unwrap();
        assert!(pflanzen(b).iter().all(|p| b.im_garten(*p, -0.2)));
        assert!(kohl().dreiecke() < 220 && kohl_fern().dreiecke() < 40, "{} {}", kohl().dreiecke(), kohl_fern().dreiecke());
        let nah = (0..SORTEN.len()).map(|s| Pflanze::netz(&SORTEN, s..s + 1, true).dreiecke()).max().unwrap();
        assert!(nah < 420 && Pflanze::netz(&SORTEN, 0..SORTEN.len(), false).dreiecke() < 160, "{nah} {}", Pflanze::netz(&SORTEN, 0..SORTEN.len(), false).dreiecke());
    }
    #[test]
    fn jeder_garten_hat_kohl_und_blueten_fuer_die_bienen() {
        for r in REIHEN {
            assert!(r.iter().filter(|s| **s == KOHL).count() > 1 && r.iter().any(|s| [ERBSE, BLUMEN, LAVENDEL].contains(s)));
            assert!(r.iter().all(|s| *s == KOHL || *s < SORTEN.len()));
        }
    }
}

impl Beete {
    pub(super) fn reihen(&self, w: &Welt, nah: impl Fn([f32; 2], f32) -> bool, mut zeig: impl FnMut(Transform3D, Option<&'static str>)) {
        for x in self.alle.iter().filter(|x| nah(x.ort, 16.)) {
            let Some(b) = w.bau(x.id) else { continue };
            for i in 0..5 {
                if x.ist.z * 5. <= i as f32 {
                    continue;
                }
                let o = b.garten([(i as f32 - 2.) * REIHE / 3.6, 0.]);
                let art = match sorte(b, i * 10) {
                    KOHL if x.ist.x > 0. && x.ist.y < 1. => Some("Kohl"),
                    ERBSE if x.ist.w > 0. => Some("Erbsen"),
                    BLUMEN if x.ist.w > 0. => Some("Blumen"),
                    LAVENDEL if x.ist.w > 0. => Some("Lavendel"),
                    LAUCH if x.ist.w > 0. => Some("Lauch"),
                    _ => None,
                };
                zeig(Transform3D::new(Basis::from_axis_angle(Vector3::UP, b.dreh), ort(&w.land, o)), art);
            }
        }
    }
}
