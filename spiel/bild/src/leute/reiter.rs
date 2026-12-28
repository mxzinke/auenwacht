//! The visitor from the neighbouring valley. The horse shares the messenger's
//! smoothed path. The four hooves take turns, the rider sits above the saddle.
use super::*;
use crate::formen::richtung;
use std::f32::consts::TAU;

pub(super) struct Pferd {
    rumpf: Gd<Node3D>,
    beine: [Gd<Node3D>; 4],
    weg: f32,
    schwung: f32,
}

const BRAUN: Color = Color::from_rgb(0.52, 0.275, 0.145);
const FELL: Color = Color::from_rgb(0.44, 0.21, 0.10);
const MAEHNE: Color = Color::from_rgb(0.15, 0.08, 0.045);
const LEDER: Color = Color::from_rgb(0.25, 0.12, 0.065);
const WEISS: Color = Color::from_rgb(0.87, 0.78, 0.62);
const SCHWARZ: Color = Color::from_rgb(0.07, 0.045, 0.034);
const SITZ: f32 = 0.63;

fn teil(an: &mut Gd<Node3D>, farbe: Color, ort: [f32; 3], mass: [f32; 3], neigung: f32) {
    let mut m = StandardMaterial3D::new_gd();
    m.set_albedo(farbe);
    m.set_roughness(0.92);
    let mut form = SphereMesh::new_gd();
    form.set_radial_segments(12);
    form.set_rings(7);
    form.set_material(&m);
    let mut k = MeshInstance3D::new_alloc();
    k.set_mesh(&form);
    k.set_transform(Transform3D::new(Basis::from_axis_angle(Vector3::RIGHT, neigung) * Basis::from_scale(Vector3::from_array(mass)), Vector3::from_array(ort)));
    an.add_child(&k);
}

impl Pferd {
    fn neu(f: &mut Figur) -> Self {
        let mut r = Node3D::new_alloc();
        f.knoten.add_child(&r);
        f.fuesse.set_active(false);
        let mut reiter = ImSattel::new_alloc();
        let art = f.gestell.get_bone_name(0).to_string();
        let art = art.split('_').next().unwrap_or_default();
        reiter.bind_mut().beine = ["l", "r"].map(|s| ["thigh", "calf", "foot"].map(|n| f.gestell.find_bone(&format!("{art}_{n}_{s}"))));
        reiter.bind_mut().arme = ["l", "r"].map(|s| ["upperarm", "forearm", "hand"].map(|n| f.gestell.find_bone(&format!("{art}_{n}_{s}"))));
        f.gestell.add_child(&reiter);
        teil(&mut r, BRAUN, [0., 1.05, 0.], [0.61, 0.68, 1.63], 0.);
        teil(&mut r, BRAUN, [0., 1.11, -0.56], [0.68, 0.7, 0.78], 0.);
        teil(&mut r, FELL, [0., 1.13, 0.53], [0.60, 0.75, 0.63], 0.);
        teil(&mut r, BRAUN, [0., 1.54, 0.71], [0.40, 1.14, 0.56], 0.46);
        teil(&mut r, MAEHNE, [0., 1.69, 0.57], [0.23, 1.04, 0.23], 0.56);
        teil(&mut r, BRAUN, [0., 1.91, 1.04], [0.36, 0.54, 0.39], -0.60);
        teil(&mut r, FELL, [0., 1.76, 1.19], [0.29, 0.60, 0.29], -0.69);
        teil(&mut r, LEDER, [0., 1.59, 1.34], [0.295, 0.23, 0.27], -0.68);
        teil(&mut r, WEISS, [0., 1.89, 1.27], [0.085, 0.42, 0.05], -0.64);
        teil(&mut r, MAEHNE, [0., 0.88, -1.], [0.19, 1.06, 0.24], 0.25);
        teil(&mut r, MAEHNE, [0., 1.24, -0.90], [0.20, 0.51, 0.26], 0.47);
        teil(&mut r, Color::from_rgb(0.18, 0.32, 0.43), [0., 1.24, -0.08], [0.74, 0.39, 0.91], 0.);
        teil(&mut r, LEDER, [0., 1.40, 0.], [0.60, 0.18, 0.69], 0.);
        for x in [-1., 1.] {
            teil(&mut r, BRAUN, [0.103 * x, 2.18, 0.93], [0.085, 0.26, 0.115], 0.12);
            teil(&mut r, SCHWARZ, [0.16 * x, 1.97, 1.13], [0.056, 0.062, 0.056], 0.);
            teil(&mut r, SCHWARZ, [0.104 * x, 1.61, 1.418], [0.048, 0.058, 0.045], 0.);
            teil(&mut r, LEDER, [0.144 * x, 1.82, 1.115], [0.039, 0.75, 0.045], -0.67);
            teil(&mut r, LEDER, [0.145 * x, 1.69, 0.78], [0.033, 1.11, 0.042], 1.64);
        }
        let beine = std::array::from_fn(|i| {
            let hinten = i >= 2;
            let mut bein = Node3D::new_alloc();
            bein.set_position(Vector3::new(if i % 2 == 0 { 0.177 } else { -0.177 }, 1.06, if hinten { -0.56 } else { 0.55 }));
            r.add_child(&bein);
            let d = if hinten { 0.048 } else { 0. };
            teil(&mut bein, FELL, [0., -0.16, d], [0.267, 0.67, 0.32], if hinten { -0.32 } else { 0. });
            teil(&mut bein, FELL, [0., -0.42, 0.], [0.142, 0.39, 0.16], d * 10.);
            teil(&mut bein, MAEHNE, [0., -0.69, -d], [0.104, 0.55, 0.12], -d * 3.);
            teil(&mut bein, WEISS, [0., -0.895, 0.], [0.114, 0.17, 0.13], -0.22);
            teil(&mut bein, SCHWARZ, [0., -0.997, 0.022], [0.15, 0.148, 0.20], -0.12);
            bein
        });
        Self { rumpf: r, beine, weg: 0., schwung: 0. }
    }
}
impl Figur {
    pub(super) fn reite(&mut self, p: &mut Vector3, dt: f32) {
        if self.pferd.is_none() {
            self.pferd = Some(Pferd::neu(self));
        }
        let r = self.pferd.as_mut().unwrap();
        r.weg += self.fahrt * dt;
        r.schwung += (self.fahrt.clamp(0., 1.) - r.schwung).clamp(-5. * dt, 5. * dt);
        let phase = r.weg * TAU / 2.1;
        p.y += SITZ + r.schwung * (2. * phase).cos() * 0.03;
        r.rumpf.set_position(Vector3::DOWN * SITZ);
        for (i, b) in r.beine.iter_mut().enumerate() {
            let winkel = phase + [0., 0.5, 0.58, 0.08][i] * TAU;
            b.set_rotation(Vector3::RIGHT * (winkel.sin() * 0.42 * r.schwung));
            let mut ort = b.get_position();
            ort.y = 1.06 + r.schwung * (0.105 * winkel.cos().max(0.) - 0.055 * winkel.sin().powi(2));
            b.set_position(ort);
        }
    }
}

