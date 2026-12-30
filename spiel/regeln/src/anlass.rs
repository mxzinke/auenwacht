//! What the market gives the player to decide, as data: what it is, where, how much it presses, until when, and every way out with its
//! price and what comes of it. Nothing here opens a window or asks anybody: the director does, see handelsfrage.rs, and the answer comes
//! back as `Befehl::Anlass`. An occasion that is left alone passes, and the village does the usual thing.
use crate::dank::Zug;
use crate::herren::Herr;
use crate::kasse::Posten;
use crate::markt::{Gast, SPANNE};
use crate::steuer::{PFENNIG, STEUERTAGE};
use crate::{Art::Marktplatz, Ort, Ware, Ware::*, Welt};
use serde::{Deserialize, Serialize};

/// Whoever the valley has dealings with: a neighbour, later another house or a village that has been taken. A list, for more of them may come.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Partner {
    pub id: u32,
    pub name: String,
    /// One of the three old neighbours. His favour is kept in herren.rs, everybody else's here.
    #[serde(default)]
    pub herr: Option<Herr>,
    #[serde(default)]
    pub gunst: i32,
    /// What he pays more for in times of need.
    #[serde(default)]
    pub braucht: Vec<Ware>,
    /// Pennies he owes us for every day, as whoever has been conquered does, and what of it has not been brought yet.
    #[serde(default)]
    pub abgabe: i32,
    #[serde(default)]
    pub offen: i32,
}
fn nachbarn() -> Vec<Partner> {
    let p = |h: Herr, braucht: &[Ware]| Partner { id: h as u32, name: h.name().into(), herr: Some(h), gunst: 0, braucht: braucht.into(), abgabe: 0, offen: 0 };
    vec![p(Herr::Kuno, &[Bretter, Korn, Werkzeug]), p(Herr::Walburga, &[Fisch, Brot, Brennholz]), p(Herr::Ambros, &[Bier, Salzfisch, Stamm])]
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Geschaeft {
    /// A dealer wants to be rid of a whole lot today.
    Posten { haendler: u32, ware: Ware, menge: u16, preis: i32 },
    /// Two of the neighbours are at war, and one of them pays more for a good.
    Nachfrage { partner: u32, feind: u32, ware: Ware, mehr: i32 },
    /// A family cannot pay the tax.
    Schuld { haushalt: u32, taler: i32 },
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Anlass {
    pub id: u32,
    pub was: Geschaeft,
    /// Where one sees it.
    pub ort: Ort,
    /// Game seconds: since when, and when it has passed.
    pub seit: f64,
    pub bis: f64,
}
/// What comes of an answer, beside what changes hands at once.
#[derive(Clone, Debug, PartialEq)]
pub enum Folge {
    /// How somebody thinks of us from now on.
    Gunst(u32, i32),
    /// Families are gladder or grumble.
    Laune(i32),
    /// So many days a load of it brings so many thalers more.
    Preis(Ware, i32, u32),
    /// So many days none of it is sold.
    Bleibt(Ware, u32),
    /// Half of what we would keep for ourselves goes as well.
    Vorrat(Ware),
    /// They still owe it, until so many days from now.
    Aufschub(u32),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Weg {
    pub geht: bool,
    pub preis: Vec<Zug>,
    pub folgen: Vec<Folge>,
}
/// Such a time of dear prices, and how the village stands to it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Teuerung {
    pub partner: u32,
    pub feind: u32,
    pub ware: Ware,
    pub mehr: i32,
    /// The first day on which it is over.
    pub bis: u32,
    /// 0 all we can spare and more, 1 as always, 2 nothing.
    pub wie: u8,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Handel {
    #[serde(default = "nachbarn")]
    pub partner: Vec<Partner>,
    offen: Vec<Anlass>,
    pub teuerung: Option<Teuerung>,
    /// The day the last one began.
    zuletzt: u32,
    /// Once in a market day a dealer clears his wagon. This lot stays at the stall.
    #[serde(default)]
    restposten: Option<(u32, u32)>,
}
impl Default for Handel {
    fn default() -> Self {
        Self { partner: nachbarn(), offen: vec![], teuerung: None, zuletzt: 0, restposten: None }
    }
}
/// A lot costs so many hundredths of what its loads are worth, and has so many of them.
const NACHLASS: i32 = 60;
const LOS: (usize, usize) = (8, 6);
/// One dealer in so many has such a lot, one day in so many brings dear prices, and they last so long.
const MIT_POSTEN: usize = 3;
const TEUER: usize = 4;
const DAUER: u32 = SPANNE + 1;

impl Anlass {
    /// From 0 to 1: the less time is left, the more.
    pub fn draengt(&self, jetzt: f64) -> f32 {
        let schwer = if matches!(self.was, Geschaeft::Schuld { .. }) { 0.5 } else { 0.2 };
        let vorbei = ((jetzt - self.seit) / (self.bis - self.seit).max(1.)).clamp(0., 1.) as f32;
        schwer + (1. - schwer) * vorbei * vorbei
    }
}
impl Welt {
    /// Everything there is to decide about trade and taxes just now. Where only one way is left there is nothing to ask.
    pub fn anlaesse(&self) -> Vec<Anlass> {
        let mut v = self.handel.offen.clone();
        if let Some(h) = self.steuer.fall.filter(|h| self.steuerschuld(*h) > 0) {
            let ort = self.bau(self.heim(h)).map_or([0.; 2], |b| b.tuer());
            let seit = self.steuer.fall_seit;
            v.push(Anlass { id: SCHULD, was: Geschaeft::Schuld { haushalt: h, taler: self.steuerschuld(h) }, ort, seit, bis: seit + SCHULDFRIST });
        }
        // The dealer may have packed up, or somebody has bought it off the wagon.
        let steht_da = |a: &Anlass| match a.was {
            Geschaeft::Posten { haendler, ware, menge, .. } => self.haendler.iter().any(|h| h.id == haendler && h.da && h.wagen[ware] >= menge),
            _ => true,
        };
        v.retain(|a| steht_da(a) && self.anlass_wege(a).iter().filter(|w| w.geht).count() > 1);
        v
    }
    pub fn anlass_wege(&self, a: &Anlass) -> Vec<Weg> {
        let weg = |geht: bool, preis: &[Zug], folgen: &[Folge]| Weg { geht, preis: preis.into(), folgen: folgen.into() };
        match a.was {
            Geschaeft::Posten { ware, menge, preis, .. } => vec![
                weg(self.taler >= preis, &[Zug::Taler(-preis), Zug::Ware(ware, menge as i32)], &[]),
                weg(self.legt_zusammen(preis), &[Zug::Ware(ware, menge as i32)], &[Folge::Laune(-1)]),
                weg(true, &[], &[]),
            ],
            Geschaeft::Nachfrage { partner, feind, ware, mehr } => vec![
                weg(true, &[], &[Folge::Preis(ware, mehr, DAUER), Folge::Vorrat(ware), Folge::Gunst(partner, 1), Folge::Gunst(feind, -1)]),
                weg(true, &[], &[Folge::Preis(ware, mehr, DAUER)]),
                weg(true, &[], &[Folge::Bleibt(ware, DAUER), Folge::Gunst(feind, 1), Folge::Gunst(partner, -1)]),
            ],
            // Where the purse is empty there is nothing to take.
            Geschaeft::Schuld { haushalt, .. } => vec![
                weg(true, &[], &[Folge::Laune(1)]),
                weg(true, &[], &[Folge::Aufschub(crate::steuer::AUFSCHUB)]),
                weg(self.pfaendbar(haushalt) > 0, &[Zug::Taler(self.pfaendbar(haushalt))], &[Folge::Laune(-2)]),
            ],
        }
    }
    /// False if it has passed, or this way is barred. The one answer to it, whether it was given to somebody's face or not.
    pub(crate) fn anlass_antwort(&mut self, id: u32, k: u8) -> bool {
        let Some(a) = self.anlaesse().into_iter().find(|a| a.id == id) else { return false };
        let Some(weg) = self.anlass_wege(&a).into_iter().nth(k as usize).filter(|w| w.geht) else { return false };
        if let Geschaeft::Posten { preis, .. } = a.was
            && k == 1
            && !self.dorf_zahlt(preis)
        {
            return false;
        }
        self.handel.offen.retain(|x| x.id != id);
        let frage = self.frage_zu(id);
        self.anlass_geschieht(&a, k, &weg);
        if let Some(g) = frage {
            self.beschlossen(&g, Some(k));
        }
        true
    }
    fn anlass_geschieht(&mut self, a: &Anlass, k: u8, weg: &Weg) {
        match a.was {
            Geschaeft::Posten { haendler, ware, menge, preis } if k < 2 => {
                if k == 0 {
                    self.bucht(Posten::Einkauf, -preis);
                }
                self.posten_abladen(haendler, ware, menge, preis);
            }
            Geschaeft::Posten { .. } => {}
            Geschaeft::Nachfrage { .. } => {
                if let Some(t) = &mut self.handel.teuerung {
                    t.wie = k;
                }
            }
            Geschaeft::Schuld { haushalt, .. } => {
                // They may be standing before the castle with it already, or be on the way.
                if self.vorfall.as_ref().is_some_and(|v| Welt::winterfrage(v.was) == Some(crate::klein::Frage::Steuer)) {
                    if self.entscheide(k) {
                        return;
                    }
                    self.ende();
                }
                self.schuldspruch(haushalt, k);
            }
        }
        for f in &weg.folgen {
            match *f {
                Folge::Gunst(wer, n) => self.gunst_bei(wer, n),
                Folge::Laune(n) if n != 0 => self.haushalte.iter_mut().for_each(|h| h.laune = (h.laune + LAUNE * n as f32).clamp(-1., 1.)),
                _ => {}
            }
        }
    }
    /// Nobody has said anything: the village does the usual thing.
    pub(crate) fn anlass_vorbei(&mut self, id: u32) {
        self.handel.offen.retain(|a| a.id != id);
        if id == SCHULD {
            self.schuld_halb();
        }
    }
    /// The half of it is let go, and they pay the rest when they can.
    fn schuld_halb(&mut self) {
        let Some(haushalt) = self.steuer.fall else { return };
        let halb = self.haushalt(haushalt).map_or(0, |h| h.schuldet() / 2);
        let leumund = self.regie.leumund;
        self.schuldspruch(haushalt, 1);
        // The lord has said nothing, so nobody has anything to say about him.
        self.regie.leumund = leumund;
        self.haushalte.iter_mut().filter(|h| h.id == haushalt).for_each(|h| h.teilerlass(halb));
    }
    fn gunst_bei(&mut self, wer: u32, n: i32) {
        let Some(p) = self.handel.partner.iter_mut().find(|p| p.id == wer) else { return };
        match p.herr {
            Some(h) => self.gunst(h, n),
            None => p.gunst = (p.gunst + n).clamp(-3, 5),
        }
    }
    pub fn partner(&self, id: u32) -> Option<&Partner> {
        self.handel.partner.iter().find(|p| p.id == id)
    }
    /// Thalers more for a load of it while somebody is in need.
    pub(crate) fn teuerung(&self, w: Ware) -> i32 {
        self.handel.teuerung.as_ref().filter(|t| t.ware == w && t.wie < 2 && self.tag() < t.bis).map_or(0, |t| t.mehr)
    }
    /// How the village stands to that good just now.
    pub(crate) fn teuer_wie(&self, w: Ware) -> u8 {
        self.handel.teuerung.as_ref().filter(|t| t.ware == w && self.tag() < t.bis).map_or(1, |t| t.wie)
    }
    pub(crate) fn anlass_stunde(&mut self, h: u32) {
        let jetzt = self.zeit;
        // What is on the table stays until it is answered, or until the director takes it away.
        let gefragt: Vec<u32> = self.gelegenheiten().iter().filter_map(|g| g.quelle).collect();
        self.handel.offen.retain(|a| a.bis > jetzt || gefragt.contains(&a.id));
        let tag = self.tag();
        if self.handel.teuerung.as_ref().is_some_and(|t| t.bis <= tag) {
            self.handel.teuerung = None;
        }
        if self.steuer.fall.is_some() && self.vorfall.is_none() && !gefragt.contains(&SCHULD) && jetzt > self.steuer.fall_seit + SCHULDFRIST {
            self.schuld_halb();
        }
        if h == 5 {
            self.handel.partner.iter_mut().for_each(|p| p.offen += p.abgabe);
        }
        // Somebody has carried it here along with his own goods.
        if h == 12 && self.haendler.iter().any(|h| h.da) {
            let n: i32 = self.handel.partner.iter_mut().map(|p| std::mem::take(&mut p.offen)).sum();
            if n > 0 {
                self.fremdes_geld(n);
                self.einzahlen(Posten::Abgaben, n);
            }
        }
        if h == 8 && self.hat(Marktplatz) && self.handel.teuerung.is_none() && tag >= self.handel.zuletzt + 2 * DAUER && self.tageslos(tag, 80).is_multiple_of(TEUER) {
            self.teuerung_beginnen(tag);
        }
        if (9..13).contains(&h) {
            self.posten_anbieten(tag);
        }
    }
    fn teuerung_beginnen(&mut self, tag: u32) {
        let n = self.handel.partner.len();
        if n < 2 {
            return;
        }
        let k = self.tageslos(tag, 81) % n;
        let feind = self.handel.partner[(k + 1 + self.tageslos(tag, 82) % (n - 1)) % n].id;
        let p = &self.handel.partner[k];
        // Only of what we have something to give.
        let Some(&ware) = p.braucht.iter().max_by_key(|w| self.bestand(**w) as i32 * w.wert()).filter(|w| self.bestand(**w) > 6) else { return };
        let mehr = 1 + (ware.wert() + 1) / 3;
        let partner = p.id;
        self.handel.zuletzt = tag;
        self.handel.teuerung = Some(Teuerung { partner, feind, ware, mehr, bis: tag + DAUER, wie: 1 });
        self.anbieten(Geschaeft::Nachfrage { partner, feind, ware, mehr }, self.bau(self.marktort()).map_or([0.; 2], |b| b.ort), 1.4);
    }
    /// A dealer who has just set up his stall, and what he would rather not take home again.
    fn posten_anbieten(&mut self, tag: u32) {
        let hat_schon = |a: &Anlass, id: u32| matches!(a.was, Geschaeft::Posten { haendler, .. } if haendler == id);
        for i in 0..self.haendler.len() {
            let h = &self.haendler[i];
            let (id, los) = (h.id, self.tageslos(tag, 60 + h.gast as u32));
            if !h.da || h.gefragt || h.gast == Gast::Kraemer && !self.hat(Marktplatz) {
                continue;
            }
            let ort = h.platz;
            let v: Vec<Ware> = h.gast.bringt().iter().map(|b| b.0).filter(|w| !matches!(w, Waffen | Glas | Brennholz)).collect();
            self.haendler[i].gefragt = true;
            if !los.is_multiple_of(MIT_POSTEN) || self.handel.offen.iter().any(|a| hat_schon(a, id)) {
                continue;
            }
            let ware = v[los / 7 % v.len()];
            let menge = (LOS.0 + los / 31 % LOS.1) as u16;
            let menge = if ware.wert() > 5 { menge / 2 } else { menge };
            let preis = (menge as i32 * ware.wert() * NACHLASS / 100).max(2);
            self.haendler[i].wagen[ware] += menge;
            self.anbieten(Geschaeft::Posten { haendler: id, ware, menge, preis }, ort, 0.25);
        }
    }
    /// Only on the market sheet. Nobody leaves the stall to put this before the lord.
    pub fn restposten(&self, id: u32) -> bool {
        self.handel.restposten.is_some_and(|(nr, _)| nr == id)
    }
    /// On his way home he would rather have thalers than a full wagon. Only what is actually left,
    /// never something ordered, borrowed, or bought off our people. No second lot from the morning.
    pub(crate) fn raeumt_aus(&mut self) {
        use crate::leute::{Haltung, Rolle, Tun, Wirkung};
        let tag = self.tag();
        if !(13. ..15.5).contains(&self.stunde()) || self.handel.restposten.is_some_and(|(_, t)| t == tag) || self.haendler.is_empty() || self.jahrmarkt() {
            return;
        }
        for h in &self.haendler {
            if !h.da || h.geschlafen || self.leiht(h) || self.tageslos(tag, 60 + h.gast as u32).is_multiple_of(MIT_POSTEN) {
                continue;
            }
            let Some(i) = self.leute.iter().position(|m| m.rolle == Rolle::Haendler(h.id) && m.tauglich() && m.drin.is_none() && m.haltung == Haltung::Verkaufen) else { continue };
            let rest = h
                .gast
                .bringt()
                .iter()
                .filter_map(|&(w, _)| {
                    let n = h.wagen[w];
                    if n < 4 || h.auftrag[w as usize] > 0 || h.gehandelt[w as usize] != 0 || h.gast.will().contains(&w) || matches!(w, Waffen | Glas | Brennholz) {
                        return None;
                    }
                    let preis = (n as i32 * w.wert() * NACHLASS / 100).max(2);
                    (preis <= self.taler && preis < n as i32 * self.kaufpreis(h, w)).then_some((w, n, preis))
                })
                .min_by_key(|&(w, _, _)| self.bestand(w));
            let Some((ware, menge, preis)) = rest else { continue };
            let (haendler, ort) = (h.id, h.platz);
            let tu = |h| Tun::Tu(h, crate::schritte::dauer(h), Wirkung::Nichts);
            let m = &mut self.leute[i];
            m.plan.extend([tu(Haltung::Rufen), tu(Haltung::Zeigen), tu(Haltung::Verkaufen), tu(Haltung::Rufen)]);
            let rest = 17. / 24. - (self.uhr() / crate::TAG as f64).fract();
            self.anbieten(Geschaeft::Posten { haendler, ware, menge, preis }, ort, rest);
            self.handel.restposten = Some((self.naechste, tag));
            return;
        }
    }
    fn anbieten(&mut self, was: Geschaeft, ort: Ort, tage: f64) {
        self.naechste += 1;
        self.handel.offen.push(Anlass { id: self.naechste, was, ort, seit: self.zeit, bis: self.zeit + tage * crate::TAG as f64 });
    }
    /// Whether the families could pay that much between them.
    fn legt_zusammen(&self, taler: i32) -> bool {
        self.steuer.kasten + self.haushalte.iter().map(|h| h.beutel() / 3).sum::<i32>() >= taler * PFENNIG * 5 / 4
    }
}
/// How much gladder one step makes every family.
pub(crate) const LAUNE: f32 = 0.06;
/// So long a family waits for an answer.
const SCHULDFRIST: f64 = STEUERTAGE as f64 * crate::TAG as f64;
/// There is only one of these at a time.
pub const SCHULD: u32 = u32::MAX;

#[test]
fn restposten_nur_am_stand_und_nur_bis_feierabend() {
    use crate::leute::{Haltung, Rolle};
    let mut w = Welt::neu(1);
    let gast = Gast::Kraemer;
    let tag = (4..40)
        .find(|&t| {
            w.zeit = (t as f64 + 14. / 24.) * crate::TAG as f64;
            !w.jahrmarkt() && !w.tageslos(t, 60 + gast as u32).is_multiple_of(MIT_POSTEN)
        })
        .unwrap();
    w.anreise = vec![(gast, w.zeit)];
    w.markt_vorbereiten(10);
    let h = &mut w.haendler[0];
    h.da = true;
    h.wagen = crate::Vorrat::von(&[(Kohl, 8), (Eisen, 10)]);
    h.auftrag[Eisen as usize] = 10;
    let m = w.leute.iter_mut().find(|m| m.rolle == Rolle::Haendler(h.id)).unwrap();
    (m.ort, m.haltung) = (h.platz, Haltung::Verkaufen);
    w.taler = 100;
    w.geld_zaehlen();
    w.raeumt_aus();
    let angebot = w.anlaesse().pop().unwrap();
    let Geschaeft::Posten { ware: Kohl, menge: 8, preis, .. } = angebot.was else { panic!("{angebot:?}") };
    let mut laesst = w.clone();
    laesst.takt += 10000;
    laesst.regie_sekunde();
    assert!(laesst.gelegenheiten().iter().all(|g| g.quelle != Some(angebot.id)));
    assert!(laesst.regie.wartet.iter().all(|g| g.quelle != Some(angebot.id)));
    laesst.zeit = (tag as f64 + 17. / 24.) * crate::TAG as f64;
    laesst.anlass_stunde(17);
    assert!(laesst.befehl(crate::Befehl::Anlass(angebot.id, 0)).is_err());
    assert_eq!(laesst.haendler[0].wagen[Kohl], 8);
    w.befehl(crate::Befehl::Anlass(angebot.id, 0)).unwrap();
    assert_eq!((w.taler, w.haendler[0].wagen[Kohl]), (100 - preis, 0));
    assert!(w.dinge.iter().any(|d| d.ware == Kohl && d.menge == 8));
    w.geldbilanz().unwrap();
}
