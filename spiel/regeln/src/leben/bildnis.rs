//! A child's name determines both its portrait and who it grows up to be.
use super::{KLEIN, NAMEN_M, Welt, Wer};
use crate::{Zufall, leute::koepfe};

pub(crate) fn ausgewachsen(name: &str) -> Wer {
    let vorname = name.split_once(" von ").map_or(name, |(vorname, _)| vorname);
    if NAMEN_M.contains(&vorname.trim_start_matches(KLEIN)) { Wer::Mann } else { Wer::Frau }
}

pub(crate) fn kindskoepfe(name: &str) -> &'static [u8] {
    if ausgewachsen(name) == Wer::Mann { &[0, 1, 3, 4] } else { &[2, 5] }
}

pub(crate) fn bildnis(z: &mut Zufall, wer: Wer, name: &str) -> u8 {
    if wer == Wer::Kind {
        let wahl = kindskoepfe(name);
        wahl[z.unter(wahl.len())]
    } else {
        z.unter(koepfe(wer) as usize) as u8
    }
}

impl Welt {
    /// Earlier saves drew from all six heads. Keep the variant and leave the dice alone.
    pub(crate) fn alte_kinderbilder(&mut self) {
        let richten = |wer: Wer, name: &str, gesicht: &mut u8| {
            if wer != Wer::Kind {
                return;
            }
            let wahl = kindskoepfe(name);
            let grund = *gesicht % koepfe(wer);
            if !wahl.contains(&grund) {
                *gesicht = (*gesicht / koepfe(wer) % 4) * koepfe(wer) + wahl[grund as usize % wahl.len()];
            }
        };
        for h in &mut self.herrschaften.liste {
            let haus = &mut h.haus;
            for p in haus.kinder.iter_mut().chain(&mut haus.gatte).chain([&mut haus.herr]) {
                richten(p.wer, &p.name, &mut p.gesicht);
            }
        }
        for m in &mut self.leute {
            // A visiting lord used to have the herald's portrait, even a child who had just inherited.
            if m.rolle == crate::leute::Rolle::Fremder
                && m.gesicht == 200
                && let Some(h) = self.herrschaften.liste.iter().find(|h| h.haus.herr.wer == m.wer && m.name == format!("{} von {}", h.haus.herr.name, h.name))
            {
                m.gesicht = h.haus.herr.gesicht;
            }
            richten(m.wer, &m.name, &mut m.gesicht);
        }
    }
}
