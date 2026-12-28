//! What the time of the year, the hour and the sky allow. Rules, picture, sound and words all ask here,
//! so that no frog sits in the snow and nobody eats raspberries in January.
use crate::kalender::{gang, um};
use crate::requisit::Zutat;
use crate::vorfall::Sache;
use crate::welt::{sonne_am, stunde_um};
use crate::wetter::{Himmel, winter};
use crate::{TAG, Welt};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Natur {
    // What crawls and flies
    Frosch,
    Igel,
    Schnecke,
    Biene,
    Schmetterling,
    Libelle,
    Muecke,
    Gluehwurm,
    Grille,
    /// Swallow, cuckoo and all the others that are away in winter.
    Zugvogel,
    /// The whole wood sings, not only a tit.
    Vogelchor,
    Lamm,
    Kueken,
    Ferkel,
    // What grows
    /// Leaves on the trees.
    Laub,
    Laubfall,
    /// Fruit trees in blossom.
    Baumbluete,
    Pollen,
    Blumen,
    Beeren,
    /// Fresh from the tree, or from the straw in the loft until the end of January.
    Apfel,
    /// Still on the tree.
    ApfelAmBaum,
    /// Heads to be seen in the bed.
    KohlImBeet,
    /// Grass enough for a flock.
    Weidegras,
    // Ground, water and sky
    /// Enough snow on the ground for a ball.
    Schnee,
    /// It may freeze in the night.
    Frost,
    /// Soft enough for a spade.
    WeicherBoden,
    OffenesWasser,
    /// The boats are in the water.
    Bootswetter,
    Hitze,
    /// Warm enough to jump in, or to sleep out of doors.
    Lauwarm,
    /// Neither rain nor snow comes down.
    Trocken,
    /// Dark, and nothing between us and the stars.
    Sterne,
    // What people wear and say
    /// Capes, wool on the head and nothing made of straw.
    Winterkleid,
    NichtFruehling,
    NichtWinter,
    /// When one still speaks of the winter as of something to come.
    VorDemWinter,
    // What the lord has built
    /// A castle with walls round which the wind can howl: not before the camp is gone.
    Burgmauern,
}
use Natur::*;

