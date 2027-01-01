//! Feet that stay where they were set down, for people and for beasts. The clip says when a foot is on the ground, this
//! holds it there while the body turns, stops, sets out or changes over to another movement. When the leg gets too far
//! behind it takes a step of its own, and the hips give way as far as the legs need it.
use crate::formen::richtung;
use godot::classes::{ISkeletonModifier3D, Skeleton3D, SkeletonModifier3D};
use godot::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

/// All lengths are for the leg of a man, whoever has shorter ones gets shorter steps.
const MANN: f32 = 0.86;
/// So far a foot stays behind before it takes a step: standing, in a gait, in a fight.
const STEP: [f32; 3] = [0.085, 0.23, 0.09];
/// So far it can stay behind at all.
const WEIT: [f32; 3] = [0.30, 0.38, 0.36];
/// Seconds of such a step.
const DAUER: [f32; 3] = [0.25, 0.17, 0.19];
/// A foot turned further than this against the body is set down anew.
const VERDREHT: f32 = 0.42;
/// So high at least goes a foot that is on its way, higher by a part of what it has to make up for, and not above this.
const LUFT: [f32; 3] = [0.03, 0.2, 0.055];
/// So low a foot still belongs to the ground: in a gait, and in everything else.
const UNTEN: [f32; 2] = [0.014, 0.06];
/// From what speed on it counts as that: barely, and in full.
const UNTERWEGS: [f32; 2] = [0.35, 1.3];
/// How far the hips can give way while standing.
const SENKE: f32 = 0.10;

