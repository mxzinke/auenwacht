//! Whose money it is. Every household has a purse, the village a box for what lies in the common stores, and the lord a chest.
//! Work and trade fill the purses, the tax takes its part of both: at the stall at once, at the door every few days.
//! Pennies here, a hundred to the thaler, so that a tenth of a small sum is not nothing. None of them comes from nowhere: `geldbilanz`.
use crate::bauen::Art::*;
use crate::gelegenheit::Ruf;
use crate::kasse::Posten;
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::welt::Was;
use crate::{Haushalt, JAHRESZEIT, Ort, WAREN, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};

pub const PFENNIG: i32 = 100;
/// The tithe: nobody grumbles at it. And the most one can ask for.
pub const ZEHNT: u8 = 10;
pub const HOECHSTSATZ: u8 = 50;
/// Every house is visited once in so many days.
pub const STEUERTAGE: u32 = crate::kalender::RUNDE;
/// Thalers that stay in the chest before the village buys anything out of it, unless the player says otherwise.
pub const RUECKLAGE: i32 = 20;
/// Pennies a head spends in a day if the purse bears it, and what part of the purse at most leaves the house on one day.
const LEBEN: i32 = 170;
const HOECHSTENS: i32 = 2;
/// One in so many of the pennies a head has put by is spent besides.
const WOHLLEBEN: i32 = 12;
/// What a head brings along in the purse, and what nobody takes from it at the door.
pub const MITGIFT: i32 = 400;
const NOTGROSCHEN: i32 = 60;
/// Pennies for every head that stay in the box overnight for the next wagon, by season: in autumn people put by for the winter.
const VORSCHUSS: [i32; 4] = [30, 30, 120, 60];
/// Shares in what the box pays out of an evening.
const TEILE: [i32; 3] = [10, 7, 3];
/// So many houses one can visit on a round.
const HAEUSER: usize = 7;
/// So often the money was not there until it is said aloud, and so many days between two who stand before the castle about it.
const GEDULD: u8 = 2;
const FALLRUHE: u32 = 6;
/// Days somebody gets who is given time.
pub const AUFSCHUB: u32 = 2 * STEUERTAGE;
/// The hours of the round.
const RUNDE: (f32, f32) = (8.6, 15.);
/// The market is over, and somebody brings the till to the castle.
const KASSENSTURZ: f32 = 16.6;
/// So near a robber has to be to the purse.
const ARMLANG: f32 = 2.2;
/// What part of the way from what one is used to to what is asked for is gone in a day.
const GEWOEHNT: f32 = 0.3;
/// How many days the forecast looks back.
const RUECK: usize = 2 * JAHRESZEIT as usize;

