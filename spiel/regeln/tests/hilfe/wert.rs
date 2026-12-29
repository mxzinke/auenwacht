//! Is a question worth asking? At least two ways somebody would go, a price one can see, and something that comes of it later.
//! The little stories are judged by their numbers alone, the older ones by hand.
use regeln::{
    Art,
    gelegenheit::{Fall, Folge, Gelegenheit, Seite, Weg},
    klein::KLEIN,
    vorfall::{Fremd, Sache},
    wunsch::Anliegen,
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Klasse {
    /// Two who want different things.
    Konflikt,
    /// The lord alone has to weigh something.
    Abwaegen,
    /// Where, what and when to build or buy.
    Plan,
    /// Dealers on the square.
    Markt,
    Kampf,
    /// To smile at. Nothing depends on it.
    Anekdote,
    /// Bring me this, fetch me that.
    Botengang,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Wert {
    pub wege: bool,
    pub preis: bool,
    pub folge: bool,
    pub klasse: Klasse,
}
impl Wert {
    pub fn lohnt(self) -> bool {
        // The market shall run by itself: a dealer in the picture is nothing to decide.
        self.wege && self.preis && self.folge && self.klasse != Klasse::Markt
    }
}
/// Below this nobody notices a mood, see wirkt.rs.
const MERKLICH: f32 = 0.04;

fn klein(k: u8) -> Wert {
    let x = &KLEIN[k as usize];
    let [wege, preis, folge] = regeln::klein::gewicht(k);
    let klasse = match () {
        _ if !(wege && preis && folge) => Klasse::Anekdote,
        _ if x.mit == regeln::klein::Mit::Keiner => Klasse::Abwaegen,
        _ => Klasse::Konflikt,
    };
    Wert { wege, preis, folge, klasse }
}
pub fn geschichte(s: Sache) -> Wert {
    use Klasse::*;
    let w = |wege, preis, folge, klasse| Wert { wege, preis, folge, klasse };
    match s {
        Sache::Klein(k) => klein(k),
        // To send for the child oneself is free and always right.
        Sache::Verlaufen => w(false, false, true, Anekdote),
        // His or theirs: they remember how open his hand is.
        Sache::Fund => w(true, true, true, Abwaegen),
        // The day shows who was right.
        Sache::Wette => w(true, true, true, Abwaegen),
        Sache::Nachbar | Sache::Hochzeit | Sache::Herold => w(true, true, true, Abwaegen),
        Sache::Nickerchen => w(true, false, false, Anekdote),
        Sache::Schlafwandler | Sache::Nachtsuche | Sache::Raschelt => w(false, false, false, Anekdote),
        // For one loaf nobody is sent away. The thief is a trap one cannot see.
        Sache::Fremder(Fremd::Gauner) => w(true, false, true, Anekdote),
        Sache::Fremder(_) => w(false, true, true, Anekdote),
        Sache::Lagerfeuer => w(true, true, true, Abwaegen),
        // Something else waits for it, but nobody sees what.
        Sache::Morgenplan => w(true, false, true, Botengang),
        Sache::Nachtwache => w(true, false, false, Botengang),
        Sache::Zecher => w(true, true, false, Anekdote),
        Sache::Fruehauf => w(true, true, true, Abwaegen),
        Sache::Hahn => w(true, true, true, Konflikt),
        Sache::Einkauf | Sache::Tausch => w(true, true, true, Markt),
    }
}
/// What somebody asks for at the gate. A no pleases nobody and costs only the asker: that is no second way.
pub fn bitte(a: Anliegen) -> Wert {
    match a {
        Anliegen::Fest => Wert { wege: true, preis: true, folge: true, klasse: Klasse::Abwaegen },
        _ => Wert { wege: false, preis: true, folge: true, klasse: Klasse::Botengang },
    }
}
/// Winter, neighbours, castle and land carry on for a long time. All else is over by the evening.
pub fn grosse_frage(f: Fall) -> bool {
    matches!(f, Fall::Winter(_) | Fall::Land(_) | Fall::Herrschaft(_))
}
pub fn grosse_geschichte(s: Sache) -> bool {
    s == Sache::Herold || matches!(s, Sache::Klein(k) if KLEIN[k as usize].frage.is_some())
}
pub fn grosser_bau(a: Art) -> bool {
    a.burgteil() || a.vorhaben() || a == Art::Burg
}
/// Every story there is.
pub fn alle() -> impl Iterator<Item = Sache> {
    use Sache::*;
    let gross = [
        Verlaufen,
        Fund,
        Wette,
        Nachbar,
        Hochzeit,
        Nickerchen,
        Schlafwandler,
        Nachtsuche,
        Herold,
        Einkauf,
        Lagerfeuer,
        Morgenplan,
        Nachtwache,
        Zecher,
        Raschelt,
        Fruehauf,
        Hahn,
        Tausch,
    ];
    let fremd = [Fremd::Spielmann, Fremd::Bader, Fremd::Soldat, Fremd::Pilger, Fremd::Gauner].map(Fremder);
    gross.into_iter().chain(fremd).chain((0..KLEIN.len() as u8).map(Klein))
}

/// Thalers, goods, him, her, the village, their bond and the neighbour's book.
fn wegbilanz(fall: Fall, w: &Weg) -> [f32; 7] {
    let mut b = [0.; 7];
    b[0] -= w.taler as f32;
    b[1] -= w.ware.map_or(0., |(w, n)| (w.wert() * n as i32) as f32);
    for f in &w.folgen {
        match *f {
            Folge::Taler(n) => b[0] += n as f32,
            Folge::Ware(w, n) => b[1] += (w.wert() * n) as f32,
            Folge::Dank(Seite::Er, x) => b[2] += x,
            Folge::Dank(Seite::Sie, x) => b[3] += x,
            Folge::DankAllen(x) => b[4] += x,
            Folge::Bund(x) => b[5] += x,
            Folge::Eigen(n) if matches!(fall, Fall::Herrschaft(_)) => b[6] += regeln::nachbarfragen::gewicht(n),
            Folge::Ruf(_) | Folge::Spaeter(..) | Folge::Eigen(_) => {}
        }
    }
    b
}
/// A question of the director, judged by its numbers alone.
pub fn frage(g: &Gelegenheit) -> Wert {
    let b: Vec<_> = g.wege.iter().map(|w| wegbilanz(g.was, w)).collect();
    let schlaegt = |a: &[f32; 7], x: &[f32; 7]| a != x && a.iter().zip(x).all(|(a, x)| a >= x);
    // Two neighbours remember it, and no thaler shows that.
    let gunst = g.was == regeln::handelsfrage::NACHFRAGE;
    let wege = gunst || b.iter().filter(|x| !b.iter().any(|a| schlaegt(a, x))).count() > 1;
    let preis = gunst || b.iter().any(|b| b[0] < 0. || b[1] < 0. || b[2..].iter().any(|x| *x < -MERKLICH));
    let folge = g.wege.iter().flat_map(|w| &w.folgen).any(|f| matches!(f, Folge::Bund(_) | Folge::Ruf(_) | Folge::Spaeter(..) | Folge::Eigen(_))) || gunst;
    Wert { wege, preis, folge, klasse: if g.zweiter.is_some() { Klasse::Konflikt } else { Klasse::Abwaegen } }
}
