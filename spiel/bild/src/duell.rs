//! Two who fight do not stand rooted. Between the blows they circle, who strikes steps in, who is hit gives ground.
//! Only the picture knows of it: in the rules both stay where they are, and at the contact the blades are as far apart
//! as there.
use super::{Figur, Haltung, Leute, Mensch};
use godot::prelude::*;
use regeln::{Ort, Welt, abstand};
use std::collections::HashMap;

/// So much further apart than the blades reach each of the two waits.
const LAUERT: f32 = 0.17;
/// Nobody strays further round than this from where the rules have the two.
const BOGEN: f32 = 0.85;
/// How long it takes to change from one movement into the next.
const BLENDE: f32 = 0.28;

/// How far somebody stands from the place in the rules.
#[derive(Default)]
pub(super) struct Versatz {
    pub ort: Vector3,
    pub dreh: f32,
    /// Metres back from the opponent.
    zurueck: f32,
    /// Ground given in the last hit that the next movement does not know of, and for how long it still counts.
    gegeben: (f32, f32),
    war: Option<Haltung>,
}
/// How a pair has turned round its middle, how fast, and which way it is going.
pub(super) struct Kreis {
    winkel: f32,
    tempo: f32,
    seite: f32,
}
fn weich(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// The step into the blow and out again, by the time of the movement.
fn ausfall(t: f32) -> f32 {
    weich((t - 0.1) / 0.42) * (1. - weich((t - 0.74) / 0.62))
}
impl Versatz {
    /// Whoever is done with fighting comes back to the place in the rules, on his feet or while he falls.
    fn heim(&mut self, m: &Mensch, dt: f32) {
        let weg = match m.haltung {
            Haltung::Tot => self.ort.length() * (1. - (-4. * dt).exp()),
            _ if m.tempo > 0. => 0.8 * dt,
            Haltung::Stehen => 0.35 * dt,
            _ => 0.,
        };
        self.ort = self.ort.move_toward(Vector3::ZERO, weg);
        self.dreh -= self.dreh.clamp(-2.5 * dt, 2.5 * dt);
        (self.zurueck, self.war, self.gegeben) = (0., None, (0., 0.));
    }
    /// How far back he stands now.
    fn weicht(&mut self, m: &Mensch, clip: &str, dt: f32) {
        if self.war == Some(Haltung::Getroffen) && m.haltung != Haltung::Getroffen {
            self.gegeben = (if clip.ends_with("_2") { 0.31 } else { 0.15 }, BLENDE);
        }
        self.war = Some(m.haltung);
        if self.gegeben.1 > 0. {
            let t = dt.min(self.gegeben.1);
            self.zurueck += self.gegeben.0 * t / BLENDE;
            self.gegeben.1 -= t;
        } else if m.haltung != Haltung::Getroffen {
            self.zurueck += (LAUERT - self.zurueck).clamp(-0.42 * dt, 0.42 * dt);
        }
    }
}
impl Leute {
    pub(super) fn duelle(&mut self, welt: &Welt, anteil: f32, dt: f32) {
        let mut paare = vec![];
        for m in &welt.leute {
            let g = m.gegner.and_then(|g| welt.wer(g)).filter(|g| g.gegner == Some(m.id) && g.tot.is_none() && m.tot.is_none());
            // On the wall there is no room for it.
            match g.filter(|g| m.hoch <= 0. && g.hoch <= 0.) {
                Some(g) if m.id < g.id => paare.push((m, g)),
                Some(_) => {}
                None => {
                    if let Some(f) = self.figuren.get_mut(&m.id) {
                        match uebt(m) {
                            Some(puppe) => ueben(f, m, puppe, anteil, dt),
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
            let k = self.kreise.entry((a.id, b.id)).or_insert(Kreis { winkel: 0., tempo: 0., seite: if (a.id + b.id) % 2 == 0 { 1. } else { -1. } });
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
            let platz = |w: f32| {
                let r = ziel(w) * (halb + LAUERT + 0.1);
                [mitte - r, mitte + r].iter().all(|p| {
                    let o = [p.x, p.z];
                    welt.karte_frei(o) && welt.leute.iter().all(|x| x.id == a.id || x.id == b.id || x.drin.is_some() || x.tot.is_some() || abstand(x.ort, o) > 1.05)
                })
            };
            let lauern = a.haltung == Haltung::Stehen && b.haltung == Haltung::Stehen;
            let voraus = k.winkel + k.seite * 0.2;
            if voraus.abs() > BOGEN || !platz(voraus) {
                k.seite = -k.seite;
            }
            let soll = if dritter || !platz(k.winkel) {
                -k.winkel.clamp(-0.5, 0.5)
            } else if lauern && platz(k.winkel + k.seite * 0.2) {
                k.seite * 0.62
            } else {
                0.
            };
            k.tempo += (soll - k.tempo) * (1. - (-7. * dt).exp());
            k.winkel += k.tempo * dt;
            let vor = ziel(k.winkel);
            for (m, s) in [(a, 1.), (b, -1.)] {
                if let Some(f) = self.figuren.get_mut(&m.id) {
                    f.versatz.weicht(m, &f.clip, dt);
                    f.versatz.dreh = k.winkel;
                    f.versatz.ort = mitte - vor * s * halb - if s > 0. { pa } else { pb };
                }
            }
            let zurueck = |id: u32, leute: &HashMap<u32, Figur>| leute.get(&id).map_or(0., |f| f.versatz.zurueck);
            let (za, zb) = (zurueck(a.id, &self.figuren), zurueck(b.id, &self.figuren));
            for (m, s, ich, er) in [(a, 1., za, zb), (b, -1., zb, za)] {
                // The one who strikes follows as far as the other has given way.
                let tritt = if m.haltung == Haltung::Schlag { ausfall(regeln::kampf::schlagzeit(m.seit, anteil, 0.55)) } else { 0. };
                if let Some(f) = self.figuren.get_mut(&m.id) {
                    f.versatz.ort += vor * s * (-ich + (ich + er) * tritt);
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
