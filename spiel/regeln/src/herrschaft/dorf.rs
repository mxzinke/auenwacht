//! Their villages: houses that follow from the books, and people who are only there while somebody looks.
use super::rotte::{Auftrag, Rotte, Stand, Truppenart};
use super::{Seite, buch::Vorhaben};
use crate::bauen::{Art, Art::*, Bau};
use crate::ereignis::Ereignis;
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::ring::Wehr;
use crate::{Ort, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Dorf {
    /// The same kind of house as ours, with numbers from the same row. `Welt::bau` does not know them, `Welt::fremder_bau` does.
    pub bauten: Vec<Bau>,
    /// Their people are out there for everybody to see.
    pub da: bool,
    /// Broken into so far they need a rest: until then nobody calls them together again.
    #[serde(default)]
    pub ruhe_bis: f64,
    /// The trunk we have brought against the gate.
    #[serde(default)]
    pub ramme: Option<crate::rammzug::Ramme>,
}
/// Near enough for real people, and far enough to send them home again.
const NAH: f32 = 90.;
const FERN: f32 = 110.;
/// So many of them are drawn; the others are at work somewhere.
const SICHTBAR: usize = 24;
/// Where the first house may stand.
const HAEUSER_AB: f32 = 29.;
/// And from the middle of a square of their own.
const PLATZ: f32 = 11.;
const DORF: f32 = 74.;

fn kasten(art: Art, ort: Ort, dreh: f32, luft: f32) -> impl Iterator<Item = Ort> {
    let [x, z] = art.plan().mass.map(|l| l / 2. + luft);
    let (s, c) = dreh.sin_cos();
    [[-x, -z], [0., -z], [x, -z], [-x, 0.], [0., 0.], [x, 0.], [-x, z], [0., z], [x, z]].into_iter().map(move |p| [ort[0] + p[0] * c + p[1] * s, ort[1] - p[0] * s + p[1] * c])
}
impl Welt {
    pub fn fremde_bauten(&self) -> impl Iterator<Item = &Bau> {
        self.herrschaften.liste.iter().flat_map(|h| &h.dorf.bauten)
    }
    /// A house of somebody else, and whose it is.
    pub fn fremder_bau(&self, id: u32) -> Option<(u8, &Bau)> {
        self.herrschaften.liste.iter().find_map(|h| h.dorf.bauten.iter().find(|b| b.id == id).map(|b| (h.nr, b)))
    }
    /// Whose people somebody belongs to.
    pub fn seite(&self, m: &Mensch) -> Option<Seite> {
        match m.rolle {
            Rolle::Dorf => Some(Seite::Wir),
            Rolle::Nachbar(h) => Some(Seite::Herr(h)),
            _ => None,
        }
    }
    /// Walls and stakes of the others are as hard as ours. A gate of theirs that is shut stops people, not the search for a way.
    pub(crate) fn fremde_waende(&self, w: &mut [bool]) {
        let raster = self.land.raster;
        for h in &self.herrschaften.liste {
            if let Some(b) = h.dorf.bauten.first().and_then(|b| b.burg) {
                self.graben_sperren(&h.platz, b.plan, w);
            }
        }
        for b in self.fremde_bauten() {
            match &b.wehr {
                Some(x) if b.haelt() => raster.verbaut(w, b.art, x.a, x.b, b.dreh, false),
                None if !b.art.offen() => b.kaesten().into_iter().for_each(|(o, d, m)| raster.wand(w, o, d, m, 0.15)),
                _ => {}
            }
        }
    }
    /// Before the first beam: level ground for the castle, and no trees where the village will stand.
    pub(super) fn dorf_roden(&mut self, nr: usize) {
        let p = self.herrschaften.liste[nr].platz.clone();
        let raster = self.land.raster;
        let ecke = |k: usize| raster.eckpunkt(k);
        let r = |o: Ort| abstand(o, p.ort);
        let innen: Vec<f32> = (0..self.land.hoehe.len()).filter(|&k| r(ecke(k)) < 19.).map(|k| self.land.hoehe[k]).collect();
        let soll = (innen.iter().sum::<f32>() / innen.len().max(1) as f32).max(0.8);
        for k in 0..self.land.hoehe.len() {
            let d = r(ecke(k));
            if d < 27. {
                let g = 1. - crate::land::stufe(19., 27., d);
                self.land.hoehe[k] += (soll - self.land.hoehe[k]) * g;
            }
        }
        for f in 0..self.land.felder() {
            if r(raster.ort(f)) < 24. {
                self.land.fels[f] = false;
            }
        }
        self.land.baeume.retain(|b| abstand(b.ort, p.ort) > 34. && (abstand(b.ort, p.ort) > 62. || b.form % 3 == 0));
        self.land.buesche.retain(|b| abstand(b.0, p.ort) > 30.);
        if let Some(d) = p.dorf {
            // The way down is trodden, and there is room for roofs round the square.
            self.land.baeume.retain(|b| abstand(b.ort, d) > 26. && (abstand(b.ort, d) > 48. || b.form % 3 == 0));
            self.land.buesche.retain(|b| abstand(b.0, d) > 26.);
            if let Some(weg) = self.karte.suche(p.welt([0., 14.]), d) {
                self.karte.umgegraben(&self.land, p.ort, 30.);
                for w in weg.windows(2) {
                    let n = abstand(w[0], w[1]).ceil().max(1.);
                    for k in 0..=n as i32 {
                        let o = [0, 1].map(|i| w[0][i] + (w[1][i] - w[0][i]) * k as f32 / n);
                        for q in [[0., 0.], [0.8, 0.], [-0.8, 0.], [0., 0.8], [0., -0.8]] {
                            if let Some(f) = raster.feld([o[0] + q[0], o[1] + q[1]]) {
                                self.land.pfad[f] = self.land.pfad[f].max(0.7);
                            }
                        }
                    }
                }
            }
        }
        self.land.gestalt += 1;
        self.karte.umgegraben(&self.land, p.ort, 30.);
    }
    fn fremd_setzen(&mut self, nr: usize, art: Art, ort: Ort, dreh: f32, fertig: f32) -> usize {
        self.naechste += 1;
        let saat = (self.herrschaften.wuerfel().zahl() * 1e6) as u64;
        let mut b = Bau::neu(self.naechste, art, ort, dreh, fertig);
        (b.saat, b.revier) = (saat, ort);
        b.hof_steht = if fertig >= 1. { crate::bauen::ALLES } else { 0 };
        b.dach = b.dachplan();
        self.hof_geaendert();
        let bauten = &mut self.herrschaften.liste[nr].dorf.bauten;
        bauten.push(b);
        bauten.len() - 1
    }
    /// The nearest spot round the castle where this fits: dry, level, off the road and off everybody else.
    fn fremder_bauplatz(&self, nr: usize, art: Art) -> Option<(Ort, f32)> {
        let h = &self.herrschaften.liste[nr];
        let p = &h.platz;
        let feld = matches!(art, Acker | Weide);
        // Round the castle, or round the square below it. The houses look at the square, and nobody builds on a road.
        let (um, vor, ab) = match p.dorf {
            Some(d) => (d, d, if feld { PLATZ + 12. } else { PLATZ }),
            None => (p.ort, p.welt([0., 24.]), HAEUSER_AB + if feld { 11. } else { 0. }),
        };
        let strassen: Vec<Ort> = self.land.orte.strassen.iter().flat_map(|s| &s.punkte).copied().filter(|o| abstand(*o, um) < DORF + 8.).collect();
        // Rather steep than nowhere.
        (0..1400).find_map(|k| {
            let (k, steil) = (k % 700, k / 700);
            let (r, w) = (ab + (k as f32 * 0.066), k as f32 * 2.399 + nr as f32);
            let ort = [um[0] + r * w.sin(), um[1] + r * w.cos()];
            let (lokal, breit) = (p.lokal(ort), art.plan().mass[0] / 2.);
            let am_weg = lokal[1] > 0. && lokal[0].abs() < 5. + breit && p.dorf.is_none_or(|d| lokal[1] < abstand(d, p.ort));
            if r > DORF || am_weg || abstand(ort, p.ort) < HAEUSER_AB || strassen.iter().any(|&s| abstand(s, ort) < breit + 2.6) {
                return None;
            }
            let dreh = (vor[0] - ort[0]).atan2(vor[1] - ort[1]);
            let (mut tief, mut hoch) = (f32::MAX, f32::MIN);
            for q in kasten(art, ort, dreh, 1.) {
                let y = self.land.y(q);
                if self.land.raster.zum_rand(q) < 5. || self.land.nass(q) || self.land.ist_fels(q) || y < 0.45 || self.land.fest(q) > 0 {
                    return None;
                }
                (tief, hoch) = (tief.min(y), hoch.max(y));
            }
            if self.im_wasser(art, ort, dreh) {
                return None;
            }
            if hoch - tief > if feld { 2.6 } else { 1.5 } + steil as f32 * 1.4 {
                return None;
            }
            let eng = |b: &Bau| kasten(art, ort, dreh, 1.8).any(|q| b.drin(q, 0.)) || kasten(b.art, b.ort, b.dreh, 0.).any(|q| innen(art, ort, dreh, q, 1.8));
            let stamm = |b: &crate::land::Baum| b.gefaellt.is_none() && innen(art, ort, dreh, b.ort, 0.6);
            (!self.fremde_bauten().any(eng) && !self.bauten.iter().any(eng) && !self.land.baeume.iter().any(stamm)).then_some((ort, dreh))
        })
    }
    /// A river is narrower than a house and runs through between the corners, so every step of the ground plan counts.
    fn im_wasser(&self, art: Art, ort: Ort, dreh: f32) -> bool {
        let [x, z] = art.plan().mass;
        let (s, c) = dreh.sin_cos();
        let (n, m) = (x.ceil() as i32, z.ceil() as i32);
        (0..=n).flat_map(|i| (0..=m).map(move |j| [(i as f32 / n as f32 - 0.5) * x, (j as f32 / m as f32 - 0.5) * z])).any(|p| {
            let q = [ort[0] + p[0] * c + p[1] * s, ort[1] - p[0] * s + p[1] * c];
            self.land.nass(q) || self.land.im_bach(q) || self.land.am_bach(q, 0.6)
        })
    }
    /// Villages from older saves were built right across the brook: whatever stands in it moves ashore.
    pub(crate) fn doerfer_trocknen(&mut self) {
        for nr in 0..self.herrschaften.liste.len() {
            let nass: Vec<u32> =
                self.herrschaften.liste[nr].dorf.bauten.iter().filter(|b| b.wehr.is_none() && b.art != Burg && self.im_wasser(b.art, b.ort, b.dreh)).map(|b| b.id).collect();
            for id in nass {
                let bauten = &mut self.herrschaften.liste[nr].dorf.bauten;
                let i = bauten.iter().position(|b| b.id == id).unwrap();
                let mut b = bauten.remove(i);
                if let Some((ort, dreh)) = self.fremder_bauplatz(nr, b.art) {
                    (b.ort, b.dreh, b.revier) = (ort, dreh, ort);
                    b.dach = b.dachplan();
                }
                self.herrschaften.liste[nr].dorf.bauten.insert(i, b);
            }
        }
    }
    /// Brings the village up to its books. `anfang`: everything stands at once.
    pub(super) fn dorf_waechst(&mut self, nr: usize, anfang: bool) {
        let h = &self.herrschaften.liste[nr];
        let (b, platz) = (h.buch.clone(), h.platz.clone());
        if h.dorf.bauten.is_empty() {
            self.fremd_setzen(nr, Burg, platz.ort, platz.dreh, 1.);
        }
        let k = b.einwohner;
        let im_bau = b.vorhaben.filter(|v| v.0 == Vorhaben::Haus).map(|v| v.1);
        let mut soll = vec![(Lager, 1), (Bauernhof, 1), (Wohnhaus, b.haeuser as usize + im_bau.is_some() as usize), (Acker, 1 + (k / 30.) as usize)];
        soll.extend((k > 26.).then_some((Weide, 1)));
        soll.extend((k > 30.).then_some((Handwerkerhaus, 1)));
        soll.extend((b.waffen >= 5).then_some((Wachturm, 1)));
        soll.extend((k > 55.).then_some((Taverne, 1)));
        for (art, n) in soll {
            while self.herrschaften.liste[nr].dorf.bauten.iter().filter(|b| b.art == art).count() < n {
                let Some((o, d)) = self.fremder_bauplatz(nr, art) else { break };
                self.fremd_setzen(nr, art, o, d, if anfang { 1. } else { 0.02 });
            }
        }
        // What is begun grows with the book, the rest in a week.
        let steht = b.haeuser as usize;
        let mut wohnt = 0;
        let mut fertig = false;
        for x in self.herrschaften.liste[nr].dorf.bauten.iter_mut().filter(|x| x.wehr.is_none()) {
            wohnt += (x.art == Wohnhaus) as usize;
            x.fremd_ausbessern();
            if x.fremder_bautag(wohnt > steht, im_bau) {
                x.hof_steht = crate::bauen::ALLES;
                fertig = true;
            }
        }
        if fertig {
            self.hof_geaendert();
        }
        self.zaun_waechst(nr, b.mauer);
        self.tor_flicken(nr);
    }
    /// Wall and gate stand on the line one sees. Whatever is elsewhere, from an older save, is replaced.
    pub(super) fn zaun_waechst(&mut self, nr: usize, stufe: u8) {
        let plan = self.burgplan(nr as u8);
        let h = &mut self.herrschaften.liste[nr];
        let p = h.platz.clone();
        let burg = Some(super::burgplan::Fremdburg { plan, stufe });
        let gleich = h.dorf.bauten[0].burg == burg;
        h.dorf.bauten[0].burg = burg;
        let soll: Vec<(Ort, Ort)> = if stufe > 0 { plan.stuecke().into_iter().map(|(a, b)| (p.welt(a), p.welt(b))).collect() } else { vec![] };
        let steht = |b: &Bau| b.wehr.as_ref().is_none_or(|w| soll.iter().any(|s| abstand(s.0, w.a) < 0.05 && abstand(s.1, w.b) < 0.05));
        let da = h.dorf.bauten.iter().filter(|b| b.wehr.is_some()).count();
        if da == soll.len() && h.dorf.bauten.iter().all(steht) {
            let mut neu = !gleich;
            for b in h.dorf.bauten.iter_mut().filter(|b| b.wehr.is_some() && b.stufe != stufe - 1) {
                (b.stufe, neu) = (stufe - 1, true);
            }
            if neu {
                self.hof_geaendert();
            }
            return;
        }
        h.dorf.bauten.retain(|b| b.wehr.is_none());
        let tor = soll.len().saturating_sub(1);
        for (k, (a, b)) in soll.into_iter().enumerate() {
            let mitte = [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.];
            let i = self.fremd_setzen(nr, if k == tor { Tor } else { Mauer }, mitte, crate::ring::richtung(a, b), 1.);
            let x = &mut self.herrschaften.liste[nr].dorf.bauten[i];
            (x.wehr, x.stufe) = (Some(Wehr { a, b, ..Wehr::neu() }), stufe - 1);
        }
        self.hof_geaendert();
    }
    /// Once a second: whoever comes near meets people, whoever leaves takes no notice of them any more.
    pub(crate) fn doerfer_sekunde(&mut self) {
        self.fremde_braende();
        self.wege_merken(None);
        self.boten_sekunde();
        self.siege_pruefen();
        self.forderung_sekunde();
        for nr in 0..self.herrschaften.liste.len() {
            let h = &self.herrschaften.liste[nr];
            let (platz, da) = (h.platz.clone(), h.dorf.da);
            let weit = if da { FERN } else { NAH };
            let nah = self.herrschaften.schaut.is_some_and(|o| platz.fern(o) < weit)
                || self.leute.iter().any(|m| m.rolle == Rolle::Dorf && m.id != 0 && m.tot().is_none() && platz.fern(m.ort) < weit);
            if nah && !da {
                self.dorf_auf(nr);
            } else if !nah && da {
                self.dorf_zu(nr);
            }
        }
    }
    fn dorf_auf(&mut self, nr: usize) {
        let h = &self.herrschaften.liste[nr];
        let haeuser: Vec<(u32, Ort)> = h.dorf.bauten.iter().filter(|b| b.art == Wohnhaus && b.fertig()).map(|b| (b.id, b.tuer())).collect();
        let burg = h.dorf.bauten.first().map(|b| (b.id, b.tuer()));
        let Some(burg) = burg else { return };
        let (heer, koepfe, wagemut) = (h.buch.heer() as usize, h.buch.einwohner as usize, h.wesen.wagemut);
        let platz = h.platz.clone();
        let rolle = Rolle::Nachbar(nr as u8);
        // The watch at the gate comes on top of the soldiers.
        let (heer, tor) = (heer + self.torwache(nr as u8) as usize, self.torwache(nr as u8) as usize);
        let zivil = koepfe.saturating_sub(heer).min(SICHTBAR);
        let nachts = !(6. ..20.).contains(&self.stunde());
        let wache = self.nachtwache(nr as u8);
        let mut soldaten = vec![];
        for k in 0..zivil + heer {
            let (haus, ort) = if k < heer { burg } else { haeuser.get(k % haeuser.len().max(1)).copied().unwrap_or(burg) };
            let z = self.herrschaften.wuerfel();
            let (wer, liste) = match if k < heer { 0 } else { z.unter(10) } {
                0..4 => (Wer::Mann, &crate::welt::NAMEN_M),
                4..8 => (Wer::Frau, &crate::welt::NAMEN_F),
                8 => (Wer::Kind, &crate::welt::NAMEN_M),
                _ => (Wer::Kind, &crate::welt::NAMEN_F),
            };
            let name = liste[z.unter(liste.len())];
            let gesicht = crate::leben::bildnis(z, wer, name);
            let id = self.mensch(name, wer, 0, rolle, ort, gesicht);
            let m = self.leute.last_mut().unwrap();
            m.posten = None;
            if k < heer {
                m.waffe = true;
                m.geuebt = 2;
                soldaten.push(id);
            }
            if k >= heer || nachts && k >= wache {
                (m.drin, m.ort) = (Some(haus), ort);
            }
        }
        // Spears in front, and from six on some bows behind them.
        let am_tor = soldaten.split_off(heer - tor);
        let bogen = if heer - tor >= 6 { (heer - tor) / 3 } else { 0 };
        let vorn = soldaten.split_off(bogen);
        for (art, ids) in [(Truppenart::Bogen, am_tor.clone()), (Truppenart::Bogen, soldaten)].into_iter().chain(vorn.chunks(10).map(|c| (Truppenart::Spiess, c.to_vec()))) {
            if ids.is_empty() {
                continue;
            }
            let torwache = tor > 0 && ids == am_tor;
            let quer = if art == Truppenart::Bogen { -4. } else { 0. };
            let ort = if torwache { platz.welt(super::burgplan::HOF) } else { platz.wachplatz(quer, 0.) };
            let id = self.herrschaften.nummer();
            self.leute.iter_mut().filter(|m| ids.contains(&m.id)).for_each(|m| m.rotte = Some(id));
            let start = ids.len() as u16;
            self.herrschaften.rotten.push(Rotte {
                id,
                seite: Seite::Herr(nr as u8),
                art,
                leute: ids,
                auftrag: Auftrag::Bereit,
                stand: Stand::Bereit,
                herz: 0.6 + 0.3 * wagemut,
                sammelplatz: ort,
                platz: ort,
                blick: platz.dreh,
                start,
                torwache,
                haltung: if torwache { crate::gefecht::Kampfart::Halten } else { crate::gefecht::Kampfart::Frei },
                ..Default::default()
            });
        }
        self.herrschaften.liste[nr].dorf.da = true;
    }
    fn dorf_zu(&mut self, nr: usize) {
        let rolle = Rolle::Nachbar(nr as u8);
        if self.leute.iter().any(|m| m.rolle == rolle && m.gegner.is_some()) {
            return;
        }
        let matt: f32 = self.leute.iter().filter(|m| m.rolle == rolle && m.waffe && m.tot().is_none()).map(|m| (0.8 - m.leben()).max(0.) * 1.25).sum();
        // What they had in their hands was never ours: only what they picked up from the ground leaves the book.
        // Whoever is abroad walks on with his load.
        for (w, n) in self.leute.iter().filter(|m| m.rolle == rolle && !m.auswaerts).filter_map(|m| m.traegt()).collect::<Vec<_>>() {
            self.verbrauche(w, n);
        }
        self.leute.retain(|m| m.rolle != rolle || m.auswaerts);
        self.herrschaften.rotten.retain(|r| r.seite != Seite::Herr(nr as u8));
        let h = &mut self.herrschaften.liste[nr];
        h.buch.wunde += matt;
        h.dorf.da = false;
    }
    /// Losses at home are booked at once.
    pub(crate) fn nachbar_hoert(&mut self, e: &Ereignis) {
        let Ereignis::Gestorben { mensch: m, .. } = e else { return };
        let Rolle::Nachbar(h) = m.rolle else { return };
        let tor = m.rotte.and_then(|r| self.rotte(r)).is_some_and(|r| r.torwache);
        let Some(h) = self.herrschaften.liste.get_mut(h as usize) else { return };
        // A field army is already missing from the muster. Its losses are booked together on return.
        if !(m.auswaerts && m.rotte.is_some()) {
            h.buch.einwohner = (h.buch.einwohner - 1.).max(0.);
            if m.waffe && !tor {
                h.buch.waffen = h.buch.waffen.saturating_sub(1);
            }
        }
        let nr = h.nr;
        self.tat_merken(nr, Seite::Wir, super::Tat::Tote, 1.);
    }
    /// What they do all day: field, wood, a word at the fence. In an attack they run for a door.
    pub(crate) fn nachbar_plan(&mut self, m: &mut Mensch, nr: u8) -> VecDeque<Tun> {
        let mut p = VecDeque::new();
        let tu = |h, t| Tun::Tu(h, t, Wirkung::Nichts);
        if m.auswaerts && m.rotte.is_none() {
            if self.bote_plan(m, &mut p) {
                return p;
            }
            // Done what he was sent for, and out of sight.
            m.fort = true;
            return p;
        }
        if m.rotte.is_some() && self.rotten_plan(m, &mut p) {
            return p;
        }
        let Some(h) = self.herrschaft(nr) else {
            m.fort = true;
            return p;
        };
        let bauten: Vec<&Bau> = h.dorf.bauten.iter().filter(|b| b.wehr.is_none() && b.fertig()).collect();
        let haeuser: Vec<&&Bau> = bauten.iter().filter(|b| b.art == Wohnhaus).collect();
        let heim = haeuser.get(m.id as usize % haeuser.len().max(1)).map(|b| (b.id, b.tuer())).or(bauten.first().map(|b| (b.id, b.tuer())));
        let Some((haus, tuer)) = heim else {
            p.push_back(tu(Haltung::Stehen, 5.));
            return p;
        };
        let gefahr = self.feindlich(nr) && self.leute.iter().any(|x| x.rolle == Rolle::Dorf && x.rotte.is_some() && x.drin.is_none() && abstand(x.ort, m.ort) < 45.);
        // The night is over in two minutes: they set out while there is light left.
        let (auf, ab) = self.sonne();
        let nacht = !(auf + 0.4 + (m.id % 9) as f32 * 0.1..ab - 1.4 + (m.id % 7) as f32 * 0.1).contains(&self.stunde());
        let ruht = m.krank() || m.wund() > 0;
        if gefahr || nacht || ruht {
            if m.drin.is_none() {
                p.extend([if gefahr { Tun::Renn(tuer) } else { Tun::Geh(tuer) }, Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(haus))]);
            }
            p.push_back(tu(if nacht || ruht { Haltung::Liegen } else { Haltung::Stehen }, 15.));
            return p;
        }
        let belagert = self.belagert(nr);
        let wohin: Vec<(Art, Ort, f32, f32)> = bauten
            .iter()
            .filter(|b| !belagert || !self.in_der_burg(nr, b.ort))
            .filter(|b| b.id != haus && (m.wer != Wer::Kind || !matches!(b.art, Wachturm | Burg)))
            .map(|b| (b.art, if matches!(b.art, Acker | Weide) { b.ort } else { b.tuer() }, b.dreh, b.art.plan().mass[0]))
            .collect();
        let jahreszeit = self.jahreszeit();
        let z = self.herrschaften.wuerfel();
        let Some(&(art, o, dreh, breit)) = wohin.get(z.unter(wohin.len())) else {
            p.push_back(tu(Haltung::Stehen, 5.));
            return p;
        };
        let (quer, dauer) = (z.zwischen(-0.4, 0.4) * breit, z.zwischen(8., 26.));
        let vor = if matches!(art, Acker | Weide) { z.zwischen(-4., 4.) } else { 1.4 };
        let ort = [o[0] + quer * dreh.cos() + vor * dreh.sin(), o[1] - quer * dreh.sin() + vor * dreh.cos()];
        let haltung = match art {
            _ if m.wer == Wer::Kind => Haltung::Spielen,
            Acker => [Haltung::Saeen, Haltung::Jaeten, Haltung::Sicheln, Haltung::Graben][jahreszeit as usize % 4],
            Weide => Haltung::Scheren,
            Lager => Haltung::Heben,
            Handwerkerhaus => Haltung::Haemmern,
            Bauernhof => Haltung::Gabeln,
            Taverne => Haltung::Trinken,
            _ => [Haltung::Reden, Haltung::Fegen, Haltung::Stehen][m.id as usize % 3],
        };
        let ort = if self.karte.gut(ort) { ort } else { self.karte.nah(o).map_or(tuer, |f| self.land.ort(f)) };
        p.extend([Tun::Geh(ort), Tun::Schau(if matches!(art, Acker | Weide) { [ort[0], ort[1] + 1.] } else { o }), tu(haltung, dauer)]);
        p
    }
}
fn innen(art: Art, ort: Ort, dreh: f32, q: Ort, luft: f32) -> bool {
    let (s, c) = dreh.sin_cos();
    let d = [q[0] - ort[0], q[1] - ort[1]];
    let m = art.plan().mass;
    (d[0] * c - d[1] * s).abs() < m[0] / 2. + luft && (d[0] * s + d[1] * c).abs() < m[1] / 2. + luft
}

