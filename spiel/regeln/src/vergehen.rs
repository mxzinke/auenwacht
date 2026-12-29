//! What our own people get up to. Every offence has a cause in the village: while it holds the pressure grows, faster under a lord nobody
//! likes, and without it nothing ever happens. Then there is a trace, somebody talks of it, and the lord may look into it and judge.
//! Nothing here throws dice. Who is let off tells others, who is punished frightens them, and if all of it goes unpunished they become a band.
use crate::bauen::Art;
use crate::chronik::Danach;
use crate::gelegenheit::{Drang, FREUNDE, Fall, Folge, Gelegenheit, Ruf, Seite, Urteil, Weg};
use crate::kasse::Posten;
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::requisit::Zutat;
use crate::steuer::PFENNIG;
use crate::welt::Was;
use crate::{Ort, Ware, Welt, abstand};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Untat {
    /// Food out of the store.
    Mundraub,
    /// A hand in the chest.
    Kasse,
    /// Thin beer and light weights on the market.
    Pansch,
    /// What the lord has kept back goes away by night.
    Schwarz,
    Schlaegerei,
    /// A house that cannot stand the lord breaks what others work with.
    Sabotage,
}
use Untat::*;
impl Untat {
    pub const ALLE: [Untat; 6] = [Mundraub, Kasse, Pansch, Schwarz, Schlaegerei, Sabotage];
    /// Done where everybody can see it: nobody has to lie in wait.
    pub fn offen(self) -> bool {
        self == Schlaegerei
    }
    /// The hour it happens.
    fn stunden(self) -> std::ops::Range<u32> {
        match self {
            Pansch => 10..16,
            Schlaegerei => 19..23,
            _ => 1..4,
        }
    }
    /// How much the pressure grows in an hour in which the cause holds: at one it happens. Markets and evenings are short.
    fn waechst(self) -> f32 {
        match self {
            Mundraub => 0.6 / 24.,
            Kasse | Schwarz => 0.4 / 24.,
            Sabotage => 0.3 / 24.,
            Pansch => 1. / 6.,
            Schlaegerei => 1. / 5.,
        }
    }
    fn dinge(self) -> &'static [Zutat] {
        match self {
            Mundraub => &[Zutat::Topf, Zutat::Kaese, Zutat::Knochen, Zutat::Deckel],
            Kasse => &[Zutat::Muenze, Zutat::Muenze, Zutat::Muenze],
            Pansch => &[Zutat::Eimer, Zutat::Pfuetze],
            Schwarz => &[Zutat::Kohl, Zutat::Band, Zutat::Schuh],
            Schlaegerei => &[Zutat::Schemel, Zutat::Hut, Zutat::Schuh],
            Sabotage => &[Zutat::Hammer, Zutat::Brett, Zutat::Brettchen],
        }
    }
}
/// How far the lord is with it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Stand {
    /// It has happened, and nobody has said anything yet.
    Frisch,
    Spur,
    /// Somebody lies in wait; something tasty lies there.
    Wache,
    Koeder,
    /// The lord points at somebody.
    Verdacht,
    Urteil,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Vergehen {
    pub tat: Untat,
    pub taeter: u32,
    pub haus: u32,
    /// Who has found it and talks of it.
    pub melder: u32,
    pub ort: Ort,
    /// What is gone, and what it was worth in thalers.
    pub ware: Option<(Ware, u16)>,
    pub taler: i32,
    /// The day it happened, and the hour from which on it is told or caught.
    pub tag: u32,
    pub reif: f64,
    pub stand: Stand,
    /// Whom the lord may point at. The true one is always among them.
    pub verdacht: Vec<u32>,
    pub beschuldigt: Option<u32>,
    /// Caught at it, or seen by somebody who says so.
    pub sicher: bool,
    pub wache: Option<u32>,
    /// Footprints from there to the door of whoever it was.
    pub spur: Vec<Ort>,
    pub nr: u32,
}
/// One of them, and what became of it: None if nobody ever got to the bottom of it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Akte {
    pub tat: Untat,
    pub haus: u32,
    pub urteil: Option<u8>,
    pub tag: u32,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Verbannt {
    pub name: String,
    pub wer: Wer,
    pub gesicht: u8,
    pub tag: u32,
    pub da: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Buch {
    pub offen: Option<Vergehen>,
    /// How near each of the six is, from 0 to 1.
    pub druck: [f32; 6],
    /// Below zero they are afraid, above it they think it pays.
    pub lockt: f32,
    pub akten: Vec<Akte>,
    /// Who stands at the pillory, and on which day.
    pub pranger: Option<(u32, u32)>,
    /// Who is on his way out of the valley.
    pub geht: Vec<u32>,
    /// A thief in the pay of the lord: one of ours, or 0 for somebody out of the wood.
    pub kundschafter: Option<u32>,
    pub verbannte: Vec<Verbannt>,
    /// The band they have become, its leader, and when it was spoken of last.
    pub bande: Option<u32>,
    pub anfuehrer: String,
    pub bande_seit: u32,
    /// What went unpunished before this day has had its consequence.
    pub zaehlt_ab: u32,
    /// The wrong one was punished: his house, both names, and the day it comes out.
    pub irrtum: Option<(u32, String, u32)>,
}
/// What is told about it, see bild/src/texte/vergehen.rs.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Kunde {
    /// {n} was punished, and it was {a}.
    Wahrheit,
    /// {n} leads a band in the wood.
    Bande,
    /// Banished, and back with the robbers.
    Wiedersehen,
    /// The scout has sent a thief home.
    Kundschafter,
}

/// Food for fewer suppers than this is short.
const KNAPP: f32 = 4.;
const HOHE_STEUER: u8 = 15;
/// One guard keeps an eye on so many people.
const JE_WACHE: usize = 20;
const IM_BLICK: f32 = 20.;
/// Days of peace after each, and until the same family has another one.
const RUHE: u32 = 3;
const FAMILIE: u32 = 8;
/// So many that went unpunished within so many days make a band.
const BANDE: usize = 3;
const GEDAECHTNIS: u32 = 12;
/// What a band is paid to go, and its leader to change sides.
pub const SCHWEIGEGELD: i32 = 10;
pub const HANDGELD: i32 = 15;
/// What the scout gets.
const DIENSTGELD: i32 = 3;
/// What it does to every heart if the wrong one was punished, and to his house on top.
pub const IRRTUM: f32 = -0.15;
const IRRTUM_HAUS: f32 = -0.3;
const FINGER: [&str; 5] = ["Der rote Rolf", "Schlawiner-Sepp", "Die flinke Frieda", "Der krumme Kaspar", "Hinkebein-Hannes"];

