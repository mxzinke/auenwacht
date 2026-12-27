//! The scaffold at a site: where it stands, how high its boards are, and where one climbs it. The picture asks here as well.
use super::{Art, Art::*, Bau};
use crate::{Ort, Welt, abstand};
use std::f32::consts::PI;

/// Which sites get one, and how far its middle stands from theirs: behind the house, or before a wall that grows to stone.
/// So far that the beams of the upper floor pass its poles. With `true` it is the narrow, high one for a tower.
const GERUESTE: [(Art, f32, bool); 13] = [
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
const PLATZ: Ort = [-1.6, -0.15];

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
    pub fn fuss(&self) -> Ort {
        self.welt(self.leiter()[0])
    }
}
impl Bau {
    pub fn geruest(&self) -> Option<Geruest> {
        let &(_, z, turm) = GERUESTE.iter().find(|g| g.0 == self.art)?;
        let von = if self.wehr.is_some() { 0.04 } else { STEHT[0] };
        let ort = self.welt([0., z]);
        // It makes room for the ladder of the roofer, where that stands behind the house.
        let bis = if self.dach.as_ref().is_some_and(|d| abstand(d.fuss, ort) < 3.6) { STEHT[1].min(BELEGT[1] - 0.03) } else { STEHT[1] };
        // A palisade is put up from the ground.
        if self.abriss || !(von..bis).contains(&self.fortschritt) || self.wehr.is_some() && self.stufe == 0 {
            return None;
        }
        // Up with the wall: a tower is as high as its masons have got, a house has two floors.
        let hoch = (self.fortschritt - BELEGT[0]) / (BELEGT[1] - BELEGT[0]) * if turm { 4. } else { 2.4 };
        let boden = LAGEN[(hoch.max(0.) as usize).min(if turm { 3 } else { 1 })];
        Some(Geruest { ort, dreh: self.dreh + if z < 0. { PI } else { 0. }, turm, boden })
    }
}
impl Welt {
    /// The scaffold of this site, unless the neighbours leave no room for it.
    pub fn geruest(&self, b: &Bau) -> Option<Geruest> {
        let g = b.geruest()?;
        let breit = if g.turm { 1.5 } else { 2.9 };
        let zu = |p: Ort| self.bauten.iter().any(|h| h.id != b.id && !h.art.reihe() && h.fortschritt > 0. && h.drin(g.welt(p), 0.1));
        let voll = b.wehr.is_none() && [-1., 0., 1.].iter().any(|r| zu([r * breit, 0.6]));
        (!voll).then_some(g)
    }
    /// The same if there is work on it for one, and its ladder can be reached.
    pub(crate) fn geruest_ruft(&self, b: &Bau) -> Option<Geruest> {
        let g = self.geruest(b).filter(|_| b.wehr.is_none() && (BELEGT[0]..BELEGT[1]).contains(&b.fortschritt))?;
        let fuss = g.fuss();
        self.karte.frei(fuss).then_some(g)
    }
}
