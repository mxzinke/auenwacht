//! What lies under the fruit trees: petals in April and May, windfalls in autumn. Only near the eye, and only in their season.
use crate::{
    beet::{Pflanze, Sorte, rankenstoff},
    boden::Boden,
    wald::{ort, pflanzung},
};
use godot::{
    classes::{ArrayMesh, MultiMesh, multi_mesh::TransformFormat},
    prelude::*,
};
use regeln::{Land, Ort, Zufall, kalender::gang};
use std::f32::consts::TAU;

const WEIT: f32 = 46.;
const LIEGT: [Sorte; 2] = [
    Sorte { form: blaetter, zeiten: [[1.9, 2.4, 2.9, 3.5], [1.9, 2.4, 2.9, 3.5], [50.; 4], [50.; 4]] },
    Sorte { form: apfel, zeiten: [[50.; 4], [7.4, 8.8, 10.6, 11.8], [50.; 4], [50.; 4]] },
];
/// How many to a tree: handfuls of petals, apples.
const ZAHL: [usize; 2] = [11, 8];
pub struct Streuobst {
    formen: [Gd<ArrayMesh>; 2],
    satz: Gd<MultiMesh>,
    mitte: Vector3,
    was: Option<usize>,
    baeume: usize,
}
fn blaetter(p: &mut Pflanze, _: bool) {
    for i in 0..16 {
        let d = Vector3::new((i as f32 * 2.4).sin(), 0., (i as f32 * 2.4).cos());
        let m = d * 0.42 * (i as f32 / 16.).sqrt() + Vector3::UP * p.z.zwischen(0.03, 0.15);
        let hin = Vector3::new(p.z.zwischen(-1., 1.), p.z.zwischen(-0.2, 0.3), p.z.zwischen(-1., 1.)) * 0.03;
        p.halm(1, m - hin, m + hin, 0.016, 0., [0.86, 0.72, 0.72]);
    }
}
fn apfel(p: &mut Pflanze, _: bool) {
    p.kugel(1, Vector3::UP * 0.045, 0.046, [0.42, 0.065, 0.03]);
}
impl Streuobst {
    pub fn neu(eltern: &mut Gd<Node3D>, boden: &Boden) -> Self {
        let stoff = rankenstoff(boden, &LIEGT);
        let formen = [0, 1].map(|i| Pflanze::netz(&LIEGT, i..i + 1, true).fertig(&stoff));
        let (mut satz, mut knoten) = pflanzung(eltern, &formen[0], Vector3::ZERO, 0, false, 0.);
        satz.set_transform_format(TransformFormat::TRANSFORM_3D);
        satz.set_use_custom_data(true);
        knoten.set_custom_aabb(Aabb::new(Vector3::splat(-900.), Vector3::splat(1800.)));
        Self { formen, satz, mitte: Vector3::splat(1000.), was: None, baeume: 0 }
    }
    /// `baeume`: the grown ones, see `Obst::grosse`.
    pub fn zeige(&mut self, land: &Land, zeit: f64, auge: Vector3, baeume: &[(u32, Ort)]) {
        let tag = gang(zeit) * 16.;
        let was = LIEGT.iter().position(|s| (s.zeiten[1][0] - 0.3..s.zeiten[1][3] + 0.3).contains(&tag));
        if was == self.was && baeume.len() == self.baeume && (was.is_none() || self.mitte.distance_squared_to(auge) < 25.) {
            return;
        }
        (self.was, self.baeume, self.mitte) = (was, baeume.len(), auge);
        let mut daten = vec![];
        if let Some(i) = was {
            for (_, b) in baeume.iter().filter(|(_, b)| auge.distance_squared_to(ort(land, *b)) < WEIT * WEIT) {
                let mut z = Zufall(b[0].to_bits() as u64 ^ (b[1].to_bits() as u64) << 20);
                for k in 0..ZAHL[i] {
                    let (a, r) = (z.zahl() * TAU, 0.45 + 1.75 * z.zahl().sqrt());
                    let o = ort(land, [b[0] + a.sin() * r, b[1] + a.cos() * r]);
                    let (s, c) = (z.zahl() * TAU).sin_cos();
                    daten.extend([c, 0., s, o.x, 0., 1., 0., o.y, -s, 0., c, o.z, k as f32 / 100., z.zahl(), z.zahl(), i as f32]);
                }
            }
            self.satz.set_mesh(&self.formen[i]);
        }
        self.satz.set_instance_count(daten.len() as i32 / 16);
        if !daten.is_empty() {
            self.satz.set_buffer(&PackedFloat32Array::from(daten.as_slice()));
        }
    }
}
