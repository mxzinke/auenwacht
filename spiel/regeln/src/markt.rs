//! A market every day, with our own stalls. Strangers with wagons come as the seed of the valley has it.
use crate::bauen::Art::*;
use crate::festzeit::{Festzeit, festzeit, jahrmarkt_am};
use crate::kalender::{self, JAHR, RUNDE};
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::welt::{Stelle, Was};
use crate::{Ort, Vorrat, WAREN, Ware, Ware::*, Welt};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Gast {
    Kraemer,
    Salzfuhrmann,
    Tuchhaendlerin,
    Kornhaendler,
}
use Gast::*;
/// Why something costs more or less today.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Preisgrund {
    Gehopft,
    Jahreszeit,
    /// Much of it has changed hands already.
    Handel,
    Gesucht,
    Weg,
    /// Three valleys have enough of it for now.
    Satt,
    /// Two of the neighbours are at war.
    Krieg,
}
impl Gast {
    pub fn name(self) -> &'static str {
        ["Krämer Pfiffig", "Salzfuhrmann Gröbel", "Tuchhändlerin Seidel", "Kornhändler Jammer"][self as usize]
    }
    /// What is on the wagon. Firewood he loads for an order only.
    pub fn bringt(self) -> &'static [(Ware, u16)] {
        match self {
            Kraemer => &[(Eisen, 6), (Werkzeug, 4), (Kohl, 12), (Salz, 2), (Waffen, 3), (Brennholz, 0), (Glas, 0)],
            Salzfuhrmann => &[(Salz, 12), (Eisen, 10), (Stein, 10)],
            Tuchhaendlerin => &[(Tuch, 12), (Wein, 6), (Waffen, 4), (Glas, 0)],
            Kornhaendler => &[(Korn, 24), (Mehl, 8), (Kohl, 16), (Brennholz, 0)],
        }
    }
    pub fn will(self) -> &'static [Ware] {
        match self {
            Kraemer => &[Bretter, Brennholz, Fisch, Stamm],
            Salzfuhrmann => &[Bretter, Bier, Brot, Kohle, Hopfen, Wein],
            Tuchhaendlerin => &[Wolle, Salzfisch, Bretter],
            Kornhaendler => &[Korn, Werkzeug, Bier, Fisch, Hopfen, Wein],
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Haendler {
    pub id: u32,
    pub gast: Gast,
    pub wagen: Vorrat,
    pub taler: i32,
    /// Loads sold to him less loads bought, for the price.
    #[serde(deserialize_with = "crate::reihe")]
    pub gehandelt: [i32; WAREN],
    pub platz: Ort,
    pub blick: Ort,
    pub da: bool,
    /// He has slept in the guest chamber and trades until noon.
    #[serde(default)]
    pub geschlafen: bool,
    /// In the guest house: rested, he trades until the evening.
    #[serde(default)]
    pub ausgeruht: bool,
    /// Thalers that have gone from hand to hand with him on this visit.
    #[serde(default)]
    pub umsatz: i32,
    /// Loaded because we had ordered it before he set out: the price for these stays as agreed, however much it is.
    #[serde(default)]
    #[serde(deserialize_with = "crate::reihe")]
    pub auftrag: [u16; WAREN],
    /// The village has seen him come.
    #[serde(default = "ja")]
    pub gesehen: bool,
    /// He has thought about what he would rather not take home again.
    #[serde(default)]
    pub gefragt: bool,
}
fn ja() -> bool {
    true
}
/// Why something stays here although the notch would give it free.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Bleibt {
    Bau,
    Hunger,
    Frost,
    /// Nobody freezes yet, but the wood will not last until spring.
    Winter,
}
/// A stall of our own people on market day.
#[derive(Clone, Serialize, Deserialize)]
pub struct Stand {
    pub ware: Ware,
    pub platz: Ort,
    pub blick: Ort,
    pub wer: Option<u32>,
    pub da: bool,
    /// From then on it is up and sells.
    #[serde(default)]
    pub ab: f64,
}
impl Stand {
    pub fn offen(&self, zeit: f64) -> bool {
        self.da && zeit >= self.ab
    }
}
/// Seconds until a stall is up: posts and table, the cloth over them, the goods on it. Its picture grows as long (aufbau.rs).
pub const STANDBAU: f32 = 13.5;
fn stand_auf(p: &mut VecDeque<Tun>) {
    p.extend([(Haltung::Klopfen, 7.), (Haltung::Strecken, 3.7), (Haltung::Verkaufen, STANDBAU - 10.7)].map(|(h, d)| Tun::Tu(h, d, Wirkung::Nichts)));
}
/// The goods first, then the cloth, the posts last.
fn stand_nieder(p: &mut VecDeque<Tun>) {
    p.extend([(Haltung::Heben, 1.8), (Haltung::Strecken, 3.7), (Haltung::Klopfen, 4.1)].map(|(h, d)| Tun::Tu(h, d, Wirkung::Nichts)));
}
/// The lime tree on the square, seen from the well.
pub const LINDE: Ort = [-7.8, 6.05];
/// Where the road comes into the valley.
pub(crate) const STRASSE: Ort = [-34., 74.];
/// Loads of cabbage the corn dealer lends each family in winter, and at least so many.
pub const LEIHE: (u16, u16) = (3, 10);
/// Loads ordered for which a dealer comes although it is not his turn.
pub const LOHNT_DEN_WEG: u16 = 10;
/// Hour at which dealers look how far they have to go, and metres a second behind the ox, with all the bends.
const LOS: u64 = 3;
const OCHSENGANG: f32 = 0.84;
/// So near to his place everybody has noticed him.
const IN_SICHT: f32 = 45.;
/// From this hour the square is cleared.
pub const SCHLUSS: f32 = 16.4;
/// Thalers a dealer turns over in one good before its price moves by one, on a market day and at the annual fair,
/// and the fewest loads that takes. So twelve trunks are as easily sold as four casks of beer.
pub const UMSATZ: [i32; 2] = [24, 48];
pub const JE_TALER: [i32; 2] = [4, 8];
/// How many loads more for the bell and for each step of a regular customer.
pub const MEHR: i32 = 2;
pub fn je_taler(w: Ware, jahrmarkt: bool) -> i32 {
    (UMSATZ[jahrmarkt as usize] / w.wert()).max(JE_TALER[jahrmarkt as usize])
}
/// Within so many days everybody can count on somebody with iron and salt. It has nothing to do with the calendar.
pub const SPANNE: u32 = RUNDE;
/// Dealers a day: before and after there is a right to a market.
pub const HAENDLER_JE_TAG: [f32; 2] = [0.5, 0.75];
/// How many of them that makes in such a span.
pub fn kommen(rang: crate::wunsch::Rang) -> usize {
    (HAENDLER_JE_TAG[(rang >= crate::wunsch::Rang::Marktflecken) as usize] * SPANNE as f32).round() as usize
}
/// Not more than so many on one day, except at the fair.
const ZUGLEICH: usize = 2;
/// So many loads of one good the valleys around take before everybody has some at home, and what they use up in a day.
pub const SATT: f32 = 28.;
/// So many more for each rank beyond the market town: people come from further away.
pub const RUF: f32 = 12.;
/// And where the bell reaches them.
pub const GELAEUT: f32 = 16.;
pub const VERBRAUCHT: f32 = 0.16;
/// Thalers each dealer pays for his place on the square, for every rank of the village once more: where more people come by it is worth more.
/// At the annual fair twice as much. Before the gate nobody asks for any.
pub const STANDGELD: i32 = 3;
impl crate::bauen::Bau {
    /// The one of the six places on the square that is left for the stage, farthest from the road.
    pub(crate) fn buehnenseite(&self, strasse: Ort) -> usize {
        let fern = |k: &usize| {
            let (s, c) = (*k as f32 * 1.047 + 0.6).sin_cos();
            crate::abstand(self.welt([5.8 * s, 5.8 * c]), strasse)
        };
        (0..6).max_by(|a, b| fern(a).total_cmp(&fern(b))).unwrap_or(0)
    }
    /// A spot on the square, turned so many radians from the stage and so far from the well.
    pub fn neben_buehne(&self, strasse: Ort, w: f32, r: f32) -> Ort {
        let w = self.buehnenseite(strasse) as f32 * 1.047 + 0.6 + w;
        self.welt([r * w.sin(), r * w.cos()])
    }
}
impl Welt {
    /// Where trade happens: the market, or the gate as long as there is none.
    pub fn marktort(&self) -> u32 {
        self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig()).unwrap_or(&self.bauten[0]).id
    }
    pub fn jahrmarkt(&self) -> bool {
        // Whoever has the right to it holds one in spring as well.
        jahrmarkt_am(self.tag(), self.hat(crate::Art::Marktkreuz))
    }
    /// What everybody has costs less, what is short costs more.
    fn saison(&self, w: Ware) -> i32 {
        match (w, self.jahreszeit()) {
            (Korn | Kohl, 2) | (Wolle, 0) | (Brennholz, 1) => -1,
            (Korn | Kohl | Fisch, 3 | 0) | (Brennholz, 3) => 1,
            _ => 0,
        }
    }
    /// Loads before the price moves by a thaler: whoever trades much with him gets a steady one.
    pub fn stufe(&self, g: Gast, w: Ware) -> i32 {
        // The bell calls people from three valleys: he gets rid of more, so he takes more.
        je_taler(w, self.jahrmarkt()) + MEHR * self.hat(crate::Art::Glockenturm) as i32 + MEHR * self.stammkunde(g) as i32
    }
    /// How well he knows us, from 0 to 3. Two or three good markets make a regular customer, two without trade unmake him.
    pub fn stammkunde(&self, g: Gast) -> u8 {
        (self.kundschaft[g as usize] / 60.).min(3.) as u8
    }
    /// Below this price nothing changes hands: what the thing is worth, or half of that where the player lets it go cheap.
    pub fn mindestens(&self, w: Ware) -> i32 {
        if self.billig[w as usize] { (w.wert() + 1) / 2 } else { w.wert() }
    }
    fn lohnt(&self, h: &Haendler, w: Ware) -> bool {
        self.erloes(h, w) >= self.mindestens(w)
    }
    /// Building sites, empty stomachs and cold hearths come before any dealer.
    pub fn bleibt_hier(&self, w: Ware) -> Option<(Bleibt, u32)> {
        const ALLES: u32 = 9999;
        if w.essbar() || matches!(w, Korn | Mehl) {
            return (self.steuer.knapp[0] || self.haushalte.iter().any(|h| h.hunger() > 0.3)).then_some((Bleibt::Hunger, ALLES));
        }
        if w == Brennholz {
            let friert = self.steuer.knapp[1] || self.haushalte.iter().any(|h| h.kalt() > 0.3);
            return if friert { Some((Bleibt::Frost, ALLES)) } else { self.holz_bleibt.then_some((Bleibt::Winter, ALLES)) };
        }
        let n = self.am_bau_fehlt(w) as u32;
        (n > 0).then_some((Bleibt::Bau, n))
    }
    /// How much stays here for certain; none if the good is not for sale at all.
    pub fn kerbe_gilt(&self, w: Ware) -> Option<u32> {
        self.kerben[w as usize].map(|k| (k as u32).max(self.bleibt_hier(w).map_or(0, |b| b.1)))
    }
    /// What a dealer who has yet to come will about cost for what is ordered from him.
    pub fn bestellsumme(&self, g: Gast) -> i32 {
        g.bringt().iter().filter(|x| self.bestellt_bei(g, x.0)).map(|&(w, _)| self.bestellt[w as usize] as i32 * self.bestellpreis(w)).sum()
    }
    /// Two of them may bring the same. The order is for whoever comes first, so it stands with him alone.
    pub fn bestellt_bei(&self, g: Gast, w: Ware) -> bool {
        self.am_stand(w).is_some() || self.bringt_wann(w).is_none_or(|x| x.1 == g)
    }
    /// One load of it, ordered today.
    pub fn bestellpreis(&self, w: Ware) -> i32 {
        w.wert() + 1 + self.saison(w) + self.teuerung(w)
    }
    /// What moves a price today, the strongest first.
    pub fn preisgruende(&self, h: &Haendler, w: Ware, kauf: bool) -> Vec<(Preisgrund, i32)> {
        let satt = if kauf { 0 } else { -self.uebersaettigt(w) };
        let krieg = self.teuerung(w);
        // The pedlar at the gate has one price all year.
        if h.gast == Kraemer {
            return [(Preisgrund::Satt, satt), (Preisgrund::Krieg, krieg)].into_iter().filter(|x| x.1 != 0).collect();
        }
        let n = h.gehandelt[w as usize];
        let mut v = vec![(Preisgrund::Jahreszeit, self.saison(w)), (Preisgrund::Krieg, krieg)];
        if kauf {
            v.push((Preisgrund::Handel, -n.min(0) / self.stufe(h.gast, w)));
            // From far away: snow on the long road makes it dear, a firm main street for the ox makes it cheaper.
            let weit = matches!(w, Salz | Tuch | Wein | Waffen | Eisen | Stein);
            let schnee = self.jahreszeit() == 3 && !matches!(w, Eisen | Stein);
            v.push((Preisgrund::Weg, weit as i32 * (schnee as i32 - (self.hauptstrasse_fest() >= 0.8) as i32)));
        } else {
            v.push((Preisgrund::Handel, -n.max(0) / self.stufe(h.gast, w)));
            v.push((Preisgrund::Gesucht, if self.gesucht == Some((h.gast, w, self.tag())) { crate::nacht::DRINGEND } else { 0 }));
            v.push((Preisgrund::Satt, satt));
            v.push((Preisgrund::Gehopft, (w == Bier && self.gehopft) as i32));
        }
        v.retain(|x| x.1 != 0);
        v.sort_by_key(|x| -x.1.abs());
        v
    }
    /// Thalers less for a load, because we have brought so much of it lately. The bell reaches people who have none yet.
    pub fn uebersaettigt(&self, w: Ware) -> i32 {
        self.druck(w)[0] as i32
    }
    /// The same in parts of a thaler, today and on the next market day: by then they have eaten and worn a part of it.
    pub fn druck(&self, w: Ware) -> [f32; 2] {
        let d = self.absatz[w as usize] / self.satt_ab();
        [d, d * (1. - VERBRAUCHT)]
    }
    /// What a load will probably bring on the next market day, as full as they are then.
    pub fn marktpreis(&self, w: Ware) -> i32 {
        (w.wert() + self.saison(w) + self.teuerung(w) + (w == Bier && self.gehopft) as i32 - self.druck(w)[1] as i32).max(0)
    }
    /// Loads of one good until nobody around us wants to pay the full price for it.
    pub fn satt_ab(&self) -> f32 {
        SATT + RUF * (self.rang as u8).saturating_sub(crate::wunsch::Rang::Marktflecken as u8) as f32 + GELAEUT * self.hat(crate::Art::Glockenturm) as u8 as f32
    }
    fn aufschlag(&self, h: &Haendler, w: Ware, kauf: bool) -> i32 {
        self.preisgruende(h, w, kauf).iter().map(|x| x.1).sum()
    }
    /// Thalers for the next load bought from him.
    pub fn kaufpreis(&self, h: &Haendler, w: Ware) -> i32 {
        (w.wert() + 1 + self.aufschlag(h, w, true)).max(1)
    }
    /// Thalers for a load that was ordered before he set out: no haggling over how much it is.
    pub fn festpreis(&self, h: &Haendler, w: Ware) -> i32 {
        let mut h = h.clone();
        h.gehandelt[w as usize] = 0;
        self.kaufpreis(&h, w)
    }
    /// Thalers for so many loads at once; each makes the next one dearer.
    pub fn gesamtpreis(&self, h: &Haendler, w: Ware, menge: u16) -> i32 {
        let mut h = h.clone();
        (0..menge)
            .map(|_| {
                let p = self.kaufpreis(&h, w);
                h.gehandelt[w as usize] -= 1;
                p
            })
            .sum()
    }
    /// Thalers for the next load sold to him.
    pub fn erloes(&self, h: &Haendler, w: Ware) -> i32 {
        // Nobody pays as much as the same thing costs on the next wagon.
        let deckel = self.haendler.iter().chain([h]).filter(|x| x.gast.bringt().iter().any(|b| b.0 == w)).map(|x| self.festpreis(x, w)).min().map_or(i32::MAX, |p| p - 1);
        (w.wert() + self.aufschlag(h, w, false)).min(deckel).max(0)
    }
    /// A good somebody here today would buy and the notch gives free.
    pub(crate) fn fuer_den_markt(&self, w: Ware) -> bool {
        if w == Korn && self.zahltag() {
            return true;
        }
        self.kerbe_gilt(w).is_some_and(|k| {
            let da: u32 = self.bestand(w) + self.bau(self.marktort()).filter(|b| b.art == Marktplatz).map_or(0, |b| b.lager()[w] as u32);
            da > k
        }) && (6. ..17.).contains(&self.stunde())
            && self.haendler.iter().any(|h| h.gast.will().contains(&w) && self.lohnt(h, w))
    }
    /// How much of a good is on its way to this dealer: all of it, and what still lies in a store.
    fn zum_wagen(&self, id: u32, w: Ware) -> (u16, u16) {
        let mut n = (0, 0);
        for m in &self.leute {
            for t in m.plan() {
                if let Tun::Tu(_, _, Wirkung::Verkauf(h, x, k)) = *t {
                    if h == id && x == w {
                        n.0 += k;
                        n.1 += if m.traegt().is_none() { k } else { 0 };
                    }
                }
            }
        }
        n
    }
    /// Dice that fall the same way whenever one asks about these days in this valley.
    pub(crate) fn tageslos(&self, spanne: u32, k: u32) -> usize {
        let mut z = crate::Zufall(self.saat ^ (spanne as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (k as u64 + 1) << 40);
        (0..3).for_each(|_| _ = z.zahl());
        z.unter(1 << 16)
    }
    /// Who comes on this day, as things stand now. By chance, but never so seldom that iron or salt runs out through no fault of ours:
    /// in every span of days there is one with iron and salt among them.
    pub fn gaeste(&self, tag: u32) -> Vec<Gast> {
        let mut v = self.zufallsgaeste(tag);
        if tag > 0 && tag % 2 == 1 && v.is_empty() && self.erlass_gilt(crate::erlass::Erlass::OffenesTor) {
            v.push(Kraemer);
        }
        // For a proper order somebody comes out of turn, on the next day.
        let auf = self.tag() + (self.stunde() > LOS as f32 + 0.1) as u32;
        if self.hat(Marktplatz) && v.len() < ZUGLEICH && tag == auf {
            let bald: Vec<Gast> = (tag..tag + SPANNE).flat_map(|t| self.zufallsgaeste(t)).collect();
            let fehlt = |g: &Gast| g.bringt().iter().filter(|b| !bald.iter().any(|x| x.bringt().iter().any(|y| y.0 == b.0))).map(|b| self.bestellt[b.0 as usize]).sum::<u16>();
            v.extend([Kornhaendler, Kraemer, Salzfuhrmann, Tuchhaendlerin].into_iter().filter(|g| fehlt(g) >= LOHNT_DEN_WEG).max_by_key(fehlt));
        }
        v
    }
    fn zufallsgaeste(&self, tag: u32) -> Vec<Gast> {
        // Nobody knows of us on the first morning.
        if tag == 0 {
            return vec![];
        }
        let spanne = tag / SPANNE;
        let tage: Vec<u32> = (spanne * SPANNE..(spanne + 1) * SPANNE).filter(|t| *t > 0).collect();
        let am = |k: u32| self.tageslos(spanne, k) % tage.len();
        if !self.hat(Marktplatz) {
            // Before the gate only the pedlar stops.
            return if tage[am(0)] == tag { vec![Kraemer] } else { vec![] };
        }
        let fruehling = self.hat(crate::Art::Marktkreuz);
        let markt = tage.iter().copied().find(|t| jahrmarkt_am(*t, fruehling));
        if markt.is_some_and(|t| jahrmarkt_am(t, false)) {
            // To the great one everybody comes who has a stall there, and the pedlar on a day when he has the village for himself.
            let allein = tage[am(0)];
            return match markt {
                Some(m) if m == tag => vec![Salzfuhrmann, Tuchhaendlerin, Kornhaendler],
                Some(m) if allein == tag && m != tag => vec![Kraemer],
                _ => vec![],
            };
        }
        let n = kommen(self.rang) as u32;
        // Each of the four has his turn before the first comes again, and one of the two with iron comes in each half.
        let reihe = |i: u32| {
            let los = self.tageslos(i / 4, 90);
            let (a, b) = if los & 1 == 0 { (Kraemer, Salzfuhrmann) } else { (Salzfuhrmann, Kraemer) };
            let (c, d) = if los & 2 == 0 { (Kornhaendler, Tuchhaendlerin) } else { (Tuchhaendlerin, Kornhaendler) };
            [a, c, b, d][i as usize % 4]
        };
        let mut wer: Vec<Gast> = (spanne * n..(spanne + 1) * n).map(reihe).collect();
        // In winter corn is what he does best business with.
        if kalender::jahreszeit(tag) == 3
            && !wer.contains(&Kornhaendler)
            && let Some(g) = wer.iter_mut().find(|g| **g == Tuchhaendlerin)
        {
            *g = Kornhaendler;
        }
        let mut plan: Vec<Vec<Gast>> = vec![vec![]; tage.len()];
        for (k, g) in wer.into_iter().enumerate() {
            let i = match markt {
                // In spring all of them come to the fair.
                Some(m) => tage.iter().position(|t| *t == m).unwrap_or(0),
                None => {
                    let i = am(k as u32);
                    (0..tage.len()).map(|j| (i + j) % tage.len()).find(|&j| plan[j].len() < ZUGLEICH && !plan[j].contains(&g)).unwrap_or(i)
                }
            };
            plan[i].push(g);
        }
        tage.iter().position(|t| *t == tag).map_or(vec![], |i| plan.swap_remove(i))
    }
    pub(crate) fn markt_stunde(&mut self, h: u32) {
        if h == 5 {
            self.absatz.iter_mut().for_each(|a| *a *= 1. - VERBRAUCHT);
        }
        if h == 7 {
            // A save from before anybody thought of setting out in time.
            if self.anreise.is_empty() && self.haendler.iter().all(|h| h.geschlafen) {
                self.anreise = self.gaeste(self.tag()).into_iter().map(|g| (g, self.zeit)).collect();
            }
        }
        if h == 7 || h == 18 {
            let vorher = self.griffe();
            match h {
                18 => self.staende.retain(|s| s.da),
                _ if self.haendlertag(self.tag()) => self.staende_vergeben(),
                _ => self.buden_vergeben(),
            }
            self.umlenken(vorher);
        }
        // Every village has its market before Christmas, once last night's feast is cleared away.
        let advent = festzeit(self.tag()) == Festzeit::Weihnacht && (8..=11).contains(&h) && self.feiert_mit();
        if advent && self.feier.is_none() && !self.alarm() && self.weihnacht < self.jahr() + 1 {
            self.weihnacht = self.jahr() + 1;
            self.feste_feiern(crate::fest::Anlass::Markt);
        } else if h == 10 && self.jahrmarkt() && self.haendler.len() > 1 {
            self.feste_feiern(crate::fest::Anlass::Markt);
        }
    }
    /// Where one stands and looks to handle each good on the square.
    fn griffe(&self) -> Vec<(Ware, (Ort, Ort))> {
        let markt = self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig());
        markt.map_or(vec![], |b| Ware::ALLE.into_iter().map(|w| (w, self.griff(b, w))).collect())
    }
    /// The goods have a new place: whoever is on the way with some goes there.
    fn umlenken(&mut self, vorher: Vec<(Ware, (Ort, Ort))>) {
        let Some(markt) = self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig()).map(|b| b.id) else { return };
        for ((w, (hier, dort)), (_, (neu, blick))) in vorher.into_iter().zip(self.griffe()).filter(|(a, b)| a.1 != b.1) {
            for m in &mut self.leute {
                let meint = |t: &Tun| matches!(t, Tun::Tu(Haltung::Ablegen | Haltung::Heben, _, Wirkung::Gib(Stelle::Bau(b), x, _) | Wirkung::Nimm(Stelle::Bau(b), x, _)) if *b == markt && *x == w);
                let Some(i) = m.plan().iter().position(meint) else { continue };
                let mut geht = false;
                for t in m.schritte_aendern().take(i) {
                    match t {
                        Tun::Geh(o) if *o == hier => (*o, geht) = (neu, true),
                        Tun::Schau(o) if *o == dort => *o = blick,
                        _ => {}
                    }
                }
                if !geht {
                    m.einschieben(i, Tun::Schau(blick));
                    m.einschieben(i, Tun::Geh(neu));
                }
                m.pfad_verwerfen();
            }
        }
    }
    /// What we have plenty of is sold by our own people.
    fn staende_vergeben(&mut self) {
        self.staende_fuer(1 + (self.rang as usize).saturating_sub(1).min(3) + self.jahrmarkt() as usize, 6);
    }
    /// On days without a stranger's wagon we have the square for ourselves: one stall more for every fifty people, as long as there is plenty
    /// of something, a family that wants it and somebody without a trade to stand behind it.
    fn buden_vergeben(&mut self) {
        let frei = self.dorf().filter(|m| m.tauglich() && m.arbeit.is_none()).count();
        let n = (1 + self.einwohner() / 50).min(4).min(frei / 4);
        self.staende_fuer(n, 4 + self.haushalte.len() as u32 / 2);
    }
    /// The best `n` goods of which there are at least so many.
    fn staende_fuer(&mut self, n: usize, genug: u32) {
        self.staende.clear();
        let Some(b) = self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig()) else { return };
        // Plenty is good, a short way and light loads are better.
        let mut gut: Vec<(i32, Ware)> = [Fisch, Brot, Kohl, Bier, Tuch, Werkzeug, Salzfisch]
            .into_iter()
            .filter_map(|w| {
                // What was left over on the square yesterday is there already.
                let rest = b.lager()[w] as u32;
                let menge = self.bestand(w) + rest;
                let ort = self.quelle(b.ort, w, 1, Some(b.id)).map(|q| q.1).or((rest > 0).then_some(b.ort))?;
                (menge >= genug).then(|| (menge.min(24) as i32 + 4 * w.last() as i32 - (0.6 * crate::abstand(ort, b.ort)) as i32, w))
            })
            .collect();
        // Nobody stands behind a stall all day for nothing. Strangers and feasts bring people who buy on a whim, and the smiths' customers
        // mostly fetch their tools themselves: those never make a market on their own.
        if !self.haendlertag(self.tag()) {
            gut.retain(|x| self.haushalte.iter().any(|h| self.braucht_vom_markt(h.id, x.1, None)));
            if gut.iter().all(|x| x.1 == Werkzeug) {
                return;
            }
        }
        gut.sort_by_key(|x| std::cmp::Reverse(x.0));
        // Something to eat at the first two stalls, or the baskets stay empty.
        gut.sort_by_key(|x| !x.1.essbar());
        let satt = gut.len().min(2);
        gut[satt..].sort_by_key(|x| std::cmp::Reverse(x.0));
        let vergeben: Vec<Ort> = (0..self.gaeste(self.tag()).len()).map(|k| self.standort(k).0).chain(self.haendler.iter().map(|h| h.platz)).collect();
        let frei = self.budenplaetze(b).into_iter().filter(|p| vergeben.iter().all(|h| crate::abstand(*h, *p) > 2.));
        let neu = gut.into_iter().take(n).zip(frei).map(|((_, ware), platz)| Stand { ware, platz, blick: b.ort, wer: None, da: false, ab: 0. });
        self.staende = neu.collect();
    }
    /// Six places round the square, first those with room for a wagon behind and on the side one arrives from.
    fn budenplaetze(&self, b: &crate::bauen::Bau) -> Vec<Ort> {
        let von = self.eingang();
        let buehne = b.buehnenseite(self.land.strasse());
        let mut v: Vec<(bool, Ort)> = (0..6)
            .filter(|k| *k != buehne)
            .map(|k| {
                let (s, c) = (k as f32 * 1.047 + 0.6).sin_cos();
                (![5., 6.5].iter().all(|r| self.karte_frei(b.welt([(5.8 + r) * s, (5.8 + r) * c]))), b.welt([5.8 * s, 5.8 * c]))
            })
            .collect();
        v.sort_by(|x, y| x.0.cmp(&y.0).then(crate::abstand(x.1, von).total_cmp(&crate::abstand(y.1, von))));
        v.into_iter().map(|x| x.1).collect()
    }
    /// While one sells, others bring more: an empty stall is no market.
    pub(crate) fn stand_fuellen(&mut self, p: &mut VecDeque<Tun>) -> bool {
        if self.staende.is_empty() || !(8. ..SCHLUSS - 1.5).contains(&self.stunde()) {
            return false;
        }
        let Some(markt) = self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig() && b.frei() > 4) else { return false };
        for s in self.staende.iter().filter(|s| s.wer.is_some()) {
            let w = s.ware;
            if self.uebrig(markt, w) + self.kommt(markt.id, w) >= 4 * w.last().max(2) {
                continue;
            }
            let Some((von, ort, n)) = self.quelle(markt.ort, w, 1, Some(markt.id)) else { continue };
            let (n, id, (hier, dort)) = (n.min(w.last()), markt.id, self.griff(markt, w));
            self.hole(p, von, ort, w, n);
            // Put down on the pile beside the stall.
            p.push_back(Tun::Geh(hier));
            p.push_back(Tun::Schau(dort));
            p.push_back(Tun::Tu(Haltung::Ablegen, 1.6, Wirkung::Gib(crate::welt::Stelle::Bau(id), w, n)));
            return true;
        }
        false
    }
    /// One brings the goods, puts up the stall, sells and clears it away again.
    pub(crate) fn stand_plan(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        let h = self.stunde();
        let meiner = self.staende.iter().position(|s| s.wer == Some(m.id));
        let Some(i) = meiner.or_else(|| {
            let frei = m.wer != Wer::Kind && m.arbeit.is_none() && (7. ..11.).contains(&h);
            // The fisher's wife sells the fish, even if she is only back from her first errand at nine. What no family brings goes to whoever is about.
            let macht = |haus: u32, w: Ware| self.leute.iter().any(|x| x.haushalt == haus && x.arbeit.and_then(|a| self.bau(a)).is_some_and(|b| b.macht(w)));
            let offen = |s: &&Stand| frei && s.wer.is_none();
            if let Some(i) = self.staende.iter().position(|s| offen(&s) && macht(m.haushalt, s.ware)) {
                return Some(i);
            }
            let hat = |w: Ware| {
                self.leute.iter().any(|x| x.id != m.id && x.arbeit.is_none() && x.wer != Wer::Kind && x.tauglich() && x.rolle == crate::leute::Rolle::Dorf && macht(x.haushalt, w))
            };
            let i = self.staende.iter().position(|s| offen(&s) && (h > 9.6 || !hat(s.ware)))?;
            // Whoever is far off leaves it to a neighbour, but not for ever.
            (h > 8. || crate::abstand(m.ort, self.staende[i].platz) < 30.).then_some(i)
        }) else {
            return false;
        };
        let Some(markt) = self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig()).cloned() else { return false };
        self.staende[i].wer = Some(m.id);
        let Stand { ware, platz, blick, da, .. } = self.staende[i].clone();
        let platz = self.vor_dem_stand(platz);
        let liegt = markt.lager()[ware];
        let quelle = self.quelle(markt.ort, ware, 1, Some(markt.id)).filter(|_| h < SCHLUSS - 1.5 && markt.frei() > 4);
        let kommt = self.kommt(markt.id, ware);
        if h >= SCHLUSS || liegt + kommt == 0 && (quelle.is_none() || da && h > 14.) {
            if da {
                self.packe_ein(m, i, p);
                return true;
            }
            let vorher = self.griffe();
            self.staende.remove(i);
            self.umlenken(vorher);
            return false;
        }
        if liegt + kommt < if da { 2 } else { 4.min(2 * ware.last()) } {
            if let Some((s, q, n)) = quelle {
                let n = n.min(ware.last());
                self.hole(p, s, q, ware, n);
                self.bringe(p, markt.id, ware, n);
                return true;
            }
        }
        if crate::abstand(m.ort, platz) > 0.3 {
            p.push_back(Tun::Geh(platz));
        }
        p.push_back(Tun::Schau(blick));
        if da {
            let was = [Haltung::Verkaufen, Haltung::Verkaufen, Haltung::Rufen][self.zufall.unter(3)];
            p.push_back(Tun::Tu(was, 9., Wirkung::Nichts));
        } else if crate::abstand(m.ort, platz) < 0.5 {
            (self.staende[i].da, self.staende[i].ab) = (true, self.spaeter(STANDBAU as f64));
            stand_auf(p);
        }
        true
    }
    /// Whoever sold here takes the stall down before anything else, a feast included: nothing is left standing about.
    pub(crate) fn stand_ab(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        if (7. ..SCHLUSS).contains(&self.stunde()) || self.alarm() || self.staende.is_empty() {
            return false;
        }
        // Fallen ill, or worse: a neighbour does it.
        let verwaist = |s: &Stand| m.tauglich() && crate::abstand(m.ort, s.platz) < 40. && s.wer.and_then(|i| self.wer(i)).is_none_or(|v| !v.tauglich());
        let Some(i) = self.staende.iter().position(|s| s.da && (s.wer == Some(m.id) || verwaist(s))) else { return false };
        self.staende[i].wer = Some(m.id);
        self.packe_ein(m, i, p);
        true
    }
    /// Something may have gone up over the place behind the counter since: then beside it, or the stall never opens and never closes.
    fn vor_dem_stand(&self, platz: Ort) -> Ort {
        if self.karte.frei(platz) { platz } else { self.karte.nah_ort(platz).unwrap_or(platz) }
    }
    fn packe_ein(&mut self, m: &Mensch, i: usize, p: &mut VecDeque<Tun>) {
        let Stand { platz, blick, .. } = self.staende[i];
        let platz = self.vor_dem_stand(platz);
        if crate::abstand(m.ort, platz) > 0.5 {
            p.push_back(Tun::Geh(platz));
            return;
        }
        self.staende[i].da = false;
        p.push_back(Tun::Schau(blick));
        stand_nieder(p);
    }
    /// Whoever wants to sell at nine sets out in time: before daybreak each looks how long the way is, one per tick.
    pub(crate) fn markt_vorbereiten(&mut self, takt: u64) {
        let frueh = self.stunde() as u64 == LOS;
        let gaeste = if frueh { self.gaeste(self.tag()) } else { vec![] };
        if frueh && crate::welt::stunde_um(self.zeit - crate::SCHRITT as f64 * self.uhrgang()) < LOS as f32 {
            self.anreise.clear();
        }
        let k = self.anreise.len();
        if let Some(g) = gaeste.get(k) {
            let (platz, blick) = self.standort(k);
            let mut o = self.eingang();
            let mut weit = 0.;
            for t in self.anfahrt(o, platz, blick) {
                if let Tun::Geh(z) = t {
                    let weg = self.karte.fuer_wagen().laufweg(o, z).unwrap_or(vec![o, z]);
                    weit += weg.windows(2).map(|p| crate::abstand(p[0], p[1])).sum::<f32>();
                    o = z;
                }
            }
            let oeffnet = (self.tag() as f64 + 8.6 / 24.) * crate::TAG as f64;
            self.anreise.push((*g, crate::welt::verschoben(oeffnet, -(weit / OCHSENGANG) as f64).max(self.zeit)));
        }
        // Whoever drives up to the square is announced, not only once his stall stands.
        if takt % 10 == 0
            && let Some(i) = self.haendler.iter().position(|h| !h.gesehen)
            && let Some((name, ort)) = self.leute.iter().find(|m| m.rolle == Rolle::Haendler(self.haendler[i].id)).map(|m| (m.name.clone(), m.ort))
            && (self.haendler[i].da || crate::abstand(ort, self.haendler[i].platz) < IN_SICHT)
        {
            self.haendler[i].gesehen = true;
            self.melde(Was::Haendler(name), ort);
        }
        if takt % 10 == 0 && self.anreise.iter().any(|a| a.1 <= self.zeit) {
            for (k, (g, wann)) in self.anreise.clone().into_iter().enumerate() {
                if wann <= self.zeit && k < self.budenzahl() {
                    // One wagon after the other: who finds the road taken waits outside, but not for ever.
                    let Some(ort) = self.ankunft(k, self.her(wann) > 240.) else { continue };
                    self.kommen(g, k, ort);
                    // The seat of the others stays what it was.
                    self.anreise[k].1 = f64::MAX;
                }
            }
        }
    }
    fn anfahrt(&self, von: Ort, o: Ort, c: Ort) -> VecDeque<Tun> {
        // In from the rim, so that ox and wagon stand behind the stall.
        let mut p = VecDeque::new();
        let l = crate::abstand(o, c).max(0.1);
        let d = [(o[0] - c[0]) / l, (o[1] - c[1]) / l];
        if let Some(a) = [6.5, 5., 3.5].into_iter().map(|r| [o[0] + d[0] * r, o[1] + d[1] * r]).find(|a| self.karte_frei(*a)) {
            // Coming across the square he takes the bend round the side: a wagon does not turn on the spot.
            let e = [von[0] - c[0], von[1] - c[1]];
            if e[0] * d[0] + e[1] * d[1] < l {
                let seite = |v: f32| {
                    let (s, k) = v.sin_cos();
                    [c[0] + 11.2 * (d[0] * k + d[1] * s), c[1] + 11.2 * (d[1] * k - d[0] * s)]
                };
                let naeher = |a: &Ort, b: &Ort| crate::abstand(*a, von).total_cmp(&crate::abstand(*b, von));
                if let Some(s) = [0.9, -0.9].map(seite).into_iter().filter(|s| self.karte_frei(*s)).min_by(naeher) {
                    p.push_back(Tun::Geh(s));
                }
            }
            p.push_back(Tun::Geh(a));
        }
        p.push_back(Tun::Geh(o));
        p.push_back(Tun::Schau(c));
        p
    }
    /// So many wagons find a place at all.
    fn budenzahl(&self) -> usize {
        if self.bau(self.marktort()).is_some_and(|b| b.art == Marktplatz) { 5 } else { 1 }
    }
    fn standort(&self, k: usize) -> (Ort, Ort) {
        let b = self.bau(self.marktort()).unwrap();
        if b.art == Marktplatz {
            (self.budenplaetze(b)[k], b.ort)
        } else {
            // Before the gate, on the side where nothing stands yet.
            let frei = [[5.5, 19.], [-5.5, 19.], [5.5, 15.], [-5.5, 15.], [5.5, 23.], [-5.5, 23.]].map(|p| b.welt(p)).into_iter().find(|&o| self.karte.gut(o));
            (frei.unwrap_or(b.welt([5.5, 19.])), b.welt([0., 17.]))
        }
    }
    /// Where the next wagon comes out of the wood, a wagon's length behind the one before.
    fn ankunft(&self, k: usize, egal: bool) -> Option<Ort> {
        let (tor, burg) = (self.eingang(), self.bauten[0].ort);
        let l = crate::abstand(tor, burg).max(1.);
        let hinten = |r: f32| self.hinter_der_einfahrt(tor, r).unwrap_or([tor[0] + (tor[0] - burg[0]) / l * r, tor[1] + (tor[1] - burg[1]) / l * r]);
        let leer =
            |o: &Ort| egal || !self.leute.iter().any(|m| m.fuhre == crate::leute::Fuhre::Ochse && m.zug.into_iter().flatten().chain([m.ort]).any(|z| crate::abstand(z, *o) < 8.));
        [8.5 * k as f32, 4. * k as f32].map(hinten).into_iter().filter(|&o| self.karte_frei(o)).chain([tor]).find(leer)
    }
    fn kommen(&mut self, gast: Gast, k: usize, ort: Ort) {
        self.naechste += 1;
        let id = self.naechste;
        let (platz, blick) = self.standort(k);
        let mut wagen = Vorrat::von(gast.bringt());
        // No two wagons are the same. Glass travels in straw and to order.
        for w in Ware::ALLE.into_iter().filter(|w| !matches!(w, Glas | Hopfen)) {
            wagen[w] = (wagen[w] as f32 * self.zufall.zwischen(0.6, 1.25)).round() as u16 * if self.jahrmarkt() { 2 } else { 1 };
        }
        // Whoever orders finds it on the wagon.
        let mut auftrag = [0; WAREN];
        for &(w, _) in gast.bringt() {
            wagen[w] = wagen[w].max(self.bestellt[w as usize]);
            auftrag[w as usize] = self.bestellt[w as usize];
        }
        // He has heard how it stands with us and loads what he might lend.
        if gast == Kornhaendler && self.knapp_im_winter() {
            wagen[Kohl] += self.leihmenge();
        }
        let burg = self.bauten[0].ort;
        self.haendler.push(Haendler {
            id,
            gast,
            wagen,
            taler: 60 + 20 * self.rang as i32 + (0.6 * self.kundschaft[gast as usize]) as i32,
            gehandelt: [0; WAREN],
            platz,
            blick,
            da: false,
            geschlafen: false,
            ausgeruht: false,
            umsatz: 0,
            auftrag,
            gesehen: false,
            gefragt: false,
        });
        let wer = if gast == Tuchhaendlerin { Wer::Frau } else { Wer::Mann };
        let m = self.mensch(gast.name(), wer, 0, Rolle::Haendler(id), ort, 200 + gast as u8);
        if let Some(m) = self.leute.iter_mut().find(|x| x.id == m) {
            m.fuhre = crate::leute::Fuhre::Ochse;
            // Ox and wagon still stand in the wood behind.
            m.blick = (burg[0] - ort[0]).atan2(burg[1] - ort[1]);
        }
    }
    pub(crate) fn haendler_plan(&mut self, m: &Mensch, id: u32) -> VecDeque<Tun> {
        let mut p = VecDeque::new();
        let h = self.stunde();
        let Some(i) = self.haendler.iter().position(|x| x.id == id) else {
            p.push_back(Tun::Tu(Haltung::Winken, 2., Wirkung::Fort));
            return p;
        };
        let bis = if self.haendler[i].geschlafen {
            crate::gasthaus::haendlertag(self.haendler[i].ausgeruht)
        } else if self.jahrmarkt() {
            21.5
        } else {
            // Not all three onto the road at once.
            17. + 0.25 * (id % 3) as f32
        };
        if h >= bis || h < LOS as f32 {
            if self.haendler[i].da {
                self.haendler[i].da = false;
                let n = self.haendler[i].gast.name().to_string();
                self.melde(Was::HaendlerWeg(n), m.ort);
                // The stall comes down before the ox pulls.
                p.push_back(Tun::Schau(self.haendler[i].blick));
                stand_nieder(&mut p);
                return p;
            }
            if !self.haendler[i].geschlafen
                && let Some(mut p) = self.nachtquartier(m, None)
            {
                let x = &mut self.haendler[i];
                (x.geschlafen, x.ausgeruht) = (true, true);
                p.extend([Tun::Geh(x.platz), Tun::Schau(x.blick), Tun::Tu(Haltung::Stehen, 1., Wirkung::Karre(crate::leute::Fuhre::Ochse))]);
                return p;
            }
            // With a bed at the tavern he stays, and so does his wagon.
            if let Some(b) = self.bauten.iter().find(|b| b.art == Gaestekammer && b.fertig() && !self.haendler[i].geschlafen) {
                p.push_back(Tun::Geh(b.tuer()));
                p.push_back(Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(b.id)));
                p.push_back(Tun::Bis(Haltung::Liegen, 6.5));
                self.haendler[i].geschlafen = true;
                return p;
            }
            let z = self.eingang();
            let Haendler { gast, umsatz, platz: o, blick: c, .. } = self.haendler.remove(i);
            let k = &mut self.kundschaft[gast as usize];
            *k = (*k + umsatz as f32) / 2.;
            // Ox and wagon point at the square: the bend goes round over it, not on the spot.
            let l = crate::abstand(o, c).max(0.1);
            let d = [(o[0] - c[0]) / l, (o[1] - c[1]) / l];
            let bogen = |v: f32| {
                let (s, k) = v.sin_cos();
                [c[0] + 4.2 * (d[0] * k + d[1] * s), c[1] + 4.2 * (d[1] * k - d[0] * s)]
            };
            let naeher = |a: &Ort, b: &Ort| crate::abstand(*a, z).total_cmp(&crate::abstand(*b, z));
            if crate::abstand(m.ort, o) < 2.
                && let Some(b) = [0.7, -0.7].map(bogen).into_iter().filter(|b| self.karte_frei(*b)).min_by(naeher)
            {
                p.push_back(Tun::Geh(b));
            }
            p.push_back(Tun::Geh(z));
            return p;
        }
        if !self.haendler[i].da {
            // Too close to a wall he would be sent aside each time and go round for ever: his place is where he may stand.
            let hier = self.haendler[i].platz;
            if !self.karte.gut(hier)
                && let Some(o) = self.daneben(m.id, hier)
            {
                self.haendler[i].platz = o;
            }
            if crate::abstand(m.ort, self.haendler[i].platz) > 2. {
                if self.haendler[i].geschlafen {
                    // Ox and wagon spent the night behind the stall.
                    let x = &self.haendler[i];
                    p.extend([Tun::Geh(x.platz), Tun::Schau(x.blick), Tun::Tu(Haltung::Stehen, 1., Wirkung::Karre(crate::leute::Fuhre::Ochse))]);
                    return p;
                }
                return self.anfahrt(m.ort, self.haendler[i].platz, self.haendler[i].blick);
            }
            self.haendler[i].da = true;
            // The last steps up to the counter: the stall goes up where he should stand, not where the ox has stopped him.
            let Haendler { platz, blick, .. } = self.haendler[i];
            if crate::abstand(m.ort, platz) > 0.3 && self.karte.gut(platz) {
                p.extend([Tun::Geh(platz), Tun::Schau(blick)]);
            }
            stand_auf(&mut p);
            if self.standgeld() > 0 && !self.haendler[i].geschlafen {
                p.push_back(Tun::Tu(Haltung::Ablegen, 1.6, Wirkung::Standgeld(id)));
            }
            return p;
        }
        // Whoever has been jostled aside goes back behind his counter.
        let Haendler { platz, blick, .. } = self.haendler[i];
        if (0.45..3.).contains(&crate::abstand(m.ort, platz)) && self.karte.gut(platz) && self.frei_fuer(m.id, platz) {
            p.extend([Tun::Geh(platz), Tun::Schau(blick)]);
        }
        let was = [Haltung::Reden, Haltung::Verkaufen, Haltung::Verkaufen, Haltung::Rufen][self.zufall.unter(4)];
        p.push_back(Tun::Tu(was, 9., Wirkung::Nichts));
        p
    }
    /// What a place on the square costs a dealer today.
    pub fn standgeld(&self) -> i32 {
        if self.bau(self.marktort()).is_none_or(|b| b.art != Marktplatz) {
            return 0;
        }
        STANDGELD * self.rang as i32 * if self.jahrmarkt() { 2 } else { 1 }
    }
    /// The stall is up: he lays down what the place costs, out of his own purse, before he has sold anything.
    pub(crate) fn standgeld_zahlen(&mut self, id: u32, ort: Ort) {
        let soll = self.standgeld();
        let Some(h) = self.haendler.iter_mut().find(|h| h.id == id && h.da) else { return };
        let n = soll.min(h.taler).max(0);
        h.taler -= n;
        self.standgeld_in_die_kasse(n);
        if n > 0 {
            self.melde(Was::Standgeld(n), ort);
        }
    }
    /// Somebody hands him a load: he pays, or takes it for the debt.
    pub(crate) fn verkaufe(&mut self, id: u32, w: Ware, n: u16) -> u16 {
        let Some(i) = self.haendler.iter().position(|h| h.id == id && h.da) else { return 0 };
        let zahltag = w == self.schuldware && self.haendler[i].gast == Kornhaendler && self.zahltag();
        // A load on the way is still ours. Paying a debt is not a sale.
        if !zahltag && self.steuer.gesperrt[w as usize] {
            return 0;
        }
        let (mut ab, mut taler) = (0, 0);
        while ab < n {
            let preis = self.erloes(&self.haendler[i], w);
            if zahltag && self.schuld > 0 {
                self.schuld -= 1;
            } else if preis > 0 && preis >= self.mindestens(w) && preis <= self.haendler[i].taler && !zahltag {
                let h = &mut self.haendler[i];
                h.gehandelt[w as usize] += 1;
                h.taler -= preis;
                h.umsatz += preis;
                self.verkauft_fuer(preis);
                // A village is a drop in the bucket, a market town is not.
                if self.rang >= crate::wunsch::Rang::Marktflecken {
                    self.absatz[w as usize] += 1.;
                }
                taler += preis;
            } else {
                break;
            }
            self.haendler[i].wagen[w] += 1;
            ab += 1;
        }
        self.verbrauche(w, ab);
        if taler > 0 {
            let platz = self.haendler[i].platz;
            self.melde(Was::Verkauf(w, ab, taler), platz);
        }
        ab
    }
    /// He sets down beside his stall what was bought; carriers fetch it from there.
    fn abladen(&mut self, i: usize, w: Ware, n: u16) {
        let (id, o, c) = (self.haendler[i].id, self.haendler[i].platz, self.haendler[i].blick);
        let l = crate::abstand(o, c).max(0.1);
        let v = [(c[0] - o[0]) / l, (c[1] - o[1]) / l];
        let k = self.haendler[i].gast.bringt().iter().position(|x| x.0 == w).unwrap_or(0) as f32;
        let (seite, vor) = (2.1 + 0.3 * (k % 2.), 0.7 - 0.75 * k);
        let ort = [o[0] - v[1] * seite + v[0] * vor, o[1] + v[0] * seite + v[1] * vor];
        self.buch.rein[w as usize] += n as i64;
        match self.dinge.iter_mut().find(|d| d.ware == w && crate::abstand(d.ort, ort) < 0.1) {
            Some(d) => d.menge += n,
            None => self.lege_dazu(ort, w, n),
        }
        if let Some(m) = self.leute.iter_mut().find(|m| m.rolle == Rolle::Haendler(id) && !matches!(m.haltung, Haltung::Ablegen)) {
            m.plan_abbrechen();
            m.seit = 0.;
            m.haltung = Haltung::Stehen;
            m.einplanen([Tun::Schau(ort)]);
            m.einplanen([Tun::Tu(Haltung::Ablegen, 1.6, Wirkung::Nichts)]);
            m.einplanen([Tun::Schau(c)]);
        }
    }
    /// Is the corn dealer here to fetch what he lent?
    fn zahltag(&self) -> bool {
        self.schuld > 0 && self.jahrmarkt() && self.haendler.iter().any(|h| h.gast == Kornhaendler)
    }
    /// Once a winter he lends when the stores run low.
    pub fn leiht(&self, h: &Haendler) -> bool {
        h.gast == Kornhaendler && h.da && h.wagen[Kohl] > 0 && self.knapp_im_winter()
    }
    fn knapp_im_winter(&self) -> bool {
        let essen: u32 = Ware::ESSEN.iter().map(|&w| self.bestand(w)).sum::<u32>() + self.bestand(Korn);
        self.jahreszeit() == 3 && self.schuld == 0 && self.geliehen != Some(self.jahr()) && essen < 4 * self.haushalte.len() as u32
    }
    /// Cabbage, which goes straight into the pot: what he lends now, and what he wants back.
    pub fn leihe(&self, h: &Haendler) -> (u16, u16) {
        let n = self.leihmenge().min(h.wagen[Kohl]);
        (n, (n * 6).div_ceil(5))
    }
    fn leihmenge(&self) -> u16 {
        LEIHE.1.max(LEIHE.0 * self.haushalte.len() as u16)
    }
    pub(crate) fn leihen(&mut self, id: u32) -> bool {
        let Some(i) = self.haendler.iter().position(|h| h.id == id && self.leiht(h)) else { return false };
        let (n, schuld) = self.leihe(&self.haendler[i]);
        self.haendler[i].wagen[Kohl] -= n;
        self.abladen(i, Kohl, n);
        (self.schuld, self.schuldware) = (schuld, Kohl);
        self.geliehen = Some(self.jahr());
        true
    }
    /// A whole lot has been paid for.
    pub(crate) fn posten_abladen(&mut self, id: u32, w: Ware, menge: u16, preis: i32) {
        if let Some(i) = self.haendler.iter().position(|h| h.id == id) {
            self.uebergib(i, w, menge, preis);
        }
    }
    fn uebergib(&mut self, i: usize, w: Ware, menge: u16, preis: i32) {
        let h = &mut self.haendler[i];
        h.wagen[w] -= menge;
        h.taler += preis;
        h.umsatz += preis;
        self.abladen(i, w, menge);
    }
    /// Who is here and has it for sale. What we have just sold him he does not sell back.
    pub fn am_stand(&self, w: Ware) -> Option<&Haendler> {
        self.haendler.iter().find(|h| h.wagen[w] > 0 && h.gast.bringt().iter().any(|x| x.0 == w))
    }
    /// The next market day on which somebody brings this, and who.
    pub fn bringt_wann(&self, w: Ware) -> Option<(u32, Gast)> {
        if let Some(h) = self.am_stand(w) {
            return Some((self.tag(), h.gast));
        }
        // Whoever has set out has set out, an order this morning changes nothing.
        let heute = self.tag() + (self.stunde() >= if self.anreise.is_empty() { 9. } else { LOS as f32 }) as u32;
        if heute > self.tag() && self.stunde() < 9. {
            if let Some(g) = self.anreise.iter().map(|a| a.0).find(|g| g.bringt().iter().any(|x| x.0 == w)) {
                return Some((self.tag(), g));
            }
        }
        (heute..heute + JAHR).find_map(|t| self.gaeste(t).into_iter().find(|g| g.bringt().iter().any(|x| x.0 == w)).map(|g| (t, g)))
    }
    /// Orders are paid load by load, as far as the purse goes.
    /// What is eaten and what is burnt comes first, and of the two whatever runs out sooner: with a thin purse nobody goes hungry or cold over a load of iron.
    pub(crate) fn ausliefern(&mut self) {
        let mut alle = Ware::ALLE;
        let holz = self.holz_vor_essen();
        alle.sort_by_key(|w| if w.essbar() { holz as u8 } else { if *w == Brennholz { !holz as u8 } else { 2 } });
        for w in alle {
            let (mut n, mut taler, mut spart) = (0, 0, false);
            while self.bestellt[w as usize] > 0 {
                let kostet = |h: &Haendler| if h.auftrag[w as usize] > 0 { self.festpreis(h, w) } else { self.kaufpreis(h, w) };
                let Some((i, preis)) = self.haendler.iter().enumerate().filter(|(_, h)| h.da && h.wagen[w] > 0).map(|(i, h)| (i, kostet(h))).min_by_key(|x| x.1) else { break };
                if !self.zahlt_einer(w, preis) {
                    // The next pennies belong to it, not to something cheaper.
                    spart = w.essbar() || w == Brennholz;
                    break;
                }
                let a = &mut self.haendler[i].auftrag[w as usize];
                if *a > 0 {
                    *a -= 1
                } else {
                    self.haendler[i].gehandelt[w as usize] -= 1
                }
                self.uebergib(i, w, 1, preis);
                self.bestellt[w as usize] -= 1;
                (n, taler) = (n + 1, taler + preis);
            }
            if n > 0 {
                let ort = self.haendler.iter().find(|h| h.da).map_or([0.; 2], |h| h.platz);
                self.melde(Was::Geliefert(w, n, taler), ort);
            }
            if spart {
                break;
            }
        }
    }
    /// Whoever wants it pays for it: the chest for walls and spears down to its reserve, the village for everything else.
    /// What nobody can live without the chest pays when the purses are empty, and where people hunger or freeze down to the last thaler.
    fn zahlt_einer(&mut self, w: Ware, preis: i32) -> bool {
        use crate::kasse::Posten;
        let i = w as usize;
        let uebrig = self.taler - preis;

        if self.steuer.von_hand || self.steuer.amt[i] > 0 {
            let eigens = self.steuer.von_hand || self.steuer.zusatz[i] > 0;
            if uebrig < 0 || !eigens && uebrig < self.steuer.ruecklage.max(self.eiserne_taler()) {
                return false;
            }
            self.steuer.amt[i] = self.steuer.amt[i].saturating_sub(1);
            self.steuer.zusatz[i] = self.steuer.zusatz[i].saturating_sub(1);
            self.bucht(Posten::Einkauf, -preis);
            return true;
        }
        if self.dorf_zahlt(preis) {
            return true;
        }
        if !(w.essbar() || matches!(w, Brennholz | Korn)) || uebrig < 0 {
            return false;
        }
        let not = self.haushalte.iter().any(|h| if w == Brennholz { h.kalt() > 0.3 } else { h.hunger() > 0.3 });
        if !not {
            if uebrig < self.steuer.ruecklage {
                return false;
            }
            // Keep buying for tonight before the last fire dies. Laying in more can wait.
            if uebrig < self.eiserne_taler() {
                let tage = if w == Brennholz { self.feuer_reicht() } else { self.essen_reicht() };
                if tage >= 1. {
                    return false;
                }
            }
        }
        self.bucht(Posten::Hilfe, -preis);
        true
    }
    /// How many more he buys at a price worth the way once those on the road are with him.
    fn nimmt_noch(&self, h: &Haendler, w: Ware, kommt: u16, last: u16) -> u16 {
        let mut h = h.clone();
        for k in 0..kommt + last {
            if !self.lohnt(&h, w) || h.taler < self.erloes(&h, w) {
                return k.saturating_sub(kommt);
            }
            h.taler -= self.erloes(&h, w);
            h.gehandelt[w as usize] += 1;
        }
        last
    }
    /// Carters at work who are not yet on the way to a dealer.
    fn freie_karren(&self) -> usize {
        let wagen = |b: &&crate::Bau| b.art == Karrenschuppen && b.fertig() && b.betrieb != crate::bauen::Betrieb::Steht;
        let faehrt = |b: u32| self.leute.iter().filter(move |m| m.arbeit == Some(b) && !m.krank() && !m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Verkauf(..)))));
        self.bauten.iter().filter(wagen).map(|b| faehrt(b.id).count()).sum()
    }
    /// Carries to the wagons what may be sold: an armful, or a cart full.
    pub(crate) fn markt_plan(&self, last: impl Fn(Ware) -> u16, hand: bool, p: &mut VecDeque<Tun>) -> bool {
        if !self.haendler.iter().any(|h| h.da) || self.stunde() > 16. {
            return false;
        }
        // What the notches give free goes from the store straight to his wagon, the load that brings most first.
        // In the morning bare hands leave a full load to every cart that has yet to come.
        let mut karren = if hand && self.stunde() < 12. { self.freie_karren() } else { 0 };
        let last = |w: Ware| if karren > 0 { w.last() * 5 } else { last(w) };
        let mut fuhren: Vec<(i32, &Haendler, Ware, u16)> = vec![];
        for h in self.haendler.iter().filter(|h| h.da) {
            let zahltag = h.gast == Kornhaendler && self.zahltag();
            let pump = (zahltag && !h.gast.will().contains(&self.schuldware)).then_some(&self.schuldware);
            for &w in h.gast.will().iter().chain(pump) {
                let schuld = zahltag && w == self.schuldware;
                if !schuld && (self.kerben[w as usize].is_none() || !self.lohnt(h, w)) {
                    continue;
                }
                let (kommt, liegt) = self.zum_wagen(h.id, w);
                let alle: u16 = liegt + self.haendler.iter().filter(|x| x.id != h.id).map(|x| self.zum_wagen(x.id, w).1).sum::<u16>();
                let will = if schuld { self.schuld.saturating_sub(kommt) } else { self.nimmt_noch(h, w, kommt, last(w)) };
                let kerbe = if schuld { 0 } else { self.kerbe_gilt(w).unwrap_or(0) };
                let ueber = self.bestand(w).saturating_sub(kerbe + alle as u32) as u16;
                let n = will.min(ueber).min(last(w));
                if n > 0 {
                    fuhren.push((if schuld { i32::MAX } else { self.erloes(h, w) * n as i32 }, h, w, n));
                }
            }
        }
        fuhren.sort_by_key(|f| std::cmp::Reverse(f.0));
        let hand = karren > 0;
        for (_, h, w, mut n) in fuhren {
            if karren > 0 && n > w.last() {
                (karren, n) = (karren - 1, n.saturating_sub(w.last() * 4));
            }
            if hand {
                n = n.min(w.last());
            }
            if n == 0 {
                continue;
            }
            let Some((s, q, da)) = self.quelle(h.platz, w, 1, None) else { continue };
            let n = n.min(da);
            let l = crate::abstand(h.platz, h.blick).max(0.1);
            let v = [(h.blick[0] - h.platz[0]) / l, (h.blick[1] - h.platz[1]) / l];
            let k = self.zum_wagen(h.id, w).0 as f32 % 4. * 0.8 - 1.2;
            let vor = [h.platz[0] + v[0] * 1.6 - v[1] * k, h.platz[1] + v[1] * 1.6 + v[0] * k];
            self.hole(p, s, q, w, n);
            p.push_back(Tun::Geh(vor));
            p.push_back(Tun::Schau(h.platz));
            p.push_back(Tun::Tu(Haltung::Ablegen, 1.6, Wirkung::Verkauf(h.id, w, n)));
            return true;
        }
        false
    }
}

