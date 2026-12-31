//! The working day: the trades, building, helping, carting.
use super::{AM_BRUNNEN, ANGELN, BRECHEN, ELEND, FAELLEN, Fuhre, Haltung, Mensch, Plan, Rolle, SCHUERFEN, SPALTEN, Tun, WINTERGEDULD, Wirkung, bleibt_frei, fuhrlast};
use crate::bauen::{Art::*, Bau, Betrieb, Lage, Weise};
use crate::eis::ANGLER;
use crate::ereignis::Ereignis;
use crate::welt::Stelle;
use crate::{Ort, TAG, Ware, Ware::*, Welt, abstand};

/// So many days a thing lies about before somebody goes for it whatever else there is to do.
const VERGESSEN: f32 = 4.;
/// So far before the feet a sapling is planted.
const SPATENWEIT: f32 = 0.66;

/// From so many on somebody has time for the yards.
const VIELE: usize = 32;
/// So many at one site, then the next one gets its share.
const GENUG_AM_BAU: usize = 3;

impl Welt {
    /// A day at the own workplace.
    pub(crate) fn werktag(&mut self, m: &mut Mensch, b: &Bau, p: &mut Plan) -> bool {
        let id = b.id;
        if b.kirche.is_some() {
            return self.kirchentag(m, b, p);
        }
        if self.hopfengang(m, b, p) {
            return true;
        }
        if matches!(b.art, Braukeller | Acker | Weide) && b.reif == 0 && self.weingang(m, p) {
            return true;
        }
        // A new tool when the old one is done. The smith makes his own as he goes: sent for one, he would do nothing else.
        let stumpf = self.stumpf(b);
        if stumpf {
            if b.lager()[Werkzeug] > 0 {
                // It lies there, so one goes there for it.
                if !b.drin(m.ort, 3.) {
                    p.push_back(Tun::Geh(b.tuer()));
                    p.push_back(Tun::Tu(Haltung::Heben, 1.2, Wirkung::Nichts));
                    return true;
                }
                let x = self.bau_mut(id).unwrap();
                x.entnehmen(Werkzeug, 1);
                x.werkzeug_ersetzen();
                self.verbrauche(Werkzeug, 1);
            } else if let Some(heim) = self.bau(self.heim(m.haushalt)).filter(|h| h.art == Wohnhaus && self.uebrig(h, Werkzeug) > 0 && self.kommt(id, Werkzeug) == 0) {
                self.hole(p, Stelle::Bau(heim.id), heim.tuer(), Werkzeug, 1);
                self.bringe(p, id, Werkzeug, 1);
                return true;
            } else if let Some((s, ort, _)) = self.quelle(b.ort, Werkzeug, 1, Some(id)).filter(|_| self.kommt(id, Werkzeug) == 0) {
                self.hole(p, s, ort, Werkzeug, 1);
                self.bringe(p, id, Werkzeug, 1);
                return true;
            }
        }
        let zaeh = self.bremst(b) * if self.haushalt(m.haushalt).is_some_and(|h| h.hunger() >= 1. || h.kalt() >= 1.) { ELEND } else { 1. };
        let platz = |q: Ort| b.welt(q);
        if matches!(b.art.weise(), Weise::Fuhre) {
            return self.fuhrwerk(m, b, p);
        }
        if b.stapel_voll() {
            return false;
        }
        // Full shelves go to the store first.
        let voll = b.art.platz() / 2;
        if let Some((w, n)) = Ware::ALLE
            .into_iter()
            .filter(|&w| b.lager()[w] >= voll.max(w.last()) && (w != Werkzeug || b.art == Schmiede))
            .filter(|&w| self.abgabe(b, w))
            .map(|w| (w, self.uebrig(b, w)))
            .find(|x| x.1 >= voll.max(x.0.last()))
        {
            if let Some((z, _)) = self.senke(b.ort, w, w.last()) {
                self.hole(p, Stelle::Bau(id), b.tuer(), w, n.min(w.last()));
                self.bringe(p, z, w, n.min(w.last()));
                return true;
            }
        }
        // With wolves at the edge of the wood nobody fells anything, but stored trunks can be split.
        let mut kahl = b.art == Holzfaeller && self.waldruhe();
        if b.art == Holzfaeller && self.naechster_baum(b.revier, b.ort).is_none() {
            if let Some(o) = self.waldrand(b.ort) {
                self.bau_mut(id).unwrap().revier = o;
            } else {
                kahl = true;
            }
        }
        if !kahl
            && !matches!(b.art.weise(), Weise::Acker | Weise::Weide | Weise::Ausschank | Weise::Herberge)
            && let Some(lage) = self.hindernis(b)
        {
            return matches!(lage, Lage::Fehlt(Korn | Mehl)) && self.erntegang(m, b, p);
        }
        match b.art.weise() {
            Weise::Werk(..) => {
                let (dauer, ein, _) = b.rezept().unwrap();
                for &(w, n) in ein {
                    if b.lager()[w] >= n {
                        continue;
                    }
                    if self.saege_wartet(b) {
                        return false;
                    }
                    let Some((s, ort, da)) = self.quelle(b.ort, w, 1, Some(id)) else { return false };
                    let n = da.min(w.last().max(n)).min(b.frei().max(1));
                    self.hole(p, s, ort, w, n);
                    self.bringe(p, id, w, n);
                    return true;
                }
                // Optional: never wait for hops. The recipe is chosen again when the brew is finished.
                if b.art == Braukeller
                    && b.lager()[Hopfen] == 0
                    && self.kommt(id, Hopfen) == 0
                    && b.frei() > self.kommt_alles(id)
                    && let Some((s, ort, da)) = self.quelle(b.ort, Hopfen, 1, Some(id))
                {
                    let n = da.min(Hopfen.last()).min(b.frei() - self.kommt_alles(id));
                    self.hole(p, s, ort, Hopfen, n);
                    self.bringe(p, id, Hopfen, n);
                    return true;
                }
                // Good water at hand: dough and mash need no second start.
                let zaeh = if matches!(b.art, Backstube | Braukeller) && self.hat(Brunnenhaus) { zaeh * AM_BRUNNEN } else { zaeh };
                if let Some((o, z)) = b.werk() {
                    if !self.frei_fuer(m.id, o) {
                        return false;
                    }
                    if !matches!(b.art, Backstube | Braukeller | Saege | Salzerei) {
                        self.hinein(m, b, p);
                        p.push_back(Tun::Geh(o));
                        p.push_back(Tun::Schau(z));
                    }
                } else if b.art != Muehle {
                    p.push_back(Tun::Geh(b.tuer()));
                    p.push_back(Tun::Schau(b.ort));
                    p.push_back(Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(id)));
                }
                p.extend(b.griffe(dauer, zaeh, Wirkung::Rezept(id)));
            }
            Weise::Wald => {
                // In the warm half of the year a house that waits for its trunks goes before the woodpile, most of all in the first days.
                let vorrat = self.haushalte.len() as u32 * if self.tag() < 4 { 1 } else { 3 };
                let bau_wartet = self.jahreszeit() < 2 && self.bestand(Brennholz) >= vorrat && self.am_bau_fehlt(Stamm) > 0;
                let holz_fehlt = self.bestand(Brennholz) < self.ziel(Brennholz) && !bau_wartet;
                let stamm_fehlt = self.bestand(Stamm) < self.ziel(Stamm);
                // With trunks to spare in the store nobody goes to the wood first, nor while the woodpile is low.
                // Then one splits while the other brings the next trunk. Not in spring: the first farm waits for its trunks, and
                // a field sown a day late feeds nobody in winter.
                let knapp = self.holz_knapp();
                if (kahl || !stamm_fehlt || knapp) && holz_fehlt && b.lager()[Stamm] + self.kommt(id, Stamm) < 1 + knapp as u16 && b.frei() >= 4 {
                    if let Some((s, ort, _)) = self.quelle(b.ort, Stamm, 1, Some(id)) {
                        self.hole(p, s, ort, Stamm, 1);
                        self.bringe(p, id, Stamm, 1);
                        return true;
                    }
                }
                if holz_fehlt && self.uebrig(b, Stamm) > 0 && b.frei() >= 4 && (kahl || knapp || m.id % 2 == 0 || b.lager()[Stamm] > 1 || !stamm_fehlt) {
                    let (o, z) = b.werk().unwrap();
                    if !self.frei_fuer(m.id, o) {
                        return false;
                    }
                    p.push_back(Tun::Geh(o));
                    p.push_back(Tun::Schau(z));
                    p.push_back(Tun::Tu(Haltung::Hacken, SPALTEN.0 * zaeh, Wirkung::Spalten(id)));
                    return true;
                }
                // Trunks that already lie there are fetched before another tree falls.
                let liegt = self
                    .dinge
                    .iter()
                    .filter(|d| d.ware == Stamm && d.menge > d.verplant)
                    .min_by(|x, y| abstand(x.ort, m.ort).total_cmp(&abstand(y.ort, m.ort)))
                    // From a far wood others carry, and the axe goes on.
                    .filter(|d| !(self.weit_im_wald(d.ort) && self.ruecker(m.id) && self.dinge.iter().filter(|x| x.ware == Stamm && x.menge > x.verplant).count() < 5));
                if let Some(d) = liegt {
                    let (did, dort) = (d.id, d.ort);
                    let hier = holz_fehlt && b.lager()[Stamm] + self.kommt(id, Stamm) < 3;
                    let ziel = if hier {
                        Some(id)
                    } else if let Some((h, _)) = self.gleich_zum_bau(dort, Stamm, 1) {
                        Some(h)
                    } else if let Some(h) = self.holzplatz(dort) {
                        (self.stapel_frei(h) > 0).then_some(h.id)
                    } else {
                        self.senke(dort, Stamm, 1).map(|s| s.0)
                    };
                    let Some(ziel) = ziel else { return false };
                    self.hole(p, Stelle::Ding(did), dort, Stamm, 1);
                    self.bringe(p, ziel, Stamm, 1);
                    return true;
                }
                let Some(i) = self.naechster_baum(b.revier, m.ort) else { return false };
                return self.faelle(m, i, FAELLEN * zaeh / 1.15, p);
            }
            Weise::Pflanzen => {
                let ziel = self
                    .land
                    .baeume
                    .iter()
                    .filter(|t| {
                        t.gefaellt.is_some_and(|g| g > 20.)
                            && !t.liegt()
                            && abstand(t.ort, b.revier) < crate::bauen::REVIER
                            && !self.bauten.iter().any(|h| h.drin(t.ort, 3.))
                            && !self.land.am_bach(t.ort, 0.9)
                            && !self.land.an_der_strasse(t.ort)
                    })
                    .min_by(|x, y| abstand(x.ort, m.ort).total_cmp(&abstand(y.ort, m.ort)))
                    // Beside the stump, on the side one comes from if there is room: the place, and the way to it from the stump.
                    .map(|t| {
                        let von = (m.ort[0] - t.ort[0]).atan2(m.ort[1] - t.ort[1]);
                        let frei = |w: f32| {
                            let (s, c) = w.sin_cos();
                            let bei = |r: f32| [t.ort[0] + r * s, t.ort[1] + r * c];
                            let (o, steht) = (bei(t.daneben()), bei(t.daneben() + SPATENWEIT));
                            let eng = self.land.baeume.iter().any(|x| x.gefaellt.is_none() && abstand(x.ort, o) < 1.4)
                                || self.bauten.iter().any(|h| h.drin(o, 3.))
                                || self.land.am_bach(o, 0.9);
                            (!eng && self.karte.frei(o) && self.karte.frei(steht)).then_some((o, [s, c]))
                        };
                        (0..8).find_map(|k| frei(von + ((k + 1) / 2) as f32 * if k % 2 == 0 { 0.785 } else { -0.785 })).unwrap_or((t.ort, [1., 0.]))
                    });
                // Nothing to replant: a few tries for an open spot, otherwise there is other work.
                let ort = ziel.or_else(|| {
                    (0..12).find_map(|_| {
                        let (w, r) = (self.zufall.zwischen(0., 6.28), self.zufall.zwischen(2., 30.));
                        let o = [b.revier[0] + r * w.sin(), b.revier[1] + r * w.cos()];
                        let eng = self.land.baeume.iter().any(|t| abstand(t.ort, o) < 3.)
                            || self.bauten.iter().any(|h| h.drin(o, 4.))
                            || self.land.am_bach(o, 0.9)
                            || self.geweiht(o, 3.)
                            || self.land.an_der_strasse(o);
                        (!eng && self.karte.frei(o) && self.land.pfad[self.land.feld(o).unwrap()] <= 0.15).then_some((o, [1., 0.]))
                    })
                });
                let Some((ort, [vx, vz])) = ort else { return false };
                // On the way past the nursery the beds are weeded and what is big enough comes along.
                let (beet, sieht) = crate::werk::BAUMSCHULE;
                if abstand(m.ort, platz(beet)) < 12. && self.frei_fuer(m.id, platz(beet)) {
                    // Round the beds or between them, not across.
                    let um = [platz([0.05, -0.7]), platz([0.05, 2.2])];
                    let hinten = |o: Ort| abstand(o, um[0]) < abstand(o, um[1]);
                    p.extend(um.into_iter().filter(|_| hinten(m.ort)).map(Tun::Geh));
                    p.extend([Tun::Geh(platz(beet)), Tun::Schau(platz(sieht)), Tun::Tu(Haltung::Jaeten, 7., Wirkung::Werkt(id))]);
                    p.extend(um.into_iter().rev().filter(|_| hinten(ort)).map(Tun::Geh));
                }
                p.push_back(Tun::Geh([ort[0] + SPATENWEIT * vx, ort[1] + SPATENWEIT * vz]));
                p.push_back(Tun::Schau(ort));
                p.push_back(Tun::Tu(Haltung::Graben, 12. * zaeh, Wirkung::Werkt(id)));
                p.push_back(Tun::Tu(Haltung::Setzen, 6., Wirkung::Setzling(ort)));
            }
            Weise::Angeln => {
                // Whoever is down on the ice comes back to his seat.
                let kommt = |o: Ort| self.leute.iter().any(|x| x.id != m.id && x.plan().iter().any(|t| matches!(t, Tun::Eis(z, _) if abstand(*z, o) < 0.1)));
                let Some(i) = (0..2).find(|&i| self.frei_fuer(m.id, platz([ANGLER[i], 3.151])) && !kommt(platz([ANGLER[i], 3.151]))) else { return false };
                let x = ANGLER[i];
                self.leerer_korb(b, p);
                p.push_back(Tun::Geh(platz([x, 3.151])));
                let loch = b.eisloch(i);
                let eis = self.eis_haelt(loch, 90.);
                if eis && b.loch[i] != self.tag() + 1 {
                    // Overnight it has frozen over: down onto the ice and open it again.
                    let [mitte, oben, unten] = crate::werk::STIEGE;
                    let stiege = [platz([mitte, oben]), platz([mitte, unten])];
                    p.extend(stiege.into_iter().chain([platz([x, 4.5])]).map(|o| Tun::Eis(o, Haltung::Gehen)));
                    p.push_back(Tun::Schau(loch));
                    p.push_back(Tun::Tu(Haltung::Eishacken, 12.8 * zaeh, Wirkung::Eisloch(id, i as u8)));
                    p.extend(stiege.into_iter().rev().chain([platz([x, 3.151])]).map(|o| Tun::Eis(o, Haltung::Gehen)));
                }
                p.push_back(Tun::Schau(platz([x, 12.])));
                let geduld = match eis {
                    false => 1.,
                    true if self.eisfeuer().is_empty() => WINTERGEDULD,
                    // They come to see what is burning up there.
                    true => crate::winterfrage::LICHT,
                };
                p.push_back(Tun::Tu(Haltung::Angeln, (ANGELN[0] + ANGELN[1] * self.zufall.zahl()) * zaeh * geduld / crate::werk::KORBVOLL as f32 - 2.5, Wirkung::Nichts));
                p.push_back(Tun::Tu(Haltung::Fang, 2.5, Wirkung::Fang(id)));
            }
            Weise::Bruch => {
                let Some((o, z)) = crate::werk::BRUCHPLATZ.into_iter().find(|&(a, _)| self.frei_fuer(m.id, platz(a))) else { return false };
                p.extend([Tun::Geh(platz(o)), Tun::Schau(platz(z))]);
                p.extend(b.griffe(BRECHEN, zaeh, Wirkung::Brocken(id)));
            }
            Weise::Stollen => {
                let zweiter = !self.frei_fuer(m.id, platz(crate::werk::HALDE[0].0));
                p.extend(b.schicht(m.ort, zweiter, SCHUERFEN, zaeh, Wirkung::Brocken(id)));
            }
            Weise::Acker | Weise::Weide => return self.feldtag(m, b, p),
            Weise::Herberge => return self.herbergsarbeit(m, b, p),
            Weise::Ausschank => {
                if b.lager()[Bier] + self.kommt(id, Bier) < 6 {
                    if let Some((s, ort, _)) = self.quelle(b.ort, Bier, 1, Some(id)) {
                        self.hole(p, s, ort, Bier, 1);
                        self.bringe(p, id, Bier, 1);
                        return true;
                    }
                }
                // With beer enough she sweeps before the door, if she is there anyway. Otherwise others need her more.
                let (steht, sieht) = crate::werk::SCHWELLE;
                if abstand(m.ort, platz(steht)) > 15. || self.zufall.zahl() > 0.4 || !self.frei_fuer(m.id, platz(steht)) {
                    return false;
                }
                p.extend([Tun::Geh(platz(steht)), Tun::Schau(platz(sieht)), Tun::Tu(Haltung::Fegen, 14., Wirkung::Werkt(id))]);
            }
            _ => return false,
        }
        true
    }
    /// Past the furniture to the place of work, as far as it is still ahead.
    fn hinein(&self, m: &Mensch, b: &Bau, p: &mut Plan) {
        let Some((o, _)) = b.werk() else { return };
        let weit = abstand(m.ort, o);
        p.extend(b.art.gang().0.iter().map(|&q| b.welt(q)).filter(|&q| abstand(q, o) < weit).map(Tun::Geh));
    }
    pub(crate) fn naechster_baum(&self, revier: Ort, von: Ort) -> Option<usize> {
        let mut beste = None;
        let mut weit = f32::INFINITY;
        for (i, b) in self.land.baeume.iter().enumerate() {
            if (b.reif() || b.liegt()) && (b.ort[0] - revier[0]).abs() < crate::bauen::REVIER && abstand(b.ort, revier) < crate::bauen::REVIER {
                // One that lies there already is finished first.
                let d = abstand(b.ort, von) - if b.liegt() { 100. } else { 0. };
                let hof = self.land.besitzer(self.land.gebiet(b.ort));
                // Before anybody freezes they fell what belongs to nobody, but only once our own wood has run out.
                let d = if hof == crate::orte::SPIELER { d } else { d + 1000. };
                if d < weit && !self.regie.geschont.contains(&b.ort) && self.darf_faellen(hof) && !self.belegt(i as u32) && (b.liegt() || self.faellbar(b.ort)) {
                    beste = Some(i);
                    weit = d;
                }
            }
        }
        beste
    }
    fn darf_faellen(&self, hof: crate::orte::Besitzer) -> bool {
        hof == crate::orte::SPIELER || self.holz_bleibt && hof == crate::orte::NIEMAND
    }
    pub(crate) fn belegt(&self, baum: u32) -> bool {
        if let Some(b) = self.land.baeume.get(baum as usize)
            && b.form == 1
            && self.regie.offen.iter().chain(self.regie.vollzug.iter().map(|v| &v.frage)).any(|g| g.was == crate::gelegenheit::Fall::Dorf(7) && g.ort == b.ort)
        {
            return true;
        }
        self.leute.iter().any(|m| {
            m.haltung != Haltung::Tot && m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Baum(i) | Wirkung::Entasten(i, _) | Wirkung::Festtanne(i)) if *i == baum))
        })
    }
    /// Idle hands carry, build and clear away.
    pub(super) fn bauhilfe(&mut self, m: &mut Mensch, p: &mut Plan) -> bool {
        // What was battered in the night comes first, before the next one knocks.
        if self.flicken(m, p)
            || self.ausbessern(m, p)
            || self.wrack_plan(m, p)
            || self.grab_plan(m, p)
            || !self.alarm() && (6. ..18.5).contains(&self.stunde()) && self.beutel_plan(p)
        {
            return true;
        }
        // Before a house goes, its fences and sheds are cleared.
        if self.bauten.iter().any(|b| b.abriss() && b.hof_steht > 0) && self.hof_plan(m, p, None) {
            return true;
        }
        // In a busy village there is always something to carry. So that fences, beds and threshing floors come to be all the same, one at a time sees to them.
        let am_hof = |x: &Mensch| x.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Hof(..))));
        // Not in winter: the ground is frozen, and the stoves want their wood.
        if self.einwohner() >= VIELE && self.jahreszeit() != 3 && !self.leute.iter().any(am_hof) && self.zufall.zahl() < 0.3 && self.hof_plan(m, p, None) {
            return true;
        }
        self.baustellenplan(m, p) || self.notschlag(m, p) || self.verwaister_stamm(m, p)
    }
    /// A fresh order reaches people between errands at once. Leave anybody carrying something,
    /// eating, off duty, on a ladder, or playing a part in a story to finish in peace.
    pub(crate) fn zum_bau_rufen(&mut self, id: u32) {
        if !self.bauhell() || self.alarm() || self.feiert().is_some() {
            return;
        }
        let Some(b) = self.bau(id).filter(|b| !b.fertig() && !b.abriss()) else { return };
        let quelle = b.posten().iter().find_map(|&(w, _)| self.quelle(b.ort, w, 1, Some(b.id)));
        let lager = quelle.and_then(|(q, _, _)| match q {
            Stelle::Bau(id) => self.bau(id).filter(|x| x.art == Lager),
            _ => None,
        });
        let ort = quelle.map_or(b.ort, |q| q.1);
        let mut frei: Vec<_> = self
            .leute
            .iter()
            .enumerate()
            .filter(|(_, m)| {
                m.rolle == Rolle::Dorf
                    && !m.buendel
                    && !m.schlaf
                    && m.rotte.is_none()
                    && m.bote.is_none()
                    && m.plan().iter().all(|t| {
                        matches!(
                            t,
                            Tun::Geh(_)
                                | Tun::Schau(_)
                                | Tun::Tu(
                                    Haltung::Stehen
                                        | Haltung::Reden
                                        | Haltung::Sitzen
                                        | Haltung::Aufstehen
                                        | Haltung::Fegen
                                        | Haltung::Staunen
                                        | Haltung::Strecken
                                        | Haltung::Klopfen
                                        | Haltung::Jaeten
                                        | Haltung::Naehen,
                                    _,
                                    Wirkung::Nichts
                                )
                        )
                    })
                    && !self.haushalt(m.haushalt).is_some_and(|h| h.hunger() >= 1. || h.kalt() >= 1.)
                    && self.ansprechbar(m)
                    && !self.ist_wache(m)
                    && !self.hat_frei(m.id)
                    && (m.arbeit.is_none() || !m.plan().is_empty() && self.arbeitszeit())
            })
            .map(|(i, m)| {
                let aufstehen = if matches!(m.haltung, Haltung::Sitzen | Haltung::Naehen) { 5. } else { 0. };
                let ab = lager.and_then(|l| self.baurampe(m, l, b.ort)).unwrap_or(ort);
                let umweg = if self.karte.sieht(m.ort, ab) { 0. } else { 6. };
                ((10. * (abstand(m.ort, ab) + 2. * abstand(ab, b.ort) + aufstehen + umweg)) as u32, i)
            })
            .collect();
        frei.sort_unstable();
        for (_, i) in frei {
            let mut m = std::mem::take(&mut self.leute[i]);
            let mut plan = Plan::new();
            if self.baustellenplan(&m, &mut plan) {
                self.verwerfen(&mut m);
                if matches!(m.haltung, Haltung::Sitzen | Haltung::Naehen) {
                    plan.push_front(Tun::Tu(Haltung::Aufstehen, 1.6, Wirkung::Nichts));
                }
                self.hinunter(&m, &mut plan);
                self.reserviere(&m, &mut plan);
                self.merke(&plan, 1);
                m.neuer_plan(plan);
            }
            self.leute[i] = m;
        }
    }
    fn baustellenplan(&self, m: &Mensch, p: &mut Plan) -> bool {
        let hat = self.baustelle_suchen(m, p);
        // As at the first house, hurry only on the outward journey with empty hands.
        if hat
            && m.traegt().is_none()
            && m.fuhre == Fuhre::Hand
            && let Some(&Tun::Geh(o)) = p.front()
            && abstand(m.ort, o) > 5.
        {
            p[0] = Tun::Renn(o);
        }
        hat
    }
    pub(crate) fn zuerst_hoert(&mut self, e: &Ereignis) {
        if let Ereignis::HausFort { weg } = e {
            self.zuerst = self.zuerst.filter(|id| !weg.contains(id));
        }
    }
    fn baustelle_suchen(&self, m: &Mensch, p: &mut Plan) -> bool {
        // Building sites, the oldest first; of a long wall only a few pieces at a time.
        let eins = self.zuerst.filter(|&id| self.bau(id).is_some_and(|b| !b.fertig())).or_else(|| self.erst_dies());
        let zuerst = eins.and_then(|id| self.bauten.iter().find(|b| b.id == id));
        // On the first two days the castle is what is left to do when nothing else is. After that it waits its turn like the others.
        let burg = self.burgbaustelle().filter(|b| self.lagerplatz() && self.tag() < 2 && !b.fertig() && !b.abriss() && Some(b.id) != eins);
        let haus = self.bauten.iter().filter(|b| !b.fertig() && Some(b.id) != eins && burg.is_none_or(|x| x.id != b.id) && !b.art.wehr() && (b.kirche.is_none() || b.abriss()));
        // What came by itself takes what the lord's own sites leave.
        let (selbst, mut haus): (Vec<_>, Vec<_>) = haus.partition(|b| b.selbst);
        // Where three are busy already, the next one goes to the younger site. Nobody waits for his first beam until the neighbour has a roof.
        if haus.len() > 1 {
            let dran = |t: &Tun, id: u32| matches!(t, Tun::Tu(_, _, Wirkung::Bauen(i) | Wirkung::Decken(i) | Wirkung::Gib(Stelle::Bau(i), ..)) if *i == id);
            haus.sort_by_cached_key(|b| self.leute.iter().filter(|x| x.plan().iter().any(|t| dran(t, b.id))).count() >= GENUG_AM_BAU);
        }
        // A few trunks for the first quarry, or the castle waits for its walls all evening.
        let (bruch, selbst): (Vec<_>, Vec<_>) = selbst.into_iter().partition(|b| b.art == Steinbruch && self.erster_stein_fehlt());
        let wehr = self.bauten.iter().filter(|b| b.wehr.is_some() && !b.fertig() && Some(b.id) != eins).take(crate::ring::ZUGLEICH);
        // One site nobody gets to must not hold up all the others.
        // The church has its own people; the others only carry for it, and last of all. Taking one down is everybody's work.
        let kirche = self.kirche().filter(|b| b.kirche_baut() && Some(b.id) != eins);
        let abends = self.haus_am_abend();
        for b in
            zuerst.into_iter().chain(bruch).chain(haus).chain(wehr).chain(selbst).chain(burg).chain(kirche).filter(|b| abends.is_none_or(|id| id == b.id) && self.erreichbar(b))
        {
            if b.abriss() {
                if b.fortschritt() > 0. {
                    if self.baue(m, b, p, Wirkung::Abtragen(b.id)) {
                        return true;
                    }
                    continue;
                }
                // No store has room for it: the other sites go on all the same.
                if let Some((w, n)) = b.lager().paare().map(|(w, _)| (w, self.uebrig(b, w))).find(|x| x.1 > 0)
                    && self.schaffe(m, Stelle::Bau(b.id), b.tuer(), w, n, None, p)
                {
                    return true;
                }
                continue;
            }
            // Trees on the plot come down first and become part of the house. Meanwhile the others bring the rest and begin to dig.
            let baeume: Vec<usize> = self.zu_roden(b).collect();
            if baeume.iter().any(|&i| !self.belegt(i as u32) && self.rode(m, i, p)) {
                return true;
            }
            let bauer = self.leute.iter().filter(|x| x.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Bauen(i)) if *i == b.id))).count();
            // Even a fraction of a stroke needs one builder to finish it. Whoever is on the roof comes down a hair before the end
            // of what lies here, see `Decken`: that is no work left over, then the last board is wanted.
            let am_dach = b.dach.as_ref().is_some_and(|d| d.offen(b.fortschritt()));
            let rest = if bauer > 0 {
                1e-3
            } else if am_dach {
                2e-4
            } else {
                0.
            };
            let bereit = b.fortschritt() < b.deckel().min(if baeume.is_empty() { 1. } else { crate::bauen::UNTER_BAEUMEN }) - rest;
            // Nobody carries trunks to where they still stand.
            let steht: u16 = baeume.iter().map(|&i| self.land.baeume[i].stamm()).sum();
            for &(w, _) in b.posten().iter() {
                let fehlt = b.fehlt(w).saturating_sub(self.kommt(b.id, w) + if w == Stamm { steht } else { 0 });
                if fehlt == 0 || bereit && bauer == 0 && b.kirche.is_none() && (b.lager().summe() > 0 || b.fortschritt() > 0.) || self.mauer_wartet(b, w) {
                    continue;
                }
                if let Some((s, ort, da)) = self.quelle(b.ort, w, 1, Some(b.id)) {
                    let n = da.min(fehlt).min(w.baulast());
                    let ab = if let Stelle::Bau(id) = s
                        && let Some(lager) = self.bau(id).filter(|x| x.art == Lager && x.fertig())
                    {
                        self.baurampe(m, lager, b.ort).unwrap_or(ort)
                    } else {
                        ort
                    };
                    self.hole(p, s, ab, w, n);
                    // Lay the load straight down at the place of work. No second walk around
                    // the house. Leave the ladder to the roofer, and the church to its lodge.
                    if b.kirche.is_none() && !am_dach && bauer < b.bauplaetze() && self.baue(m, b, p, Wirkung::Bauen(b.id)) {
                        p.insert(p.len() - 1, Tun::Tu(Haltung::Ablegen, super::zeit_fuer(w), Wirkung::Gib(Stelle::Bau(b.id), w, n)));
                    } else {
                        self.bringe(p, b.id, w, n);
                    }
                    return true;
                }
            }
            // The last carpenter can make for the ladder while the frame goes up.
            let dach_bereit = bauer > 0 && b.dach.as_ref().is_some_and(|d| d.von < 1. && (0.25..d.von).contains(&b.fortschritt()) && self.dachholz_unterwegs(b, d.bis));
            if bereit
                && (am_dach || dach_bereit)
                && let Some(dach) = self.dach_decken(b)
            {
                p.extend(dach);
                return true;
            }
            if am_dach {
                // While the last rows are being laid, a carpenter can already
                // come back for the shutters instead of crossing the village afterwards.
                if bauer > 0 || b.deckel() < 1. || !self.leute.iter().any(|x| matches!(x.plan().front(), Some(Tun::Tu(_, _, Wirkung::Decken(i))) if *i == b.id)) {
                    continue;
                }
            }
            if b.kirche.is_none() && bereit && bauer < b.bauplaetze() && self.baue(m, b, p, Wirkung::Bauen(b.id)) {
                return true;
            }
        }
        false
    }
    /// The ladder can go up when the frame has its timber and the shingles
    /// are on the way. Only delivered material ever counts towards progress.
    pub(super) fn dachholz_unterwegs(&self, b: &Bau, bis: f32) -> bool {
        let da = b.deckel();
        da >= bis || da >= 0.5 && b.posten().iter().all(|&(w, _)| b.fehlt(w) <= self.kommt(b.id, w))
    }
    pub(super) fn dach_decken(&self, b: &Bau) -> Option<[Tun; 5]> {
        let d = b.dach.as_ref()?;
        if self.leute.iter().any(|x| x.plan().iter().any(|t| matches!(t,Tun::Tu(_,_,Wirkung::Decken(i)) if *i==b.id))) {
            return None;
        }
        Some([
            Tun::Renn(d.fuss),
            Tun::Schau(d.blick),
            Tun::Tu(Haltung::Steigen, d.hoch / crate::bauen::STEIGT, Wirkung::Nichts),
            Tun::Tu(Haltung::Decken, 75., Wirkung::Decken(b.id)),
            Tun::Tu(Haltung::Absteigen, d.hoch / crate::bauen::KLETTERT, Wirkung::Nichts),
        ])
    }
    /// A tree that was felled and then left lying: whoever has nothing to do cuts it up.
    fn verwaister_stamm(&self, m: &Mensch, p: &mut Plan) -> bool {
        let i = self.stuempfe.iter().copied().filter(|&i| self.land.baeume[i].liegt() && self.land.baeume[i].gefaellt > Some(90.) && !self.belegt(i as u32)).min();
        i.is_some_and(|i| self.faelle(m, i, 0., p))
    }
    /// The last trunk is gone, a site waits for one, and no woodcutter is there to help:
    /// then somebody takes the old axe and fells a single tree, slowly. No village is ever stuck.
    fn notschlag(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        // Looking for a tree is dear: everybody gets a turn now and then, not at every thought.
        if !(self.zeit as u32 / 8 + m.id).is_multiple_of(6) {
            return false;
        }
        let axt = |b: &Bau| b.art == Holzfaeller && b.fertig() && b.betrieb != Betrieb::Steht && self.haende(b.id) > 0;
        if self.bauten.iter().any(axt) || self.leute.iter().any(|x| x.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Baum(_) | Wirkung::Entasten(..))))) {
            return false;
        }
        // Boards count as well, as long as a saw waits for the trunk.
        let saege = self.bestand(Bretter) == 0 && self.bauten.iter().any(|b| b.art == Saege && b.fertig());
        let Some(ort) = self.bauten.iter().find(|b| !b.fertig() && !b.abriss() && (b.fehlt(Stamm) > 0 || saege && b.fehlt(Bretter) > 0)).map(|b| b.ort) else { return false };
        if self.quelle(ort, Stamm, 1, None).is_some() || self.leute.iter().any(|x| matches!(x.traegt(), Some((Stamm, _)))) {
            return false;
        }
        let baum = self.naechster_baum(ort, m.ort).or_else(|| self.waldrand(ort).and_then(|o| self.naechster_baum(o, m.ort)));
        baum.is_some_and(|i| self.faelle(m, i, 60., p))
    }
    /// The same rule for a special trip and for what someone takes along on the way.
    pub(super) fn nimmt_rohstoff(&self, b: &Bau, erzeugnis: Ware) -> bool {
        b.heil()
            && b.betrieb != Betrieb::Steht
            && self.tag() >= b.kalt_bis
            && self.haende(b.id) > 0
            && !self.saege_wartet(b)
            && (b.betrieb != Betrieb::Bedarf || self.bestand(erzeugnis) < self.ziel(erzeugnis))
    }
    pub(super) fn helfen(&mut self, m: &mut Mensch, p: &mut Plan) -> bool {
        // The dealers leave in the evening, the building site stays.
        if self.vorfall_traegt(p)
            || self.fest_traegt(p)
            || self.auftrag_traegt(p)
            || self.vergessenes(m, p)
            || self.markt_plan(Ware::last, true, p)
            || self.stand_fuellen(p)
            || !self.bau_ruht() && self.holzruecken(m, Stamm.last(), p)
            || self.bauhilfe(m, p)
            || self.schuerfer_plan(m, p)
        {
            return true;
        }
        // Garden work in its season.
        let heim = self.haushalt(m.haushalt).and_then(|h| h.haus);
        if self.garten_plan(m, p) || self.weingang(m, p) {
            return true;
        }
        // Workshops that wait for something.
        for b in self.bauten.iter().filter(|b| b.fertig() && b.betrieb != Betrieb::Steht) {
            let Some((_, ein, aus)) = b.rezept() else { continue };
            if !self.nimmt_rohstoff(b, aus[0].0) {
                continue;
            }
            // What is on its way takes its place already, and one round of goods must still fit.
            let platz = b.frei() > self.kommt_alles(b.id) + aus[0].1.max(4);
            for &(w, n) in ein.iter().filter(|_| platz) {
                if b.lager()[w] + self.kommt(b.id, w) < n * 2 + 1 {
                    if let Some((s, ort, da)) = self.quelle(b.ort, w, 1, Some(b.id)) {
                        let k = da.min(w.last());
                        let id = b.id;
                        self.hole(p, s, ort, w, k);
                        self.bringe(p, id, w, k);
                        return true;
                    }
                }
            }
        }
        // Finished goods and trunks in the wood.
        let mut gut: Vec<(f32, Stelle, Ort, Ware, u16)> = vec![];
        for b in self.bauten.iter().filter(|b| b.fertig() && !b.art.lager()) {
            for (w, _) in b.lager().paare() {
                if !self.abgabe(b, w) {
                    continue;
                }
                let n = self.uebrig(b, w);
                if n == 0 || n < w.last() && b.ruhe < 60. && !w.essbar() || !self.handlast(b, w, n) {
                    continue;
                }
                let d = abstand(b.ort, m.ort) - n as f32 * 3.;
                gut.push((d, Stelle::Bau(b.id), b.tuer(), w, n));
            }
        }
        for d in self.dinge.iter().filter(|d| d.menge > d.verplant) {
            gut.push((abstand(d.ort, m.ort), Stelle::Ding(d.id), d.ort, d.ware, d.menge - d.verplant));
        }
        // A trunk beside a full stack goes nowhere today. What lies behind it does not wait for that.
        gut.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut holz, mut mal) = (true, 0);
        for (_, s, ort, w, n) in gut {
            if w == Stamm && !holz || mal > 4 {
                continue;
            }
            if self.schaffe(m, s, ort, w, n, None, p) {
                return true;
            }
            holz &= w != Stamm;
            mal += 1;
        }
        // Fences and the garden bed are for idle hands, one's own yard first.
        heim.is_some() && self.hof_plan(m, p, heim) || self.hof_plan(m, p, None)
    }
    /// Everything lies ready at a site and there is still room to work. It is filled first, only then do the others fetch trunks from the
    /// far wood. Otherwise a cleared plot leaves sixty trunks, and the whole village carries them home while one hammers at the castle.
    fn bau_ruht(&self) -> bool {
        let dran = |id: u32| self.leute.iter().filter(|x| x.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Bauen(i) | Wirkung::Decken(i)) if *i == id))).count();
        self.bauten.iter().any(|b| {
            !b.fertig()
                && !b.abriss()
                && !b.art.wehr()
                && b.kirche.is_none()
                && b.fortschritt() < b.deckel()
                && dran(b.id) < if b.dach.as_ref().is_some_and(|d| d.offen(b.fortschritt())) { 1 } else { b.bauplaetze() }
                && self.erreichbar(b)
                && (b.fortschritt() < crate::bauen::UNTER_BAEUMEN || self.zu_roden(b).next().is_none())
        })
    }
    /// Some workshop always waits for something, so two logs at the rim of the valley would lie there for ever.
    fn vergessenes(&self, m: &Mensch, p: &mut Plan) -> bool {
        let alt = |d: &&crate::welt::Ding| d.menge > d.verplant && d.ware != Stamm && d.seit > 0. && self.zeit - d.seit > (VERGESSEN * TAG) as f64;
        let mut v: Vec<_> = self.dinge.iter().filter(alt).filter(|d| self.senke(d.ort, d.ware, 1).is_some()).collect();
        v.sort_by(|a, b| abstand(a.ort, m.ort).total_cmp(&abstand(b.ort, m.ort)));
        // Not where no way leads. To find that out takes long, so only a few are tried.
        let Some(d) = v.into_iter().take(3).find(|d| self.karte.suche(m.ort, d.ort).is_some_and(|w| w.last().is_none_or(|&e| abstand(e, d.ort) < 2.5))) else { return false };
        self.schaffe(m, Stelle::Ding(d.id), d.ort, d.ware, d.menge - d.verplant, None, p)
    }
    /// From somewhere to the site that waits for it, or else to the nearest store.
    pub(crate) fn schaffe(&self, _m: &Mensch, s: Stelle, ort: Ort, w: Ware, da: u16, last: Option<u16>, p: &mut Plan) -> bool {
        if matches!(s, Stelle::Ding(_)) && !self.karte.greifbar(ort) {
            return false;
        }
        let n = da.min(last.unwrap_or(w.last()));
        let platz = if matches!(s, Stelle::Ding(_)) && w == Stamm { self.holzplatz(ort) } else { None };
        let (id, n) = if let Some(bau) = self.gleich_zum_bau(ort, w, n) {
            bau
        } else if let Some(b) = platz {
            (b.id, n.min(self.stapel_frei(b)))
        } else if let Some((id, _)) = self.senke(ort, w, n) {
            (id, n)
        } else if n > 1
            && let Some(b) = self.senke(ort, w, 1).and_then(|(id, _)| self.bau(id))
        {
            // No store takes a whole load. Leave what does not fit for the next trip.
            (b.id, n.min(b.frei().saturating_sub(self.kommt_alles(b.id))))
        } else {
            return false;
        };
        if n == 0 {
            return false;
        }
        self.hole(p, s, ort, w, n);
        self.bringe(p, id, w, n);
        true
    }
    pub(crate) fn baue(&self, m: &Mensch, b: &Bau, p: &mut Plan, was: Wirkung) -> bool {
        if b.art == Weg {
            return self.pflastere(m, b, p, was);
        }
        // Dig at the edge; beams are cut on trestles beside it, never under the scaffold behind the house.
        // A house comes down under the pick, and the rubble is shovelled away.
        let abholen = p.iter().find_map(|t| if let Tun::Geh(o) = t { Some(*o) } else { None });
        let von = abholen.unwrap_or(m.ort);
        let (haltung, weg) = match (b.abriss(), abholen.is_none() && b.fortschritt() < crate::bauen::GRABEN) {
            (true, false) => (Haltung::Brechen, 0.85),
            (false, false) => (Haltung::Haemmern, 1.2),
            (_, true) => (Haltung::Graben, 0.55),
        };
        let geruest = self.geruest(b).filter(|_| b.wehr.is_none());
        // Every other one climbs, as long as nobody is up there. He gets there late and stays longer.
        if abholen.is_none()
            && was == Wirkung::Bauen(b.id)
            && let Some(g) = self.geruest_ruft(b)
            && self.umkreis(m.id, g.ort, 3.)(g.fuss())
            && ((self.zeit / 60.) as u32 + m.id).is_multiple_of(2)
        {
            let hoch = g.zeit();
            p.extend([Tun::Geh(g.fuss()), Tun::Schau(b.ort), Tun::Tu(Haltung::Steigen, hoch, Wirkung::Nichts)]);
            p.extend([Tun::Tu(Haltung::Decken, 30. + (m.id % 9) as f32, was), Tun::Tu(Haltung::Absteigen, hoch, Wirkung::Nichts)]);
            return true;
        }
        let [x, z] = b.mass().map(|d| d / 2.);
        let frei = self.umkreis(m.id, b.ort, x.hypot(z) + weg);
        let mut plaetze: Vec<(Ort, Ort)> = [-0.62, 0., 0.62]
            .into_iter()
            .flat_map(|q| [([x + weg, q * z], [x, q * z]), ([-x - weg, q * z], [-x, q * z]), ([q * x, z + weg], [q * x, z]), ([q * x, -z - weg], [q * x, -z])])
            .filter(|(o, _)| geruest.is_none() || o[1] > -z)
            // Beside the door lies what is built in.
            .filter(|(o, _)| b.wehr.is_some() || b.lager().summe() == 0 || o[1] < z || o[0] * b.reihe() < -0.1)
            .map(|(o, z)| (b.welt(o), b.welt(z)))
            .collect();
        // A stage is built from the bank.
        if plaetze.iter().any(|p| !self.land.nass(p.0)) {
            plaetze.retain(|p| !self.land.nass(p.0));
        }
        // At the end of a piece of wall stands the next one: whoever works in there comes out on the wrong side.
        if plaetze.iter().any(|p| self.karte.frei(p.0)) {
            plaetze.retain(|p| self.karte.frei(p.0));
        }
        let Some((steht, ziel)) = plaetze
            .into_iter()
            .filter(|&(o, _)| abstand(von, o) > 1. && frei(o))
            .min_by(|a, b| (!self.karte.gut(a.0), abstand(von, a.0)).partial_cmp(&(!self.karte.gut(b.0), abstand(von, b.0))).unwrap())
        else {
            return false;
        };
        p.push_back(Tun::Geh(steht));
        p.push_back(Tun::Schau(ziel));
        p.push_back(Tun::Tu(haltung, 14. + (m.id % 9) as f32, was));
        true
    }
    /// At the end of the road that grows: one on the knees sets the stones, one with the spade makes the bed for them.
    fn pflastere(&self, m: &Mensch, b: &Bau, p: &mut Plan, was: Wirkung) -> bool {
        let da =
            |x: &Mensch| x.id != m.id && x.plan().iter().any(|t| matches!(t, Tun::Tu(h, _, Wirkung::Bauen(i) | Wirkung::Abtragen(i)) if *i == b.id && *h == Haltung::Pflastern));
        let kniet = b.decke == crate::Decke::Pflaster && !b.abriss() && !self.leute.iter().any(da);
        let (o, d) = b.front();
        let (s, c) = d.sin_cos();
        let frei = self.umkreis(m.id, o, 3.);
        let vor = if kniet {
            -0.35
        } else if b.abriss() {
            -0.9
        } else {
            1.5
        };
        let seite = if m.id % 2 == 0 { 0.7 } else { -0.7 };
        let platz = [seite, 0., -seite, 1.3 * seite].map(|q| [o[0] + s * vor + c * q, o[1] + c * vor - s * q]);
        let Some(steht) = platz.into_iter().find(|&q| frei(q)) else { return false };
        // Along the road, the spade towards the bed.
        let blick = if kniet {
            1.
        } else if b.abriss() {
            1.
        } else {
            -1.
        };
        p.push_back(Tun::Geh(steht));
        p.push_back(Tun::Schau([steht[0] + 2. * blick * s, steht[1] + 2. * blick * c]));
        p.push_back(Tun::Tu(if kniet { Haltung::Pflastern } else { Haltung::Graben }, 12. + (m.id % 5) as f32, was));
        true
    }
    /// Cart and ox: many loads of the same good at once.
    fn fuhrwerk(&self, m: &Mensch, b: &Bau, p: &mut Plan) -> bool {
        let ochse = b.art == Ochsenstall;
        let soll = if ochse { Fuhre::Ochse } else { Fuhre::Karre };
        if m.fuhre == soll && !m.lose {
            return self.ladung(m, ochse, p);
        }
        // Nobody harnesses an ox to stand about with it.
        let da = self.ladung(m, ochse, &mut Plan::new());
        if da && ochse {
            self.anspannen(m, b, p);
        } else if da {
            self.karre_holen(m, b, p);
        }
        da
    }
    fn ladung(&self, m: &Mensch, ochse: bool, p: &mut Plan) -> bool {
        let last = |w: Ware| fuhrlast(w, ochse);
        // On market day to the dealers and back with what was bought, before anything that can wait until tomorrow.
        if self.markt_plan(last, false, p) {
            return true;
        }
        if self.holzruecken(m, last(Stamm), p) {
            return true;
        }
        let da = |d: &&crate::Ding| d.menge.saturating_sub(d.verplant);
        if let Some(d) = self.dinge.iter().filter(|d| d.ware != Stamm && da(d) >= 2 * d.ware.last()).min_by(|a, b| abstand(a.ort, m.ort).total_cmp(&abstand(b.ort, m.ort)))
            && self.schaffe(m, Stelle::Ding(d.id), d.ort, d.ware, da(&d), Some(last(d.ware)), p)
        {
            return true;
        }
        // Sites with a big gap, then the fullest workshop.
        let kirche = |s: &&Bau| s.kirche.is_some();
        for s in self.bauten.iter().filter(|s| !kirche(s)).chain(self.bauten.iter().filter(kirche)).filter(|s| !s.fertig() && !s.abriss() && self.erreichbar(s)) {
            for &(w, _) in s.posten().iter() {
                let fehlt = s.fehlt(w).saturating_sub(self.kommt(s.id, w));
                if fehlt < 2 || self.mauer_wartet(s, w) {
                    continue;
                }
                if let Some((q, ort, da)) = self.quelle(s.ort, w, 2, Some(s.id)) {
                    let n = da.min(fehlt).min(super::baufuhrlast(w, ochse));
                    let id = s.id;
                    self.hole(p, q, ort, w, n);
                    self.bringe(p, id, w, n);
                    return true;
                }
            }
        }
        let gut = self
            .bauten
            .iter()
            .filter(|s| s.fertig() && !s.art.lager())
            .flat_map(|s| s.lager().paare().map(move |(w, _)| (s, w)))
            .filter(|(s, w)| self.abgabe(s, *w))
            .map(|(s, w)| (self.uebrig(s, w), s.id, s.tuer(), w))
            .filter(|x| x.0 >= 2 || x.0 == 1 && matches!(x.3, Stein | Stamm))
            .max_by_key(|x| (matches!(x.3, Stein | Stamm), x.0));
        let Some((n, id, ort, w)) = gut else { return false };
        // Reserve the cart's space. Only what has actually arrived by pickup time is loaded.
        let n = if matches!(w, Stein | Stamm) && self.bau(id).is_some_and(|b| b.lager()[w] == n) { last(w) } else { n };
        self.schaffe(m, Stelle::Bau(id), ort, w, n, Some(last(w)), p)
    }
    /// Everybody out. `fort`: it is gone altogether, so nobody comes to tear it down or to fetch something either.
    pub(crate) fn raeume_bau(&mut self, id: u32, fort: bool) {
        use Wirkung::*;
        for i in 0..self.leute.len() {
            let m = &mut self.leute[i];
            let dort = m.arbeit == Some(id);
            if dort {
                m.arbeit = None;
                m.fest = false;
            }
            if dort
                || m.drin == Some(id)
                || m.plan().iter().any(|t| {
                    matches!(t,
                Tun::Tu(_, _, Rezept(a) | Werkt(a) | Spalten(a) | Fang(a) | Brocken(a) | Feld(a) | Bauen(a)
                    | Treten(a) | Decken(a) | Kapellenbesuch(a) | Rein(a) | Zapfen(a) | Flicken(a) | Gib(Stelle::Bau(a), _, _)) if *a == id)
                        || fort && matches!(t, Tun::Tu(_, _, Abtragen(a) | Eisloch(a, _) | Nimm(Stelle::Bau(a), ..)) if *a == id)
                })
            {
                let bett = m.drin == Some(id) && m.tot().is_some();
                if m.drin == Some(id) {
                    m.drin = None;
                }
                let mut m = std::mem::take(m);
                // Carried out before the roof comes down, each to a place of their own.
                if bett {
                    let neu = self.fall(&m);
                    (m.ort, m.blick) = (neu.ursprung, neu.blick);
                    if let Some(b) = &mut m.bahre {
                        (b.ursprung, b.blick, b.weg) = (neu.ursprung, neu.blick, neu.weg);
                    }
                }
                self.verwerfen(&mut m);
                self.leute[i] = m;
            }
        }
    }
    pub(crate) fn lehre_hoert(&mut self, e: &Ereignis) {
        let Ereignis::Ausgetragen { da, .. } = e else { return };
        for b in &mut self.bauten {
            b.lehre = b.lehre.filter(|(id, _)| da.contains(id));
        }
    }
    pub(crate) fn arbeit_hoert(&mut self, e: &Ereignis) {
        let Ereignis::Gestorben { mensch: m, .. } = e else { return };
        let Some(id) = m.arbeit else { return };
        if m.rolle != Rolle::Dorf || self.leute.iter().any(|x| x.id != m.id && x.arbeit == Some(id) && x.tauglich()) {
            return;
        }
        let morgen = self.tag() + 1;
        if let Some(b) = self.bau_mut(id).filter(|b| b.art != Wachturm) {
            b.kalt_bis = morgen;
            b.lehre = None;
            b.ruhe = 999.;
        }
    }
    pub(super) fn anlernen(&mut self, wer: u32, b: &Bau, p: &mut Plan) {
        use Wirkung::*;
        let Some(i) = p.iter().position(|t| matches!(t, Tun::Tu(h, _, Rezept(_) | Werkt(_) | Feld(_) | Spalten(_) | Baum(_) | Brocken(_) | Setzling(_) | Fang(_)) if !matches!(h, Haltung::Heben | Haltung::Ablegen | Haltung::Gluehen | Haltung::Einmaischen))) else { return };
        let tag = self.tag();
        let betrieb = self.bau_mut(b.id).unwrap();
        let (lehrling, beginn) = *betrieb.lehre.get_or_insert((wer, tag));
        if tag >= beginn + 2 {
            betrieb.lehre = None;
            betrieb.kalt_bis = 0;
            return;
        }
        if wer != lehrling {
            return;
        }
        let Tun::Tu(h, d, w) = p[i] else { return };
        let dauer = if tag == beginn { 12. } else { 6. };
        if h == Haltung::Saegen {
            // The saw stays in its cut: he asks before the first stroke, and is as slow at it as the others.
            p[i] = Tun::Tu(h, d * 1.2, w);
            p.insert(i, Tun::Tu(Haltung::Suchen, dauer, Nichts));
        } else if matches!(w, Rezept(_) | Werkt(_) | Spalten(_) | Brocken(_)) {
            p[i] = Tun::Tu(h, d * 0.6, w);
            p.insert(i, Tun::Tu(Haltung::Suchen, dauer, Nichts));
            p.insert(i, Tun::Tu(h, d * 0.6, Nichts));
        } else {
            // Keep the last swing and the lifting of the catch uninterrupted.
            let k = if matches!(w, Fang(_)) { i.saturating_sub(1) } else { i };
            p.insert(k, Tun::Tu(Haltung::Suchen, dauer, Nichts));
        }
    }
    /// Where food is made and everybody is ill in bed, somebody else steps in: without bread the ill never get well again.
    fn krankenvertretung(&mut self) -> Vec<u32> {
        let mut frei = self.dorf().filter(|m| m.frei()).count();
        let mut v = vec![];
        for b in self.bauten.iter().filter(|b| b.fertig() && b.betrieb != Betrieb::Steht && matches!(b.art, Backstube | Muehle | Fischer | Acker)) {
            let mut leute = self.dorf().filter(|m| m.arbeit == Some(b.id)).peekable();
            if frei > 0 && leute.peek().is_some() && leute.all(|m| m.krank()) {
                v.push(b.id);
                frei -= 1;
            }
        }
        for m in self.leute.iter_mut().filter(|m| m.arbeit.is_some_and(|a| v.contains(&a))) {
            (m.arbeit, m.fest) = (None, false);
        }
        v
    }
    /// Empty posts are filled by whoever is free and lives nearest.
    pub(crate) fn verteile_arbeit(&mut self) {
        let ids: Vec<u32> = self.bauten.iter().map(|b| b.id).collect();
        for m in &mut self.leute {
            if m.arbeit.is_some_and(|a| !ids.contains(&a)) {
                m.arbeit = None;
                m.fest = false;
            }
        }
        let vertreten = self.krankenvertretung();
        let mut stellen: Vec<(u32, Ort, usize)> = vec![];
        let kirche = self.kirche().map(|b| b.id);
        for b in self.bauten.iter().filter(|b| (b.fertig() || b.kirche_baut()) && b.betrieb != Betrieb::Steht) {
            if self.tag() < b.kalt_bis || b.art == Wachturm && self.sold_offen() {
                continue;
            }
            // In the camp one man breaks stone, the other is wanted at the building sites.
            let soll = if b.art == Steinbruch && self.lagerplatz() { 1 } else { b.stellen() };
            if soll == 0 {
                continue;
            }
            let ist = self.haende(b.id);
            if soll > ist {
                stellen.push((b.id, b.ort, ist));
            }
        }
        let tag = self.tag();
        // One hand for every place first, so that nothing stands still altogether. The church asks who is left.
        stellen.sort_by_key(|s| (Some(s.0) == kirche, !vertreten.contains(&s.0), s.2));
        for (id, ort, _) in stellen {
            let frei = self.dorf().filter(|m| m.frei()).count();
            // A few hands must stay free to carry and to build.
            let bleibt = bleibt_frei(self.haushalte.len());
            let am_bau = Some(id) == kirche;
            if am_bau && frei <= bleibt + self.haushalte.len() / 12 {
                break;
            }
            // Bread comes before towers: who bakes or mines is taken from the lodge if there is nobody else.
            let vom_bau = frei <= if vertreten.contains(&id) { 0 } else { bleibt };
            if vom_bau && (kirche.is_none() || !self.dorf().any(|m| m.arbeit == kirche && !m.fest)) {
                continue;
            }
            let wohnt = |m: &Mensch| self.bau(self.heim(m.haushalt)).map_or(0., |b| abstand(b.ort, ort));
            // Whoever keeps a stall today has his hands full until the evening.
            let am_stand = |m: &Mensch| self.staende.iter().any(|s| s.wer == Some(m.id));
            let kann = |m: &&Mensch| if vom_bau { m.arbeit == kirche && !m.fest && m.tauglich() } else { m.frei() };
            let wer =
                self.dorf().filter(kann).min_by(|a, b| am_stand(a).cmp(&am_stand(b)).then(b.neuling(tag).cmp(&a.neuling(tag))).then(wohnt(a).total_cmp(&wohnt(b)))).map(|m| m.id);
            if let Some(m) = wer.and_then(|w| self.leute.iter_mut().find(|m| m.id == w)) {
                m.arbeit = Some(id);
                // Whoever has just grown up begins as an apprentice.
                if m.neuling(tag)
                    && let Some(b) = self.bau_mut(id).filter(|b| b.lehre.is_none() && b.art != Wachturm)
                {
                    b.lehre = wer.map(|w| (w, tag));
                }
            }
        }
        // No thalers, no work; and fewer places in one part than in the other.
        if let Some((id, soll)) = self.kirche().map(|b| (b.id, b.stellen())) {
            let zuviel = self.haende(id).saturating_sub(soll);
            for m in self.leute.iter_mut().filter(|m| m.arbeit == Some(id)).take(zuviel) {
                (m.arbeit, m.fest) = (None, false);
            }
        }
        // A closed workplace lets its people go.
        let zu: Vec<u32> = self.bauten.iter().filter(|b| b.betrieb == Betrieb::Steht || b.abriss()).map(|b| b.id).collect();
        for m in &mut self.leute {
            if m.arbeit.is_some_and(|a| zu.contains(&a)) {
                (m.arbeit, m.fest) = (None, false);
            }
        }
    }
}
