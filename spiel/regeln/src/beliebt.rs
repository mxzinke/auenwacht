//! What it is worth to be liked, and what it costs not to be: who pays honestly, who comes along when the lord calls, who has had enough.
//! Every family for itself. Hands and moods, no signs.
use crate::leute::{Mensch, Wer};
use crate::welt::{Grund, Haushalt};
use crate::wirkt::MERKT;
use crate::{Art::Brunnenhaus, Welt};

/// So many evenings in a row below `VERDROSSEN` until a family has had enough, and above `WIEDER_GUT` it is forgotten.
const GENUG: u8 = 5;
const VERDROSSEN: f32 = -0.2;
const WIEDER_GUT: f32 = -0.1;
/// Below this they hide so much that the collector notices.
pub const VERSTECKT: f32 = 0.8;
/// Nearer than this to the castle an enemy needs no persuasion: then everybody comes.
const NOT: f32 = 110.;
/// What is held against the lord by a family whose people were made to come, and what it does to the heart of the troop if all of them were.
const ZWANG: f32 = 0.4;
const UNWILLIG: f32 = 0.35;
/// From so many people on they expect more than a full bowl, and at the second number twice as much.
const ANSPRUCH: [f32; 2] = [40., 100.];

/// The mood as a number from 0 to 100.
pub fn punkte(laune: f32) -> f32 {
    (laune.clamp(-1., 1.) + 1.) * 50.
}
fn kurve(x: f32, p: &[(f32, f32)]) -> f32 {
    match p.iter().position(|q| x < q.0) {
        Some(0) => p[0].1,
        Some(i) => p[i - 1].1 + (p[i].1 - p[i - 1].1) * (x - p[i - 1].0) / (p[i].0 - p[i - 1].0),
        None => p[p.len() - 1].1,
    }
}
/// How much of what is due a family of this mood shows at the door.
fn zahlwille(laune: f32) -> f32 {
    kurve(laune, &[(-1., 0.), (-0.6, 0.35), (-0.2, 0.7), (0.4, 1.)])
}
/// How many of a hundred would take up a spear without being told twice.
fn mut_zum_dienst(laune: f32) -> f32 {
    kurve(laune, &[(-1., 0.), (-0.6, 0.), (-0.2, 0.5), (0.4, 1.)])
}
/// How heavy the small things weigh, in a hamlet and in a town.
pub(crate) fn anspruch(leute: usize) -> f32 {
    1. + ((leute as f32 - ANSPRUCH[0]) / (ANSPRUCH[1] - ANSPRUCH[0])).clamp(0., 1.)
}
impl Haushalt {
    fn aussicht(&self) -> f32 {
        if self.gruende().is_empty() { 0. } else { self.gruende().iter().map(|g| g.1).sum::<f32>().clamp(-1., 1.) - self.laune() }
    }
    fn befinden(&self, n: usize, krank: usize, brunnen: bool) -> f32 {
        (100. - 17. * self.hunger().min(2.) - 17. * self.kalt().min(2.) - 45. * krank as f32 / n.max(1) as f32 - if brunnen { 10. } else { 0. }).max(0.)
    }

