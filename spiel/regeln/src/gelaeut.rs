//! The bell tower is rung by hand: who has nothing better to do walks over in time, waits for the hour and pulls the rope.
//! What the bell does then follows from him, see bild/src/glockenturm.rs. Without him it hangs still.
use crate::bauen::{Art::*, Bau};
use crate::leute::{Haltung, Mensch, Tun, Wirkung};
use crate::{Ort, TAG, Welt, abstand};

/// Where the rope hangs in the plan of the tower, and where he stands who pulls it. Also in zimmerei/src/glockenturm.rs.
pub const SEIL: Ort = [-1.525, 1.458];
const PLATZ: Ort = [-1.794, 1.613];
/// Seconds from one pull to the next (`laeuten` in bewegung/arbeit.py), and how many there are.
pub const ZUG: f32 = 2.2;
const ZUEGE: f32 = 7.;
/// So long before the hour somebody is sent for, and nobody comes from further away.
const VORLAUF: f32 = 40.;
const WEIT: f32 = 60.;

impl Welt {
    /// Opens the market and closes it, else noon and the end of the day. Those belong to the church once it has bells.
    fn gelaeut(&self) -> &'static [f32] {
        let kirche = self.kirche().is_some_and(|b| b.fertig());
        match (self.markttag() && self.hat(Marktplatz), kirche) {
            (true, false) => &[8., 12., 17.],
            (true, true) => &[8., 17.],
            (false, false) => &[12., 18.],
            (false, true) => &[],
        }
    }
    /// The hour is near, but has not struck yet.
    fn gleich_laeutets(&self) -> bool {
        // In seconds of steps: by day the calendar goes slower than the legs.
        let (h, sekunden) = (self.stunde(), TAG as f32 / 24. / self.uhrgang() as f32);
        self.gelaeut().iter().any(|g| (0. ..VORLAUF).contains(&((g - h) * sekunden)))
    }
    pub(crate) fn gelaeut_sekunde(&mut self) {
        if !self.gleich_laeutets() || self.alarm() || self.glockenlaeuter().is_some() {
            return;
        }
        let Some(b) = self.bauten.iter().find(|b| b.art == Glockenturm && b.fertig() && !b.abriss) else { return };
        let (id, platz, seil) = (b.id, b.welt(PLATZ), b.welt(SEIL));
        for m in self.helfer(platz, &[]).into_iter().take(6) {
            if self.wer(m).is_none_or(|m| abstand(m.ort, platz) > WEIT) {
                continue;
            }
            let tu = |h, d| Tun::Tu(h, d, Wirkung::Gelaeut(id));
            if self.rufe(m, vec![Tun::Geh(platz), Tun::Schau(seil), tu(Haltung::Stehen, VORLAUF), tu(Haltung::Laeuten, ZUG * ZUEGE)]) {
                return;
            }
        }
    }
    /// He waits for the hour. Over: may he begin?
    pub(crate) fn wartet_auf_die_stunde(&self, m: &Mensch) -> bool {
        m.haltung != Haltung::Laeuten && !self.gleich_laeutets()
    }
    /// Who is at the rope, or on the way there.
    pub fn glockenlaeuter(&self) -> Option<&Mensch> {
        self.leute.iter().find(|m| m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Gelaeut(_)))))
    }
    /// How long somebody has been pulling the rope of this tower.
    pub fn zieht_am_seil(&self, b: &Bau) -> Option<f32> {
        self.leute.iter().find(|m| m.haltung == Haltung::Laeuten && matches!(m.plan.front(), Some(Tun::Tu(_, _, Wirkung::Gelaeut(id))) if *id == b.id)).map(|m| m.seit)
    }
}
