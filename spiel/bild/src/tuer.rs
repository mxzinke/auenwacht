//! Up the steps, through the door and out again: nobody vanishes before a wall.
use crate::formen::{Stoffe, netz, sicht};
use crate::haeuser::Haus;
use godot::classes::base_material_3d::{Flags, ShadingMode};
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::*;
use godot::prelude::*;
use std::collections::HashSet;

const SCHRITT: f32 = 1.25;

/// Somebody between the foot of the steps and the dark behind the door.
pub struct Gang {
    /// The house, and which of its doors: nought in front, then the chambers on a gallery.
    pub haus: (u32, u8),
    raus: bool,
    /// Where to, the last first.
    weg: Vec<Vector3>,
    pub ort: Vector3,
    pub blick: f32,
    pub tempo: f32,
}
/// Foot of the steps, sill, and inside.
fn schwelle(h: &Haus) -> Option<[Vector3; 3]> {
    let (p, _, _) = h.plan.bau.blatt?;
    let [x, z] = h.plan.bau.tuer;
    let z = h.plan.bau.treppe.map_or(z.max(p[2] + 0.9), |t| t[1] + t[2] * 0.277 + 0.14);
    let mut fuss = h.lage * Vector3::new(x, 0., z);
    fuss.y = h.lage.origin.y - 0.04;
    Some([fuss, h.lage * Vector3::new(x, p[1], p[2] + 0.3), h.lage * Vector3::new(x, p[1], p[2] - 0.75)])
}
/// The same for the nearest chamber on the gallery of the guest house.
fn kammer(h: &Haus, ort: Vector3) -> Option<(u8, [Vector3; 3])> {
    use zimmerei::gasthof::{HOCH, KAMMERN, WAND, herzlicht, kammertuer};
    let x = (h.lage.affine_inverse() * ort).x;
    let k = (0..4).min_by(|&a, &b| (KAMMERN[a] - x).abs().total_cmp(&(KAMMERN[b] - x).abs()))?;
    Some((k as u8 + 1, [0.42, 0.2, -0.7].map(|z| h.lage * Vector3::new(KAMMERN[k], HOCH, WAND + z))))
}
/// The slope over the steps from the sill to the street, for what is carried over them.
pub fn rampe(h: &Haus, ort: regeln::Ort) -> Option<f32> {
    let (p, _, _) = h.plan.bau.blatt?;
    let o = h.lage.affine_inverse() * Vector3::new(ort[0], 0., ort[1]);
    let fuss = h.plan.bau.treppe.map_or(p[2] + 0.9, |t| t[1] + t[2] * 0.277 + 0.14);
    ((o.x - h.plan.bau.tuer[0]).abs() < 1.2 && (p[2] - 3.5..fuss).contains(&o.z)).then(|| h.lage.origin.y + p[1] * ((fuss - o.z) / (fuss - p[2] - 0.3)).clamp(0., 1.))
}
/// The handle of the nearest door.
pub fn klinke(haeuser: &crate::haeuser::Haeuser, ort: regeln::Ort) -> Option<Vector3> {
    let griffe = haeuser.alle.values().filter_map(|h| h.plan.bau.blatt.map(|(p, breit, hoch)| h.lage * Vector3::new(p[0] + breit * 0.5 - 0.12, p[1] + hoch * 0.5, p[2] + 0.14)));
    griffe.map(|k| (regeln::abstand([k.x, k.z], ort), k)).filter(|k| k.0 < 6.).min_by(|a, b| a.0.total_cmp(&b.0)).map(|k| k.1)
}
/// How high the step before a door is, for whoever stands on it.
pub fn stufe(welt: &regeln::Welt, haeuser: &crate::haeuser::Haeuser, ort: regeln::Ort) -> Option<f32> {
    welt.bauten.iter().filter(|b| b.wehr.is_none() && regeln::abstand(b.ort, ort) < 14.).filter_map(|b| haeuser.alle.get(&b.id)).find_map(|h| {
        let o = h.lage.affine_inverse() * Vector3::new(ort[0], 0., ort[1]);
        h.plan.bau.stufe([o.x, o.z]).map(|y| h.lage.origin.y + y)
    })
}
impl Gang {
    pub fn hinein(id: u32, h: &Haus, von: Vector3, blick: f32, oben: bool) -> Option<Self> {
        let (nr, [fuss, stufe, innen]) = if oben { kammer(h, von)? } else { (0, schwelle(h)?) };
        let nah = von.distance_to(fuss) < 4.;
        // Whoever has knocked is up there already.
        let mut weg = vec![innen, stufe, fuss];
        weg.truncate(if von.distance_to(innen) < fuss.distance_to(innen) - 0.1 { 1 } else { 3 });
        nah.then(|| Self { haus: (id, nr), raus: false, weg, ort: von, blick, tempo: SCHRITT })
    }
    pub fn hinaus(id: u32, h: &Haus, zu: Vector3, oben: bool) -> Option<Self> {
        let (nr, [fuss, stufe, innen]) = if oben { kammer(h, zu)? } else { (0, schwelle(h)?) };
        let blick = (stufe - innen).x.atan2((stufe - innen).z);
        (zu.distance_to(fuss) < 4.).then(|| Self { haus: (id, nr), raus: true, weg: vec![fuss, stufe], ort: innen, blick, tempo: SCHRITT })
    }
    /// One picture on. `ziel` is where the rules have this person. False once that is reached.
    pub fn weiter(&mut self, ziel: Vector3, schnell: f32, dt: f32) -> bool {
        self.tempo = if self.raus { (schnell * 1.35).max(SCHRITT) } else { SCHRITT };
        let mut rest = self.tempo * dt;
        loop {
            let z = match self.weg.last() {
                Some(z) => *z,
                None if self.raus => ziel,
                None => return false,
            };
            let d = z - self.ort;
            let flach = Vector2::new(d.x, d.z);
            if flach.length() > 0.02 {
                let soll = d.x.atan2(d.z);
                let bogen = (soll - self.blick + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                self.blick += bogen * (dt * 9.).min(1.);
            }
            let l = flach.length();
            if l > rest {
                self.ort += d * (rest / l);
                return true;
            }
            self.ort = z;
            rest -= l;
            if self.weg.pop().is_none() {
                return false;
            }
        }
    }
    /// The door stays open as long as somebody is on the steps or in the frame.
    fn offen(&self) -> bool {
        self.weg.len() + self.raus as usize >= 1 + self.raus as usize && (self.raus || self.weg.len() < 3)
    }
}
/// What is seen of an open door: the dark of the hall and the leaf that swings into it.
pub struct Tuer {
    loch: Gd<MeshInstance3D>,
    fluegel: Gd<MeshInstance3D>,
    farbe: Gd<StandardMaterial3D>,
    auf: f32,
}
impl Tuer {
    fn neu(haus: &mut Gd<Node3D>, (p, breit, hoch): ([f32; 3], f32, f32), kammer: u8, stoffe: &Stoffe) -> Self {
        let mut farbe = StandardMaterial3D::new_gd();
        farbe.set_shading_mode(ShadingMode::UNSHADED);
        farbe.set_flag(Flags::DISABLE_FOG, false);
        let [loch, blatt] = if kammer > 0 { zimmerei::gasthof::kammerfluegel(kammer as usize - 1) } else { zimmerei::tuerfluegel(breit, hoch) };
        let mut teil = |n: &[zimmerei::Netz], x: f32, vor: f32| {
            let mut m = MeshInstance3D::new_alloc();
            m.set_mesh(&netz(n, stoffe));
            m.set_position(Vector3::new(p[0] + x, p[1], p[2] + vor));
            m.set_cast_shadows_setting(Wurf::OFF);
            m.set_instance_shader_parameter("fortschritt", &1f32.to_variant());
            sicht(&m, 0., 90.);
            haus.add_child(&m);
            m
        };
        let mut loch = teil(&loch, 0., 0.105);
        loch.set_material_override(&farbe);
        let fluegel = teil(&blatt, 0.09 - breit * 0.5, 0.075);
        Self { loch, fluegel, farbe, auf: 0. }
    }
    fn stelle(&mut self, offen: bool, licht: f32, dt: f32) {
        let ziel = offen as u8 as f32;
        if self.auf == ziel && !offen {
            return;
        }
        self.auf += (ziel - self.auf).clamp(-1.6 * dt, 3.2 * dt);
        let zu = self.auf <= 0.;
        self.loch.set_visible(!zu);
        self.fluegel.set_visible(!zu);
        // The leaf turns inwards; seen from the street it only grows narrow.
        let w = self.auf * self.auf * (3. - 2. * self.auf) * 1.42;
        self.fluegel.set_scale(Vector3::new(w.cos(), 1., 1.));
        self.farbe.set_albedo(Color::from_rgb(0.03, 0.02, 0.014).lerp(Color::from_rgb(0.36, 0.15, 0.045), licht as f64));
    }
}
/// Boots stand before every chamber somebody sleeps in, and a candle shines through the heart in its door.
pub fn stiefel(welt: &regeln::Welt, h: &mut Haus, stoffe: &Stoffe) {
    use zimmerei::gasthof::{HOCH, KAMMERN, WAND, herzlicht, kammertuer};
    for k in 0..4 {
        let da = welt.in_kammer(k as u8);
        if h.stiefel.is_empty() && da {
            let form = netz(&zimmerei::gasthof::stiefel(), stoffe);
            let herz = netz(&herzlicht(), stoffe);
            for (k, x) in KAMMERN.into_iter().enumerate() {
                let mut m = MeshInstance3D::new_alloc();
                m.set_mesh(&form);
                m.set_position(Vector3::new(x + 0.42, HOCH + 0.01, WAND + 0.2));
                m.set_rotation(Vector3::UP * (x * 7.).sin() * 0.5);
                m.set_instance_shader_parameter("fortschritt", &1f32.to_variant());
                sicht(&m, 0., 70.);
                h.knoten.add_child(&m);
                let mut l = MeshInstance3D::new_alloc();
                let [x, y, z] = kammertuer(k);
                l.set_mesh(&herz);
                l.set_position(Vector3::new(x, y, z + 0.07));
                l.set_cast_shadows_setting(Wurf::OFF);
                l.set_instance_shader_parameter("fortschritt", &1f32.to_variant());
                h.knoten.add_child(&l);
                crate::schein::dazu(&l, 0.);
                h.stiefel.push([m, l]);
            }
        }
        let licht = h.licht.max(0.);
        if let Some([m, l]) = h.stiefel.get_mut(k) {
            m.set_visible(da);
            // It closes again while somebody comes out.
            let an = da && licht > 0.03 && h.tueren.get(&(k as u8 + 1)).is_none_or(|t| t.auf <= 0.);
            if l.is_visible() != an {
                l.set_visible(an);
                crate::schein::neu(l);
            }
            l.set_instance_shader_parameter("licht", &(0.3 * licht).to_variant());
        }
    }
}
/// Doors somebody goes through just now.
pub fn offene<'a>(gaenge: impl Iterator<Item = &'a Gang>) -> HashSet<(u32, u8)> {
    gaenge.filter(|g| g.offen()).map(|g| g.haus).collect()
}
pub fn zeige(alle: &mut std::collections::HashMap<u32, Haus>, offen: &HashSet<(u32, u8)>, stoffe: &Stoffe, dt: f32) {
    for (id, h) in alle.iter_mut() {
        if h.tueren.is_empty() && !(0..5).any(|k| offen.contains(&(*id, k))) {
            continue;
        }
        for k in 0..5 {
            let auf = offen.contains(&(*id, k));
            if auf && !h.tueren.contains_key(&k) {
                let blatt = if k > 0 { Some((zimmerei::gasthof::kammertuer(k as usize - 1), 0.84 + 0.18, 0.)) } else { h.plan.bau.blatt };
                let Some(b) = blatt else { continue };
                h.tueren.insert(k, Tuer::neu(&mut h.knoten, b, k, stoffe));
            }
            if let Some(t) = h.tueren.get_mut(&k) {
                t.stelle(auf, h.licht, dt);
            }
        }
    }
}
