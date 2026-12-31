//! The lookout on a watchtower or an outpost: in at the door or up the ladder, out of the hatch, from side to side, and down again.
//! The rules have him at the foot of it the whole time, see regeln/src/ausguck.rs.
use super::*;
use std::f32::consts::{FRAC_PI_4, PI, TAU};

/// How far from the middle of the boards he stands, and how many of the eight sides he goes to: over the last lies the leaf of the hatch.
const RAND: f32 = 1.72;
const SEITEN: i32 = 7;
/// Beside the hatch, where he steps off the ladder.
const DANEBEN: Vector3 = Vector3::new(0.8, 0., 0.8);
/// The pace of the watch.
const GANG: f32 = 0.92;
/// Seconds on the stairs inside the walls.
const TREPPE: f32 = 2.6;
/// So far up he comes to light in a tower that has its stairs inside.
const STUBE: f32 = 4.4;
/// The body was drawn for a ladder of 72 degrees, these lean at 75.
const LEHNT: f32 = -0.052;
/// The rules think again every half minute: a gap as short as this is not the end of the watch.
const PAUSE: f32 = 0.4;

#[derive(Clone, Copy, PartialEq)]
enum Wo {
    /// Before the door or on the way to the ladder, then on the stairs.
    Unten,
    Auf,
    Oben,
    Ab,
    /// Down the stairs again.
    Treppe,
}
pub(super) struct Ausguck {
    turm: u32,
    wo: Wo,
    /// In the frame of the tower.
    ort: Vector3,
    blick: f32,
    /// Where to over the boards, the last first.
    weg: Vec<Vector3>,
    seite: i32,
    /// Seconds he still looks out over this side, or is on the stairs.
    noch: f32,
    schau: f32,
    /// How often he has moved on.
    folge: u32,
    fehlt: f32,
    geht: bool,
    pub(super) eile: f32,
    /// Where the rules went while he was coming down.
    spur: std::collections::VecDeque<Vector3>,
}
/// What the tower says about somebody.
pub(super) enum Hoch {
    Nein,
    /// Indoors, or on the way through the door.
    Drin(u32),
    /// To be seen there, like this.
    Da(Mensch),
    /// Down again, and this is the way the rules have gone meanwhile.
    Herunter(std::collections::VecDeque<Vector3>),
}
fn los(id: u32, n: u32) -> f32 {
    ((id.wrapping_mul(2654435761) ^ n.wrapping_mul(2246822519)).wrapping_mul(3266489917) >> 16) as f32 / 65536.
}
fn seite(k: i32) -> Vector3 {
    let w = k as f32 * FRAC_PI_4;
    Vector3::new(w.sin(), 0., w.cos()) * RAND
}
fn bogen(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}
impl Ausguck {
    /// One picture on over the boards. True once there.
    fn gehe(&mut self, v: f32, dt: f32) -> bool {
        let mut rest = v * dt;
        while let Some(&z) = self.weg.last() {
            let d = Vector2::new(z.x - self.ort.x, z.z - self.ort.z);
            let l = d.length();
            if l > rest {
                self.ort += Vector3::new(d.x, 0., d.y) * (rest / l);
                self.drehe(d.x.atan2(d.y), dt);
                self.geht = true;
                return false;
            }
            (self.ort.x, self.ort.z) = (z.x, z.z);
            rest -= l;
            self.weg.pop();
        }
        self.geht = false;
        true
    }
    fn drehe(&mut self, soll: f32, dt: f32) -> bool {
        let d = bogen(soll - self.blick);
        self.blick = bogen(self.blick + (d * (dt * 6.).min(1.)).clamp(-3.2 * dt, 3.2 * dt));
        d.abs() < 0.06
    }
    /// Round along the parapet, never across the hatch.
    fn nach(&mut self, ziel: i32) {
        let s = (ziel - self.seite).signum();
        self.weg = (1..=(ziel - self.seite).abs()).rev().map(|k| seite(self.seite + s * k)).collect();
        self.seite = ziel;
    }
}
impl Figur {
    pub(super) fn auf_dem_turm(&mut self, m: &Mensch, welt: &Welt, haeuser: &Haeuser, dt: f32) -> Hoch {
        let ruft = welt.auf_ausguck(m);
        // First out of the last door, and to where the rules have him.
        if self.ausguck.is_none() && (ruft.is_none() || self.gang.is_some()) {
            return Hoch::Nein;
        }
        let id = self.ausguck.as_ref().map(|a| a.turm).or(ruft).unwrap_or(0);
        let stelle = |h: &crate::haeuser::Haus, n: &str| h.plan.bau.plaetze.iter().find(|p| p.name == n).map(|p| Vector3::from_array(p.ort));
        let h = haeuser.alle.get(&id);
        let Some((h, [fuss, luke, mitte])) = h.and_then(|h| Some((h, [stelle(h, "fuss")?, stelle(h, "luke")?, stelle(h, "wache")?]))) else {
            self.ausguck = None;
            return Hoch::Nein;
        };
        // Whoever has a sword before his chest has come down already.
        if m.gegner.is_some() || m.tot().is_some() {
            self.ausguck = None;
            return Hoch::Nein;
        }
        let innen = h.plan.bau.blatt.is_some();
        let jetzt = self.jetzt;
        let a = self.ausguck.get_or_insert_with(|| {
            // After loading, or a leap in time, he has been up there for a while.
            let lange = m.seit > 12. || self.lage.is_none_or(|l| l.0.distance_to(jetzt) > 6.);
            let k = (los(m.id, m.plan().len() as u32) * SEITEN as f32) as i32;
            let (ort, blick) = match self.lage {
                Some((p, b, _)) if !lange => (h.lage.affine_inverse() * p, bogen(b - h.lage.basis.get_euler().y)),
                _ => (seite(k) + mitte, k as f32 * FRAC_PI_4),
            };
            if lange && innen {
                self.drin = Some(id);
            }
            let (wo, noch) = if lange { (Wo::Oben, 4.) } else { (Wo::Unten, TREPPE) };
            Ausguck { turm: id, wo, ort, blick, weg: vec![], seite: k, noch, schau: 0., folge: 0, fehlt: 0., geht: false, eile: 1., spur: Default::default() }
        });
        a.fehlt = if ruft == Some(id) { 0. } else { a.fehlt + dt };
        let ruhe = a.fehlt < PAUSE;
        a.eile = if !ruhe && welt.alarm() { 1.7 } else { 1. };
        if !ruhe && a.spur.back().is_none_or(|p| p.distance_to(jetzt) > 0.4) {
            a.spur.push_back(jetzt);
        }
        // The line of the ladder, as far as anybody sees him on it.
        let anfang = if innen { luke + (fuss - luke) * ((luke.y - STUBE) / luke.y) } else { fuss };
        a.geht = false;
        match a.wo {
            Wo::Unten | Wo::Treppe if innen => {
                // On the way in the door has him first.
                if !ruhe && (a.wo == Wo::Unten || a.noch <= 0.) {
                    return Hoch::Herunter(self.ausguck.take().unwrap().spur);
                }
                if self.gang.is_none() && self.drin == Some(id) {
                    a.noch -= dt * a.eile;
                    if a.wo == Wo::Unten && a.noch <= 0. {
                        (a.wo, a.ort, a.blick) = (Wo::Auf, anfang, PI);
                    }
                }
                return Hoch::Drin(id);
            }
            Wo::Unten | Wo::Treppe => {
                if !ruhe {
                    return Hoch::Herunter(self.ausguck.take().unwrap().spur);
                }
                a.weg = vec![fuss];
                if a.gehe(GANG, dt) && a.drehe(PI, dt) {
                    a.wo = Wo::Auf;
                }
                a.ort.y = welt.boden_hoehe([(h.lage * a.ort).x, (h.lage * a.ort).z]) - h.lage.origin.y;
            }
            Wo::Auf | Wo::Ab => {
                let auf = a.wo == Wo::Auf;
                let weg = if auf { luke } else { anfang } - a.ort;
                let s = regeln::bauen::KLETTERT * a.eile * dt;
                a.drehe(PI, dt);
                if weg.length() > s.max(0.004) {
                    a.ort += crate::formen::richtung(weg, Vector3::ZERO) * s;
                    if auf && !ruhe {
                        a.wo = Wo::Ab;
                    }
                } else if auf {
                    a.ort = luke;
                    (a.wo, a.seite, a.weg, a.noch) = (Wo::Oben, 1, vec![seite(1), DANEBEN], 5.);
                } else {
                    a.ort = anfang;
                    (a.wo, a.noch) = (Wo::Treppe, if innen { TREPPE * 0.6 } else { 0. });
                }
            }
            Wo::Oben => {
                a.ort.y = mitte.y;
                let zurueck = Vector3::new(luke.x, 0., luke.z);
                let auf_dem_weg = a.weg.first() == Some(&zurueck) || a.weg.is_empty() && Vector2::new(a.ort.x - luke.x, a.ort.z - luke.z).length() < 0.01;
                if !ruhe && !auf_dem_weg {
                    a.nach(1);
                    a.weg.splice(0..0, [zurueck, DANEBEN]);
                } else if ruhe && auf_dem_weg {
                    // Called back before he was on the ladder.
                    a.weg = vec![seite(1), DANEBEN];
                }
                if a.gehe(GANG * a.eile, dt) {
                    if !ruhe {
                        if a.drehe(PI, dt) {
                            a.wo = Wo::Ab;
                        }
                    } else {
                        // Along the edge of the wood, and back.
                        a.schau += dt;
                        let hin = a.seite as f32 * FRAC_PI_4 + 0.34 * (a.schau * 0.42 + m.id as f32).sin();
                        a.drehe(hin, dt * 0.6);
                        a.noch -= dt;
                        if a.noch <= 0. {
                            a.folge += 1;
                            a.noch = 6. + 9. * los(m.id, a.folge);
                            let weit = 1 + (los(a.folge, m.id) * 2.4) as i32;
                            let ziel = if los(m.id ^ 77, a.folge) < 0.5 { a.seite - weit } else { a.seite + weit };
                            a.nach(if (0..SEITEN).contains(&ziel) { ziel } else { (2 * a.seite - ziel).clamp(0, SEITEN - 1) });
                        }
                    }
                }
            }
        }
        let haltung = match a.wo {
            Wo::Auf => Haltung::Steigen,
            Wo::Ab => Haltung::Absteigen,
            _ if a.geht => Haltung::Gehen,
            _ => Haltung::Stehen,
        };
        // On the rungs the movement of the ladders at the wall.
        let plan = if a.klettert() { [Tun::Steig(m.ort, a.wo == Wo::Auf)].into() } else { Default::default() };
        let tempo = if a.geht { GANG * a.eile } else { 0. };
        Hoch::Da(m.anders(|x| {
            (x.drin, x.haltung, x.tempo, x.hoch) = (None, haltung, tempo, 0.);
            x.neuer_plan(plan);
            x.pfad_nehmen(vec![]);
        }))
    }
}
impl Ausguck {
    fn klettert(&self) -> bool {
        matches!(self.wo, Wo::Auf | Wo::Ab)
    }
    /// Where he is to be seen, which way he looks and how far he leans; nothing as long as the door has him.
    pub(super) fn lage(&self, haeuser: &Haeuser) -> Option<(Vector3, f32, f32)> {
        let h = haeuser.alle.get(&self.turm)?;
        Some((h.lage * self.ort, self.blick + h.lage.basis.get_euler().y, if self.klettert() { LEHNT } else { 0. }))
    }
    /// On the level boards, not on the grass.
    pub(super) fn auf_brettern(&self) -> bool {
        self.wo == Wo::Oben
    }
}
