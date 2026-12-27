//! What work and fights leave lying about: chips round the foot of a tree, splinters before a gate. Small wedges, all in one draw.
//! Another kind: a line in `RESTE`, named after the blow (`Schlag::was`).
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{MultiMesh, MultiMeshInstance3D, PrismMesh, StandardMaterial3D, base_material_3d as stoff};
use godot::prelude::*;
use landschaft::Wetter;
use regeln::Welt;

struct Rest {
    was: &'static str,
    farbe: [f32; 3],
    /// Metres along and across.
    lang: (f32, f32),
    breit: f32,
    /// How many each time, how far before whoever strikes, and how far they fly from there.
    zahl: usize,
    vor: f32,
    weit: f32,
}
const RESTE: [Rest; 4] = [
    Rest { was: "axt", farbe: [0.88, 0.76, 0.56], lang: (0.06, 0.15), breit: 0.06, zahl: 9, vor: 0.75, weit: 0.85 },
    Rest { was: "spalten", farbe: [0.88, 0.76, 0.56], lang: (0.05, 0.13), breit: 0.03, zahl: 4, vor: 1.05, weit: 0.8 },
    Rest { was: "schild_holz", farbe: [0.42, 0.28, 0.15], lang: (0.05, 0.12), breit: 0.03, zahl: 1, vor: 0.5, weit: 0.8 },
    Rest { was: "torstoss", farbe: [0.62, 0.42, 0.24], lang: (0.08, 0.26), breit: 0.035, zahl: 5, vor: -0.6, weit: 1.3 },
];
const ZAHL: usize = 1000;
/// Seconds until they have sunk into the grass, and under falling snow.
const LIEGT: [f32; 2] = [1100., 90.];

pub struct Spaene {
    alle: Gd<MultiMesh>,
    /// Where each lies and how much of its time is left.
    da: Vec<(Transform3D, f32)>,
    naechster: usize,
    /// The next one looked after.
    dran: usize,
    los: u32,
}
impl Spaene {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut m = StandardMaterial3D::new_gd();
        m.set_flag(stoff::Flags::ALBEDO_FROM_VERTEX_COLOR, true);
        m.set_flag(stoff::Flags::SRGB_VERTEX_COLOR, true);
        m.set_roughness(0.9);
        let mut keil = PrismMesh::new_gd();
        keil.set_left_to_right(0.25);
        keil.set_material(&m);
        let mut alle = MultiMesh::new_gd();
        alle.set_transform_format(TransformFormat::TRANSFORM_3D);
        alle.set_use_colors(true);
        alle.set_mesh(&keil);
        alle.set_instance_count(ZAHL as i32);
        alle.set_visible_instance_count(0);
        let mut k = MultiMeshInstance3D::new_alloc();
        k.set_multimesh(&alle);
        alle.set_custom_aabb(Aabb::new(Vector3::splat(-142.), Vector3::splat(284.)));
        k.set_custom_aabb(Aabb::new(Vector3::splat(-142.), Vector3::splat(284.)));
        k.set_cast_shadows_setting(Wurf::OFF);
        eltern.add_child(&k);
        Self { alle, da: vec![], naechster: 0, dran: 0, los: 77 }
    }
    fn z(&mut self, von: f32, bis: f32) -> f32 {
        self.los = self.los.wrapping_mul(1664525).wrapping_add(1013904223);
        von + (bis - von) * (self.los >> 8) as f32 / (1u32 << 24) as f32
    }
    pub fn fallen(&mut self, welt: &Welt, was: &str, ort: Vector3, blick: f32) {
        let Some(r) = RESTE.iter().find(|r| r.was == was) else { return };
        for _ in 0..r.zahl {
            let (w, d) = (self.z(0., 6.28), r.weit * self.z(0., 1.).sqrt());
            let o = [ort.x + r.vor * blick.sin() + d * w.sin(), ort.z + r.vor * blick.cos() + d * w.cos()];
            if welt.boden_hoehe(o) < 0.03 || welt.land.im_bach(o) {
                continue;
            }
            let mut t = crate::fleck::liegt(welt, o, self.z(0., 6.28), 0.3);
            // On its broad side, one end a little up.
            let kippt = Basis::from_axis_angle(Vector3::RIGHT, std::f32::consts::FRAC_PI_2 + self.z(-0.25, 0.25));
            let gross = Vector3::new(r.breit * self.z(0.7, 1.4), self.z(r.lang.0, r.lang.1), 0.014);
            t.basis = t.basis * kippt * Basis::from_scale(gross);
            t.origin.y += 0.012;
            let i = self.naechster % ZAHL;
            let hell = self.z(0.75, 1.15);
            self.alle.set_instance_transform(i as i32, t);
            self.alle.set_instance_color(i as i32, Color::from_rgb(r.farbe[0] * hell, r.farbe[1] * hell, r.farbe[2] * hell));
            if i < self.da.len() {
                self.da[i] = (t, 1.)
            } else {
                self.da.push((t, 1.))
            }
            self.naechster = i + 1;
            self.alle.set_visible_instance_count(self.da.len() as i32);
        }
    }
    /// A few of them each time: nobody sees them sink.
    pub fn zeige(&mut self, wetter: Wetter, fallend: f32, dt: f32) {
        const JE: usize = 12;
        let n = self.da.len();
        if n == 0 || dt <= 0. {
            return;
        }
        let zehrt = if wetter.schnee > 0.3 { 1. / LIEGT[0] + fallend.min(1.) / LIEGT[1] } else { 1. / LIEGT[0] } * dt * n as f32 / JE.min(n) as f32;
        for _ in 0..JE.min(n) {
            self.dran = (self.dran + 1) % n;
            let (t, rest) = &mut self.da[self.dran];
            let war = *rest;
            *rest -= zehrt;
            if war > 0. && *rest < 0.15 {
                let mut tief = *t;
                tief.origin.y -= 0.05 * (1. - rest.max(0.) / 0.15);
                self.alle.set_instance_transform(self.dran as i32, tief);
            }
        }
        if self.da.iter().all(|d| d.1 <= 0.) {
            self.da.clear();
            (self.naechster, self.dran) = (0, 0);
            self.alle.set_visible_instance_count(0);
        }
    }
}
