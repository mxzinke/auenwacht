//! Two who fight do not stand rooted. They circle and feint, who strikes steps in, who is hit reels and is followed,
//! and now and then a blade meets nothing but air.
//! Only the picture knows of it: in the rules both stay where they are, and at the contact the blades are as far apart
//! as there.
use super::{Figur, Haltung, Leute, Mensch, Schlag};
use godot::prelude::*;
use regeln::kampf::schlagzeit;
use regeln::{Ort, Welt, abstand};
use std::collections::HashMap;

/// So much further apart than the blades reach each of the two waits.
const LAUERT: f32 = 0.17;
/// And so much more once nobody has struck for a while.
const ABSTECHEN: f32 = 0.26;
/// Nobody strays further round than this from where the rules have the two.
const BOGEN: f32 = 1.5;
/// Nor is anybody driven further than this.
const RAUM: f32 = 1.3;
/// How long it takes to change from one movement into the next.
const BLENDE: f32 = 0.28;
/// So long after the last blow the body is on the ground.
const FALL: f32 = 0.85;
/// The leading foot of a lunge comes down.
const AUFTRITT: f32 = 0.47;

/// What becomes of a blow that does not hit.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub(super) enum Weise {
    #[default]
    Deckt,
    Weicht,
}
/// How far somebody stands from the place in the rules.
#[derive(Default)]
pub(super) struct Versatz {
    pub ort: Vector3,
    pub dreh: f32,
    pub weise: Weise,
    /// Metres back from the opponent.
    zurueck: f32,
    /// Ground given in the last hit that the next movement does not know of, and for how long it still counts.
    gegeben: (f32, f32),
    war: Option<Haltung>,
    /// Driven back, or gone after the other one when negative, and how far it is meant to go.
    raum: f32,
    raumziel: f32,
    /// Counts the blows, so that no two fights run alike.
    los: u32,
    /// The time in the blow in the last picture.
    takt: f32,
    /// Where the movement wanted him last, and what is left of a sudden change of mind.
    soll: Vector3,
    rest: Vector3,
}
/// Faster than this nobody lunges. Whatever goes further in one picture is a movement that was cut short.
const SPRUNG: f32 = 4.;
/// How a pair has turned round its middle, how fast, and which way it is going.
pub(super) struct Kreis {
    winkel: f32,
    tempo: f32,
    seite: f32,
    /// Seconds since the last blow, and until they change their mind.
    ruhe: f32,
    sinnt: f32,
    los: u32,
    /// Who feints, and since when.
    finte: Option<(bool, f32)>,
}
fn weich(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// Always the same for the same blow, whatever the picture rate.
fn wurf(a: u32, b: u32) -> f32 {
    let x = (a.wrapping_mul(0x9e37_79b1) ^ b.wrapping_mul(0x85eb_ca6b)).wrapping_mul(0xc2b2_ae35);
    ((x ^ (x >> 15)) >> 8) as f32 / (1u32 << 24) as f32
}
/// The step into the blow and out again, by the time of the movement.
fn ausfall(t: f32) -> f32 {
    weich((t - 0.1) / 0.42) * (1. - weich((t - 0.74) / 0.62))
}
/// Out of the line of the blade and back.
fn beiseite(t: f32) -> f32 {
    weich((t - 0.24) / 0.27) * (1. - weich((t - 0.86) / 0.6))
}
impl Versatz {
    /// When the rules cut a lunge short, the body still has to come back from it.
    fn stelle(&mut self, soll: Vector3, dt: f32) {
        let d = self.soll - soll;
        if d.length() > SPRUNG * dt + 0.03 {
            self.rest += d;
        }
        self.rest *= (-8. * dt).exp();
        (self.soll, self.ort) = (soll, soll + self.rest);
    }
    /// Whoever is done with fighting comes back to the place in the rules on his feet.
    fn heim(&mut self, m: &Mensch, dt: f32) {
        let weg = match m.haltung {
            Haltung::Tot => 2. * dt,
            _ if m.tempo > 0. => 0.8 * dt,
            Haltung::Stehen => 0.35 * dt,
            _ => 0.,
        };
        self.ort = self.ort.move_toward(Vector3::ZERO, weg);
        self.dreh -= self.dreh.clamp(-2.5 * dt, 2.5 * dt);
        (self.soll, self.rest) = (self.ort, Vector3::ZERO);
        (self.zurueck, self.war, self.gegeben) = (0., None, (0., 0.));
        (self.raum, self.raumziel, self.takt, self.weise) = (0., 0., 0., Weise::Deckt);
    }
    /// How far back he stands now.
    fn weicht(&mut self, m: &Mensch, clip: &str, lauert: f32, dt: f32) {
        if self.war == Some(Haltung::Getroffen) && m.haltung != Haltung::Getroffen {
            self.gegeben = (if clip.ends_with("_2") { 0.31 } else { 0.15 }, BLENDE);
        }
        if self.war != Some(m.haltung) {
            self.los += 1;
            self.takt = 0.;
            if m.haltung == Haltung::Abwehr {
                self.weise = if wurf(m.id, self.los) < 0.36 { Weise::Weicht } else { Weise::Deckt };
            }
        }
        self.war = Some(m.haltung);
        if self.gegeben.1 > 0. {
            let t = dt.min(self.gegeben.1);
            self.zurueck += self.gegeben.0 * t / BLENDE;
            self.gegeben.1 -= t;
        } else if m.haltung != Haltung::Getroffen {
            self.zurueck += (lauert - self.zurueck).clamp(-0.55 * dt, 0.55 * dt);
        }
        // A shove goes fast and dies away.
        let fehlt = self.raumziel - self.raum;
        self.raum += fehlt * (1. - (-5.5 * dt).exp());
    }
    fn hinten(&self) -> f32 {
        self.zurueck + self.raum
    }
}
/// The rules lay the fallen where there is room for him. He reels there while he falls, and then lies still.
fn faellt(f: &mut Figur, m: &Mensch, anteil: f32, dt: f32) {
    let t = m.tot().unwrap_or(0.) + anteil * regeln::SCHRITT;
    let (regel, vorher) = (f.vorher.lerp(f.jetzt, anteil), f.blick);
    let bogen = |a: f32| (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    f.versatz.heim(m, dt);
    if let Some((p, blick, _)) = f.lage.filter(|l| t < FALL && f.sichtbar && l.0.distance_squared_to(regel) < 9.) {
        let k = 1. - (dt / (FALL - t)).min(1.);
        let v = (p - regel) * k;
        f.versatz.ort = Vector3::new(v.x, 0., v.z);
        f.versatz.dreh = bogen(blick - vorher[0] - bogen(vorher[1] - vorher[0]) * anteil) * k;
    }
}
impl Leute {
    pub(super) fn duelle(&mut self, welt: &Welt, anteil: f32, dt: f32) {
        let mut paare = vec![];
        for m in &welt.leute {
            let g = m.gegner.and_then(|g| welt.wer(g)).filter(|g| g.gegner == Some(m.id) && g.tot().is_none() && m.tot().is_none());
            // On the wall there is no room for it.
            match g.filter(|g| m.hoch <= 0. && g.hoch <= 0.) {
                Some(g) if m.id < g.id => paare.push((m, g)),
                Some(_) => {}
                None => {
                    if let Some(f) = self.figuren.get_mut(&m.id) {
                        match uebt(m) {
                            Some(puppe) => ueben(f, m, puppe, anteil, dt),
                            None if m.tot().is_some() => faellt(f, m, anteil, dt),
                            None => f.versatz.heim(m, dt),
                        }
                    }
                }
            }
        }
        self.kreise.retain(|k, _| paare.iter().any(|(a, b)| (a.id, b.id) == *k));
        for (a, b) in paare {
            let ort = |id: u32, leute: &HashMap<u32, Figur>| leute.get(&id).map(|f| f.vorher.lerp(f.jetzt, anteil));
            let (Some(pa), Some(pb)) = (ort(a.id, &self.figuren), ort(b.id, &self.figuren)) else { continue };
            let k = self.kreise.entry((a.id, b.id)).or_insert(Kreis {
                winkel: 0.,
                tempo: 0.,
                seite: if (a.id + b.id) % 2 == 0 { 1. } else { -1. },
                ruhe: 0.,
                sinnt: 0.6,
                los: 0,
                finte: None,
            });
            let mitte = (pa + pb) * 0.5;
            let achse = Vector3::new(pb.x - pa.x, 0., pb.z - pa.z);
            let halb = achse.length() * 0.5;
            if halb < 0.2 {
                continue;
            }
            let achse = achse / (2. * halb);
            let ziel = |w: f32| Basis::from_axis_angle(Vector3::UP, w) * achse;
            // Nobody backs into a wall, a bench or a neighbour. With a third at it they keep to their place.
            let dritter = welt.leute.iter().any(|x| x.ziel.is_some_and(|z| z == a.id || z == b.id) && x.id != a.id && x.id != b.id);
            let frei = |p: Vector3| {
                let o = [p.x, p.z];
                welt.karte_frei(o)
                    && !welt.land.im_weg(o, 0.25)
                    && welt.leute.iter().all(|x| x.id == a.id || x.id == b.id || x.drin.is_some() || x.tot().is_some() || abstand(x.ort, o) > 1.05)
            };
            let raum = |id: u32, leute: &HashMap<u32, Figur>| leute.get(&id).map_or(0., |f| f.versatz.raum);
            let schub = (raum(b.id, &self.figuren) - raum(a.id, &self.figuren)) * 0.5;
            let platz = |w: f32, schub: f32| {
                let r = halb + LAUERT + 0.1;
                [schub - r, schub + r].iter().all(|&r| frei(mitte + ziel(w) * r))
            };
            let lauern = a.haltung == Haltung::Stehen && b.haltung == Haltung::Stehen;
            k.ruhe = if lauern { k.ruhe + dt } else { 0. };
            k.sinnt -= dt;
            if k.sinnt <= 0. {
                k.los += 1;
                k.sinnt = 0.7 + 1.9 * wurf(a.id ^ b.id << 7, k.los);
                if wurf(b.id, k.los) < 0.4 {
                    k.seite = -k.seite;
                }
                if k.ruhe > 0.7 && k.finte.is_none() {
                    k.finte = Some((wurf(a.id, k.los) < 0.5, 0.));
                }
            }
            k.finte = k.finte.map(|(w, t)| (w, t + dt)).filter(|f| lauern && f.1 < 0.62);
            let voraus = k.winkel + k.seite * 0.2;
            if voraus.abs() > BOGEN || !platz(voraus, schub) {
                k.seite = -k.seite;
            }
            // Never at the pace of a clock: now they creep, now they are round in three steps.
            let eile = 0.3 + 0.75 * wurf(a.id ^ b.id, k.los) * weich(k.ruhe / 0.5);
            let soll = if dritter || !platz(k.winkel, schub) {
                -k.winkel.clamp(-0.5, 0.5)
            } else if lauern && platz(k.winkel + k.seite * 0.2, schub) {
                k.seite * eile
            } else {
                0.
            };
            k.tempo += (soll - k.tempo) * (1. - (-7. * dt).exp());
            k.winkel += k.tempo * dt;
            let (vor, finte, winkel) = (ziel(k.winkel), k.finte, k.winkel);
            let lauert = LAUERT + if dritter { 0. } else { ABSTECHEN * weich((k.ruhe - 0.45) / 0.7) };
            // How far the blow has come since the last picture, for both of them.
            let mut stand = [(0f32, 0f32); 2];
            for (i, m) in [a, b].into_iter().enumerate() {
                let Some(f) = self.figuren.get_mut(&m.id) else { continue };
                f.versatz.weicht(m, &f.clip, lauert, dt);
                let t = if lauern { 0. } else { schlagzeit(m.seit, anteil, 0.55) };
                stand[i] = (f.versatz.takt, t);
                f.versatz.takt = t;
            }
            let traf = |i: usize, bei: f32| stand[i].0 < bei && stand[i].1 >= bei;
            for (i, m, er, s) in [(0, a, b, 1.), (1, b, a, -1.)] {
                let weise = self.figuren.get(&m.id).map_or(Weise::Deckt, |f| f.versatz.weise);
                if traf(i, 0.55) && !dritter {
                    let weit = match m.haltung {
                        Haltung::Getroffen => 0.42 + 0.3 * wurf(m.id, k.los + 7),
                        Haltung::Abwehr if weise == Weise::Deckt => 0.2,
                        Haltung::Abwehr => 0.1,
                        _ => 0.,
                    };
                    let hinten = |f: &Figur| f.versatz.raumziel + weit;
                    let neu = self.figuren.get(&m.id).map_or(0., hinten);
                    if weit > 0. && neu.abs() < RAUM && frei(mitte - vor * s * (halb + neu + LAUERT + 0.2)) {
                        if let Some(f) = self.figuren.get_mut(&m.id) {
                            f.versatz.raumziel = neu;
                        }
                    }
                }
                // Who has struck goes after him, a moment later.
                if m.haltung == Haltung::Schlag && stand[i].1 > 0.8 {
                    let nach = -self.figuren.get(&er.id).map_or(0., |f| f.versatz.raumziel);
                    if let Some(f) = self.figuren.get_mut(&m.id) {
                        f.versatz.raumziel += (nach - f.versatz.raumziel).clamp(-1.5 * dt, 1.5 * dt);
                    }
                }
            }
            // While nothing happens they come back to where the rules have them, both by the same stretch.
            if lauern || dritter {
                let r = [a.id, b.id].map(|id| self.figuren.get(&id).map_or(0., |f| f.versatz.raumziel));
                let (gemeinsam, offen) = ((r[1] - r[0]) * 0.5, (r[0] + r[1]) * 0.5);
                let d = gemeinsam.clamp(-0.12 * dt, 0.12 * dt);
                let e = offen.clamp(-0.5 * dt, 0.5 * dt);
                for (id, s) in [(a.id, 1.), (b.id, -1.)] {
                    if let Some(f) = self.figuren.get_mut(&id) {
                        f.versatz.raumziel += s * d - e;
                    }
                }
            }
            let sicht = |id: u32, leute: &HashMap<u32, Figur>| leute.get(&id).map_or((0., Weise::Deckt), |f| (f.versatz.hinten(), f.versatz.weise));
            let (za, zb) = (sicht(a.id, &self.figuren), sicht(b.id, &self.figuren));
            for (i, m, er, s, ich, gegen) in [(0, a, b, 1., za, zb), (1, b, a, -1., zb, za)] {
                let t = stand[i].1;
                // The one who strikes follows as far as the other has given way, and too far where nothing stops the blade.
                let tritt = if m.haltung == Haltung::Schlag { ausfall(t) } else { 0. };
                let leer = er.haltung == Haltung::Abwehr && gegen.1 == Weise::Weicht;
                let ueber = if leer { 0.16 * weich((t - 0.5) / 0.2) * (1. - weich((t - 0.85) / 0.5)) } else { 0. };
                let zuckt = finte.filter(|f| f.0 == (i == 0)).map_or(0., |f| 0.27 * (f.1 / 0.62 * std::f32::consts::PI).sin().powi(2));
                let flieht = finte.filter(|f| f.0 != (i == 0)).map_or(0., |f| 0.12 * ((f.1 - 0.12) / 0.5 * std::f32::consts::PI).sin().max(0.));
                let weg = if m.haltung == Haltung::Abwehr && ich.1 == Weise::Weicht { beiseite(t) } else { 0. };
                let quer = Vector3::UP.cross(vor) * if wurf(m.id, 3) < 0.5 { 0.34 } else { -0.34 } * weg;
                let basis = if s > 0. { pa } else { pb };
                if let Some(f) = self.figuren.get_mut(&m.id) {
                    // The gap closes as far as the other one stands from his place, wherever that is.
                    f.versatz.dreh = winkel;
                    let soll = mitte - vor * s * halb - basis + vor * s * (-ich.0 + (ich.0 + gegen.0) * tritt + ueber + zuckt - flieht - 0.16 * weg) + quer;
                    f.versatz.stelle(soll, dt);
                    let fuss = basis + f.versatz.ort;
                    let blick = (vor.x * s).atan2(vor.z * s);
                    if m.haltung == Haltung::Schlag && traf(i, AUFTRITT) {
                        self.schlaege.push(Schlag { was: "ausfall", ort: fuss + vor * s * 0.4, blick });
                    }
                    if m.haltung == Haltung::Getroffen && traf(i, 0.86) || m.haltung == Haltung::Abwehr && traf(i, 0.5) && ich.1 == Weise::Weicht {
                        self.schlaege.push(Schlag { was: "ausfall", ort: fuss - vor * s * 0.2, blick: blick + std::f32::consts::PI });
                    }
                }
            }
        }
    }
}
/// The straw man in front of whoever practises, once they stand there.
fn uebt(m: &Mensch) -> Option<f32> {
    (matches!(m.haltung, Haltung::Schlag | Haltung::Stehen) && super::uebt(m)).then_some(m.blick)
}
/// Straw does not hit back, but one steps in and out all the same.
fn ueben(f: &mut Figur, m: &Mensch, blick: f32, anteil: f32, dt: f32) {
    let v = &mut f.versatz;
    v.zurueck += (2. * LAUERT - v.zurueck).clamp(-0.42 * dt, 0.42 * dt);
    let tritt = if m.haltung == Haltung::Schlag { ausfall(m.seit + anteil * regeln::SCHRITT) } else { 0. };
    v.ort = Vector3::new(blick.sin(), 0., blick.cos()) * (v.zurueck * (tritt - 1.));
    v.dreh = 0.;
}
/// How much higher or lower the ground is there.
pub(super) fn stufe(welt: &Welt, von: Ort, v: Vector3) -> f32 {
    if v == Vector3::ZERO { 0. } else { welt.boden_hoehe([von[0] + v.x, von[1] + v.z]) - welt.boden_hoehe(von) }
}
