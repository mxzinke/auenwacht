//! Idle hours, spent where one sees them: on the bench by the door, in a ring at the well, at the washing line, with an eye on whoever works.
//! What is carried is real: water, wash and corn for the hens come out of the house and go back into it.
use crate::bauen::Art::*;
use crate::festbau::Festlast;
use crate::hof::Zeug;
use crate::leute::{Fuhre, Haltung, Mensch, Tun, Wer, Wirkung};
use crate::tenne::Griff;
use crate::zweck::sehenswert;
use crate::{Ort, Welt, abstand};
use std::collections::VecDeque;

type Plan = VecDeque<Tun>;
/// As far as somebody goes from home to pass the time alone.
const NAH: f32 = 52.;
/// To where everybody meets one walks through the whole town, and stays a while.
const ZUM_BRUNNEN: f32 = 90.;
/// From home to the green or the square, for children.
const SPIELWEG: f32 = 66.;
/// The children stay within call.
const RUFWEITE: f32 = 26.;
/// More than so many in one ring do not hear each other.
const RUNDE: usize = 4;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Zeitvertreib {
    Bank,
    Schwatz,
    Zuschauen,
    Kleinholz,
    Huehner,
    Waesche,
    Fegen,
    Wasser,
    Garten,
    Zaun,
    Stoss,
}
use Zeitvertreib::*;