#[derive(Clone, Copy, PartialEq)]
enum Fuss {
    /// In the air, or far from anybody's eye.
    Frei,
    /// Where the toes are, and which way they point.
    Steht(Vector3, f32),
    /// Set down anew: from where, pointing where, and how much of the step is done.
    Setzt(Vector3, f32, f32),
}
struct Glied {
    /// Thigh, calf, foot and toes; hock and hoof, cannon and toe, or shank and claw.
    knochen: [i32; 4],
    fuss: Fuss,
    /// Reuse the sampled foot and toe in both passes of the solver.
    schuh: Transform3D,
    zeh: Vector3,
    ziel: Vector3,
    /// In the last picture it stood.
    steht: bool,
    /// Expected support in the last picture, not the next clip time.
    #[cfg(werkzeug)]
    kontakt: Option<bool>,
    /// What is still added to the clip, in the world, and the turn of the foot.
    rest: Vector3,
    gier: f32,
    /// How low the toes get in what is being done now.
    tief: f32,
    /// Seconds on the ground so far.
    unten: f32,
    /// Where the clip had the toes last, seen from the body, and since when they are at rest there.
    war: Vector3,
    ruht: f32,
    /// Which way the knee points, seen from the thigh. A straight leg does not tell.
    pol: Vector3,
    /// Ahead, seen from the bone of the foot.
    vorn: Vector3,
    lang: f32,
    /// How much higher the ground is here than under the body, smoothed.
    hang: f32,
    /// Where the toes were put last, without lifting them, and how far they are lifted because they move.
    zuletzt: Option<Vector3>,
    luft: f32,
    /// How far the toes are kept out of the ground just now.
    auf: f32,
    /// How high they were when the step began.
    von: f32,
}
thread_local! {
    /// How high the toes of a kind are when it simply stands, seen from the skeleton. The rest pose does not tell: a child is
    /// modelled on tiptoe. Whoever stands still shows it, for all of its kind.
    /// By number: a name of Godot would still be held here when Godot has already left.
    static SOHLEN: RefCell<HashMap<u32, f32>> = RefCell::default();
}
#[derive(GodotClass)]
#[class(base=SkeletonModifier3D, init, internal)]
pub struct Standfuss {
    base: Base<SkeletonModifier3D>,
    glieder: Vec<Glied>,
    /// The name of the first bone says what kind of body it is.
    art: StringName,
    sohle: Option<f32>,
    /// Feet belong to the ground in this posture.
    pub an: bool,
    /// Not any more, but it was a moment ago and nobody jumps: what is left to make up for is done in a step.
    pub loest: bool,
    /// In a gait the clip lifts the feet by itself.
    pub geht: bool,
    /// The clip already turns each shoe around the partner or pole.
    pub tanzt: bool,
    /// Cycles per clip second and the support interval in bewegung.py.
    pub schritt: f32,
    pub phase: f32,
    pub standanteil: f32,
    /// The imported bone numbers of children and adults differ.
    rumpf: [i32; 3],
    rock: Option<[i32; 2]>,
    saum: f32,
    /// Personal shoulder swing and forward lean in the free gaits.
    pub pendeln: f32,
    pub vorlage: f32,
    schwung: f32,
    neigung: f32,
    /// Lunging and giving way: longer steps, and quicker ones.
    pub ficht: bool,
    pub dt: f32,
    /// What the body stands upright on: it may lean with the slope.
    #[init(val = Vector3::UP)]
    pub eben: Vector3,
    /// Where the body looked last, and how fast it turns.
    blick: Option<f32>,
    dreht: f32,
    /// Seconds a foot stays down in this gait.
    #[init(val = 0.5)]
    stand: f32,
    senke: f32,
    pub zehen: Vec<Vector3>,
    /// The ground under each foot, against that under the body.
    pub hang: Vec<f32>,
    /// What of it is under each foot in this picture. For the ruler.
    pub grund: Vec<f32>,
    /// Where feet came down since somebody last asked, and which way they point. Only on soft ground, see abdruck.rs.
    pub tritte: Vec<(Vector3, f32)>,
    /// So high above the ground sits a child on a bench: its feet dangle. For the ruler, too.
    pub hub: f32,
}
fn bogen(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}
fn flach(v: Vector3) -> Vector3 {
    Vector3::new(v.x, 0., v.z)
}
impl Standfuss {
    /// Finds the legs. Their names say whose they are.
    pub fn beine(&mut self, g: &Gd<Skeleton3D>) {
        const BEINE: [[&str; 4]; 4] =
            [["thigh", "calf", "foot", "toes"], ["thigh", "shin", "hock", "hoof"], ["upper", "fore", "cannon", "toe"], ["bein", "lauf", "zehen", "zehen"]];
        let art = g.get_bone_name(0).to_string();
        self.art = StringName::from(&art);
        let art = art.split('_').next().unwrap_or_default().to_string();
        self.rumpf = ["spine1", "upperarm_l", "upperarm_r"].map(|n| g.find_bone(&format!("{art}_{n}")));
        self.rock = (art == "frau").then(|| ["frau_skirt_front", "frau_skirt_back"].map(|n| g.find_bone(n)));
        self.glieder.clear();
        for namen in BEINE {
            for s in ["l", "r"] {
                let k = namen.map(|n| g.find_bone(&format!("{art}_{n}_{s}")));
                if k.iter().any(|i| *i < 0) {
                    continue;
                }
                let [o, u, f, z] = k.map(|i| g.get_bone_global_rest(i));
                let v = richtung(f.origin - o.origin, Vector3::DOWN);
                let knie = u.origin - o.origin;
                let knie = knie - v * knie.dot(v);
                let pol = if knie.length() > 0.01 { richtung(knie, Vector3::BACK) } else { Vector3::BACK };
                self.glieder.push(Glied {
                    knochen: k,
                    fuss: Fuss::Frei,
                    schuh: f,
                    zeh: z.origin,
                    ziel: f.origin,
                    steht: false,
                    #[cfg(werkzeug)]
                    kontakt: None,
                    rest: Vector3::ZERO,
                    gier: 0.,
                    tief: z.origin.y,
                    unten: 0.,
                    war: Vector3::ZERO,
                    ruht: 0.,
                    pol: o.basis.inverse() * pol,
                    vorn: f.basis.inverse() * Vector3::BACK,
                    lang: (u.origin - o.origin).length() + (f.origin - u.origin).length(),
                    hang: 0.,
                    zuletzt: None,
                    luft: 0.,
                    auf: 0.,
                    von: 0.,
                });
            }
        }
        self.zehen = vec![Vector3::ZERO; self.glieder.len()];
        self.hang = vec![0.; self.glieder.len()];
        self.grund = vec![0.; self.glieder.len()];
    }
    /// On a slope and at the kerb every foot has a height of its own. Not for those who stand on something else.
    /// `stufen`: on steps the body glides up a slope, and only the feet know where each step is.
    pub fn auf(&mut self, boden: impl Fn([f32; 2]) -> f32, o: Vector3, stufen: bool) {
        let hier = if stufen { o.y } else { boden([o.x, o.z]) };
        // A body that hurries uphill is a little late: its feet find the ground all the same.
        let gilt = if self.an { ((0.16 - (hier + self.hub - o.y).abs()) / 0.08).clamp(0., 1.) } else { 0. };
        for (h, z) in self.hang.iter_mut().zip(&self.zehen) {
            let (x, t) = (z.x - o.x, z.z - o.z);
            *h = if gilt > 0. && x.hypot(t) < 1.5 { gilt * (boden([z.x, z.z]) - o.y + (self.eben.x * x + self.eben.z * t) / self.eben.y) } else { 0. };
        }
    }
    /// In the middle of a step of its own.
    #[cfg(werkzeug)]
    pub fn setzt(&self, k: usize) -> bool {
        self.glieder.get(k).is_some_and(|g| matches!(g.fuss, Fuss::Setzt(..)))
    }
    /// The two shoes can be in flight together. Report the actual
    /// support interval to the ruler, which reads the final bone poses.
    #[cfg(werkzeug)]
    pub fn standphase(&self, k: usize) -> Option<bool> {
        self.glieder.get(k)?.kontakt
    }
    fn tritt(&self, k: usize) -> bool {
        (self.phase + 0.5 * k as f32).fract() < self.standanteil
    }
    /// How high the toes are when this kind simply stands, if it is known yet.
    #[cfg(werkzeug)]
    pub fn sohle(&self) -> Option<f32> {
        self.sohle
    }
    pub fn da(&self) -> bool {
        !self.glieder.is_empty()
    }
    /// After a leap in time, or when nobody looked for a while.
    pub fn vergiss(&mut self) {
        self.blick = None;
        self.tritte.clear();
        self.senke = 0.;
        self.schwung = 0.;
        self.neigung = 0.;
        self.saum = 0.;
        for g in &mut self.glieder {
            (g.fuss, g.rest, g.gier, g.zuletzt, g.luft, g.auf) = (Fuss::Frei, Vector3::ZERO, 0., None, 0., 0.);
        }
    }
}
#[godot_api]
impl ISkeletonModifier3D for Standfuss {
    fn process_modification(&mut self) {
        let _p = landschaft::profil::teil("Füße");
        let Some(mut g) = self.base().get_skeleton() else { return };
        let dt = std::mem::take(&mut self.dt);
        let welt = g.get_global_transform();
        let gross = welt.basis.col_b().length();
        let art = if self.ficht { 2 } else { self.geht as usize };
        let hier = welt.basis.col_c().x.atan2(welt.basis.col_c().z);
        if dt > 0. {
            let d = self.blick.map_or(0., |b| bogen(hier - b));
            self.blick = Some(hier);
            self.dreht += ((d / dt).clamp(-5., 5.) - self.dreht) * (12. * dt).min(1.);
        }
        let (dreht, geht, an, ficht, loest) = (self.dreht, self.geht, self.an, self.ficht, self.loest);
        // Where the clip will have this foot so much later, seen from where it has it now: a foot is set down for the
        // middle of its stand, not for the beginning. In a gait the body has walked half of the arc by then.
        let vorn = richtung(welt.basis.col_c(), Vector3::BACK);
        let spaeter = |clip: Vector3, sek: f32, weit: f32| {
            let r = flach(clip - welt.origin);
            let r = if geht { r - vorn * (r.dot(vorn) * 0.5) } else { r };
            (r.rotated(Vector3::UP, (dreht * sek).clamp(-0.9, 0.9)) - r).limit_length(Some(weit))
        };
        if dt > 0. {
            self.sohle = SOHLEN.with_borrow(|s| s.get(&self.art.hash_u32()).copied());
        }
        let sohle = self.sohle.map(|s| s * gross);
        let n = self.glieder.len();
        // Nobody asks after the feet of whoever is carried or lies.
        if self.tritte.len() > 8 {
            self.tritte.clear();
        }
        // Blend the three small local corrections with the clip. This runs
        // inside the existing modifier, only for nearby, unladen walkers.
        let gang = self.schritt > 0. && geht;
        let q = (dt * 12.).min(1.);
        self.schwung += (self.pendeln - self.schwung) * q;
        self.neigung += (self.vorlage - self.neigung) * q;
        if self.schwung.abs() + self.neigung.abs() > 0.0001 {
            let winkel = self.schwung * (TAU * self.phase - 0.29).cos();
            for (i, w) in self.rumpf.into_iter().zip([self.neigung, winkel, -winkel]) {
                let d = g.get_bone_pose_rotation(i);
                g.set_bone_pose_rotation(i, Quaternion::from_axis_angle(Vector3::RIGHT, w) * d);
            }
        }
        let mut senke = 0f32;
        let mut tiefster = f32::MAX;
        for l in &mut self.glieder {
            l.zeh = g.get_bone_global_pose(l.knochen[3]).origin;
            tiefster = tiefster.min(l.zeh.y * gross);
        }
        let tiefster = if gang { sohle.unwrap_or_default() } else { tiefster.max(sohle.unwrap_or(f32::MIN)) };
        for k in 0..n {
            let partner = matches!(self.glieder[k ^ 1].fuss, Fuss::Setzt(..));
            let setzen = self.glieder.iter().filter(|g| matches!(g.fuss, Fuss::Setzt(..))).count();
            let frei = !partner && setzen * 2 < n;
            let tritt = gang && self.tritt(k);
            let l = &mut self.glieder[k];
            let mass = (l.lang * gross / MANN).clamp(0.03, 1.6);
            // Small paws and claws clear the same grass as bigger ones.
            let klein = mass.max(0.35);
            // A cat cannot reach as far down as a man.
            let hang = (0.3 * mass).min(0.22);
            let hang = self.hang[k].clamp(-hang, hang);
            let zeit = mass.sqrt();
            let pf = g.get_bone_global_pose(l.knochen[2]);
            l.schuh = pf;
            // Between two movements the knees give way and the clip pushes the toes into the ground: there they stay on it.
            // In a gait they roll off, that is no fault.
            let rollt = if geht { 0.05 } else { 0.01 } * mass;
            let tief = sohle.filter(|_| an).map_or(0., |s| (s - rollt - l.zeh.y * gross).clamp(0., 0.14 * mass));
            l.auf += (tief - l.auf).clamp(-0.5 * mass * dt, 0.9 * mass * dt);
            let clip = welt * l.zeh + Vector3::UP * l.auf;
            let hoch = l.zeh.y * gross + l.auf;
            let richtung = welt.basis * pf.basis * l.vorn;
            let blick = richtung.x.atan2(richtung.z);
            if dt > 0. {
                // A foot that rests for a while, seen from the body, stands on something.
                let r = l.zeh * gross;
                l.ruht = if (r - l.war).length() < 0.07 * mass * dt { l.ruht + dt } else { 0. };
                l.war = r;
                if an && !geht && l.ruht > 0.3 && self.sohle.is_none_or(|s| l.zeh.y < s - 1e-4) {
                    self.sohle = Some(l.zeh.y);
                    SOHLEN.with_borrow_mut(|s| s.insert(self.art.hash_u32(), l.zeh.y));
                }
                if an {
                    l.tief = if !geht && l.ruht > 0.12 && hoch < 0.28 * mass {
                        hoch
                    } else {
                        hoch.clamp(-0.05, (l.tief + 0.012 * dt).max((l.tief + if geht { 0.08 } else { 0. } * dt).min(tiefster)).max(-0.05))
                    };
                }
                // A foot on its way up the slope would otherwise run into it.
                l.hang += (hang - l.hang) * (1. - (if matches!(l.fuss, Fuss::Frei) { -40. } else { -16. } * dt).exp());
            }
            let nah = if gang {
                // In mid-swing the toes clear the ground by only 1–2 cm.
                // Neither height alone nor the lower of two airborne feet
                // distinguishes this from the roll over a planted shoe.
                tritt
            } else if self.tanzt {
                // Both shoes are flat during the transfer of weight. Keep the
                // supporting one even when the previous clip was on tiptoe.
                hoch <= tiefster + 0.023 * mass
            } else {
                hoch < l.tief + mass * UNTEN[!geht as usize]
            };
            let unten = an && nah;
            if geht && unten {
                l.unten += dt;
            } else if l.unten > 0. {
                self.stand += (l.unten.clamp(0.08, 0.9) - self.stand) * 0.5;
                l.unten = 0.;
            }
            let vorhalt = if ficht || !an || self.tanzt { Vector3::ZERO } else { spaeter(clip, if geht { self.stand * 0.5 } else { DAUER[0] * zeit * 0.6 }, 0.15 * mass) };
            // The shoulder of a beast swings along with the leg.
            let (step, weit) = (STEP[art] * mass, WEIT[art] * mass * if n > 2 && geht { 1.4 } else { 1. });
            match l.fuss {
                Fuss::Frei if unten => l.fuss = Fuss::Steht(clip + l.rest, blick + l.gier),
                Fuss::Setzt(..) if !an && loest && nah => {}
                Fuss::Steht(o, b) if !an && loest && nah && (flach(o - clip).length() > 0.02 * mass || bogen(b - blick).abs() > 0.1) => {
                    if frei {
                        l.fuss = Fuss::Setzt(o, b, 0.)
                    }
                }
                Fuss::Steht(..) | Fuss::Setzt(..) if !an => l.fuss = Fuss::Frei,
                Fuss::Steht(..) if !unten => l.fuss = Fuss::Frei,
                Fuss::Setzt(..) if !unten && !ficht => l.fuss = Fuss::Frei,
                Fuss::Steht(o, _) if flach(o - clip).length() > 1.2 => (l.fuss, l.rest, l.gier) = (Fuss::Frei, Vector3::ZERO, 0.),
                Fuss::Steht(o, b) if frei && (flach(o - clip).length() > step || !ficht && bogen(b - blick).abs() > VERDREHT) => l.fuss = Fuss::Setzt(o, b, 0.),
                _ => {}
            }
            if dt > 0. && !matches!(l.fuss, Fuss::Setzt(_, _, t) if t > 0.) {
                l.von = hoch;
            }
            #[cfg(werkzeug)]
            {
                l.kontakt = gang.then_some(unten && !matches!(l.fuss, Fuss::Setzt(..)));
            }
            let stand = l.steht;
            l.steht = matches!(l.fuss, Fuss::Steht(..));
            if let (Fuss::Steht(o, b), false) = (l.fuss, stand) {
                self.tritte.push((o, b));
            }
            let mut heben = 0.;
            match l.fuss {
                Fuss::Steht(o, b) => {
                    let d = flach(o - clip);
                    l.rest = d.limit_length(Some(weit));
                    l.gier = bogen(b - blick).clamp(-1.1, 1.1);
                    if d.length() > weit {
                        l.fuss = Fuss::Steht(clip + l.rest, b);
                    }
                }
                Fuss::Setzt(o, b, t) => {
                    let t = (t + dt / (DAUER[art] * zeit)).min(1.);
                    // Up first, then forward, and down where it belongs.
                    let s = ((t - 0.1) / 0.72).clamp(0., 1.);
                    let s = s * s * (3. - 2. * s);
                    let von = flach(o - clip).limit_length(Some(weit));
                    l.rest = von * (1. - s) + vorhalt * s;
                    l.gier = bogen(b - blick).clamp(-1.1, 1.1) * (1. - s);
                    // Up from where it stood, though the clip may sink meanwhile.
                    let sinkt = (l.von - hoch).clamp(0., 0.2 * mass) * (1. - s);
                    // Getting up from the ground is a long way for a paw, that takes more than the usual lift.
                    let hoechst = 0.055 * klein + 0.25 * (von.length() - 0.3 * mass).max(0.);
                    heben = (0.026 * klein + 0.16 * von.length() + 0.03 * klein * l.gier.abs()).min(hoechst) * (t * PI).sin() + sinkt;
                    l.fuss = if t < 1. {
                        Fuss::Setzt(o, b, t)
                    } else if an {
                        Fuss::Steht(clip + vorhalt, blick)
                    } else {
                        Fuss::Frei
                    };
                }
                Fuss::Frei => {
                    let ziel = if an && geht { vorhalt } else { Vector3::ZERO };
                    let q = (-9. * dt / zeit).exp();
                    l.rest = ziel + (l.rest - ziel) * q;
                    l.gier *= q;
                }
            }
            // The foot turns about its toes, the ankle follows.
            // Straight up, also for whoever leans with the slope.
            let ab = (welt.basis * (pf.origin - l.zeh)).rotated(Vector3::UP, l.gier);
            let ort = clip + l.rest;
            if dt > 0. {
                // Toes swing close over the ground. When the body turns or the way goes uphill they would scrape along it.
                let v = l.zuletzt.map_or(0., |z| flach(ort - z).length()) / dt / zeit;
                let s = ((v - UNTERWEGS[0]) / (UNTERWEGS[1] - UNTERWEGS[0])).clamp(0., 1.);
                // A step while the body swings round goes a long way: higher.
                let eilt = if matches!(l.fuss, Fuss::Setzt(..)) { 0.025 * ((v - UNTERWEGS[1]) / 1.2).clamp(0., 1.) } else { 0. };
                let luft = if gang { 0.018 } else { LUFT[0] };
                let fehlt = if an { (((luft + eilt) * klein + LUFT[1] * l.rest.length()).min(LUFT[2] * klein) - (hoch - l.tief).max(0.) - heben).max(0.) } else { 0. };
                l.luft += (fehlt * s * s * (3. - 2. * s) - l.luft) * (1. - (-30. * dt).exp());
                l.zuletzt = Some(ort);
            }
            self.grund[k] = l.hang;
            let zehe = ort + Vector3::UP * (heben + l.luft + l.hang);
            l.ziel = zehe + ab;
            if an && !matches!(l.fuss, Fuss::Frei) {
                let h = welt * g.get_bone_global_pose(l.knochen[0]).origin;
                let v = h - l.ziel;
                let ganz = l.lang * gross * 0.997;
                senke = senke.max(v.y - (ganz * ganz - v.x * v.x - v.z * v.z).max(0.).sqrt());
            }
        }
        let mass = self.glieder.first().map_or(1., |l| (l.lang * gross / MANN).clamp(0.03, 1.6));
        // Ground under a newly planted shoe can be lower than the ground
        // under the body. Allow for the whole kerb; rise again gradually.
        let senke = senke.clamp(0., if gang { 0.235 } else { SENKE * mass });
        self.senke += (senke - self.senke).clamp(-0.45 * dt, if gang { 1.25 } else { 1.1 } * dt);
        if self.senke > 1e-4 {
            let mut p = g.get_bone_global_pose(1);
            p.origin.y -= self.senke / gross;
            g.set_bone_global_pose(1, p);
        }
        // The clip leaves room for the shoes on level ground. On steps
        // the hips give way to the lower shoe, the hem to the higher one.
        if let Some(rock) = self.rock {
            let hoch = self.grund[0].max(self.grund[1]);
            let ziel = if gang { ((self.senke + hoch) / gross - 0.045).clamp(0., 0.21) } else { 0. };
            self.saum += (ziel - self.saum).clamp(-0.65 * dt, 1.6 * dt);
            if self.saum > 1e-4 {
                for i in rock {
                    let mut p = g.get_bone_global_pose(i);
                    // The two panels carry 77 percent of the hem (glb.py).
                    p.origin.y += self.saum / 0.77;
                    g.set_bone_global_pose(i, p);
                }
            }
        }
        let um = welt.affine_inverse();
        let lot = richtung(um.basis * Vector3::UP, Vector3::UP);
        for k in 0..n {
            let l = &mut self.glieder[k];
            if self.senke > 1e-4 {
                l.schuh = g.get_bone_global_pose(l.knochen[2]);
            }
            beuge(&mut g, l, um * l.ziel, lot);
            // Where they really are: a leg may be too short for its place.
            self.zehen[k] = welt * g.get_bone_global_pose(l.knochen[3]).origin;
        }
    }
}
/// Puts the ankle to this place, seen from the skeleton, and turns the foot about the plumb line. Thigh and calf keep their length, the knee its side.
fn beuge(g: &mut Gd<Skeleton3D>, bein: &mut Glied, mut ziel: Vector3, lot: Vector3) {
    let [ober, unter, fuss, _] = bein.knochen;
    let [mut o, mut u] = [ober, unter].map(|i| g.get_bone_global_pose(i));
    let (mut f, gier) = (bein.schuh, bein.gier);
    let (h, k, a) = (o.origin, u.origin, f.origin);
    let (l1, l2) = ((k - h).length(), (a - k).length());
    if l1 < 1e-3 || l2 < 1e-3 {
        return;
    }
    let seite = |z: Vector3| {
        let v = richtung(z - h, Vector3::DOWN);
        let x = (k - h) - v * (k - h).dot(v);
        (v, x)
    };
    // Which way the knee points is only to be seen while it is bent.
    let (alt, x) = seite(a);
    let gebeugt = ((x.length() / (l1 + l2) - 0.02) / 0.05).clamp(0., 1.);
    if gebeugt > 0.99 {
        bein.pol = richtung(o.basis.inverse() * x, bein.pol);
    }
    if (ziel - a).length_squared() < 1e-8 && gier.abs() < 1e-3 {
        return;
    }
    let merk = o.basis * bein.pol;
    let merk = richtung(merk - alt * merk.dot(alt), Vector3::BACK);
    let x = richtung(x, merk);
    let pol = if gebeugt > 0.99 { x } else { richtung(merk * (1. - gebeugt) + x * gebeugt, merk) };
    let mut v = ziel - h;
    // Going downhill, the hips can lag behind a landing by a frame.
    // Finish reaching straight down. Shortening the whole vector would
    // pull the sole back along the ground on each rise and fall.
    let lang = (l1 + l2) * 0.9995;
    if bein.steht && v.length_squared() > lang * lang {
        let flach = v - lot * v.dot(lot);
        v = flach - lot * (lang * lang - flach.length_squared()).max(0.).sqrt();
    }
    // A leg does not get longer.
    let l = v.length().clamp((l1 - l2).abs() + 1e-3, lang);
    v = richtung(v, Vector3::DOWN);
    ziel = h + v * l;
    // The knee goes along with the leg, and half of the way with the foot.
    let pol = Basis::from_quaternion(Quaternion::from_rotation_arc(alt, v)) * pol;
    let pol = pol.rotated(lot, gier * 0.5);
    let pol = pol - v * pol.dot(v);
    if pol.length() < 1e-4 || !pol.is_finite() {
        return;
    }
    let c = ((l1 * l1 - l2 * l2 + l * l) / (2. * l)).clamp(-l1, l1);
    let k2 = h + v * c + richtung(pol, Vector3::BACK) * (l1 * l1 - c * c).max(0.).sqrt();
    let dreh = |a: Vector3, b: Vector3| Basis::from_quaternion(Quaternion::from_rotation_arc(richtung(a, Vector3::DOWN), richtung(b, Vector3::DOWN)));
    o.basis = dreh(k - h, k2 - h) * o.basis;
    u.basis = dreh(a - k, ziel - k2) * u.basis;
    u.origin = k2;
    f.basis = Basis::from_axis_angle(lot, gier) * f.basis;
    f.origin = ziel;
    for (i, t) in [(ober, o), (unter, u), (fuss, f)] {
        g.set_bone_global_pose(i, t);
    }
}
