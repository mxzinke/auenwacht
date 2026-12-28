//! Long ways. The way to each lord is looked for once and remembered, and a Rotte walks along it together: a whole land is too wide for
//! everybody to look for his own.
use super::rotte::Rotte;
use crate::{Mensch, Ort, Welt, abstand};

/// Metres between two points of a remembered way, how near one has to be to use it, and how far ahead one looks.
const STUECK: f32 = 5.;
const DAZU: f32 = 75.;
const VORAUS: f32 = 26.;
/// Shorter ways everybody finds alone.
pub(super) const WEIT: f32 = 60.;

pub(super) fn laenge(weg: &[Ort]) -> f32 {
    weg.windows(2).map(|w| abstand(w[0], w[1])).sum()
}
/// The place after so many metres of it.
pub(super) fn punkt(weg: &[Ort], mut rest: f32) -> Ort {
    for w in weg.windows(2) {
        let d = abstand(w[0], w[1]);
        if rest <= d {
            return [0, 1].map(|i| w[0][i] + (w[1][i] - w[0][i]) * (rest / d.max(0.01)).max(0.));
        }
        rest -= d;
    }
    weg.last().copied().unwrap_or_default()
}
fn dicht(weg: Vec<Ort>) -> Vec<Ort> {
    let mut aus: Vec<Ort> = vec![];
    for w in weg.windows(2) {
        let n = (abstand(w[0], w[1]) / STUECK).ceil().max(1.);
        aus.extend((0..n as usize).map(|k| [0, 1].map(|i| w[0][i] + (w[1][i] - w[0][i]) * k as f32 / n)));
    }
    aus.extend(weg.last());
    aus
}
fn naechster(weg: &[Ort], o: Ort) -> (f32, usize) {
    weg.iter().enumerate().map(|(k, p)| (abstand(*p, o), k)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((f32::MAX, 0))
}
impl Welt {
    /// The way from our gate to the middle of their village, as people walk it.
    pub fn weg_zu(&self, nr: u8) -> Option<Vec<Ort>> {
        self.herrschaften.wege.get(nr as usize).filter(|w| !w.is_empty()).cloned().or_else(|| self.suche_weg_zu(nr))
    }
    fn suche_weg_zu(&self, nr: u8) -> Option<Vec<Ort>> {
        let von = self.bauten[0].tuer();
        let mut weg = self.karte.suche(von, self.herrschaft(nr)?.platz.mitte())?;
        weg.insert(0, von);
        Some(dicht(weg))
    }
    /// One of them a second, until all are known. New walls and houses are walked round on the spot; once a day one is looked up anew.
    pub(super) fn wege_merken(&mut self, frisch: Option<usize>) {
        let n = self.herrschaften.liste.len();
        self.herrschaften.wege.resize(n, vec![]);
        if let Some(k) = frisch.or_else(|| self.herrschaften.wege.iter().position(|w| w.is_empty())).filter(|k| *k < n) {
            // Where no way leads there is a short one that nobody walks.
            let weg = self.suche_weg_zu(k as u8).unwrap_or_else(|| vec![self.bauten[0].tuer()]);
            self.herrschaften.wege[k] = weg;
        }
    }
    /// From here to there: along a way that is known, if one leads past both.
    pub(super) fn fernweg(&self, von: Ort, nach: Ort) -> Option<Vec<Ort>> {
        let stueck = |a: Ort, b: Ort| {
            let mut w = self.karte.suche(a, b)?;
            w.insert(0, a);
            Some(w)
        };
        let bekannt = self.herrschaften.wege.iter().filter(|w| w.len() > 1 && abstand(von, nach) > 1.5 * WEIT);
        let best = bekannt.map(|w| (naechster(w, von), naechster(w, nach), w)).filter(|(a, b, _)| a.0 < DAZU && b.0 < DAZU && a.1 != b.1);
        let Some((a, b, w)) = best.min_by(|x, y| (x.0.0 + x.1.0).total_cmp(&(y.0.0 + y.1.0))) else { return stueck(von, nach).map(dicht) };
        let mut mitte: Vec<Ort> = w[a.1.min(b.1)..=a.1.max(b.1)].to_vec();
        if a.1 > b.1 {
            mitte.reverse();
        }
        let mut weg = stueck(von, mitte[0])?;
        let ende = stueck(*mitte.last().unwrap(), nach)?;
        weg.extend(mitte.into_iter().skip(1).chain(ende.into_iter().skip(1)));
        Some(dicht(weg))
    }
    /// The next bit of a long way for one of them, a little to the side of the others.
    pub(super) fn heerstueck(&self, r: &Rotte, m: &Mensch, platz: Ort) -> Option<Ort> {
        self.stueck_davon(&r.weg, m, platz)
    }
    pub(super) fn stueck_davon(&self, weg: &[Ort], m: &Mensch, platz: Ort) -> Option<Ort> {
        let ende = *weg.last()?;
        if abstand(m.ort, platz) < 1.5 * VORAUS || abstand(ende, platz) > WEIT {
            return None;
        }
        let k = naechster(weg, m.ort).1;
        let z = (k + (VORAUS / STUECK) as usize + 1).min(weg.len() - 1);
        if abstand(weg[z], m.ort) < 8. {
            return None;
        }
        let (a, o) = (weg[z - 1], weg[z]);
        let (d, quer) = (abstand(a, o).max(0.1), (m.id % 3) as f32 - 1.);
        let q = [o[0] + quer * (o[1] - a[1]) / d, o[1] - quer * (o[0] - a[0]) / d];
        if self.karte.gut(q) { Some(q) } else { self.karte.nah(o).map(|f| self.land.ort(f)) }
    }
}
