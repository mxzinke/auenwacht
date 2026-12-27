//! Up the steps, through the door and out again: nobody vanishes before a wall.
use crate::formen::{Stoffe, netz, sicht};
use crate::haeuser::Haus;
use godot::classes::base_material_3d::{Flags, ShadingMode};
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::*;
use godot::prelude::*;
use std::collections::{HashSet, VecDeque};

const SCHRITT: f32 = 1.25;
/// Between two who go through the same door one behind the other.
const ABSTAND: f32 = 0.8;
/// Nobody waits longer than that, whatever is in the way.
const GEDULD: f32 = 6.;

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
    innen: Vector3,
    fuss: Vector3,
    /// So many of these places lie in the yard, beyond the foot of the steps.
    hof: usize,
    /// Seconds spent letting others through.
    wartet: f32,
    /// Where the rules went meanwhile: round the corners, not through them.
    spur: VecDeque<Vector3>,
}
/// Where somebody else is in a door just now, and who.
#[derive(Clone, Copy)]
pub struct Durchgang {
    pub wer: u32,
    haus: (u32, u8),
    raus: bool,
    ort: Vector3,
    /// How far from the inside, on the way out more is further on.
    weit: f32,
    /// On the steps or in the frame.
    mitten: bool,
    tempo: f32,
}
/// Who comes out and who goes in both keep to the right.
fn rechts(h: &Haus, p: Vector3, raus: bool, weit: f32) -> Vector3 {
    p + h.lage.basis.col_a() * if raus { -weit } else { weit }
}
/// Foot of the steps, sill, and inside.
fn schwelle(h: &Haus) -> Option<[Vector3; 3]> {
    let (p, _, _) = h.plan.bau.blatt?;
    let [x, z] = h.plan.bau.tuer;
    let z = h.plan.bau.treppe.map_or(z.max(p[2] + 0.9), |t| t[1] + t[2] * 0.277 + 0.14);
    let mut fuss = h.lage * Vector3::new(x, 0., z);
    fuss.y = h.lage.origin.y + h.plan.bau.hof.first().map_or(-0.04, |p| p[1]);
    Some([fuss, h.lage * Vector3::new(x, p[1], p[2] + 0.3), h.lage * Vector3::new(x, p[1], p[2] - 0.75)])
}
/// The way through the yard of the castle, from the steps to the gate. Elsewhere the street begins at the steps.
fn hofweg(h: &Haus, raus: bool) -> Vec<Vector3> {
    h.plan.bau.hof.iter().map(|p| rechts(h, h.lage * Vector3::from_array(*p), raus, 0.34)).collect()
}
/// The same for the nearest chamber on the gallery of the guest house.
fn kammer(h: &Haus, ort: Vector3) -> Option<(u8, [Vector3; 3])> {
    use zimmerei::gasthof::{HOCH, KAMMERN, WAND};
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
/// What a foot finds on the way through this door: the ground, a step, or the boards behind the sill.
pub fn tritt(h: &Haus, ort: regeln::Ort) -> Option<f32> {
    let bau = &h.plan.bau;
    let o = h.lage.affine_inverse() * Vector3::new(ort[0], 0., ort[1]);
    let (p, ..) = bau.blatt?;
    let y = if o.z < p[2] + 0.3 && (o.x - bau.tuer[0]).abs() < 1.2 { Some(p[1]) } else { bau.stufe([o.x, o.z]) };
    // The yard has a floor of its own.
    let y = y.or_else(|| bau.hof.last().filter(|t| o.x.hypot(o.z) < t[2]).map(|t| t[1]));
    y.map(|y| h.lage.origin.y + y)
}
impl Gang {
    pub fn hinein(id: u32, h: &Haus, von: Vector3, blick: f32, oben: bool) -> Option<Self> {
        let (nr, [fuss, stufe, innen]) = if oben { kammer(h, von)? } else { (0, schwelle(h)?) };
        let hof = if oben { vec![] } else { hofweg(h, false) };
        let nah = von.distance_to(*hof.last().unwrap_or(&fuss)) < 4.;
        // Whoever has knocked is up there already.
        let mut weg = vec![innen, rechts(h, stufe, false, 0.24), rechts(h, fuss, false, 0.34)];
        let [hier, unten] = [von, fuss].map(|p| h.lage.affine_inverse() * p);
        // Only at a house on the street one can stand beside the steps.
        let neben = if oben || !hof.is_empty() { 0. } else { hier.x - unten.x };
        if von.distance_to(innen) < fuss.distance_to(innen) - 0.1 && neben.abs() < 0.6 {
            weg.truncate(1);
        } else if neben.abs() > 0.6 && hier.z < unten.z - 0.1 {
            // Round the lowest of them, not over the rail.
            weg.push(h.lage * Vector3::new(unten.x + neben.signum() * 1.15, unten.y, unten.z + 0.1));
        }
        let hof = if weg.len() < 3 { 0 } else { hof.into_iter().map(|p| weg.push(p)).count() };
        nah.then(|| Self { haus: (id, nr), raus: false, weg, ort: von, blick, tempo: SCHRITT, innen, fuss, hof, wartet: 0., spur: VecDeque::new() })
    }
    pub fn hinaus(id: u32, h: &Haus, zu: Vector3, oben: bool) -> Option<Self> {
        let (nr, [fuss, stufe, innen]) = if oben { kammer(h, zu)? } else { (0, schwelle(h)?) };
        let blick = (stufe - innen).x.atan2((stufe - innen).z);
        let mut weg = if oben { vec![] } else { hofweg(h, true) };
        let (hof, tor) = (weg.len(), *weg.last().unwrap_or(&fuss));
        weg.reverse();
        weg.extend([rechts(h, fuss, true, 0.34), rechts(h, stufe, true, 0.24)]);
        (zu.distance_to(tor) < 4.).then(|| Self { haus: (id, nr), raus: true, weg, ort: innen, blick, tempo: SCHRITT, innen, fuss, hof, wartet: 0., spur: VecDeque::new() })
    }
    /// In the street already, some way behind where the rules went.
    pub fn hinterher(ort: Vector3, blick: f32, spur: VecDeque<Vector3>) -> Self {
        Self { haus: (0, 0), raus: true, weg: vec![], ort, blick, tempo: 0., innen: ort, fuss: ort, hof: 0, wartet: 0., spur }
    }
    /// The rules have gone this way already.
    pub fn nach(mut self, spur: Option<VecDeque<Vector3>>) -> Self {
        self.spur = spur.unwrap_or_default();
        self
    }
    /// Turned round on the steps: out again from here, not from behind the door.
    pub fn von(mut self, ort: Vector3, blick: f32) -> Self {
        let weit = |a: Vector3| Vector2::new(a.x - self.innen.x, a.z - self.innen.z).length();
        let hier = weit(ort);
        self.weg.retain(|w| weit(*w) > hier + 0.05);
        (self.ort, self.blick) = (ort, blick);
        self
    }
    pub fn stand(&self, wer: u32) -> Durchgang {
        let flach = |a: Vector3, b: Vector3| Vector2::new(a.x - b.x, a.z - b.z).length();
        let weit = flach(self.ort, self.innen);
        Durchgang { wer, haus: self.haus, raus: self.raus, ort: self.ort, weit, tempo: self.tempo, mitten: weit > 0.05 && weit < flach(self.fuss, self.innen) - 0.05 }
    }
    /// In the street, on the way after the rules.
    pub fn draussen(&self) -> bool {
        self.raus && self.weg.is_empty()
    }
    /// Still behind the door, where nobody sees anybody wait.
    pub fn drinnen(&self) -> bool {
        self.raus && self.ort == self.innen
    }
    /// One at a time through the frame: whoever comes out goes first, unless somebody is on the steps already. How fast it goes
    /// on: nobody treads on the heels of the one ahead.
    fn hoechstens(&self, wer: u32, andere: &[Durchgang]) -> f32 {
        // Once in the street nobody queues any more.
        if self.draussen() {
            return f32::MAX;
        }
        let ich = self.stand(wer);
        let frei = |x: &Durchgang| {
            if x.raus == self.raus {
                let voraus = if x.weit == ich.weit { x.wer < wer } else { (x.weit > ich.weit) == self.raus };
                let luft = (x.weit - ich.weit).abs().max(Vector2::new(x.ort.x - self.ort.x, x.ort.z - self.ort.z).length());
                if !voraus || luft > ABSTAND {
                    f32::MAX
                } else if self.drinnen() {
                    0.
                } else {
                    x.tempo * (luft / ABSTAND)
                }
            } else if self.raus && self.drinnen() && x.mitten || !self.raus && self.weg.len() == 2 && !ich.mitten && (x.mitten || x.weit < 0.05) {
                0.
            } else {
                f32::MAX
            }
        };
        andere.iter().filter(|x| x.wer != wer && x.haus == self.haus).map(frei).fold(f32::MAX, f32::min)
    }
    /// One picture on. `ziel` is where the rules have this person. False once that is reached.
    pub fn weiter(&mut self, wer: u32, ziel: Vector3, schnell: f32, dt: f32, andere: &[Durchgang]) -> bool {
        if self.raus && self.spur.back().is_none_or(|p| p.distance_to(ziel) > 0.4) {
            self.spur.push_back(ziel);
        }
        let frei = if self.wartet < GEDULD { self.hoechstens(wer, andere) } else { f32::MAX };
        if frei < 0.2 {
            self.wartet += dt;
            self.tempo = 0.;
            return true;
        }
        // A little faster than the rules, to catch up with them, but no quicker than a body gathers way.
        // On the steps nobody hurries, across the yard one may.
        let soll = if self.raus && self.weg.len() <= self.hof { (schnell * 1.35).max(SCHRITT) } else { SCHRITT };
        self.tempo = soll.clamp(self.tempo - 3. * dt, self.tempo.max(0.6) + 2.5 * dt).min(frei);
        let mut rest = self.tempo * dt;
        loop {
            let z = match self.weg.last() {
                Some(z) => *z,
                None if self.raus => {
                    // Not back to where the rules came out first.
                    while self.spur.len() > 1 && self.spur[1].distance_to(self.ort) < self.spur[0].distance_to(self.ort) + 0.1 {
                        self.spur.pop_front();
                    }
                    self.spur.front().copied().unwrap_or(ziel)
                }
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
            if self.weg.pop().is_none() && self.spur.pop_front().is_none() {
                return false;
            }
        }
    }
    /// The door stays open as long as somebody is on the steps or in the frame.
    fn offen(&self) -> bool {
        if self.raus { self.weg.len() > self.hof } else { (1..3).contains(&self.weg.len()) }
    }
}
/// Any wider is a gate with two leaves, that of the cellar.
const ZWEI: f32 = 2.;
/// What lies behind the door, and its leaves from left to right.
type Form = (Vec<zimmerei::Netz>, Vec<Vec<zimmerei::Netz>>);
/// What is seen of an open door: the dark of the hall and the leaf that swings into it.
pub struct Tuer {
    loch: Gd<MeshInstance3D>,
    fluegel: Vec<Gd<MeshInstance3D>>,
    farbe: Gd<StandardMaterial3D>,
    auf: f32,
}
impl Tuer {
    /// `blick` and how far the hole and the leaf stand out of the wall.
    fn neu(haus: &mut Gd<Node3D>, (p, breit): ([f32; 3], f32), (blick, vor): (f32, [f32; 2]), (loch, blaetter): Form, stoffe: &Stoffe) -> Self {
        let mut farbe = StandardMaterial3D::new_gd();
        farbe.set_shading_mode(ShadingMode::UNSHADED);
        farbe.set_flag(Flags::DISABLE_FOG, false);
        farbe.set_flag(Flags::ALBEDO_FROM_VERTEX_COLOR, true);
        let mut teil = |n: &[zimmerei::Netz], x: f32, vor: f32| {
            let mut m = MeshInstance3D::new_alloc();
            m.set_mesh(&netz(n, stoffe));
            m.set_position(Vector3::from_array(p) + Vector3::new(x, 0., vor).rotated(Vector3::UP, blick));
            m.set_rotation(Vector3::UP * blick);
            m.set_cast_shadows_setting(Wurf::OFF);
            m.set_instance_shader_parameter("fortschritt", &1f32.to_variant());
            sicht(&m, 0., 90.);
            haus.add_child(&m);
            m
        };
        let mut loch = teil(&loch, 0., vor[0]);
        loch.set_material_override(&farbe);
        // The second one hangs on the other side.
        let fluegel = blaetter.iter().zip([-1., 1.]).map(|(b, s)| teil(b, s * (breit * 0.5 - 0.09), vor[1])).collect();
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
        // The leaf turns inwards; seen from the street it only grows narrow.
        let w = self.auf * self.auf * (3. - 2. * self.auf) * 1.42;
        for f in &mut self.fluegel {
            f.set_visible(!zu);
            f.set_scale(Vector3::new(w.cos(), 1., 1.));
        }
        self.farbe.set_albedo(Color::from_rgb(0.95, 0.68, 0.48).lerp(Color::from_rgb(2.1, 1.2, 0.6), licht as f64));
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
/// The two doors from the walk into a tower come after those of the houses.
const TURM: u8 = 5;
fn turmtueren(h: &Haus) -> impl Iterator<Item = &zimmerei::Platz> {
    h.plan.bau.plaetze.iter().filter(|p| p.name == "turmtuer")
}
/// Guards on their round open the doors of the towers and let them fall shut behind them.
pub fn im_turm(welt: &regeln::Welt, haeuser: &crate::haeuser::Haeuser, auf: &mut HashSet<(u32, u8)>) {
    for m in welt.leute.iter().filter(|m| m.hoch > 0.5 && m.drin.is_none()) {
        for t in welt.bauten.iter().filter(|b| b.art == regeln::Art::Eckturm && regeln::abstand(b.ort, m.ort) < 3.4) {
            let Some(h) = haeuser.alle.get(&t.id) else { continue };
            for (k, p) in turmtueren(h).enumerate() {
                let p = h.lage * Vector3::from_array(p.ort);
                if regeln::abstand([p.x, p.z], m.ort) < 1.15 {
                    auf.insert((t.id, TURM + k as u8));
                }
            }
        }
    }
}
/// Doors somebody goes through just now.
pub fn offene<'a>(gaenge: impl Iterator<Item = &'a Gang>) -> HashSet<(u32, u8)> {
    gaenge.filter(|g| g.offen()).map(|g| g.haus).collect()
}
pub fn zeige(alle: &mut std::collections::HashMap<u32, Haus>, offen: &HashSet<(u32, u8)>, stoffe: &Stoffe, dt: f32) {
    for (id, h) in alle.iter_mut() {
        if h.tueren.is_empty() && !(0..TURM + 2).any(|k| offen.contains(&(*id, k))) {
            continue;
        }
        for k in 0..TURM + 2 {
            let auf = offen.contains(&(*id, k));
            if auf && !h.tueren.contains_key(&k) {
                let haus = (0., [0.105, 0.075]);
                let eine = |[loch, blatt]: [Vec<zimmerei::Netz>; 2]| (loch, vec![blatt]);
                let neu = match k {
                    0 => h.plan.bau.blatt.map(|b| ((b.0, b.1), haus, if b.1 > ZWEI { zimmerei::kellertor() } else { eine(zimmerei::tuerfluegel(b.1, b.2)) })),
                    TURM.. => turmtueren(h).nth((k - TURM) as usize).map(|p| {
                        // The leaf keeps this much of a frame all round.
                        let (r, hoch) = zimmerei::TURMTUER;
                        let (breit, hoch) = (2. * r + 0.18, hoch + r + 0.1);
                        ((p.ort, breit), (p.blick, [0.044, 0.012]), eine(zimmerei::tuerfluegel(breit, hoch)))
                    }),
                    _ => Some(((zimmerei::gasthof::kammertuer(k as usize - 1), 0.84 + 0.18), haus, eine(zimmerei::gasthof::kammerfluegel(k as usize - 1)))),
                };
                let Some((b, wie, form)) = neu else { continue };
                h.tueren.insert(k, Tuer::neu(&mut h.knoten, b, wie, form, stoffe));
            }
            if let Some(t) = h.tueren.get_mut(&k) {
                t.stelle(auf, h.licht, dt);
            }
        }
    }
}
