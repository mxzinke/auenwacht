//! What keeps a night from being empty: a fire with stories, plans for the morning, a singer nobody asked.
use crate::bauen::Art::{self, *};
use crate::leute::{Haltung, Mensch, Tun, Wer, Wirkung};
use crate::requisit::{Akt, Zutat, besetzung};
use crate::vorfall::{Sache, Stand, Vorfall};
use crate::wunsch::Rang;
use crate::{Ort, TAG, Ware, Ware::*, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// The fire on the green, as long as somebody tells a story.
#[derive(Clone, Serialize, Deserialize)]
pub struct Feuer {
    pub ort: Ort,
    pub gaeste: Vec<u32>,
}
/// What comes first tomorrow. Those concerned get up earlier.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Schwung {
    Holz,
    Essen,
    Bauen,
}
impl Schwung {
    pub const ALLE: [Schwung; 3] = [Schwung::Holz, Schwung::Essen, Schwung::Bauen];
    fn meint(self, art: Option<Art>) -> bool {
        match self {
            Schwung::Holz => matches!(art, Some(Holzfaeller | Saege | Foerster)),
            Schwung::Essen => matches!(art, Some(Fischer | Acker | Muehle | Backstube | Weide)),
            Schwung::Bauen => art.is_none(),
        }
    }
}
/// The logs around the fire: the way they lie from it, and how far.
pub const STAEMME: [f32; 3] = [0.5, 2.6, 4.7];
pub const STAMMKREIS: f32 = 2.1;
/// Where the one who tells stands, between two logs.
const ERZAEHLER: f32 = 3.65;
const SPAETER: f32 = 1.2;
const FRUEHER: f32 = 1.3;
/// The wording in which the one at the fire sings.
const SINGT: u8 = 2;
/// The one in which tomorrow is drawn on the ground.
const MALT: u8 = 4;
/// The one with a shoe at the window.
const SCHUH: u8 = 2;

