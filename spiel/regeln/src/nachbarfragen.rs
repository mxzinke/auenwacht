//! What the other lordships of a wide land want of us. They ask through one of our own people, and remember the answer.
//! The words stand under the same numbers in bild/src/texte/gelegenheit.rs; saves remember them, so new ones go to the end.
use crate::faelle::{W, er, gibt, kostet, w};
use crate::gelegenheit::{Drang, Fall, Folge, Folge::*, Gelegenheit, Ruf::*, Weg};
use crate::herrschaft::{Seite, gedaechtnis::Tat};
use crate::{Ware::*, Welt};

pub struct Sache {
    /// What they have to think of us at least, and at most.
    pub gunst: (f32, f32),
    /// Real seconds until they look for somebody else; 0 if it does not hurry.
    pub frist: f32,
    pub wege: &'static [W],
    pub sonst: &'static [Folge],
}
/// What they put down in their book, by the number behind `Folge::Eigen`.
const TATEN: [(Tat, f32); 6] = [(Tat::Hilfe, 1.), (Tat::Handel, 1.), (Tat::Geschenk, 1.), (Tat::Drohung, 1.), (Tat::Unrecht, 0.6), (Tat::Wort, 1.)];
/// What this entry in the neighbour's book weighs today, before old memories and the limit on favour.
pub fn gewicht(n: u16) -> f32 {
    TATEN.get(n as usize).map_or(0., |(tat, mass)| tat.gewicht().0 * mass)
}
const HILFE: Folge = Eigen(0);
const HANDEL: Folge = Eigen(1);
const GESCHENK: Folge = Eigen(2);
const DROHUNG: Folge = Eigen(3);
const UNRECHT: Folge = Eigen(4);
const WORT: Folge = Eigen(5);
/// Days between two of them, so that our own people get a word in, and real seconds until the same one comes again.
const ABSTAND: u32 = 2;
const WIEDER: f64 = 4. * 3600.;

pub const SACHEN: &[Sache] = &[
    // 0 They are out of firewood.
    Sache {
        gunst: (-6., 10.),
        frist: 240.,
        wege: &[gibt(Brennholz, 5, w(&[er(0.05), HILFE, Ruf(Freigebig)])), gibt(Brennholz, 5, w(&[Taler(7), HANDEL])), w(&[DankAllen(0.03), Ruf(Geizig)])],
        sonst: &[],
    },
    // 1 Their cows on our meadow.
    Sache {
        gunst: (-10., 10.),
        frist: 0.,
        wege: &[w(&[er(0.2), DankAllen(0.04), DROHUNG, Ruf(Streng)]), w(&[er(-0.2), Ware(Kohl, -2), GESCHENK, Ruf(Mild)]), w(&[er(-0.05), Taler(3), Ruf(Gerecht)])],
        sonst: &[],
    },
    // 2 Two have run away from there.
    Sache {
        gunst: (-10., 10.),
        frist: 0.,
        wege: &[w(&[er(0.3), DankAllen(0.06), UNRECHT, Ruf(Mild)]), w(&[er(-0.3), DankAllen(-0.05), WORT, Ruf(Streng)]), kostet(3, w(&[er(0.15), WORT, Ruf(Gerecht)]))],
        sonst: &[],
    },
    // 3 Invited to their feast.
    Sache {
        gunst: (-1., 10.),
        frist: 240.,
        wege: &[gibt(Fisch, 4, w(&[er(0.15), GESCHENK, Ruf(Freigebig)])), kostet(4, w(&[er(0.3), DankAllen(0.03), GESCHENK, WORT])), w(&[er(-0.25), Ruf(Geizig)])],
        sonst: &[],
    },
    // 4 The boundary stone has moved.
    Sache {
        gunst: (-10., 3.),
        frist: 0.,
        wege: &[w(&[er(0.2), Ware(Brennholz, 3), DROHUNG, Ruf(Streng)]), w(&[er(-0.2), WORT, Ruf(Mild)]), kostet(2, w(&[er(0.05), Ware(Brennholz, 1), WORT, Ruf(Gerecht)]))],
        sonst: &[],
    },
    // 5 They want to buy our logs.
    Sache {
        gunst: (-4., 10.),
        frist: 200.,
        wege: &[gibt(Stamm, 4, w(&[er(0.1), Taler(8), HANDEL])), gibt(Stamm, 2, w(&[er(0.05), GESCHENK, Ruf(Freigebig)])), w(&[er(-0.05), DankAllen(0.03)])],
        sonst: &[],
    },
    // 6 Robbers near them: hands for the watch.
    Sache {
        gunst: (-3., 10.),
        frist: 200.,
        wege: &[w(&[er(-0.1), DankAllen(-0.05), Ware(Stamm, -2), HILFE]), kostet(4, w(&[er(0.05), HILFE, Ruf(Freigebig)])), w(&[er(0.1), DankAllen(0.03), Ruf(Geizig)])],
        sonst: &[],
    },
    // 7 A song of mockery about them.
    Sache {
        gunst: (-10., 10.),
        frist: 0.,
        wege: &[w(&[er(0.25), DankAllen(0.06), DROHUNG]), w(&[er(-0.25), DankAllen(-0.02), WORT, Ruf(Streng)]), w(&[er(-0.05), DankAllen(0.03), Ruf(Gerecht)])],
        sonst: &[],
    },
];