#[cfg(test)]
mod truhe {
    use super::*;
    use crate::kasse::Posten;

    #[test]
    fn vorrat_und_spiesse_warten_beim_zahltag_not_und_eigener_auftrag_nicht() {
        let mut w = Welt::neu(1);
        w.kasse.ab = 5;
        w.steuer.ruecklage = 2;
        w.steuer.kasten = 0;
        w.haushalte.iter_mut().for_each(|h| h.beutel_leeren());
        let soll = w.eiserne_taler();
        assert!(soll > 3 && w.essen_reicht() >= 1.);
        w.taler = soll + 1;
        w.geld_zaehlen();
        let i = Waffen as usize;
        w.steuer.amt[i] = 2;
        assert!(w.zahlt_einer(Waffen, 1));
        assert_eq!(w.taler, soll);
        assert!(!w.zahlt_einer(Waffen, 1));
        assert!(!w.zahlt_einer(Korn, 1));
        assert_eq!(w.steuer.amt[i], 1);
        w.steuer.zusatz[i] = 1;
        assert!(w.zahlt_einer(Waffen, 1));
        let h = &mut w.haushalte[0];
        h.stelle_not(1., h.kalt());
        assert!(w.zahlt_einer(Kohl, 1));
        let h = &mut w.haushalte[0];
        h.stelle_not(h.hunger(), 1.);
        assert!(w.zahlt_einer(Brennholz, soll - 2));
        assert_eq!(w.taler, 0);
        assert_eq!(w.woche()[Posten::Hilfe as usize], 1 - soll);
        assert!(!w.zahlt_einer(Brennholz, 1));
        w.geldbilanz().unwrap();
    }
}

