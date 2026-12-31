//! A master builder from the road. He comes with his cart, sleeps in the guest house, drives one big site on for a day's
//! wage, and before he leaves he puts something on a roof that nobody had asked for.
use crate::bauen::{Betrieb, KLETTERT, STEIGT};
use crate::leute::{Fuhre, Haltung, Rolle, Tun, Wer, Wirkung};
use crate::welt::Was;
use crate::wunsch::Rang;
use crate::{Art::*, Bau, Mensch, Ort, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// The first of their faces; what they wear follows from it.
pub const KOPF: u8 = 212;
/// Name and who. What each of them leaves on a roof is in `zimmerei::schmuck`, in the same order.
pub const MEISTER: [(&str, Wer); 3] = [("Meister Schnörkel", Wer::Mann), ("Meisterin Herzele", Wer::Frau), ("Meister Windschief", Wer::Mann)];
/// To make him turn off the road, and then every morning.
pub const HANDGELD: i32 = 40;
pub const TAGELOHN: i32 = 12;
/// How much faster it goes while he stands beside it.
pub const TRIEB: f32 = 2.;
/// Seconds of work that must be left on a site before he looks at it.
const LOHNT: f32 = 125.;
/// Days between two of them.
pub const RUHE: u32 = 3;
/// What an adorned roof does for the mood of everybody, and how many of them count.
pub const ZIERDE: f32 = 0.02;
pub const ZIERDEN: usize = 3;
/// Seconds of work on the roof.
const SCHMUCKZEIT: f32 = 100.;

/// Which of them has this face.
pub fn kopf(gesicht: u8) -> Option<usize> {
    gesicht.checked_sub(KOPF).map(usize::from).filter(|i| *i < MEISTER.len())
}

/// What a master has put on a house, and how much of it is up.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Schmuck {
    pub wer: u8,
    pub stand: f32,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Phase {
    Kommt,
    Baut,
    Schmueckt,
    Geht,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Gast {
    pub wer: u8,
    pub mensch: u32,
    /// The site he is here for, later the house he works on.
    pub bau: u32,
    pub phase: Phase,
    /// Where his cart stands, and which way he left it.
    pub karren: Option<(Ort, f32)>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Baumeister {
    pub da: Option<Gast>,
    /// Whose turn it is.
    pub reihe: u8,
    /// The day the last one left, counted from one.
    pub fort: u32,
}
fn tu(h: Haltung, sek: f32) -> Tun {
    Tun::Tu(h, sek, Wirkung::Nichts)
}
impl Bau {
    /// The place on the roof somebody works at now: the roofer, and later whoever adorns it.
    pub fn dachstelle(&self) -> usize {
        let Some(d) = &self.dach else { return 0 };
        match self.schmuck.filter(|_| self.fertig()) {
            Some(s) => ((d.wege.len() as f32 * s.stand) as usize).min(d.wege.len().saturating_sub(1)),
            None => d.stelle(self.fortschritt()),
        }
    }
}
impl Welt {
    /// The site that needs him most. The church has its own master, and he tolerates nobody beside him.
    fn grossbaustelle(&self) -> Option<&Bau> {
        let rest = |b: &Bau| (1. - b.fortschritt()) * b.muehe();
        self.bauten
            .iter()
            .filter(|b| !b.fertig() && !b.abriss() && !b.art.wehr() && b.kirche.is_none() && b.betrieb != Betrieb::Steht && rest(b) > LOHNT)
            .max_by(|a, b| rest(a).total_cmp(&rest(b)))
    }
    /// Who would come, and for which site. Only where he finds a bed, and not in winter.
    pub fn meister_angebot(&self) -> Option<(u8, u32)> {
        let b = self.baumeister.da.is_none().then(|| self.grossbaustelle())??;
        let geht = self.rang_reicht(Rang::Marktflecken)
            && self.gasthaus().is_some()
            && self.herberge.zimmer.len() < 4
            && self.jahreszeit() != 3
            && (6. ..17.).contains(&self.stunde())
            && (self.baumeister.fort == 0 || self.tag() + 1 >= self.baumeister.fort + RUHE);
        geht.then_some((self.baumeister.reihe, b.id))
    }
    pub(crate) fn meister_rufen(&mut self) -> bool {
        let Some((wer, bau)) = self.meister_angebot().filter(|_| self.taler >= HANDGELD) else { return false };
        self.meistergeld(HANDGELD);
        let von = self.eingang();
        let (name, was) = MEISTER[wer as usize];
        let mensch = self.mensch(name, was, 0, Rolle::Fremder, von, KOPF + wer);
        if let Some(m) = self.leute.iter_mut().find(|m| m.id == mensch) {
            m.fuhre = Fuhre::Karre;
        }
        self.einquartieren(mensch);
        self.baumeister.reihe = (wer + 1) % MEISTER.len() as u8;
        self.baumeister.da = Some(Gast { wer, mensch, bau, phase: Phase::Kommt, karren: None });
        true
    }
    /// The one place where he is paid.
    fn meistergeld(&mut self, n: i32) {
        self.bucht(crate::kasse::Posten::Bauen, -n);
    }
    pub fn ist_meister(&self, id: u32) -> bool {
        self.baumeister.da.as_ref().is_some_and(|g| g.mensch == id)
    }
    /// Work on this site goes so much faster just now.
    pub fn meister_treibt(&self, bau: u32) -> f32 {
        let da = self.baumeister.da.as_ref().filter(|g| g.phase == Phase::Baut && g.bau == bau);
        let steht = da.and_then(|g| self.wer(g.mensch)).is_some_and(|m| {
            m.drin.is_none()
                && self.bau(bau).is_some_and(|b| {
                    let [x, z] = b.art.plan().mass;
                    abstand(b.ort, m.ort) < x.hypot(z) / 2. + 5.
                })
        });
        if steht { TRIEB } else { 1. }
    }
    pub fn geschmueckt(&self) -> usize {
        self.bauten.iter().filter(|b| b.schmuck.is_some_and(|s| s.stand >= 1.)).count()
    }
    /// Once an hour: wages in the morning, and whoever is gone is gone.
    pub(crate) fn meister_stunde(&mut self, h: u32) {
        let Some(g) = self.baumeister.da.clone() else { return };
        let Some(ort) = self.wer(g.mensch).filter(|m| m.tot().is_none() && !m.fort).map(|m| m.ort) else {
            self.baumeister.da = None;
            self.baumeister.fort = self.tag() + 1;
            return;
        };
        // No site, no day's work.
        if h == 7 && g.phase == Phase::Baut && self.bau(g.bau).is_some_and(|b| !b.abriss()) {
            if self.taler >= TAGELOHN {
                self.meistergeld(TAGELOHN);
            } else {
                // No thalers, no roof. He is not even angry.
                self.meister_phase(Phase::Geht);
                self.melde(Was::Meister(g.wer, 3), ort);
            }
        }
    }
    fn meister_phase(&mut self, phase: Phase) {
        if let Some(g) = &mut self.baumeister.da {
            g.phase = phase;
        }
    }
    /// The house he will adorn: the one he has just seen finished, else a good one near the market.
    fn schmuckhaus(&self, bau: u32) -> Option<u32> {
        let passt = |b: &&Bau| b.fertig() && !b.abriss() && b.schmuck.is_none_or(|s| s.stand < 1.);
        let dach = [Gaestehaus, Taverne, Handwerkerhaus, Wohnhaus, Bauernhof];
        if let Some(b) = self.bau(bau).filter(passt).filter(|b| dach.contains(&b.art)) {
            return Some(b.id);
        }
        let m = self.bauten.iter().find(|b| b.art == Marktplatz).unwrap_or(&self.bauten[0]).ort;
        // What everybody passes comes before what one person lives in.
        let weg = |b: &Bau| abstand(b.ort, m) + 15. * dach.iter().position(|a| *a == b.art).unwrap_or(9) as f32;
        self.bauten.iter().filter(passt).filter(|b| dach.contains(&b.art)).min_by(|a, b| weg(a).total_cmp(&weg(b))).map(|b| b.id)
    }
    /// Beside a house, a little off the wall: `n` of twelve.
    fn drumherum(&self, b: &Bau, n: usize, weit: f32) -> Option<Ort> {
        let (s, k) = (n as f32 * std::f32::consts::TAU / 12.).sin_cos();
        let [x, z] = b.art.plan().mass;
        let r = (x / 2. / s.abs().max(0.01)).min(z / 2. / k.abs().max(0.01)) + weit;
        let o = b.welt([r * s, r * k]);
        self.karte.nah_ort(o).filter(|p| abstand(*p, o) < 3. && !self.bauten.iter().any(|x| abstand(x.ort, *p) < 25. && x.drin(*p, 0.6)))
    }
    pub(crate) fn baumeister_plan(&mut self, m: &Mensch) -> Option<VecDeque<Tun>> {
        let g = self.baumeister.da.clone().filter(|g| g.mensch == m.id)?;
        let h = self.stunde();
        // Nobody sets out with a cart in the evening. Once it is rolling, it rolls.
        let abends = match g.phase {
            Phase::Kommt => 99.,
            Phase::Geht => {
                if g.karren.is_some() {
                    17.
                } else {
                    99.
                }
            }
            _ => 20.,
        };
        if abends < 99. && !(6.3..abends).contains(&h) {
            if let Some(p) = self.nachtquartier(m, Some(6.4)) {
                return Some(p);
            }
            // The guest house is gone: he crawls under his cart.
            return Some(VecDeque::from([Tun::Bis(Haltung::Liegen, 6.4)]));
        }
        let mut p = VecDeque::new();
        match g.phase {
            Phase::Kommt => {
                let Some(b) = self.bau(g.bau).cloned() else {
                    self.meister_phase(Phase::Geht);
                    return Some(VecDeque::from([tu(Haltung::Suchen, 4.)]));
                };
                let ort = [0, 1, 11, 2, 10, 3, 9, 4, 8, 5, 7, 6].into_iter().find_map(|n| self.drumherum(&b, n, 2.6)).unwrap_or(b.tuer());
                p.extend([Tun::Geh(ort), Tun::Schau(b.ort), Tun::Tu(Haltung::Stehen, 1.5, Wirkung::Meister(0)), tu(Haltung::Strecken, 3.7), tu(Haltung::Staunen, 5.)]);
            }
            Phase::Baut => {
                let Some(b) = self.bau(g.bau).filter(|b| !b.fertig() && !b.abriss()).cloned() else {
                    let haus = self.schmuckhaus(g.bau);
                    if let Some(g) = &mut self.baumeister.da {
                        (g.phase, g.bau) = (if haus.is_some() { Phase::Schmueckt } else { Phase::Geht }, haus.unwrap_or(0));
                    }
                    return Some(VecDeque::from([tu(Haltung::Jubeln, 3.)]));
                };
                let n = self.zufall.unter(12);
                let o = (0..12).find_map(|i| self.drumherum(&b, n + i, 1.4)).unwrap_or(m.ort);
                p.extend([Tun::Geh(o), Tun::Schau(b.ort)]);
                if (12. ..12.8).contains(&h) {
                    p.push_back(tu(Haltung::Essen, 12.));
                }
                // Each of them has his own way of being in the way.
                let was = [
                    [Haltung::Zeigen, Haltung::Hacken, Haltung::Rufen, Haltung::Zeigen, Haltung::Reden],
                    [Haltung::Zeigen, Haltung::Lachen, Haltung::Haemmern, Haltung::Winken, Haltung::Reden],
                    [Haltung::Suchen, Haltung::Zeigen, Haltung::Staunen, Haltung::Suchen, Haltung::Rufen],
                ][g.wer as usize % 3][self.zufall.unter(5)];
                p.extend([tu(was, if was == Haltung::Rufen { 1.8 } else { 6. }), tu(Haltung::Stehen, 3.)]);
            }
            Phase::Schmueckt => {
                let Some(b) = self.bau(g.bau).filter(|b| b.fertig() && !b.abriss()).cloned() else {
                    self.meister_phase(Phase::Geht);
                    return Some(VecDeque::from([tu(Haltung::Suchen, 4.)]));
                };
                if b.schmuck.is_some_and(|s| s.stand >= 1. && s.wer == g.wer) {
                    let o = (0..3).find_map(|i| self.drumherum(&b, [0, 1, 11][i], 4.5)).unwrap_or(b.tuer());
                    p.extend([Tun::Geh(o), Tun::Schau(b.ort), tu(Haltung::Staunen, 6.), tu(Haltung::Zeigen, 3.), Tun::Tu(Haltung::Verbeugen, 2.4, Wirkung::Meister(1))]);
                    return Some(p);
                }
                let werk = Wirkung::Schmuck(b.id);
                match &b.dach {
                    Some(d) => p.extend([
                        Tun::Geh(d.fuss),
                        Tun::Schau(d.blick),
                        tu(Haltung::Steigen, d.hoch / STEIGT),
                        Tun::Tu(Haltung::Decken, 75., werk),
                        tu(Haltung::Absteigen, d.hoch / KLETTERT),
                    ]),
                    // No ladder fits here.
                    None => p.extend([Tun::Geh(b.tuer()), Tun::Schau(b.ort), Tun::Tu(Haltung::Haemmern, 30., werk)]),
                }
            }
            Phase::Geht => {
                if let Some((o, blick)) = g.karren {
                    let vor = [o[0] + blick.sin(), o[1] + blick.cos()];
                    p.extend([Tun::Geh(o), Tun::Schau(vor), Tun::Tu(Haltung::Stehen, 1.5, Wirkung::Meister(2))]);
                    return Some(p);
                }
                p.extend([Tun::Geh(self.eingang()), Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort)]);
            }
        }
        Some(p)
    }
    /// 0 the cart is down, 1 the roof has been admired enough, 2 the cart is up again.
    pub(crate) fn meister_wirkt(&mut self, m: &mut Mensch, was: u8) {
        let Some(g) = self.baumeister.da.as_mut().filter(|g| g.mensch == m.id) else { return };
        let wer = g.wer;
        match was {
            0 => {
                (m.fuhre, g.karren, g.phase) = (Fuhre::Hand, Some((m.ort, m.blick)), Phase::Baut);
                self.melde(Was::Meister(wer, 0), m.ort);
            }
            1 => {
                g.phase = Phase::Geht;
                self.melde(Was::Meister(wer, 1), m.ort);
            }
            _ => {
                (m.fuhre, g.karren) = (Fuhre::Karre, None);
                self.melde(Was::Meister(wer, 2), m.ort);
            }
        }
    }
    /// A stroke on the roof. True when nothing is left to do up there.
    pub(crate) fn schmueckt(&mut self, m: &mut Mensch, id: u32, dt: f32) -> bool {
        let wer = self.baumeister.da.as_ref().map_or(0, |g| g.wer);
        let Some(b) = self.bau_mut(id).filter(|b| !b.abriss()) else { return true };
        let mut s = b.schmuck.filter(|s| s.wer == wer).unwrap_or(Schmuck { wer, stand: 0. });
        let stelle = b.dachstelle();
        // First over the roof to the place, then the hammer.
        if b.dach.as_ref().is_none_or(|d| m.seit * KLETTERT > d.wege.get(stelle).copied().unwrap_or(0.)) {
            s.stand = (s.stand + dt / SCHMUCKZEIT).min(1.);
        }
        b.schmuck = Some(s);
        if let (Some(d), Some(Tun::Tu(Haltung::Absteigen, ..))) = (&b.dach, m.plan().get(1)) {
            m.dauer_anpassen(1, |_| (d.hoch + d.wege.get(stelle).copied().unwrap_or(0.)) / KLETTERT);
        }
        s.stand >= 1.
    }
}

#[test]
fn ohne_baustelle_kein_tagelohn() {
    let mut w = Welt::neu(1);
    let bau = w.stelle_hin(Wohnhaus, [21., 21.], 0.);
    w.bau_mut(bau).unwrap().stelle_bau(0.5, None);
    w.baumeister.da = Some(Gast { wer: 0, mensch: w.leute[0].id, bau, phase: Phase::Baut, karren: None });
    w.taler = 50;
    w.meister_stunde(7);
    assert_eq!(w.taler, 50 - TAGELOHN);
    w.bauten_fort(&[bau]);
    w.meister_stunde(7);
    assert_eq!(w.taler, 50 - TAGELOHN);
}
