//! Whether a save hangs together. Asked before anything is rebuilt from it, for whoever builds does not ask again.
use super::Welt;
use crate::land::Land;
use crate::{Art, Ort};
use serde::Deserialize;
use std::collections::HashSet;

/// What this game writes. Counts up when an older game would misread a save.
pub(super) const FASSUNG: u8 = crate::kalender::FASSUNG;
/// The widest land has 1024 metres a side, and nothing gets far beyond its rim.
const WEIT: f32 = 2000.;

#[derive(Deserialize)]
struct Kopf {
    #[serde(default)]
    fassung: u32,
}
/// A save from a game newer than this one. It may hold things nobody here knows, so only its number is read.
pub(super) fn neuer(text: &str) -> Result<(), String> {
    match serde_json::from_str::<Kopf>(text) {
        Ok(k) if k.fassung > FASSUNG as u32 => Err(format!("Der Stand ist aus einer neueren Fassung des Spiels ({} statt {FASSUNG})", k.fassung)),
        _ => Ok(()),
    }
}
/// Its year still has sixteen days.
pub(super) fn vor_dem_kalender(text: &str) -> bool {
    serde_json::from_str::<Kopf>(text).is_ok_and(|k| k.fassung < crate::kalender::FASSUNG as u32)
}
fn da(p: Ort) -> bool {
    p.iter().all(|x| x.abs() < WEIT)
}
fn einmalig(nummern: impl Iterator<Item = u32>) -> bool {
    let mut schon = HashSet::new();
    nummern.into_iter().all(|n| n > 0 && schon.insert(n))
}
fn sonst(gut: bool, grund: &str) -> Result<(), String> {
    if gut { Ok(()) } else { Err(grund.into()) }
}
impl Land {
    fn pruefen(&self) -> Result<(), String> {
        let felder = [self.fels.len(), self.pfad.len(), self.belag.len()].iter().all(|&n| n == self.felder());
        let zahlen = self.zufahrt.iter().all(|&p| da(p)) && self.hoehe.iter().chain(&self.pfad).all(|x| x.is_finite());
        sonst(felder && zahlen && self.hoehe.len() == (self.n() + 1).pow(2) && self.belag.iter().all(|b| *b < 3), "Der Boden im Stand ist unvollständig")?;
        sonst(self.buesche.is_empty() || self.zertreten.iter().all(|&i| (i as usize) < self.buesche.len()), "Das Gebüsch im Stand passt nicht zusammen")?;
        sonst(!self.gebiete.is_empty() && self.gebiete.iter().all(|g| da(g.mitte)), "Dem Stand fehlt das Land")?;
        let (g, zellen) = (self.gebiete.len(), self.zellen().pow(2));
        let o = &self.orte;
        let da_oder_leer = |n: usize| n == zellen || n == 0 && self.raster.klein();
        sonst(da_oder_leer(o.gebiete.0.len()) && da_oder_leer(o.striche.0.len()) && o.gebiete.0.iter().all(|&k| (k as usize) < g), "Die Karte im Stand ist unvollständig")?;
        let nummern =
            o.sitze.iter().map(|s| s.gebiet).chain(o.weiler.iter().map(|w| w.gebiet)).chain(o.fundorte.iter().map(|f| f.gebiet)).chain(o.engen.iter().flat_map(|e| e.gebiete));
        sonst(nummern.into_iter().all(|k| k < g), "Den Orten im Stand fehlt ihr Land")?;
        sonst(self.baeume.iter().all(|b| da(b.ort)), "Im Stand steht ein Baum im Nirgendwo")
    }
}
impl Welt {
    pub(super) fn pruefen(&self) -> Result<(), String> {
        self.land.pruefen()?;
        sonst(self.kapelle.is_none_or(|(ort, dreh)| da(ort) && dreh.is_finite()), "Die Kapelle steht im Nirgendwo")?;
        sonst((0. ..1e9).contains(&self.zeit), "Die Zeit im Stand stimmt nicht")?;
        sonst(!self.bauten.is_empty() && einmalig(self.bauten.iter().map(|b| b.id)), "Die Bauten im Stand sind durcheinander")?;
        sonst(self.bauten.iter().min_by_key(|b| b.id).is_some_and(|b| b.art == Art::Burg), "Dem Stand fehlt die Burg")?;
        sonst(self.bauten.iter().all(|b| da(b.ort) && b.zug.iter().all(|p| da(*p))), "Von den Bauten im Stand steht einer im Nirgendwo")?;
        sonst(
            self.bauten
                .iter()
                .all(|b| b.vorgemerkt.len() <= 2 && b.vorgemerkt.iter().all(|&(a, o, d)| crate::bauen::anbauten::daneben(b.art).contains(&a) && da(o) && d.is_finite())),
            "Ein vorgemerkter Anbau passt nicht zum Haus",
        )?;
        // The oldest walls get theirs only from `alte_mauern`.
        let mauer = |b: &crate::Bau| b.wehr.is_some() || !b.art.wehr();
        sonst(self.fassung == 0 || self.bauten.iter().all(mauer), "Der Mauer im Stand fehlt ein Stück")?;
        sonst(self.bauten.iter().all(|b| b.dach.as_ref().is_none_or(|d| !d.wege.is_empty() && da(d.fuss))), "Einem Dach im Stand fehlt seine Leiter")?;
        let steht = |id: u32| self.bauten.iter().any(|b| b.id == id);
        sonst(einmalig(self.haushalte.iter().map(|h| h.id)), "Die Familien im Stand sind durcheinander")?;
        sonst(self.haushalte.iter().all(|h| h.haus.is_none_or(steht)), "Einer Familie im Stand fehlt ihr Haus")?;
        sonst(einmalig(self.leute.iter().map(|m| m.id)), "Die Leute im Stand sind durcheinander")?;
        sonst(self.leute.iter().all(|m| da(m.ort) && m.pfad().iter().all(|p| da(*p))), "Von den Leuten im Stand steht einer im Nirgendwo")?;
        sonst(self.dinge.iter().all(|d| da(d.ort)), "Im Stand liegt Ware im Nirgendwo")?;
        sonst(self.banden.iter().all(|b| b.lager.is_none_or(|g| g < self.land.gebiete.len())), "Dem Stand fehlt das Land eines Lagers")?;
        sonst(self.offen < crate::wunsch::REIHE.len(), "Das nächste Gewerk im Stand gibt es nicht")?;
        let nummern = self.bauten.iter().map(|b| b.id).chain(self.leute.iter().map(|m| m.id)).chain(self.haushalte.iter().map(|h| h.id));
        sonst(nummern.max() <= Some(self.naechste), "Die nächste Nummer im Stand ist schon vergeben")
    }
}
