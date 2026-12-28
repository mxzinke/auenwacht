//! Is a question worth asking? At least two ways somebody would go, a price one can see, and something that comes of it later.
//! The little stories are judged by their numbers alone, the older ones by hand.
use regeln::{
    gelegenheit::{Folge, Gelegenheit, Seite, Weg},
    klein::{AB, Antwort, KLEIN},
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

/// What an answer brings on average: thalers, goods, him, her, the village.
fn bilanz(a: &Antwort) -> [f32; 5] {
    let n = a.aus.len().max(1) as f32;
    let im_mittel = |f: &dyn Fn(&regeln::klein::Folge) -> f32| a.aus.iter().map(f).sum::<f32>() / n;
    let ware = |w: regeln::Ware, n: i32| (w.wert() * n) as f32;
    [
        im_mittel(&|f| f.taler as f32) - a.taler as f32,
        im_mittel(&|f| f.ware.map_or(0., |(w, n)| ware(w, n))) - a.ware.map_or(0., |(w, n)| ware(w, n as i32)),
        im_mittel(&|f| f.er),
        im_mittel(&|f| f.sie),
        im_mittel(&|f| f.dorf),
    ]
}
/// So many answers are left once those are gone that are nowhere better than another one.
fn echte_wege(b: &[[f32; 5]]) -> usize {
    let schlaegt = |a: &[f32; 5], x: &[f32; 5]| a.iter().zip(x).all(|(a, x)| a >= x);
    let mut v: Vec<[f32; 5]> = vec![];
    for x in b {
        if !v.contains(x) && !b.iter().any(|a| a != x && schlaegt(a, x)) {
            v.push(*x);
        }
    }
    v.len()
}
fn klein(k: u8) -> Wert {
    let x = &KLEIN[k as usize];
    let b: Vec<_> = x.antworten.iter().map(bilanz).collect();
    let kostet = x.antworten.iter().any(|a| a.taler > 0 || a.ware.is_some());
    let kraenkt = b.iter().any(|b| b[2..].iter().any(|w| *w < -MERKLICH));
    // Another story takes it up, or the answer holds for days.
    let folge = x.frage.is_some() || KLEIN.iter().any(|y| y.nach.is_some_and(|n| n.0 == AB + k));
    // For the winter the numbers stand in winterfrage.rs.
    let wege = x.frage.is_some() || echte_wege(&b) > 1;
    let preis = x.frage.is_some() || kostet || kraenkt;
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
        // Only moods, and they are gone within the week.
        Sache::Fund => w(true, true, false, Anekdote),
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
        Sache::Einkauf => w(true, true, true, Markt),
    }
}
/// What somebody asks for at the gate. A no pleases nobody and costs only the asker: that is no second way.
pub fn bitte(a: Anliegen) -> Wert {
    match a {
        Anliegen::Fest => Wert { wege: true, preis: true, folge: true, klasse: Klasse::Abwaegen },
        _ => Wert { wege: false, preis: true, folge: true, klasse: Klasse::Botengang },
    }
}
/// Every story there is.
pub fn alle() -> impl Iterator<Item = Sache> {
    use Sache::*;
    let gross =
        [Verlaufen, Fund, Wette, Nachbar, Hochzeit, Nickerchen, Schlafwandler, Nachtsuche, Herold, Einkauf, Lagerfeuer, Morgenplan, Nachtwache, Zecher, Raschelt, Fruehauf, Hahn];
    let fremd = [Fremd::Spielmann, Fremd::Bader, Fremd::Soldat, Fremd::Pilger, Fremd::Gauner].map(Fremder);
    gross.into_iter().chain(fremd).chain((0..KLEIN.len() as u8).map(Klein))
}

/// What one way brings: thalers, goods, him, her, the village, and how the two stand to each other.
fn wegbilanz(w: &Weg) -> [f32; 6] {
    let mut b = [0.; 6];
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
            Folge::Ruf(_) | Folge::Spaeter(..) | Folge::Eigen(_) => {}
        }
    }
    b
}
/// A question of the director, judged by its numbers alone.
pub fn frage(g: &Gelegenheit) -> Wert {
    let b: Vec<_> = g.wege.iter().map(wegbilanz).collect();
    let schlaegt = |a: &[f32; 6], x: &[f32; 6]| a != x && a.iter().zip(x).all(|(a, x)| a >= x);
    let wege = b.iter().filter(|x| !b.iter().any(|a| schlaegt(a, x))).count() > 1;
    let preis = b.iter().any(|b| b[0] < 0. || b[1] < 0. || b[2..].iter().any(|x| *x < -MERKLICH));
    let folge = g.wege.iter().flat_map(|w| &w.folgen).any(|f| matches!(f, Folge::Bund(_) | Folge::Ruf(_) | Folge::Spaeter(..) | Folge::Eigen(_)));
    Wert { wege, preis, folge, klasse: if g.zweiter.is_some() { Klasse::Konflikt } else { Klasse::Abwaegen } }
}