/// Goes from door to door with a purse and a tally, or fetches the till from the market.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sammler {
    pub mensch: u32,
    /// Pennies in the purse at the belt.
    pub geld: i32,
    /// Households still to be visited.
    pub haeuser: Vec<u32>,
    /// The till is still on the square.
    pub markt: bool,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Steuer {
    /// Per cent of everything earned and everything traded, and what it feels like: people get used to it over days.
    pub satz: u8,
    pub gefuehlt: f32,
    /// Highest rate since the last morning, including the rate before the first change.
    #[serde(default)]
    pub spitze: u8,
    /// Below this the chest buys nothing by itself.
    pub ruecklage: i32,
    /// Goods the player keeps from every dealer.
    #[serde(deserialize_with = "crate::reihe")]
    pub gesperrt: [bool; WAREN],
    /// What the village has in common, from what it has sold: it pays the dealers and, in the evening, everybody who works.
    pub kasten: i32,
    /// The lord's part, in the till on the square until somebody brings it.
    pub stand: i32,
    /// Pennies in the chest that are no thaler yet.
    pub krume: i32,
    /// So much of what is ordered the chest pays for, and what was asked for on top.
    #[serde(deserialize_with = "crate::reihe")]
    pub amt: [u16; WAREN],
    #[serde(deserialize_with = "crate::reihe")]
    pub zusatz: [u16; WAREN],
    /// Food, firewood: too little of it to sell any.
    pub knapp: [bool; 2],
    pub sammler: Vec<Sammler>,
    /// The day of the last round, counted from one.
    pub runde: u32,
    /// Gross pennies before concealment, separately for households and foreign trade.
    /// Old saves only recorded what was declared. Start a fresh forecast for those.
    #[serde(default, rename = "brutto")]
    tage: VecDeque<[i32; 2]>,
    tag: u32,
    /// Pennies that came into the valley and left it. None in a save from before anybody had a purse.
    buch: Option<[i64; 2]>,
    /// This family cannot pay and will stand before the castle, and when the last one did.
    pub fall: Option<u32>,
    pub fall_seit: f64,
    pub letzter_fall: u32,
    /// For probes: nobody buys, sells or puts by anything of his own accord.
    pub von_hand: bool,
}
impl Default for Steuer {
    fn default() -> Self {
        Self {
            satz: ZEHNT,
            gefuehlt: ZEHNT as f32,
            spitze: ZEHNT,
            ruecklage: RUECKLAGE,
            gesperrt: [false; WAREN],
            kasten: 0,
            stand: 0,
            krume: 0,
            amt: [0; WAREN],
            zusatz: [0; WAREN],
            knapp: [false; 2],
            sammler: vec![],
            runde: 0,
            tage: VecDeque::new(),
            tag: 0,
            buch: None,
            fall: None,
            fall_seit: 0.,
            letzter_fall: 0,
            von_hand: false,
        }
    }
}
/// What a rate is expected to do.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Vorschau {
    /// Thalers a day.
    pub taler: f32,
    /// What it does to the mood of every family once they are used to it.
    pub laune: f32,
}
/// Less than the tithe makes glad, a little more is grumbled at, much more is not borne.
pub fn steuerlaune(satz: f32) -> f32 {
    let x = (satz - ZEHNT as f32) / 10.;
    if x <= 0. { -0.15 * x } else { -0.1 * x - 0.085 * x * x }
}
fn anteil(pfennig: i32, satz: u8) -> i32 {
    (pfennig as i64 * satz as i64 / 100) as i32
}
fn mal(pfennig: i32, teil: f32) -> i32 {
    (pfennig as f64 * teil as f64) as i32
}
impl Welt {
    // The book
    /// Every penny in the valley, wherever it is.
    fn alles_geld(&self) -> i64 {
        let s = &self.steuer;
        self.taler as i64 * PFENNIG as i64
            + [s.krume, s.kasten, s.stand].into_iter().map(i64::from).sum::<i64>()
            + s.sammler.iter().map(|x| x.geld as i64).sum::<i64>()
            + self.haushalte.iter().map(|h| h.beutel as i64).sum::<i64>()
    }
    /// No penny is conjured either.
    pub fn geldbilanz(&self) -> Result<(), String> {
        let [rein, raus] = self.steuer.buch.unwrap_or_default();
        let da = self.alles_geld();
        if da == rein - raus { Ok(()) } else { Err(format!("Geld: {da} Pfennige da, {} erwartet", rein - raus)) }
    }
    /// Pennies that come into the valley, or leave it.
    pub(crate) fn fremdes_geld(&mut self, pfennig: i32) {
        let b = self.steuer.buch.get_or_insert_default();
        if pfennig > 0 { b[0] += pfennig as i64 } else { b[1] -= pfennig as i64 }
    }
    /// From now on the book holds what is there.
    pub fn geld_zaehlen(&mut self) {
        self.steuer.buch = Some([self.alles_geld(), 0]);
    }
    /// A save from before anybody had a purse: everybody gets one, as full as if they had just come.
    pub(crate) fn alte_beutel(&mut self) {
        if self.steuer.buch.is_some() {
            return;
        }
        let tag = self.tag() + 1;
        let (koepfe, _) = self.koepfe_und_haende();
        for h in &mut self.haushalte {
            h.beutel = MITGIFT * koepfe.get(&h.id).copied().unwrap_or(0);
            h.besteuert = tag.saturating_sub(h.id % STEUERTAGE);
        }
        self.geld_zaehlen();
    }
    /// What a new family brings along.
    pub(crate) fn mitgift(&mut self, id: u32, koepfe: usize) {
        let n = MITGIFT * koepfe as i32;
        let tag = self.tag() + 1;
        if let Some(h) = self.haushalte.iter_mut().find(|h| h.id == id) {
            // Not all of them on the same day.
            (h.beutel, h.besteuert) = (n, tag.saturating_sub(h.id % STEUERTAGE));
            self.fremdes_geld(n);
        }
    }
    /// Pennies for the chest, as far as they make thalers.
    pub(crate) fn einzahlen(&mut self, was: Posten, pfennig: i32) -> i32 {
        self.steuer.krume += pfennig;
        let taler = self.steuer.krume / PFENNIG;
        self.steuer.krume -= taler * PFENNIG;
        self.bucht_innen(was, taler);
        taler
    }
    /// Thalers out of the chest into the purse of a family: pay is earned like anything else.
    pub(crate) fn in_den_beutel(&mut self, haushalt: u32, taler: i32) {
        let tag = self.tag();
        match self.haushalte.iter_mut().find(|h| h.id == haushalt) {
            Some(h) => {
                h.beutel += taler * PFENNIG;
                if !self.erlasse.steuerfrei(h, tag) {
                    h.verdient += taler * PFENNIG;
                }
            }
            None => self.steuer.kasten += taler * PFENNIG,
        }
    }
    /// A family pays the lord, as much of it as it has.
    pub(crate) fn aus_dem_beutel(&mut self, was: Posten, haushalt: u32, taler: i32) -> i32 {
        let Some(h) = self.haushalte.iter_mut().find(|h| h.id == haushalt) else { return 0 };
        let n = taler.min(h.beutel / PFENNIG).max(0);
        h.beutel -= n * PFENNIG;
        self.bucht_innen(was, n);
        n
    }
    // The levers
    pub(crate) fn steuersatz(&mut self, satz: u8) {
        let s = &mut self.steuer;
        s.spitze = s.spitze.max(s.satz).max(satz.min(HOECHSTSATZ));
        s.satz = satz.min(HOECHSTSATZ);
    }
    /// Gross amounts used for the slider, including trade that needs no collector.
    pub fn steuerbasis(&self) -> (usize, i64, i64) {
        let tage = &self.steuer.tage;
        (tage.len(), tage.iter().map(|t| t[0] as i64).sum(), tage.iter().map(|t| t[1] as i64).sum())
    }
    /// What this rate will bring a day, and what people will say.
    pub fn steuer_vorschau(&self, satz: u8) -> Vorschau {
        let satz = satz.min(HOECHSTSATZ);
        let s = &self.steuer;
        let wille = self.zahlt_im_schnitt(steuerlaune(satz as f32) - steuerlaune(s.gefuehlt));
        let (tage, heim, handel) = self.steuerbasis();
        let am_tag = if tage > STEUERTAGE as usize { (heim as f32 * wille + handel as f32) / (tage - 1) as f32 } else { 2. * (LEBEN * self.einwohner() as i32) as f32 * wille };
        Vorschau { taler: am_tag * satz as f32 / 100. / PFENNIG as f32, laune: steuerlaune(satz as f32) }
    }
    /// Thalers all families have together.
    pub fn volksvermoegen(&self) -> i32 {
        self.haushalte.iter().map(|h| h.beutel).sum::<i32>() / PFENNIG
    }
    fn steuergrund(&mut self, wo: usize, pfennig: i32) {
        let (tag, s) = (self.tag(), &mut self.steuer);
        if s.tage.is_empty() || tag > s.tag + RUECK as u32 {
            (s.tag, s.tage) = (tag, [[0; 2]].into());
        }
        while s.tag < tag {
            s.tag += 1;
            s.tage.push_back([0; 2]);
            if s.tage.len() > RUECK {
                s.tage.pop_front();
            }
        }
        if let Some(t) = s.tage.back_mut() {
            t[wo] += pfennig;
        }
    }
    // The day
    /// Heads and shares of each household.
    fn koepfe_und_haende(&self) -> (HashMap<u32, i32>, HashMap<u32, i32>) {
        let (mut koepfe, mut teile) = (HashMap::new(), HashMap::new());
        for m in self.dorf().filter(|m| m.tot().is_none() && !m.fort) {
            *koepfe.entry(m.haushalt).or_insert(0) += 1;
            if m.wer != Wer::Kind {
                // A guard has his pay, and whoever lies ill is not forgotten.
                let k = if !m.tauglich() || self.im_sold(m) && self.zahlt_sold() { 2 } else { m.arbeit.is_none() as usize };
                *teile.entry(m.haushalt).or_insert(0) += TEILE[k];
            }
        }
        (koepfe, teile)
    }
    pub(crate) fn steuer_stunde(&mut self, h: u32) {
        match h {
            6 => {
                let s = &mut self.steuer;
                s.gefuehlt += (s.spitze.max(s.satz) as f32 - s.gefuehlt) * GEWOEHNT;
                s.spitze = s.satz;
            }
            18 => self.tagesgeld(),
            // Whatever is still at somebody's belt or on the square is brought in before the lights go out.
            21 if !self.alarm() => {
                let n = self.steuer.sammler.drain(..).map(|s| s.geld).sum::<i32>() + std::mem::take(&mut self.steuer.stand);
                self.einzahlen(Posten::Zehnt, n);
            }
            _ => {}
        }
    }
    /// The market closes: what everybody has bought today of everybody else, and what the box pays for the work.
    fn tagesgeld(&mut self) {
        let (koepfe, teile) = self.koepfe_und_haende();
        let tag = self.tag();
        let leben = LEBEN - self.schankausfall();
        let (mut handel, mut gezeigt) = (0, 0);
        for h in &mut self.haushalte {
            let n = koepfe.get(&h.id).copied().unwrap_or(0).max(1);
            let kauf = (n * leben + h.beutel / WOHLLEBEN).min(h.beutel / HOECHSTENS);
            h.beutel -= kauf;
            handel += kauf;
            gezeigt += mal(kauf, h.zahlt());
        }
        let abgabe = anteil(gezeigt, self.steuer.satz);
        self.steuergrund(0, handel);
        self.steuer.kasten += handel - abgabe;
        self.marktanteil(abgabe);
        let alle: i32 = koepfe.values().sum();
        let (topf, summe) = ((self.steuer.kasten - VORSCHUSS[self.jahreszeit() as usize % 4] * alle).max(0) as i64, teile.values().sum::<i32>().max(1) as i64);
        for h in &mut self.haushalte {
            let n = (topf * teile.get(&h.id).copied().unwrap_or(0) as i64 / summe) as i32;
            h.beutel += n;
            if !self.erlasse.steuerfrei(h, tag) {
                h.verdient += n;
            }
            self.steuer.kasten -= n;
        }
    }
    /// The lord's part of a trade: into the till on the square, or straight through the gate where there is no square yet.
    fn marktanteil(&mut self, pfennig: i32) {
        if self.hat(Marktplatz) {
            self.steuer.stand += pfennig;
        } else {
            self.einzahlen(Posten::Markt, pfennig);
        }
    }
    /// A dealer has paid so many thalers for our goods.
    pub(crate) fn verkauft_fuer(&mut self, taler: i32) {
        let n = taler * PFENNIG;
        self.fremdes_geld(n);
        self.steuergrund(1, n);
        let abgabe = anteil(n, self.steuer.satz);
        self.steuer.kasten += n - abgabe;
        self.marktanteil(abgabe);
    }
    /// Money a dealer leaves for his place goes into the same till.
    pub(crate) fn standgeld_in_die_kasse(&mut self, taler: i32) {
        self.fremdes_geld(taler * PFENNIG);
        self.marktanteil(taler * PFENNIG);
    }
    /// The village pays a dealer: out of the box, else whoever has most lends it. The tax comes on top.
    pub(crate) fn dorf_zahlt(&mut self, taler: i32) -> bool {
        let n = taler * PFENNIG;
        let abgabe = anteil(n, self.steuer.satz);
        let mut fehlt = n + abgabe - self.steuer.kasten;
        while fehlt > 0 {
            // Nobody gives his last pennies, and each only a part of what is there.
            let Some(h) = self.haushalte.iter_mut().max_by_key(|h| h.beutel).filter(|h| h.beutel > 4 * NOTGROSCHEN) else { break };
            let k = fehlt.min(h.beutel / 4);
            h.beutel -= k;
            self.steuer.kasten += k;
            fehlt -= k;
        }
        if fehlt > 0 {
            return false;
        }
        self.steuer.kasten -= n + abgabe;
        self.fremdes_geld(-n);
        self.steuergrund(1, n);
        self.marktanteil(abgabe);
        true
    }
    // From door to door
    fn auf_der_runde(m: &Mensch) -> bool {
        m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Steuer(_) | Wirkung::Marktkasse | Wirkung::Steuerbeutel)))
    }
    /// Who has the lord's money at his belt or is out for it.
    pub fn ist_sammler(&self, id: u32) -> bool {
        self.steuer.sammler.iter().any(|s| s.mensch == id)
    }
    /// Once a second.
    pub(crate) fn steuer_sekunde(&mut self) {
        self.sammler_beraubt();
        if self.alarm() {
            return;
        }
        let (tag, h) = (self.tag() + 1, self.stunde());
        if (RUNDE.0..RUNDE.1).contains(&h) && self.steuer.runde != tag && self.steuer.sammler.is_empty() {
            self.steuer.runde = tag;
            self.runde_beginnen();
        }
        if self.steuer.stand > 0 && h >= KASSENSTURZ && h < 21. && self.steuer.sammler.iter().all(|s| !s.markt) {
            let ort = self.bau(self.marktort()).map_or([0.; 2], |b| b.ort);
            if let Some(id) = self.helfer(ort, &[]).into_iter().next() {
                self.steuer.sammler.push(Sammler { mensch: id, geld: 0, haeuser: vec![], markt: true });
            }
        }
        for i in 0..self.steuer.sammler.len() {
            let s = &self.steuer.sammler[i];
            let m = self.wer(s.mensch).filter(|m| m.tauglich() && m.tot().is_none() && !m.fort);
            if m.is_some_and(Self::auf_der_runde) {
                continue;
            }
            // Fallen ill or gone: somebody else takes the purse up where it is.
            // A story comes first, down to the hat that has to go back; the doors can wait that long.
            let spielt = |m: &Mensch| m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Requisit(..))));
            let id = if m.is_some_and(|m| Self::rufbar(m) && self.nichts_vor(m) && !spielt(m)) {
                s.mensch
            } else if m.is_none() || self.takt.is_multiple_of(400) {
                let schon: Vec<u32> = self.steuer.sammler.iter().map(|s| s.mensch).collect();
                let Some(id) = self.helfer(self.bauten[0].tuer(), &schon).into_iter().next() else { continue };
                id
            } else {
                continue;
            };
            self.steuer.sammler[i].mensch = id;
            let plan = self.sammlerplan(&self.steuer.sammler[i], h);
            self.rufe(id, plan);
        }
    }
    /// Whose turn it is, in one round for every handful of houses.
    fn runde_beginnen(&mut self) {
        let tag = self.tag() + 1;
        let faellig = |h: &&Haushalt| tag >= h.besteuert + STEUERTAGE && (h.verdient > 0 || h.schuldet > 0) && !h.koffer();
        let burg = self.bauten[0].ort;
        let mut v: Vec<(f32, u32)> = self
            .haushalte
            .iter()
            .filter(faellig)
            .map(|h| {
                let o = self.bau(self.heim(h.id)).map_or(burg, |b| b.ort);
                ((o[0] - burg[0]).atan2(o[1] - burg[1]), h.id)
            })
            .collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        if v.is_empty() {
            return;
        }
        let tor = self.bauten[0].tuer();
        let wer = self.helfer(tor, &[]);
        // Of the free hands at most a third.
        let n = v.len().div_ceil(HAEUSER).min(wer.len().div_ceil(3));
        for (id, haeuser) in wer.into_iter().zip(v.chunks(v.len().div_ceil(n.max(1)))) {
            // The nearest door next, or he crosses the village for every one of them.
            let mut offen: Vec<(u32, Ort)> = haeuser.iter().filter_map(|h| Some((h.1, self.bau(self.heim(h.1))?.tuer()))).collect();
            let (mut hier, mut reihe) = (tor, vec![]);
            while let Some(k) = (0..offen.len()).min_by(|&a, &b| abstand(offen[a].1, hier).total_cmp(&abstand(offen[b].1, hier))) {
                let (h, o) = offen.swap_remove(k);
                hier = o;
                reihe.push(h);
            }
            self.steuer.sammler.push(Sammler { mensch: id, geld: 0, haeuser: reihe, markt: false });
        }
    }
    fn sammlerplan(&self, s: &Sammler, stunde: f32) -> Vec<Tun> {
        let burg = &self.bauten[0];
        let (tor, hof) = (burg.tuer(), burg.ort);
        let mut p = vec![];
        if s.markt
            && let Some(b) = self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig())
        {
            let o = b.neben_buehne(self.land.strasse(), 0.5, 4.4);
            p.extend([Tun::Geh(o), Tun::Schau(b.ort), Tun::Tu(Haltung::Suchen, 3., Wirkung::Nichts), Tun::Tu(Haltung::Heben, 1.4, Wirkung::Marktkasse)]);
        }
        for &h in s.haeuser.iter().filter(|_| stunde < 19.) {
            let Some(b) = self.bau(self.heim(h)) else { continue };
            if b.art == Wohnhaus {
                let [vor, blatt] = b.klopfplatz();
                p.extend([Tun::Geh(vor), Tun::Schau(blatt), Tun::Tu(Haltung::Klopfen, 2.4, Wirkung::Nichts), Tun::Tu(Haltung::Stehen, 1.6, Wirkung::Nichts)]);
            } else {
                p.extend([Tun::Geh(b.tuer()), Tun::Schau(b.ort)]);
            }
            p.push(Tun::Tu(Haltung::Reden, 3.4, Wirkung::Steuer(h)));
        }
        p.extend([Tun::Geh(tor), Tun::Schau(hof), Tun::Tu(Haltung::Ablegen, 1.6, Wirkung::Steuerbeutel)]);
        p
    }
    /// The till goes into the purse of whoever came for it.
    pub(crate) fn marktkasse(&mut self, id: u32) {
        let n = std::mem::take(&mut self.steuer.stand);
        match self.steuer.sammler.iter_mut().find(|s| s.mensch == id) {
            Some(s) => (s.geld, s.markt) = (s.geld + n, false),
            None => self.steuer.stand = n,
        }
    }
    /// The purse is emptied into the chest: only now it counts.
    pub(crate) fn steuerbeutel(&mut self, id: u32, ort: Ort) {
        let Some(i) = self.steuer.sammler.iter().position(|s| s.mensch == id) else { return };
        let s = self.steuer.sammler.remove(i);
        let vom_markt = s.haeuser.is_empty() && self.stunde() >= KASSENSTURZ;
        let n = self.einzahlen(if vom_markt { Posten::Markt } else { Posten::Zehnt }, s.geld);
        if n > 0 {
            self.melde(Was::Abgabe(n), ort);
        }
    }
    /// At the door: what is due, as far as the purse bears it.
    pub(crate) fn einfordern(&mut self, sammler: u32, haushalt: u32) {
        let (tag, satz) = (self.tag() + 1, self.steuer.satz);
        let koepfe = self.dorf().filter(|m| m.haushalt == haushalt && m.tot().is_none()).count() as i32;
        let Some(i) = self.haushalte.iter().position(|h| h.id == haushalt) else { return };
        let ehrlich = if self.haushalte[i].besteuert == tag { 1. } else { self.nachspiel_an_der_tuer(haushalt, self.haushalte[i].zahlt()) };
        let Some(s) = self.steuer.sammler.iter_mut().find(|s| s.mensch == sammler) else { return };
        s.haeuser.retain(|h| *h != haushalt);
        let h = &mut self.haushalte[i];
        if h.besteuert == tag {
            return;
        }
        let brutto = h.verdient;
        let gezeigt = mal(brutto, ehrlich);
        let wartet = tag < h.gestundet;
        let soll = anteil(gezeigt, satz) + if wartet { 0 } else { h.schuldet };
        let n = soll.min(h.beutel - NOTGROSCHEN * koepfe).max(0);
        h.beutel -= n;
        s.geld += n;
        h.schuldet += soll - n - if wartet { 0 } else { h.schuldet };
        (h.verdient, h.besteuert) = (0, tag);
        if h.schuldet >= PFENNIG && !wartet {
            h.saeumig = h.saeumig.saturating_add(1);
        } else if !wartet {
            // The word was kept, and that is remembered on both sides.
            if h.gestundet > 0 {
                (h.gestundet, h.dank) = (0, (h.dank + 0.2).min(1.));
            }
            h.saeumig = 0;
        }
        if h.saeumig >= GEDULD && self.steuer.fall.is_none() {
            if tag >= self.steuer.letzter_fall + FALLRUHE {
                (self.steuer.fall, self.steuer.fall_seit) = (Some(haushalt), self.zeit);
            } else {
                // Said quietly at the door: half of it is let go.
                h.schuldet /= 2;
            }
        }
        self.steuergrund(0, brutto);
    }
    /// A robber who gets hold of him has the purse.
    fn sammler_beraubt(&mut self) {
        if self.banden.is_empty() {
            return;
        }
        for i in 0..self.steuer.sammler.len() {
            let s = &self.steuer.sammler[i];
            let Some(m) = self.wer(s.mensch).filter(|_| s.geld >= PFENNIG) else { continue };
            let nah = |r: &&Mensch| matches!(r.rolle, Rolle::Raeuber(_)) && r.tot().is_none() && abstand(r.ort, m.ort) < ARMLANG;
            let Some((dieb, Rolle::Raeuber(bande))) = self.leute.iter().find(nah).map(|r| (r.id, r.rolle)) else { continue };
            let (name, ort, taler) = (m.name.clone(), m.ort, s.geld / PFENNIG);
            let Some(b) = self.banden.iter_mut().find(|b| b.id == bande && b.truhe >= 0) else { continue };
            // With the band it lies in the same bag as the lord's own thalers, and comes back the same way.
            if b.truhe == 0 {
                b.traeger = dieb;
            }
            b.truhe += taler;
            self.steuer.sammler[i].geld -= taler * PFENNIG;
            self.fremdes_geld(-taler * PFENNIG);
            self.melde(Was::Beutelraub(name, taler), ort);
        }
    }
    // Who cannot pay
    /// Somebody of the family that cannot pay, to stand before the castle.
    pub(crate) fn schuldner(&self) -> Option<&Mensch> {
        let h = self.steuer.fall?;
        self.haushalt(h).filter(|h| h.schuldet >= PFENNIG && !h.koffer())?;
        self.dorf().find(|m| m.haushalt == h && m.tauglich() && Self::rufbar(m) && !self.ist_wache(m) && !self.am_tor(m))
    }
    /// Thalers this family owes, rounded up.
    pub fn steuerschuld(&self, haushalt: u32) -> i32 {
        self.haushalt(haushalt).map_or(0, |h| (h.schuldet + PFENNIG - 1) / PFENNIG)
    }
    /// What could be taken from them by force.
    pub fn pfaendbar(&self, haushalt: u32) -> i32 {
        self.haushalt(haushalt).map_or(0, |h| h.schuldet.min(h.beutel) / PFENNIG)
    }
    /// Let go, given time, or taken from them.
    pub(crate) fn schuldspruch(&mut self, haushalt: u32, k: u8) {
        self.regie.leumund.zieh([Ruf::Mild, Ruf::Gerecht, Ruf::Streng][k.min(2) as usize]);
        let tag = self.tag() + 1;
        (self.steuer.fall, self.steuer.letzter_fall) = (None, tag);
        let pfand = self.pfaendbar(haushalt);
        let Some(h) = self.haushalte.iter_mut().find(|h| h.id == haushalt) else { return };
        h.saeumig = 0;
        match k {
            0 => h.schuldet = 0,
            1 => h.gestundet = tag + AUFSCHUB,
            _ => {
                h.schuldet = 0;
                self.aus_dem_beutel(Posten::Zehnt, haushalt, pfand);
            }
        }
    }
    pub(crate) fn steuer_verleidet(&self, h: &Haushalt) -> bool {
        self.steuer.gefuehlt >= FLUCHT && h.laune < 0.
    }
    /// The tax alone drives them out: so many days they have looked for something better.
    pub(crate) fn geht_wegen_steuer(&self, h: &Haushalt) -> bool {
        self.steuer_verleidet(h) && self.haushalte.iter().filter(|x| x.koffer() && x.gepackt() >= self.tag()).count() < 1 + self.haushalte.len() / 15
    }
    /// Word gets round on the road: how many of those who would come still do.
    pub(crate) fn steuer_schreckt(&self) -> f32 {
        1. - ((self.steuer.gefuehlt - 20.) / 15.).clamp(0., 1.)
    }
}
/// From this rate on families pack.
const FLUCHT: f32 = 27.;

