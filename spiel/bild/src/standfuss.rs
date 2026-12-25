//! Feet that stay where they were set down. The clip says when a foot is on the ground, this holds it there while the
//! body turns, stops or sets out, and takes a step of its own when the leg gets too far behind.
use godot::classes::{ISkeletonModifier3D, Skeleton3D, SkeletonModifier3D};
use godot::prelude::*;

/// Further away a foot gives up its place.
const WEIT: f32 = 0.17;
const SCHRITT: f32 = 0.26;
/// The same for whoever fights.
const FECHTWEIT: f32 = 0.36;
const FECHTSCHRITT: f32 = 0.19;

#[derive(Clone, Copy, PartialEq)]
enum Fuss {
    /// In the air, or far from anybody's eye.
    Frei,
    Steht(Vector3),
    /// Set down anew: from where, and since when.
    Setzt(Vector3, f32),
}
#[derive(GodotClass)]
#[class(base=SkeletonModifier3D, init, internal)]
pub struct Standfuss {
    base: Base<SkeletonModifier3D>,
    /// Thigh, calf, foot and toes, left and right.
    pub knochen: [[i32; 4]; 2],
    #[init(val = [Fuss::Frei; 2])]
    fuss: [Fuss; 2],
    /// What is still added to the clip.
    rest: [Vector3; 2],
    /// Feet belong to the ground in this posture.
    pub an: bool,
    /// In a gait the clip lifts the feet by itself.
    pub geht: bool,
    /// Lunging and giving way: longer steps, and quicker ones.
    pub ficht: bool,
    pub dt: f32,
    /// How low the toes get in what is being done now.
    #[init(val = [0.06; 2])]
    tief: [f32; 2],
    pub zehen: [Vector3; 2],
}
#[godot_api]
impl ISkeletonModifier3D for Standfuss {
    fn process_modification(&mut self) {
        let _p = landschaft::profil::teil("Füße");
        let Some(mut g) = self.base().get_skeleton() else { return };
        let dt = std::mem::take(&mut self.dt);
        let welt = g.get_global_transform();
        let (weit, schritt) = if self.ficht { (FECHTWEIT, FECHTSCHRITT) } else { (WEIT, SCHRITT) };
        let grund = g.get_parent().and_then(|p| p.try_cast::<Node3D>().ok()).map_or(welt.origin.y, |p| p.get_global_position().y);
        for k in 0..2 {
            let [.., zeh] = self.knochen[k];
            let clip = welt * g.get_bone_global_pose(zeh).origin;
            let hoch = clip.y - grund;
            if self.an {
                self.tief[k] = hoch.clamp(-0.05, self.tief[k] + 0.01 * dt);
            }
            let unten = self.an && hoch < self.tief[k] + if self.geht { 0.014 } else { 0.03 };
            let flach = |v: Vector3| Vector3::new(v.x, 0., v.z);
            let anderer = matches!(self.fuss[1 - k], Fuss::Setzt(..));
            let mut heben = 0.;
            match self.fuss[k] {
                Fuss::Frei if unten => self.fuss[k] = Fuss::Steht(clip + self.rest[k]),
                Fuss::Steht(_) if !unten => self.fuss[k] = Fuss::Frei,
                Fuss::Steht(o) if flach(o - clip).length() > 1. => (self.fuss[k], self.rest[k]) = (Fuss::Frei, Vector3::ZERO),
                Fuss::Steht(o) if !self.geht && !anderer && flach(o - clip).length() > 0.09 => self.fuss[k] = Fuss::Setzt(o, 0.),
                _ => {}
            }
            self.rest[k] = match self.fuss[k] {
                Fuss::Steht(o) => {
                    let d = flach(o - clip);
                    if d.length() > weit {
                        self.fuss[k] = Fuss::Steht(clip + d.normalized() * weit);
                    }
                    d.limit_length(Some(weit))
                }
                Fuss::Setzt(o, t) => {
                    let t = t + dt / schritt;
                    let s = t.min(1.);
                    heben = 0.055 * (s * std::f32::consts::PI).sin();
                    self.fuss[k] = if t >= 1. { Fuss::Steht(clip) } else { Fuss::Setzt(o, t) };
                    flach(o - clip).limit_length(Some(weit)) * (1. - s * s * (3. - 2. * s))
                }
                Fuss::Frei => self.rest[k] * (-9. * dt).exp(),
            };
            let d = self.rest[k] + Vector3::UP * heben;
            if d.length_squared() > 1e-6 {
                beuge(&mut g, self.knochen[k], welt.basis.inverse() * d);
            }
            // Where they really are: a leg may be too short for its place.
            self.zehen[k] = welt * g.get_bone_global_pose(zeh).origin;
        }
    }
}
/// Moves the ankle by d. Thigh and calf keep their length and the plane of the knee, the foot keeps its direction.
fn beuge(g: &mut Gd<Skeleton3D>, [ober, unter, fuss, _]: [i32; 4], d: Vector3) {
    let [mut o, mut u, mut f] = [ober, unter, fuss].map(|i| g.get_bone_global_pose(i));
    let (h, k, a) = (o.origin, u.origin, f.origin);
    let (l1, l2) = ((k - h).length(), (a - k).length());
    let mut ziel = a + d;
    let mut l = (ziel - h).length();
    // A leg does not get longer.
    let ganz = (l1 + l2) * 0.9995;
    if l > ganz {
        ziel = h + (ziel - h) * (ganz / l);
        l = ganz;
    }
    if l < 0.05 || l1 < 0.01 || l2 < 0.01 {
        return;
    }
    let v = (ziel - h) / l;
    let x = ((l1 * l1 - l2 * l2 + l * l) / (2. * l)).clamp(-l1, l1);
    let knie = (k - h) - v * (k - h).dot(v);
    let knie = if knie.length() > 1e-4 { knie.normalized() } else { return };
    let k2 = h + v * x + knie * (l1 * l1 - x * x).max(0.).sqrt();
    let dreh = |a: Vector3, b: Vector3| Basis::from_quaternion(Quaternion::from_rotation_arc(a.normalized(), b.normalized()));
    o.basis = dreh(k - h, k2 - h) * o.basis;
    u.basis = dreh(a - k, ziel - k2) * u.basis;
    u.origin = k2;
    f.origin = ziel;
    for (i, t) in [(ober, o), (unter, u), (fuss, f)] {
        g.set_bone_global_pose(i, t);
    }
}