/// The ways, as `Folge::Eigen` knows them.
const ZEUGE: u16 = 1;
const WACHE: u16 = 2;
const KOEDER: u16 = 3;
const ZEIGEN: u16 = 4;
const LASSEN: u16 = 5;
const VERSANDET: u16 = 6;
const AUF: u16 = 10;
const SPRUCH: u16 = 20;
const JAGEN: u16 = 30;
const SCHMIEREN: u16 = 31;
const ANWERBEN: u16 = 32;
/// The questions: a trace, whom to point at, the verdict on one who was caught, the verdict on one who denies it, the band.
pub const SPUR: u8 = 0;
pub const VERDACHT: u8 = 10;
pub const URTEIL: u8 = 20;
pub const LEUGNET: u8 = 26;
/// The cheese again, for somebody who wears no breeches.
pub const ROCK: u8 = 27;
pub const RAEUBER: u8 = 30;
/// The six verdicts.
pub const LAUFEN: u8 = 0;
pub const ERSETZEN: u8 = 1;
pub const BUSSE: u8 = 2;
pub const PRANGER: u8 = 3;
pub const VERBANNEN: u8 = 4;
pub const DIENST: u8 = 5;

fn tu(h: Haltung) -> Tun {
    Tun::Tu(h, crate::schritte::dauer(h), Wirkung::Nichts)
}
fn steht(sekunden: f32) -> Tun {
    Tun::Tu(Haltung::Stehen, sekunden, Wirkung::Nichts)
}
impl Welt {
    /// Enough guards for so many people.
    fn bewacht(&self) -> bool {
        let wachen = self.dorf().filter(|m| self.ist_wache(m)).count();
        wachen * JE_WACHE >= self.dorf().filter(|m| m.tot.is_none()).count()
    }
    fn wache_bei(&self, o: Ort) -> bool {
        self.dorf().any(|m| self.ist_wache(m) && abstand(m.posten.unwrap_or(m.ort), o) < IM_BLICK)
    }
    /// Two houses that are at each other's throats.
    fn zerstritten(&self) -> Option<(u32, u32)> {
        let offen = self.regie.bande.iter().filter(|x| x.2 <= -FREUNDE * 0.75).min_by(|a, b| a.2.total_cmp(&b.2)).map(|x| (x.0, x.1));
        offen.or_else(|| {
            let mut v = self.haushalte.iter().filter(|h| h.zank > 0.).map(|h| h.id);
            v.next().zip(v.next())
        })
    }
    fn gesperrtes(&self) -> Option<Ware> {
        Ware::ALLE.into_iter().filter(|&w| self.steuer.gesperrt[w as usize] && self.bestand(w) >= 2).max_by_key(|&w| (self.bestand(w), w as u8))
    }
    fn markt_unbewacht(&self) -> bool {
        let markt = self.bauten.iter().find(|b| b.art == Art::Marktplatz && b.fertig());
        markt.is_some_and(|b| !self.bewacht() && !self.wache_bei(b.ort))
    }
    fn schenke(&self) -> Option<&crate::Bau> {
        self.bauten.iter().find(|b| b.art == Art::Taverne && b.fertig() && b.lager[Ware::Bier] > 0)
    }
    /// Whether the village gives cause for it just now. Whoever takes the cause away has peace.
    pub fn anlass_zur_tat(&self, tat: Untat) -> bool {
        match tat {
            Mundraub => self.essen_reicht() < KNAPP && !self.bewacht() && Ware::ALLE.iter().any(|&w| w.essbar() && self.bestand(w) > 0),
            Kasse => (self.steuer.satz >= HOHE_STEUER || self.sold_offen()) && self.taler >= 20 && !self.bewacht(),
            Pansch => !self.haendler.is_empty() && self.markt_unbewacht(),
            Schwarz => self.gesperrtes().is_some() && !self.bewacht(),
            Schlaegerei => self.zerstritten().is_some() && self.schenke().is_some_and(|b| !self.wache_bei(b.ort)) && !self.bewacht(),
            Sabotage => self.grollt().is_some(),
        }
    }
    /// The house that likes the lord least, if it is that bad.
    fn grollt(&self) -> Option<u32> {
        let h = self.haushalte.iter().filter(|h| !h.koffer && (h.dank < -0.25 || h.laune < -0.35) && self.haus_frei(h.id));
        h.min_by(|a, b| (a.laune + a.dank).total_cmp(&(b.laune + b.dank)).then(a.id.cmp(&b.id))).map(|h| h.id)
    }
    /// Not the same family over and over.
    fn haus_frei(&self, h: u32) -> bool {
        let tag = self.tag();
        !self.nur_kinder(h) && self.vergehen.akten.iter().all(|a| a.haus != h || a.tag + FAMILIE <= tag)
    }
    fn kann_es(&self, m: &Mensch) -> bool {
        m.id != 0
            && m.rolle == Rolle::Dorf
            && m.wer != Wer::Kind
            && m.tauglich()
            && !self.ist_wache(m)
            && !self.liegt_im_sterben(m)
            && self.vergehen.kundschafter != Some(m.id)
            && self.vergehen.pranger.is_none_or(|p| p.0 != m.id)
            && !self.vergehen.geht.contains(&m.id)
    }
    /// Who would do it: whoever is hungriest and likes the lord least.
    fn wer_tut_es(&self, tat: Untat) -> Option<u32> {
        let aus = |h: u32| self.dorf().filter(|m| m.haushalt == h && self.kann_es(m)).map(|m| m.id).max();
        match tat {
            Sabotage => self.grollt().and_then(aus),
            Schlaegerei => self.zerstritten().and_then(|(a, b)| [a, b].into_iter().filter(|&h| self.haus_frei(h)).find_map(aus)),
            _ => {
                let not = |h: &crate::welt::Haushalt| h.hunger - h.laune - h.dank - if tat == Kasse { h.beutel as f32 / (50 * PFENNIG) as f32 } else { 0. };
                let mut v: Vec<_> = self.haushalte.iter().filter(|h| !h.koffer && h.dank < 0.25 && self.haus_frei(h.id)).collect();
                v.sort_by(|a, b| not(b).total_cmp(&not(a)).then(a.id.cmp(&b.id)));
                v.into_iter().find_map(|h| aus(h.id))
            }
        }
    }
    /// How fast it grows under this lord: hardly at all if they are fond of him.
    fn versuchung(&self) -> f32 {
        let fern = (1.1 - self.beliebtheit() / 100.).max(0.);
        2.2 * fern * fern * (1. + self.vergehen.lockt).max(0.3) * self.vergehen_faktor() * if self.vergehen.kundschafter.is_some() { 0.7 } else { 1. }
    }
    fn stiller_tag(&self) -> bool {
        !self.ohne_vorfaelle && !self.regie_ruht() && !self.nur_kinder_da() && !self.schonfrist() && !self.wird_gelehrt()
    }
    /// Every hour: what grows, what happens, what comes to light.
    pub(crate) fn vergehen_stunde(&mut self, h: u32) {
        let tag = self.tag();
        if h == 0 {
            self.vergehen.lockt *= 0.9;
            self.vergehen.akten.retain(|a| a.tag + 2 * GEDAECHTNIS > tag);
        }
        self.kundschaft(h);
        self.bande_stunde(h);
        if (9..18).contains(&h) && !self.regie_ruht() {
            self.wahrheit();
        }
        for tat in Untat::ALLE {
            let k = tat as usize;
            let uhr = !matches!(tat, Pansch | Schlaegerei) || tat.stunden().contains(&h);
            if uhr {
                let da = self.anlass_zur_tat(tat);
                // Dealers come and go. As long as nobody watches the market, whoever has tried it a little goes on the next time.
                let bleibt = tat == Pansch && self.markt_unbewacht();
                let druck = self.vergehen.druck[k];
                self.vergehen.druck[k] = match (da, bleibt) {
                    (true, _) => (druck + tat.waechst() * self.versuchung()).min(1.),
                    (false, true) => druck,
                    // An hour of plenty does not make up for days without.
                    _ => (druck - 0.1).max(0.),
                };
            }
        }
        let letzte = self.vergehen.akten.iter().map(|a| a.tag).max();
        if self.vergehen.offen.is_some() || !self.stiller_tag() || letzte.is_some_and(|t| t + RUHE > tag) {
            return;
        }
        // Whatever has not been for the longest time, and the same thing twice running only when nothing else has come up for a while.
        let zuletzt = |t: Untat| self.vergehen.akten.iter().rfind(|a| a.tat == t).map(|a| a.tag);
        let nochmal = |t: Untat| letzte.is_some_and(|l| zuletzt(t) == Some(l) && l + 2 * RUHE > tag);
        let reif = |&t: &Untat| self.vergehen.druck[t as usize] >= 1. && t.stunden().contains(&h) && !nochmal(t) && self.anlass_zur_tat(t);
        let dran = Untat::ALLE.into_iter().filter(reif).min_by_key(|&t| zuletzt(t));
        if let Some(t) = dran {
            self.begehen(t);
        }
    }
    /// It happens. Whoever looks at the right moment sees somebody at it.
    pub fn begehen(&mut self, tat: Untat) -> bool {
        let Some(taeter) = self.wer_tut_es(tat) else { return false };
        let haus = self.wer(taeter).map_or(0, |m| m.haushalt);
        let vorrat = |w: &Self, geht: &dyn Fn(Ware) -> bool| {
            let v = w.bauten.iter().filter(|b| b.fertig() && b.art.lager()).flat_map(|b| b.lager.paare().map(move |(x, _)| (b, x)));
            v.filter(|(b, x)| geht(*x) && w.uebrig(b, *x) > 0).map(|(b, x)| (w.uebrig(b, x), b.id, x)).max_by_key(|x| (x.0, x.1))
        };
        let mut ware = None;
        let taler;
        let ort = match tat {
            Mundraub | Schwarz => {
                let sperre = self.gesperrtes();
                let Some((n, b, w)) = vorrat(self, &|x| if tat == Mundraub { x.essbar() } else { Some(x) == sperre }) else { return false };
                let n = n.min(3);
                let Some(b) = self.bau_mut(b) else { return false };
                b.lager[w] -= n;
                let o = b.tuer();
                self.verbrauche(w, n);
                (ware, taler) = (Some((w, n)), (w.wert() * n as i32).clamp(1, 8));
                o
            }
            Kasse => {
                taler = (self.taler / 5).clamp(1, 8);
                self.bucht_innen(Posten::Dank, -taler);
                self.beutel_mut(haus, taler * PFENNIG);
                self.bauten[0].tuer()
            }
            Pansch => {
                taler = 2;
                let n = self.steuer.kasten.clamp(0, taler * PFENNIG);
                self.steuer.kasten -= n;
                self.beutel_mut(haus, n);
                let id = self.marktort();
                self.bau(id).map_or([0.; 2], |b| b.tuer())
            }
            Schlaegerei => {
                taler = 3;
                if let Some((a, b)) = self.zerstritten() {
                    self.verbinde(a, b, -0.1);
                }
                self.schenke().map_or([0.; 2], |b| b.tuer())
            }
            Sabotage => {
                taler = 3;
                // Where people work with good tools, or else at any door; the castle comes last.
                let lohnt = |b: &crate::Bau| (b.art != Art::Burg, b.art.plan().haende > 0 && !matches!(b.art, Art::Schmiede | Art::Wachturm));
                let b = self.bauten.iter_mut().filter(|b| b.fertig());
                let Some(b) = b.max_by(|a, b| lohnt(a).cmp(&lohnt(b)).then(a.geschirr.total_cmp(&b.geschirr)).then(b.id.cmp(&a.id))) else { return false };
                let (heil, o) = (b.geschirr > 0., b.tuer());
                b.geschirr = 0.;
                // Where nobody has good tools yet it hits the boards.
                if !heil && let Some((n, b, w)) = vorrat(self, &|x| x == Ware::Bretter) {
                    let n = n.min(2);
                    if let Some(b) = self.bau_mut(b) {
                        b.lager[w] -= n;
                    }
                    self.verbrauche(w, n);
                }
                o
            }
        };
        let ort = self.im_freien(ort, 0.7);
        let tuer = self.vor_der_tuer(haus);
        // Prints along the way home: both ends of it, in the middle others have walked over them.
        let weg = self.karte.suche(ort, tuer).unwrap_or_default();
        let mut spur = vec![];
        let mut von = ort;
        for p in weg {
            let l = abstand(von, p);
            let n = (l / 0.62) as usize;
            spur.extend((0..n).map(|k| [von[0] + (p[0] - von[0]) * k as f32 * 0.62 / l, von[1] + (p[1] - von[1]) * k as f32 * 0.62 / l]));
            von = p;
        }
        if spur.len() > 72 {
            spur.drain(44..spur.len() - 28);
        }
        let nr = self.szenennummer();
        for (k, &d) in tat.dinge().iter().enumerate() {
            // No puddle on frozen ground.
            if d.natur().is_some_and(|n| !self.es_gibt(n)) {
                continue;
            }
            let w = k as f32 * 2.1 + nr as f32;
            let o = [ort[0] + (0.5 + 0.35 * k as f32) * w.sin(), ort[1] + (0.5 + 0.35 * k as f32) * w.cos()];
            let o = if self.karte.frei(o) { o } else { ort };
            self.spur_legen(d, nr, k as u8, o);
        }
        let suchend = if tat == Schlaegerei { Haltung::Abwehr } else { Haltung::Heben };
        self.rufe(taeter, vec![Tun::Geh(ort), Tun::Schau(tuer), steht(0.8), Tun::Tu(suchend, 2.4, Wirkung::Nichts), Tun::Renn(tuer), Tun::Schau(ort), tu(Haltung::Zeigen)]);
        self.vergehen.druck[tat as usize] = 0.;
        let reif = self.zeit + if tat.offen() || tat == Pansch { 0.6 } else { 4.5 } * (crate::TAG / 24.) as f64;
        self.vergehen.offen = Some(Vergehen {
            tat,
            taeter,
            haus,
            melder: 0,
            ort,
            ware,
            taler,
            tag: self.tag(),
            reif,
            stand: Stand::Frisch,
            verdacht: vec![],
            beschuldigt: None,
            sicher: false,
            wache: None,
            spur,
            nr,
        });
        true
    }
    fn beutel_mut(&mut self, haus: u32, pfennig: i32) {
        match self.haushalte.iter_mut().find(|h| h.id == haus) {
            Some(h) => h.beutel += pfennig,
            None => self.steuer.kasten += pfennig,
        }
    }
    /// The things that lie about while nobody has got to the bottom of it.
    pub(crate) fn spurnummer(&self) -> Option<u32> {
        self.vergehen.offen.as_ref().map(|v| v.nr)
    }
    /// Who has it on their conscience, for whoever looks into their head.
    pub fn schlechtes_gewissen(&self, mensch: u32) -> bool {
        self.vergehen.offen.as_ref().is_some_and(|v| v.taeter == mensch)
    }
    /// Whom this way points at.
    pub fn verdaechtig(&self, g: &Gelegenheit, k: usize) -> Option<&Mensch> {
        let v = self.vergehen.offen.as_ref().filter(|_| matches!(g.was, Fall::Vergehen(VERDACHT..URTEIL)))?;
        self.wer(*v.verdacht.get(k)?)
    }
    /// Once a second.
    pub(crate) fn vergehen_sekunde(&mut self) {
        self.am_pranger();
        self.hinaus();
        let Some(v) = self.vergehen.offen.clone() else { return };
        // Dead, ill for good or gone: then it stays a riddle.
        if self.wer(v.taeter).is_none_or(|m| m.tot.is_some() || m.fort) || v.beschuldigt.is_some_and(|b| self.wer(b).is_none_or(|m| m.tot.is_some() || m.fort)) {
            self.frage_weg();
            self.vergehen.offen = None;
            return;
        }
        if self.takt / 10 % 45 == 7 {
            self.tut_unschuldig(&v);
        }
        if v.stand == Stand::Wache {
            self.liegt_auf_der_lauer(&v);
        }
        if self.zeit < v.reif || self.regie_ruht() || self.takt / 10 % 5 != 0 {
            return;
        }
        match v.stand {
            Stand::Frisch => {
                self.stand(Stand::Spur);
                self.fragt_nach();
            }
            Stand::Wache | Stand::Koeder => self.ertappt(&v),
            // The question may have got lost: somebody fell ill, or there was no room for it.
            _ => self.fragt_nach(),
        }
    }
    fn stand(&mut self, s: Stand) {
        if let Some(v) = &mut self.vergehen.offen {
            v.stand = s;
        }
    }
    fn frage_weg(&mut self) {
        let meine = |g: &Gelegenheit| matches!(g.was, Fall::Vergehen(k) if k < RAEUBER);
        self.regie.offen.retain(|g| !meine(g));
        self.regie.wartet.retain(|g| !meine(g));
    }
    /// Looks to the left, looks to the right, and waves a little too kindly.
    fn tut_unschuldig(&mut self, v: &Vergehen) {
        let Some(m) = self.wer(v.taeter).filter(|m| m.drin.is_none() && Self::rufbar(m) && self.nichts_vor(m)) else { return };
        if !(6. ..21.).contains(&self.stunde()) || m.plan.len() > 3 || self.regie.offen.iter().any(|g| g.mensch == m.id) {
            return;
        }
        let (o, b) = (m.ort, m.blick);
        let nach = |d: f32| Tun::Schau([o[0] + 3. * (b + d).sin(), o[1] + 3. * (b + d).cos()]);
        self.rufe(v.taeter, vec![nach(1.6), steht(0.9), nach(-1.6), steht(0.9), nach(0.), tu(Haltung::Winken)]);
    }
    /// Brings the question that belongs to where it stands, unless it is there already.
    fn fragt_nach(&mut self) {
        let Some(v) = self.vergehen.offen.clone() else { return };
        let da = |g: &Gelegenheit| matches!(g.was, Fall::Vergehen(k) if k < RAEUBER);
        if self.regie.offen.iter().chain(&self.regie.wartet).any(da) {
            return;
        }
        let nah = self.helfer(v.ort, &[v.taeter, v.beschuldigt.unwrap_or(0)]);
        let fremd = |id: &u32| self.wer(*id).is_some_and(|m| m.haushalt != v.haus && self.ansprechbar(m));
        let Some(melder) = Some(v.melder).filter(|m| *m != 0 && fremd(m)).or_else(|| nah.into_iter().find(fremd)) else { return };
        let mensch = |w: &mut Self| {
            if let Some(x) = &mut w.vergehen.offen {
                x.melder = melder;
            }
        };
        mensch(self);
        let k = v.tat as u8;
        let eigen = |n: u16| Weg::neu(&[Folge::Eigen(n)]);
        let g = match v.stand {
            Stand::Spur => {
                let mut g = Gelegenheit::neu(Fall::Vergehen(SPUR + k), melder).bei(v.ort).weg(eigen(ZEUGE));
                if !v.tat.offen() {
                    let koeder = self.koeder().map_or(Weg::default().kostet(2), |w| Weg::default().gibt(w, 1));
                    g = g.weg(eigen(WACHE)).weg(Weg { folgen: vec![Folge::Eigen(KOEDER)], ..koeder });
                }
                g.weg(eigen(ZEIGEN)).weg(eigen(LASSEN)).sonst(&[Folge::Eigen(VERSANDET)])
            }
            Stand::Verdacht => {
                let verdacht = if v.verdacht.len() > 1 { v.verdacht.clone() } else { self.verdaechtige(&v, melder, 3) };
                let namen: Vec<String> = std::iter::once(melder).chain(verdacht.iter().copied()).filter_map(|i| self.wer(i)).map(|m| m.name.clone()).collect();
                let mut g = Gelegenheit::neu(Fall::Vergehen(VERDACHT + k), melder).bei(v.ort).sonst(&[Folge::Eigen(VERSANDET)]);
                for i in 0..verdacht.len() {
                    g = g.weg(eigen(AUF + i as u16));
                }
                g.namen = namen.join("|");
                if let Some(x) = &mut self.vergehen.offen {
                    x.verdacht = verdacht;
                }
                g.weg(eigen(LASSEN))
            }
            Stand::Urteil => {
                let Some(b) = v.beschuldigt else { return self.stand(Stand::Spur) };
                if self.wer(b).is_none_or(|m| !self.ansprechbar(m)) {
                    return;
                }
                self.urteilsfrage(&v, b, melder)
            }
            _ => return,
        };
        // It has happened already: after the pause everybody keeps, but before all the rest.
        self.anmelden(g.drang(Drang::Bald));
    }
    /// The six verdicts, with what each does to his house, to the one who found it and to all of them.
    fn urteilsfrage(&self, v: &Vergehen, b: u32, melder: u32) -> Gelegenheit {
        let gnade = self.gnaden();
        let mild = 0.25 / (1 + gnade) as f32;
        let mut laufen = vec![Folge::Dank(Seite::Er, mild), Folge::Ruf(Ruf::Mild)];
        if gnade == 0 {
            laufen.push(Folge::DankAllen(0.04));
        }
        let was = match v.tat {
            _ if !v.sicher => LEUGNET,
            Mundraub if self.wer(b).is_some_and(|m| m.wer == Wer::Frau) => ROCK,
            t => URTEIL + t as u8,
        };
        let spruch = |k: u8, mut f: Vec<Folge>| {
            f.push(Folge::Eigen(SPRUCH + k as u16));
            Weg::neu(&f)
        };
        Gelegenheit::neu(Fall::Vergehen(was), b)
            .mit(melder)
            .bei(v.ort)
            .weg(spruch(LAUFEN, laufen))
            .weg(spruch(ERSETZEN, vec![Folge::Dank(Seite::Sie, 0.1), Folge::Dank(Seite::Er, -0.05), Folge::Ruf(Ruf::Gerecht)]))
            .weg(spruch(BUSSE, vec![Folge::Dank(Seite::Er, -0.2), Folge::Dank(Seite::Sie, 0.1), Folge::Ruf(Ruf::Streng)]))
            .weg(spruch(PRANGER, vec![Folge::Dank(Seite::Er, -0.35), Folge::Ruf(Ruf::Streng)]))
            .weg(spruch(VERBANNEN, vec![Folge::Dank(Seite::Er, -0.6), Folge::DankAllen(-0.04), Folge::Ruf(Ruf::Streng)]))
            .weg(spruch(DIENST, vec![Folge::Dank(Seite::Er, 0.2), Folge::DankAllen(-0.02)]).kostet(DIENSTGELD))
            .sonst(&[Folge::Eigen(VERSANDET)])
    }
    /// How often somebody was let off lately: the first time it is kind, the third time it is a habit.
    fn gnaden(&self) -> usize {
        let tag = self.tag();
        self.vergehen.akten.iter().filter(|a| a.urteil == Some(LAUFEN) && a.tag + GEDAECHTNIS > tag).count()
    }
    fn koeder(&self) -> Option<Ware> {
        let v = &self.vergehen.offen;
        let gern = v.as_ref().and_then(|v| v.ware).map(|w| w.0).filter(|&w| self.bestand(w) > 1);
        gern.or_else(|| Ware::ALLE.into_iter().filter(|w| w.essbar() && self.bestand(*w) > 1).max_by_key(|w| self.bestand(*w)))
    }
    /// The true one and others who might have been, in an order that gives nothing away.
    fn verdaechtige(&self, v: &Vergehen, melder: u32, n: usize) -> Vec<u32> {
        let mut haeuser = vec![v.haus, self.wer(melder).map_or(0, |m| m.haushalt)];
        let mut wer = vec![v.taeter];
        // Others each time, or the one everybody knows by now would always be the innocent one.
        let alle: Vec<_> = self.dorf().filter(|m| self.kann_es(m)).collect();
        let ab = v.nr.wrapping_mul(7919) as usize % alle.len().max(1);
        for m in alle.iter().cycle().skip(ab).take(alle.len()) {
            if wer.len() < n && !haeuser.contains(&m.haushalt) {
                wer.push(m.id);
                haeuser.push(m.haushalt);
            }
        }
        wer.sort_by_key(|i| i.wrapping_mul(7919) ^ v.nr.wrapping_mul(31) % 1009);
        wer
    }
    /// Seen, or two names and a shrug.
    fn weiss_es(&mut self, sicher: bool, melder: u32) {
        let Some(v) = self.vergehen.offen.clone() else { return };
        let verdacht = if sicher { vec![] } else { self.verdaechtige(&v, melder, 2) };
        let Some(x) = &mut self.vergehen.offen else { return };
        if sicher || verdacht.len() < 2 {
            (x.stand, x.beschuldigt, x.sicher) = (Stand::Urteil, Some(x.taeter), true);
        } else {
            (x.stand, x.verdacht) = (Stand::Verdacht, verdacht);
        }
        x.reif = self.zeit;
    }
    /// All night at the place where it happened; and towards morning somebody comes back there.
    fn liegt_auf_der_lauer(&mut self, v: &Vergehen) {
        let h = self.stunde();
        let Some(m) = v.wache.and_then(|w| self.wer(w)).filter(|_| !(6.2..21.).contains(&h) && self.takt / 10 % 4 == 0) else { return };
        let (id, platz) = (m.id, [v.ort[0] + 1.6, v.ort[1] + 1.2]);
        let platz = if self.karte.frei(platz) { platz } else { v.ort };
        if m.plan.iter().any(|t| matches!(t, Tun::Tu(Haltung::Stehen, x, _) if *x > 50.)) {
            return;
        }
        self.rufe(id, vec![Tun::Geh(platz), Tun::Schau(v.ort), steht(60.)]);
    }
    /// The night is over, or the bait is gone.
    fn ertappt(&mut self, v: &Vergehen) {
        // Whoever does not care for the lord nods off, and has only seen somebody run.
        let wach = v.stand == Stand::Koeder || v.wache.and_then(|w| self.wer(w)).is_none_or(|m| self.ist_wache(m) || self.mag_den_herrn(m.haushalt));
        self.weiss_es(wach, v.melder);
        self.fragt_nach();
    }
    fn mag_den_herrn(&self, haus: u32) -> bool {
        self.haushalt(haus).is_none_or(|h| h.laune >= 0. && h.dank >= -crate::wirkt::MERKT)
    }
    /// Whether this way is open at all, apart from what it costs.
    pub(crate) fn vergehen_moeglich(&self, g: &Gelegenheit, k: u8) -> bool {
        match g.was {
            Fall::Vergehen(URTEIL..=ROCK) if k == VERBANNEN => {
                let haus = self.wer(g.mensch).map_or(0, |m| m.haushalt);
                let mut da = self.dorf().filter(|m| m.haushalt == haus && m.id != g.mensch && m.tot.is_none()).peekable();
                // Nobody sends children off alone, nor leaves them alone.
                da.peek().is_none() || da.any(|m| m.wer != Wer::Kind)
            }
            Fall::Vergehen(URTEIL..=ROCK) if k == DIENST => self.vergehen.kundschafter.is_none(),
            Fall::Vergehen(RAEUBER) if k == 0 => self.nachsetzen_moeglich() && self.verfolger() != [0; 2],
            _ => true,
        }
    }
    /// The accused says it was not him: then a hard verdict may turn out badly for everybody.
    pub(crate) fn urteil_wackelt(&self, g: &Gelegenheit, k: usize) -> bool {
        g.was == Fall::Vergehen(LEUGNET) && (ERSETZEN..=VERBANNEN).contains(&(k as u8))
    }
    pub(crate) fn vergehen_folge(&mut self, g: &Gelegenheit, n: u16) {
        match n {
            JAGEN => {
                self.nachsetzen(self.vergehen.bande.unwrap_or(0), true);
                return;
            }
            SCHMIEREN => return self.bande_geht(),
            ANWERBEN => {
                self.vergehen.kundschafter = Some(0);
                return self.bande_geht();
            }
            VERSANDET if g.was == Fall::Vergehen(RAEUBER) => return,
            _ => {}
        }
        let Some(v) = self.vergehen.offen.clone() else { return };
        let stunde = (crate::TAG / 24.) as f64;
        match n {
            ZEUGE => {
                let gern = self.vergehen.kundschafter.is_some() || self.wer(g.mensch).is_some_and(|m| self.mag_den_herrn(m.haushalt) && self.bund(m.haushalt, v.haus) < FREUNDE);
                self.weiss_es(gern, g.mensch);
            }
            WACHE | KOEDER => {
                // Till the next morning: the thief needs a night to come back.
                let bis = (24. + 6.2 - self.stunde()) as f64 % 24.;
                let bis = if bis < 5. { bis + 24. } else { bis };
                let wache = self.dorf().filter(|m| self.ist_wache(m)).map(|m| m.id).next().or(Some(g.mensch));
                let Some(x) = &mut self.vergehen.offen else { return };
                (x.stand, x.wache, x.reif) = (if n == WACHE { Stand::Wache } else { Stand::Koeder }, wache.filter(|_| n == WACHE), self.zeit + bis * stunde);
                if n == KOEDER {
                    self.spur_legen(Zutat::Laib, v.nr, 7, v.ort);
                }
            }
            ZEIGEN => self.stand(Stand::Verdacht),
            LASSEN => {
                self.lockt(0.2);
                self.erledigt(&v, v.haus, None);
            }
            VERSANDET => self.erledigt(&v, v.haus, None),
            AUF..SPRUCH => {
                let wer = v.verdacht.get((n - AUF) as usize).copied();
                let Some(x) = &mut self.vergehen.offen else { return };
                (x.stand, x.beschuldigt, x.sicher) = (Stand::Urteil, wer, false);
            }
            _ => self.richtspruch(&v, g, (n - SPRUCH) as u8),
        }
    }
    fn lockt(&mut self, wie: f32) {
        self.vergehen.lockt = (self.vergehen.lockt + wie).clamp(-0.6, 1.5);
    }
    fn erledigt(&mut self, v: &Vergehen, haus: u32, urteil: Option<u8>) {
        self.vergehen.akten.push(Akte { tat: v.tat, haus, urteil, tag: self.tag() });
        self.vergehen.offen = None;
    }
    fn richtspruch(&mut self, v: &Vergehen, g: &Gelegenheit, k: u8) {
        let haus = self.wer(g.mensch).map_or(v.haus, |m| m.haushalt);
        let unschuldig = g.mensch != v.taeter;
        let (haerte, lockt) = [(-1., 0.35), (-0.3, -0.1), (0.3, -0.25), (0.6, -0.5), (1., -0.6), (-0.2, 0.1)][k.min(5) as usize];
        match k {
            ERSETZEN | BUSSE => {
                // What was taken goes back where it was. What the lord asks for on top belongs to the village: nobody gets rich by judging.
                let n = v.taler * PFENNIG;
                let h = self.haushalte.iter_mut().find(|h| h.id == haus);
                let zahlt = h.map_or(0, |h| {
                    let n = (n * if k == BUSSE { 2 } else { 1 }).min(h.beutel).max(0);
                    h.beutel -= n;
                    n
                });
                let truhe = if v.tat == Kasse { zahlt.min(n) / PFENNIG } else { 0 };
                self.bucht_innen(Posten::Dank, truhe);
                self.steuer.kasten += zahlt - truhe * PFENNIG;
            }
            PRANGER => self.vergehen.pranger = Some((g.mensch, self.tag() + (self.stunde() > 13.) as u32)),
            VERBANNEN => {
                self.vergehen.geht.push(g.mensch);
                if let Some(m) = self.wer(g.mensch) {
                    let x = Verbannt { name: m.name.clone(), wer: m.wer, gesicht: m.gesicht, tag: self.tag(), da: false };
                    self.vergehen.verbannte.push(x);
                }
            }
            DIENST => self.vergehen.kundschafter = Some(g.mensch),
            _ => {}
        }
        self.lockt(lockt);
        if unschuldig && (ERSETZEN..=VERBANNEN).contains(&k) {
            let tage = (self.zufall.zahl() * 3.) as u32;
            let name = |i: u32| self.wer(i).map_or(String::new(), |m| m.name.clone());
            self.vergehen.irrtum = Some((haus, format!("{}|{}", name(g.mensch), name(v.taeter)), self.tag() + 1 + tage));
        }
        // Whoever did it is still at large if it hit somebody else. Their house has had its turn all the same.
        self.erledigt(v, if unschuldig { v.haus } else { haus }, if unschuldig { None } else { Some(k) });
        self.praegt(haerte);
    }
    /// Sooner or later it comes out who it was.
    fn wahrheit(&mut self) {
        let tag = self.tag();
        let Some((haus, namen, _)) = self.vergehen.irrtum.take_if(|x| x.2 <= tag) else { return };
        for h in &mut self.haushalte {
            let wie = IRRTUM + if h.id == haus { IRRTUM_HAUS } else { 0. };
            h.entscheidung(|h| h.dank = (h.dank + wie).clamp(-1., 1.));
        }
        self.launen();
        self.rege(haus, false);
        let ort = self.vor_der_tuer(haus);
        self.chronik_danach(|e| matches!(e.was, Fall::Vergehen(URTEIL..=ROCK)), Danach::Kunde(Kunde::Wahrheit, namen.clone()));
        self.melde(Was::Vergehen(Kunde::Wahrheit, namen), ort);
    }
    /// In the stocks if there are any, or else where everybody comes by: at the market, or at the well. And where one looks from there.
    pub fn schandplatz(&self) -> (Ort, Ort) {
        if let (Some(o), Some(b)) = (self.prangerplatz(), self.bauten.iter().find(|b| b.art == Art::Pranger && b.fertig() && !b.abriss)) {
            return (o, b.welt([0., 4.]));
        }
        let markt = self.bauten.iter().find(|b| b.art == Art::Marktplatz && b.fertig()).map(|b| b.tuer());
        let [x, z] = crate::hof::PLATZ;
        let o = self.im_freien(markt.unwrap_or([x, z + 3.4]), 0.9);
        (o, [o[0], o[1] + 4.])
    }
    fn am_schandplatz((platz, blick): (Ort, Ort)) -> Vec<Tun> {
        let steht_da = Tun::Tu(Haltung::Trauern, 14., Wirkung::Nichts);
        vec![Tun::Geh(platz), Tun::Schau(blick), steht_da.clone(), steht(9.), steht_da]
    }
    fn steht_heute(&self, id: u32) -> bool {
        self.vergehen.pranger == Some((id, self.tag())) && (6.5..18.).contains(&self.stunde()) && !self.regie_ruht()
    }
    /// Has to stand there today, to leave the valley, or to do what was decided: no other work for them.
    pub(crate) fn hat_urteil(&self, id: u32) -> bool {
        self.steht_heute(id) || self.vergehen.geht.contains(&id) || self.regie.vollzug.iter().any(|v| v.art != crate::vollzug::Art::Weile && v.wer.contains(&id))
    }
    /// What they do next then, as soon as the hands are empty.
    pub(crate) fn urteil_plan(&self, m: &Mensch, p: &mut std::collections::VecDeque<Tun>) -> bool {
        if self.steht_heute(m.id) {
            p.extend(Self::am_schandplatz(self.schandplatz()));
        } else if self.vergehen.geht.contains(&m.id) {
            p.extend([Tun::Geh(self.talrand(m.ort)), Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort)]);
        } else if let Some(v) = self.vollzug_plan(m) {
            p.extend(v);
        }
        !p.is_empty()
    }
    /// A day before everybody's eyes, and those who come by have their fun.
    fn am_pranger(&mut self) {
        let Some((id, tag)) = self.vergehen.pranger else { return };
        let h = self.stunde();
        if self.tag() > tag || self.tag() == tag && h > 18. || self.wer(id).is_none_or(|m| m.tot.is_some() || m.krank) {
            self.vergehen.pranger = None;
            return;
        }
        if !self.steht_heute(id) || self.takt / 10 % 6 != 0 {
            return;
        }
        let (platz, blick) = self.schandplatz();
        let Some(m) = self.wer(id) else { return };
        let da = abstand(m.ort, platz) < 0.6;
        if !da && !m.plan.iter().any(|t| matches!(t, Tun::Geh(o) if abstand(*o, platz) < 0.6)) {
            self.rufe(id, Self::am_schandplatz((platz, blick)));
        }
        if da && self.takt / 10 % 18 == 0 {
            let wer =
                self.helfer(platz, &[id]).into_iter().find(|&x| self.wer(x).is_some_and(|m| m.haushalt != self.wer(id).map_or(0, |m| m.haushalt) && abstand(m.ort, platz) < 45.));
            if let Some(x) = wer {
                let von = self.wer(x).map_or(platz, |m| m.ort);
                let l = abstand(von, platz).max(0.1);
                let o = self.im_freien([platz[0] + (von[0] - platz[0]) / l * 2.4, platz[1] + (von[1] - platz[1]) / l * 2.4], 0.3);
                self.rufe(x, vec![Tun::Geh(o), Tun::Schau(platz), tu(Haltung::Zeigen), tu(Haltung::Lachen), tu(Haltung::Lachen)]);
            }
        }
    }
    /// With a bundle over the hills.
    fn hinaus(&mut self) {
        if self.vergehen.geht.is_empty() || self.takt / 10 % 4 != 0 {
            return;
        }
        let da: Vec<u32> = self.vergehen.geht.iter().copied().filter(|&i| self.wer(i).is_some_and(|m| m.tot.is_none() && !m.fort)).collect();
        for &id in &da {
            let Some(m) = self.wer(id) else { continue };
            if !m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Fort))) {
                let rand = self.talrand(m.ort);
                self.rufe(id, vec![Tun::Geh(rand), Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort)]);
            }
        }
        self.vergehen.geht = da;
    }
    /// The scout knows his old trade: a thief who comes alone turns round before he has begun.
    fn kundschaft(&mut self, h: u32) {
        let Some(id) = self.vergehen.kundschafter else { return };
        if id != 0 && self.wer(id).is_none_or(|m| m.tot.is_some()) {
            self.vergehen.kundschafter = None;
            return;
        }
        if h == 20 && self.vorhaben.as_ref().is_some_and(|v| v.koepfe == 0) {
            self.vorhaben = None;
            let (name, ort) = self.wer(id).filter(|_| id != 0).map_or((self.vergehen.anfuehrer.clone(), self.eingang()), |m| (m.name.clone(), m.ort));
            self.melde(Was::Vergehen(Kunde::Kundschafter, name), ort);
        }
    }

    // The band

    /// Three times nobody was made to answer for it: now they do it together, and out of the wood.
    fn bande_stunde(&mut self, h: u32) {
        let tag = self.tag();
        if let Some(id) = self.vergehen.bande {
            let Some(b) = self.banden.iter().find(|b| b.id == id && !b.verjagt && b.bleibt) else {
                // Driven out. That is remembered.
                self.vergehen.bande = None;
                self.vergehen.lockt = self.vergehen.lockt.min(-0.3);
                return;
            };
            let (start, voll) = (b.start, b.hort.summe() >= 14);
            if h == 2 && !voll && !self.bewacht() && !b.verfolgt {
                self.bande_nimmt(id, 2);
            }
            let fragt = |g: &Gelegenheit| g.was == Fall::Vergehen(RAEUBER);
            if (8..15).contains(&h) && tag >= self.vergehen.bande_seit + 2 && !self.regie_ruht() && !self.regie.offen.iter().chain(&self.regie.wartet).any(fragt) {
                let Some(wer) = self.helfer(start, &[]).into_iter().find(|&i| self.wer(i).is_some_and(|m| self.ansprechbar(m))) else { return };
                self.bande_fragt(wer);
            }
            return;
        }
        let offen = self.vergehen.akten.iter().filter(|a| a.tag >= self.vergehen.zaehlt_ab && a.tag + GEDAECHTNIS > tag && matches!(a.urteil, None | Some(LAUFEN))).count();
        if h == 3 && offen >= BANDE && self.banden.is_empty() && self.vorhaben.is_none() && self.stiller_tag() {
            self.bande_entsteht();
        }
    }
    fn bande_fragt(&mut self, wer: u32) {
        let ort = self.wer(wer).map_or([0.; 2], |m| m.ort);
        let eigen = |n: u16| Weg::neu(&[Folge::Eigen(n)]);
        let mut g = Gelegenheit::neu(Fall::Vergehen(RAEUBER), wer)
            .bei(ort)
            .drang(Drang::Bald)
            .weg(eigen(JAGEN))
            .weg(Weg { folgen: vec![Folge::Eigen(SCHMIEREN), Folge::DankAllen(-0.04)], ..Weg::default().kostet(SCHWEIGEGELD) })
            .weg(eigen(ANWERBEN).kostet(HANDGELD))
            .weg(Weg::neu(&[Folge::Eigen(VERSANDET)]))
            .sonst(&[Folge::Eigen(VERSANDET)]);
        g.namen = format!("{}|{}", self.wer(wer).map_or(String::new(), |m| m.name.clone()), self.vergehen.anfuehrer);
        if self.anmelden(g) {
            self.vergehen.bande_seit = self.tag();
        }
    }
    /// They settle in the wood, one of those who were banished at their head if there is one.
    pub fn bande_entsteht(&mut self) {
        let start = self.versteck();
        self.bande(start, 3, None);
        let Some(b) = self.banden.last_mut() else { return };
        (b.rast, b.flieht, b.gemeldet, b.bleibt, b.rastende, b.verkuendet) = (true, true, true, true, 3, true);
        let id = b.id;
        self.vergehen.bande = Some(id);
        self.vergehen.bande_seit = self.tag().saturating_sub(2);
        self.vergehen.zaehlt_ab = self.tag() + 1;
        let alt = self.verbannte_dabei();
        let name = alt.unwrap_or_else(|| FINGER[(self.tag() as usize + self.saat as usize) % FINGER.len()].into());
        if let Some(m) = self.leute.iter_mut().find(|m| m.rolle == Rolle::Raeuber(id)) {
            m.name = name.clone();
        }
        self.vergehen.anfuehrer = name.clone();
        self.bande_nimmt(id, 4);
        self.hof_geaendert();
        let mild = |e: &crate::chronik::Eintrag| matches!(e.was, Fall::Vergehen(URTEIL..=ROCK)) && e.weg == LAUFEN;
        self.chronik_danach(mild, Danach::Kunde(Kunde::Bande, name.clone()));
        self.melde(Was::Vergehen(Kunde::Bande, name), start);
    }
    /// Out of our stores to their fire.
    fn bande_nimmt(&mut self, id: u32, n: u16) {
        let ich = &*self;
        let v = ich.bauten.iter().filter(|b| b.fertig() && b.art.lager()).flat_map(|b| b.lager.paare().map(move |(w, _)| (ich.uebrig(b, w), b.id, w)));
        let Some((da, b, w)) = v.filter(|x| x.0 > 2 && !matches!(x.2, Ware::Stamm | Ware::Stein)).max_by_key(|x| (x.2.essbar(), x.0, x.1)) else { return };
        let n = n.min(da / 2);
        if let Some(b) = self.bau_mut(b) {
            b.lager[w] -= n;
        }
        if let Some(b) = self.banden.iter_mut().find(|b| b.id == id) {
            b.hort[w] += n;
        }
    }
    /// They pack up. What they have stolen stays by the fire: that was the bargain.
    fn bande_geht(&mut self) {
        let Some(k) = self.vergehen.bande.take().and_then(|id| self.banden.iter().position(|b| b.id == id)) else { return };
        let mut b = std::mem::take(&mut self.banden[k]);
        self.hort_liegt(&mut b);
        (b.bleibt, b.entlassen, b.verfolgt) = (false, true, false);
        self.banden[k] = b;
        self.vergehen.lockt = self.vergehen.lockt.min(0.2);
    }
    /// Somebody the lord has sent away is among these robbers, by name and face.
    pub(crate) fn verbannte_dabei(&mut self) -> Option<String> {
        let tag = self.tag();
        let bande = self.banden.last().filter(|b| b.herr.is_none() && b.land.is_none() && !b.dieb && b.lager.is_none())?.id;
        let x = self.vergehen.verbannte.iter_mut().find(|v| !v.da && v.tag + 2 <= tag)?;
        x.da = true;
        let x = x.clone();
        let m = self.leute.iter_mut().find(|m| m.rolle == Rolle::Raeuber(bande))?;
        (m.name, m.wer, m.gesicht) = (x.name.clone(), x.wer, x.gesicht);
        let ort = m.ort;
        self.chronik_danach(
            |e| matches!(e.was, Fall::Vergehen(URTEIL..=ROCK)) && e.weg == VERBANNEN && e.namen.starts_with(&x.name),
            Danach::Kunde(Kunde::Wiedersehen, x.name.clone()),
        );
        self.melde(Was::Vergehen(Kunde::Wiedersehen, x.name.clone()), ort);
        Some(x.name)
    }
    /// What was done with the one or the other, for the chronicle and for probes.
    pub fn vergehen_urteil(&self) -> Option<&Urteil> {
        self.regie.urteile.iter().rev().find(|u| matches!(u.was, Fall::Vergehen(URTEIL..=ROCK)))
    }
}