/// How much there is of something that comes and goes by and by: one value for the middle of every part of the year, however
/// many there are, the first from the first of March on.
pub fn kurve<const N: usize>(werte: &[f32; N], zeit: f64) -> f32 {
    let t = (gang(zeit) * N as f32 - 0.5).rem_euclid(N as f32);
    let (i, q) = (t as usize % N, t.fract());
    werte[i] + (werte[(i + 1) % N] - werte[i]) * q
}
fn dunkel(zeit: f64) -> bool {
    let (auf, ab) = sonne_am(gang(zeit));
    let h = stunde_um(zeit);
    h < auf - 0.7 || h > ab + 0.7
}
impl Natur {
    /// From when to when as points of the year. Beyond 1 it goes on into the next one.
    fn jahr(self) -> (f32, f32) {
        match self {
            Frosch => (um(3, 24), um(10, 30)),
            // Asleep under the leaves from the middle of November.
            Igel => (um(3, 29), um(11, 13)),
            Schnecke => (um(3, 24), um(11, 9)),
            Biene => (um(3, 17), um(10, 17)),
            Schmetterling => (um(3, 24), um(10, 17)),
            Libelle => (um(5, 18), um(10, 7)),
            Muecke => (um(4, 21), um(10, 17)),
            Gluehwurm => (um(5, 20), um(7, 30)),
            Grille => (um(5, 13), um(10, 7)),
            Zugvogel => (um(3, 29), um(10, 3)),
            Vogelchor => (um(3, 8), um(7, 12)),
            // Born at the end of winter, grown up by autumn.
            Lamm => (0., um(9, 1)),
            Kueken => (um(3, 24), um(8, 9)),
            Ferkel => (um(3, 24), um(9, 24)),
            Laub => (um(3, 24), um(11, 23)),
            Laubfall => (um(9, 20), um(12, 2)),
            Baumbluete => (um(4, 3), um(5, 2)),
            Pollen => (um(3, 20), um(6, 24)),
            Blumen => (um(3, 22), um(11, 4)),
            Beeren => (um(6, 20), um(9, 10)),
            Apfel => (um(8, 23), um(1, 30)),
            ApfelAmBaum => (um(8, 9), um(10, 21)),
            KohlImBeet => (um(5, 18), um(9, 30)),
            Weidegras => (um(3, 22), um(12, 1)),
            WeicherBoden | OffenesWasser | Schnee | Sterne | Trocken | Burgmauern => (0., 1.),
            Bootswetter => (um(3, 24), um(11, 25)),
            Frost => (um(10, 17), um(4, 7) + 1.),
            Winterkleid => (um(11, 9), um(3, 20) + 1.),
            Hitze => (um(5, 23), um(9, 6)),
            Lauwarm => (um(5, 9), um(9, 24)),
            NichtFruehling => (um(6, 1), 1.),
            NichtWinter => (0., um(12, 1)),
            VorDemWinter => (um(6, 1), um(12, 1)),
        }
    }
    /// The season alone, whatever the hour and the weather.
    pub fn zeit_im_jahr(self, zeit: f64) -> bool {
        let (von, bis) = self.jahr();
        let jahr = gang(zeit);
        let schnee = winter(jahr);
        (jahr >= von && jahr < bis || jahr + 1. < bis)
            && match self {
                Schnee => schnee > 0.6,
                // Snow lies on it: hay from the stack.
                WeicherBoden | Weidegras => schnee < 0.35,
                _ => true,
            }
    }
    /// Whether there is any of it at this very hour, under this sky.
    pub fn da(self, himmel: Himmel, zeit: f64) -> bool {
        let nass = || himmel.faellt(zeit);
        self.zeit_im_jahr(zeit)
            && match self {
                Biene | Schmetterling | Libelle => !nass() && !dunkel(zeit),
                Gluehwurm => dunkel(zeit) && !nass(),
                Grille | Muecke | Trocken => !nass(),
                Hitze => !nass() && (11. ..18.5).contains(&stunde_um(zeit)),
                Sterne => dunkel(zeit) && himmel.front(zeit / TAG as f64 * 24.) < 0.08,
                OffenesWasser => himmel.eis(zeit, 1.).dick <= 0.,
                _ => true,
            }
    }
}
impl Welt {
    /// The same for this valley, where a hard winter freezes the lake sooner.
    pub fn es_gibt(&self, was: Natur) -> bool {
        was.da(self.himmel(), self.uhr()) && (was != OffenesWasser || self.eis.dick <= 0.) && (was != Burgmauern || !self.lagerplatz())
    }
    /// Whether everything a story shows and speaks of is about.
    pub(crate) fn passt_zu(&self, natur: &[Natur], dinge: &[crate::requisit::Auftritt]) -> bool {
        natur.iter().all(|&n| self.es_gibt(n)) && dinge.iter().filter_map(|d| d.was.natur()).all(|n| self.es_gibt(n))
    }
}
impl Zutat {
    /// What has to be there before a story may bring it in.
    pub fn natur(self) -> Option<Natur> {
        Some(match self {
            Zutat::Igel => Igel,
            Zutat::Frosch => Frosch,
            Zutat::Bienen => Biene,
            Zutat::Gluehwurm => Gluehwurm,
            Zutat::Riesenkohl => KohlImBeet,
            Zutat::Apfel => Apfel,
            Zutat::Schneemann | Zutat::Schneekopf | Zutat::Schneeball => Schnee,
            Zutat::Blasen => OffenesWasser,
            Zutat::Pfuetze | Zutat::Loch => WeicherBoden,
            Zutat::Mond => Sterne,
            _ => return None,
        })
    }
}
impl Sache {
    /// The same for the great old stories, by wording.
    pub fn natur(self, fassung: u8) -> &'static [Natur] {
        match (self, fassung) {
            (Sache::Fund, 2) => &[WeicherBoden, NichtFruehling],
            (Sache::Fund, _) | (Sache::Morgenplan, 4) => &[WeicherBoden],
            (Sache::Nickerchen | Sache::Verlaufen | Sache::Lagerfeuer, _) => &[Trocken],
            (Sache::Raschelt, 1 | 4) => &[Igel],
            (Sache::Schlafwandler, 2) | (Sache::Fruehauf, 1) => &[Sterne],
            // Barefoot at the gate.
            (Sache::Fremder(crate::vorfall::Fremd::Pilger), 1) => &[NichtWinter],
            _ => &[],
        }
    }
}
/// Words that only fit while the thing itself is about. Whoever chooses between several ways to put it asks `passt`.
pub const WORTE: &[(&str, Natur)] = &[
    ("Frosch", Frosch),
    ("Igel", Igel),
    ("Schnecke", Schnecke),
    ("Bienen", Biene),
    ("Mücke", Muecke),
    ("Glühw", Gluehwurm),
    ("Himbeer", Beeren),
    ("Schneemann", Schnee),
    ("Schneeball", Schnee),
    ("Das Eis hat", Frost),
    ("muss baden", Lauwarm),
    ("Alles blüht", Blumen),
    ("Die Vögel sind wieder da", Vogelchor),
    ("Blätter fegen", Laubfall),
    ("hängt ein Apfel", ApfelAmBaum),
    ("Zu heiß zum", Hitze),
    ("den ganzen Schatten", Hitze),
    ("Seit dem Frühling", NichtFruehling),
    ("seit Ostern", NichtFruehling),
    ("Seit Ostern", NichtFruehling),
    ("zu Ostern", NichtFruehling),
    ("Seit dem Winter", NichtWinter),
    ("sonst wird der Winter lang", VorDemWinter),
    ("wartet auf den Winter", NichtWinter),
];
/// Those of several ways to put it that fit just now. If none does, all of them.
pub fn passende<'a>(worte: &[&'a str], himmel: Himmel, zeit: f64) -> Vec<&'a str> {
    let v: Vec<_> = worte.iter().copied().filter(|t| passt(t, himmel, zeit)).collect();
    if v.is_empty() { worte.to_vec() } else { v }
}
pub fn passt(text: &str, himmel: Himmel, zeit: f64) -> bool {
    WORTE.iter().all(|(w, n)| n.da(himmel, zeit) || !text.contains(w))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kalender::{JAHR, WINTER, am, im_jahr, im_jahre};
    /// The days of the year on which there is any of it, over three years.
    fn tage(n: Natur) -> std::collections::BTreeSet<u32> {
        (0..3 * JAHR * 24).map(|h| (h as f64 + 0.5) / 24.).filter(|t| n.da(Himmel(7), t * TAG as f64)).map(|t| im_jahr(t as u32)).collect()
    }
    /// The calendar on the wall: what may be seen on which day.
    #[test]
    fn das_jahr_hat_seine_ordnung() {
        let nur = |n: Natur, von: u32, bis: u32| {
            let t = tage(n);
            assert!(t.iter().all(|t| (von..=bis).contains(t)), "{n:?}: {t:?}");
            assert!(!t.is_empty(), "{n:?} gibt es nie");
        };
        for n in [Frosch, Igel, Schnecke, Biene, Schmetterling, Libelle, Muecke, Gluehwurm, Grille, Laub, Blumen, Lamm, Kueken, Ferkel] {
            nur(n, 0, WINTER - 1);
        }
        nur(Gluehwurm, am(5, 16), am(7, 31));
        nur(Beeren, am(6, 1), am(9, 30));
        nur(ApfelAmBaum, am(8, 1), am(10, 31));
        nur(Apfel, am(8, 1), am(1, 31));
        nur(Schnee, WINTER, JAHR - 1);
        nur(Hitze, am(5, 16), am(9, 30));
        nur(Baumbluete, am(4, 1), am(5, 31));
        assert!((am(4, 1)..WINTER).all(|t| tage(OffenesWasser).contains(&t)), "Der See ist im Sommer offen");
        assert!(!tage(OffenesWasser).contains(&am(1, 20)));
        assert_eq!(tage(Sterne).len(), JAHR as usize, "Jede Jahreszeit hat klare Nächte");
        assert!(tage(Frost).is_superset(&(WINTER..JAHR).collect()) && !tage(Frost).contains(&am(6, 24)));
    }
    #[test]
    fn worte_kennen_die_jahreszeit() {
        let passt = |t: &str, im: u32| passt(t, Himmel(7), (im_jahre(0, im) as f64 + 0.5) * TAG as f64);
        let igel = "Halt, wer da? Ach, ein Igel.";
        assert!(!passt(igel, am(12, 24)) && passt(igel, am(6, 24)));
        assert!(!passt("Bei Himbeeren weiß ich den Weg.", am(4, 16)) && passt("Eins noch.", am(12, 24)));
    }
}
