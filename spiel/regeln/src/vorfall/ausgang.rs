//! What the lord decides, and what comes of it.
use super::{EINSATZ, Fremd, NAH, Sache, Stand, Vorfall, gegenwert};
use crate::gelegenheit::Ruf;
use crate::leute::{Haltung, Mensch, Tun, Wirkung};
use crate::requisit::{Akt, besetzung};
use crate::welt::{Haushalt, Was};
use crate::{Ort, TAG, Ware, Ware::*, Welt, abstand};
use std::collections::VecDeque;

impl Welt {
    // What the player answers
    /// Whether an answer is possible right now.
    pub fn wahl_moeglich(&self, k: u8) -> bool {
        let Some(v) = &self.vorfall else { return false };
        match (v.was, k) {
            // The child itself can be sent home as soon as it is found.
            (Sache::Verlaufen, 2) => v.stand != Stand::Heim,
            _ if v.stand != Stand::Offen => false,
            (Sache::Klein(_), k) => {
                self.klein_antwort(v, k).is_some_and(|a| self.taler >= a.taler && a.ware.is_none_or(|(w, n)| self.verkaufbar(w, n)))
                    && Welt::winterfrage(v.was).is_none_or(|f| self.frage_geht(f, k))
            }
            (Sache::Verlaufen | Sache::Schlafwandler | Sache::Nachtsuche, 0) | (Sache::Zecher, 0 | 2) => !self.helfer(v.ort, &[v.mensch, v.zweiter.unwrap_or(0)]).is_empty(),
            (Sache::Fremder(_), 0) => Ware::ESSEN.iter().any(|&w| self.lieferbar(w) > 0),
            (Sache::Wette, 0 | 1) => self.taler >= EINSATZ,
            (Sache::Nachbar | Sache::Hochzeit, 0) | (Sache::Tausch, 0 | 1) => v.ware.is_some_and(|(w, n)| self.bestand(w) >= n as u32),
            (Sache::Tausch, 2) => true,
            (Sache::Fund | Sache::Nickerchen | Sache::Wette | Sache::Morgenplan | Sache::Nachtwache | Sache::Fruehauf | Sache::Herold, 2) => true,
            (Sache::Hahn, 2) => self.taler >= EINSATZ,
            (Sache::Einkauf, k) => k == 2 || (k as usize) < self.zettel().len(),
            (_, 0 | 1) => true,
            _ => false,
        }
    }
    pub(crate) fn entscheide(&mut self, k: u8) -> bool {
        if !self.wahl_moeglich(k) {
            return false;
        }
        let v = self.vorfall.clone().unwrap();
        self.anlass();
        self.gewaehlt(v.was, k);
        let laeuft = |w: &mut Welt, stunden: f32| {
            let bis = w.zeit + (stunden / 24. * TAG) as f64;
            if let Some(v) = &mut w.vorfall {
                (v.stand, v.wahl, v.bis) = (Stand::Laeuft, Some(k), bis);
            }
        };
        match (v.was, k) {
            (Sache::Verlaufen, 0) => {
                laeuft(self, 5.);
                let kind = v.zweiter.unwrap_or(0);
                let tuer = self.vor_der_tuer(self.wer(v.mensch).map_or(0, |m| m.haushalt));
                for (i, id) in self.helfer(v.ort, &[v.mensch]).into_iter().take(5).enumerate() {
                    let mut plan = vec![];
                    for r in [26., 13.] {
                        let w = self.zufall.zwischen(0., 6.28);
                        let o = [v.ort[0] + r * w.sin(), v.ort[1] + r * w.cos()];
                        if let Some(o) = self.karte.nah_ort(o) {
                            plan.extend([Tun::Geh(o), Tun::Tu(Haltung::Suchen, 4.5, Wirkung::Nichts)]);
                        }
                    }
                    if i == 0 {
                        // The first one finds the child and leads it home by the hand.
                        plan.extend([Tun::Geh(self.gegenueber(v.ort, [v.ort[0] + 1.1, v.ort[1] + 0.3])), Tun::Schau(v.ort), Tun::Tu(Haltung::Stehen, 0.8, Wirkung::AnHand(kind))]);
                        plan.extend([Tun::Geh(tuer), Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Tat(v.id))]);
                    }
                    self.rufe(id, plan);
                }
            }
            (Sache::Verlaufen, 1) => {
                laeuft(self, 3.);
                self.danke_mensch(v.mensch, -0.4);
            }
            (Sache::Verlaufen, _) => self.kind_heim(true),
            (Sache::Fremder(f), 0) => {
                if let Some((i, w)) = Ware::ESSEN.iter().find_map(|&w| self.bauten.iter().position(|b| b.fertig() && b.art.lager() && self.uebrig(b, w) > 0).map(|i| (i, w))) {
                    self.bauten[i].lager[w] -= 1;
                    self.verbrauche(w, 1);
                }
                self.aufnehmen(&v, f);
            }
            (Sache::Klein(_), _) => self.klein_entscheide(&v, k),
            (Sache::Fremder(f), _) => {
                self.ausgang(v.was, v.name, if f == Fremd::Gauner { 2 } else { 0 }, v.ort);
                let spielt = if f == Fremd::Spielmann {
                    vec![Tun::Tu(Haltung::Musizieren, 4., Wirkung::Alle(Haltung::Winken, 2.45)), Tun::Tu(Haltung::Musizieren, 4., Wirkung::Nichts)]
                } else {
                    vec![]
                };
                self.rufe(v.mensch, [spielt, vec![Tun::Tu(Haltung::Verbeugen, 2.4, Wirkung::Nichts), Tun::Tu(Haltung::Winken, 2.45, Wirkung::Nichts)]].concat());
            }
            (Sache::Fund, _) => {
                let (taler, dank) = [(v.zahl as i32, -0.5), (v.zahl as i32 / 2, 0.4), (0, 1.)][k as usize];
                self.bucht(crate::kasse::Posten::Dank, taler);
                self.danke_mensch(v.mensch, dank);
                self.regie.leumund.zieh([Ruf::Geizig, Ruf::Gerecht, Ruf::Freigebig][k as usize]);
                self.ausgang(v.was, v.name, taler, v.ort);
                // The pot comes out of the ground, whoever gets it.
                let danach = if k == 0 { Haltung::Verbeugen } else { Haltung::Jubeln };
                let mut plan = vec![Tun::Tu(Haltung::Heben, 1.2, Wirkung::Requisit(v.id, 1, Akt::Nimm)), Tun::Tu(danach, 2.4, Wirkung::Nichts)];
                if k == 0 {
                    let burg = &self.bauten[0];
                    plan.extend([
                        Tun::Geh(burg.tuer()),
                        Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(burg.id)),
                        Tun::Tu(Haltung::Stehen, 1.5, Wirkung::Requisit(v.id, 1, Akt::Fort)),
                    ]);
                }
                self.rufe(v.mensch, plan);
            }
            (Sache::Wette, 2) => {
                self.ausgang(v.was, v.name, -1, v.ort);
                for id in [Some(v.mensch), v.zweiter].into_iter().flatten() {
                    self.rufe(id, vec![Tun::Tu(Haltung::Aufschrecken, 1.2, Wirkung::Nichts), Tun::Tu(Haltung::Verbeugen, 2.4, Wirkung::Nichts)]);
                }
            }
            (Sache::Wette, _) => {
                self.bucht(crate::kasse::Posten::Dank, -EINSATZ);
                laeuft(self, (18.2 - self.stunde()).clamp(1., 2.6));
            }
            (Sache::Nachbar, 0) => laeuft(self, 8.),
            (Sache::Tausch, 0 | 1) => laeuft(self, 5.),
            (Sache::Hochzeit, 0) => {
                self.hochzeitsfest(&v);
                self.in_die_arme(v.zweiter.unwrap_or(0), v.mensch);
            }
            (Sache::Herold, _) => {
                let wie = self.herold_antwort(k);
                self.ausgang(v.was, v.name, wie, v.ort);
                self.rufe(v.mensch, vec![Tun::Tu(Haltung::Verbeugen, 2.4, Wirkung::Nichts)]);
            }
            (Sache::Nachbar | Sache::Tausch, _) => {
                self.ausgang(v.was, v.name, 0, v.ort);
                self.rufe(v.mensch, vec![Tun::Tu(Haltung::Strecken, 3.7, Wirkung::Nichts), Tun::Tu(Haltung::Verbeugen, 2.4, Wirkung::Nichts)]);
            }
            (Sache::Hochzeit, _) => {
                self.trauung(v.mensch, v.zweiter.unwrap_or(0));
                self.ausgang(v.was, v.name, 0, v.ort);
                self.in_die_arme(v.zweiter.unwrap_or(0), v.mensch);
            }
            (Sache::Nickerchen, 1) => {
                laeuft(self, 2.);
                self.danke_mensch(v.mensch, 0.4);
            }
            (Sache::Nickerchen, _) => {
                laeuft(self, 2.);
                // Somebody goes there: with a loud voice, or with a bucket.
                use crate::klein::{S, Wo};
                let steps: &[S] = if k == 0 {
                    &[S::Geh(Wo::Ihm), S::Tu(Haltung::Rufen, 1.6), S::Aus, S::Tu(Haltung::Zeigen, 3.26)]
                } else {
                    &[S::Eimer, S::Geh(Wo::Ihm), S::Guss, S::Aus, S::Tu(Haltung::Lachen, 1.84)]
                };
                let wer = self.helfer(v.ort, &[v.mensch]);
                let geht = wer.into_iter().take(8).find(|&id| {
                    let (plan, _) = self.schritte(id, Some(v.mensch), v.ort, steps, v.id);
                    self.rufe(id, plan)
                });
                if let Some(m) = self.leute.iter_mut().find(|m| Some(m.id) == geht) {
                    m.guss = k == 2;
                }
            }
            (Sache::Schlafwandler | Sache::Nachtsuche, 0) => {
                // Whoever comes to help may have the whole village to walk round, and then has to search as well.
                laeuft(self, if v.was == Sache::Nachtsuche { 5. } else { 3. });
                let Some(ort) = self.wer(v.mensch).map(|m| m.ort) else { return true };
                if v.was == Sache::Schlafwandler {
                    // There stands a sleeper, waiting to be fetched.
                    self.rufe(v.mensch, vec![Tun::Tu(Haltung::Stehen, 200., Wirkung::Nichts)]);
                    if let Some(m) = self.leute.iter_mut().find(|m| m.id == v.mensch) {
                        m.schlaf = true;
                    }
                }
                let familie = self.wer(v.mensch).map(|m| m.haushalt);
                let helfer = self.helfer(ort, &[v.mensch]);
                let wer = helfer.iter().copied().find(|&id| self.wer(id).map(|m| m.haushalt) == familie).or(helfer.first().copied());
                let neben = self.daneben_stehen(ort);
                let mut plan = vec![];
                if v.was == Sache::Nachtsuche {
                    // One holds the light, the other looks where it does not shine.
                    self.rufe(v.mensch, vec![Tun::Tu(Haltung::Suchen, 200., Wirkung::Nichts)]);
                    let dort = [ort[0] + (neben[0] - ort[0]) * 2.6, ort[1] + (neben[1] - ort[1]) * 2.6];
                    let dort = if self.karte.frei(dort) { dort } else { neben };
                    let findet = if besetzung(v.was, v.fassung).is_empty() { Wirkung::Nichts } else { Wirkung::Requisit(v.id, 0, Akt::Kommt) };
                    plan.extend([
                        Tun::Geh(dort),
                        Tun::Tu(Haltung::Suchen, 9., findet),
                        Tun::Tu(Haltung::Staunen, if findet == Wirkung::Nichts { 2.5 } else { 7. }, Wirkung::Nichts),
                    ]);
                }
                plan.extend([Tun::Geh(neben), Tun::Schau(ort), Tun::Tu(Haltung::Winken, 1.6, Wirkung::Tat(v.id))]);
                if let Some(id) = wer {
                    self.rufe(id, plan);
                }
            }
            (Sache::Schlafwandler, _) => laeuft(self, 2.),
            (Sache::Nachtsuche, _) => {
                self.danke_mensch(v.mensch, -0.25);
                self.ausgang(v.was, v.name, 0, v.ort);
                self.zu_bett(v.mensch, Haltung::Strecken);
            }
            _ => self.nachtleben_entscheide(&v, k, laeuft),
        }
        true
    }
    /// A sigh, and home.
    pub(crate) fn zu_bett(&mut self, id: u32, erst: Haltung) {
        if let Some(t) = self.wer(id).map(|m| self.vor_der_tuer(m.haushalt)) {
            self.rufe(id, vec![Tun::Tu(erst, 3.7, Wirkung::Nichts), Tun::Geh(t)]);
        }
    }
    /// The nearest spot with room around it, away from walls and eaves.
    pub(crate) fn im_freien(&self, um: Ort, luft: f32) -> Ort {
        let ort = |k: i32| [um[0] + (k as f32).sqrt() * 0.9 * (k as f32 * 2.4).sin(), um[1] + (k as f32).sqrt() * 0.9 * (k as f32 * 2.4).cos()];
        (0..160).map(ort).find(|&p| self.karte.gut(p) && self.bauten.iter().all(|b| !b.drin(p, luft)) && self.land.baeume.iter().all(|b| abstand(b.ort, p) > 2.3)).unwrap_or(um)
    }
    /// The free spot to talk to somebody at this place, on the side one comes from.
    pub(crate) fn gegenueber(&self, ort: Ort, von: Ort) -> Ort {
        let w = (von[0] - ort[0]).atan2(von[1] - ort[1]);
        let rings = [0., 0.6, -0.6, 1.2, -1.2, 2., -2., 3.1].map(|d: f32| [ort[0] + 1.15 * (w + d).sin(), ort[1] + 1.15 * (w + d).cos()]);
        // At the edge of a house a field may count as free where one stands in the wall already.
        let luft = |p: &&Ort| self.karte.frei(**p) && self.bauten.iter().all(|b| b.art.begehbar() || !b.drin(**p, 0.15));
        *rings.iter().find(luft).or_else(|| rings.iter().find(|&&p| self.karte.frei(p))).unwrap_or(&rings[0])
    }
    pub(crate) fn daneben_stehen(&self, ort: Ort) -> Ort {
        (0..8)
            .map(|k| [ort[0] + 1.2 * (k as f32 * 0.785).sin(), ort[1] + 1.2 * (k as f32 * 0.785).cos()])
            .find(|&p| self.karte.gut(p) && self.leute.iter().all(|m| m.drin.is_some() || abstand(m.ort, p) > 0.6))
            .unwrap_or([ort[0] + 1., ort[1]])
    }
    /// A helper has reached the one it is about.
    pub(crate) fn tat(&mut self, id: u32, m: Option<&Mensch>) {
        let Some(v) = self.vorfall.clone().filter(|v| v.id == id) else { return };
        match v.was {
            Sache::Verlaufen => self.kind_heim(true),
            Sache::Nickerchen => {
                let nass = v.wahl == Some(2);
                self.danke_mensch(v.mensch, if nass { -0.45 } else { -0.2 });
                // The whole village laughs, all but one.
                for h in self.haushalte.iter().map(|h| h.id).filter(|_| nass).collect::<Vec<_>>() {
                    self.danke(h, 0.2);
                }
                self.ausgang(v.was, v.name, if nass { 0 } else { 1 }, v.ort);
                // The water itself has already brought the sleeper to their feet.
                if !nass {
                    self.rufe(v.mensch, vec![Tun::Tu(Haltung::Aufschrecken, 1.2, Wirkung::Nichts), Tun::Tu(Haltung::Strecken, 3.7, Wirkung::Nichts)]);
                }
            }
            Sache::Schlafwandler | Sache::Nachtsuche => {
                self.danke_mensch(v.mensch, 0.5);
                let ort = self.wer(v.mensch).map_or(v.ort, |m| m.ort);
                let wie = 1;
                self.ausgang(v.was, v.name, wie, ort);
                let erst = if v.was == Sache::Schlafwandler {
                    Tun::Tu(Haltung::Aufschrecken, 1.2, Wirkung::Nichts)
                } else {
                    Tun::Tu(Haltung::Jubeln, 3., Wirkung::Requisit(v.id, 0, Akt::Folgt))
                };
                self.rufe(v.mensch, vec![erst]);
            }
            _ => self.nachtleben_tat(&v, m),
        }
    }
    pub(super) fn kind_heim(&mut self, gut: bool) {
        // The second helper comes too late: found is found.
        let Some(v) = self.vorfall.clone().filter(|v| v.stand != Stand::Heim) else { return };
        let (mutter, kind) = (v.mensch, v.zweiter.unwrap_or(0));
        let haus = self.wer(mutter).map_or(0, |m| m.haushalt);
        self.geholfen(haus, if gut { 1. } else { -0.2 });
        let ort = self.wer(kind).map_or(v.ort, |k| k.ort);
        self.melde(Was::Ausgang(v.was, v.name, gut as i32), ort);
        let bis = self.zeit + 0.12 * TAG as f64;
        if let Some(v) = &mut self.vorfall {
            (v.stand, v.bis) = (Stand::Heim, bis);
        }
        // The hand of the helper lets go first.
        for m in self.leute.iter_mut().filter(|m| m.id == kind || m.hand == Some(kind)) {
            (m.hand, m.gefasst) = (None, false);
        }
        self.rufe(mutter, vec![]);
        self.rufe(kind, vec![]);
    }
    /// Both arms around the other, in the same moment.
    pub(crate) fn umarme(&mut self, m: &mut Mensch, id: u32) {
        let Some(i) = self.leute.iter().position(|x| x.id == id && Self::rufbar(x) && x.drin.is_none() && abstand(x.ort, m.ort) < 2.) else { return };
        let z = self.leute[i].ort;
        let d = abstand(z, m.ort).max(0.01);
        let (rx, rz) = ((z[0] - m.ort[0]) / d, (z[1] - m.ort[1]) / d);
        // Next in the plan, before the way home.
        let gleich = 1.min(m.plan.len());
        if d > NAH + 0.15 {
            // Somebody in passing has pushed the two apart: one more step, as long as the other stands and waits.
            if !matches!(self.leute[i].haltung, Haltung::Gehen | Haltung::Rennen) {
                m.plan.insert(gleich, Tun::Tu(Haltung::Stehen, 0.1, Wirkung::Umarme(id)));
                m.plan.insert(gleich, Tun::Geh([z[0] - rx * NAH, z[1] - rz * NAH]));
            }
            return;
        }
        m.ort = [z[0] - rx * NAH, z[1] - rz * NAH];
        m.blick = rx.atan2(rz);
        m.plan.insert(gleich, Tun::Tu(Haltung::Umarmen, 3., Wirkung::Nichts));
        let mut x = std::mem::take(&mut self.leute[i]);
        self.verwerfen(&mut x);
        x.blick = (-rx).atan2(-rz);
        x.plan.push_back(Tun::Tu(Haltung::Umarmen, 3., Wirkung::Nichts));
        self.leute[i] = x;
        self.vorfall = self.vorfall.take().filter(|v| v.was != Sache::Verlaufen);
    }
    pub(super) fn erwacht(&mut self) {
        let Some(v) = self.vorfall.clone() else { return };
        let ort = self.wer(v.mensch).map_or(v.ort, |m| m.ort);
        self.danke_mensch(v.mensch, -0.15);
        // Now and then somebody lost a coin where nobody walks by day.
        let taler = if self.zufall.zahl() < 0.4 { 2 } else { 0 };
        self.bucht(crate::kasse::Posten::Dank, taler);
        self.ausgang(v.was, v.name, -taler, ort);
        self.rufe(v.mensch, vec![Tun::Tu(Haltung::Aufschrecken, 1.2, Wirkung::Nichts)]);
    }
    /// A tree, a stone, a fish: it counts for the bet.
    pub(crate) fn vorfall_zaehlt(&mut self, id: u32) {
        if let Some(v) = self.vorfall.as_mut().filter(|v| v.was == Sache::Wette && v.stand == Stand::Laeuft) {
            if v.mensch == id {
                v.punkte[0] += 1;
            } else if v.zweiter == Some(id) {
                v.punkte[1] += 1;
            }
        }
    }
    pub(super) fn wette_aus(&mut self) {
        let Some(v) = self.vorfall.clone() else { return };
        let sieger = match v.punkte[0].cmp(&v.punkte[1]) {
            std::cmp::Ordering::Greater => Some(0),
            std::cmp::Ordering::Less => Some(1),
            _ => None,
        };
        let id = if sieger == Some(1) { v.zweiter.unwrap_or(v.mensch) } else { v.mensch };
        let (name, ort) = self.wer(id).map_or((v.name.clone(), v.ort), |m| (m.name.clone(), m.ort));
        let gewinn = match sieger {
            None => EINSATZ,
            Some(s) if v.wahl == Some(s) => EINSATZ * 2,
            _ => 0,
        };
        self.bucht(crate::kasse::Posten::Dank, gewinn);
        // The one the lord believed in does not forget it.
        if sieger.is_some_and(|s| v.wahl == Some(s)) {
            self.danke_mensch(id, 0.4);
        }
        self.ausgang(v.was, if sieger.is_some() { name } else { String::new() }, gewinn, ort);
        self.rufe(id, vec![Tun::Tu(Haltung::Jubeln, 5., Wirkung::Nichts)]);
    }
    pub(crate) fn trauung(&mut self, a: u32, z: u32) {
        let Some(alt) = self.wer(a).and_then(|m| self.haushalt(m.haushalt)).cloned() else { return };
        self.naechste += 1;
        let id = self.naechste;
        // Two begin with a wish for a house and a part of what the parents have.
        let beutel = alt.beutel / 3;
        self.haushalte.iter_mut().filter(|h| h.id == alt.id).for_each(|h| h.beutel -= beutel);
        let neu = Haushalt {
            id,
            haus: None,
            unter: None,
            gespart: 0.,
            seit: self.tag(),
            zank: 0.,
            versprechen: 0.,
            abgewiesen: 0.,
            koffer: false,
            zieht_fort: false,
            trauer: 0.,
            dank: 0.6,
            tuch: 0.,
            bier: 0.,
            beutel,
            verdient: 0,
            schuldet: 0,
            saeumig: 0,
            gestundet: 0,
            ..alt
        };
        self.haushalte.push(neu);
        // Who marries here is no newcomer: no days free of tax.
        self.steuerfreiheit_beenden(id);
        for m in self.leute.iter_mut().filter(|m| m.id == a || m.id == z) {
            m.haushalt = id;
        }
    }
    /// One steps up to the other, and both arms go round.
    pub(crate) fn in_die_arme(&mut self, wer: u32, wen: u32) {
        let (Some(a), Some(b)) = (self.wer(wer).map(|m| m.ort), self.wer(wen).map(|m| m.ort)) else { return };
        let d = abstand(a, b).max(0.01);
        if d < 4. && self.rufe(wen, vec![Tun::Schau(a), Tun::Tu(Haltung::Winken, 5., Wirkung::Nichts)]) {
            let z = [b[0] + (a[0] - b[0]) / d * NAH, b[1] + (a[1] - b[1]) / d * NAH];
            self.rufe(wer, vec![Tun::Schau(b), Tun::Tu(Haltung::Lachen, 0.8, Wirkung::Nichts), Tun::Geh(z), Tun::Tu(Haltung::Stehen, 0.1, Wirkung::Umarme(wen))]);
        }
    }
    pub(super) fn geliefert(&mut self) {
        let Some(v) = self.vorfall.clone() else { return };
        let (w, n) = v.ware.unwrap_or((Brennholz, 0));
        // He pays back more than it was worth, but not at once.
        let taler = gegenwert(w, n);
        self.gegengabe = Some((self.tag() + 3, taler));
        self.merke_entschieden(crate::stunde::Tat::Geholfen, v.ort);
        self.ausgang(v.was, v.name, 1, v.ort);
    }
    /// The whole village shall see it: this evening on the square, or the next.
    pub(super) fn hochzeitsfest(&mut self, v: &Vorfall) {
        let paar = v.zweiter.map(|z| (v.mensch, z));
        let heute = self.feier_fuer(crate::fest::Anlass::Hochzeit, paar, v.ware);
        let ort = self.festplatz();
        self.ausgang(v.was, v.name.clone(), if heute { 2 } else { 3 }, ort);
    }
    /// Free hands carry what the story asks for.
    pub(crate) fn vorfall_traegt(&mut self, p: &mut VecDeque<Tun>) -> bool {
        let Some(v) = self.vorfall.as_ref().filter(|v| v.stand == Stand::Laeuft) else { return false };
        let Some((w, n)) = v.ware else { return false };
        let (id, ort) = (v.id, v.ort);
        let gehen: u16 = self.leute.iter().flat_map(|m| &m.plan).map(|t| if let Tun::Tu(_, _, Wirkung::Uebergabe(i, k)) = t { if *i == id { *k } else { 0 } } else { 0 }).sum();
        let fehlt = n.saturating_sub(v.gebracht + gehen);
        if fehlt == 0 {
            return false;
        }
        let Some((s, von, da)) = self.quelle(ort, w, 1, None) else { return false };
        let k = da.min(w.last()).min(fehlt);
        self.hole(p, s, von, w, k);
        let w = self.zufall.zwischen(0., 6.28);
        p.push_back(Tun::Geh([ort[0] + 1.3 * w.sin(), ort[1] + 1.3 * w.cos()]));
        p.push_back(Tun::Schau(ort));
        p.push_back(Tun::Tu(Haltung::Ablegen, 1.2, Wirkung::Uebergabe(id, k)));
        true
    }
    pub(crate) fn uebergabe(&mut self, m: &mut Mensch, id: u32) {
        let Some((w, n)) = m.traegt else { return };
        if let Some(a) = self.herren.auftrag.as_mut().filter(|a| a.id == id && matches!(a.ziel, crate::herren::Ziel::Waren(x, _) if x == w)) {
            a.gebracht += n;
            m.traegt = None;
            return self.verbrauche(w, n);
        }
        if let Some(f) = self.feier.as_mut().filter(|f| f.id == id && f.ware.is_some_and(|x| x.0 == w)) {
            f.gebracht += n;
            m.traegt = None;
            return self.verbrauche(w, n);
        }
        if let Some(v) = self.vorfall.as_mut().filter(|v| v.id == id && v.ware.is_some_and(|x| x.0 == w)) {
            v.gebracht += n;
            m.traegt = None;
            self.verbrauche(w, n);
        }
    }
}