/// Sixteen fish lay on the square and nobody set up a stall, because only the stores counted.
#[test]
fn was_noch_am_markt_liegt_zaehlt_fuer_den_stand() {
    let mut w = Welt::neu(1);
    let markt = w.stelle_hin(Marktplatz, [21., 21.], 0.);
    w.nach_dem_laden();
    w.bauten.iter_mut().for_each(|b| b.stelle_lager(Fisch, 0));
    let waren = |w: &mut Welt| {
        w.staende_fuer(3, 6);
        w.staende.iter().map(|s| s.ware).collect::<Vec<_>>()
    };
    assert!(!waren(&mut w).contains(&Fisch));
    w.bau_mut(markt).unwrap().stelle_lager(Fisch, 5);
    assert!(!waren(&mut w).contains(&Fisch));
    w.bau_mut(markt).unwrap().stelle_lager(Fisch, 6);
    assert_eq!(waren(&mut w).first(), Some(&Fisch));
}

#[test]
fn an_gewoehnlichen_tagen_steht_niemand_umsonst_am_stand() {
    let mut w = Welt::neu(1);
    w.stelle_hin(Marktplatz, [21., 21.], 0.);
    w.nach_dem_laden();
    assert!(!w.haendlertag(w.tag()));
    let lager = w.bauten.iter().position(|b| b.art.lager()).unwrap();
    let daheim: Vec<u32> = w.haushalte.iter().map(|h| w.heim(h.id)).collect();
    w.bauten[lager].stelle_lager(Fisch, 20);
    w.bauten[lager].stelle_lager(Werkzeug, 20);
    let mut waren = |kohl: u16| {
        w.bauten.iter_mut().filter(|b| daheim.contains(&b.id)).for_each(|b| {
            b.stelle_lager(Fisch, 0);
            b.stelle_lager(Brot, 0);
            b.stelle_lager(Kohl, kohl)
        });
        w.staende_fuer(3, 6);
        w.staende.iter().map(|s| s.ware).collect::<Vec<_>>()
    };
    assert!(waren(0).contains(&Fisch));
    assert_eq!(waren(90), vec![]);
}
