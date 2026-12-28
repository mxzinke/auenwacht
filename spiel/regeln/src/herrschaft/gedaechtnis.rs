//! What they remember of each other. What one thinks of somebody is nothing but the sum of it.
use super::Seite;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Tat {
    Handel,
    Geschenk,
    Hilfe,
    Heirat,
    /// Kept or broke what was promised.
    Wort,
    Wortbruch,
    Drohung,
    /// Took goods; burnt a farm; killed people.
    Ueberfall,
    Brand,
    Tote,
    /// Took land, with a claim to it or without.
    Eroberung,
    Unrecht,
    /// Grows too big.
    Neid,
    Erbfeind,
}
impl Tat {
    pub const ALLE: [Tat; 14] = [
        Tat::Handel,
        Tat::Geschenk,
        Tat::Hilfe,
        Tat::Heirat,
        Tat::Wort,
        Tat::Wortbruch,
        Tat::Drohung,
        Tat::Ueberfall,
        Tat::Brand,
        Tat::Tote,
        Tat::Eroberung,
        Tat::Unrecht,
        Tat::Neid,
        Tat::Erbfeind,
    ];
    /// What it weighs on the day itself, and after how many days half of it is forgotten.
    pub fn gewicht(self) -> (f32, f32) {
        match self {
            Tat::Handel => (0.4, 12.),
            Tat::Geschenk => (1.2, 16.),
            Tat::Hilfe => (2.5, 40.),
            Tat::Heirat => (4., 200.),
            Tat::Wort => (1., 24.),
            Tat::Wortbruch => (-3., 48.),
            Tat::Drohung => (-1., 12.),
            Tat::Ueberfall => (-2., 24.),
            Tat::Brand => (-3.5, 60.),
            Tat::Tote => (-1., 40.),
            Tat::Eroberung => (-2.5, 60.),
            Tat::Unrecht => (-2., 60.),
            Tat::Neid => (-1., 16.),
            Tat::Erbfeind => (-2., f32::INFINITY),
        }
    }
}
/// One thing somebody did to them or for them.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Eintrag {
    pub von: Seite,
    pub was: Tat,
    /// How much of it: 1 for the usual.
    pub mass: f32,
    pub tag: u32,
}
/// So many deeds against each of them stay in mind; the smallest is forgotten first.
const PLATZ: usize = 24;
pub const GUNST: f32 = 10.;

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Gedaechtnis(pub Vec<Eintrag>);
impl Eintrag {
    /// What is left of it today. `haelt`: 0 forgets quickly, 1 slowly.
    pub fn wiegt(&self, tag: u32, haelt: f32) -> f32 {
        let (g, halb) = self.was.gewicht();
        g * self.mass * 0.5f32.powf(tag.saturating_sub(self.tag) as f32 / (halb * (0.6 + 0.9 * haelt)))
    }
}
impl Gedaechtnis {
    pub fn merke(&mut self, von: Seite, was: Tat, mass: f32, tag: u32, haelt: f32) {
        // The same on the same day is one deed.
        match self.0.iter_mut().find(|e| (e.von, e.was, e.tag) == (von, was, tag)) {
            Some(e) => e.mass += mass,
            None => self.0.push(Eintrag { von, was, mass, tag }),
        }
        if self.0.len() > PLATZ {
            let klein = (0..self.0.len()).min_by(|&a, &b| self.0[a].wiegt(tag, haelt).abs().total_cmp(&self.0[b].wiegt(tag, haelt).abs()));
            klein.map(|k| self.0.remove(k));
        }
    }
    /// From -10 to 10.
    pub fn gunst(&self, zu: Seite, tag: u32, haelt: f32) -> f32 {
        self.0.iter().filter(|e| e.von == zu).map(|e| e.wiegt(tag, haelt)).sum::<f32>().clamp(-GUNST, GUNST)
    }
    /// What weighs most between them today, and what a face or a sentence can be about.
    pub fn grund(&self, zu: Seite, tag: u32, haelt: f32) -> Option<Tat> {
        self.0.iter().filter(|e| e.von == zu).max_by(|a, b| a.wiegt(tag, haelt).abs().total_cmp(&b.wiegt(tag, haelt).abs())).map(|e| e.was)
    }
    pub(super) fn vergiss(&mut self, tag: u32, haelt: f32) {
        self.0.retain(|e| e.wiegt(tag, haelt).abs() > 0.05);
    }
}
#[test]
fn eine_tat_verblasst_und_ein_erbfeind_nicht() {
    let mut g = Gedaechtnis::default();
    let wir = Seite::Wir;
    g.merke(wir, Tat::Ueberfall, 1., 10, 0.);
    g.merke(Seite::Herr(1), Tat::Erbfeind, 1., 0, 0.);
    assert_eq!(g.gunst(wir, 10, 0.), -2.);
    assert!(g.gunst(wir, 25, 0.) > -1.1 && g.gunst(wir, 25, 1.) < -1.4, "wer lange denkt, ist länger böse");
    g.vergiss(400, 0.);
    assert_eq!((g.gunst(wir, 400, 0.), g.gunst(Seite::Herr(1), 400, 0.)), (0., -2.));
}