#[test]
fn groll_aendert_die_vorschau_auch_mit_vollen_buechern() {
    let mut w = Welt::neu(3);
    w.steuer.tage = vec![[10000, 0]; STEUERTAGE as usize + 1].into();
    for h in &mut w.haushalte {
        (h.laune, h.dank) = (0.5, 0.5);
    }
    let ganz = w.steuer_vorschau(ZEHNT).taler;
    for h in &mut w.haushalte {
        h.dank = -0.5;
    }
    assert!(ganz > 0. && w.steuer_vorschau(ZEHNT).taler <= ganz * 0.5);
    let mut w = Welt::laden(&w.speichern()).unwrap();
    assert_eq!(w.steuer.tage.len(), STEUERTAGE as usize + 1);
    for h in &mut w.haushalte {
        h.laune = -1.;
    }
    assert_eq!(w.steuer_vorschau(ZEHNT).taler, 0.);
}

/// A verdict used to send the collector away every second, just before the tax round sent him back.
#[test]
fn dauerlauf_erst_den_steuerbeutel_abgeben() {
    let w = Welt::neu(1);
    let mut m = w.dorf().find(|m| m.tauglich()).unwrap().clone();
    let s = Sammler { mensch: m.id, geld: 189, haeuser: vec![], markt: false };
    m.plan = w.sammlerplan(&s, 12.).into();
    while !m.plan.is_empty() {
        assert!(!w.nichts_vor(&m));
        m.plan.pop_front();
    }
    assert!(w.nichts_vor(&m));
}
