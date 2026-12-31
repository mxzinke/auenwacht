//! Plays the little stories of klein.rs: who has one, where they meet, and what everybody does after the answer.
use crate::bauen::Art::*;
use crate::klein::{AB, KLEIN, Klein, Mit, Nach, S, STUMM, Wer as Rolle, Wo};
use crate::leute::{Haltung, Mensch, Tun, Wer, Wirkung};
use crate::vorfall::{Sache, Stand, Vorfall};
use crate::wunsch::Rang;
use crate::{Ort, TAG, Ware, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// A story that has been told: in which words, how it was answered, and who was in it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Akte {
    pub nr: u8,
    pub fassung: u8,
    pub wahl: u8,
    pub tag: u32,
    pub mensch: u32,
    pub zweiter: Option<u32>,
    /// So often it had been told before.
    #[serde(default)]
    pub mal: u8,
}
/// Wording and count in one number, as the messages carry it.
pub const MAL: u8 = 16;
/// Still open.
const OFFEN: u8 = 254;
/// So many days until the same words may be heard again: a year.
const WORTE: u32 = 16;
/// And until one of the little ones happens a second time.
const NOCHMAL: u32 = 2 * WORTE;

fn tu(h: Haltung, t: f32) -> Tun {
    Tun::Tu(h, t, Wirkung::Nichts)
}
pub(crate) fn zwischen(h: f32, (a, b): (f32, f32)) -> bool {
    if a < b { (a..b).contains(&h) } else { h >= a || h < b }
}
impl Welt {
    /// What has been told so far, the oldest first.
    pub fn chronik(&self) -> &[Akte] {
        &self.chronik
    }
    /// For trying out: this has been told already.
    pub fn erinnere(&mut self, akten: impl IntoIterator<Item = Akte>) {
        self.chronik.extend(akten);
    }
    pub(crate) fn akte(&self, nr: u8) -> Option<&Akte> {
        self.chronik.iter().rev().find(|a| a.nr == nr)
    }
    pub(crate) fn verzeichne(&mut self, v: &Vorfall) {
        self.chronik.push(Akte { nr: v.was.nummer(), fassung: v.fassung, wahl: OFFEN, tag: self.tag(), mensch: v.mensch, zweiter: v.zweiter, mal: v.mal });
        if self.chronik.len() > 400 {
            // The early ones have consequences; only what is long over goes.
            self.chronik.remove(0);
        }
    }
    pub(crate) fn gewaehlt(&mut self, was: Sache, k: u8) {
        if let Some(a) = self.chronik.iter_mut().rev().find(|a| a.nr == was.nummer()) {
            a.wahl = k;
        }
    }
    /// The words of this story nobody has heard for a year.
    pub(crate) fn fassungen(&self, was: Sache) -> Vec<u8> {
        let nr = was.nummer();
        let tag = self.tag();
        let abgewiesen = self.akte(nr).is_some_and(|a| a.wahl != 0);
        let frei = |f: &u8| match was {
            // In a town that has heard everything the goat gets out again. What follows from something happens once.
            // Every winter asks again.
            Sache::Klein(k) if KLEIN[k as usize].frage.is_some() => true,
            Sache::Klein(k) if self.rang >= Rang::Marktflecken && KLEIN[k as usize].nach.is_none() => self.akte(nr).is_none_or(|a| a.tag + NOCHMAL <= tag),
            // The cock is soup, or lives with the steward: that quarrel is over for good.
            Sache::Hahn | Sache::Klein(_) => self.akte(nr).is_none(),
            // Whoever lives here does not knock; whoever was sent away tries once more.
            Sache::Fremder(crate::vorfall::Fremd::Soldat) if *f > 0 && !abgewiesen => false,
            _ => !self.chronik.iter().any(|a| a.nr == nr && a.fassung == *f && a.tag + WORTE > tag),
        };
        (0..was.fassungen()).filter(|&f| self.passt_zu(was.natur(f), &[])).filter(frei).collect()
    }
    /// How often these words have been heard, or how often this one has had the same thing happen. A small village
    /// has too much to do to count, and what comes round every week is no news.
    pub(crate) fn schon_mal(&self, v: &Vorfall) -> u8 {
        if self.rang < Rang::Marktflecken || matches!(v.was, Sache::Morgenplan | Sache::Nachtwache | Sache::Einkauf | Sache::Herold) {
            return 0;
        }
        let nr = v.was.nummer();
        let mal = |f: &dyn Fn(&Akte) -> bool| self.chronik.iter().filter(|a| a.nr == nr && f(a)).count();
        mal(&|a| a.fassung == v.fassung).max(mal(&|a| a.mensch == v.mensch)).min(MAL as usize - 1) as u8
    }
    fn klein_passt(&self, k: u8) -> bool {
        let x = &KLEIN[k as usize];
        zwischen(self.stunde(), x.zeit) && x.jahr[self.jahreszeit() as usize] && self.passt_zu(x.natur, x.dinge) && (!x.regen || self.nass > 0.5)
    }
    /// Whether the hour, the season and what happened before allow this one.
    pub(crate) fn klein_moeglich(&self, k: u8) -> bool {
        let x = &KLEIN[k as usize];
        self.klein_passt(k)
            && (!x.stadt || self.rang >= Rang::Stadt)
            && x.nach.is_none_or(|n| self.akte(n.0).is_some_and(|a| n.1.contains(&a.wahl) && a.tag < self.tag()))
            && x.frage.is_none_or(|f| self.frage_moeglich(f))
    }
    /// Every small story and every wording of the great ones that this hour, this season and the weather allow.
    pub fn jetzt_erzaehlbar(&self) -> Vec<(Sache, u8)> {
        use crate::vorfall::Fremd::*;
        let gross = [
            Sache::Verlaufen,
            Sache::Fund,
            Sache::Wette,
            Sache::Nachbar,
            Sache::Hochzeit,
            Sache::Nickerchen,
            Sache::Schlafwandler,
            Sache::Nachtsuche,
            Sache::Einkauf,
            Sache::Lagerfeuer,
            Sache::Morgenplan,
            Sache::Nachtwache,
            Sache::Zecher,
            Sache::Raschelt,
            Sache::Fruehauf,
            Sache::Hahn,
        ];
        let gross = gross.into_iter().chain([Spielmann, Bader, Soldat, Pilger, Gauner].map(Sache::Fremder));
        let klein = (0..KLEIN.len() as u8).filter(|&k| self.klein_passt(k)).map(|k| (Sache::Klein(k), 0));
        gross.flat_map(|s| (0..s.fassungen()).map(move |f| (s, f))).filter(|(s, f)| self.passt_zu(s.natur(*f), &[])).chain(klein).collect()
    }
    /// For looking at one: what this story follows from has happened yesterday.
    pub fn vorgeschichte(&mut self, k: u8) {
        let Some(Nach(nr, wahl)) = KLEIN[k as usize].nach else { return };
        let gross: Vec<_> =
            self.dorf().filter(|m| m.tauglich() && Self::rufbar(m) && !m.krank() && !m.buendel && !self.ist_wache(m) && !self.am_tor(m)).map(|m| (m.id, m.haushalt)).collect();
        let paar = gross.iter().find_map(|a| gross.iter().find(|b| b.0 != a.0 && b.1 == a.1).map(|b| (a.0, b.0)));
        if let Some((a, b)) = paar.filter(|_| self.akte(nr).is_none_or(|a| !wahl.contains(&a.wahl))) {
            self.chronik.push(Akte { nr, fassung: 0, wahl: wahl[0], tag: self.tag().saturating_sub(1), mensch: a, zweiter: Some(b), mal: 0 });
        }
    }
    pub(crate) fn klein_besetze(&mut self, k: u8, los: usize, leer: impl Fn(&Mensch, Ort) -> Vorfall) -> Option<Vorfall> {
        let x = KLEIN[k as usize];
        if x.wer == Rolle::Wanderer {
            return self.wanderer(leer);
        }
        let schuldner = if x.frage == Some(crate::klein::Frage::Steuer) { Some((self.schuldner()?.id, None)) } else { None };
        let (a, z) = schuldner.or_else(|| self.rollen(x.wer, x.mit, x.nach.map(|n| n.0), los))?;
        let (ort, _) = self.wohin(a, z, self.wer(z.unwrap_or(a))?.ort, x.wo)?;
        // Nobody walks half an hour to say one sentence.
        if abstand(ort, self.wer(a)?.ort) > 90. {
            return None;
        }
        // Where the way really ends: before some doors stands a barrel.
        let ort = self.karte.suche(self.wer(a)?.ort, ort)?.last().copied().unwrap_or(ort);
        // No story about a scarecrow where none stands.
        if x.dinge.iter().any(|d| matches!(d.platz, crate::requisit::Platz::Scheuche(_))) && self.scheuche(ort).is_none_or(|s| abstand(s, ort) > 12.) {
            return None;
        }
        let mut v = leer(self.wer(a)?, ort);
        v.zweiter = z;
        v.bis = self.zeit + 0.12 * TAG as f64;
        if let Some(z) = z {
            self.rufe(z, vec![]);
        }
        self.rufe(a, vec![]).then_some(v)
    }
    /// Who has the story, and who is in it with them.
    pub(crate) fn rollen(&self, wer: Rolle, mit: Mit, nach: Option<u8>, los: usize) -> Option<(u32, Option<u32>)> {
        let szene = |id: u32| self.szene.as_ref().is_some_and(|s| s.mensch == id || s.zweiter == Some(id));
        let kann = |m: &Mensch| {
            Self::rufbar(m)
                && !m.krank()
                && !szene(m.id)
                && !self.am_tor(m)
                && !m.buendel
                && self.haushalt(m.haushalt).is_none_or(|h| !h.koffer())
                && self.feier.as_ref().is_none_or(|f| f.paar.is_none_or(|p| p.0 != m.id && p.1 != m.id))
        };
        let gross = |m: &Mensch| kann(m) && m.tauglich() && !self.ist_wache(m);
        let akte = nach.and_then(|n| self.akte(n));
        // Not the same face every time.
        let eben: Vec<u32> = self.chronik.iter().rev().take(5).map(|a| a.mensch).collect();
        let art = |m: &Mensch| m.arbeit.and_then(|a| self.bau(a)).filter(|b| b.fertig()).map(|b| b.art);
        let mut v: Vec<&Mensch> = self
            .dorf()
            .filter(|m| match wer {
                Rolle::Alle => gross(m),
                Rolle::Mann => gross(m) && m.wer == Wer::Mann,
                // The faces with a beard, see BART in tracht.py.
                Rolle::Baertig => gross(m) && m.wer == Wer::Mann && matches!(m.gesicht % 8, 0 | 3 | 4 | 7),
                Rolle::Frau => gross(m) && m.wer == Wer::Frau,
                Rolle::Kind => kann(m) && m.wer == Wer::Kind,
                Rolle::In(Wachturm) => kann(m) && self.ist_wache(m),
                Rolle::In(a) => gross(m) && art(m) == Some(a),
                Rolle::Wieder => kann(m) && akte.is_some_and(|a| a.mensch == m.id),
                Rolle::Wanderer => false,
                Rolle::Anderer => kann(m) && akte.is_some_and(|a| a.zweiter == Some(m.id)),
            })
            .collect();
        // While the village grows every hand at work counts.
        let jung = self.tag() < 12 && self.arbeitszeit();
        v.sort_by_key(|m| (jung && m.arbeit.is_some(), eben.contains(&m.id), m.haltung == Haltung::Liegen, (m.id as usize ^ los).wrapping_mul(2654435761) >> 7 & 1023));
        let nah = |m: &Mensch, x: &Mensch| abstand(m.ort, x.ort);
        v.into_iter().take(6).find_map(|m| {
            let andere = self.dorf().filter(|x| x.id != m.id && gross(x));
            let z = match mit {
                Mit::Keiner => return Some((m.id, None)),
                Mit::Haus => andere.filter(|x| x.haushalt == m.haushalt).min_by(|a, b| nah(m, a).total_cmp(&nah(m, b))),
                Mit::Nachbar => {
                    andere.filter(|x| x.haushalt != m.haushalt && self.haushalt(x.haushalt).is_some_and(|h| h.haus.is_some())).min_by(|a, b| nah(m, a).total_cmp(&nah(m, b)))
                }
                // Of the same trade, else somebody one meets at the well.
                Mit::Kollege => andere.min_by(|a, b| (a.arbeit != m.arbeit, nah(m, a)).partial_cmp(&(b.arbeit != m.arbeit, nah(m, b))).unwrap()),
            }?;
            Some((m.id, Some(z.id)))
        })
    }
    /// Where that is for this one, and where one looks from there. The other one will be at `da`.
    pub(crate) fn wohin(&self, id: u32, anderer: Option<u32>, da: Ort, wo: Wo) -> Option<(Ort, Ort)> {
        let m = self.wer(id)?;
        let heim = |h: u32| self.bau(self.heim(h));
        let drueben = || {
            let andere = anderer.and_then(|a| self.wer(a)).map(|x| x.haushalt).filter(|&h| h != m.haushalt);
            andere.or_else(|| {
                let tuer = heim(m.haushalt)?.tuer();
                let v = self.haushalte.iter().filter(|h| h.id != m.haushalt && h.haus.is_some());
                v.min_by(|a, b| abstand(heim(a.id).map_or(tuer, |b| b.tuer()), tuer).total_cmp(&abstand(heim(b.id).map_or(tuer, |b| b.tuer()), tuer))).map(|h| h.id)
            })
        };
        let tuer = |h: u32| Some((self.vor_der_tuer(h), heim(h)?.ort));
        let beet = |h: u32| {
            let b = heim(h).filter(|b| b.hat_garten())?;
            let o = b.garten([0., 0.]);
            Some((self.im_freien(o, 0.7), b.garten([0., -2.])))
        };
        let haus = |b: &crate::bauen::Bau| (self.im_freien(b.tuer(), 0.9), b.ort);
        let c = crate::hof::PLATZ;
        Some(match wo {
            Wo::Hier => (m.ort, [m.ort[0] + m.blick.sin(), m.ort[1] + m.blick.cos()]),
            Wo::Tuer => tuer(m.haushalt)?,
            Wo::Drueben => tuer(drueben()?)?,
            Wo::Beet => beet(m.haushalt)?,
            Wo::Beet2 => beet(drueben()?)?,
            Wo::Burg => (self.vor_der_burg(-0.56).0, self.beim_herrn()),
            Wo::Brunnen => {
                // In old villages somebody's garden may lie where it was.
                if self.bauten.iter().any(|b| b.id != self.bauten[0].id && (b.drin(c, 0.5) || b.im_garten(c, 0.3))) {
                    return None;
                }
                let w = (m.ort[0] - c[0]).atan2(m.ort[1] - c[1]);
                let ring = (0..8).map(|i| w + [0., 0.8, -0.8, 1.6, -1.6, 2.4, -2.4, 3.1][i]).map(|w| [c[0] + 1.53 * w.sin(), c[1] + 1.53 * w.cos()]);
                (ring.clone().find(|&o| self.frei_fuer(id, o)).or(ring.clone().next())?, c)
            }
            Wo::Arbeit => m.arbeit.and_then(|a| self.bau(a)).map(haus).or(tuer(m.haushalt))?,
            Wo::Lager => haus(self.bauten.iter().filter(|b| b.fertig() && b.art == Lager).min_by(|a, b| abstand(a.ort, m.ort).total_cmp(&abstand(b.ort, m.ort)))?),
            Wo::Taverne => self.bauten.iter().find(|b| b.art == Taverne && b.fertig()).map_or((self.im_freien([c[0] + 3.4, c[1] + 2.4], 1.), c), haus),
            Wo::Wald => {
                let baum = self.land.baeume.iter().filter(|b| b.reif() && self.bauten.iter().all(|h| abstand(h.ort, b.ort) > 11.));
                let b = baum.min_by(|a, b| abstand(a.ort, m.ort).total_cmp(&abstand(b.ort, m.ort)))?.ort;
                let d = abstand(b, m.ort).max(0.1);
                let o = [b[0] + (m.ort[0] - b[0]) / d * 1.7, b[1] + (m.ort[1] - b[1]) / d * 1.7];
                (self.karte.nah_ort(o)?, b)
            }
            Wo::Ufer => {
                // The landing stage of whoever fishes, else the next wet spot.
                let nass = |o: &Ort| self.land.nass(*o);
                let von = self
                    .bauten
                    .iter()
                    .filter(|b| b.fertig() && b.art == Fischer)
                    .map(|b| b.tuer())
                    .min_by(|a, b| abstand(*a, m.ort).total_cmp(&abstand(*b, m.ort)))
                    .unwrap_or(m.ort);
                let ring = (0..900).map(|i| [von[0] + (i as f32).sqrt() * 2.4 * (i as f32 * 2.399).sin(), von[1] + (i as f32).sqrt() * 2.4 * (i as f32 * 2.399).cos()]);
                let w = ring.clone().find(nass)?;
                (ring.filter(|o| self.karte.gut(*o) && !nass(o)).take(400).min_by(|a, b| abstand(*a, w).total_cmp(&abstand(*b, w)))?, w)
            }
            Wo::Ihm => (self.gegenueber(da, m.ort), da),
            Wo::Zu(i) => {
                let nr = self.vorfall.as_ref().filter(|v| v.mensch == id || v.zweiter == Some(id)).map(|v| v.id).or(self.szene.as_ref().map(|s| s.requisiten))?;
                self.wo_requisit(m, nr, i)?
            }
        })
    }
    /// Turns the steps into a plan. Also tells where the last of it is done: the way home afterwards does not count.
    pub(crate) fn schritte(&self, wer: u32, anderer: Option<u32>, da: Ort, plan: &[S], id: u32) -> (Vec<Tun>, Ort) {
        let mut p: Vec<Tun> = vec![];
        let Some(m) = self.wer(wer) else { return (p, da) };
        let mut hier = m.ort;
        let mut zuletzt = Wo::Hier;
        let mut tat = None;
        // The things of a scene go by their own number.
        let nr = if id == 0 { self.szene.as_ref().map_or(0, |s| s.requisiten) } else { id };
        let ende = self.vorfall.as_ref().map_or(0, |v| v.zahl);
        // Something happens at the end of the last posture.
        let haenge = |p: &mut Vec<Tun>, w: Wirkung| match p.last_mut() {
            Some(Tun::Tu(_, _, x)) if *x == Wirkung::Nichts => *x = w,
            _ => p.push(Tun::Tu(Haltung::Stehen, 0.3, w)),
        };
        if anderer.is_some() && abstand(hier, da) < 4. && matches!(plan.first(), Some(S::Tu(..))) {
            p.push(Tun::Schau(da));
        }
        for s in plan {
            if !matches!(s, S::Geh(_) | S::Renn(_) | S::Schau(_) | S::Aus) {
                tat = Some(hier);
            }
            match *s {
                S::Geh(wo) | S::Renn(wo) => {
                    if let Some((o, hin)) = self.wohin(wer, anderer, da, wo) {
                        p.extend([if matches!(s, S::Renn(_)) { Tun::Renn(o) } else { Tun::Geh(o) }, Tun::Schau(hin)]);
                        (hier, zuletzt) = (o, wo);
                    }
                }
                S::Schau(wo) => p.extend(self.wohin(wer, anderer, da, wo).map(|x| Tun::Schau(x.1))),
                S::Tu(Haltung::Klopfen, t) => {
                    let h = if zuletzt == Wo::Drueben { anderer.and_then(|a| self.wer(a)).map(|x| x.haushalt).filter(|&h| h != m.haushalt) } else { Some(m.haushalt) };
                    if let Some(b) = h.and_then(|h| self.bau(self.heim(h))).filter(|b| b.art == Wohnhaus && matches!(zuletzt, Wo::Drueben | Wo::Tuer)) {
                        let [vor, blatt] = b.klopfplatz();
                        p.extend([Tun::Geh(vor), Tun::Schau(blatt)]);
                    }
                    p.push(tu(Haltung::Klopfen, t));
                }
                S::Tu(h, t) => p.push(tu(h, t)),
                S::Eimer => {
                    // Every house has a rain barrel.
                    let b = self.haus_nahe(da).unwrap_or(&self.bauten[0]);
                    p.extend([Tun::Geh(b.tuer()), Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(b.id)), Tun::Tu(Haltung::Stehen, 2.5, Wirkung::Eimer(true))]);
                }
                // The empty bucket goes home in the hand.
                S::Guss => {
                    let nass = anderer.map_or(Wirkung::Nichts, |a| Wirkung::Nass(a));
                    p.extend([Tun::Schau(da), Tun::Tu(Haltung::Giessen, 1.35, nass), tu(Haltung::Giessen, 2.25)]);
                }
                S::Umarme => haenge(&mut p, anderer.map_or(Wirkung::Nichts, Wirkung::Arme)),
                S::Aus => haenge(&mut p, Wirkung::Aus(id)),
                S::Alle(h, t) => haenge(&mut p, Wirkung::Alle(h, t)),
                S::D(i, akt) => haenge(&mut p, Wirkung::Requisit(nr, i, akt)),
                S::Nur(e, i, akt) if e as u16 == ende => haenge(&mut p, Wirkung::Requisit(nr, i, akt)),
                S::Nur(..) => {}
                S::Hol(wo, i) | S::Bring(wo, i) => {
                    let b = crate::requisit::haus_dort(self, m, anderer, wo);
                    let Some(b) = self.bau(b) else { continue };
                    p.extend([
                        Tun::Geh(b.tuer()),
                        Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(b.id)),
                        Tun::Tu(Haltung::Stehen, 1.5, Wirkung::Requisit(nr, i, if matches!(s, S::Hol(..)) { crate::requisit::Akt::Nimm } else { crate::requisit::Akt::Fort })),
                    ]);
                    (hier, zuletzt) = (b.tuer(), wo);
                }
            }
        }
        (p, tat.unwrap_or(hier))
    }
    /// Both begin at once: first the one it is about, then the other, who knows where the first will be.
    pub(crate) fn beide(&mut self, a: u32, z: Option<u32>, sa: &[S], sz: &[S], id: u32) {
        let ort = |w: &Welt, x: Option<u32>| x.and_then(|x| w.wer(x)).map(|m| m.ort);
        let Some(oa) = ort(self, Some(a)) else { return };
        let oz = ort(self, z).unwrap_or(oa);
        let (mut pa, da) = self.schritte(a, z, oz, sa, id);
        if let Some(z) = z {
            let (mut pz, _) = self.schritte(z, Some(a), da, sz, id);
            if id == 0 {
                // A scene of the night begins once both are there: one waits for the other.
                // Whoever has to fetch the bucket from the house first counts the way home, wherever they are now.
                let eimer = sz.iter().any(|s| matches!(s, S::Eimer));
                let weg = |p: &[Tun], ab: Ort| {
                    let erste = p.iter().skip_while(|t| eimer && matches!(t, Tun::Tu(..))).take_while(|t| !matches!(t, Tun::Tu(..)));
                    let ziel = erste.filter_map(|t| if let Tun::Geh(o) | Tun::Renn(o) = t { Some(*o) } else { None }).last();
                    ziel.map_or(0., |o| self.karte.suche(ab, o).map_or(0., |w| w.iter().fold((0., ab), |(l, v), &n| (l + abstand(v, n), n)).0) / 1.25)
                };
                let (wa, wz) = (weg(&pa, oa), weg(&pz, oz));
                let erst = |p: &[Tun]| p.iter().position(|t| matches!(t, Tun::Tu(..))).unwrap_or(p.len());
                if wa > wz + 1. {
                    pz.insert(erst(&pz), tu(Haltung::Stehen, wa - wz));
                } else if wz > wa + 1. && (eimer || matches!(sz.first(), Some(S::Geh(Wo::Ihm)))) {
                    pa.insert(erst(&pa), tu(Haltung::Stehen, wz - wa));
                }
            }
            self.rufe(z, pz);
            if sz.iter().any(|s| matches!(s, S::Eimer))
                && let Some(m) = self.leute.iter_mut().find(|m| m.id == z)
            {
                m.zum_giessen(true);
            }
        }
        self.rufe(a, pa);
    }
    /// A bucket of water has come down on this one.
    pub(crate) fn nass_gemacht(&mut self, id: u32) {
        self.rufe(id, vec![tu(Haltung::Aufschrecken, 1.2), tu(Haltung::Frieren, 8.)]);
    }
    /// Whoever is near by and has a hand free laughs, or stares.
    pub(crate) fn alle_nahen(&mut self, m: &Mensch, h: Haltung, t: f32) {
        let ids: Vec<u32> = self
            .dorf()
            .filter(|x| {
                x.id != m.id
                    && x.drin.is_none()
                    && Self::rufbar(x)
                    && !self.ist_wache(x)
                    && abstand(x.ort, m.ort) < 13.
                    && !matches!(x.haltung, Haltung::Liegen | Haltung::Nickerchen)
            })
            .filter(|x| x.plan().iter().all(|t| matches!(t, Tun::Geh(_) | Tun::Schau(_) | Tun::Tu(_, _, Wirkung::Nichts | Wirkung::Pause))))
            .map(|x| x.id)
            .take(6)
            .collect();
        for id in ids {
            self.rufe(id, vec![Tun::Schau(m.ort), tu(h, t)]);
        }
    }
    /// One goes up to the other, and both arms go round.
    pub(crate) fn arme(&mut self, m: &mut Mensch, id: u32) {
        let Some(b) = self.wer(id).filter(|x| x.drin.is_none() && abstand(x.ort, m.ort) < 4.).map(|x| x.ort) else { return };
        let d = abstand(m.ort, b).max(0.01);
        let nah = 0.53;
        let z = [b[0] + (m.ort[0] - b[0]) / d * nah, b[1] + (m.ort[1] - b[1]) / d * nah];
        // The last step into two arms is a slow one.
        if self.rufe(id, vec![Tun::Schau(m.ort), tu(Haltung::Winken, 2.45), tu(Haltung::Stehen, 9.)]) {
            for t in [Tun::Tu(Haltung::Stehen, 0.1, Wirkung::Umarme(id)), Tun::Geh(z), Tun::Schau(b)] {
                m.einschieben(1.min(m.plan().len()), t);
            }
        }
    }
    // The story itself

    pub(crate) fn klein_sekunde(&mut self, v: &Vorfall) {
        // The story is where its teller has come to a stop, even if the spot itself was taken.
        let steht = self
            .wer(v.mensch)
            .filter(|m| m.drin.is_none() && !matches!(m.haltung, Haltung::Gehen | Haltung::Rennen) && !m.plan().is_empty() && !m.plan().iter().any(|t| matches!(t, Tun::Geh(_))));
        if v.stand == Stand::Kommt
            && let Some(o) = steht.map(|m| m.ort).filter(|o| (0.7..6.).contains(&abstand(*o, v.ort)))
            && let Some(x) = &mut self.vorfall
        {
            x.ort = o;
        }
        let vorbei = self.zeit > v.bis;
        let da = |id: u32, weit: f32| self.wer(id).is_some_and(|m| m.drin.is_none() && abstand(m.ort, v.ort) < weit);
        let kommt = |id: u32| self.wer(id).is_some_and(|m| matches!(m.plan().front(), Some(Tun::Geh(o)) if abstand(*o, v.ort) < 3.2));
        // No room any closer: whoever has stopped and does not come nearer listens from there.
        let wartet = |id: u32| {
            self.wer(id).is_some_and(|m| m.seit > 1. && matches!(m.plan().front(), Some(Tun::Tu(..))) && !m.plan().iter().any(|t| matches!(t, Tun::Geh(_) | Tun::Renn(_))))
        };
        match v.stand {
            Stand::Kommt if da(v.mensch, 1.7) && v.zweiter.is_none_or(|z| da(z, 3.2) || da(z, 6.) && wartet(z)) && self.requisiten_da(v) => self.oeffentlich(),
            // Who is already walking there still arrives, the village may have grown.
            Stand::Kommt if vorbei && self.zeit < v.bis + (TAG / 12.) as f64 && [Some(v.mensch), v.zweiter].into_iter().flatten().any(kommt) => {}
            Stand::Kommt if vorbei => self.ende(),
            Stand::Offen if vorbei => self.stumm(v),
            // Something came between: it still ends somehow.
            Stand::Laeuft if vorbei => self.klein_aus(None, v.id),
            _ => {}
        }
    }
    pub(crate) fn klein_plan(&mut self, v: &Vorfall, m: &mut Mensch, p: &mut VecDeque<Tun>) -> bool {
        let Sache::Klein(k) = v.was else { return false };
        let erster = v.mensch == m.id;
        if v.stand == Stand::Laeuft {
            // Done with it; the other one may still be at it.
            if !erster || self.nacht() {
                return false;
            }
            p.push_back(tu(Haltung::Stehen, 2.));
            return true;
        }
        let x = &KLEIN[k as usize];
        if erster
            && let Some(tun) = self
                .aufbau(v, m)
                .filter(|t| matches!(t[0], Tun::Geh(_)) && !matches!(t.last(), Some(Tun::Tu(Haltung::Ablegen, ..))) || m.drin.is_none() && abstand(m.ort, v.ort) < 1.8)
        {
            p.extend(tun);
            return true;
        }
        let andere = if erster { v.zweiter } else { Some(v.mensch) };
        let platz = if erster { v.ort } else { self.gegenueber(v.ort, m.ort) };
        if m.drin.is_some() || abstand(m.ort, if erster { platz } else { v.ort }) > if erster { 0.7 } else { 1.7 } {
            p.push_back(Tun::Geh(platz));
        }
        let zu = andere.and_then(|a| self.wer(a)).filter(|a| a.drin.is_none() && abstand(a.ort, v.ort) < 3.2).map(|a| a.ort);
        // What it is about lies behind them, in front stands whoever listens.
        let ding = self.blickfang(v.id).or(self.wohin(v.mensch, v.zweiter, v.ort, x.wo).map(|x| x.1));
        let h = if erster {
            [x.tun[0], x.tun[1], x.tun[0], Haltung::Stehen][self.zufall.unter(4)]
        } else {
            x.dazu.unwrap_or([Haltung::Stehen, Haltung::Reden, Haltung::Zeigen, Haltung::Lachen][self.zufall.unter(4)])
        };
        let hin = if h == Haltung::Reden || !erster { zu.or(ding) } else { ding.or(zu) };
        p.extend(hin.filter(|o| abstand(*o, platz) > 0.2).map(Tun::Schau));
        if h == Haltung::Klopfen
            && erster
            && let Some(b) = self.haus_nahe(v.ort).filter(|b| b.art == Wohnhaus)
        {
            let [vor, blatt] = b.klopfplatz();
            *p = [Tun::Geh(vor), Tun::Schau(blatt)].into();
            // Up the steps: that is where the story is now.
            if let Some(v) = &mut self.vorfall {
                v.ort = vor;
            }
        }
        p.push_back(tu(h, dauer(h)));
        true
    }
    pub(crate) fn klein_antwort(&self, v: &Vorfall, k: u8) -> Option<&'static crate::klein::Antwort> {
        let Sache::Klein(n) = v.was else { return None };
        KLEIN[n as usize].antworten.get(k as usize)
    }
    pub(crate) fn klein_entscheide(&mut self, v: &Vorfall, k: u8) {
        let Some(a) = self.klein_antwort(v, k) else { return };
        self.bucht(crate::kasse::Posten::Dank, -a.taler);
        if let Some((w, n)) = a.ware {
            self.nimm_irgendwo(w, n);
        }
        if let Some(f) = Welt::winterfrage(v.was) {
            self.frage_entschieden(v, f, k);
        }
        let mut z = v.zweiter;
        if z.is_none() && !a.b.is_empty() {
            z = self.helfer(v.ort, &[v.mensch]).into_iter().find(|&id| self.wer(id).is_some_and(|m| abstand(m.ort, v.ort) < 70.));
        }
        // Whoever fetches something may have a long way home and back.
        let holt = a.a.iter().chain(a.b).any(|s| matches!(s, S::Hol(..)));
        let bis = self.spaeter(if holt { 240. } else { 110. });
        // How it ends is settled now: one sees it happen before one reads it.
        let wie = self.zufall.unter(a.aus.len()) as u16;
        if let Some(v) = &mut self.vorfall {
            v.zahl = wie;
            (v.stand, v.wahl, v.bis, v.zweiter) = (Stand::Laeuft, Some(k), bis, z);
        }
        for r in self.requisiten.iter_mut().filter(|r| r.nr == v.id) {
            // The first bets on the yellow one, the other on the red one.
            r.sieger = ((k == 1) != (wie == 1)) as u8;
        }
        // Without a helper the one whose story it is does it alone.
        if z.is_none() && !a.a.iter().any(|s| matches!(s, S::Aus)) {
            let allein: Vec<S> = a.a.iter().copied().chain([S::Aus]).collect();
            return self.beide(v.mensch, None, &allein, &[], v.id);
        }
        self.beide(v.mensch, z, a.a, a.b, v.id);
    }
    pub(crate) fn nimm_irgendwo(&mut self, w: Ware, mut n: u16) {
        for i in 0..self.bauten.len() {
            if n > 0 && self.bauten[i].fertig() && self.bauten[i].art.lager() {
                let k = self.uebrig(&self.bauten[i], w).min(n);
                self.bauten[i].entnehmen(w, k);
                self.verbrauche(w, k);
                n -= k;
            }
        }
    }
    /// It shows how it went. `m` is whoever just did the last bit, taken out of the village for that moment.
    pub(crate) fn klein_aus(&mut self, m: Option<&Mensch>, id: u32) {
        let Some(v) = self.vorfall.clone().filter(|v| v.id == id && v.stand == Stand::Laeuft) else { return };
        let Sache::Klein(n) = v.was else {
            // The older stories say for themselves how it ends.
            return self.tat(id, m);
        };
        let k = v.wahl.unwrap_or(0);
        let alle = KLEIN[n as usize].antworten;
        let a = &alle[k as usize];
        let welche = v.zahl as usize % a.aus.len();
        let wie = alle[..k as usize].iter().map(|a| a.aus.len()).sum::<usize>() + welche;
        let f = a.aus[welche];
        let haus = |w: &Welt, id: u32| m.filter(|m| m.id == id).map(|m| m.haushalt).or(w.wer(id).map(|m| m.haushalt));
        let (ha, hz) = (haus(self, v.mensch), v.zweiter.and_then(|z| haus(self, z)));
        for h in self.haushalte.iter().map(|h| h.id).collect::<Vec<_>>() {
            let wie = f.dorf + if Some(h) == ha { f.er } else { 0. } + if Some(h) == hz { f.sie } else { 0. };
            if v.wahl.is_some() { self.geholfen(h, wie) } else { self.danke(h, wie) }
        }
        self.bucht(crate::kasse::Posten::Dank, f.taler);
        let ort = m.filter(|m| m.id == v.mensch).or(self.wer(v.mensch)).map_or(v.ort, |m| m.ort);
        // What comes of it lies at their feet, and somebody carries it to the store.
        if let Some((w, n)) = f.ware {
            let wer = m.filter(|m| m.id == v.mensch).or(self.wer(v.mensch));
            let vorn = wer.and_then(|m| m.drin).and_then(|id| self.bau(id)).map_or(ort, |b| b.tuer());
            self.mache(w, n as u16);
            self.lege_dazu(vorn, w, n as u16);
        }
        let name = self.namen(&v, m);
        self.ausgang(v.was, name, wie as i32, ort);
    }
    /// Both names, for the words.
    pub(crate) fn namen(&self, v: &Vorfall, m: Option<&Mensch>) -> String {
        let z = v.zweiter.and_then(|z| m.filter(|m| m.id == z).or(self.wer(z))).map(|m| m.name.clone());
        z.map_or(v.name.clone(), |z| format!("{}|{z}", v.name))
    }
    /// No answer came: they see to it themselves, and that is an end too.
    pub(crate) fn stumm(&mut self, v: &Vorfall) {
        self.gewaehlt(v.was, STUMM);
        if !v.was.von_allein() {
            self.danke_mensch(v.mensch, -0.06);
        }
        let ort = self.wer(v.mensch).map_or(v.ort, |m| m.ort);
        let name = self.namen(v, None);
        let fremd = matches!(v.was, Sache::Fremder(_) | Sache::Nachbar | Sache::Tausch | Sache::Herold) || Welt::winterfrage(v.was) == Some(crate::klein::Frage::Quartier);
        self.ausgang(v.was, name, STUMM as i32, ort);
        let heim = self.wer(v.mensch).map(|m| self.vor_der_tuer(m.haushalt));
        let mut p = vec![tu(if fremd { Haltung::Verbeugen } else { Haltung::Strecken }, if fremd { 2.4 } else { 3.7 })];
        p.extend(heim.filter(|_| !fremd && self.nacht()).map(Tun::Geh));
        self.rufe(v.mensch, p);
        if let Some(z) = v.zweiter {
            self.rufe(z, vec![tu(Haltung::Winken, 2.45)]);
        }
    }
}
/// How long one gesture lasts while somebody waits for an answer.
pub(crate) fn dauer(h: Haltung) -> f32 {
    use Haltung::*;
    match h {
        Zeigen => 3.26,
        Rufen => 1.6,
        Lachen => 1.84,
        Verbeugen | Jubeln => 2.4,
        Winken => 2.45,
        Klopfen | Staunen => 2.5,
        Strecken => 3.7,
        Singen => 7.,
        OhrenZu => 5.,
        Jaeten => 5.,
        Fang => 2.,
        _ => 4.5,
    }
}
impl Klein {
    pub fn nummer(k: u8) -> u8 {
        AB + k
    }
}