    /// Apply just the change in this family's reasons, never another evening of drift.
    pub(crate) fn entscheidung(&mut self, tu: impl FnOnce(&mut Self)) {
        let gewicht = |h: &Self| {
            let dank = if h.dank() > MERKT {
                Grund::Dank.wiegt(h.dank())
            } else if h.dank() < -MERKT {
                Grund::Groll.wiegt(h.dank())
            } else {
                0.
            };
            let wort = if h.versprechen() > crate::wunsch::WORT.1 {
                Grund::Wort.wiegt(h.versprechen())
            } else if h.versprechen() < -crate::wunsch::WORT.1 {
                Grund::Wortbruch.wiegt(h.versprechen())
            } else {
                0.
            };
            let nein = if h.abgewiesen() > crate::wunsch::ABSAGE.1 { Grund::Abgewiesen.wiegt(h.abgewiesen()) } else { 0. };
            dank + wort + nein + if h.zank() > 0. { Grund::Zank.wiegt(1.) } else { 0. }
        };
        let vorher = gewicht(self);
        tu(self);
        self.laune_aendern(gewicht(self) - vorher);
    }
    /// Whom the lord has helped pays, whoever holds something against him keeps half of it behind the oven.
    fn zahlt_bei(&self, laune: f32) -> f32 {
        if self.dank() > MERKT {
            1.
        } else if self.dank() < -MERKT {
            zahlwille(laune).min(0.5)
        } else {
            zahlwille(laune)
        }
    }
    pub fn zahlt(&self) -> f32 {
        self.zahlt_bei(self.laune())
    }
    fn zieht_mit(&self, mensch: u32) -> bool {
        if self.dank().abs() > MERKT {
            return self.dank() > 0.;
        }
        // The same ones every time, so that nobody changes his mind from one look to the next.
        (mensch.wrapping_mul(7919) % 1009) as f32 / 1009. < mut_zum_dienst(self.laune())
    }
    pub(crate) fn sucht_dach(&self) -> bool {
        self.haus.is_none() && !self.zieht_fort() && (!self.koffer() || self.hat_genug() && self.gruende().iter().any(|g| g.0 == Grund::KeinDach))
    }
    /// Out of humour for so long that they look for another lord.
    pub fn hat_genug(&self) -> bool {
        self.verdrossen() >= GENUG && self.laune() < WIEDER_GUT
    }
}
/// One survey for both numbers, their explanations and the household sheet.
#[derive(Default)]
pub struct Dorfstand {
    pub einwohner: usize,
    pub familien: usize,
    pub beliebtheit: f32,
    pub zieht: f32,
    pub gesundheit: f32,
    pub krank: usize,
    pub wund: usize,
    pub hunger: usize,
    pub kalt: usize,
    pub brunnen_fehlt: bool,
    pub verstecken: usize,
    pub ehrlich: bool,
    pub koffer: usize,
    pub gefahr: bool,
    pub freiwillig: usize,
    pub verfuegbar: usize,
    pub gruende: Vec<(Grund, f32)>,
    pub haeuser: std::collections::HashMap<u32, Befinden>,
}
#[derive(Default)]
pub struct Befinden {
    index: usize,
    pub koepfe: usize,
    pub krank: usize,
    pub wund: usize,
    leidend: usize,
    pub gesundheit: f32,
}
impl Dorfstand {
    pub fn gesundheit_zieht(&self) -> i8 {
        if self.hunger + self.kalt > 0 {
            -1
        } else if self.krank > 0 {
            1
        } else {
            0
        }
    }
}
impl Welt {
    pub fn dorfstand(&self) -> Dorfstand {
        let mut d = Dorfstand { familien: self.haushalte.len(), ehrlich: !self.haushalte.is_empty(), ..Default::default() };
        let mut leute = 0;
        d.haeuser.reserve(d.familien);
        d.gefahr = self.alle_wehren_sich();
        for (index, h) in self.haushalte.iter().enumerate() {
            d.haeuser.insert(h.id, Befinden { index, ..Default::default() });
            d.beliebtheit += h.laune();
            d.zieht += h.aussicht();
            d.koffer += h.koffer() as usize;
            d.hunger += (h.hunger() > 0.) as usize;
            d.kalt += (h.kalt() > 0.3) as usize;
            let zahlt = h.zahlt();
            d.ehrlich &= zahlt == 1.;
            d.verstecken += (zahlt < VERSTECKT) as usize;
            for g in h.gruende() {
                match d.gruende.iter_mut().find(|x| x.0 == g.0) {
                    Some(x) => x.1 += g.1,
                    None => d.gruende.push(*g),
                }
            }
        }
        for m in self.dorf().filter(|m| m.tot().is_none()) {
            leute += 1;
            d.krank += m.krank() as usize;
            d.wund += (m.wund() > 0) as usize;
            let h = d.haeuser.get_mut(&m.haushalt).map(|b| {
                b.koepfe += 1;
                b.krank += m.krank() as usize;
                b.wund += (m.wund() > 0) as usize;
                b.leidend += (m.krank() || m.wund() > 0) as usize;
                &self.haushalte[b.index]
            });
            if self.kann_dienen(m, h) {
                d.verfuegbar += 1;
                d.freiwillig += h.is_none_or(|h| h.zieht_mit(m.id)) as usize;
            }
        }
        d.einwohner = leute;
        d.brunnen_fehlt = leute >= ANSPRUCH[0] as usize && !self.hat(Brunnenhaus);
        let n = d.familien.max(1) as f32;
        let mut summe = 0f64;
        for b in d.haeuser.values_mut() {
            b.gesundheit = self.haushalte[b.index].befinden(b.koepfe, b.leidend, d.brunnen_fehlt);
            summe += f64::from(b.gesundheit);
        }
        d.gesundheit = summe as f32 / n;
        d.beliebtheit = punkte(d.beliebtheit / n);
        d.zieht *= 50. / n;
        d.gruende.iter_mut().for_each(|g| g.1 *= 50. / n);
        d
    }
    pub(crate) fn kann_dienen(&self, m: &Mensch, h: Option<&Haushalt>) -> bool {
        m.rotte.is_none()
            && !m.buendel
            && m.hand.is_none()
            && m.id != 0
            && m.tauglich()
            && !self.ist_wache(m)
            && m.fuhre == crate::leute::Fuhre::Hand
            && h.is_none_or(|h| !h.koffer())
    }
    /// Total and volunteers, without sorting anyone into marching order.
    pub fn aufgebotszahlen(&self) -> (usize, usize) {
        let familien: std::collections::HashMap<_, _> = self.haushalte.iter().map(|h| (h.id, h)).collect();
        let mut zahl = (0, 0);
        for m in self.dorf() {
            let h = familien.get(&m.haushalt).copied();
            if self.kann_dienen(m, h) {
                zahl.0 += 1;
                zahl.1 += h.is_none_or(|h| h.zieht_mit(m.id)) as usize;
            }
        }
        zahl
    }

