//! Market, leisure, music and children.
use super::{Fuhre, Haltung, KORB, Mensch, Plan, Tun, Wer, Wirkung};
use crate::bauen::Art::*;
use crate::welt::Stelle;
use crate::{Ort, Ware, Ware::*, Welt, abstand};

impl Welt {
    /// A firm road leads to the square: one goes once more, and stays longer.
    pub fn markt_trocken(&self) -> bool {
        let Some(b) = self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig()) else { return false };
        (0..32).any(|k| {
            let w = k as f32 * std::f32::consts::TAU / 32.;
            self.land.fest([b.ort[0] + 9.8 * w.sin(), b.ort[1] + 9.8 * w.cos()]) > 0
        })
    }
    /// Along to one of the stalls for a look and a word.
    pub(super) fn marktgang(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        let id = self.heim(m.haushalt);
        let Some(heim) = self.bau(id) else { return false };
        let markt = self.marktort();
        let viele = if heim.art == Wohnhaus { 1 } else { self.haushalte.iter().filter(|h| h.haus.is_none()).count() as u16 };
        let essen = heim.lager.essen() + Ware::ESSEN.iter().map(|&w| self.kommt(id, w)).sum::<u16>();
        let braucht = |w: Ware| {
            let hh = self.haushalt(m.haushalt);
            match w {
                Bier => heim.art == Wohnhaus && hh.is_some_and(|h| h.bier < 0.8) && self.kommt(id, Bier) == 0,
                Tuch => heim.art == Wohnhaus && hh.is_some_and(|h| h.tuch < 0.4) && heim.lager[Tuch] + self.kommt(id, Tuch) == 0,
                Werkzeug => {
                    heim.art == Wohnhaus
                        && heim.lager[Werkzeug] + self.kommt(id, Werkzeug) == 0
                        && self
                            .leute
                            .iter()
                            .chain([m])
                            .any(|x| x.haushalt == m.haushalt && x.arbeit.and_then(|a| self.bau(a)).is_some_and(|b| b.geschirr <= 0. && b.art != Schmiede))
                }
                // Food for the days until the next market, and what nobody has at home smells best. On other days a fresh loaf or two.
                _ if !self.fremder_markt() => w.essbar() && essen < 3 * viele,
                _ => w.essbar() && essen < if heim.lager[w] == 0 { 2 * KORB } else { KORB } * viele,
            }
        };
        let mut buden: Vec<_> = self
            .staende
            .iter()
            .filter(|s| s.offen(self.zeit) && s.wer != Some(m.id))
            .map(|s| {
                let da = self.bau(markt).is_some_and(|b| b.art == Marktplatz && self.uebrig(b, s.ware) > 0);
                (s.platz, s.blick, (da && braucht(s.ware)).then_some(s.ware))
            })
            .collect();
        if buden.iter().any(|b| b.2.is_some()) {
            buden.retain(|b| b.2.is_some())
        } else if !self.fremder_markt() && !self.am_markt_daheim(m) {
            // Just to look, nobody crosses the village on a day like any other.
            return false;
        } else {
            buden.extend(self.haendler.iter().filter(|h| h.da).map(|h| (h.platz, h.blick, None)))
        }
        if buden.is_empty() {
            return false;
        }
        // Whoever finds a stall crowded goes to the next one, or waits a step behind.
        let erste = self.zufall.unter(buden.len());
        let frei = (0..buden.len()).map(|i| buden[(erste + i) % buden.len()]).find_map(|(o, b, ware)| {
            let l = abstand(o, b).max(0.1);
            let v = [(b[0] - o[0]) / l, (b[1] - o[1]) / l];
            [(0., 1.5), (-0.91, 1.5), (0.91, 1.5), (-0.46, 2.4), (0.46, 2.4)]
                .map(|(q, t)| [o[0] + v[0] * t - v[1] * q, o[1] + v[1] * t + v[0] * q])
                .into_iter()
                .take(if ware.is_some() { 5 } else { 3 })
                .find(|&q| self.frei_fuer(m.id, q))
                // The child stands on that side, and at the corner post it would hang in the cloth.
                .map(|q| (o, b, ware, q, (q[0] - o[0]) * -v[1] + (q[1] - o[1]) * v[0] < 0.7))
        });
        let Some((o, b, ware, platz, zu_zweit)) = frei else { return false };
        // The little ones come along, by the hand.
        if m.wer != Wer::Kind && p.is_empty() && zu_zweit {
            let kind = self
                .leute
                .iter()
                .filter(|k| k.wer == Wer::Kind && k.haushalt == m.haushalt && k.hand.is_none() && k.drin.is_none() && !k.krank)
                .map(|k| (abstand(k.ort, m.ort), k.id, k.ort));
            if let Some((d, id, ort)) = kind.filter(|k| k.0 < 45.).min_by(|a, b| a.0.total_cmp(&b.0)) {
                let k = ((d - 1.) / d.max(0.1)).max(0.);
                let hin = [m.ort[0] + (ort[0] - m.ort[0]) * k, m.ort[1] + (ort[1] - m.ort[1]) * k];
                p.push_back(Tun::Geh(if self.karte.gut(hin) { hin } else { self.gegenueber(ort, m.ort) }));
                p.push_back(Tun::Tu(Haltung::Winken, 1.2, Wirkung::AnHand(id)));
                p.push_back(Tun::Tu(Haltung::Stehen, 1.4, Wirkung::Nichts));
            }
        }
        // First a look at what the others have, and a word with whoever stands there too.
        let wer = self.dorf().filter(|x| {
            x.id != 0 && x.id != m.id && x.drin.is_none() && x.tot.is_none() && matches!(x.haltung, Haltung::Stehen | Haltung::Reden | Haltung::Lachen | Haltung::Zeigen)
        });
        let wer = wer.map(|x| (abstand(x.ort, b), x.ort, x.id)).filter(|x| x.0 < 9. && abstand(x.1, m.ort) > 0.95).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| (x.1, x.2));
        if let Some((z, id)) = wer.filter(|_| self.zufall.zahl() < 0.6) {
            let k = 0.95 / abstand(z, m.ort);
            let hier = [z[0] + (m.ort[0] - z[0]) * k, z[1] + (m.ort[1] - z[1]) * k];
            if self.karte.frei(hier) && self.frei_fuer(m.id, hier) {
                p.push_back(Tun::Geh(hier));
                p.push_back(Tun::Schau(z));
                let t = self.zufall.zwischen(4., 9.);
                p.push_back(Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Anrede(id, t)));
                p.push_back(Tun::Tu(Haltung::Reden, t, Wirkung::Nichts));
                p.push_back(if self.zufall.zahl() < 0.5 { Tun::Tu(Haltung::Lachen, 1.84, Wirkung::Nichts) } else { Tun::Tu(Haltung::Zeigen, 3.26, Wirkung::Nichts) });
            }
        }
        p.push_back(Tun::Geh(platz));
        p.push_back(Tun::Schau(o));
        p.push_back(Tun::Tu(Haltung::Stehen, 3., Wirkung::Nichts));
        if let Some(w) = ware {
            let da = self.bau(markt).map_or(1, |b| self.uebrig(b, w));
            let n = if w.essbar() { da.min(2) } else { 1 };
            p.push_back(Tun::Tu(Haltung::Kaufen, 5.6, Wirkung::Nimm(Stelle::Bau(markt), w, n)));
            self.bringe(p, id, w, n);
        } else {
            p.push_back(Tun::Tu(Haltung::Reden, 5.6, Wirkung::Nichts));
        }
        true
    }
    pub(super) fn musse(&mut self, m: &mut Mensch, p: &mut Plan) {
        let abends = self.stunde() > 17.;
        if self.vor_dem_tor(m, p) {
            return;
        }
        // The wash comes in before anybody looks for a dry spot.
        if self.regnet() && (m.wer == Wer::Frau && m.fuhre == Fuhre::Hand && self.waesche(m, p) || self.unterstellen(m, p)) {
            return;
        }
        if self.aufspielen(m, p) || self.weihnachtsmarkt(m, p) {
            return;
        }
        if self.bewirten(m, p) || self.schankplatz(m, p) || self.matt(m, p) {
            return;
        }
        // When the tap runs dry, the news still goes round in the yard.
        if m.wer != Wer::Kind && !self.bauten.iter().any(|b| b.art == Taverne && b.fertig() && b.lager[Bier] > 0) {
            self.tuscheln(m);
        }
        if self.bahn.is_some() && self.am_eis(m, p) {
            return;
        }
        // The dead are not forgotten the next day.
        if self.haushalt(m.haushalt).is_some_and(|h| h.trauer > 0.2) && self.zufall.zahl() < 0.35 {
            if let Some(g) = self.graeber.last().map(|g| g.ort) {
                p.push_back(Tun::Geh([g[0] + self.zufall.zwischen(-1.2, 1.2), g[1] + 1.7]));
                p.push_back(Tun::Schau(g));
                p.push_back(Tun::Tu(Haltung::Trauern, 27., Wirkung::Nichts));
                return;
            }
        }
        // Where a stall is up one looks what there is.
        if self.zufall.zahl() < if self.fremder_markt() { 0.5 } else { 0.28 } && self.marktgang(m, p) {
            return;
        }
        if self.zufall.zahl() < 0.9 && self.zeitvertreib(m, p) {
            return;
        }
        // The well is where one meets, then the own door, the store, the castle.
        let ziele = [self.bauten[0].id, self.heim(m.haushalt), self.bauten[1.min(self.bauten.len() - 1)].id];
        // On days without a market its square belongs to whoever has time: the bench, the well, a chat.
        let markt = self.marktleben(m.ort);
        let mitte = match (self.zufall.unter(6), markt) {
            (3 | 4, Some(o)) => o,
            (k @ 0..=2, _) => self.bau(ziele[k]).unwrap().tuer(),
            _ => crate::hof::PLATZ,
        };
        if m.id % 3 != 0 || abends {
            let platz = if Some(mitte) == markt { self.sitzplatz(m.id, mitte, 11.) } else { None }.or_else(|| self.sitzplatz(m.id, m.ort, 24.));
            if self.setze_hin(platz, 21., p) {
                return;
            }
        }
        let r = 5.;
        // Not into the well.
        let innen = if mitte == crate::hof::PLATZ || Some(mitte) == markt { 2.3 } else { 1. };
        let (w, l) = (self.zufall.zwischen(0., 6.28), self.zufall.zwischen(innen, r));
        let o = [mitte[0] + l * w.sin(), mitte[1] + l * w.cos()];
        p.push_back(Tun::Geh(o));
        let t = self.zufall.zwischen(8., 20.);
        self.umsehen(m, o, mitte, t, p);
    }
    /// The middle of the market square, for whoever lives within a short walk, on a day without strangers and by daylight.
    pub(crate) fn marktleben(&self, von: Ort) -> Option<Ort> {
        let frei = !self.fremder_markt() && (7. ..20.).contains(&self.stunde()) && self.feier.is_none() && !self.haendler.iter().any(|h| h.da);
        self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig() && frei && abstand(b.ort, von) < 70.).map(|b| b.ort)
    }
    pub fn regnet(&self) -> bool {
        self.himmel().schuettet(self.uhr())
    }
    /// A dry spot against the wall of a house near by, with the way one looks out from there. Rather beside somebody who waits already.
    pub(super) fn dachkante(&self, m: &Mensch, weit: f32) -> Option<(Ort, Ort, Option<(u32, Ort)>)> {
        let mut wahl = vec![];
        for b in self.bauten.iter().filter(|b| b.fertig() && matches!(b.art, Wohnhaus | Lager | Taverne | Backstube | Muehle) && abstand(b.ort, m.ort) < weit) {
            let [mx, mz] = b.art.plan().mass;
            for x in [-1.5, 1.5, -2.3, 2.3].into_iter().filter(|x: &f32| x.abs() < mx / 2. - 0.3) {
                let o = b.welt([x, mz / 2. + 0.5]);
                if self.karte.frei(o) && self.frei_fuer(m.id, o) {
                    let da = self
                        .dorf()
                        .filter(|x| x.id != m.id && x.id != 0 && x.drin.is_none() && x.tempo == 0. && (0.7..2.6).contains(&abstand(x.ort, o)))
                        .map(|x| (x.id, x.ort))
                        .next();
                    wahl.push((abstand(o, m.ort) - if da.is_some() { 9. } else { 0. }, o, b.welt([x, mz / 2. + 5.]), da));
                }
            }
        }
        wahl.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| (x.1, x.2, x.3))
    }
    /// Puddles are what rain is for, says one child in four, until it thunders. The others run home and stay there.
    fn pfuetzen(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        let heim = self.heim(m.haushalt);
        if !self.regnet() || (m.id * 7 + self.tag()) % 4 == 0 && self.himmel().gewitter(self.uhr()) < 0.3 || self.bau(heim).is_none() {
            return false;
        }
        self.heimwaerts(m, p);
        if let Some(Tun::Geh(o)) = p.front().cloned() {
            p[0] = Tun::Renn(o);
        }
        p.push_back(Tun::Tu(Haltung::Stehen, self.zufall.zwischen(12., 26.), Wirkung::Nichts));
        true
    }
    /// It pours: whoever has nothing to do stays in, goes in, or waits under the eaves and talks about the weather.
    fn unterstellen(&mut self, m: &mut Mensch, p: &mut Plan) -> bool {
        // While there is work to be had, a short look at the sky does.
        let kurz = if self.arbeitszeit() { 0.45 } else { 1. };
        if m.drin.is_some() {
            let t = kurz * self.zufall.zwischen(12., 26.);
            p.push_back(Tun::Tu(Haltung::Stehen, t, Wirkung::Nichts));
            return true;
        }
        if (m.id + self.tag()) % 3 != 0
            && let Some((o, hinaus, wer)) = self.dachkante(m, 30.)
        {
            p.extend([Tun::Geh(o), Tun::Schau(wer.map_or(hinaus, |w| w.1))]);
            let t = kurz * self.zufall.zwischen(6., 13.);
            if let Some((id, _)) = wer {
                p.push_back(Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Anrede(id, t)));
                p.push_back(Tun::Tu(Haltung::Reden, t, Wirkung::Nichts));
                p.push_back(Tun::Schau(hinaus));
                p.push_back(Tun::Tu(Haltung::Staunen, 2.5, Wirkung::Nichts));
            } else {
                p.push_back(Tun::Tu(Haltung::Stehen, t, Wirkung::Nichts));
                p.push_back(Tun::Tu(if m.id % 2 == 0 { Haltung::Staunen } else { Haltung::Zeigen }, 2.5, Wirkung::Nichts));
                p.push_back(Tun::Tu(Haltung::Stehen, t, Wirkung::Nichts));
            }
            return true;
        }
        let heim = self.heim(m.haushalt);
        let Some(tuer) = self.bau(heim).map(|b| b.tuer()) else { return false };
        let t = kurz * self.zufall.zwischen(16., 30.);
        p.extend([Tun::Geh(tuer), Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(heim)), Tun::Tu(Haltung::Stehen, t, Wirkung::Nichts)]);
        true
    }
    /// Nobody stares ahead for long: a look at the place, at somebody passing, a stretch, up to the castle.
    pub(crate) fn umsehen(&self, m: &Mensch, o: Ort, mitte: Ort, zeit: f32, p: &mut Plan) {
        let wer = self
            .dorf()
            .filter(|x| x.id != m.id && x.id != 0 && x.drin.is_none() && (2. ..14.).contains(&abstand(x.ort, o)))
            .min_by(|a, b| abstand(a.ort, o).total_cmp(&abstand(b.ort, o)));
        let ziele = [Some(mitte), wer.map(|x| x.ort), Some(self.bauten[0].ort)];
        let n = (zeit / 5.).ceil().max(1.);
        for (k, z) in ziele.into_iter().flatten().cycle().take(n as usize).enumerate() {
            if abstand(z, o) > 0.5 {
                p.push_back(Tun::Schau(z));
            }
            let was = match (m.id as usize + k) % 5 {
                1 if m.wer != Wer::Kind => Haltung::Strecken,
                3 => Haltung::Staunen,
                _ => Haltung::Stehen,
            };
            let dauer = match was {
                Haltung::Strecken => 3.7,
                Haltung::Staunen => 2.5,
                _ => zeit / n,
            };
            p.push_back(Tun::Tu(was, dauer, Wirkung::Nichts));
        }
    }
    /// Over to a bench, and down onto it.
    /// A place beside somebody who eats out of doors, off the way, and where they sit.
    pub(super) fn beim_essen(&self, m: &Mensch) -> Option<(Ort, Ort)> {
        let isst = |x: &&Mensch| {
            x.id != m.id
                && x.drin.is_none()
                && !x.auf_bank()
                && abstand(x.ort, m.ort) < 16.
                && matches!(x.plan.front(), Some(Tun::Tu(Haltung::Essen, d, Wirkung::Mittag)) if d - x.seit > 8.)
        };
        let x = self.dorf().filter(isst).min_by(|a, b| abstand(a.ort, m.ort).total_cmp(&abstand(b.ort, m.ort)))?;
        // Three make a circle, more stand in the way.
        if self.dorf().filter(|y| y.haltung == Haltung::Essen && abstand(y.ort, x.ort) < 1.8).count() > 2 {
            return None;
        }
        self.neben_wem(m, x.ort).map(|o| (o, x.ort))
    }
    /// A free place face to face with whoever is there, rather on this side.
    fn neben_wem(&self, m: &Mensch, ort: Ort) -> Option<Ort> {
        let w = (m.ort[0] - ort[0]).atan2(m.ort[1] - ort[1]);
        [0., 0.7, -0.7, 1.4, -1.4]
            .map(|q| [ort[0] + 1.15 * (w + q).sin(), ort[1] + 1.15 * (w + q).cos()])
            .into_iter()
            .find(|o| self.karte.gut(*o) && self.frei_fuer(m.id, *o) && !self.am_steg_im_weg(*o) && self.karte.sieht(*o, ort))
    }
    pub(crate) fn setze_hin(&mut self, platz: Option<(Ort, Ort)>, zeit: f32, p: &mut Plan) -> bool {
        let Some((o, blick)) = platz else { return false };
        p.push_back(Tun::Geh(o));
        p.push_back(Tun::Schau(blick));
        p.push_back(Tun::Tu(Haltung::Sitzen, zeit * self.zufall.zwischen(0.7, 1.6), Wirkung::Nichts));
        true
    }
    /// The one in the village who plays the flute; the second best juggles.
    pub fn spielleute(&self) -> [Option<u32>; 2] {
        self.spielleute_mit(None)
    }
    /// Whoever is planning right now is not in the list and has to be named.
    pub(crate) fn spielleute_mit(&self, ich: Option<&Mensch>) -> [Option<u32>; 2] {
        let mut v: Vec<(u32, u32)> = self.dorf().chain(ich).filter(|m| m.id != 0 && m.tauglich() && !self.ist_wache(m)).map(|m| (m.id.wrapping_mul(7919) % 1009, m.id)).collect();
        v.sort();
        [v.first().map(|x| x.1), v.get(1).map(|x| x.1)]
    }
    /// Music in front of the tavern when the day is done.
    fn aufspielen(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        if !(17.5..22.8).contains(&self.stunde()) || self.spielleute_mit(Some(m))[0] != Some(m.id) {
            return false;
        }
        let Some(b) = self.bauten.iter().find(|b| b.art == Taverne && b.fertig()) else { return false };
        let (t, o) = (b.tuer(), b.ort);
        let l = abstand(t, o).max(0.1);
        let v = [(t[0] - o[0]) / l, (t[1] - o[1]) / l];
        let ort = [t[0] + v[0] * 1.3 + v[1] * 1.6, t[1] + v[1] * 1.3 - v[0] * 1.6];
        if abstand(m.ort, ort) > 0.5 {
            p.push_back(Tun::Geh(ort));
        }
        p.push_back(Tun::Schau([ort[0] + v[0] * 3., ort[1] + v[1] * 3.]));
        p.push_back(Tun::Tu(Haltung::Musizieren, 38.4, Wirkung::Nichts));
        true
    }
    pub(super) fn kinderplan(&mut self, m: &mut Mensch, p: &mut Plan) {
        let h = self.stunde();
        // After supper out once more, as long as there is light.
        if (18.9..20.).contains(&h) || h > 20.6 || h > 20. && h > self.sonne().1 + 0.5 {
            self.heimwaerts(m, p);
            p.push_back(Tun::Tu(if h > 20.6 { Haltung::Liegen } else { Haltung::Essen }, 30., Wirkung::Nichts));
            return;
        }
        if self.matt(m, p) || self.pfuetzen(m, p) {
            return;
        }
        if self.bahn.is_some() && (self.rutschtag() || self.zufall.zahl() < 0.6) && self.schlittern(m, p) {
            return;
        }
        if self.zufall.zahl() < 0.16 {
            let platz = self.sitzplatz(m.id, m.ort, 18.);
            if self.setze_hin(platz, 15., p) {
                return;
            }
        }
        let heim = self.bau(self.heim(m.haushalt)).map_or(m.ort, |b| b.tuer());
        // Children follow whatever is going on: another child, a site, the stage at the lake.
        let anderes = self
            .dorf()
            .filter(|x| x.wer == Wer::Kind && x.id != 0 && x.id != m.id && x.drin.is_none() && x.tot.is_none())
            .map(|x| x.ort)
            .min_by(|a, b| abstand(*a, m.ort).total_cmp(&abstand(*b, m.ort)));
        // Who stands about playing within reach gets caught.
        let faengt = self
            .dorf()
            .filter(|x| x.wer == Wer::Kind && x.id != 0 && x.id != m.id && x.drin.is_none() && (1.8..12.).contains(&abstand(x.ort, m.ort)))
            .filter(|x| matches!(x.plan.front(), Some(Tun::Tu(Haltung::Spielen, d, Wirkung::Nichts)) if d - x.seit > abstand(x.ort, m.ort) / 2.5 + 0.8))
            // Close to a wall the nearest free ground may lie behind it.
            .map(|x| {
                let t = 0.7 / abstand(x.ort, m.ort);
                (x.id, x.ort, [0, 1].map(|k| x.ort[k] + (m.ort[k] - x.ort[k]) * t))
            })
            .filter(|x| self.karte.frei(x.2))
            .min_by(|a, b| abstand(a.1, m.ort).total_cmp(&abstand(b.1, m.ort)));
        let baustelle = self.bauten.iter().filter(|b| !b.fertig()).map(|b| b.welt([b.art.plan().mass[0] / 2. + 3.5, 2.])).find(|o| !self.zu_weit(m, *o));
        let platz = self.spielplatz(m);
        let mitte = match (self.zufall.unter(8), anderes.filter(|o| !self.zu_weit(m, *o)), baustelle) {
            (0..=2, Some(o), _) => o,
            (3, _, Some(o)) => o,
            (4, ..) => heim,
            _ => platz,
        };
        // Nothing is as good as market day.
        let mitte = match self.haendler.iter().find(|h| h.da).map(|h| h.blick).or_else(|| self.staende.iter().find(|s| s.da).map(|s| s.blick)) {
            Some(o) if (self.fremder_markt() || self.am_markt_daheim(m)) && self.zufall.zahl() < 0.6 => o,
            _ => mitte,
        };
        let (w, l) = (self.zufall.zwischen(0., 6.28), self.zufall.zwischen(0.8, 7.));
        let ziel = [mitte[0] + l * w.sin(), mitte[1] + l * w.cos()];
        // Not out onto the lake, whether it is water or ice.
        // And not into a wall, or the round begins on whichever side one comes out.
        let ziel = if !self.karte.frei(ziel) { self.karte.nah_ort(ziel).unwrap_or(heim) } else { ziel };
        p.push_back(if self.zufall.zahl() < 0.5 { Tun::Renn(ziel) } else { Tun::Geh(ziel) });
        let t = self.zufall.zwischen(5., 16.);
        match self.zufall.unter(4) {
            0 => self.umsehen(m, ziel, mitte, t, p),
            // Hopping on the spot is for company. Alone one runs a round or two.
            1 | 2 if faengt.is_some() => {
                let (id, o, neben) = faengt.unwrap();
                p.clear();
                p.push_back(Tun::Renn(neben));
                p.push_back(Tun::Schau(o));
                p.push_back(Tun::Tu(Haltung::Abschlagen, 0.5, Wirkung::Gefangen(id)));
                p.push_back(Tun::Tu(Haltung::Abschlagen, 0.5, Wirkung::Nichts));
                let w = (m.ort[0] - o[0]).atan2(m.ort[1] - o[1]) + self.zufall.zwischen(-0.8, 0.8);
                let fort = [o[0] + 5. * w.sin(), o[1] + 5. * w.cos()];
                if self.karte.frei(fort) {
                    p.push_back(Tun::Renn(fort));
                }
                p.push_back(Tun::Tu(Haltung::Spielen, 4., Wirkung::Nichts));
            }
            1 | 2 if anderes.is_some_and(|o| abstand(o, ziel) < 5.) => {
                p.push_back(Tun::Schau(anderes.unwrap()));
                p.push_back(Tun::Tu(Haltung::Spielen, t.min(9.), Wirkung::Nichts));
            }
            _ => {
                let r = self.zufall.zwischen(1.8, 3.4);
                let mut hier = ziel;
                for k in 1..4 + self.zufall.unter(4) {
                    let a = w + k as f32 * 1.5;
                    let o = [ziel[0] + r * (a.sin() - w.sin()), ziel[1] + r * (a.cos() - w.cos())];
                    if self.karte.frei(o) && self.karte.sieht(hier, o) {
                        hier = o;
                        p.push_back(Tun::Renn(o));
                    }
                }
                p.push_back(Tun::Tu(Haltung::Spielen, 2.6, Wirkung::Nichts));
            }
        }
    }
}
