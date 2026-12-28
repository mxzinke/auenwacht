//! What the time of the year, the hour and the sky allow. Rules, picture, sound and words all ask here,
//! so that no frog sits in the snow and nobody eats raspberries in January.
//! A year has sixteen days and begins on the first of March: one day stands for three weeks and two days.
use crate::requisit::Zutat;
use crate::vorfall::Sache;
use crate::welt::sonne_am;
use crate::wetter::{Himmel, winter};
use crate::{JAHRESZEIT, TAG, Welt};

pub const JAHR: f32 = (JAHRESZEIT * 4) as f32;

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
}
use Natur::*;

/// How much there is of something that comes and goes by and by: one value for the middle of every day of the year.
pub fn kurve(tage: &[f32; 16], zeit: f64) -> f32 {
    let t = (jahrestag(zeit) - 0.5).rem_euclid(JAHR);
    let (i, q) = (t as usize % 16, t.fract());
    tage[i] + (tage[(i + 1) % 16] - tage[i]) * q
}
/// Day of the year, 0 to 16.
pub fn jahrestag(zeit: f64) -> f32 {
    (zeit / TAG as f64).rem_euclid(JAHR as f64) as f32
}
fn dunkel(zeit: f64) -> bool {
    let tag = jahrestag(zeit);
    let (auf, ab) = sonne_am(tag / JAHR);
    let h = tag.fract() * 24.;
    h < auf - 0.7 || h > ab + 0.7
}
impl Natur {
    /// From when to when, in days of the year. Beyond 16 it goes on into the next one.
    fn jahr(self) -> (f32, f32) {
        match self {
            Frosch => (1., 10.6),
            // Asleep under the leaves from the middle of November.
            Igel => (1.2, 11.2),
            Schnecke => (1., 11.),
            Biene => (0.7, 10.),
            Schmetterling => (1., 10.),
            Libelle => (3.4, 9.6),
            Muecke => (2.2, 10.),
            Gluehwurm => (3.5, 6.6),
            Grille => (3.2, 9.6),
            Zugvogel => (1.2, 9.4),
            Vogelchor => (0.3, 5.8),
            // Born at the end of winter, grown up by autumn.
            Lamm => (0., 8.),
            Kueken => (1., 7.),
            Ferkel => (1., 9.),
            Laub => (1., 11.6),
            Laubfall => (8.8, 12.05),
            Baumbluete => (1.4, 2.7),
            Pollen => (0.8, 5.),
            Blumen => (0.9, 10.8),
            Beeren => (4.8, 8.4),
            Apfel => (7.6, 14.6),
            ApfelAmBaum => (7., 10.2),
            KohlImBeet => (3.4, 12.),
            Weidegras => (0.9, 12.),
            WeicherBoden | OffenesWasser | Schnee | Sterne | Trocken => (0., JAHR),
            Bootswetter => (1., 11.7),
            Frost => (10., 17.6),
            Winterkleid => (11., 16.8),
            Hitze => (3.6, 8.2),
            Lauwarm => (3., 9.),
            NichtFruehling => (4., JAHR),
            NichtWinter => (0., 12.),
            VorDemWinter => (4., 12.),
        }
    }
    /// The season alone, whatever the hour and the weather.
    pub fn zeit_im_jahr(self, zeit: f64) -> bool {
        let (von, bis) = self.jahr();
        let tag = jahrestag(zeit);
        let schnee = winter(tag / JAHR);
        (tag >= von && tag < bis || tag + JAHR < bis)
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
                Hitze => !nass() && (11. ..18.5).contains(&(jahrestag(zeit).fract() * 24.)),
                Sterne => dunkel(zeit) && himmel.front(zeit / TAG as f64 * 24.) < 0.08,
                OffenesWasser => himmel.eis(zeit, 1.).dick <= 0.,
                _ => true,
            }
    }
}
impl Welt {
    /// The same for this valley, where a hard winter freezes the lake sooner.
    pub fn es_gibt(&self, was: Natur) -> bool {
        was.da(self.himmel(), self.uhr()) && (was != OffenesWasser || self.eis.dick <= 0.)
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
    /// Hours of three years in which there is any of it, as days of the year.
    fn tage(n: Natur) -> std::collections::BTreeSet<u32> {
        (0..3 * 4 * JAHRESZEIT * 24).map(|h| (h as f64 + 0.5) / 24.).filter(|t| n.da(Himmel(7), t * TAG as f64)).map(|t| t.rem_euclid(JAHR as f64) as u32).collect()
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
            nur(n, 0, 11);
        }
        nur(Gluehwurm, 3, 6);
        nur(Beeren, 4, 8);
        nur(ApfelAmBaum, 7, 10);
        nur(Apfel, 7, 14);
        nur(Schnee, 12, 15);
        nur(Hitze, 3, 8);
        nur(Baumbluete, 1, 2);
        assert!((0..12).all(|t| tage(OffenesWasser).contains(&t) || t < 2), "Der See ist im Sommer offen");
        assert!(!tage(OffenesWasser).contains(&14));
        assert_eq!(tage(Sterne).len(), 16, "Jede Jahreszeit hat klare Nächte");
        assert!(tage(Frost).is_superset(&(12..16).collect()) && !tage(Frost).contains(&6));
    }
    #[test]
    fn worte_kennen_die_jahreszeit() {
        let passt = |t: &str, tag: f64| passt(t, Himmel(7), (tag + 0.5) * TAG as f64);
        assert!(!passt("Halt, wer da? Ach, ein Igel.", 13.) && passt("Halt, wer da? Ach, ein Igel.", 5.));
        assert!(!passt("Bei Himbeeren weiß ich den Weg.", 1.) && passt("Eins noch.", 13.));
    }
}
