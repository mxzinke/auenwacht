//! What the horn sets off: guards run for the gate that is threatened, everybody else for a door.
use crate::bauen::Art::*;
use crate::kampf::{Bande, zum_weg};
use crate::leute::{Fuhre, Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::{Ort, Ware::*, Welt, abstand};
use std::collections::VecDeque;

/// So near nobody walks past a fight.
const SCHEU: f32 = 16.;
/// Whoever stands at the bench stays at it a little longer.
const AM_WERK: f32 = 10.;
/// And how far off they may be when the horn blows in the dark.
const NACHTS: f32 = 80.;

fn tu(h: Haltung, t: f32, w: Wirkung) -> Tun {
    Tun::Tu(h, t, w)
}
/// On the way to a door, and in.
fn zuflucht(m: &Mensch) -> Option<Ort> {
    let ziel = m.plan.iter().find_map(|t| if let Tun::Renn(z) = t { Some(*z) } else { None })?;
    m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Rein(_)))).then_some(ziel)
}
fn traegt_leiche(m: &Mensch) -> bool {
    m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Bahre(_))))
}
impl Bande {
    /// Comes to rob, and has not had enough yet.
    pub fn stuermt(&self) -> bool {
        self.lager.is_none() && !self.dieb && !self.flieht && !self.wartet
    }
}
impl Welt {
    /// Where the band will strike: its gate, else the first of them. For guards and for the eye of the player.
    pub fn brennpunkt(&self) -> Option<Ort> {
        self.banden.iter().filter(|b| b.stuermt()).find_map(|b| self.zielt_auf(b))
    }
    /// The same for every band that is on its way: which one, where, and how many are left of it.
    pub fn brennpunkte(&self) -> Vec<(u32, Ort, usize)> {
        let koepfe = |id: u32| self.leute.iter().filter(|m| m.tot().is_none() && m.rolle == Rolle::Raeuber(id)).count();
        self.banden.iter().filter(|b| b.stuermt()).filter_map(|b| Some((b.id, self.zielt_auf(b)?, koepfe(b.id)))).collect()
    }
    fn zielt_auf(&self, b: &crate::kampf::Bande) -> Option<Ort> {
        let drin = self.leute.iter().find(|m| m.rolle == Rolle::Raeuber(b.id) && m.tot().is_none() && (!self.ring.zu || self.drinnen(m.ort)));
        drin.map(|m| m.ort).filter(|_| self.ring.zu).or_else(|| b.tor.or(b.ziel).and_then(|t| self.bau(t)).filter(|t| t.haelt()).map(|t| t.ort)).or(drin.map(|m| m.ort))
    }
    /// Every guard hears it, one a moment later than the other, and leaves whatever they are at.
    pub(crate) fn alarmieren(&mut self) {
        for k in 0..self.banden.len() {
            let b = &self.banden[k];
            if !b.stuermt() {
                continue;
            }
            let ziel = b.tor.or(b.ziel).filter(|&t| self.bau(t).is_some_and(|t| t.haelt())).or_else(|| if self.ring.zu { self.zieltor(b.start, b) } else { None });
            let b = &mut self.banden[k];
            if ziel != b.ziel {
                b.ziel = ziel;
                b.gerufen.clear();
            }
            for i in 0..self.leute.len() {
                let m = &self.leute[i];
                if self.banden[k].gerufen.contains(&m.id)
                    || !self.ist_wache(m)
                    || m.gegner.is_some()
                    || m.fuhre != Fuhre::Hand
                    || m.buendel
                    || (0.001..1.).contains(&m.hoch)
                    || traegt_leiche(m)
                {
                    continue;
                }
                if self.zufall.zahl() < 0.4 {
                    continue;
                }
                self.banden[k].gerufen.push(self.leute[i].id);
                let id = self.leute[i].id;
                // The post for a quiet night does not count any more; one the player has given does.
                if let Some(n) = self.nachtposten.iter().position(|&x| x == id) {
                    self.nachtposten.remove(n);
                    self.leute[i].posten = None;
                }
                self.abbrechen(i);
            }
        }
        self.ferne_posten();
        // A robber right in front of somebody with a basket: down with it.
        for i in 0..self.leute.len() {
            let m = &self.leute[i];
            let voll = m.traegt().is_some() || m.eimer();
            if voll
                && m.fuhre == Fuhre::Hand
                && m.hoch <= 0.
                && self.ist_wache(m)
                && !matches!(m.plan.front(), Some(Tun::Tu(Haltung::Ablegen, ..)))
                && self.bedroht(m.ort, SCHEU).is_some()
            {
                self.abbrechen(i);
            }
        }
    }
    /// A post from quiet days, far from everything, while they are already between our houses: whoever stands there
    /// comes running. Posts given during the raid are meant that way.
    fn ferne_posten(&mut self) {
        let haus = |o: Ort| self.bauten.iter().any(|b| !b.art.wehr() && !b.art.offen() && abstand(b.ort, o) < 16.);
        let da: Vec<Ort> = self.feinde().filter(|f| self.banden.iter().any(|b| f.rolle == Rolle::Raeuber(b.id) && b.stuermt())).map(|f| f.ort).filter(|&o| haus(o)).collect();
        if da.is_empty() {
            return;
        }
        for i in 0..self.leute.len() {
            let m = &self.leute[i];
            if m.gegner.is_none()
                && m.posten.is_some_and(|p| da.iter().all(|f| abstand(*f, p) > 35.))
                && self.ist_wache(m)
                && !self.alarmposten.contains(&m.id)
                && !(0.001..1.).contains(&m.hoch)
            {
                (self.leute[i].posten, self.leute[i].marsch) = (None, false);
                self.abbrechen(i);
            }
        }
    }
    fn abbrechen(&mut self, i: usize) {
        let mut m = std::mem::take(&mut self.leute[i]);
        self.verwerfen(&mut m);
        (m.hand, m.gefasst, m.schlaf) = (None, false, false);
        self.leute[i] = m;
    }
    /// A guard when it matters: hands free first, then to the wall or at them.
    pub(crate) fn ans_werk(&mut self, m: &mut Mensch, p: &mut VecDeque<Tun>) -> bool {
        self.hand_frei(m, p);
        if !p.is_empty() {
            return true;
        }
        self.wach_plan(m, p)
    }
    /// The load is put down where one stands, and fetched another time.
    fn hand_frei(&self, m: &Mensch, p: &mut VecDeque<Tun>) {
        if m.eimer() {
            p.push_back(tu(Haltung::Ablegen, 1.2, Wirkung::Eimer(false)));
        }
        if let Some((w, _)) = m.traegt() {
            p.push_back(tu(Haltung::Ablegen, if matches!(w, Stamm | Stein | Bier | Wein) { 1.8 } else { 1.2 }, Wirkung::Fallen));
        }
    }
    /// The next robber on the move.
    pub(crate) fn naechster_feind(&self, o: Ort) -> Option<(u32, Ort, f32)> {
        self.feinde()
            .filter_map(|f| {
                let Rolle::Raeuber(b) = f.rolle else { return None };
                // Nobody flees from an idle camp.
                (f.gegner.is_some() || !self.banden.iter().any(|x| x.id == b && x.ruht())).then(|| (b, f.ort, abstand(f.ort, o)))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
    }
    /// Behind the door until the street is quiet. A workshop that was left in peace works on.
    pub(crate) fn bleibt_drin(&self, m: &Mensch) -> bool {
        let gestoert = |a: u32| self.banden.iter().any(|b| b.gestoert.contains(&a));
        let weit = if self.nachtalarm() {
            NACHTS
        } else if m.arbeit.is_none_or(gestoert) {
            26.
        } else {
            14.
        };
        self.naechster_feind(m.ort).is_some_and(|f| f.2 < weit)
    }
    /// The horn in the dark: nobody without a spear has any business in the street now.
    fn nachtalarm(&self) -> bool {
        self.alarm() && !(5.5..19.5).contains(&self.stunde())
    }
    /// Is this somebody at the bench, or out and about?
    fn am_werk(&self, m: &Mensch) -> Option<u32> {
        let id = m.arbeit?;
        let schafft = matches!(m.plan.front(), Some(Tun::Tu(h, _, w)) if !matches!(h, Haltung::Stehen) && !matches!(w, Wirkung::Nichts | Wirkung::Mittag | Wirkung::Abend | Wirkung::Pause | Wirkung::Nimm(..) | Wirkung::Gib(..)));
        schafft.then_some(id)
    }
    /// Who has no spear drops the work and runs for a door.
    pub(crate) fn fliehen(&mut self) {
        if self.naechster_feind([0.; 2]).is_none() {
            return;
        }
        let nachtalarm = self.nachtalarm();
        for i in 0..self.leute.len() {
            let m = &self.leute[i];
            if m.id == 0
                || m.drin.is_some()
                || m.tot().is_some()
                || m.fort
                || m.gegner.is_some()
                || matches!(m.rolle, Rolle::Raeuber(_))
                || self.ist_wache(m)
                || self.ist_held(m.id)
                || Welt::oben(m)
                || traegt_leiche(m)
            {
                continue;
            }
            if matches!(m.plan.front(), Some(Tun::Tu(_, _, Wirkung::Ducken(..)))) {
                continue;
            }
            let Some((bande, f, d)) = self.naechster_feind(m.ort) else { continue };
            if m.rolle != Rolle::Dorf || m.krank() {
                // Traders do not leave their wares, they get behind them.
                if d < 4. {
                    self.ducken(i);
                }
                continue;
            }
            let werk = self.am_werk(m);
            // With a bucket in hand and the roof on fire one is braver than usual.
            let scheu = if m.wer == Wer::Kind {
                1.5 * SCHEU
            } else if m.guss() {
                4.
            } else if werk.is_some() {
                AM_WERK
            } else {
                SCHEU
            };
            // At the horn everybody makes for home, one a moment after the other.
            let heim = !m.guss() && werk.is_none() && d < NACHTS && nachtalarm && self.zufall.zahl() < 0.25;
            if d > scheu && !heim {
                continue;
            }
            // The one with the bucket lets them pass and keeps the water. Running away would be the end of the roof.
            if m.guss() && m.wer != Wer::Kind {
                if self.bedroht(m.ort, 4.).is_some() {
                    self.ducken(i);
                }
                continue;
            }
            // Already running, and nobody stands at that door.
            if let Some(z) = zuflucht(m)
                && (m.seit < 1. || abstand(m.ort, z) < 3. || self.feinde().all(|f| abstand(f.ort, z) > 6.))
            {
                continue;
            }
            // Three workshops at most stand still for one raid; the others only duck.
            if let Some(bau) = werk
                && let Some(b) = self.banden.iter_mut().find(|b| b.id == bande)
                && !b.gestoert.contains(&bau)
            {
                if b.gestoert.len() >= 3 {
                    if d < 4. {
                        self.ducken(i);
                    }
                    continue;
                }
                b.gestoert.push(bau);
            }
            self.renn_weg(i, f, d);
        }
    }
    fn ducken(&mut self, i: usize) {
        let m = &mut self.leute[i];
        m.plan.push_front(tu(Haltung::Frieren, 0., Wirkung::Ducken(m.haltung, m.seit)));
        (m.haltung, m.seit, m.tempo) = (Haltung::Frieren, 0., 0.);
    }
    fn renn_weg(&mut self, i: usize, f: Ort, d: f32) {
        let m = &self.leute[i];
        let heim = self.heim(m.haushalt);
        let feinde: Vec<Ort> = self.feinde().filter(|x| abstand(x.ort, m.ort) < 40.).map(|x| x.ort).collect();
        // The nearest door, home before others, and never past them.
        let muehe = |id: u32, t: Ort| {
            let vorbei: f32 =
                feinde.iter().map(|&o| (7. - zum_weg(m.ort, t, o).min(abstand(m.ort, o) + 1.)).max(0.) * 5. + if abstand(t, o) < 8. { 40. } else { 0. }).fold(0., f32::max);
            // Whoever stands beside one of them already only has to get away from him.
            abstand(t, m.ort) * if id == heim { 0.6 } else { 1. }
                + vorbei
                + if (t[0] - m.ort[0]) * (f[0] - m.ort[0]) + (t[1] - m.ort[1]) * (f[1] - m.ort[1]) > 0. { 12. } else { 0. }
        };
        // Thick walls and a door of oak: the little ones run for the church from further away.
        let kirche = if m.wer == Wer::Kind { 0.4 } else { 0.8 };
        let tuer = self
            .bauten
            .iter()
            .filter(|b| b.fertig() && matches!(b.art, Wohnhaus | Burg | Lager | Taverne | Bauernhof) || b.nutzbar())
            .map(|b| (muehe(b.id, b.tuer()) * if b.kirche.is_some() { kirche } else { 1. }, b.id, b.tuer()))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, id, tuer)) = tuer else { return };
        let ziel = if self.frei_fuer(m.id, tuer) { tuer } else { self.daneben(m.id, tuer).unwrap_or(tuer) };
        let (ruft, wagen) = (m.id % 4 == 0 && m.traegt().is_none() && d > 6. && m.seit > 0.5, m.fuhre != Fuhre::Hand);
        let mut p = VecDeque::new();
        if wagen {
            // Not without the cart, but an ox does not run.
            let rennt = m.fuhre == Fuhre::Karre;
            p.extend(self.wagen_heim(m).into_iter().map(|t| match t {
                Tun::Geh(z) if rennt => Tun::Renn(z),
                t => t,
            }));
        } else if d > 7. {
            self.hand_frei(m, &mut p);
        }
        let warten = self.zufall.zwischen(12., 25.);
        self.abbrechen(i);
        let m = &mut self.leute[i];
        m.tempo = 0.;
        // Too near to bend down: it just falls.
        if p.is_empty() {
            m.eimer_verlieren();
            if let Some((w, n)) = m.hergeben() {
                let o = m.ort;
                self.lege_dazu(o, w, n);
            }
        }
        if ruft {
            p.extend([Tun::Schau(f), tu(Haltung::Rufen, 1.2, Wirkung::Nichts)]);
        }
        p.extend([Tun::Renn(ziel), tu(Haltung::Stehen, 0.2, Wirkung::Rein(id)), tu(Haltung::Stehen, warten, Wirkung::Nichts)]);
        self.leute[i].plan = p;
    }
}