/// Every second village of the neighbours used to have a house in the brook, for only nine points of its ground plan were looked at.
#[test]
fn nachbarn_bauen_nicht_in_den_bach() {
    let nass = |w: &Welt| w.fremde_bauten().filter(|b| b.wehr.is_none() && w.im_wasser(b.art, b.ort, b.dreh)).map(|b| (b.art, b.ort)).collect::<Vec<_>>();
    std::thread::scope(|s| {
        for saat in [5003, 5017, 5034, 5049] {
            s.spawn(move || {
                let mut w = Welt::gross_gegruendet(saat, &crate::gruendung::Aufbruch::vorschlag(saat));
                w.sitze_beziehen(false);
                assert_eq!(nass(&w), vec![], "Land {saat}");
                for h in &w.herrschaften.liste {
                    let haeuser = h.dorf.bauten.iter().filter(|b| b.art == Wohnhaus).count();
                    assert!(haeuser >= h.buch.haeuser as usize, "{}: {haeuser} Häuser", h.name);
                }
                // One that an older game put there.
                let p = w.land.laeufe[0][w.land.laeufe[0].len() / 2];
                let b = w.herrschaften.liste[0].dorf.bauten.iter_mut().find(|b| b.art == Wohnhaus).unwrap();
                (b.ort, b.revier) = ([p[0], p[1]], [p[0], p[1]]);
                assert_eq!(nass(&w).len(), 1);
                let w = Welt::laden(&w.speichern()).unwrap();
                assert_eq!(nass(&w), vec![], "Land {saat} nach dem Laden");
            });
        }
    });
}
