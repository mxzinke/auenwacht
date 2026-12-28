//! Their families. A year passes for them as well: children grow up, lords die, and whoever follows is somebody else.
use super::Seite;
use super::wesen::Person;
use crate::leute::Wer;
use crate::welt::{NAMEN_F, NAMEN_M, Was};
use crate::{JAHRESZEIT, Welt, Zufall};

/// So many years pass in a family while one passes in the fields: otherwise nobody would ever see a child grow up.
const ALTERN: u8 = 4;
const JAHR: u32 = 4 * JAHRESZEIT;

fn getauft(z: &mut Zufall, alter: u8) -> Person {
    let mann = z.zahl() < 0.5;
    let name = if mann { NAMEN_M[z.unter(NAMEN_M.len())] } else { NAMEN_F[z.unter(NAMEN_F.len())] };
    let wer = match (alter < 14, mann) {
        (true, _) => Wer::Kind,
        (_, true) => Wer::Mann,
        _ => Wer::Frau,
    };
    Person { name: name.into(), wer, gesicht: z.unter(crate::leute::koepfe(wer) as usize) as u8, alter, vergeben: None }
}
impl Welt {
    /// On New Year's Day.
    pub(super) fn haeuser_tag(&mut self) {
        if self.tag() == 0 || self.tag() % JAHR != 0 {
            return;
        }
        for nr in 0..self.herrschaften.liste.len() {
            let mut haus = std::mem::take(&mut self.herrschaften.liste[nr].haus);
            let z = self.herrschaften.wuerfel();
            for p in haus.kinder.iter_mut().chain(&mut haus.gatte).chain([&mut haus.herr]) {
                let kind = p.alter < 14;
                p.alter = p.alter.saturating_add(ALTERN);
                if kind && p.alter >= 14 {
                    let mann = NAMEN_M.contains(&p.name.as_str());
                    p.wer = if mann { Wer::Mann } else { Wer::Frau };
                    p.gesicht = z.unter(crate::leute::koepfe(p.wer) as usize) as u8;
                }
            }
            if haus.kinder.len() < 3 && haus.gatte.is_some() && haus.herr.alter < 48 && z.zahl() < 0.35 {
                haus.kinder.push(getauft(z, 1));
            }
            // Nobody knows the day, but after sixty it is near.
            let stirbt = z.zahl() < (haus.herr.alter as f32 - 56.).max(0.) * 0.03;
            let wie = [z.zwischen(-0.2, 0.2), z.zwischen(-0.2, 0.2)];
            if stirbt {
                let erbe = haus.kinder.iter().enumerate().filter(|k| k.1.vergeben.is_none()).max_by_key(|k| k.1.alter).map(|k| k.0);
                let fremd = haus.kinder.iter().filter_map(|k| k.vergeben).next();
                let alt = std::mem::take(&mut haus.herr);
                match erbe {
                    Some(k) => {
                        haus.herr = haus.kinder.remove(k);
                        haus.gatte = (haus.herr.alter >= 18 && z.zahl() < 0.7).then(|| getauft(z, 22));
                    }
                    // Nobody of the blood is left at home: a cousin from far away takes the keys, or whoever has married into it.
                    None => {
                        haus.herr = getauft(z, 34);
                        haus.gatte = Some(getauft(z, 30));
                    }
                }
                haus.kinder.retain(|k| k.vergeben.is_none());
                let w = &mut self.herrschaften.liste[nr].wesen;
                w.wagemut = (w.wagemut + wie[0]).clamp(0.1, 0.95);
                w.wort = (w.wort + wie[1]).clamp(0.1, 1.);
                // What the old one could not forgive the young one only knows from hearsay.
                for e in &mut self.herrschaften.liste[nr].gedaechtnis.0 {
                    e.mass *= 0.6;
                }
                let name = self.herrschaften.liste[nr].name.clone();
                if erbe.is_none() && fremd == Some(Seite::Wir) && !self.herrschaften.geerbt.contains(&(nr as u8)) {
                    self.herrschaften.geerbt.push(nr as u8);
                    self.herrschaften.ansprueche.push((nr as u8, u32::MAX));
                    self.melde(Was::Erbschaft(name, alt.name), self.bauten[0].tuer());
                } else {
                    self.melde(Was::NeuerHerr(name, alt.name, haus.herr.name.clone()), self.bauten[0].tuer());
                }
            }
            self.herrschaften.liste[nr].haus = haus;
        }
    }
}
