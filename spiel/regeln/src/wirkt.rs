//! Who likes us better for an answer and who holds it against us, told before it is given. Changes nothing.
use crate::klein::KLEIN;
use crate::nachtleben::NACHBARN;
use crate::vorfall::{Sache, Vorfall};
use crate::welt::Grund;
use crate::{TAG, Welt, abstand};

#[derive(Clone, PartialEq, Debug)]
pub enum Wen {
    /// This one, and with them the whole family.
    Mensch(u32),
    /// Whoever comes to lend a hand.
    Helfer,
    /// These families.
    Familien(Vec<u32>),
    Dorf,
}
/// What is left behind in a house, at least and at most.
#[derive(Clone, PartialEq, Debug)]
pub struct Nachhall {
    pub wer: Wen,
    pub wie: [f32; 2],
}
impl Nachhall {
    /// None if it can end well or badly.
    pub fn gut(&self) -> Option<bool> {
        match self.wie {
            [a, b] if a >= 0. && b > 0. => Some(true),
            [a, b] if a < 0. && b <= 0. => Some(false),
            _ => None,
        }
    }
}
/// What thanks or a grudge of this size do to the mood, in the numbers under the faces.
pub fn laune(dank: f32) -> i32 {
    let g = if dank > MERKT {
        Grund::Dank
    } else if dank < -MERKT {
        Grund::Groll
    } else {
        return 0;
    };
    (g.wiegt(dank) * 50.).round() as i32
}
/// How many days until nobody speaks of it any more.
pub fn tage(dank: f32) -> u32 {
    let (mut d, mut n) = (dank.abs(), 0);
    while d > MERKT {
        (d, n) = (d * VERBLASST, n + 1);
    }
    n
}
/// Below this nobody shows it.
pub(crate) const MERKT: f32 = 0.1;
/// So much is left of it after an evening.
pub(crate) const VERBLASST: f32 = 0.7;

/// Less than this nobody would ever see, so nobody says so.
pub const UNSICHTBAR: f32 = 0.04;
impl Welt {
    /// The one with the story first, then the other one, then the rest: always in this order.
    pub fn nachhall(&self, v: &Vorfall, k: u8) -> Vec<Nachhall> {
        let eins = |x: f32| [x, x];
        let nur = |x: f32| (eins(x), eins(0.), eins(0.));
        // What it does to the one, to the other, and to everybody.
        let (er, sie, dorf) = match (v.was, k) {
            (Sache::Verlaufen, 0 | 2) => nur(1.),
            (Sache::Verlaufen, _) => nur(-0.6),
            (Sache::Schlafwandler | Sache::Nachtsuche, 0) => nur(0.5),
            (Sache::Schlafwandler, _) => nur(-0.15),
            (Sache::Nachtsuche, _) => nur(-0.25),
            (Sache::Fund, k) => nur([-0.5, 0.4, 1.][k as usize % 3]),
            // They marry either way, but not every couple has the whole village singing.
            (Sache::Hochzeit, k) => (eins([1., 0.6][k as usize % 2]), eins([1., 0.6][k as usize % 2]), eins(0.)),
            // The one the lord bets on is pleased if he wins, and nobody knows that yet.
            (Sache::Wette, 0) => ([0., 0.4], eins(0.), eins(0.)),
            (Sache::Wette, 1) => (eins(0.), [0., 0.4], eins(0.)),
            (Sache::Nickerchen, 2) => (eins(-0.45), eins(0.), eins(0.2)),
            (Sache::Nickerchen, k) => nur([-0.2, 0.4][k as usize % 2]),
            (Sache::Raschelt, 0) => nur(0.2),
            (Sache::Fruehauf, 1) => nur(0.15),
            (Sache::Hahn, k) => {
                let (er, sie) = [(0.25, -0.3), (-0.25, 0.2), (0.2, 0.2)][k as usize % 3];
                (eins(er), eins(sie), eins(0.))
            }
            (Sache::Zecher, k) => nur([0.05, 0.4, -0.4][k as usize % 3]),
            (Sache::Klein(n), k) => {
                let Some(a) = KLEIN[n as usize].antworten.get(k as usize) else { return vec![] };
                let von_bis = |f: &dyn Fn(&crate::klein::Folge) -> f32| a.aus.iter().map(f).fold([f32::MAX, f32::MIN], |[a, b], x| [a.min(x), b.max(x)]);
                (von_bis(&|f| f.er), von_bis(&|f| f.sie), von_bis(&|f| f.dorf))
            }
            _ => nur(0.),
        };
        let plus = |a: [f32; 2], b: [f32; 2]| [a[0] + b[0], a[1] + b[1]];
        let haus = |id: Option<u32>| id.and_then(|id| self.wer(id)).map(|m| m.haushalt);
        let eine = haus(Some(v.mensch)).is_some() && haus(Some(v.mensch)) == haus(v.zweiter);
        let mut l = vec![Nachhall { wer: Wen::Mensch(v.mensch), wie: plus(plus(er, dorf), if eine { sie } else { [0.; 2] }) }];
        if sie != [0.; 2] && !eine {
            l.push(Nachhall { wer: v.zweiter.map_or(Wen::Helfer, Wen::Mensch), wie: plus(sie, dorf) });
        }
        match (v.was, k) {
            // The singer keeps the nearest awake.
            (Sache::Zecher, k) => l.push(Nachhall { wer: Wen::Familien(self.wohnen_nah(v)), wie: eins([0.05, -0.15, 0.2][k as usize % 3]) }),
            // All who sit at the fire.
            (Sache::Lagerfeuer, 0) => {
                let mut wer: Vec<u32> = self.feuer.iter().flat_map(|f| &f.gaeste).filter_map(|&id| haus(Some(id))).collect();
                wer.sort();
                // Two from one house bring home twice as much of it.
                let meiste = wer.chunk_by(|a, b| a == b).map(|c| c.len()).max().unwrap_or(0);
                wer.dedup();
                l = vec![Nachhall { wer: Wen::Familien(wer), wie: [0.12, 0.12 * meiste as f32] }];
            }
            // Those he works with wanted to sleep.
            (Sache::Fruehauf, 2) => {
                let bau = self.wer(v.mensch).and_then(|m| m.arbeit);
                let mut wer: Vec<u32> = self.dorf().filter(|m| m.id != v.mensch && m.arbeit == bau && m.tauglich() && !m.krank).map(|m| m.haushalt).collect();
                wer.sort();
                wer.dedup();
                l.push(Nachhall { wer: Wen::Familien(wer), wie: eins(-0.25) });
            }
            _ => {}
        }
        if dorf != [0.; 2] {
            l.push(Nachhall { wer: Wen::Dorf, wie: dorf });
        }
        // What nobody would ever see is not promised either.
        l.retain(|n| n.wie.iter().any(|w| w.abs() > UNSICHTBAR) && n.wer != Wen::Familien(vec![]));
        l
    }
    /// The families that hear it when somebody sings here. He sways on, but it is here that he woke them.
    pub(crate) fn wohnen_nah(&self, v: &Vorfall) -> Vec<u32> {
        let mut nah: Vec<(f32, u32)> = self.haushalte.iter().filter_map(|h| Some((abstand(self.bau(h.haus?)?.ort, v.ort), h.id))).collect();
        nah.sort_by(|a, b| a.0.total_cmp(&b.0));
        nah.into_iter().take(NACHBARN).map(|x| x.1).collect()
    }
    /// Hours until nobody waits for this answer any more.
    pub fn antwortfrist(&self, v: &Vorfall) -> f32 {
        ((v.bis - self.zeit) / TAG as f64 * 24.).max(0.) as f32
    }
}
