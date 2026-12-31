//! Palisade, wall, towers and gates: drawn as one line, closed to a ring.
//! Every piece knows its two ends. Neighbours share the point, so nothing gapes.
mod dicht;
mod gang;
#[cfg(test)]
mod tests;
mod tore;
mod vorschlag;
mod zug;
use crate::bauen::{Art, Art::*, Bau, Nein};
use crate::ereignis::Ereignis;
use crate::leute::{Fuhre, Mensch};
use crate::welt::Was;
use crate::{Ort, Vorrat, Ware, Ware::*, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

/// What only a piece of fortification has.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Wehr {
    pub a: Ort,
    pub b: Ort,
    /// 0 whole, 1 broken through.
    pub schaden: f32,
    /// Broken until somebody has mended half of it.
    pub bruch: bool,
    /// The leaves of a gate: 0 shut, 1 wide open.
    pub offen: f32,
    /// The older stage, still standing while the new one grows round it.
    pub steht: Option<u8>,
    /// A little door, where a wall would lock somebody in or out.
    pub pforte: bool,
    /// That door is there for the sake of the woodcutters and stays.
    #[serde(default)]
    pub arbeit: bool,
}
/// Height of the boards guards walk on: palisade, wall, covered wall.
pub const GANG: [f32; 3] = [1.9, 2.983, 2.983];
/// Over the gate of a palisade one climbs a few steps.
pub const BRUECKE: f32 = 2.86;
/// Up to here from its middle that gate stands level, whatever the ground does (`TORMASS` in zimmerei).
const PFOSTEN: f32 = 1.82;
/// How far inside the middle of the wall one walks.
pub const GANG_Z: f32 = -0.95;
/// Length of a gate from joint to joint, and half of its passage.
pub const TORWEIT: f32 = 4.4;
const DURCH: f32 = 1.35;
/// How long a piece of wall wants to be.
const STUECK: f32 = 5.;
/// So far apart towers may stand.
const TURMWEIT: f32 = 31.;
/// By stage, wood and stone: the outer face of a shut gate (leaves, or the grating before them) and its inner one.
/// The drawing has the leaves in `TORMASS`, zimmerei/src/mauer/tor.rs.
pub const TORFLUCHT: [[f32; 2]; 2] = [[0.08, -0.14], [0.52, 0.1]];
/// From here on the leaves let somebody through.
pub const SPALT: f32 = 0.4;
/// Sites of a wall that are open at the same time.
pub(crate) const ZUGLEICH: usize = 5;
/// Price and seconds of work of a piece in its stage.
pub fn kosten(art: Art, stufe: u8) -> Option<(&'static [(Ware, u16)], f32)> {
    Some(match (art, stufe) {
        (Mauer, 0) => (&[(Stamm, 1)], 1.6),
        (Mauer, 1) => (&[(Stein, 2)], 5.),
        (Mauer, _) => (&[(Bretter, 2)], 9.),
        (Tor, 0) => (&[(Stamm, 2), (Bretter, 2)], 20.),
        (Tor, _) => (&[(Stein, 4), (Bretter, 3)], 35.),
        (Eckturm, 0) => (&[(Stamm, 2), (Bretter, 1)], 16.),
        (Eckturm, _) => (&[(Stein, 5), (Bretter, 2)], 36.),
        _ => return None,
    })
}
/// The highest stage of a piece. Towers and gates have their roofs from the wall on.
pub fn hoechste(art: Art) -> u8 {
    if art == Mauer { 2 } else { 1 }
}
fn mitte(a: Ort, b: Ort) -> Ort {
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
}
fn zwischen(a: Ort, b: Ort, t: f32) -> Ort {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}
/// The turn of a piece that leads from a to b, its outer side at +z.
pub fn richtung(a: Ort, b: Ort) -> f32 {
    (b[0] - a[0]).atan2(b[1] - a[1]) - FRAC_PI_2
}
/// Distance to a segment, and where along it.
pub(crate) fn zur_strecke(p: Ort, a: Ort, b: Ort) -> (f32, f32) {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0] * d[0] + d[1] * d[1];
    let t = if l < 1e-6 { 0. } else { (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l).clamp(0., 1.) };
    (abstand(p, zwischen(a, b, t)), t)
}
impl Art {
    pub fn wehr(self) -> bool {
        matches!(self, Mauer | Tor | Eckturm)
    }
}
impl Bau {
    /// Keeps somebody out: done, or the older stage still stands.
    pub fn haelt(&self) -> bool {
        self.wehr.as_ref().is_some_and(|w| (self.fortschritt() >= 1. || w.steht.is_some()) && !w.bruch) && !self.abriss()
    }
    /// The stage that stands there now.
    pub fn steht_als(&self) -> u8 {
        self.wehr.as_ref().and_then(|w| w.steht).unwrap_or(self.stufe)
    }
    /// What stands taller than the walk: middle and radius of its round towers.
    pub(crate) fn turmrund(&self) -> [Option<(Ort, f32)>; 2] {
        match self.art {
            Eckturm if self.haelt() => [Some((self.ort, 1.55)), None],
            Tor if self.steht_als() > 0 => [Some((self.welt([-2.36, 0.33]), 0.9)), Some((self.welt([2.36, 0.33]), 0.9))],
            _ => [None; 2],
        }
    }
    /// One can walk on top of it from end to end.
    pub fn gangbar(&self) -> bool {
        self.fortschritt() >= 1. && self.haelt()
    }
    fn ende(&self, p: Ort) -> bool {
        self.wehr.as_ref().is_some_and(|w| abstand(w.a, p) < 0.2 || abstand(w.b, p) < 0.2)
    }
}
/// One piece of a drawn line.
#[derive(Clone, Debug)]
pub struct Stueck {
    pub art: Art,
    pub a: Ort,
    pub b: Ort,
    pub ort: Ort,
    pub dreh: f32,
    /// Why it cannot stand here.
    pub nein: Option<Nein>,
    /// Water, rock or an older wall already keep everybody out here.
    pub natur: bool,
}
impl Zug {
    /// More of it is in the way of something than could stand: that is no wall.
    pub fn versperrt(&self) -> bool {
        let lang = |gut: bool| self.stuecke.iter().filter(|s| s.nein.is_none() == gut).map(|s| abstand(s.a, s.b)).sum::<f32>();
        lang(false) > lang(true)
    }
}
/// What a drawn line comes to.
#[derive(Clone, Default, Debug)]
pub struct Zug {
    pub stuecke: Vec<Stueck>,
    pub laenge: f32,
    pub preis: Vorrat,
    /// Days until it stands, roughly.
    pub tage: f32,
    /// Nobody gets in once this stands.
    pub zu: bool,
    pub nein: Option<Nein>,
}
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Grund {
    Frei,
    Wild,
    Fremd,
    Voll,
}
/// What the pointer has caught.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rast {
    Frei,
    /// Back at the first corner.
    Schluss,
    Wehr,
    Natur,
}
/// A way up: at the gate, on its inner side.
#[derive(Clone, Debug)]
pub struct Aufgang {
    pub tor: u32,
    pub mauer: u32,
    pub fuss: Ort,
    pub oben: Ort,
}
/// As far as a knocking fist reaches from the middle of its body.
const ARM: f32 = 0.58;
/// So far open, and both leaves are out of the way of wheels and horns.
pub(crate) const WEIT: f32 = 0.95;
/// A gate that holds people up right now.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Torzu {
    pub ort: Ort,
    pub sin: f32,
    pub cos: f32,
    pub stein: bool,
    /// One leaf is open: whoever walks gets through.
    pub spalt: bool,
}
impl Torzu {
    pub fn neu(b: &Bau, offen: f32) -> Self {
        let (sin, cos) = b.dreh.sin_cos();
        Self { ort: b.ort, sin, cos, stein: b.steht_als() > 0, spalt: offen >= SPALT }
    }
    /// Is this one so close that a shut gate brings him to a stand? The leaves swing inwards, and a handcart is 2.2 m ahead of whoever pushes it.
    pub fn davor(&self, m: &Mensch, luft: f32) -> bool {
        let [x, z] = self.lokal(m.ort);
        let [breit, weit] = match m.fuhre {
            Fuhre::Hand => [2., 1.75],
            Fuhre::Karre => [3.4, if z < 0. { 3.7 } else { 3. }],
            Fuhre::Ochse => [2., 2.6],
        };
        x.abs() <= breit + luft && z.abs() < weit + luft
    }
    /// The way to look at it from here.
    pub fn blick(&self, p: Ort) -> f32 {
        let s = -self.lokal(p)[1].signum();
        (self.sin * s).atan2(self.cos * s)
    }
    pub fn lokal(&self, p: Ort) -> Ort {
        let d = [p[0] - self.ort[0], p[1] - self.ort[1]];
        [d[0] * self.cos - d[1] * self.sin, d[0] * self.sin + d[1] * self.cos]
    }
    /// The left leaf opens first. Cross the threshold in that lane, leaving
    /// the width of an arm on the right, even when approaching diagonally.
    pub fn durch_den_spalt(&self, von: Ort, nach: Ort) -> Ort {
        let [x, z] = self.lokal(von);
        let blatt = if self.stein { 0.22 } else { 0.04 };
        if !self.spalt || x.abs() > 1.5 || (z - blatt).abs() > 1.15 {
            return nach;
        }
        let [u, v] = self.lokal(nach);
        if (v - blatt).abs() >= 0.7 || (-0.94..=-0.65).contains(&u) {
            return nach;
        }
        // Already beside the wood and walking away from it.
        if (z - blatt).abs() < 0.7 && (v - blatt).abs() > (z - blatt).abs() && !(-0.94..=-0.65).contains(&x) {
            return nach;
        }
        let breite = u.clamp(-0.94, -0.65);
        let schritt = crate::abstand(von, nach);
        let dx = (breite - x).clamp(-schritt, schritt);
        let dz = (schritt * schritt - dx * dx).max(0.).sqrt();
        let dz = (v - z).clamp(-dz, dz);
        [von[0] + dx * self.cos + dz * self.sin, von[1] - dx * self.sin + dz * self.cos]
    }
    /// Where a fist reaches the wood: the grating or the leaves in front, behind them the leaf that stays shut at night.
    pub fn klopfplatz(&self, p: Ort) -> Ort {
        let [aussen, innen] = TORFLUCHT[self.stein as usize];
        let [x, z] = if self.lokal(p)[1] > 0. { [0., aussen + ARM] } else { [0.45, innen - ARM] };
        [self.ort[0] + x * self.cos + z * self.sin, self.ort[1] - x * self.sin + z * self.cos]
    }
    /// Would the next step lead against the leaves? With wheels one looks a few corners ahead.
    pub fn haelt_auf(&self, m: &Mensch) -> bool {
        let z = self.lokal(m.ort)[1];
        if self.spalt && m.fuhre == Fuhre::Hand || z.abs() < 0.35 || !self.davor(m, 0.) {
            return false;
        }
        m.pfad().iter().rev().take(if m.fuhre == Fuhre::Hand { 1 } else { 3 }).any(|&p| {
            let t = self.lokal(p);
            t[1] * z.signum() < 0.35 && t[0].abs() < 6.
        })
    }
}
/// What follows from the walls that stand, worked out anew whenever one is done or falls.
#[derive(Clone, Default)]
pub struct Ring {
    /// Nobody gets to the castle but through a gate.
    pub zu: bool,
    /// Fields inside the ring.
    pub innen: Vec<bool>,
    nachbarn: HashMap<u32, Vec<u32>>,
    pub aufgaenge: Vec<Aufgang>,
    pub(crate) tore: Vec<Torzu>,
    pub gibt_es: bool,
}
impl Welt {
    pub(crate) fn mauer_weg(&mut self) -> Result<(), Nein> {
        let alle: Vec<(u32, bool)> =
            self.bauten.iter().filter(|b| b.wehr.is_some() && !b.abriss()).map(|b| (b.id, b.fortschritt() < 1. && b.wehr.as_ref().is_some_and(|w| w.steht.is_none()))).collect();
        let nur_neue = alle.iter().any(|x| x.1);
        for (id, _) in alle.into_iter().filter(|x| x.1 || !nur_neue) {
            if !self.wird_abgerissen(id) && self.bau(id).is_some() {
                self.abreissen(id)?;
            }
        }
        Ok(())
    }
    /// How many pieces have reached the stage that is wanted, and how many there are.
    pub fn wehrfortschritt(&self) -> (usize, usize) {
        let alle = self.bauten.iter().filter(|b| b.wehr.is_some() && !b.abriss());
        alle.fold((0, 0), |n, b| (n.0 + (b.fortschritt() >= 1. && b.stufe >= self.wehrziel.min(hoechste(b.art))) as usize, n.1 + 1))
    }
    /// There is no wall yet to speak of, so a ring can be proposed.
    pub fn ring_fehlt(&self) -> bool {
        !self.ring.zu && self.bauten.iter().filter(|b| b.wehr.is_some() && !b.abriss()).count() < 12
    }
    /// Where one still slips round or through the wall: between two loose ends, or wherever the way passes it closest.
    pub fn luecke(&self) -> Option<Ort> {
        if self.ring.zu || !self.ring.gibt_es {
            return None;
        }
        let w = self.waende_mit(true);
        let weg = self.karte.schlupf(&w, self.bauten[0].tuer(), self.eingang())?;
        let nah = |p: Ort| weg.iter().map(|q| abstand(p, *q)).fold(f32::MAX, f32::min);
        let stuecke: Vec<(u32, Ort, Ort)> = self.bauten.iter().filter(|b| b.art != Eckturm && b.haelt()).filter_map(|b| b.wehr.as_ref().map(|w| (b.id, w.a, w.b))).collect();
        let lose = |i: u32, p: Ort| stuecke.iter().all(|s| s.0 == i || abstand(s.1, p) > 0.3 && abstand(s.2, p) > 0.3);
        let enden: Vec<Ort> = stuecke.iter().flat_map(|s| [(s.0, s.1), (s.0, s.2)]).filter(|&(i, p)| lose(i, p)).map(|x| x.1).collect();
        let paare = enden.iter().enumerate().flat_map(|(k, a)| enden[k + 1..].iter().map(move |b| (abstand(*a, *b), mitte(*a, *b))));
        let zwischen = paare.filter(|x| x.0 < 60.).map(|(l, m)| (nah(m) + l * 0.2, m)).min_by(|a, b| a.0.total_cmp(&b.0)).filter(|x| x.0 < 18.);
        zwischen.map(|x| x.1).or_else(|| {
            let zur = |p: &Ort| stuecke.iter().map(|s| zur_strecke(*p, s.1, s.2).0).fold(f32::MAX, f32::min);
            weg.iter().min_by(|a, b| zur(a).total_cmp(&zur(b))).copied()
        })
    }
    pub(crate) fn setze_wehr(&mut self, art: Art, a: Ort, b: Ort, dreh: f32, stufe: u8, fertig: bool) -> u32 {
        let id = self.setze(art, mitte(a, b), dreh, None, false);
        let x = self.bau_mut(id).unwrap();
        x.stufe = stufe;
        x.wehr = Some(Wehr { a, b, ..Wehr::neu() });
        if fertig {
            x.fertigstellen();
        }
        id
    }
    /// The same at once, for tests and trials only.
    #[doc(hidden)]
    pub fn zug_hin(&mut self, punkte: &[Ort], zu: bool, stufe: u8) -> Zug {
        let z = self.zug(punkte, zu, &self.wege_hinaus());
        for s in z.stuecke.iter().filter(|s| s.nein.is_none() && !s.natur) {
            self.setze_wehr(s.art, s.a, s.b, s.dreh, stufe.min(hoechste(s.art)), true);
        }
        // Whoever builds fells first, see `zu_roden`.
        let wehr: Vec<Bau> = self.bauten.iter().filter(|b| b.wehr.is_some()).cloned().collect();
        self.land.baeume.retain(|t| !wehr.iter().any(|b| b.baum_stoert(t)));
        self.wehrziel = self.wehrziel.max(stufe);
        self.nach_dem_laden();
        z
    }
    /// The stage most of the wall has reached.
    pub fn wehrstufe(&self) -> u8 {
        self.bauten.iter().filter(|b| b.wehr.is_some() && b.art != Eckturm).map(|b| if b.art == Tor && b.steht_als() == 1 { 2 } else { b.steht_als() }).min().unwrap_or(0)
    }
    /// The next stage for all of it: which, for how much, and how many days.
    pub fn ausbau(&self) -> Option<(u8, Vorrat, f32)> {
        use crate::wunsch::Rang;
        let ziel =
            self.bauten.iter().filter(|b| b.wehr.is_some()).map(|b| b.stufe).filter(|s| *s < 2).min().map(|s| s + 1).filter(|_| self.bauten.iter().any(|b| b.art == Mauer))?;
        let ziel = if self.bauten.iter().any(|b| b.wehr.is_some() && b.stufe < 1) { 1 } else { ziel.max(2) };
        if ziel <= self.wehrziel || !self.rang_reicht([Rang::Weiler, Rang::Dorf, Rang::Marktflecken][ziel as usize]) || ziel == 1 && !self.erlaubt(Steinbruch) {
            return None;
        }
        let mut v = Vorrat::default();
        let mut muehe = 0.;
        for b in self.bauten.iter().filter(|b| b.wehr.is_some() && b.stufe < ziel.min(hoechste(b.art))) {
            let (p, m) = kosten(b.art, ziel).unwrap();
            p.iter().for_each(|&(w, n)| v[w] += n);
            muehe += m;
        }
        let tage = self.bautage(muehe, &v);
        (v.summe() > 0).then_some((ziel, v, tage))
    }
    pub(crate) fn ausbauen(&mut self) -> Result<(), Nein> {
        self.wehrziel = self.ausbau().ok_or(Nein::Gesperrt)?.0;
        Ok(())
    }
    /// The next stage is ordered, and not one stone of it is set yet: then it can still be called off.
    pub fn ausbau_haltbar(&self) -> bool {
        let mut neu = self.bauten.iter().filter(|b| b.wehr.is_some() && b.stufe >= self.wehrziel);
        let alt = self.bauten.iter().any(|b| b.art == Mauer && b.steht_als() < self.wehrziel);
        alt && neu.all(|b| b.wehr.as_ref().is_some_and(|w| w.steht.is_some()) && b.verbaut().summe() == 0 && b.fortschritt() <= 0.)
    }
    /// The scaffold comes down again, and what was carried there lies beside it for the next one.
    pub(crate) fn ausbau_halten(&mut self) -> Result<(), Nein> {
        if !self.ausbau_haltbar() {
            return Err(Nein::Gesperrt);
        }
        self.wehrziel -= 1;
        let auf: Vec<u32> = self.bauten.iter().filter(|b| b.stufe > self.wehrziel && b.wehr.as_ref().is_some_and(|w| w.steht.is_some())).map(|b| b.id).collect();
        for id in auf {
            self.raeume_bau(id, false);
            let Some(b) = self.bau_mut(id) else { continue };
            let Some(alt) = b.wehr.as_mut().and_then(|w| w.steht.take()) else { continue };
            b.stufe = alt;
            b.fertigstellen();
            let (tuer, rest) = (b.tuer(), std::mem::take(&mut b.lager));
            for (w, n) in rest.paare() {
                self.lege_dazu(tuer, w, n);
            }
        }
        self.hof_geaendert();
        Ok(())
    }
    /// Robbers are about who did not just come to steal quietly.
    pub fn alarm(&self) -> bool {
        self.banden.iter().any(|b| b.stuermt())
    }
    /// Once a second: the next pieces are clad in stone, as many as the masons manage.
    pub(crate) fn wehr_sekunde(&mut self) {
        if self.wehrziel == 0 || !self.ring.gibt_es || self.alarm() {
            return;
        }
        let laufen = self.bauten.iter().filter(|b| b.wehr.is_some() && b.fortschritt() < 1. && !b.abriss()).count();
        if laufen >= 3 {
            return;
        }
        let ziel = self.wehrziel;
        let Some(von) = self.bauten.iter().find(|b| b.art == Tor).or(self.bauten.iter().find(|b| b.wehr.is_some())).map(|b| b.ort) else { return };
        let reif = |b: &&Bau| b.stufe < ziel.min(hoechste(b.art)) && b.wehr.as_ref().is_some_and(|w| w.steht.is_none() && w.schaden < 0.1) && b.fortschritt() >= 1. && !b.abriss();
        let wert = |b: &&Bau| (b.stufe, (abstand(b.ort, von) * 10.) as u32);
        let Some((id, art, stufe)) = self.bauten.iter().filter(reif).min_by_key(wert).map(|b| (b.id, b.art, b.stufe + 1)) else { return };
        // Not a stone in sight: then the scaffold stays at home.
        if !kosten(art, stufe).unwrap().0.iter().all(|&(w, n)| self.bestand(w) >= n as u32) {
            return;
        }
        let b = self.bau_mut(id).unwrap();
        let alt = b.stufe;
        b.stufe = stufe;
        b.ausbau_beginnen();
        b.wehr.as_mut().unwrap().steht = Some(alt);
        self.zum_bau_rufen(id);
        self.hof_geaendert();
    }
    /// The last blow of the hammer on a piece.
    pub(crate) fn wehr_hoert(&mut self, e: &Ereignis) {
        let Ereignis::HausFertig { id, art, tuer, .. } = *e else { return };
        let erstes = self.bauten.iter().filter(|b| b.art == Tor && b.fortschritt() >= 1.).count() == 1;
        let Some(b) = self.bau_mut(id) else { return };
        let Some(w) = &mut b.wehr else { return };
        let alt = w.steht.take();
        w.schaden = 0.;
        w.bruch = false;
        if alt == Some(0) {
            // Half the posts are still good for something.
            let n = if art == Mauer { (id % 2) as u16 } else { 1 };
            if n > 0 {
                self.buch.rein[Stamm as usize] += n as i64;
                self.lege_hin(tuer, Stamm, n);
            }
        }
        if art == Tor && erstes {
            self.melde(Was::Fertig(Tor), tuer);
        }
        self.hof_geaendert();
    }
    /// Loads that all the open sites of the wall still want.
    pub(crate) fn wehr_bedarf(&self, w: Ware) -> u32 {
        if !self.ring.gibt_es {
            return 0;
        }
        let offen: u32 = self.bauten.iter().filter(|b| b.wehr.is_some() && b.fortschritt() < 1. && !b.abriss()).map(|b| b.fehlt(w) as u32).sum();
        let spaeter: u32 = self
            .bauten
            .iter()
            .filter(|b| b.wehr.is_some() && b.fortschritt() >= 1. && b.stufe < self.wehrziel.min(hoechste(b.art)))
            .filter_map(|b| kosten(b.art, b.stufe + 1))
            .flat_map(|k| k.0)
            .filter(|p| p.0 == w)
            .map(|p| p.1 as u32)
            .sum();
        (offen + spaeter).min(16)
    }
    /// Ninety pieces of palisade swallow every trunk of a summer. As long as billets and trunks together do not last
    /// a few days the next one is firewood, and what roofs and saw wait for is theirs: else the bakehouse stands
    /// without its two boards while thirty people look on. Unless somebody has put this piece first.
    pub(crate) fn mauer_wartet(&self, b: &Bau, w: Ware) -> bool {
        if b.wehr.is_none() || self.zuerst == Some(b.id) {
            return false;
        }
        let bretter = self.am_bau_fehlt(Bretter) as u32;
        match w {
            Stamm => {
                let da = self.bestand(Stamm);
                self.bestand(Brennholz) + 4 * da < self.holz_reicht() || da <= self.am_bau_fehlt(Stamm) as u32 + bretter.saturating_sub(self.bestand(Bretter)).div_ceil(3)
            }
            Bretter => self.bestand(Bretter) <= bretter,
            _ => false,
        }
    }
    /// So many billets last a few days.
    pub(crate) fn holz_reicht(&self) -> u32 {
        self.haushalte.len() as u32 * if self.jahreszeit() < 2 { 3 } else { 5 }
    }
    /// What a damaged piece wants before anybody can mend it.
    pub fn flickt_mit(b: &Bau) -> Option<Ware> {
        b.wehr.as_ref().filter(|w| w.schaden > 0.25).map(|_| if b.stufe == 0 { Stamm } else { Stein })
    }
    // Fight
    /// Somebody batters it.
    pub(crate) fn beschaedigen(&mut self, id: u32, n: f32) -> bool {
        let fremd = self.herrschaften.liste.iter_mut().flat_map(|h| &mut h.dorf.bauten);
        let Some(b) = self.bauten.iter_mut().chain(fremd).find(|b| b.id == id) else { return true };
        let (art, ort) = (b.art, b.ort);
        let Some(w) = &mut b.wehr else { return true };
        if w.bruch {
            return true;
        }
        w.schaden = (w.schaden + n).min(1.);
        if w.schaden >= 1. {
            (w.bruch, w.offen) = (true, 1.);
            self.hof_geaendert();
            let fremd = self.bau(id).is_none();
            self.melde(if fremd { Was::Hofoffen } else { Was::Bruch(art) }, ort);
            return true;
        }
        false
    }
}
impl Wehr {
    pub fn neu() -> Self {
        Self { a: [0.; 2], b: [0.; 2], schaden: 0., bruch: false, offen: 1., steht: None, pforte: false, arbeit: false }
    }
}
