//! The scaffold at a site: where it stands, how high its boards are, and where one climbs it. The picture asks here as well.
use super::{Art, Art::*, Bau, KLETTERT};
use crate::leute::{Haltung, Mensch, Tun, Wirkung};
use crate::{Ort, Welt, abstand};
use std::f32::consts::PI;

/// Which sites get one, and how far its middle stands from theirs: behind the house, or before a wall that grows to stone.
/// So far that the beams of the upper floor pass its poles. With `true` it is the narrow, high one for a tower.
const GERUESTE: [(Art, f32, bool); 14] = [
    (Wohnhaus, -5.4, false),
    (Handwerkerhaus, -6.3, false),
    (Bauernhof, -7.75, false),
    (Taverne, -7.2, false),
    (Gaestehaus, -5.95, false),
    (Lager, -5.8, false),
    (Muehle, -4.9, false),
    (Wachturm, -3.4, true),
    (Vorposten, -3.5, true),
    (Glockenturm, -2.85, true),
    (Kapelle, -3.1, true),
    (Mauer, 1.75, false),
    (Tor, 2.6, false),
    (Eckturm, 2.6, false),
];
/// While so much of the house stands. The boards want a wall behind them, and they are gone before the door is hung.
const STEHT: [f32; 2] = [0.16, 0.94];
/// Somebody works on it only while there is a wall to work on and no roof above it yet.
const BELEGT: [f32; 2] = [0.24, 0.72];
/// The boards of its floors, `zimmerei::baustelle`. The foot of the ladder and the place on the boards, seen with the wall behind.
pub const LAGEN: [f32; 4] = [2.088, 4.141, 6.194, 8.247];
const LEITER: Ort = [-1.986, 1.3];
const PLATZ: Ort = [-1.6, 0.3];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geruest {
    pub ort: Ort,
    /// Away from the wall.
    pub dreh: f32,
    pub turm: bool,
    /// The floor that is of use just now.
    pub boden: f32,
}
impl Geruest {
    pub fn welt(&self, p: Ort) -> Ort {
        let (s, c) = self.dreh.sin_cos();
        [self.ort[0] + p[0] * c + p[1] * s, self.ort[1] - p[0] * s + p[1] * c]
    }
    /// Foot of the ladder, head of it at the edge of the boards, and where one stands up there. In the frame of the scaffold.
    pub fn leiter(&self) -> [Ort; 3] {
        let x = if self.turm { -0.72 } else { LEITER[0] };
        [[x, LEITER[1]], [x, LEITER[1] - 0.15 * self.boden], [if self.turm { 0. } else { PLATZ[0] }, PLATZ[1]]]
    }
    /// Seconds from the ground to the place on the boards.
    pub fn zeit(&self) -> f32 {
        let [fuss, kopf, platz] = self.leiter();
        (self.boden.hypot(fuss[1] - kopf[1]) + abstand(kopf, platz)) / KLETTERT
    }
    /// The floor this man set out for. The wall may have grown past the next one since.
    pub fn sein(self, m: &Mensch) -> Self {
        let t = m.plan().iter().find_map(|t| if let Tun::Tu(Haltung::Steigen | Haltung::Absteigen, t, _) = t { Some(*t) } else { None });
        let ab = |boden: f32| (Self { boden, ..self }.zeit() - t.unwrap_or(0.)).abs();
        let boden = LAGEN.into_iter().min_by(|a, b| ab(*a).total_cmp(&ab(*b))).filter(|_| t.is_some()).unwrap_or(self.boden);
        Self { boden, ..self }
    }
    /// Whoever wants up there, is up there or on his way down.
    fn traegt(&self, m: &Mensch, id: u32) -> bool {
        let will = |t: &Tun| matches!(t, Tun::Tu(Haltung::Decken, _, Wirkung::Bauen(i)) if *i == id);
        m.plan().iter().any(will) || matches!(m.haltung, Haltung::Decken | Haltung::Absteigen) && abstand(m.ort, self.fuss()) < 0.4
    }
    pub fn fuss(&self) -> Ort {
        self.welt(self.leiter()[0])
    }
}
impl Bau {
    /// Where the scaffold of this site stands, whether it is up or not.
    pub fn geruest(&self) -> Option<Geruest> {
        let &(_, z, turm) = GERUESTE.iter().find(|g| g.0 == self.art)?;
        // Up with the wall: a tower is as high as its masons have got, a house has two floors.
        let hoch = (self.fortschritt() - BELEGT[0]) / (BELEGT[1] - BELEGT[0]) * if turm { 4. } else { 2.4 };
        let boden = LAGEN[(hoch.max(0.) as usize).min(if turm { 3 } else { 1 })];
        Some(Geruest { ort: self.welt([0., z]), dreh: self.dreh + if z < 0. { PI } else { 0. }, turm, boden })
    }
    /// From when to when it is up. Of use to the carpenters only for the part between the wall and the roof.
    fn geruest_zeit(&self, g: &Geruest) -> [f32; 2] {
        // Behind some houses the roofer sets his ladder: it makes room for him.
        let dach = self.dach.as_ref().is_some_and(|d| abstand(d.fuss, g.ort) < 3.6);
        [if self.wehr.is_some() { 0.04 } else { STEHT[0] }, if dach { BELEGT[1] - 0.03 } else { STEHT[1] }]
    }
}
impl Welt {
    /// The scaffold of this site while it is up. There is none where the neighbours leave no room for it.
    pub fn geruest(&self, b: &Bau) -> Option<Geruest> {
        // A palisade is put up from the ground.
        let g = b.geruest().filter(|_| !b.abriss() && !b.fertig() && (b.wehr.is_none() || b.stufe > 0))?;
        let [von, bis] = b.geruest_zeit(&g);
        // Nobody takes it away from under somebody's feet, or before him who is on his way.
        if b.fortschritt() < von || b.fortschritt() >= bis && !self.leute.iter().any(|m| g.traegt(m, b.id)) {
            return None;
        }
        let breit = if g.turm { 1.5 } else { 2.9 };
        let zu = |p: Ort| self.bauten.iter().any(|h| h.id != b.id && !h.art.reihe() && h.fortschritt() > 0. && h.drin(g.welt(p), 0.1));
        let voll = b.wehr.is_none() && [-1., 0., 1.].iter().any(|r| zu([r * breit, 0.6]));
        (!voll).then_some(g)
    }
    /// The same if there is work on it for one, and its ladder can be reached.
    pub(crate) fn geruest_ruft(&self, b: &Bau) -> Option<Geruest> {
        let g = self.geruest(b).filter(|_| b.wehr.is_none() && (BELEGT[0]..BELEGT[1] - 0.05).contains(&b.fortschritt()))?;
        self.karte.frei(g.fuss()).then_some(g)
    }
}