    fn mittel(&self, f: impl Fn(&Haushalt) -> f32) -> f32 {
        if self.haushalte.is_empty() { 0. } else { self.haushalte.iter().map(f).sum::<f32>() / self.haushalte.len() as f32 }
    }
    /// From 0 to 100.
    pub fn beliebtheit(&self) -> f32 {
        punkte(self.mittel(|h| h.laune()))
    }
    /// Where it is going, in points: what weighs on them today has not all arrived yet.
    pub fn beliebtheit_zieht(&self) -> f32 {
        50. * self.mittel(Haushalt::aussicht)
    }
    /// What lifts and what presses the whole village, in points, the heaviest first.
    pub fn beliebt_weil(&self) -> Vec<(Grund, f32)> {
        let mut v: Vec<(Grund, f32)> = vec![];
        for g in self.haushalte.iter().flat_map(|h| h.gruende()) {
            match v.iter_mut().find(|x| x.0 == g.0) {
                Some(x) => x.1 += g.1,
                None => v.push(*g),
            }
        }
        let n = self.haushalte.len().max(1) as f32;
        v.iter_mut().for_each(|x| x.1 *= 50. / n);
        v.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
        v
    }
    pub fn gesundheit(&self) -> f32 {
        self.dorfstand().gesundheit
    }
    /// Families that show the collector less than they have.
    pub fn verschweigen(&self) -> impl Iterator<Item = &Haushalt> {
        self.haushalte.iter().filter(|h| h.zahlt() < VERSTECKT)
    }
    /// How honest the whole village would be after the tax has gone from the rate they feel to this one.
    pub(crate) fn zahlt_im_schnitt(&self, anders: f32) -> f32 {
        if self.haushalte.is_empty() {
            return 1.;
        }
        self.mittel(|h| {
            // Today's thanks do not last until everyone is used to a much higher rate.
            // A grudge already held, on the other hand, is visible in the receipts at once.
            if anders < -0.02 && h.dank() > MERKT { zahlwille(h.laune() + anders - Grund::Dank.wiegt(h.dank())) } else { h.zahlt_bei(h.laune() + anders) }
        })
    }
    /// Would come without being told twice.
    pub fn kommt_gern(&self, m: &Mensch) -> bool {
        self.nachspiel_wille(m.haushalt).unwrap_or_else(|| self.haushalt(m.haushalt).is_none_or(|h| h.zieht_mit(m.id)))
    }
    /// The enemy is at the door: nobody asks then who is liked.
    pub fn alle_wehren_sich(&self) -> bool {
        self.alarm() || self.bedroht(self.bauten[0].ort, NOT).is_some()
    }
    /// So many of those who could come do so of their own accord.
    pub fn freiwillige(&self) -> usize {
        self.aufgebotszahlen().1
    }
    /// One payment on joining, in thalers per missing volunteer.
    pub fn handgeld(&self) -> i32 {
        2 + ((100. - self.beliebtheit()) / 10.).round() as i32
    }
    pub(crate) fn anwerben(&mut self, ids: &[u32], zwang: u8, bis: Option<i32>) -> Result<(Vec<u32>, Vec<u32>), crate::bauen::Nein> {
        let Some(bis) = bis.filter(|_| !self.alle_wehren_sich()) else { return self.dienstpflicht(ids, zwang) };
        let familien: Vec<_> = ids.iter().filter_map(|&id| self.wer(id)).filter(|m| !self.kommt_gern(m)).map(|m| m.haushalt).collect();
        let je = self.handgeld();
        let summe = je * familien.len() as i32;
        if summe > bis || summe > self.taler {
            return Err(crate::bauen::Nein::Taler);
        }
        self.bucht_innen(crate::kasse::Posten::Sold, -summe);
        for haus in familien {
            self.in_den_beutel(haus, je);
        }
        Ok((vec![], vec![]))
    }
    /// Check consent before changing any family. Temporary defenders owe no service afterwards.
    pub(crate) fn dienstpflicht(&mut self, ids: &[u32], grenze: u8) -> Result<(Vec<u32>, Vec<u32>), crate::bauen::Nein> {
        let widerwillig: Vec<_> = ids.iter().filter_map(|&i| self.wer(i)).filter(|m| !self.kommt_gern(m)).map(|m| (m.id, m.haushalt)).collect();
        let wer: Vec<_> = widerwillig.iter().map(|x| x.0).collect();
        if self.alle_wehren_sich() {
            return Ok((vec![], wer));
        }
        if wer.len() > grenze as usize {
            return Err(crate::bauen::Nein::MehrZwang);
        }
        if !wer.is_empty() {
            for h in self.haushalte.iter_mut().filter(|h| widerwillig.iter().any(|x| x.1 == h.id)) {
                h.entscheidung(|h| h.gezwungen(ZWANG));
            }
            self.launen();
        }
        self.nachspiel_aufgebot(ids);
        Ok((wer, vec![]))
    }
    pub(crate) fn unwillig(teil: f32) -> f32 {
        UNWILLIG * teil
    }
    /// Once an evening.
    pub(crate) fn verdruss(&mut self) {
        for h in &mut self.haushalte {
            if h.laune() < VERDROSSEN {
                h.verdruss_zaehlen();
            } else {
                h.besaenftigen();
            }
        }
    }
    /// The unhappiest first, and only a few at a time: a village empties slowly.
    pub(crate) fn geht_aus_unmut(&self, h: &Haushalt) -> bool {
        h.hat_genug()
            && self.haushalte.iter().filter(|x| x.koffer() && x.gepackt() >= self.tag()).count() < 1 + self.haushalte.len() / 15
            && self.dorf().any(|m| m.haushalt == h.id && m.tot().is_none() && m.wer != Wer::Kind)
            && self.haushalte.iter().filter(|x| x.hat_genug() && !x.koffer() && !self.nur_kinder(x.id)).all(|x| x.laune() >= h.laune())
    }
}

