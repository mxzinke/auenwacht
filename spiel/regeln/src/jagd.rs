//! The hunt for a thief: the dog barks, he hides under the next best tub, a lantern comes nearer, and then somebody runs.
use crate::ereignis::Ereignis;
use crate::hof::Zeug;
use crate::kampf::Bande;
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wirkung};
use crate::nacht::LATERNE;
use crate::welt::Was;
use crate::{Ort, Welt, abstand};
use std::collections::VecDeque;

type Plan = VecDeque<Tun>;
/// So far a call carries.
const RUFWEITE: f32 = 45.;
/// Who is awake comes from so far when the dog barks.
const HOERWEITE: f32 = 70.;
/// Under his tub he is only found from here.
const NASE: f32 = 2.4;
/// Whoever holds him has him.
const GRIFF: f32 = 1.9;
/// Seconds after the first bark in which he wants to be gone.
const GEDULD: f64 = 80.;
/// Seconds a guard pokes about before giving up.
const SUCHE: f32 = 26.;

fn tu(h: Haltung, t: f32) -> Tun {
    Tun::Tu(h, t, Wirkung::Nichts)
}
impl Welt {
    /// Just out of earshot of the dogs, where it is not far to what he has his eye on. Else on the way from the hideout.
    pub(crate) fn am_waldrand(&self, von: Ort) -> Ort {
        let nah = |o: Ort| self.bauten.iter().filter(|b| !b.art.reihe()).map(|b| abstand(b.ort, o)).fold(f32::MAX, f32::min);
        if let Some((_, _, _, tuer, _)) = self.diebesgut(&|_| true) {
            let hin = self.karte.von_hier(von);
            let da = |o: Ort| self.land.feld(o).is_some_and(|f| hin[f]) && self.karte.frei(o) && !self.drinnen(o) && (27. ..31.).contains(&nah(o));
            // Out of the trees if there are any, not out of a meadow.
            let gebuesch = |o: Ort| self.land.baeume.iter().filter(|b| b.gefaellt.is_none() && b.wuchs > 0.4 && abstand(b.ort, o) < 8.).count() >= 3;
            let ring = || {
                (0..24 * 16)
                    .map(|k| ((k % 24) as f32 * std::f32::consts::TAU / 24., 26. + 2.5 * (k / 24) as f32))
                    .map(|(w, r)| [tuer[0] + r * w.sin(), tuer[1] + r * w.cos()])
                    .filter(|&o| da(o))
            };
            if let Some(o) = ring().find(|&o| gebuesch(o)).or_else(|| ring().next()) {
                return o;
            }
        }
        let weg = self.karte.suche(von, self.bauten[0].tuer()).unwrap_or_default();
        let mut zuletzt = von;
        for p in weg {
            let n = abstand(zuletzt, p).ceil().max(1.) as i32;
            for k in 1..=n {
                let t = k as f32 / n as f32;
                let o = [zuletzt[0] + (p[0] - zuletzt[0]) * t, zuletzt[1] + (p[1] - zuletzt[1]) * t];
                if nah(o) < 30. && self.karte.frei(o) {
                    return o;
                }
            }
            zuletzt = p;
        }
        von
    }
    fn diebesbande(&self, m: &Mensch) -> Option<&Bande> {
        let Rolle::Raeuber(b) = m.rolle else { return None };
        self.banden.iter().find(|x| x.id == b && x.dieb)
    }
    /// Sits still behind or under something.
    pub fn versteckt(&self, m: &Mensch) -> bool {
        m.haltung == Haltung::Jaeten && self.ist_dieb(m)
    }
    /// Behind the next barrel or haystack, else in the shadow of a wall.
    fn schlupfwinkel(&self, m: &Mensch, vor: Ort) -> Option<Ort> {
        let deckt = |z: Zeug| matches!(z, Zeug::Fass | Zeug::Kiste | Zeug::Heuhaufen | Zeug::Holzstoss | Zeug::Huehnerstall | Zeug::Hundehuette | Zeug::Bienenkorb);
        let mut v: Vec<(f32, Ort)> = vec![];
        for b in self.bauten.iter().filter(|b| b.fertig() && abstand(b.ort, m.ort) < 22.) {
            let mut stelle = |o: Ort, r: f32, dazu: f32| {
                let d = abstand(o, vor).max(0.1);
                let p = [o[0] + (o[0] - vor[0]) / d * r, o[1] + (o[1] - vor[1]) / d * r];
                if self.karte.frei(p) && self.frei_fuer(m.id, p) {
                    v.push((abstand(p, m.ort) + dazu, p));
                }
            };
            for s in self.hof(b).into_iter().filter(|s| deckt(s.was)) {
                let g = s.was.mass();
                stelle(s.ort, 0.55 + g[0].max(g[1]) / 2., 0.);
            }
            if !b.art.offen() {
                let g = b.mass();
                for e in [[-0.5, -0.5], [0.5, -0.5], [-0.5, 0.5], [0.5, 0.5]] {
                    stelle(b.welt([e[0] * g[0], e[1] * g[1]]), 0.9, 4.);
                }
            }
        }
        v.into_iter().filter(|x| x.0 < 13. && abstand(x.1, vor) > 4.).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
    }
    /// He ducks away and holds his breath. False if there is nowhere to go, or he has done it too often.
    fn verstecken(&mut self, i: usize, vor: Ort, zeit: f32) -> bool {
        let Some(k) = self.diebesbande(&self.leute[i]).map(|b| b.id).and_then(|id| self.banden.iter().position(|b| b.id == id)) else { return false };
        if self.banden[k].verstecke >= 3 {
            return false;
        }
        let Some(o) = self.schlupfwinkel(&self.leute[i], vor) else { return false };
        self.banden[k].verstecke += 1;
        let mut m = std::mem::take(&mut self.leute[i]);
        self.verwerfen(&mut m);
        m.tempo = 0.;
        m.plan.extend([tu(Haltung::Aufschrecken, 0.9), Tun::Renn(o), Tun::Schau(vor), tu(Haltung::Jaeten, zeit)]);
        self.leute[i] = m;
        true
    }
    /// Twice a second: dogs, lanterns, hiding, running, and a hand on his collar.
    pub(crate) fn diebe_sehen(&mut self) {
        if !self.banden.iter().any(|b| b.dieb && !b.gefasst) {
            return;
        }
        for i in 0..self.leute.len() {
            let m = &self.leute[i];
            if !self.ist_dieb(m) {
                continue;
            }
            let Some(b) = self.diebesbande(m).cloned() else { continue };
            if b.gefasst {
                continue;
            }
            let (id, ort) = (m.id, m.ort);
            let duckt = self.versteckt(m) || m.plan.iter().any(|t| matches!(t, Tun::Tu(Haltung::Jaeten, ..)));
            let sitzt = self.versteckt(m);
            // The dogs hear him while he still has empty hands.
            if !b.gehoert && self.bauten.iter().any(|h| !h.art.reihe() && abstand(h.ort, ort) < 24.) {
                let zeit = self.zeit;
                if let Some(x) = self.banden.iter_mut().find(|x| x.id == b.id) {
                    (x.gehoert, x.seit) = (true, zeit);
                }
                self.melde(Was::Schleicher, ort);
                self.wache_horcht(id);
                let hof = self.bauten[0].ort;
                if !self.verstecken(i, hof, 6.) {
                    // Nothing to hide behind out here: he makes himself small and is a bush.
                    let m = &mut self.leute[i];
                    m.tempo = 0.;
                    m.plan.push_front(tu(Haltung::Jaeten, 3.4));
                    m.plan.push_front(tu(Haltung::Aufschrecken, 0.9));
                    m.seit = 0.;
                }
                continue;
            }
            let wache = |x: &&Mensch| x.drin.is_none() && self.ist_wache(x) && x.hoch <= 0.;
            let nah = self.dorf().filter(wache).map(|x| (abstand(x.ort, ort), x.id, x.ort)).min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((d, wer, wo)) = nah {
                let gestellt = b.flieht && d < GRIFF && self.wer(wer).is_some_and(|w| w.ziel == Some(id));
                if gestellt {
                    self.am_kragen(id, wer);
                    continue;
                }
                if !b.flieht {
                    if d < if sitzt { NASE } else { LATERNE } && (sitzt || self.sicht(wo, ort)) {
                        self.entdeckt(id);
                        continue;
                    }
                    // A lantern round the corner.
                    if d < 17. && !duckt && self.verstecken(i, wo, 11.) {
                        continue;
                    }
                    // He does not come out right in front of them.
                    if sitzt && d < 8. && self.her(b.seit) < GEDULD {
                        self.leute[i].seit = self.leute[i].seit.min(8.);
                    }
                }
            }
            // With one hand in the store already, or nearly so, he does not think of time.
            let nah = |t: &Tun| matches!(t, Tun::Geh(o) if abstand(*o, ort) < 14.);
            let m = &self.leute[i];
            let greift = m.traegt().is_some() || m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Nimm(..)))) && (m.haltung == Haltung::Heben || m.plan.iter().any(nah));
            // Nobody about with a lantern: he has all night.
            let eile = self.dorf().any(|x| self.ist_wache(x) && x.drin.is_none() && abstand(x.ort, ort) < 60.);
            if !b.flieht && !sitzt && !greift && b.gehoert && b.seit > 0. && self.her(b.seit) > if eile { GEDULD } else { 4. * GEDULD } {
                self.auf_und_davon(id, false);
            }
        }
        // Whoever has no lantern and no spear can still shout and point.
        let Some(dieb) = self.leute.iter().find(|m| self.ist_dieb(m)).map(|m| m.ort) else { return };
        if self.gezeigt() || self.zufall.zahl() > 0.04 {
            return;
        }
        let zeuge = |x: &Mensch| {
            x.rolle == Rolle::Dorf
                && x.drin.is_none()
                && x.tot().is_none()
                && !x.krank()
                && x.traegt().is_none()
                && x.hand.is_none()
                && x.fuhre == crate::leute::Fuhre::Hand
                && matches!(x.haltung, Haltung::Gehen | Haltung::Stehen | Haltung::Reden)
                && !self.ist_wache(x)
                // Somebody is waiting for this one.
                && !Self::beauftragt(x)
                && abstand(x.ort, dieb) < 8.
                && self.sicht(x.ort, dieb)
        };
        let Some(i) = self.leute.iter().position(zeuge) else { return };
        let plan = std::mem::take(&mut self.leute[i].plan);
        self.merke(&plan, -1);
        let m = &mut self.leute[i];
        m.pfad_verwerfen();
        m.seit = 0.;
        m.plan.push_back(Tun::Schau(dieb));
        m.plan.push_back(Tun::Tu(Haltung::Rufen, 1.6, Wirkung::Nichts));
        m.plan.push_back(Tun::Tu(Haltung::Zeigen, 3.26, Wirkung::Nichts));
    }
    /// The dogs have heard this one, and nobody has him by the collar yet.
    pub fn gehoerter_dieb(&self, m: &Mensch) -> bool {
        self.ist_dieb(m) && self.diebesbande(m).is_some_and(|b| b.gehoert && !b.gefasst)
    }
    /// Somebody points at the thief right now.
    pub fn gezeigt(&self) -> bool {
        let Some(d) = self.leute.iter().find(|m| self.ist_dieb(m)) else { return false };
        self.dorf().any(|m| matches!(m.haltung, Haltung::Zeigen | Haltung::Rufen) && abstand(m.ort, d.ort) < 12.)
    }
    /// The dog barks: whoever stands guard outside goes to see, two at the most, without a sound.
    fn wache_horcht(&mut self, dieb: u32) {
        let wach = |m: &Mensch| m.drin.is_none() && m.gegner.is_none() && m.ziel.is_none() && !matches!(m.haltung, Haltung::Liegen);
        self.schicke(dieb, HOERWEITE, wach);
    }
    fn schicke(&mut self, dieb: u32, weit: f32, wer: impl Fn(&Mensch) -> bool) -> usize {
        let Some(ort) = self.wer(dieb).map(|d| d.ort) else { return 0 };
        let mut v: Vec<(f32, usize)> = (0..self.leute.len())
            .filter(|&i| self.ist_wache(&self.leute[i]) && self.leute[i].tauglich() && wer(&self.leute[i]))
            .map(|i| (abstand(self.leute[i].ort, ort), i))
            .filter(|x| x.0 < weit)
            .collect();
        // Those up on the wall have the longer way.
        v.sort_by(|a, b| (a.0 + 30. * self.leute[a.1].hoch).total_cmp(&(b.0 + 30. * self.leute[b.1].hoch)));
        v.truncate(2);
        for &(_, i) in &v {
            let m = &mut self.leute[i];
            (m.ziel, m.posten, m.marsch) = (Some(dieb), None, false);
            if m.hoch <= 0. {
                self.neu_planen(i);
            }
        }
        v.len()
    }
    /// The lord sends two after him, on tiptoe. They get up for it if they must.
    pub(crate) fn stellen(&mut self, id: u32) -> bool {
        let Some(m) = self.leute.iter().find(|m| m.id == id && self.ist_dieb(m)) else { return false };
        if self.diebesbande(m).is_none_or(|b| b.flieht || b.gefasst) || self.leute.iter().any(|m| m.ziel == Some(id)) {
            return false;
        }
        self.schicke(id, 250., |_| true) > 0
    }
    /// How a guard goes after him: quietly as long as he suspects nothing, then as fast as the legs go.
    pub(crate) fn ihm_nach(&self, m: &mut Mensch, d: &Mensch, p: &mut Plan) -> bool {
        let Some(b) = self.diebesbande(d).filter(|b| !b.gefasst) else {
            m.ziel = None;
            return false;
        };
        let weit = abstand(m.ort, d.ort);
        if b.flieht {
            if weit > 60. {
                // Gone. A fist after him, that is all.
                m.ziel = None;
                p.extend([Tun::Schau(d.ort), tu(Haltung::Rufen, 1.6), tu(Haltung::Staunen, 2.5)]);
                return true;
            }
            p.push_back(Tun::Renn(d.ort));
            return true;
        }
        if self.versteckt(d) && weit < 12. {
            // Somewhere here it must have been.
            if d.seit > SUCHE {
                m.ziel = None;
                p.push_back(tu(Haltung::Staunen, 2.5));
                return true;
            }
            let w = (m.id as f32 + (self.zeit / 5.) as f32 * 1.9) % std::f32::consts::TAU;
            let r = (6.5 - d.seit * 0.3).max(1.8);
            let o = [d.ort[0] + r * w.sin(), d.ort[1] + r * w.cos()];
            if self.karte.frei(o) {
                p.push_back(Tun::Geh(o));
            }
            p.push_back(tu(Haltung::Suchen, 2.2));
            return true;
        }
        let ziel = if weit > 5. {
            let t = 4. / weit;
            [d.ort[0] + (m.ort[0] - d.ort[0]) * t, d.ort[1] + (m.ort[1] - d.ort[1]) * t]
        } else {
            d.ort
        };
        p.push_back(if weit > 28. { Tun::Renn(ziel) } else { Tun::Geh(ziel) });
        true
    }
    /// The lantern is on him. He runs, and not everybody can run in the dark.
    fn entdeckt(&mut self, id: u32) {
        let wer: Vec<usize> = (0..self.leute.len())
            .filter(|&i| {
                self.ist_wache(&self.leute[i])
                    && self.leute[i].drin.is_none()
                    && self.leute[i].hoch <= 0.
                    && self.wer(id).is_some_and(|d| abstand(d.ort, self.leute[i].ort) < LATERNE + 4.)
            })
            .collect();
        self.auf_und_davon(id, true);
        for i in wer {
            self.leute[i].ziel = Some(id);
            self.neu_planen(i);
            self.leute[i].plan.push_front(tu(Haltung::Rufen, 0.7));
        }
    }
    fn auf_und_davon(&mut self, id: u32, ertappt: bool) {
        let Some(i) = self.leute.iter().position(|m| m.id == id && self.ist_dieb(m)) else { return };
        let Rolle::Raeuber(b) = self.leute[i].rolle else { return };
        let Some(bande) = self.banden.iter_mut().find(|x| x.id == b && !x.flieht) else { return };
        bande.flieht = true;
        let start = bande.start;
        let stolpert = ertappt && self.zufall.zahl() < 0.62;
        let mut m = std::mem::take(&mut self.leute[i]);
        self.verwerfen(&mut m);
        if ertappt {
            m.plan.push_back(tu(Haltung::Erwischt, 1.2));
        }
        // A bucket, a hen, his own feet.
        if stolpert && let Some(weg) = self.karte.suche(m.ort, start) {
            let weit = self.zufall.zwischen(6., 12.);
            let (mut o, mut rest) = (m.ort, weit);
            for p in weg {
                let d = abstand(o, p);
                if d > rest {
                    o = [o[0] + (p[0] - o[0]) * rest / d, o[1] + (p[1] - o[1]) * rest / d];
                    break;
                }
                (o, rest) = (p, rest - d);
            }
            m.plan.extend([Tun::Renn(o), tu(Haltung::Hinfallen, 1.6), tu(Haltung::Aufrappeln, 1.9)]);
        }
        m.plan.extend([Tun::Renn(start), Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort)]);
        self.leute[i] = m;
    }
    /// A hand on his collar: he drops the loot and his purse, and before he may go he sweeps the street.
    fn am_kragen(&mut self, id: u32, wache: u32) {
        let Some(i) = self.leute.iter().position(|m| m.id == id) else { return };
        let Rolle::Raeuber(b) = self.leute[i].rolle else { return };
        let Some(bande) = self.banden.iter_mut().find(|x| x.id == b && !x.gefasst) else { return };
        (bande.flieht, bande.gefasst) = (true, true);
        let start = bande.start;
        let mut m = std::mem::take(&mut self.leute[i]);
        self.verwerfen(&mut m);
        // One step from the edge of the valley counts as well.
        (m.tempo, m.fort) = (0., false);
        let (ort, name) = (m.ort, m.name.clone());
        let platz = self.daneben(id, ort).unwrap_or(ort);
        m.plan.extend([
            Tun::Tu(Haltung::Erwischt, 1.2, Wirkung::Fallen),
            Tun::Geh(platz),
            tu(Haltung::Fegen, 17.),
            tu(Haltung::Verbeugen, 2.4),
            Tun::Renn(start),
            Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort),
        ]);
        self.leute[i] = m;
        for j in 0..self.leute.len() {
            if self.leute[j].ziel != Some(id) {
                continue;
            }
            self.leute[j].ziel = None;
            self.neu_planen(j);
            let mut p = vec![Tun::Schau(ort)];
            if self.leute[j].id == wache {
                p.extend([tu(Haltung::Zeigen, 3.26), tu(Haltung::Lachen, 1.84), tu(Haltung::Stehen, 12.), tu(Haltung::Lachen, 1.84)]);
            } else {
                p.extend([tu(Haltung::Lachen, 1.84), tu(Haltung::Stehen, 4.)]);
            }
            self.leute[j].plan.extend(p);
        }
        let geld = 3 + self.zufall.unter(4) as i32;
        self.bucht(crate::kasse::Posten::Dank, geld);
        self.geschichte.erwischt = self.tag();
        self.melde(Was::Erwischt(name, geld), ort);
    }
    /// He has got away, but only just.
    pub(crate) fn jagd_hoert(&mut self, e: &Ereignis) {
        let Ereignis::Fortgegangen { mensch: m } = e else { return };
        if m.traegt().is_none() && self.diebesbande(m).is_some_and(|b| b.flieht && b.gehoert && !b.gefasst && !b.gemeldet) {
            self.melde(Was::Entwischt(m.name.clone()), m.ort);
        }
    }
    /// The shout of the lord: he drops everything and runs, and every guard who hears it runs as well.
    pub(crate) fn haltet_ihn(&mut self, id: u32) -> bool {
        let Some(d) = self.leute.iter().find(|m| m.id == id && self.ist_dieb(m)) else { return false };
        let (ort, name, voll) = (d.ort, d.name.clone(), d.traegt().is_some());
        if self.diebesbande(d).is_none_or(|x| x.flieht || x.gefasst) {
            return false;
        }
        let wachen: Vec<u32> = self.leute.iter().filter(|m| self.ist_wache(m) && m.hoch <= 0. && abstand(m.ort, ort) < RUFWEITE).map(|m| m.id).collect();
        self.greife_an(&wachen, id);
        self.auf_und_davon(id, false);
        self.banden.iter_mut().filter(|b| b.dieb).for_each(|b| b.gemeldet = true);
        if let Some(m) = self.leute.iter_mut().find(|m| m.id == id) {
            m.plan.push_front(Tun::Tu(Haltung::Aufschrecken, 0.9, Wirkung::Fallen));
        }
        // Scared off with empty hands he will try again soon.
        if !voll {
            self.geschichte.letzter_dieb = self.geschichte.letzter_dieb.saturating_sub(2);
        }
        self.merke_entschieden(crate::stunde::Tat::Verjagt, ort);
        self.melde(Was::Entwischt(name), ort);
        true
    }
}