/// Keep the thighs outside the saddle and the boots level in the stirrups.
#[derive(GodotClass)]
#[class(base=SkeletonModifier3D, init, internal)]
struct ImSattel {
    base: Base<SkeletonModifier3D>,
    beine: [[i32; 3]; 2],
    arme: [[i32; 3]; 2],
}
#[godot_api]
impl ISkeletonModifier3D for ImSattel {
    fn process_modification(&mut self) {
        let Some(mut g) = self.base().get_skeleton() else { return };
        for arm in self.arme {
            if arm.iter().all(|&k| k >= 0) {
                let x = g.get_bone_global_pose(arm[0]).origin.x.signum();
                let ziel = Vector3::new(x * 0.16, 1.10, 0.28);
                crate::greifen::lege(&mut g, arm, ziel, ziel + Vector3::new(0., -0.045, 0.08));
            }
        }
        for [o, u, f] in self.beine {
            if o.min(u).min(f) < 0 {
                continue;
            }
            let [mut oben, mut unten, mut fuss] = [o, u, f].map(|i| g.get_bone_global_pose(i));
            let x = oben.origin.x.signum();
            let knie = richtung(Vector3::new(x * 0.295, -0.18, 0.245), Vector3::DOWN);
            let schuh = richtung(Vector3::new(x * 0.02, -0.41, -0.13), Vector3::DOWN);
            let drehe = |v, z| Basis::from_quaternion(Quaternion::from_rotation_arc(richtung(v, Vector3::DOWN), z));
            let (a, b) = (unten.origin - oben.origin, fuss.origin - unten.origin);
            oben.basis = drehe(a, knie) * oben.basis;
            unten.basis = drehe(b, schuh) * unten.basis;
            unten.origin = oben.origin + knie * a.length();
            fuss.origin = unten.origin + schuh * b.length();
            for (i, t) in [(o, oben), (u, unten), (f, fuss)] {
                g.set_bone_global_pose(i, t);
            }
        }
    }
}