impl Welt {
    /// Once a day, with their own dice: a land without lordships plays exactly as before.
    pub(crate) fn nachbarn_fragen(&mut self) {
        if self.herrschaften.liste.is_empty() || self.tag() == 0 || self.tag() % ABSTAND != 0 {
            return;
        }
        let viele = self.herrschaften.liste.len();
        let nr = self.herrschaften.wuerfel().unter(viele) as u8;
        if self.feindlich(nr) {
            return;
        }
        let (gunst, jetzt) = (self.gunst_von(nr, Seite::Wir), self.spielzeit());
        let eben = |k: &usize| self.urteil(Fall::Herrschaft(*k as u8)).is_some_and(|u| jetzt - u.zeit < WIEDER);
        let geht: Vec<usize> = (0..SACHEN.len()).filter(|k| (SACHEN[*k].gunst.0..=SACHEN[*k].gunst.1).contains(&gunst) && !eben(k)).collect();
        let boten: Vec<u32> = self.dorf().filter(|m| self.ansprechbar(m) && !self.ist_wache(m)).map(|m| m.id).collect();
        if geht.is_empty() || boten.is_empty() {
            return;
        }
        let k = geht[self.herrschaften.wuerfel().unter(geht.len())];
        let bote = boten[self.herrschaften.wuerfel().unter(boten.len())];
        let s = &SACHEN[k];
        let mut g = Gelegenheit::neu(Fall::Herrschaft(k as u8), bote).bei(self.bauten[0].tuer()).drang(Drang::Bald).von_bis(120., 900.).sonst(s.sonst);
        g.namen = format!("{}|{}", self.wer(bote).map_or("", |m| &m.name), self.herrschaften.liste[nr as usize].name);
        g.frist = (s.frist > 0.).then_some(s.frist);
        g.wege = s.wege.iter().map(|w| Weg { taler: w.taler, ware: w.ware, folgen: w.folgen.to_vec() }).collect();
        self.anmelden(g);
    }
    /// They write down what we did.
    pub(crate) fn nachbar_merkt(&mut self, g: &Gelegenheit, n: u16) {
        let name = g.namen.split('|').nth(1).unwrap_or_default();
        let nr = self.herrschaften.liste.iter().position(|h| h.name == name);
        if let (Some(nr), Some(&(tat, mass))) = (nr, TATEN.get(n as usize)) {
            self.tat_merken(nr as u8, Seite::Wir, tat, mass);
        }
    }
}
