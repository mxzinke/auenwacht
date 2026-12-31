//! Hands on a trunk that several raise at once: it moves under everybody's hands and lies at another height for each of them,
//! no clip can know that. This one lays both hands on it, after the clip and the feet.
use crate::formen::richtung;
use godot::classes::{ISkeletonModifier3D, Skeleton3D, SkeletonModifier3D};
use godot::prelude::*;

/// From the wrist to the middle of a closed hand.
const FAUST: f32 = 0.07;
#[derive(GodotClass)]
#[class(base=SkeletonModifier3D, init, internal)]
pub struct Greifer {
    base: Base<SkeletonModifier3D>,
    /// Upper arm, forearm and hand, left and right.
    arme: [[i32; 3]; 2],
    /// Foot of the trunk, which way it points, and how thick it is.
    pub stamm: (Vector3, Vector3, f32),
    /// How firmly they hold it: 0 not at all, 1 as they should.
    pub fest: f32,
    /// Grip on the ram in world space, and the same point in the palm of the hand.
    pub griffe: Option<[(Vector3, Vector3); 2]>,
}
impl Greifer {
    pub fn an(gestell: &mut Gd<Skeleton3D>) -> Gd<Self> {
        let mut g = Self::new_alloc();
        let art = gestell.get_bone_name(0).to_string();
        let art = art.split('_').next().unwrap_or_default().to_string();
        g.bind_mut().arme = ["l", "r"].map(|s| ["upperarm", "forearm", "hand"].map(|n| gestell.find_bone(&format!("{art}_{n}_{s}"))));
        gestell.add_child(&g);
        g
    }
}
#[godot_api]
impl ISkeletonModifier3D for Greifer {
    fn process_modification(&mut self) {
        let Some(mut g) = self.base().get_skeleton() else { return };
        if self.fest <= 0. && self.griffe.is_none() || self.arme.iter().flatten().any(|i| *i < 0) {
            return;
        }
        let welt = g.get_global_transform();
        let um = welt.affine_inverse();
        if let Some(griffe) = self.griffe {
            for (arm, (griff, hand)) in self.arme.into_iter().zip(griffe) {
                let basis = g.get_bone_global_pose(arm[2]).basis;
                let ziel = um * griff;
                // Leave the fingers curled around the rope as in the clip.
                beuge(&mut g, arm, ziel - basis * hand, None);
            }
            return;
        }
        let (fuss, weg, dick) = (um * self.stamm.0, richtung(um.basis * self.stamm.1, Vector3::UP), self.stamm.2);
        let schultern = self.arme.map(|a| g.get_bone_global_pose(a[0]).origin);
        let mitte = (schultern[0] + schultern[1]) * 0.5;
        // Beside the body: the near hand holds it there, the other one reaches ahead.
        let links = (fuss + weg * (mitte - fuss).dot(weg)).x > 0.;
        for (k, arm) in self.arme.iter().enumerate() {
            let t = (schultern[k] - fuss).dot(weg) - if (k == 0) == links { 0.02 } else { 0.3 };
            let p = fuss + weg * t;
            let quer = mitte - p;
            let quer = Vector3::new(quer.x, 0., quer.z);
            let her = richtung(quer, Vector3::BACK) - Vector3::UP * 0.75;
            let her = richtung(her - weg * her.dot(weg), Vector3::DOWN);
            let ziel = p + her * (dick + FAUST);
            let jetzt = g.get_bone_global_pose(arm[2]).origin;
            lege(&mut g, *arm, jetzt.lerp(ziel, self.fest), p);
        }
    }
}
/// Puts the wrist there. Upper arm and forearm keep their length, the elbow hangs down and out, the palm looks at `dort`.
pub(crate) fn lege(g: &mut Gd<Skeleton3D>, arm: [i32; 3], ziel: Vector3, dort: Vector3) {
    beuge(g, arm, ziel, Some(dort));
}
fn beuge(g: &mut Gd<Skeleton3D>, [ober, unter, hand]: [i32; 3], ziel: Vector3, dort: Option<Vector3>) {
    let [mut o, mut u, mut h] = [ober, unter, hand].map(|i| g.get_bone_global_pose(i));
    let (s, e, a) = (o.origin, u.origin, h.origin);
    let (l1, l2) = ((e - s).length(), (a - e).length());
    if l1 < 1e-3 || l2 < 1e-3 {
        return;
    }
    let v = ziel - s;
    let l = v.length().clamp((l1 - l2).abs() + 1e-3, (l1 + l2) * 0.995);
    let v = richtung(v, Vector3::BACK);
    // A fixed grip on the ram can be a few centimetres beyond reach down the slope.
    // Bring the shoulder along, leaving both arm bones their original length.
    let s = if dort.is_none() { s + v * ((ziel - s).length() - l).clamp(-0.15, 0.15) } else { s };
    let pol = Vector3::new(0.55 * s.x.signum(), -1., -0.25);
    let pol = richtung(pol - v * pol.dot(v), Vector3::DOWN);
    let c = ((l1 * l1 - l2 * l2 + l * l) / (2. * l)).clamp(-l1, l1);
    let e2 = s + v * c + pol * (l1 * l1 - c * c).max(0.).sqrt();
    let a2 = s + v * l;
    let dreh = |a: Vector3, b: Vector3| Basis::from_quaternion(Quaternion::from_rotation_arc(richtung(a, Vector3::DOWN), richtung(b, Vector3::DOWN)));
    o.basis = dreh(e - o.origin, e2 - s) * o.basis;
    o.origin = s;
    u.basis = dreh(a - e, a2 - e2) * u.basis;
    if let Some(dort) = dort {
        h.basis = dreh(a - e, (a2 - e2) * 0.5 + (dort - a2)) * h.basis;
    }
    (u.origin, h.origin) = (e2, a2);
    for (i, t) in [(ober, o), (unter, u), (hand, h)] {
        g.set_bone_global_pose(i, t);
    }
}
