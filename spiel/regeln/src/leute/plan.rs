//! What somebody takes on next, and how goods are fetched and brought.
use super::{BANKNAH, Fuhre, Haltung, Mensch, Plan, Rolle, Tagwerk, Tun, Wer, Wirkung, griffweite, zeit_fuer};
use crate::bauen::{Art::*, Bau, Betrieb, Weise};
use crate::welt::{Ding, Stelle};
use crate::{Ort, Ware, Ware::*, Welt, abstand};
use std::f32::consts::FRAC_PI_2;

impl Welt {
    // Plans
    /// Where one stands to lift from a heap, and which way one looks: never in the middle of it.
    fn vor_haufen(&self, d: &Ding) -> Option<(Ort, f32)> {
        // A single sheaf is no sack: it is taken up from before the feet.
        let [rechts, vor] = if d.ware == Korn && d.menge == 1 { [0., 0.48] } else { griffweite(d.ware) };
        // Boards and trunks lie across, one walks along them. Round anything else there are eight ways.
        let (ab, n) = if matches!(d.ware, Stamm | Bretter) { (FRAC_PI_2, 2) } else { (0., 8) };
        (0..n)
            .map(|k| d.dreh + ab + k as f32 * std::f32::consts::TAU / n as f32)
            .map(|a| ([d.ort[0] - vor * a.sin() + rechts * a.cos(), d.ort[1] - vor * a.cos() - rechts * a.sin()], a))
            .find(|(o, _)| self.karte.frei(*o) && !self.land.nass(*o) && self.karte.sieht(*o, d.ort))
    }
    pub(crate) fn hole(&self, plan: &mut Plan, von: Stelle, ort: Ort, w: Ware, n: u16) {
        if let Stelle::Bau(id) = von
            && let Some(b) = self.bau(id)
        {
            let z = if b.baustapel(w).is_some() { self.griff(b, w).1 } else { self.stapel(b, w).map_or(b.ort, |s| s.0) };
            let (o, z) = b.ausgabe(w).filter(|_| b.fertig()).unwrap_or((ort, z));
            plan.push_back(Tun::Geh(o));
            plan.push_back(Tun::Schau(z));
        } else if let Stelle::Ding(id) = von
            && let Some(d) = self.dinge.iter().find(|d| d.id == id && (d.holz > 0 || d.hoch > 0.))
        {
            // Beside the log and along it, so that it goes up on the right shoulder. A trestle has feet that stand out.
            let r = if d.hoch > 0. { 0.62 } else { 0.41 };
            let neben = |a: f32| [d.ort[0] + r * a.cos(), d.ort[1] - r * a.sin()];
            // Boards on it are taken from the front, whatever the fields say.
            let w = [d.dreh, d.dreh + std::f32::consts::PI].into_iter().find(|&a| d.hoch > 0. || self.karte.frei(neben(a))).unwrap_or(d.dreh);
            let o = neben(w);
            plan.push_back(Tun::Geh(o));
            plan.push_back(Tun::Schau([o[0] + 2. * w.sin(), o[1] + 2. * w.cos()]));
        } else if let Stelle::Ding(id) = von
            && let Some((o, a)) = self.dinge.iter().find(|d| d.id == id).and_then(|d| self.vor_haufen(d))
        {
            plan.push_back(Tun::Geh(o));
            plan.push_back(Tun::Schau([o[0] + 2. * a.sin(), o[1] + 2. * a.cos()]));
        } else {
            // A house may have gone up over it since: from the edge one still reaches it.
            let o = self.legeplatz(ort);
            plan.push_back(Tun::Geh(o));
            if o != ort {
                plan.push_back(Tun::Schau(ort));
            }
        }
        // From the trestle nobody has to bend down.
        let hoch = matches!(von, Stelle::Ding(id) if self.dinge.iter().any(|d| d.id == id && d.hoch > 0.));
        plan.push_back(Tun::Tu(Haltung::Heben, if hoch { 0.6 } else { zeit_fuer(w) }, Wirkung::Nimm(von, w, n)));
    }
    pub(crate) fn bringe(&self, plan: &mut Plan, id: u32, w: Ware, n: u16) {
        let Some(b) = self.bau(id) else { return };
        let (hier, dort) = self.griff(b, w);
        plan.push_back(Tun::Geh(hier));
        plan.push_back(Tun::Schau(dort));
        plan.push_back(Tun::Tu(Haltung::Ablegen, zeit_fuer(w), Wirkung::Gib(Stelle::Bau(id), w, n)));
    }
    pub(crate) fn heimwaerts(&self, m: &Mensch, plan: &mut Plan) {
        let id = self.heim(m.haushalt);
        if m.drin != Some(id) {
            if let Some(b) = self.bau(id) {
                plan.push_back(Tun::Geh(b.tuer()));
                plan.push_back(Tun::Schau(b.ort));
                plan.push_back(Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(id)));
            }
        }
    }
    pub(crate) fn wagen_heim(&self, m: &Mensch) -> Plan {
        let art = if m.fuhre == Fuhre::Ochse { Ochsenstall } else { Karrenschuppen };
        let stall = self.bauten.iter().filter(|b| b.art == art && b.fertig()).min_by_key(|b| (m.arbeit != Some(b.id), abstand(b.ort, m.ort) as i32));
        let mut p = Plan::new();
        if let Some(b) = stall {
            if m.fuhre == Fuhre::Karre {
                self.karre_einstellen(m, b, &mut p);
            } else {
                let [vor, hier, blick] = self.stellplatz(b);
                if !m.lose {
                    p.extend([Tun::Geh(vor), Tun::Geh(hier), Tun::Schau(blick)]);
                }
                self.ausspannen(m, b, &mut p);
            }
            return p;
        }
        p.push_back(Tun::Tu(Haltung::Stehen, 1.5, Wirkung::Karre(Fuhre::Hand)));
        p
    }
    /// Beside the door of the stable: where one comes from with ox and wagon, where one stands, the way one looks there.
    pub fn stellplatz(&self, b: &Bau) -> [Ort; 3] {
        let [x, z] = b.art.plan().mass.map(|d| d / 2.);
        let platz = |q: f32, r: f32| [b.welt([q, z + 4.6]), b.welt([q, z + r]), b.welt([q, 0.])];
        let seiten = [x - 0.7, 0.7 - x];
        let t = b.tuer();
        if let Some(p) = seiten.map(|q| platz(q, 2.2)).into_iter().find(|p| self.karte.frei(p[0]) && self.karte.sieht(t, p[1]) && self.karte.sieht(p[1], p[0])) {
            return p;
        }
        // A wall or a neighbour stands close in front: what is left on this side of it, and be it the doorstep.
        let eng = [2.2, 1.6, 1.1].into_iter().flat_map(|r| [seiten[0], seiten[1], 0.].map(|q| platz(q, r)));
        let [_, hier, blick] = eng.into_iter().find(|p| self.karte.frei(p[1]) && self.karte.sieht(t, p[1])).unwrap_or([t, t, b.ort]);
        [hier, hier, blick]
    }
    /// With a cart one comes straight up to a door and stops before the step: the cart fits in between, the ox stands clear of porch and benches.
    pub(super) fn zufahrt(&self, m: &Mensch, p: &mut Plan) {
        if m.fuhre == Fuhre::Hand || m.rolle != Rolle::Dorf {
            return;
        }
        self.karre_heraus(m, p);
        let mut i = 0;
        while i < p.len() {
            if matches!(p[i], Tun::Geh(x) if self.bauten.iter().any(|b| b.art == Karrenschuppen && b.fertig() && b.drin(x, 1.))) {
                i += 1;
                continue;
            }
            // The workshop hands goods out on the raised floor. Wheels stop beside the steps,
            // even when the pedestrian pickup point is deep inside the building.
            if let (Tun::Geh(_), Some(Tun::Schau(_)), Some(Tun::Tu(_, _, Wirkung::Gib(Stelle::Bau(id), ..) | Wirkung::Nimm(Stelle::Bau(id), ..)))) =
                (&p[i], p.get(i + 1), p.get(i + 2))
                && let Some(b) = self.bau(*id).filter(|b| b.fertig() && b.hofmauer())
            {
                let vorn = b.mass()[1] * 0.5;
                let platz = [2.4, -2.4].map(|x| b.welt([x, vorn + 2.55]));
                let o = platz.into_iter().find(|&o| self.karte.frei(o) && self.frei_fuer(m.id, o)).unwrap_or_else(|| b.welt([0., vorn + 2.5]));
                p[i] = Tun::Geh(if m.fuhre == Fuhre::Karre { self.karrenplatz(o, Some(b.ort)) } else { o });
                p[i + 1] = Tun::Schau(b.ort);
                i += 1;
                continue;
            }
            // At a building site the load comes off before the heap it belongs to, and the wheels stay clear of it.
            if let (Some(Tun::Schau(_)), Some(Tun::Tu(_, _, Wirkung::Gib(Stelle::Bau(id), w, _) | Wirkung::Nimm(Stelle::Bau(id), w, _)))) = (p.get(i + 1), p.get(i + 2))
                && matches!(p[i], Tun::Geh(_))
                && let Some((b, [x, z])) = self.bau(*id).and_then(|b| Some((b, b.baustapel(*w)?)))
                && let Some(a) = (if m.fuhre == Fuhre::Karre { [2.6, 2.2, 1.9] } else { [2., 1.7, 1.4] }).map(|r| b.welt([x, z + r])).into_iter().find(|&a| self.karte.frei(a))
            {
                let hin = b.welt([x, z]);
                (p[i], p[i + 1]) = (Tun::Geh(a), Tun::Schau(hin));
                i += 1;
                continue;
            }
            if let Tun::Geh(x) = p[i]
                && let Some(b) = self.bauten.iter().find(|b| b.fertig() && !matches!(b.art, Marktplatz | Acker | Weide | Weg) && abstand(b.tuer(), x) < 1.)
            {
                let l = abstand(x, b.ort).max(0.1);
                let vor = |r: f32| [x[0] + (x[0] - b.ort[0]) / l * r, x[1] + (x[1] - b.ort[1]) / l * r];
                // The cart goes ahead of its pusher.
                if let Some(a) = if m.fuhre == Fuhre::Karre { [2.35, 2., 1.6] } else { [1.6; 3] }.map(vor).into_iter().find(|&a| self.karte.frei(a)) {
                    p[i] = Tun::Geh(a);
                }
                if m.fuhre == Fuhre::Ochse
                    && let Some(a) = [7.5, 6., 4.5].map(vor).into_iter().find(|&a| self.karte.frei(a))
                {
                    p.insert(i, Tun::Geh(a));
                    i += 1;
                }
            }
            // Wherever else one stops: not with the cart in the wall.
            if let (&Tun::Geh(x), Fuhre::Karre, false) = (&p[i], m.fuhre, matches!(p.get(i + 1), Some(Tun::Geh(_)))) {
                p[i] = Tun::Geh(self.karrenplatz(x, if let Some(Tun::Schau(z)) = p.get(i + 1) { Some(*z) } else { None }));
            }
            i += 1;
        }
    }
    /// Whoever stores something in a cellar or fetches it from there goes down the stairs with it. It takes no longer than before.
    pub(super) fn hinunter(&self, m: &Mensch, p: &mut Plan) {
        if m.fuhre != Fuhre::Hand || m.rolle != Rolle::Dorf {
            return;
        }
        let keller = |id: u32| self.bau(id).is_some_and(|b| b.art == Keller && b.fertig());
        let mut i = 1;
        while i < p.len() {
            let rein = match &mut p[i] {
                Tun::Tu(_, t, Wirkung::Nimm(Stelle::Bau(id), ..) | Wirkung::Gib(Stelle::Bau(id), ..)) if keller(*id) => {
                    *t -= 0.4;
                    Some(*id)
                }
                _ => None,
            };
            if let Some(id) = rein {
                p.insert(i, Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(id)));
                i += 1;
            }
            i += 1;
        }
    }
    /// Nobody plans the rest of the day down there.
    pub(super) fn herauf(&self, m: &mut Mensch) {
        if let Some(b) = m.drin.and_then(|id| self.bau(id)).filter(|b| b.art == Keller)
            && !self.bleibt_drin(m)
        {
            (m.drin, m.ort) = (None, b.tuer());
            if self.leute.iter().any(|n| n.id != 0 && n.id != m.id && n.drin.is_none() && abstand(n.ort, m.ort) < 0.6) {
                m.ort = self.daneben(m.id, m.ort).unwrap_or(m.ort);
            }
        }
    }
    pub(super) fn plane(&mut self, m: &mut Mensch) -> Plan {
        let mut p = Plan::new();
        if m.hoch > 0. && self.laube(m.ort).is_none() {
            self.oben_plan(m, &mut p);
            return p;
        }
        if m.abgang {
            return self.fluchtplan(m);
        }
        match m.rolle {
            Rolle::Haendler(id) => return self.haendler_plan(m, id),
            Rolle::Raeuber(id) => return self.raeuber_plan(m, id),
            Rolle::Fremder => return self.gast_am_feuer(m).unwrap_or_else(|| self.fremder_plan(m)),
            Rolle::Nachbar(h) => return self.nachbar_plan(m, h),
            Rolle::Dorf => {}
        }
        if self.muhme.is_some() && m.traegt().is_none() && self.zur_muhme(m, &mut p) {
            return p;
        }
        if m.rotte.is_some() && self.rotten_plan(m, &mut p) || m.bote.is_some() && self.bote_plan(m, &mut p) {
            return p;
        }
        // The horn: the load down, then off. Supper has to wait.
        if self.ist_wache(m) && m.fuhre == Fuhre::Hand && !m.buendel && (self.alarm() || self.im_zug(m) || self.bedroht(m.ort, 16.).is_some()) && self.ans_werk(m, &mut p) {
            return p;
        }
        if let Some((w, n)) = m.traegt() {
            // Whatever went wrong, the load goes to a store or stays where it is.
            match self.senke(m.ort, w, n) {
                Some((id, _)) => self.bringe(&mut p, id, w, n),
                None => p.push_back(Tun::Tu(Haltung::Ablegen, 1.2, Wirkung::Gib(Stelle::Ding(0), w, n))),
            }
            return p;
        }
        if m.festlast().is_some() && !self.festgriff(m, &mut p) {
            self.festlast_weg(m, &mut p);
        }
        if !p.is_empty() {
            return p;
        }
        // Cart and ox go back to their shed before supper, not along to the dance.
        if m.fuhre != Fuhre::Hand && (!self.arbeitszeit() || self.hat_urteil(m.id) || m.krank() || self.feiert().is_some()) {
            return self.wagen_heim(m);
        }
        if self.haushalt(m.haushalt).is_some_and(|h| h.koffer()) && self.auszug(m, &mut p) {
            m.buendel = true;
            return p;
        }
        // First the bundle has to come off the back.
        if m.buendel && !m.krank() {
            self.heimwaerts(m, &mut p);
            return p;
        }
        // Nobody steps out while they are at the door.
        if m.drin.is_some() && !self.ist_wache(m) && self.bleibt_drin(m) {
            p.push_back(Tun::Tu(Haltung::Stehen, 6., Wirkung::Nichts));
            return p;
        }
        if m.krank() || m.wund() > 0 || self.liegt_im_sterben(m) {
            self.heimwaerts(m, &mut p);
            p.push_back(Tun::Tu(Haltung::Liegen, 60., Wirkung::Nichts));
            return p;
        }
        if self.gassen_leeren(m, &mut p) {
            return p;
        }
        if self.urteil_plan(m, &mut p)
            || self.stand_ab(m, &mut p)
            || self.fang_plan(m, &mut p)
            || self.vorfall_plan(m, &mut p)
            || self.fest_plan(m, &mut p)
            || self.dank_plan(m, &mut p)
        {
            return p;
        }
        let h = self.stunde();
        let (auf, _) = self.sonne();
        let wache = self.ist_wache(m);
        if !wache {
            m.posten = None;
        }
        if wache && self.sold_plan(m, &mut p) {
            return p;
        }
        // An order goes before supper.
        if wache && (h < 11. || m.marsch || m.ziel.is_some() || self.bedroht(m.ort, 14.).is_some()) && self.wach_plan(m, &mut p) {
            return p;
        }
        let ruhetag = !wache && m.wer != Wer::Kind && self.hat_frei(m.id);
        if !ruhetag && self.fruehschicht(m, &mut p) {
            return p;
        }
        if self.zur_kapelle(m, h, &mut p) {
            return p;
        }
        let laune = (m.id % 7) as f32 * 0.09;
        // Spread the same half hour over individual ticks instead of seven groups.
        let aufbruch = (m.id.wrapping_mul(37) % 244) as f32 * crate::SCHRITT * 24. / crate::TAG;
        let werk = m.arbeit.and_then(|a| self.bau(a)).map(|b| b.art);
        let baeckt = werk == Some(Backstube);
        let morgens = if baeckt { crate::nachtleben::BACKZEIT } else { auf.max(5.6) - if werk == Some(Fischer) { 1. } else { 0. } } + aufbruch + self.weckzeit(m);
        // Whoever sits at the tavern stays a little longer.
        let zecht = !self.schankpause()
            && m.wer != Wer::Kind
            && (21. ..crate::not::SPERRSTUNDE).contains(&h)
            && self.bauten.iter().any(|b| b.art == Taverne && b.lager()[Bier] > 0 && (m.drin == Some(b.id) || abstand(b.tuer(), m.ort) < 7.));
        let nacht = h < morgens || h > if baeckt { 20.6 } else { 21.6 } + laune && !zecht;
        if m.wer != Wer::Kind && h >= morgens {
            if m.tagwerk.tag != self.tag() + 1 {
                m.tagwerk = Tagwerk { tag: self.tag() + 1, ..Default::default() };
            }
            if !m.tagwerk.auf {
                // Tried once: where the garden leaves no spot for it, the day begins all the same.
                m.tagwerk.auf = true;
                if m.drin.is_some() {
                    let b = self.bau(self.heim(m.haushalt)).unwrap();
                    p.push_back(Tun::Geh(b.welt([0., b.art.plan().mass[1] / 2. + 1.9])));
                }
                // Neighbours come out at the same bell: one stretches at once, one after a while, one looks what the weather does.
                let art = (m.id as usize * 7 + self.tag() as usize) % 5;
                p.push_back(Tun::Tu(Haltung::Stehen, 0.3 + art as f32 * 0.7, Wirkung::Nichts));
                p.push_back(if art % 2 == 1 { Tun::Tu(Haltung::Staunen, 2.5, Wirkung::Nichts) } else { Tun::Tu(Haltung::Strecken, 3.7, Wirkung::Nichts) });
                return p;
            }
            // At a site they eat one after the other: somebody always holds the hammer.
            let schicht = if m.arbeit.is_none() && self.baustelle() { (m.id % 3) as f32 * 0.7 } else { 0. };
            if (12. + laune * 0.4 + schicht..18.).contains(&h) && !m.tagwerk.mittag {
                // Whoever would sit down to it takes a bench, if one is near. The others stand.
                let setzt = m.fuhre == Fuhre::Hand && m.traegt().is_none() && m.drin.is_none() && self.jahreszeit() != 3 && self.himmel().nass(self.uhr()) < 0.1 && m.id % 4 != 0;
                if let Some((o, blick)) = setzt.then(|| self.sitzplatz(m.id, m.ort, BANKNAH)).flatten() {
                    p.extend([Tun::Geh(o), Tun::Schau(blick), Tun::Tu(Haltung::Hinsetzen, 1.85, Wirkung::Nichts)]);
                    p.push_back(Tun::Tu(Haltung::Essen, 16. + laune * 12., Wirkung::Mittag));
                    p.push_back(Tun::Tu(Haltung::Aufstehen, 1.6, Wirkung::Nichts));
                    if !m.tagwerk.pause {
                        p.push_back(Tun::Geh([0, 1].map(|k| o[k] + (blick[k] - o[k]) * 0.2)));
                        p.push_back(Tun::Tu(Haltung::Stehen, 6., Wirkung::Pause));
                    }
                    return p;
                }
                // With rain or snow in the bowl it tastes better against a wall.
                let trocken = if self.regnet() || self.jahreszeit() == 3 { self.dachkante(m, 24.) } else { None }
                    .filter(|_| m.fuhre == Fuhre::Hand && m.traegt().is_none() && m.drin.is_none());
                // On dry ground one eats where somebody eats already.
                let dabei = (trocken.is_none() && !self.regnet() && m.fuhre == Fuhre::Hand && m.traegt().is_none() && m.drin.is_none()).then(|| self.beim_essen(m)).flatten();
                match trocken.or(dabei.map(|(o, bei)| (o, bei, None))) {
                    Some((o, hinaus, wer)) => p.extend([Tun::Geh(o), Tun::Schau(wer.map_or(hinaus, |w| w.1))]),
                    None => p.extend(self.abseits(m).map(Tun::Geh)),
                }
                p.push_back(Tun::Tu(Haltung::Essen, 16. + laune * 12., Wirkung::Mittag));
                if !m.tagwerk.pause {
                    p.push_back(Tun::Tu(Haltung::Stehen, 6., Wirkung::Pause));
                }
                return p;
            }
            if h >= 18.9 && !m.tagwerk.abend {
                // The night is too short for supper first and the hammer afterwards.
                if !ruhetag && self.spaetschicht(m, &mut p) {
                    return p;
                }
                self.heimwaerts(m, &mut p);
                p.push_back(Tun::Tu(Haltung::Essen, 30., Wirkung::Abend));
                return p;
            }
            if wache && self.wach_plan(m, &mut p) {
                return p;
            }
        }
        if ruhetag && !nacht && m.fuhre == Fuhre::Hand {
            if !self.besorgung(m, &mut p) {
                self.musse(m, &mut p);
            }
            return p;
        }
        if !nacht
            && m.fest
            && m.arbeit.is_none()
            && m.fuhre == Fuhre::Hand
            && let Some(&(_, leicht)) = self.regie.ruhestand.iter().find(|&&(id, _)| id == m.id)
        {
            if !(leicht && self.arbeitszeit() && (self.hoftag(m, &mut p) || self.stubentag(m, &mut p))) {
                self.musse(m, &mut p);
            }
            return p;
        }
        // As long as one sees the nail, those without a workshop go on after supper. And nobody goes to bed before the first roof of all is on.
        let abends = m.arbeit.is_none() && m.tagwerk.abend && self.bauhell() && self.baustelle();
        let dach = self.haus_am_abend().is_some() && m.fuhre == Fuhre::Hand && !m.krank();
        if m.wer != Wer::Kind && (abends || dach) && self.bauhilfe(m, &mut p) {
            return p;
        }
        if self.spaetschicht(m, &mut p) || self.am_feuer(m, nacht, &mut p) {
            return p;
        }
        if nacht {
            self.heimwaerts(m, &mut p);
            p.push_back(Tun::Bis(Haltung::Liegen, morgens.rem_euclid(24.)));
            return p;
        }
        if m.wer == Wer::Kind {
            self.kinderplan(m, &mut p);
            return p;
        }
        let frei = m.arbeit.is_none();
        if self.stand_plan(m, &mut p) {
            return p;
        }
        // Everybody has a while off to go to the market.
        // Carters see to the dealers first and buy for themselves in the afternoon.
        let ab = if m.arbeit.and_then(|a| self.bau(a)).is_some_and(|b| matches!(b.art.weise(), Weise::Fuhre)) { 13. } else { 9.2 };
        // On a day without a stranger's wagon each goes only now and then.
        if (self.fremder_markt() || (m.id + self.tag()).is_multiple_of(crate::markt::SPANNE))
            && m.fuhre == Fuhre::Hand
            && m.tagwerk.markt < if self.markt_trocken() { 3 } else { 2 }
            && (ab + (m.id * 5 % 13) as f32 * if ab > 10. { 0.15 } else { 0.4 }..15.6).contains(&h)
            && self.marktgang(m, &mut p)
        {
            m.tagwerk.markt += if p.iter().any(|t| matches!(t, Tun::Tu(Haltung::Kaufen, ..))) { 2 } else { 1 };
            return p;
        }
        // Whoever hungers or freezes looks after the family first.
        let not = self.haushalt(m.haushalt).is_some_and(|h| h.hunger() >= 1. || h.kalt() >= 1.);
        // In the afternoon somebody sees to the supper, whatever else there is to do.
        let leer = m.fuhre == Fuhre::Hand && (h >= 14. && self.regal_leer(m.haushalt) || self.ofen_leer(m.haushalt));
        // Before dawn the oven comes first, the errands have time until it is light.
        let ofen = baeckt && h < auf.max(5.6) && m.arbeit.and_then(|a| self.bau(a)).is_some_and(|b| self.hindernis(b).is_none());
        if !ofen && m.fuhre == Fuhre::Hand && self.wort_holen(m, &mut p) {
            return p;
        }
        // Before the others have emptied the barrel, and before the last log is carried.
        if h >= 17. && m.traegt().is_none() && m.fuhre == Fuhre::Hand && self.wort_bier(m) && self.schankplatz(m, &mut p) {
            return p;
        }
        if (frei || not || leer || !self.arbeitszeit()) && !ofen && self.besorgung(m, &mut p) {
            return p;
        }
        if self.arbeitszeit() && !(baeckt && self.ausgebacken()) || h < 12. && h > morgens && !frei {
            if let Some(b) = m.arbeit.and_then(|id| self.bau(id)).cloned() {
                if b.art == Fischer && b.fertig() && b.heil() && b.betrieb != Betrieb::Steht && m.traegt().is_none() && self.voller_korb(&b, &mut p) {
                    return p;
                }
                if b.betrieb != Betrieb::Steht && b.heil() && self.tag() >= b.kalt_bis && self.werktag(m, &b, &mut p) {
                    if b.kalt_bis > 0 {
                        self.anlernen(m.id, &b, &mut p);
                    }
                    self.arbeitspause(m, &b, &mut p);
                    return p;
                }
            }
            // Between two harvests there is the yard.
            let am_feld = m.arbeit.and_then(|a| self.bau(a)).is_some_and(|b| matches!(b.art, Acker | Weide));
            if am_feld && m.fuhre == Fuhre::Hand && self.arbeitszeit() && self.hoftag(m, &mut p) {
                return p;
            }
            // No load far and wide: a breather first, then home with the cart.
            if m.fuhre != Fuhre::Hand {
                if self.zufall.zahl() < 0.7 {
                    p.extend(self.abseits(m).map(Tun::Geh));
                    p.push_back(Tun::Tu([Haltung::Stehen, Haltung::Trinken][self.zufall.unter(2)], 7., Wirkung::Nichts));
                    return p;
                }
                return self.wagen_heim(m);
            }
            if self.arbeitszeit() && (self.wagenpflege(m, false, &mut p) || self.helfen(m, &mut p) || self.wagenpflege(m, true, &mut p)) {
                return p;
            }
        }
        if m.fuhre == Fuhre::Hand && self.arbeitszeit() && (self.hoftag(m, &mut p) || self.stubentag(m, &mut p)) {
            return p;
        }
        if frei && h < 12. && (self.bauschwung() || self.bauhell() && self.baustelle()) && self.bauhilfe(m, &mut p) {
            return p;
        }
        // A last load and the last nails before supper, even at dusk.
        if frei && ((17. ..18.9).contains(&h) || h > 12. && self.bauhell()) && !self.arbeitszeit() && self.bauhilfe(m, &mut p) {
            return p;
        }
        if !m.tagwerk.arbeit && h >= 8. {
            let b = self.bau(self.heim(m.haushalt)).unwrap();
            p.push_back(Tun::Geh(self.fegeplatz(m.id, b)));
            p.push_back(Tun::Schau(b.tuer()));
            p.push_back(Tun::Tu(Haltung::Fegen, 13., Wirkung::Nichts));
            return p;
        }
        if m.fuhre == Fuhre::Hand && self.arbeitszeit() && self.hofrunde(m, &mut p) {
            return p;
        }
        self.musse(m, &mut p);
        p
    }
    /// Fetches food, firewood, tools or cloth for the own house.
    pub(crate) fn besorgung(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        let id = self.heim(m.haushalt);
        let Some(b) = self.bau(id) else { return false };
        // Families in the hall of the castle keep a common shelf.
        let viele = self.wohnen_hier(id);
        let kommt = |w: Ware| self.kommt(id, w);
        let essen: u16 = b.lager().essen() + Ware::ESSEN.iter().map(|&w| kommt(w)).sum::<u16>();
        let holz = b.lager().waerme() + kommt(Brennholz) + 3 * kommt(Kohle);
        let vorrat = if self.jahreszeit() >= 2 { 5 } else { 3 };
        let mut wunsch: Vec<Ware> = vec![];
        // On market day the basket waits for the stalls, as long as there is supper in the house.
        let wartet = self.fremder_markt() && (6. ..15.).contains(&self.stunde()) && essen >= viele && self.staende.iter().any(|s| s.ware.essbar());
        if essen < 3 * viele && !wartet {
            // What spoils comes first, unless it was on the table twice already.
            let zuletzt = self.haushalt(m.haushalt).and_then(|h| h.speisen.last().copied().filter(|w| w.haltbar().is_none() || h.speisen.iter().rev().nth(1) == Some(w)));
            wunsch.extend(Ware::ESSEN.iter().filter(|w| Some(**w) != zuletzt));
            wunsch.extend(zuletzt);
        }
        if holz < vorrat * viele {
            // A cold hearth cannot wait for the third fish.
            let vorn = if self.ofen_leer(m.haushalt) { 0 } else { wunsch.len() };
            wunsch.splice(vorn..vorn, [Kohle, Brennholz]);
        }
        let hh = self.haushalt(m.haushalt);
        if self.einwohner() >= 60 && hh.is_some_and(|h| h.tuch <= 0.) && b.lager()[Tuch] + kommt(Tuch) == 0 {
            wunsch.push(Tuch);
        }
        let von = b.tuer();
        if !wunsch.is_empty()
            && self.staende.iter().any(|s| s.offen(self.zeit) && wunsch.contains(&s.ware) && self.bau(self.marktort()).is_some_and(|b| self.uebrig(b, s.ware) > 0))
            && self.marktgang(m, p)
        {
            return true;
        }
        for w in wunsch {
            if let Some((s, ort, da)) = self.quelle(von, w, 1, Some(id)) {
                let n = da.min(w.last()).min(if w.essbar() { (3 * viele - essen).min(3) } else { 4 });
                self.hole(p, s, ort, w, n);
                self.bringe(p, id, w, n);
                return true;
            }
        }
        self.selbst_hacken(m, id, p)
    }
    /// Not a billet to be had and the hearth is going out, but trunks lie about: then the family splits one in its own yard.
    /// It takes them longer than the woodcutter, and it is one trunk at a time.
    fn selbst_hacken(&mut self, m: &Mensch, haus: u32, p: &mut Plan) -> bool {
        let friert = self.haushalt(m.haushalt).is_some_and(|h| h.kalt() > 0.3);
        // In spring and summer every trunk goes to the houses first.
        if !self.ofen_leer(m.haushalt)
            || self.jahreszeit() < 2 && !friert
            || self.leute.iter().any(|x| x.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Spalten(i)) if *i == haus)))
        {
            return false;
        }
        let Some(platz) = self.hackplatz(haus) else { return false };
        let Some(b) = self.bau(haus) else { return false };
        if self.uebrig(b, Stamm) > 0 {
            let (o, klotz) = platz;
            if !self.frei_fuer(m.id, o) {
                return false;
            }
            p.extend([Tun::Geh(o), Tun::Schau(klotz), Tun::Tu(Haltung::Hacken, super::SPALTEN.0 * UNGELERNT, Wirkung::Spalten(haus))]);
            return true;
        }
        if self.kommt(haus, Stamm) > 0 {
            return false;
        }
        let Some((s, ort, _)) = self.quelle(b.tuer(), Stamm, 1, Some(haus)) else { return false };
        self.hole(p, s, ort, Stamm, 1);
        self.bringe(p, haus, Stamm, 1);
        true
    }
}
/// So much longer somebody takes for a trunk who does not do it every day.
const UNGELERNT: f32 = 1.5;

/// Casks are taken down the stairs of a cellar, not handed to its door, and whoever is down there comes up again.
#[test]
fn in_den_keller_geht_man_hinunter() {
    let mut w = Welt::neu(2);
    let id = w.stelle_hin(Keller, [-18., 23.], 0.);
    for z in 0..3 {
        w.lege_hin([-12., 26. + z as f32], Bier, 4);
        w.buch.rein[Bier as usize] += 4;
    }
    let (mut unten, mut am_tor) = (std::collections::HashMap::<u32, f32>::new(), 0);
    for _ in 0..6000 {
        let vorher = w.bau(id).unwrap().lager()[Bier];
        w.schritt();
        am_tor += usize::from(w.bau(id).unwrap().lager()[Bier] != vorher && !w.leute.iter().any(|m| m.drin == Some(id)));
        for m in &w.leute {
            let t = unten.entry(m.id).or_default();
            *t = if m.drin == Some(id) { *t + 0.1 } else { 0. };
            assert!(*t < 30., "{} sitzt im Keller fest", m.id);
        }
    }
    assert!(w.bau(id).unwrap().lager()[Bier] > 0, "niemand bringt etwas");
    assert_eq!(am_tor, 0, "vor dem Tor abgegeben");
}