fn tu(h: Haltung, t: f32) -> Tun {
    Tun::Tu(h, t, Wirkung::Nichts)
}
impl Welt {
    /// Something to do for whoever has nothing to do. False: nothing here fits just now.
    pub(crate) fn zeitvertreib(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        if m.wer == Wer::Kind || m.fuhre != Fuhre::Hand {
            return false;
        }
        let (h, winter, nass) = (self.stunde(), self.jahreszeit() == 3, self.himmel().faellt(self.uhr()));
        if !nass && self.noch_ein_weilchen(m, p) {
            return true;
        }
        let tag = (7. ..17.).contains(&h);
        let abends = h >= 17.;
        // What still hangs out when the frost comes is taken in.
        let haengt = self.haushalt(m.haushalt).and_then(|h| h.haus).and_then(|id| self.bau(id)).is_some_and(|b| b.waesche);
        // What begins at the own door is for whoever is there anyway.
        let daheim = m.drin.is_some() || abstand(self.zuhause(m), m.ort) < 14.;
        // As long as the hamlet builds for its first bread, nobody begins in working hours what takes long.
        let eilt = self.rang < crate::wunsch::Rang::Dorf && self.arbeitszeit();
        if abends && !nass && self.ans_feuer(m, p) {
            return true;
        }
        // How much each of them is in favour at this hour, by age and by weather. Old bones like the sun.
        let mut lust = vec![
            (
                Bank,
                if nass || winter && !tag {
                    0.
                } else if winter {
                    0.7
                } else if m.alt() {
                    7.
                } else if abends {
                    5.
                } else {
                    2.4
                },
            ),
            (
                Schwatz,
                if nass {
                    0.
                } else if winter {
                    2.6
                } else {
                    3.6
                },
            ),
            (Zuschauen, if nass || !tag { 0. } else { 1.6 }),
            (Kleinholz, if tag && daheim && m.wer == Wer::Mann && !m.alt() { if winter { 3. } else { 1.4 } } else { 0. }),
            (Huehner, if tag && daheim { 5. } else { 0. }),
            (Waesche, if m.wer == Wer::Frau && (!winter || haengt) && daheim { 6. } else { 0. }),
            (Fegen, if tag && !nass && !(winter && m.alt()) && daheim { 2.4 } else { 0. }),
            (
                Wasser,
                if h >= 20. {
                    0.
                } else if daheim {
                    4.
                } else {
                    0.
                },
            ),
            (Zeitvertreib::Garten, if tag && !nass && daheim && self.jahreszeit() < 3 { 3. } else { 0. }),
            (Zaun, if tag && !nass && daheim && m.wer == Wer::Mann { 1.2 } else { 0. }),
            (Stoss, if tag && !nass && daheim { if winter { 2. } else { 0.8 } } else { 0. }),
        ];
        if eilt {
            lust.retain(|l| matches!(l.0, Bank | Zuschauen | Fegen | Zeitvertreib::Garten | Stoss));
        }
        // Whatever turns out to be taken or not at hand is struck off.
        while !lust.is_empty() {
            let mut los = self.zufall.zahl() * lust.iter().map(|l| l.1).sum::<f32>();
            let i = lust.iter().position(|l| {
                los -= l.1;
                los < 0.
            });
            let Some(i) = i else { return false };
            let (was, _) = lust.swap_remove(i);
            p.clear();
            let geht = match was {
                Bank => self.auf_die_bank(m, p),
                Schwatz => self.zur_runde(m, p),
                Zuschauen => self.zuschauen(m, p),
                Kleinholz => self.kleinholz(m, p),
                Huehner => self.huehner_fuettern(m, p),
                Waesche => self.waesche(m, p),
                Fegen => self.schwelle(m, p),
                Wasser => self.wasser_holen(m, p),
                Zeitvertreib::Garten => self.im_garten_werken(m, p),
                Zaun => self.zaun_flicken(m, p),
                Stoss => self.holz_stapeln(m, p),
            };
            if geht {
                return true;
            }
        }
        p.clear();
        false
    }
    /// Who sits or talks goes on with it. In short pieces, so that work is asked for in between and never has to wait.
    fn noch_ein_weilchen(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        if m.drin.is_some() || self.zufall.zahl() > 0.72 {
            return false;
        }
        let nah = |x: &&Mensch, r: f32| x.id != m.id && x.id != 0 && x.drin.is_none() && x.tempo <= 0. && abstand(x.ort, m.ort) < r;
        if m.haltung == Haltung::Sitzen {
            let t = self.zufall.zwischen(8., 14.);
            p.push_back(tu(Haltung::Sitzen, t));
            return true;
        }
        if matches!(m.haltung, Haltung::Reden | Haltung::Lachen | Haltung::Zeigen)
            && let Some(o) = self
                .dorf()
                .filter(|x| nah(x, 2.3) && matches!(x.haltung, Haltung::Stehen | Haltung::Reden | Haltung::Lachen | Haltung::Zeigen))
                .map(|x| x.ort)
                .min_by(|a, b| abstand(*a, m.ort).total_cmp(&abstand(*b, m.ort)))
        {
            let t = self.zufall.zwischen(4., 7.);
            p.push_back(Tun::Schau(o));
            self.rede(t, p);
            return true;
        }
        false
    }
    /// Whose way to the market square is shorter than the one to the old well.
    pub(crate) fn am_markt_daheim(&self, m: &Mensch) -> bool {
        let heim = self.zuhause(m);
        self.bau(self.marktort()).is_some_and(|b| b.art == Marktplatz && abstand(b.ort, heim) < abstand(crate::hof::PLATZ, heim))
    }
    fn zuhause(&self, m: &Mensch) -> Ort {
        self.bau(self.heim(m.haushalt)).map_or(m.ort, |b| b.tuer())
    }
    /// Rather beside somebody who sits there already, else the nearest at hand, the own one, any in the village.
    pub(crate) fn auf_die_bank(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        let heim = self.zuhause(m);
        let nachbar = self
            .dorf()
            .filter(|x| x.id != m.id && x.id != 0 && x.auf_bank() && x.drin.is_none() && abstand(x.ort, m.ort) < 24.)
            .map(|x| x.ort)
            .min_by(|a, b| abstand(*a, m.ort).total_cmp(&abstand(*b, m.ort)));
        let dabei = nachbar.filter(|_| self.zufall.zahl() < 0.6).and_then(|o| self.sitzplatz(m.id, o, 1.2));
        let platz = dabei
            .or_else(|| self.sitzplatz(m.id, m.ort, 11.))
            .or_else(|| if abstand(heim, m.ort) < NAH { self.sitzplatz(m.id, heim, 6.) } else { None })
            .or_else(|| self.sitzplatz(m.id, m.ort, 24.));
        let Some((o, blick)) = platz else { return false };
        p.extend([Tun::Geh(o), Tun::Schau(blick)]);
        let t = self.zufall.zwischen(12., 20.);
        // One in three has something to mend along, unless the needle is out already.
        if m.id % 3 == 1 && self.stunde() < 18. && !self.dorf().any(|x| matches!(x.haltung, Haltung::Naehen | Haltung::Schustern) && abstand(x.ort, o) < 20.) {
            p.extend([tu(Haltung::Hinsetzen, 1.85), tu(Haltung::Naehen, 16.), tu(Haltung::Aufstehen, 1.6)]);
        } else {
            p.push_back(tu(Haltung::Sitzen, t));
        }
        true
    }
    fn brunnen(&self) -> Vec<Ort> {
        std::iter::once(crate::hof::PLATZ).chain(self.bauten.iter().filter(|b| b.art == Marktplatz && b.fertig()).map(|b| b.ort)).collect()
    }
    /// Where people meet: at the old well and at the one on the square. In the evening the benches and the tavern have their own ways.
    fn treffpunkte(&self, von: Ort) -> Vec<Ort> {
        let v = self.brunnen();
        // Each of them has room for two or three rings, on this side and on that.
        let mut o: Vec<Ort> = v
            .into_iter()
            .flat_map(|c: Ort| (0..6).map(move |k| k as f32 * 1.047 + 0.5).map(move |w| [c[0] + 4. * w.sin(), c[1] + 4. * w.cos()]))
            .filter(|o| abstand(*o, von) < ZUM_BRUNNEN)
            .collect();
        o.sort_by(|a, b| abstand(*a, von).total_cmp(&abstand(*b, von)));
        o
    }
    /// Joins those who stand together near by, or begins a ring where others will come past.
    fn zur_runde(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        let heim = self.zuhause(m);
        let redet = |x: &&Mensch| {
            x.id != m.id
                && x.id != 0
                && x.drin.is_none()
                && x.tot().is_none()
                && x.tempo <= 0.
                && x.traegt().is_none()
                && x.fuhre == Fuhre::Hand
                && matches!(x.haltung, Haltung::Stehen | Haltung::Reden | Haltung::Lachen | Haltung::Zeigen | Haltung::Staunen)
                && x.plan().iter().all(|t| matches!(t, Tun::Tu(_, _, Wirkung::Nichts | Wirkung::Anrede(..)) | Tun::Schau(_)))
        };
        let steht: Vec<(Ort, u32)> = self.dorf().filter(redet).map(|x| (x.ort, x.id)).collect();
        let nah = steht
            .iter()
            .filter(|x| abstand(x.0, m.ort) < 34. && abstand(x.0, heim) < ZUM_BRUNNEN + 10.)
            .min_by(|a, b| abstand(a.0, m.ort).total_cmp(&abstand(b.0, m.ort)))
            .copied();
        if let Some((o, id)) = nah.filter(|_| self.zufall.zahl() < 0.8) {
            let mut ring: Vec<Ort> = steht.iter().map(|x| x.0).filter(|q| abstand(*q, o) < 2.3).collect();
            ring.truncate(RUNDE);
            let n = ring.len() as f32;
            let mitte = [0, 1].map(|k| ring.iter().map(|q| q[k]).sum::<f32>() / n);
            let voll = ring.len() == RUNDE;
            let r = if ring.len() == 1 { 1.15 } else { 1.1 };
            let von = (m.ort[0] - mitte[0]).atan2(m.ort[1] - mitte[1]);
            let platz = (0..9).map(|k| von + ((k + 1) / 2) as f32 * if k % 2 == 0 { 0.45 } else { -0.45 }).map(|w| [mitte[0] + r * w.sin(), mitte[1] + r * w.cos()]);
            let frei = platz.into_iter().find(|&q| self.karte.gut(q) && self.frei_fuer(m.id, q) && self.karte.sieht(q, o));
            if let Some(q) = frei.filter(|_| !voll) {
                p.extend([Tun::Geh(q), Tun::Schau(o)]);
                let t = self.zufall.zwischen(5., 9.);
                p.push_back(Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Anrede(id, t + 2.)));
                self.rede(t, p);
                return true;
            }
        }
        // Nobody there yet: over to the well for a mouthful, and somebody comes. Whoever is at such a place has no reason to go to another.
        let mut orte = self.treffpunkte(heim);
        if orte.iter().any(|o| abstand(*o, m.ort) < 9.) {
            orte.retain(|o| abstand(*o, m.ort) < 9.);
        }
        if orte.is_empty() || steht.iter().any(|x| abstand(x.0, m.ort) < 2.3) {
            return false;
        }
        let ab = self.zufall.unter(orte.len().min(9));
        let Some(o) = (0..orte.len()).map(|k| orte[(ab + k) % orte.len()]).find(|&o| self.karte.gut(o) && self.frei_fuer(m.id, o)) else { return false };
        let c = self.brunnen().into_iter().min_by(|a, b| abstand(*a, o).total_cmp(&abstand(*b, o))).unwrap_or(o);
        let t = self.zufall.zwischen(5., 8.);
        p.extend([Tun::Geh(o), Tun::Schau(c), tu(Haltung::Trinken, t), tu(Haltung::Stehen, 3.), tu(Haltung::Trinken, t)]);
        true
    }
    /// A word, a laugh, a finger pointed at something. Whether it goes on depends on who is still there.
    fn rede(&mut self, t: f32, p: &mut Plan) {
        p.push_back(tu(Haltung::Reden, t));
        match self.zufall.unter(5) {
            0 | 1 => p.push_back(tu(Haltung::Lachen, 1.84)),
            2 => p.push_back(tu(Haltung::Zeigen, 3.26)),
            _ => p.push_back(tu(Haltung::Stehen, 2.)),
        }
    }
    /// Beside a craft in the open, a few steps off and out of its way.
    fn zuschauen(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        let heim = self.zuhause(m);
        let dauert = |x: &Mensch| matches!(x.plan().front(), Some(Tun::Tu(_, d, _)) if d - x.seit > 9.);
        let wer = self.dorf().filter(|x| {
            x.id != m.id && x.id != 0 && x.drin.is_none() && x.hoch <= 0. && sehenswert(x.haltung) && dauert(x) && abstand(x.ort, heim) < NAH && abstand(x.ort, m.ort) < 34.
        });
        let mut v: Vec<(f32, Ort, f32, u32)> = wer.map(|x| (abstand(x.ort, m.ort), x.ort, x.blick, x.id)).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, o, blick, id) in v.into_iter().take(3) {
            // From the side, never at the back of the axe.
            let platz = [1.2f32, -1.2, 0.7, -0.7, 1.7, -1.7].map(|w| blick + w).map(|w| [o[0] + 2.7 * w.sin(), o[1] + 2.7 * w.cos()]);
            let Some(q) = platz.into_iter().find(|&q| self.karte.gut(q) && self.frei_fuer(m.id, q) && self.karte.sieht(q, o)) else { continue };
            let t = self.zufall.zwischen(4., 7.);
            p.extend([Tun::Geh(q), Tun::Schau(o), Tun::Tu(Haltung::Stehen, 0.3, Wirkung::Zusehen(id)), tu(Haltung::Stehen, t)]);
            p.push_back(match self.zufall.unter(4) {
                0 => tu(Haltung::Zeigen, 3.26),
                1 => tu(Haltung::Lachen, 1.84),
                2 => tu(Haltung::Strecken, 3.7),
                _ => tu(Haltung::Staunen, 2.5),
            });
            p.push_back(tu(Haltung::Stehen, t));
            return true;
        }
        false
    }
    fn vom_haus(&self, m: &Mensch, was: Zeug) -> Option<(u32, crate::hof::Stueck)> {
        let b = self.haushalt(m.haushalt)?.haus.and_then(|id| self.bau(id)).filter(|b| b.fertig() && abstand(b.ort, m.ort) < 2. * NAH)?;
        self.hof(b).into_iter().find(|s| s.was == was).map(|s| (b.id, s))
    }
    /// Where one stands at the block of a home, and the block.
    pub(crate) fn hackplatz(&self, haus: u32) -> Option<(Ort, Ort)> {
        let b = self.bau(haus).filter(|b| b.fertig())?;
        let s = self.hof(b).into_iter().find(|s| s.was == Zeug::Hackklotz)?;
        Some((s.welt([0., 1.05]), s.ort)).filter(|h| self.karte.gut(h.0))
    }
    /// Kindling for the morning, at the block beside the rack.
    fn kleinholz(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        let Some((id, s)) = self.vom_haus(m, Zeug::Hackklotz) else { return false };
        // Without a log in the house there is nothing to split.
        if self.bau(id).is_none_or(|b| b.lager()[crate::Ware::Brennholz] == 0) {
            return false;
        }
        let Some((o, _)) = self.hackplatz(id).filter(|h| self.frei_fuer(m.id, h.0)) else { return false };
        let t = self.zufall.zwischen(10., 16.);
        p.extend([Tun::Geh(o), Tun::Schau(s.ort), tu(Haltung::Hacken, t), tu(Haltung::Strecken, 3.7)]);
        true
    }
    /// Weeds between the cabbages, whatever the season for them.
    fn im_garten_werken(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        let Some(b) = self.haushalt(m.haushalt).and_then(|h| h.haus).and_then(|id| self.bau(id)).filter(|b| b.fertig() && b.hat_garten() && b.hof_steht == crate::bauen::ALLES)
        else {
            return false;
        };
        let platz = [[0.1, 0.2], [-0.2, -0.2], [0.3, -0.3]].map(|q| b.garten(q));
        let mitte = b.garten([0., 0.]);
        let Some(o) = platz.into_iter().find(|&o| self.karte.frei(o) && self.frei_fuer(m.id, o)) else { return false };
        let t = self.zufall.zwischen(14., 22.);
        p.extend([Tun::Geh(o), Tun::Schau(mitte), tu(Haltung::Jaeten, t), tu(Haltung::Strecken, 3.7)]);
        true
    }
    /// A paling is always loose.
    fn zaun_flicken(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        let was = if m.id % 2 == 0 { [Zeug::Flechtzaun, Zeug::Lattenzaun] } else { [Zeug::Lattenzaun, Zeug::Flechtzaun] };
        let Some((_, s)) = was.into_iter().find_map(|z| self.vom_haus(m, z)) else { return false };
        let Some(o) = [0.75, -0.75].map(|z| s.welt([0.2, z])).into_iter().find(|&o| self.karte.gut(o) && self.frei_fuer(m.id, o)) else { return false };
        let t = self.zufall.zwischen(8., 13.);
        p.extend([Tun::Geh(o), Tun::Schau(s.ort), tu(Haltung::Haemmern, t), tu(Haltung::Strecken, 3.7), tu(Haltung::Haemmern, 0.6 * t)]);
        true
    }
    /// The logs are laid straight, so that the wind gets through.
    fn holz_stapeln(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        let Some((id, s)) = self.vom_haus(m, Zeug::Holzstoss) else { return false };
        if self.bau(id).is_none_or(|b| b.lager()[crate::Ware::Brennholz] == 0) {
            return false;
        }
        let Some(o) = [0.95, -0.95].map(|z| s.welt([0., z])).into_iter().find(|&o| self.karte.gut(o) && self.frei_fuer(m.id, o)) else { return false };
        p.extend([Tun::Geh(o), Tun::Schau(s.ort)]);
        for _ in 0..3 {
            p.extend([tu(Haltung::Heben, 1.4), tu(Haltung::Klopfen, 2.6)]);
        }
        p.push_back(tu(Haltung::Strecken, 3.7));
        true
    }
    /// Once a day whoever has a coop calls the hens to the door.
    fn huehner_fuettern(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        let Some((id, _)) = self.vom_haus(m, Zeug::Huehnerstall) else { return false };
        let Some(b) = self.bau(id).filter(|b| b.art == Wohnhaus) else { return false };
        if b.tenne.as_ref().is_some_and(|t| t.huehner == self.tag() + 1) || self.hofwerkt(id, &[Griff::Huehner]).is_some() {
            return false;
        }
        let vorn = b.art.plan().mass[1] / 2.;
        let x = -1.9 * b.reihe();
        let (o, hin) = (b.welt([x, vorn + 1.7]), b.welt([x, vorn + 4.]));
        if !self.karte.gut(o) || !self.frei_fuer(m.id, o) {
            return false;
        }
        self.aus_dem_haus(m, id, p);
        p.extend([
            Tun::Geh(o),
            Tun::Schau(hin),
            tu(Haltung::Rufen, 2.6),
            Tun::Tu(Haltung::Saeen, 11., Wirkung::Hofwerk(id, Griff::Huehner)),
            Tun::Tu(Haltung::Stehen, 6., Wirkung::Hofwerk(id, Griff::Huehner)),
        ]);
        true
    }
    /// In at the own door to fetch something, unless one is there already.
    fn aus_dem_haus(&self, m: &Mensch, id: u32, p: &mut Plan) {
        if m.drin != Some(id)
            && let Some(t) = self.bau(id).map(|b| b.tuer())
        {
            p.extend([Tun::Geh(t), Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(id))]);
        }
        p.push_back(tu(Haltung::Stehen, 2.));
    }
    /// Out to the line in the morning, and in again before the dew, or when the first drops fall.
    pub(crate) fn waesche(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        let Some((id, s)) = self.vom_haus(m, Zeug::Waescheleine) else { return false };
        let (h, nass) = (self.stunde(), self.himmel().faellt(self.uhr()));
        let haengt = self.bau(id).is_some_and(|b| b.waesche);
        let dran = self.leute.iter().any(|x| x.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Waesche(i, _)) if *i == id)));
        let zeit = if haengt { nass || h > 15.5 } else { !nass && (7. ..12.).contains(&h) };
        if !zeit || dran {
            return false;
        }
        let platz = [[-0.9, 0.95], [0.9, 0.95], [-0.9, -0.95], [0.9, -0.95]].map(|q| (s.welt(q), s.welt([q[0], 0.])));
        let (Some((o, leine)), Some(tuer)) = (platz.into_iter().find(|p| self.karte.gut(p.0) && self.frei_fuer(m.id, p.0)), self.bau(id).map(|b| b.tuer())) else { return false };
        let rein = [Tun::Geh(tuer), Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(id))];
        if haengt {
            p.extend([Tun::Geh(o), Tun::Schau(leine), tu(Haltung::Strecken, 3.7), Tun::Tu(Haltung::Heben, 1.4, Wirkung::Waesche(id, false))]);
            p.extend(rein);
            p.push_back(Tun::Tu(Haltung::Ablegen, 1.4, Wirkung::Festweg));
        } else {
            self.aus_dem_haus(m, id, p);
            p.push_back(Tun::Tu(Haltung::Heben, 1.4, Wirkung::Festlast(Festlast::Waesche)));
            p.extend([Tun::Geh(o), Tun::Schau(leine), Tun::Tu(Haltung::Ablegen, 1.4, Wirkung::Waesche(id, true)), tu(Haltung::Klopfen, 4.), tu(Haltung::Strecken, 3.7)]);
        }
        true
    }
    pub(crate) fn waesche_wirkt(&mut self, m: &mut Mensch, id: u32, auf: bool) {
        let Some(b) = self.bau_mut(id) else { return };
        if auf && m.festlast_abgeben() == Some(Festlast::Waesche) {
            b.waesche = true;
        } else if !auf && b.waesche {
            b.waesche = false;
            m.festlast_nehmen(Some(Festlast::Waesche));
        }
    }
    pub(crate) fn schwelle(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        let Some(b) = self.bau(self.heim(m.haushalt)).filter(|b| abstand(b.ort, m.ort) < NAH) else { return false };
        p.extend([Tun::Geh(self.fegeplatz(m.id, b)), Tun::Schau(b.tuer()), tu(Haltung::Fegen, 17.)]);
        true
    }
    /// Water is always needed, and the well on the market square is as good as the old one.
    fn wasser_holen(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        let Some((id, t)) = self.bau(self.heim(m.haushalt)).map(|b| (b.id, b.tuer())) else { return false };
        let markt = self.marktleben(t);
        let mut da: Vec<_> = self.kurbeln().filter(|k| k.brunnen == crate::hof::PLATZ && self.brunneneis() < 5. || Some(k.brunnen) == markt).collect();
        da.sort_by(|a, b| abstand(a.brunnen, t).total_cmp(&abstand(b.brunnen, t)));
        // One crank, one pair of hands: whoever finds it taken goes on to the other well.
        let Some(k) = da.into_iter().find(|k| self.an_die_kurbel(k) && self.frei_fuer(m.id, k.stand)) else { return false };
        // The buckets stand at home, and there they go again.
        if m.drin != Some(id) {
            p.extend([Tun::Geh(t), Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(id))]);
        }
        p.extend([
            Tun::Tu(Haltung::Stehen, 2., Wirkung::Eimer(true)),
            Tun::Geh(k.stand),
            Tun::Schau(k.sicht),
            Tun::Tu(Haltung::Ablegen, 1.1, Wirkung::Eimer(false)),
            tu(Haltung::Kurbeln, 2. * crate::brunnen::UMLAUF),
            Tun::Tu(Haltung::Heben, 1.1, Wirkung::Eimer(true)),
            Tun::Geh(t),
            Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(id)),
            Tun::Tu(Haltung::Stehen, 1.5, Wirkung::Eimer(false)),
        ]);
        true
    }
    /// Where the children of this street play just now: before a door, on the green by the well, on the square. All of them know where.
    pub(crate) fn spielplatz(&self, m: &Mensch) -> Ort {
        let heim = self.zuhause(m);
        // For an hour and a half it is here, then somebody has a better idea.
        let runde = (self.stunde() / 1.5) as u32 + self.tag() * 16;
        if (runde + m.haushalt) % 5 == 0 {
            return heim;
        }
        let gruen = |k: u32| {
            let (w, c) = (k as f32 * 2.4, crate::hof::PLATZ);
            [c[0] + 6.5 * w.sin(), c[1] + 6.5 * w.cos()]
        };
        // Each street has its own: whoever lives nearer to the well stays there, the others have the square.
        let mut orte =
            (0..3).map(|k| gruen(runde + k)).filter(|o| self.karte.frei(*o)).take(1).chain(self.marktleben(heim)).filter(|o| abstand(*o, heim) < SPIELWEG).collect::<Vec<_>>();
        orte.sort_by(|a, b| abstand(*a, heim).total_cmp(&abstand(*b, heim)));
        // Now and then the game moves over to the other one.
        if (runde + m.haushalt) % 12 == 1 {
            orte.reverse();
        }
        orte.first().copied().unwrap_or(heim)
    }
    /// Too far for a child, from its own door and from the well.
    pub(crate) fn zu_weit(&self, m: &Mensch, o: Ort) -> bool {
        abstand(o, self.zuhause(m)) > RUFWEITE && abstand(o, crate::hof::PLATZ) > RUFWEITE
    }
}