impl Sache {
    /// The stories of this file.
    pub fn nachtleben(self) -> bool {
        matches!(self, Sache::Lagerfeuer | Sache::Morgenplan | Sache::Nachtwache | Sache::Zecher | Sache::Raschelt | Sache::Fruehauf | Sache::Hahn | Sache::Einkauf)
    }
    /// Stories of the dark, which have a count of their own.
    pub fn nachts(self) -> bool {
        self.nachtleben() && self != Sache::Einkauf || matches!(self, Sache::Schlafwandler | Sache::Nachtsuche)
    }
}
fn tu(h: Haltung, t: f32) -> Tun {
    Tun::Tu(h, t, Wirkung::Nichts)
}
/// So early the bakers are up: the bread has to be warm when the others wake.
pub const BACKZEIT: f32 = 4.;
/// So many families cannot sleep when somebody sings.
pub(crate) const NACHBARN: usize = 3;
impl Welt {
    /// How much earlier or later than usual somebody rises.
    pub(crate) fn weckzeit(&self, m: &Mensch) -> f32 {
        // In the evening the next morning counts.
        let tag = self.tag() + (self.stunde() > 12.) as u32;
        let mut t = 0.;
        if self.verschlafen.iter().any(|v| *v == (m.id, tag)) {
            t += SPAETER;
        }
        if self.schwung.is_some_and(|(s, wann)| wann == tag && s.meint(m.arbeit.and_then(|a| self.bau(a)).map(|b| b.art))) {
            t -= FRUEHER;
        }
        t
    }
    /// All hands build this morning.
    pub(crate) fn bauschwung(&self) -> bool {
        self.schwung == Some((Schwung::Bauen, self.tag())) && self.stunde() < 12.
    }
    pub(crate) fn nachtleben_arten(&self, h: f32) -> Vec<Sache> {
        let mut v = vec![];
        // On a day that has nothing more to tell the evening begins early, and the morning takes its time.
        let still = self.zu_still();
        let (abends, dunkel, frueh): (f32, f32, f32) = if still { (18.5, 19.6, 6.) } else { (19.6, 22.4, 4.9) };
        let mut wenn = |ja: bool, s: Sache| {
            if ja {
                v.push(s);
            }
        };
        wenn(
            // In the camp there is a fire already.
            !self.lagerplatz()
                && (19.6..21.2).contains(&h)
                && self.fest <= 0.
                && self.bestand(Brennholz) as usize > 4 + self.haushalte.len() * [0, 0, 3, 4][self.jahreszeit() as usize],
            Sache::Lagerfeuer,
        );
        wenn((abends..22.6).contains(&h) && self.dorf().any(|m| m.arbeit.is_some()), Sache::Morgenplan);
        // The afternoon before a dealer comes, when nothing else happens.
        wenn(still && (13. ..18.5).contains(&h) && !self.zettel().is_empty(), Sache::Einkauf);
        wenn((20. ..22.8).contains(&h) && self.rang >= Rang::Hofdorf && self.dorf().any(|m| self.ist_wache(m)), Sache::Nachtwache);
        wenn(!(1.5..dunkel.min(22.)).contains(&h) || self.fest > 0. && (17.7..19.6).contains(&h), Sache::Zecher);
        wenn(!(4.2..dunkel).contains(&h), Sache::Raschelt);
        wenn((2.4..frueh).contains(&h), Sache::Fruehauf);
        wenn((4.2..7.).contains(&h) && self.haushalte.iter().filter(|h| h.haus.is_some()).count() > 1, Sache::Hahn);
        v
    }
    /// Two things worth asking for that come on tomorrow's wagons: what breaks, and what is eaten.
    pub fn zettel(&self) -> Vec<(Ware, u16)> {
        let morgen = self.tag() + 1;
        if !self.haendlertag(morgen) {
            return vec![];
        }
        let gaeste = self.gaeste(morgen);
        let kommt = |w: Ware| gaeste.iter().any(|g| g.bringt().iter().any(|b| b.0 == w)) && self.bestellt[w as usize] == 0;
        [&[(Werkzeug, 2), (Eisen, 4), (Salz, 4)][..], &[(Kohl, 6), (Korn, 6)][..]].into_iter().filter_map(|v| v.iter().copied().find(|x| kommt(x.0))).collect()
    }
    fn nachtfeuer(&self) -> Option<Ort> {
        let c = crate::hof::PLATZ;
        (0..60).find_map(|i| {
            let (s, k) = (i as f32 * 2.399).sin_cos();
            let r = 7. + i as f32 * 0.16;
            let o = [c[0] + r * s, c[1] + r * k];
            let rund = |l: f32| (0..8).all(|j| self.karte.frei([o[0] + l * (j as f32 * 0.785).sin(), o[1] + l * (j as f32 * 0.785).cos()]));
            let weit = self.bauten.iter().all(|b| b.art == Weg || !b.drin(o, 3.4)) && self.land.baeume.iter().all(|b| abstand(b.ort, o) > 3.2);
            (self.karte.frei(o) && rund(1.3) && rund(2.8) && weit && !self.land.nass(o)).then_some(o)
        })
    }
    /// Who has the story, and where.
    pub(crate) fn nachtleben_besetze(&mut self, was: Sache, los: usize, frei: Vec<u32>, leer: impl Fn(&Mensch, Ort) -> Vorfall) -> Option<Vorfall> {
        let wach: Vec<u32> = frei.iter().copied().filter(|&id| self.wer(id).is_some_and(|m| m.haltung != Haltung::Liegen)).collect();
        // Rather somebody who is still up.
        let von = |v: &[u32]| v.get(los % v.len().max(1)).copied();
        let m = self.wer(match was {
            Sache::Nachtwache => self.dorf().filter(|m| self.ist_wache(m) && m.tauglich() && !m.krank).map(|m| m.id).next()?,
            Sache::Fruehauf => {
                let v: Vec<u32> = frei
                    .iter()
                    .copied()
                    .filter(|&id| {
                        let b = self.wer(id).and_then(|m| m.arbeit).and_then(|a| self.bau(a));
                        b.is_some_and(|b| matches!(b.art, Holzfaeller | Saege | Fischer | Steinbruch | Muehle | Backstube | Schmiede) && self.hindernis(b).is_none())
                    })
                    .collect();
                von(&v)?
            }
            Sache::Zecher => {
                let v: Vec<u32> = frei.iter().copied().filter(|&id| self.wer(id).is_some_and(|m| m.wer == Wer::Mann)).collect();
                von(&v)?
            }
            // Whoever has it far to the wood never lights it before bedtime, and nobody crosses half the valley for a word.
            Sache::Lagerfeuer | Sache::Morgenplan | Sache::Einkauf | Sache::Hahn => {
                let mut v = if wach.is_empty() { frei } else { wach };
                let tueren: Vec<(u32, Ort)> = self.haushalte.iter().filter_map(|h| Some((h.id, self.bau(h.haus?)?.tuer()))).collect();
                let weg = |id: &u32| {
                    let Some(m) = self.wer(*id) else { return f32::MAX };
                    match was {
                        Sache::Hahn => tueren.iter().filter(|t| t.0 != m.haushalt).map(|t| abstand(t.1, m.ort)).fold(f32::MAX, f32::min),
                        _ => abstand(m.ort, crate::hof::PLATZ),
                    }
                };
                v.sort_by(|a, b| weg(a).total_cmp(&weg(b)));
                v.truncate(4);
                von(&v)?
            }
            _ => von(&wach).or(von(&frei))?,
        })?;
        let c = crate::hof::PLATZ;
        let vor_burg = |x: f32| {
            let b = &self.bauten[0];
            // Somebody may have built his house there.
            self.im_freien(b.welt([x, b.art.plan().mass[1] / 2. + 4.4]), 0.9)
        };
        let mut v = match was {
            Sache::Lagerfeuer => leer(m, self.nachtfeuer()?),
            Sache::Morgenplan | Sache::Einkauf => leer(m, vor_burg(-1.8)),
            Sache::Nachtwache => leer(m, vor_burg(1.8)),
            Sache::Zecher => leer(m, self.bauten.iter().find(|b| b.art == Taverne && b.fertig()).map_or([c[0] + 2.4, c[1] + 2.4], |b| b.tuer())),
            Sache::Raschelt => {
                // Where there is most to gnaw on.
                let b = self.bauten.iter().filter(|b| b.fertig() && b.art.lager()).max_by_key(|b| b.lager.essen())?;
                leer(m, b.tuer())
            }
            Sache::Hahn => {
                // At the door of the nearest neighbour.
                let da = m.ort;
                let (nah, tuer) = self
                    .haushalte
                    .iter()
                    .filter(|h| h.id != m.haushalt)
                    .filter_map(|h| Some((h.id, self.bau(h.haus?)?.tuer())))
                    .min_by(|a, b| abstand(a.1, da).total_cmp(&abstand(b.1, da)))?;
                let mut v = leer(m, tuer);
                v.zweiter = self.dorf().find(|x| x.haushalt == nah && x.tauglich()).map(|x| x.id);
                v
            }
            _ => leer(m, self.bau(m.arbeit?)?.tuer()),
        };
        if was == Sache::Lagerfeuer {
            v.ware = Some((Brennholz, 1));
        }
        v.bis = self.zeit + 0.1 * TAG as f64;
        Some(v)
    }
    fn nah_dran(&self, v: &Vorfall) -> bool {
        // Whoever has something to show stands beside it.
        let fern = self.totenstill() && besetzung(v.was, v.fassung).iter().all(|a| a.spaeter);
        self.wer(v.mensch).is_some_and(|m| {
            // Some doors are blocked: then as close as the way goes.
            let steht = m.pfad.is_empty() && m.haltung != Haltung::Gehen;
            m.drin.is_none()
                && abstand(m.ort, self.treffpunkt(v, m))
                    < if fern {
                        40.
                    } else if steht {
                        6.
                    } else {
                        2.6
                    }
        })
    }
    /// Where the one who tells it waits for an answer.
    fn treffpunkt(&self, v: &Vorfall, m: &Mensch) -> Ort {
        match v.was {
            Sache::Hahn => self.wer(v.zweiter.unwrap_or(0)).map_or(v.ort, |x| self.vor_der_tuer(x.haushalt)),
            Sache::Raschelt | Sache::Fruehauf => self.vor_der_tuer(m.haushalt),
            _ => v.ort,
        }
    }
    /// Every second: comes, waits, goes on.
    pub(crate) fn nachtleben_sekunde(&mut self, v: &Vorfall) {
        let vorbei = self.zeit > v.bis;
        match (v.was, v.stand) {
            (Sache::Lagerfeuer, Stand::Kommt) if v.gebracht > 0 => {
                let tag = self.tag();
                // Neighbours first: from the far end of the village nobody arrives before bedtime.
                let mut g: Vec<(bool, u32, u32)> = self
                    .dorf()
                    .filter(|m| m.id != v.mensch && !m.krank && !self.ist_wache(m) && abstand(m.ort, v.ort) < 80.)
                    .map(|m| (abstand(m.ort, v.ort) > 35., (m.id ^ tag).wrapping_mul(2654435761) >> 7, m.id))
                    .collect();
                g.sort();
                self.feuer = Some(Feuer { ort: v.ort, gaeste: g.into_iter().take(9).map(|x| x.2).collect() });
                self.oeffentlich();
            }
            (Sache::Lagerfeuer, Stand::Kommt) if !vorbei => {}
            (_, Stand::Kommt) if self.nah_dran(v) && v.was != Sache::Lagerfeuer && (vorbei || self.requisiten_da(v)) => self.oeffentlich(),
            (Sache::Zecher, Stand::Laeuft) if vorbei => self.gesang_aus(v, 1),
            (Sache::Lagerfeuer, Stand::Laeuft) if vorbei => {
                let (name, ort) = (v.name.clone(), v.ort);
                self.ausgang(v.was, name, 1, ort);
            }
            // The morning came sooner than the ones who were sent.
            (Sache::Hahn, Stand::Laeuft) if vorbei => self.nachtleben_tat(v, None),
            (_, Stand::Offen) if vorbei => self.stumm(v),
            _ if vorbei => self.ende(),
            _ => {}
        }
    }
    pub(crate) fn nachtleben_entscheide(&mut self, v: &Vorfall, k: u8, mut laeuft: impl FnMut(&mut Welt, f32)) {
        let morgen = self.tag() + (self.stunde() > 12.) as u32;
        match (v.was, k) {
            (Sache::Lagerfeuer, 0) => {
                let bis = (23.6 - self.stunde()).clamp(1., 4.);
                laeuft(self, bis);
                if let Some(v) = &mut self.vorfall {
                    v.ware = Some((Brennholz, 2));
                }
                let gaeste = self.feuer.as_ref().map_or(vec![], |f| f.gaeste.clone());
                for &id in &gaeste {
                    self.danke_mensch(id, 0.12);
                    self.verschlafen.push((id, morgen));
                }
                // The one who tells it goes on; somebody who listens fetches the log.
                let da: Vec<u32> =
                    gaeste.into_iter().filter(|&id| self.wer(id).is_some_and(|m| m.tauglich() && Self::rufbar(m) && m.drin.is_none() && abstand(m.ort, v.ort) < 6.)).collect();
                if let Some((id, (s, von, _))) = da.last().copied().zip(self.quelle(v.ort, Brennholz, 1, None)) {
                    let mut p = VecDeque::new();
                    self.hole(&mut p, s, von, Brennholz, 1);
                    let w = 1.5f32;
                    p.extend([Tun::Geh([v.ort[0] + 1.2 * w.sin(), v.ort[1] + 1.2 * w.cos()]), Tun::Schau(v.ort), Tun::Tu(Haltung::Ablegen, 1.2, Wirkung::Uebergabe(v.id, 1))]);
                    self.rufe(id, p.into());
                }
                if v.fassung == SINGT {
                    // Nobody stays on his log for this.
                    for (i, &id) in da.iter().rev().skip(1).enumerate() {
                        self.rufe(id, vec![tu([Haltung::OhrenZu, Haltung::Tanzen, Haltung::Lachen][i % 3], 8.)]);
                    }
                    self.rufe(v.mensch, vec![tu(Haltung::Singen, 12.)]);
                }
            }
            (Sache::Lagerfeuer, _) => {
                let gaeste = self.feuer.as_ref().map_or(vec![], |f| f.gaeste.clone());
                self.ausgang(v.was, v.name.clone(), 0, v.ort);
                self.zu_bett(v.mensch, Haltung::Verbeugen);
                for id in gaeste {
                    if self.wer(id).is_some_and(|m| abstand(m.ort, v.ort) < 5.) {
                        self.zu_bett(id, Haltung::Strecken);
                    }
                }
            }
            (Sache::Morgenplan, _) => {
                self.schwung = Some((Schwung::ALLE[k as usize % 3], morgen));
                self.schwungrad.wer = Some(v.mensch);
                self.ausgang(v.was, v.name.clone(), k as i32, v.ort);
                // The news goes round at once.
                // Into the empty corner of the drawing.
                let bild = [Zutat::Planbaum, Zutat::Planfisch, Zutat::Planhaus][k as usize % 3];
                let malt = if v.fassung == MALT { vec![Tun::Tu(Haltung::Jaeten, 3.5, Wirkung::Requisit(v.id, 0, Akt::Wird(bild)))] } else { vec![] };
                self.rufe(
                    v.mensch,
                    [malt, vec![tu(Haltung::Rufen, 1.6), Tun::Tu(Haltung::Rufen, 1.6, Wirkung::Alle(Haltung::Zeigen, 3.26)), tu(Haltung::Verbeugen, 2.4)]].concat(),
                );
            }
            (Sache::Einkauf, _) => {
                let was = self.zettel().get(k as usize).copied().filter(|_| k < 2);
                if let Some((w, n)) = was {
                    self.steuer.zusatz[w as usize] = n;
                    self.bestellt[w as usize] = n;
                }
                self.ausgang(v.was, v.name.clone(), was.map_or(-1, |x| x.0 as i32), v.ort);
            }
            (Sache::Nachtwache, _) => {
                let wo = match k {
                    0 => self.bauten.iter().filter(|b| b.fertig() && b.art.lager()).max_by_key(|b| b.lager.summe()).map(|b| b.tuer()),
                    1 => {
                        // Where the road comes into the village.
                        let c = crate::hof::PLATZ;
                        self.karte.suche(self.eingang(), c).and_then(|p| p.into_iter().find(|&o| abstand(o, c) < 42.))
                    }
                    _ => None,
                };
                let ids: Vec<u32> = self.dorf().filter(|m| self.ist_wache(m)).map(|m| m.id).collect();
                self.nachtposten.clear();
                for m in self.leute.iter_mut().filter(|m| ids.contains(&m.id)) {
                    m.posten = wo;
                    self.nachtposten.push(m.id);
                }
                self.ausgang(v.was, v.name.clone(), k as i32, v.ort);
                self.rufe(v.mensch, vec![tu(Haltung::Verbeugen, 2.4)]);
            }
            (Sache::Zecher, 1) => laeuft(self, 1.6),
            (Sache::Zecher, _) => {
                laeuft(self, 2.5);
                let Some(ort) = self.wer(v.mensch).map(|m| m.ort) else { return };
                use crate::klein::{S, Wo::Ihm};
                let wer = self.helfer(ort, &[v.mensch]).first().copied();
                let steps: &[S] = if k == 2 {
                    &[S::Eimer, S::Geh(Ihm), S::Guss, S::Aus, S::Tu(Haltung::Lachen, 1.84)]
                } else {
                    &[S::Geh(Ihm), S::Tu(Haltung::Zeigen, 1.4), S::Aus, S::Tu(Haltung::Lachen, 1.84)]
                };
                self.rufe(v.mensch, vec![tu(Haltung::Singen, 60.)]);
                if let Some(id) = wer {
                    let (plan, _) = self.schritte(id, Some(v.mensch), ort, steps, v.id);
                    if self.rufe(id, plan)
                        && let Some(m) = self.leute.iter_mut().find(|m| m.id == id)
                    {
                        m.guss = k == 2;
                    }
                }
            }
            (Sache::Raschelt, 0) => {
                laeuft(self, 3.);
                let mut wer = self.helfer(v.ort, &[v.mensch]);
                wer.push(v.mensch);
                // The fox does not wait to be introduced, the hedgehog takes his time.
                let gast = match v.zahl {
                    0 => Wirkung::Requisit(v.id, 0, Akt::Flieht),
                    1 => Wirkung::Requisit(v.id, 0, Akt::Kommt),
                    _ => Wirkung::Nichts,
                };
                let plan = vec![
                    Tun::Geh(v.ort),
                    Tun::Tu(Haltung::Suchen, 6., gast),
                    Tun::Tu(if v.zahl == 0 { Haltung::Aufschrecken } else { Haltung::Staunen }, if v.zahl == 1 { 6. } else { 1.8 }, Wirkung::Tat(v.id)),
                ];
                if let Some(id) = wer.into_iter().find(|&id| self.rufe(id, plan.clone())) {
                    self.verschlafen.push((id, morgen));
                }
            }
            (Sache::Raschelt, _) => {
                let mut weg = 0;
                if v.zahl == 0 {
                    // The marten had all night.
                    let essen = Ware::ESSEN.into_iter().filter(|&w| w != Salzfisch);
                    let hier = self.bauten.iter().position(|b| abstand(b.tuer(), v.ort) < 0.1);
                    if let Some((i, w)) = hier.and_then(|i| essen.max_by_key(|&w| self.uebrig(&self.bauten[i], w)).map(|w| (i, w))) {
                        weg = self.uebrig(&self.bauten[i], w).min(3);
                        self.bauten[i].lager[w] -= weg;
                        self.verbrauche(w, weg);
                        // And nobody but the player sees him go, with a loaf in his mouth.
                        if weg > 0
                            && let Some(m) = self.wer(v.mensch).cloned()
                        {
                            self.requisit_tut(&m, v.id, 0, Akt::Geht);
                            self.requisit_tut(&m, v.id, 1, Akt::Auf(0));
                        }
                    }
                }
                self.ausgang(v.was, v.name.clone(), -(weg as i32), v.ort);
                self.zu_bett(v.mensch, Haltung::Strecken);
            }
            (Sache::Hahn, _) => {
                use crate::klein::{S::*, Wo::*};
                self.bucht(crate::kasse::Posten::Dank, if k == 2 { -crate::vorfall::EINSATZ } else { 0 });
                laeuft(self, 2.);
                // The neighbour catches him, or lets him be.
                let fang = [Geh(Zu(0)), Tu(Haltung::Fang, 2.), Tu(Haltung::Fang, 2.), D(0, Akt::Nimm)];
                let (a, z): (Vec<_>, Vec<_>) = match k {
                    0 => (vec![Tu(Haltung::Stehen, 6.), Tu(Haltung::Jubeln, 2.4)], [&fang[..], &[Bring(Tuer, 0), Aus, Geh(Tuer), Tu(Haltung::Weinen, 4.)]].concat()),
                    1 => (vec![Tu(Haltung::Weinen, 5.), Aus, Geh(Tuer)], vec![Tu(Haltung::Verbeugen, 2.4), Tu(Haltung::Lachen, 1.84)]),
                    _ => (
                        vec![Tu(Haltung::Jubeln, 2.4), Tu(Haltung::Winken, 2.45)],
                        [&fang[..], &[Geh(Burg), Tu(Haltung::Ablegen, 1.2), D(0, Akt::Leg), Aus, Tu(Haltung::Winken, 2.45)]].concat(),
                    ),
                };
                self.beide(v.mensch, v.zweiter, &a, &z, v.id);
            }
            (Sache::Fruehauf, 1) => {
                self.danke_mensch(v.mensch, 0.15);
                self.ausgang(v.was, v.name.clone(), 1, v.ort);
                self.zu_bett(v.mensch, Haltung::Strecken);
            }
            (Sache::Fruehauf, _) => {
                let bis = (6.6 - self.stunde()).clamp(1., 2.4);
                laeuft(self, bis);
                let bau = self.wer(v.mensch).and_then(|m| m.arbeit);
                let wer: Vec<u32> = self.dorf().filter(|m| m.id == v.mensch || k == 2 && m.arbeit == bau && m.tauglich() && !m.krank).map(|m| m.id).collect();
                for id in wer {
                    self.verschlafen.push((id, morgen + 1));
                    if id != v.mensch {
                        self.danke_mensch(id, -0.25);
                        self.rufe(id, vec![tu(Haltung::Strecken, 3.7)]);
                    }
                }
            }
            _ => {}
        }
    }
    fn gesang_aus(&mut self, v: &Vorfall, wie: i32) {
        let ort = self.wer(v.mensch).map_or(v.ort, |m| m.ort);
        let nah = self.wohnen_nah(v);
        let (er, sie) = [(0.05, 0.05), (0.4, -0.15), (-0.4, 0.2)][wie as usize % 3];
        self.danke_mensch(v.mensch, er);
        for h in nah {
            self.danke(h, sie);
        }
        self.ausgang(v.was, v.name.clone(), wie, ort);
        self.rufe(
            v.mensch,
            match wie {
                2 => vec![tu(Haltung::Aufschrecken, 1.2), tu(Haltung::Frieren, 6.)],
                1 if v.fassung == SCHUH => vec![
                    Tun::Tu(Haltung::Singen, 1.5, Wirkung::Requisit(v.id, 0, Akt::Trifft)),
                    tu(Haltung::Singen, 0.8),
                    tu(Haltung::Aufschrecken, 1.2),
                    tu(Haltung::Staunen, 2.5),
                ],
                _ => vec![],
            },
        );
    }
    /// `m` has just done the last bit and is taken out of the village for that moment.
    pub(crate) fn nachtleben_tat(&mut self, v: &Vorfall, m: Option<&Mensch>) {
        match v.was {
            Sache::Zecher => self.gesang_aus(v, if v.wahl == Some(2) { 2 } else { 0 }),
            Sache::Hahn => {
                let k = v.wahl.unwrap_or(1) as usize % 3;
                let (er, nachbar) = [(0.25, -0.3), (-0.25, 0.2), (0.2, 0.2)][k];
                self.danke_auch(m, v.mensch, er);
                self.danke_auch(m, v.zweiter.unwrap_or(0), nachbar);
                let name = self.namen(v, m);
                self.ausgang(v.was, name, k as i32, v.ort);
            }
            Sache::Raschelt => {
                self.danke_auch(m, v.mensch, 0.2);
                self.ausgang(v.was, v.name.clone(), 1 + v.zahl as i32, v.ort);
            }
            _ => {}
        }
    }
    /// Those who have the story, and the early ones at work.
    pub(crate) fn nachtleben_plan(&mut self, v: &Vorfall, m: &mut Mensch, p: &mut VecDeque<Tun>) -> bool {
        if v.mensch != m.id {
            return false;
        }
        let mitte = self.treffpunkt(v, m);
        let burg = self.bauten[0].tuer();
        match v.was {
            Sache::Lagerfeuer => {
                let fehlt = v.stand == Stand::Kommt && v.ware.is_some_and(|(_, n)| v.gebracht < n);
                let ort = [v.ort[0] + 2.3 * ERZAEHLER.sin(), v.ort[1] + 2.3 * ERZAEHLER.cos()];
                if fehlt && let Some((s, von, _)) = self.quelle(m.ort, Brennholz, 1, None) {
                    self.hole(p, s, von, Brennholz, 1);
                    let hier = [v.ort[0] + 1.2 * ERZAEHLER.sin(), v.ort[1] + 1.2 * ERZAEHLER.cos()];
                    p.extend([Tun::Geh(hier), Tun::Schau(v.ort), Tun::Tu(Haltung::Ablegen, 1.2, Wirkung::Uebergabe(v.id, 1))]);
                    return true;
                }
                if abstand(m.ort, ort) > 0.4 {
                    p.push_back(Tun::Geh(ort));
                }
                p.push_back(Tun::Schau(v.ort));
                let singt = v.fassung == SINGT && v.stand == Stand::Laeuft;
                p.push_back(if singt {
                    tu(Haltung::Singen, 14.)
                } else {
                    [tu(Haltung::Reden, 7.), tu(Haltung::Zeigen, 3.26), tu(Haltung::Staunen, 2.5), tu(Haltung::Reden, 5.)][self.zufall.unter(4)].clone()
                });
            }
            Sache::Fruehauf if v.stand == Stand::Laeuft => {
                if !self.fruehschicht(m, p) {
                    // Nothing there to work on: then at least the yard gets clean.
                    p.extend([Tun::Geh(self.im_freien(v.ort, 0.9)), tu(Haltung::Fegen, 12.)]);
                }
            }
            Sache::Zecher => {
                if abstand(m.ort, mitte) > 3. {
                    p.push_back(Tun::Geh(mitte));
                } else if self.zufall.zahl() < 0.4 {
                    let w = self.zufall.zwischen(0., 6.28);
                    let o = [mitte[0] + 2.4 * w.sin(), mitte[1] + 2.4 * w.cos()];
                    p.push_back(Tun::Geh(self.karte.nah(o).map_or(o, crate::Land::ort)));
                }
                // Nine verses, and a sip between them.
                p.push_back([tu(Haltung::Singen, 9.), tu(Haltung::Singen, 7.), tu(Haltung::Trinken, 4.), tu(Haltung::Tanzen, 6.)][self.zufall.unter(4)].clone());
            }
            _ => {
                if m.drin.is_some() || abstand(m.ort, mitte) > 1. {
                    p.push_back(Tun::Geh(mitte));
                }
                let hin = self.blickfang(v.id).filter(|_| v.was == Sache::Hahn || v.fassung == MALT && v.was == Sache::Morgenplan);
                p.push_back(Tun::Schau(hin.unwrap_or(if matches!(v.was, Sache::Raschelt | Sache::Hahn) { v.ort } else { burg })));
                let h = match v.was {
                    Sache::Raschelt => [Haltung::Suchen, Haltung::Zeigen, Haltung::Staunen],
                    Sache::Hahn => [Haltung::Klopfen, Haltung::Rufen, Haltung::Zeigen],
                    Sache::Fruehauf => [Haltung::Strecken, Haltung::Stehen, Haltung::Winken],
                    Sache::Morgenplan if v.fassung == MALT => [Haltung::Jaeten, Haltung::Zeigen, Haltung::Suchen],
                    _ => [Haltung::Stehen, Haltung::Winken, Haltung::Stehen],
                }[self.zufall.unter(3)];
                if h == Haltung::Klopfen
                    && let Some(b) = self.wer(v.zweiter.unwrap_or(0)).and_then(|x| self.bau(self.heim(x.haushalt)))
                {
                    let [vor, blatt] = b.klopfplatz();
                    *p = [Tun::Geh(vor), Tun::Schau(blatt)].into();
                }
                p.push_back(tu(h, if h == Haltung::Stehen { 6. } else { 3.2 }));
            }
        }
        true
    }
    /// The colleagues of an early one, too.
    pub(crate) fn fruehschicht(&mut self, m: &mut Mensch, p: &mut VecDeque<Tun>) -> bool {
        let Some(v) = self.vorfall.as_ref().filter(|v| v.was == Sache::Fruehauf && v.stand == Stand::Laeuft) else { return false };
        let bau = if v.mensch == m.id { m.arbeit } else { self.wer(v.mensch).and_then(|x| x.arbeit) };
        if v.mensch != m.id && (v.wahl != Some(2) || m.arbeit != bau) {
            return false;
        }
        let Some(b) = bau.and_then(|a| self.bau(a)).cloned() else { return false };
        self.werktag(m, &b, p)
    }
    /// What the bakers begin before the others they stop before the others, unless the shelves are half empty.
    pub(crate) fn ausgebacken(&self) -> bool {
        let (auf, bis) = (self.sonne().0, self.werkstunden().1);
        self.bestand(Brot) * 2 >= self.ziel(Brot) && self.stunde() > bis - (auf.max(5.6) - 1. - BACKZEIT)
    }
    /// On the eve of a market one smith does not put the hammer down when it gets dark, as long as there is iron on the pile.
    pub(crate) fn spaetschicht(&mut self, m: &mut Mensch, p: &mut VecDeque<Tun>) -> bool {
        let h = self.stunde();
        if !(19.2..22.2).contains(&h) || !self.haendlertag(self.tag() + 1) || self.alarm() {
            return false;
        }
        let Some(b) = m
            .arbeit
            .and_then(|a| self.bau(a))
            .filter(|b| b.art == Schmiede && b.fertig() && b.betrieb != crate::bauen::Betrieb::Steht && b.heil() && self.tag() >= b.kalt_bis)
            .cloned()
        else {
            return false;
        };
        if self.leute.iter().any(|x| x.arbeit == Some(b.id) && x.id < m.id && !x.krank && x.wund == 0) {
            return false;
        }
        let mut q = VecDeque::new();
        // Not through the dark for a sack of coal.
        let da = self.werktag(m, &b, &mut q) && q.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Rezept(_))));
        if da {
            p.append(&mut q);
        }
        da
    }
    /// A seat at the fire, and an ear for the story.
    pub(crate) fn am_feuer(&mut self, m: &Mensch, nacht: bool, p: &mut VecDeque<Tun>) -> bool {
        let Some(f) = self.feuer.as_ref().filter(|f| f.gaeste.contains(&m.id)) else { return false };
        let o = f.ort;
        // Whoever is in bed stays there.
        if nacht && abstand(m.ort, o) > 9. || m.traegt.is_some() {
            return false;
        }
        let sitz = STAEMME.into_iter().flat_map(|w| {
            let (s, c) = w.sin_cos();
            [-0.47f32, 0.47].map(|q| [o[0] + (STAMMKREIS - 0.15) * s + q * c, o[1] + (STAMMKREIS - 0.15) * c - q * s])
        });
        let platz = sitz.into_iter().find(|&x| self.frei_fuer(m.id, x));
        let singt = self.vorfall.as_ref().is_some_and(|v| v.was == Sache::Lagerfeuer && v.fassung == SINGT && v.stand == Stand::Laeuft);
        if m.wer != Wer::Kind && !(singt && m.id % 3 > 0) && self.setze_hin(platz.map(|x| (x, o)), 26., p) {
            return true;
        }
        let w = m.id as f32 * 2.399;
        let ort = [o[0] + 3.3 * w.sin(), o[1] + 3.3 * w.cos()];
        if abstand(m.ort, ort) > 0.8 {
            p.push_back(Tun::Geh(self.karte.nah(ort).map_or(ort, crate::Land::ort)));
        }
        p.push_back(Tun::Schau(o));
        let h = if singt { [Haltung::OhrenZu, Haltung::Tanzen, Haltung::Lachen] } else { [Haltung::Stehen, Haltung::Lachen, Haltung::Staunen] }[self.zufall.unter(3)];
        p.push_back(tu(h, crate::schritte::dauer(h)));
        true
    }
    pub(crate) fn nachtleben_stunde(&mut self, h: u32) {
        if h == 6 {
            let ids = std::mem::take(&mut self.nachtposten);
            for m in self.leute.iter_mut().filter(|m| ids.contains(&m.id)) {
                m.posten = None;
            }
        }
        if h == 0 {
            let tag = self.tag();
            self.verschlafen.retain(|v| v.1 >= tag);
        }
    }
}