#[cfg(test)]
mod proben {
    use super::*;
    use crate::{
        Befehl,
        bauen::Nein,
        herrschaft::rotte::{Rottenbefehl as R, Truppenart},
        leute::Rolle,
    };
    fn landsturm(zwang: u8) -> Befehl {
        Befehl::Rotte(R::Aufstellen { art: Truppenart::Landsturm, zahl: 4, zwang })
    }
    #[test]
    fn steuer_vor_sechs_gesenkt() {
        let mut w = Welt::neu(1);
        w.steuersatz(50);
        w.steuersatz(0);
        assert_eq!(w.steuer.satz, 0);
        let mut w = Welt::laden(&w.speichern()).unwrap();
        w.steuer_stunde(6);
        assert_eq!(w.steuer.gefuehlt, 22.);
        w.steuer_stunde(6);
        assert!(w.steuer.gefuehlt < 22.);
    }
    #[test]
    fn handgeld_geht_nur_an_die_fehlenden_und_bleibt_bei_ihnen() {
        let mut w = Welt::neu(3);
        let alt = w.handgeld();
        for h in &mut w.haushalte {
            h.stelle_stimmung(-1., h.dank(), h.verdrossen());
        }
        let haus = w.wer(w.aufgebot()[0]).unwrap().haushalt;
        let h = w.haushalte.iter_mut().find(|h| h.id == haus).unwrap();
        h.stelle_stimmung(h.laune(), 1., h.verdrossen());
        assert!(alt < w.handgeld() && (1..4).contains(&w.freiwillige()));
        let preis = (4 - w.freiwillige() as i32) * w.handgeld();
        let ruf = |bis| Befehl::Rotte(R::Anwerben { art: Truppenart::Landsturm, zahl: 4, bis });
        w.taler = preis - 1;
        assert_eq!(w.befehl(ruf(preis)), Err(Nein::Taler));
        w.taler = preis;
        assert_eq!(w.befehl(ruf(preis - 1)), Err(Nein::Taler));
        assert_eq!(w.taler, preis);
        w.befehl(ruf(preis)).unwrap();
        let mut w = Welt::laden(&w.speichern()).unwrap();
        let r = w.unsere_rotten().next().unwrap();
        assert_eq!((w.taler, r.zwang, r.herz), (0, 0., 0.55));
        let id = r.id;
        w.befehl(Befehl::Rotte(R::Aufloesen(id))).unwrap();
        assert_eq!(w.taler, 0);
        w.befehl(landsturm(4)).unwrap();
        assert!(w.unsere_rotten().next().unwrap().herz < 0.55);
    }
    #[test]
    fn kein_handgeld_und_kein_zwang_bei_alarm() {
        for ruf in [landsturm(4), Befehl::Rotte(R::Anwerben { art: Truppenart::Landsturm, zahl: 4, bis: 100 })] {
            let mut w = Welt::neu(3);
            for h in &mut w.haushalte {
                h.stelle_stimmung(-1., h.dank(), h.verdrossen());
            }
            w.ueberfall([20., 40.], 4);
            let alt = w.taler;
            w.befehl(ruf).unwrap();
            let r = w.unsere_rotten().next().unwrap();
            assert_eq!((w.taler, r.zwang, r.nothelfer.len()), (alt, 0., 4));
            w.banden.clear();
            w.leute.retain(|m| !matches!(m.rolle, Rolle::Raeuber(_)));
            assert!(!w.alle_wehren_sich());
            w.rotten_sekunde();
            assert!(w.unsere_rotten().next().is_none());
        }
    }
    #[test]
    fn nach_alarm_bleiben_nur_freiwillige() {
        let mut w = Welt::neu(3);
        for h in &mut w.haushalte {
            h.stelle_stimmung(-1., h.dank(), h.verdrossen());
        }
        let haus = w.wer(w.aufgebot()[0]).unwrap().haushalt;
        let h = w.haushalte.iter_mut().find(|h| h.id == haus).unwrap();
        h.stelle_stimmung(h.laune(), 1., h.verdrossen());
        w.ueberfall([20., 40.], 4);
        assert!(w.alle_wehren_sich());
        w.befehl(landsturm(0)).unwrap();
        let r = w.unsere_rotten().next().unwrap();
        let not = r.nothelfer.clone();
        let bleibt: Vec<_> = r.leute.iter().copied().filter(|id| !not.contains(id)).collect();
        assert!(!not.is_empty() && !bleibt.is_empty());
        w.banden.clear();
        w.leute.retain(|m| !matches!(m.rolle, Rolle::Raeuber(_)));
        w.rotten_sekunde();
        assert_eq!(w.unsere_rotten().next().unwrap().leute, bleibt);
        assert!(not.iter().all(|&id| w.wer(id).unwrap().rotte.is_none()));
        assert!(w.haushalte.iter().all(|h| h.dank() >= 0.));
    }
    #[test]
    fn aufstellen_und_ergaenzen_nur_wie_angekuendigt() {
        let mut w = Welt::neu(3);
        for h in &mut w.haushalte {
            h.stelle_stimmung(-1., h.dank(), h.verdrossen());
        }
        assert_eq!(w.befehl(landsturm(3)), Err(Nein::MehrZwang));
        assert!(w.haushalte.iter().all(|h| h.dank() == 0.) && w.unsere_rotten().next().is_none());
        w.befehl(landsturm(4)).unwrap();
        let r = w.unsere_rotten().next().unwrap().id;
        let id = w.aufgebot()[0];
        assert_eq!(w.befehl(Befehl::Rotte(R::Dazu(r, vec![id], 0))), Err(Nein::MehrZwang));
        w.befehl(Befehl::Rotte(R::Dazu(r, vec![id], 1))).unwrap();
        assert_eq!(w.rotte(r).unwrap().zwang, 1.);
        assert!(w.haushalt(w.wer(id).unwrap().haushalt).unwrap().dank() < 0.);
    }
    #[test]
    fn kein_weiterer_abend_beim_aufstellen() {
        let mut w = Welt::neu(3);
        for h in &mut w.haushalte {
            h.stelle_stimmung(-0.7, h.dank(), h.verdrossen());
        }
        w.befehl(landsturm(4)).unwrap();
        let alt: Vec<_> = w.haushalte.iter().map(|h| h.laune()).collect();
        assert!(w.haushalte.iter().any(|h| h.dank() < 0. && h.laune() < -0.7));
        assert!(w.haushalte.iter().any(|h| h.dank() == 0. && h.laune() == -0.7));
        for _ in 0..5 {
            w.bitten_pruefen();
            w.launen();
        }
        assert_eq!(alt, w.haushalte.iter().map(|h| h.laune()).collect::<Vec<_>>());
    }
    #[test]
    fn stand_zaehlt_wie_das_aufgebot() {
        let mut w = Welt::neu(3);
        w.haushalte[0].packen(0);
        let h = &mut w.haushalte[1];
        h.stelle_stimmung(-0.8, h.dank(), h.verdrossen());
        let d = w.dorfstand();
        let wer = w.aufgebot();
        assert_eq!(d.verfuegbar, wer.len());
        assert_eq!(d.freiwillig, wer.iter().filter(|&&id| w.kommt_gern(w.wer(id).unwrap())).count());
        assert_eq!((d.verfuegbar, d.freiwillig), w.aufgebotszahlen());
        assert_eq!(d.beliebtheit, w.beliebtheit());
        assert_eq!(d.gesundheit_zieht(), 0);
        w.leute.iter_mut().find(|m| m.rolle == Rolle::Dorf).unwrap().erkranken();
        assert_eq!(w.dorfstand().gesundheit_zieht(), 1);
        let h = &mut w.haushalte[0];
        h.stelle_not(h.hunger(), 1.);
        assert_eq!(w.dorfstand().gesundheit_zieht(), -1);
        w.haushalte.clear();
        w.leute.clear();
        let d = w.dorfstand();
        assert!(d.familien == 0 && !d.ehrlich && d.gruende.is_empty());
    }
    #[test]
    fn ein_alter_koffer_haelt_niemanden_auf() {
        let mut w = Welt::neu(3);
        w.zeit += 3. * crate::TAG as f64;
        w.haushalte[0].packen(1);
        let h = &mut w.haushalte[1];
        h.stelle_stimmung(-0.7, h.dank(), GENUG);
        assert!(w.geht_aus_unmut(&w.haushalte[1]));
    }
    #[test]
    fn nur_aufeinanderfolgende_abende() {
        let mut w = Welt::neu(3);
        let h = &mut w.haushalte[0];
        h.stelle_stimmung(-0.5, h.dank(), h.verdrossen());
        for _ in 0..4 {
            w.verdruss();
        }
        let h = &mut w.haushalte[0];
        h.stelle_stimmung(-0.2, h.dank(), h.verdrossen());
        w.verdruss();
        assert_eq!(w.haushalte[0].verdrossen(), 0);
    }
}
