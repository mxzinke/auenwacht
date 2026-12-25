//! What the lord calls out in the middle of a fight, and the breath a band takes before it comes again.
use crate::bauen::Art::*;
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wirkung};
use crate::{Ort, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Seconds they stand together and shout before they come a second time.
const ATEM: f32 = 13.;
/// So far off they do it.
const ABSTAND: f32 = 31.;
/// Holding means: not further than this from the spot.
const HALTEN: f32 = 13.;
/// Who is called back in time is whole again after so many hours.
const KRATZER: u8 = 6;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum Kampfart {
    #[default]
    Frei,
    /// Shield to shield: they stay where they stand and take less.
    Halten,
    /// After them: harder blows, and fewer thoughts about the own head.
    Drauf,
}
impl Welt {
    /// There is fighting, or there will be in a moment: a raid, a hunt for the loot, or our own storm on a camp.
    pub fn gefecht(&self) -> bool {
        self.alarm() || self.verfolgung() || self.lagersturm()
    }
    fn lagersturm(&self) -> bool {
        self.banden.iter().any(|b| b.lager.is_some() && self.leute.iter().any(|m| m.rolle == Rolle::Raeuber(b.id) && m.gegner.is_some()))
    }
    pub(crate) fn kampfart_setzen(&mut self, art: Kampfart) -> bool {
        if !self.gefecht() {
            return false;
        }
        self.kampfart = if self.kampfart == art { Kampfart::Frei } else { art };
        for i in 0..self.leute.len() {
            if self.ist_wache(&self.leute[i]) && self.leute[i].gegner.is_none() && !matches!(self.leute[i].plan.front(), Some(Tun::Tu(Haltung::Schuss, ..))) {
                self.neu_planen(i);
            }
        }
        true
    }
    /// Whoever bleeds goes home now, not only when he can hardly stand. It counts for the rest of the night.
    pub(crate) fn schone(&mut self) -> bool {
        if !self.gefecht() {
            return false;
        }
        self.schonen = !self.schonen;
        if self.schonen {
            for i in 0..self.leute.len() {
                if self.ist_wache(&self.leute[i]) {
                    self.verwundet(i);
                }
            }
        }
        true
    }
    pub(crate) fn wundgrenze(&self) -> (f32, u8) {
        if self.schonen { (0.62, KRATZER) } else { (crate::truppe::WUND, crate::truppe::BETT) }
    }
    /// How hard this one hits, and how much of a blow gets through to them.
    pub(crate) fn wucht(&self, m: &Mensch) -> f32 {
        match self.kampfart {
            _ if m.rolle != Rolle::Dorf => 1.,
            Kampfart::Frei => 1.,
            Kampfart::Halten => 0.92,
            Kampfart::Drauf => 1.3,
        }
    }
    pub(crate) fn deckung(&self, m: &Mensch) -> f32 {
        match self.kampfart {
            _ if m.rolle != Rolle::Dorf => 1.,
            Kampfart::Frei => 1.,
            // A shield counts for as much as the one beside it.
            Kampfart::Halten if self.leute.iter().any(|x| x.id != m.id && x.id != 0 && x.rolle == Rolle::Dorf && x.drin.is_none() && abstand(x.ort, m.ort) < 5. && self.ist_wache(x)) => 0.5,
            Kampfart::Halten => 0.8,
            Kampfart::Drauf => 1.25,
        }
    }
    /// Where they hold: where the lord has sent them, else behind the gate, else at the door of the castle.
    pub fn halteplatz(&self, m: &Mensch) -> Option<(Ort, f32)> {
        if self.kampfart != Kampfart::Halten || self.verfolgung() {
            return None;
        }
        let tor = || {
            let b = self.banden.iter().find(|b| b.stuermt())?;
            let t = b.tor.or(b.ziel).and_then(|t| self.bau(t)).filter(|t| t.haelt())?;
            Some(t.welt([0., -self.aussen(t) * 4.]))
        };
        let o = m.posten.or_else(tor).unwrap_or_else(|| {
            let t = self.bauten.iter().find(|b| b.art == Burg).unwrap_or(&self.bauten[0]).tuer();
            [t[0], t[1] + 1.5]
        });
        Some((o, HALTEN))
    }
    /// Which robbers a guard leaves alone for now: those who sit at their fire, and those who only shout.
    pub(crate) fn laesst(&self, f: &Mensch) -> bool {
        let Rolle::Raeuber(b) = f.rolle else { return false };
        f.gegner.is_none() && self.banden.iter().any(|x| x.id == b && (x.rast && !x.verfolgt || x.wartet || x.atem > 0. && self.kampfart != Kampfart::Drauf))
    }
    /// A third of them down: they fall back once, count heads, and come again.
    pub(crate) fn zweite_welle(&mut self, dt: f32) {
        for k in 0..self.banden.len() {
            let b = &self.banden[k];
            if !b.stuermt() || !b.gegenwehr && b.atem <= 0. && !b.gesammelt {
                // Arrows from the wall count as well.
                if !b.stuermt() || b.tor.is_none() {
                    continue;
                }
            }
            let rolle = Rolle::Raeuber(b.id);
            if b.atem > 0. {
                let steht = self.leute.iter().filter(|m| m.rolle == rolle && m.tot.is_none()).all(|m| m.gegner.is_none() && abstand(m.ort, b.sammelplatz) < 7.);
                let gestellt = self.leute.iter().any(|m| m.rolle == rolle && m.gegner.is_some());
                let b = &mut self.banden[k];
                // The breath begins when all of them are there; whoever is caught at it fights.
                b.atem -= if steht || b.atem < ATEM - 0.1 { dt } else { 0.04 * dt };
                if b.atem <= 0. || gestellt && b.atem < ATEM - 6. {
                    b.atem = 0.;
                    self.neu_bande(rolle);
                }
                continue;
            }
            let lebt = self.leute.iter().filter(|m| m.rolle == rolle && m.tot.is_none()).count() as u16;
            if b.gesammelt || b.koepfe < 4 || lebt * 4 > b.koepfe * 3 {
                continue;
            }
            // Not with the trunk halfway to the gate.
            if let Some(t) = b.tor.and_then(|t| self.bau(t)) && b.geraet[0].is_none_or(|g| abstand(g.0, t.ort) > 5.) {
                continue;
            }
            let vorn = self.leute.iter().filter(|m| m.rolle == rolle && m.tot.is_none()).map(|m| m.ort).fold([0.; 2], |s, o| [s[0] + o[0] / lebt as f32, s[1] + o[1] / lebt as f32]);
            let mitte = b.tor.and_then(|t| self.bau(t)).map_or(vorn, |t| t.ort);
            let d = abstand(b.start, mitte).max(1.);
            let r = ABSTAND.min(d);
            let platz = [mitte[0] + (b.start[0] - mitte[0]) / d * r, mitte[1] + (b.start[1] - mitte[1]) / d * r];
            let platz = self.karte.nah(platz).map_or(platz, crate::Land::ort);
            let b = &mut self.banden[k];
            (b.gesammelt, b.atem, b.sammelplatz) = (true, ATEM, platz);
            self.neu_bande(rolle);
        }
        if (self.kampfart != Kampfart::Frei || self.schonen) && !self.gefecht() {
            (self.kampfart, self.schonen) = (Kampfart::Frei, false);
        }
    }
    fn neu_bande(&mut self, rolle: Rolle) {
        for i in 0..self.leute.len() {
            if self.leute[i].rolle == rolle && self.leute[i].tot.is_none() && !self.drinnen(self.leute[i].ort) {
                self.losreissen(i);
            }
        }
    }
    /// Together in the dark: one counts, the others shout.
    pub(crate) fn luft_holen(&self, m: &Mensch, b: &crate::kampf::Bande, p: &mut VecDeque<Tun>) {
        let w = m.id as f32 * 2.4;
        let o = [b.sammelplatz[0] + 2.2 * w.sin(), b.sammelplatz[1] + 2.2 * w.cos()];
        let o = if self.karte.gut(o) { o } else { b.sammelplatz };
        if abstand(m.ort, o) > 1.5 {
            p.push_back(Tun::Renn(o));
        }
        let hin = b.tor.and_then(|t| self.bau(t)).map_or(self.bauten[0].ort, |t| t.ort);
        p.push_back(Tun::Schau(hin));
        p.push_back(Tun::Tu([Haltung::Rufen, Haltung::Zeigen, Haltung::Stehen][m.id as usize % 3], 2.4, Wirkung::Nichts));
    }
}
