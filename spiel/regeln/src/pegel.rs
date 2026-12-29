//! Whether a good grows or shrinks, told so calmly that one can plan by it.
use crate::{WAREN, Ware, Welt};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// So many hours are taken together, and compared with the same hours of the day before: supper is no famine.
const MITTEL: usize = 6;
const TAG: usize = 24;
/// Fewer pieces than this in a day are chance.
const SPUERBAR: f32 = 2.;

/// How much of everything there was at every full hour of the last day and a bit.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Pegel {
    #[serde(default)]
    stunden: VecDeque<Vec<u16>>,
    /// Which way the arrow points, good by good, and last for all food together.
    #[serde(default)]
    pfeile: Vec<i8>,
}
/// A good, or all that one can eat.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fach {
    Ware(Ware),
    Essen,
}
impl Fach {
    fn nr(self) -> usize {
        match self {
            Fach::Ware(w) => w as usize,
            Fach::Essen => WAREN,
        }
    }
}
impl Pegel {
    /// The food total is always last. Make room before it for goods added since this save.
    pub(crate) fn ergaenzen(&mut self) {
        fn reihe<T: Default + Clone>(r: &mut Vec<T>) {
            if !r.is_empty() && r.len() <= WAREN {
                let essen = r.pop().unwrap();
                r.resize(WAREN, T::default());
                r.push(essen);
            }
        }
        reihe(&mut self.pfeile);
        self.stunden.iter_mut().for_each(reihe);
    }
    fn zaehle(&mut self, da: Vec<u16>) {
        self.stunden.push_back(da);
        while self.stunden.len() > TAG + MITTEL {
            self.stunden.pop_front();
        }
        self.pfeile.resize(WAREN + 1, 0);
        for i in 0..=WAREN {
            let Some(n) = self.am_tag(i) else { continue };
            // It turns up late and goes late, so that it does not flicker between two numbers.
            let genug = SPUERBAR.max(0.05 * self.jetzt(i));
            let alt = self.pfeile[i] as f32;
            self.pfeile[i] = if n * alt > genug * 0.5 {
                alt
            } else if n.abs() >= genug {
                n.signum()
            } else {
                0.
            } as i8;
        }
    }
    fn jetzt(&self, i: usize) -> f32 {
        self.stunden.back().and_then(|s| s.get(i)).map_or(0., |&n| n as f32)
    }
    fn mittel(&self, von: usize, i: usize) -> f32 {
        self.stunden.iter().skip(von).take(MITTEL).map(|s| s.get(i).copied().unwrap_or(0) as f32).sum::<f32>() / MITTEL as f32
    }
    /// More or less than a day ago, once a day has been counted.
    fn am_tag(&self, i: usize) -> Option<f32> {
        (self.stunden.len() == TAG + MITTEL).then(|| self.mittel(TAG, i) - self.mittel(0, i))
    }
}
impl Welt {
    /// What there is of it, in the stores and at home.
    pub fn vorrat(&self, f: Fach) -> u32 {
        match f {
            Fach::Ware(w) => self.gezaehlt(w).iter().sum(),
            Fach::Essen => Ware::ESSEN.iter().map(|&w| self.gezaehlt(w).iter().sum::<u32>()).sum(),
        }
    }
    pub(crate) fn pegel_stunde(&mut self) {
        let faecher = Ware::ALLE.iter().map(|&w| Fach::Ware(w)).chain([Fach::Essen]);
        let da = faecher.map(|f| self.vorrat(f).min(u16::MAX as u32) as u16).collect();
        self.pegel.zaehle(da);
    }
    /// Up, down, or neither: 1, -1, 0.
    pub fn richtung(&self, f: Fach) -> i8 {
        self.pegel.pfeile.get(f.nr()).copied().unwrap_or(0)
    }
    /// How many days it lasts if it goes on like this. Nobody looks further than a year ahead.
    pub fn reicht_tage(&self, f: Fach) -> Option<u32> {
        if self.richtung(f) >= 0 {
            return None;
        }
        let weg = -self.pegel.am_tag(f.nr())?;
        (weg > 0.).then(|| (self.vorrat(f) as f32 / weg) as u32).filter(|&t| t < crate::kalender::JAHR)
    }
}
#[cfg(test)]
mod proben {
    use super::*;
    #[test]
    fn alte_essenskurve_ist_kein_hopfen() {
        let mut p = Pegel { stunden: [vec![42; WAREN]].into(), pfeile: vec![-1; WAREN] };
        p.ergaenzen();
        p.ergaenzen();
        assert_eq!(&p.stunden[0][WAREN - 1..], &[0, 42]);
        assert_eq!(&p.pfeile[WAREN - 1..], &[0, -1]);
    }

    fn lauf(stunden: usize, da: impl Fn(usize) -> f32) -> (Pegel, u32) {
        let (mut p, mut wechsel) = (Pegel::default(), 0);
        for h in 0..stunden {
            let alt = p.pfeile.first().copied();
            p.zaehle(vec![da(h) as u16; WAREN + 1]);
            wechsel += alt.is_some_and(|a| a != p.pfeile[0]) as u32;
        }
        (p, wechsel)
    }
    /// Supper empties the shelf every evening and the baker fills it again: no arrow at all.
    #[test]
    fn das_abendbrot_ist_keine_not() {
        let (p, wechsel) = lauf(240, |h| 60. - if h % 24 > 19 { 20. } else { 0. } + (h * 7 % 5) as f32);
        assert_eq!((p.pfeile[0], wechsel), (0, 0));
    }
    #[test]
    fn faellt_und_steigt_ohne_zappeln() {
        let (p, wechsel) = lauf(120, |h| 180. - h as f32 + (h * 5 % 7) as f32);
        assert_eq!((p.pfeile[0], wechsel), (-1, 1));
        let n = -p.am_tag(0).unwrap();
        assert!((22. ..26.).contains(&n), "{n} am Tag statt 24");
        let (p, wechsel) = lauf(200, |h| if h < 100 { h as f32 } else { 100. });
        assert_eq!((p.pfeile[0], wechsel), (0, 2), "nach einem Tag Ruhe geht er weg");
    }
}
