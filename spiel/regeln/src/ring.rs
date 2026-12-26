//! Palisade, wall, towers and gates: drawn as one line, closed to a ring.
//! Every piece knows its two ends. Neighbours share the point, so nothing gapes.
use crate::bauen::{Art, Art::*, Bau, Nein, wand};
use crate::land::{Land, N};
use crate::leute::{Fuhre, Haltung, Mensch, Rolle};
use crate::weg::Karte;
use crate::welt::Was;
use crate::{Ort, TAG, Vorrat, Ware, Ware::*, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::hash::{Hash, Hasher};
use std::sync::Arc;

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
/// How far inside the middle of the wall one walks.
pub const GANG_Z: f32 = -0.95;
/// Length of a gate from joint to joint, and half of its passage.
pub const TORWEIT: f32 = 4.4;
const DURCH: f32 = 1.35;
/// How long a piece of wall wants to be.
const STUECK: f32 = 5.;
/// So far apart towers may stand.
const TURMWEIT: f32 = 31.;
/// From here on the leaves let somebody through.
pub const SPALT: f32 = 0.4;
/// Sites of a wall that are open at the same time.
pub(crate) const ZUGLEICH: usize = 5;

/// Price and seconds of work of a piece in its stage.
pub fn kosten(art: Art, stufe: u8) -> Option<(&'static [(Ware, u16)], f32)> {
    Some(match (art, stufe) {
        (Mauer, 0) => (&[(Stamm, 1)], 26.),
        (Mauer, 1) => (&[(Stein, 2)], 60.),
        (Mauer, _) => (&[(Bretter, 2)], 46.),
        (Tor, 0) => (&[(Stamm, 2), (Bretter, 2)], 90.),
        (Tor, _) => (&[(Stein, 4), (Bretter, 3)], 160.),
        (Eckturm, 0) => (&[(Stamm, 2), (Bretter, 1)], 70.),
        (Eckturm, _) => (&[(Stein, 5), (Bretter, 2)], 170.),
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
        self.wehr.as_ref().is_some_and(|w| (self.fortschritt >= 1. || w.steht.is_some()) && !w.bruch) && !self.abriss
    }
    /// The stage that stands there now.
    pub fn steht_als(&self) -> u8 {
        self.wehr.as_ref().and_then(|w| w.steht).unwrap_or(self.stufe)
    }
    /// What stands taller than the walk: middle and radius of its round towers.
    pub(crate) fn turmrund(&self) -> [Option<(Ort, f32)>; 2] {
        match self.art {
            Eckturm if self.haelt() => [Some((self.ort, 1.55)), None],
            Tor if self.steht_als() > 0 => [Some((self.welt([-2.3, 0.33]), 0.95)), Some((self.welt([2.3, 0.33]), 0.95))],
            _ => [None; 2],
        }
    }
    /// One can walk on top of it from end to end.
    pub fn gangbar(&self) -> bool {
        self.fortschritt >= 1. && self.haelt()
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
/// A gate that holds people up right now.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Torzu {
    pub ort: Ort,
    pub sin: f32,
    pub cos: f32,
}
impl Torzu {
    /// The way to look at it from here.
    pub fn blick(&self, p: Ort) -> f32 {
        let s = -self.lokal(p)[1].signum();
        (self.sin * s).atan2(self.cos * s)
    }
    fn lokal(&self, p: Ort) -> Ort {
        let d = [p[0] - self.ort[0], p[1] - self.ort[1]];
        [d[0] * self.cos - d[1] * self.sin, d[0] * self.sin + d[1] * self.cos]
    }
    /// Where a fist reaches the wood: the grating in front, behind it the leaf that stays shut at night.
    pub fn klopfplatz(&self, p: Ort) -> Ort {
        let [x, z] = if self.lokal(p)[1] > 0. { [0., 1.06] } else { [0.45, -0.9] };
        [self.ort[0] + x * self.cos + z * self.sin, self.ort[1] - x * self.sin + z * self.cos]
    }
    /// Would the next step lead against the leaves?
    pub fn haelt_auf(&self, p: Ort, ziel: Ort) -> bool {
        let [x, z] = self.lokal(p);
        if x.abs() > 2. || !(0.35..1.75).contains(&z.abs()) {
            return false;
        }
        let t = self.lokal(ziel);
        t[1] * z.signum() < 0.35 && t[0].abs() < 6.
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

// Drawing

/// A soft line through the corners: gentle turns become curves, sharp ones stay corners.
/// Returns points half a metre apart and where the corners lie on it.
fn linie(punkte: &[Ort], zu: bool) -> (Vec<Ort>, Vec<(usize, f32)>) {
    let n = punkte.len();
    if n < 2 {
        return (punkte.to_vec(), vec![]);
    }
    let seg = if zu { n } else { n - 1 };
    let dir = |i: usize| {
        let (a, b) = (punkte[i % n], punkte[(i + 1) % n]);
        let l = abstand(a, b).max(1e-3);
        ([(b[0] - a[0]) / l, (b[1] - a[1]) / l], l)
    };
    // The turn at each corner.
    let knick = |i: usize| -> f32 {
        if !zu && (i == 0 || i == n - 1) {
            return 0.;
        }
        let (d, e) = (dir((i + n - 1) % n).0, dir(i).0);
        (d[0] * e[0] + d[1] * e[1]).clamp(-1., 1.).acos()
    };
    let mut aus = vec![];
    let mut ecken = vec![];
    for i in 0..seg {
        let (a, b) = (punkte[i], punkte[(i + 1) % n]);
        let (d, l) = dir(i);
        let tangente = |k: usize| -> Ort {
            let w = knick(k);
            let weich = if !zu && (k == 0 || k == n - 1) { 0. } else { ((75f32.to_radians() - w) / 40f32.to_radians()).clamp(0., 1.) };
            let (u, v) = (dir((k + n - 1) % n).0, dir(k % n).0);
            let m = [u[0] + v[0], u[1] + v[1]];
            let r = m[0].hypot(m[1]).max(1e-3);
            let t = [m[0] / r * weich + d[0] * (1. - weich), m[1] / r * weich + d[1] * (1. - weich)];
            [t[0] * l, t[1] * l]
        };
        let (s, t) = (tangente(i), tangente((i + 1) % n));
        ecken.push((aus.len(), knick(i)));
        let k = (l / 0.5).ceil() as usize;
        for j in 0..k {
            let x = j as f32 / k as f32;
            let (x2, x3) = (x * x, x * x * x);
            let h = [2. * x3 - 3. * x2 + 1., x3 - 2. * x2 + x, 3. * x2 - 2. * x3, x3 - x2];
            aus.push([h[0] * a[0] + h[1] * s[0] + h[2] * b[0] + h[3] * t[0], h[0] * a[1] + h[1] * s[1] + h[2] * b[1] + h[3] * t[1]]);
        }
    }
    if !zu {
        ecken.push((aus.len(), 0.));
        aus.push(punkte[n - 1]);
    }
    (aus, ecken)
}
/// The same line by its length.
struct Bahn {
    punkte: Vec<Ort>,
    lang: Vec<f32>,
    zu: bool,
}
impl Bahn {
    fn neu(punkte: Vec<Ort>, zu: bool) -> Self {
        let mut lang = vec![0.];
        for k in 1..punkte.len() + zu as usize {
            let l = lang[k - 1] + abstand(punkte[k - 1], punkte[k % punkte.len()]);
            lang.push(l);
        }
        Self { punkte, lang, zu }
    }
    fn ganz(&self) -> f32 {
        *self.lang.last().unwrap_or(&0.)
    }
    fn bei(&self, s: f32) -> Ort {
        let ganz = self.ganz();
        if ganz < 1e-3 {
            return self.punkte[0];
        }
        let s = if self.zu { s.rem_euclid(ganz) } else { s.clamp(0., ganz) };
        let k = self.lang.partition_point(|&l| l <= s).clamp(1, self.lang.len() - 1);
        let t = (s - self.lang[k - 1]) / (self.lang[k] - self.lang[k - 1]).max(1e-6);
        zwischen(self.punkte[k - 1], self.punkte[k % self.punkte.len()], t)
    }
    fn weit(&self, a: f32, b: f32) -> f32 {
        let d = (a - b).abs();
        if self.zu { d.min(self.ganz() - d) } else { d }
    }
    /// Where a way crosses it.
    fn kreuzt(&self, a: Ort, b: Ort) -> Option<f32> {
        let kreuz = |o: Ort, p: Ort, q: Ort| (p[0] - o[0]) * (q[1] - o[1]) - (p[1] - o[1]) * (q[0] - o[0]);
        // Two metres at a time is fine enough.
        let n = self.lang.len() - 1;
        (0..n).step_by(4).find_map(|j| {
            let k = (j + 4).min(n);
            let (p, q) = (self.punkte[j], self.punkte[k % self.punkte.len()]);
            let (u, v) = (kreuz(p, q, a), kreuz(p, q, b));
            (u * v < 0. && kreuz(a, b, p) * kreuz(a, b, q) < 0.).then(|| {
                let t = kreuz(a, b, p) / (kreuz(a, b, p) - kreuz(a, b, q));
                self.lang[j] + (self.lang[k] - self.lang[j]) * t
            })
        })
    }
}

impl Welt {
    /// The ways people take out of the village: to the road and to every house further off.
    pub fn wege_hinaus(&self) -> Vec<Vec<Ort>> {
        let von = self.bauten[0].tuer();
        let mut ziele = vec![self.eingang()];
        ziele.extend(
            self.bauten
                .iter()
                .filter(|b| b.fertig() && !b.art.wehr() && !b.art.reihe() && b.an.is_none() && !matches!(b.art, Wohnhaus | Burg) && abstand(b.ort, von) > 30.)
                .map(|b| b.tuer()),
        );
        ziele.into_iter().filter_map(|z| self.karte.suche(von, z)).collect()
    }
    /// Turns corners into towers, gates and pieces of wall, exactly as they will be built.
    pub fn zug(&self, punkte: &[Ort], zu: bool, wege: &[Vec<Ort>]) -> Zug {
        self.zug_mit(punkte, zu, wege, true)
    }
    /// `weicht`: towers and joints step aside where it is tight. A proposal must stand without that, so that its corners can be pulled about.
    fn zug_mit(&self, punkte: &[Ort], zu: bool, wege: &[Vec<Ort>], weicht: bool) -> Zug {
        let mut z = self.zug_roh(self.baugrund(), punkte, zu, wege, weicht);
        // Would it keep anybody out?
        let mut w = self.waende_mit(true);
        for s in z.stuecke.iter().filter(|s| s.nein.is_none()) {
            verbaut(&mut w, s.art, s.a, s.b, s.dreh, true);
        }
        z.zu = !z.stuecke.is_empty() && self.haelt_dicht(&w).1.is_ok();
        z
    }
    /// How many fields the farm worst off could still have with this line there, counting those it has. Only if the line costs it one of
    /// the two it wants; a field may lie on either side of the wall.
    pub fn felder_nach(&self, z: &Zug) -> Option<usize> {
        const WILL: usize = 2;
        let hat = |hof: &Bau| self.bauten.iter().filter(|b| b.art == Acker && b.an == Some(hof.id)).count();
        let hoefe: Vec<&Bau> = self.bauten.iter().filter(|b| b.art == Bauernhof && !b.abriss && hat(b) < WILL).collect();
        if hoefe.is_empty() || !z.stuecke.iter().any(|s| s.nein.is_none() && !s.natur) {
            return None;
        }
        let mut w = self.clone();
        w.offen = w.offen.max(crate::wunsch::REIHE.iter().position(|a| *a == Acker).unwrap());
        // One still going up counts as well: that is when the ring gets drawn too early.
        w.bauten.iter_mut().filter(|b| b.art == Bauernhof).for_each(|b| b.fortschritt = 1.);
        let vorher = w.clone();
        for (i, s) in z.stuecke.iter().filter(|s| s.nein.is_none() && !s.natur).enumerate() {
            w.bauten.push(Bau { id: u32::MAX - i as u32, ort: s.ort, dreh: s.dreh, wehr: Some(Wehr { a: s.a, b: s.b, ..Wehr::neu() }), ..w.leer(s.art) });
        }
        hoefe
            .into_iter()
            .filter_map(|h| {
                let platz = |w: &Welt| WILL.min(hat(h) + w.feldplaetze(h, WILL - hat(h)));
                let danach = platz(&w);
                (danach < WILL && danach < platz(&vorher)).then_some(danach)
            })
            .min()
    }
    fn zug_roh(&self, grund: &[Grund], punkte: &[Ort], zu: bool, wege: &[Vec<Ort>], weicht: bool) -> Zug {
        let mut z = Zug::default();
        let mut punkte = punkte.to_vec();
        punkte.dedup_by(|a, b| abstand(*a, *b) < 1.);
        let mut zu = zu && punkte.len() >= 3;
        if punkte.len() >= 4 && abstand(punkte[0], *punkte.last().unwrap()) < 1. {
            punkte.pop();
            zu = true;
        }
        if punkte.len() < 2 {
            return z;
        }
        // Outside is always on the same hand.
        let burg = self.bauten[0].ort;
        let flaeche: f32 = if zu {
            (0..punkte.len()).map(|i| (punkte[i], punkte[(i + 1) % punkte.len()])).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum()
        } else {
            punkte.windows(2).map(|p| (p[0][0] - burg[0]) * (p[1][1] - burg[1]) - (p[1][0] - burg[0]) * (p[0][1] - burg[1])).sum()
        };
        if flaeche > 0. {
            punkte.reverse();
        }
        let (fein, ecken) = linie(&punkte, zu);
        let bahn = Bahn::neu(fein, zu);
        let ganz = bahn.ganz();
        z.laenge = ganz;
        let anschluss = |p: Ort| self.bauten.iter().any(|b| b.ende(p));
        let natur = |p: Ort| Land::feld(p).is_none_or(|f| self.land.sperrt(p, f));
        // Where people walk, they shall go on walking.
        let mut tore: Vec<(f32, f32)> = vec![];
        for (k, weg) in wege.iter().enumerate() {
            for p in weg.windows(2) {
                if let Some(s) = bahn.kreuzt(p[0], p[1]) {
                    tore.push((if k == 0 { 9. } else { 1.2 }, s));
                }
            }
        }
        let mut s = 0.;
        while s < ganz {
            let (p, q) = (bahn.bei(s), bahn.bei(s + 0.5));
            let l = abstand(p, q).max(1e-3);
            let quer = [-(q[1] - p[1]) / l, (q[0] - p[0]) / l];
            let spur = |t: f32| Land::feld([p[0] + quer[0] * t, p[1] + quer[1] * t]).map_or(0., |f| if self.land.belag[f] > 0 { 1. } else { self.land.pfad[f] });
            // It has to cross, not to run along.
            let w = spur(0.) + spur(-2.5).min(spur(2.5));
            if spur(0.) > 0.22 && w > 0.42 {
                tore.push((w, s));
            }
            s += 0.5;
        }
        // Several who go nearly the same way ask louder.
        let laut: Vec<f32> = tore
            .iter()
            .map(|t| {
                t.0.max(tore.iter().filter(|u| bahn.weit(u.1, t.1) < 3.).map(|u| u.0).fold(0., f32::max))
                    + 0.02 * tore.iter().filter(|u| bahn.weit(u.1, t.1) < 1.6).map(|u| u.0).sum::<f32>()
            })
            .collect();
        let mut reihe: Vec<usize> = (0..tore.len()).collect();
        reihe.sort_by(|&a, &b| laut[b].total_cmp(&laut[a]).then(tore[a].1.total_cmp(&tore[b].1)));
        let mut gesetzt: Vec<f32> = vec![];
        let halb = TORWEIT / 2.;
        // A gate with a brook running through it looks silly and wets the feet.
        let bach = |p: Ort| Land::feld(p).is_some_and(|f| self.land.bach.get(f).is_some_and(|b| *b > 40));
        // The road through it stays open on both sides: no brook, no rock, no fence.
        let am_wasser = |s: f32, rand: f32| {
            [-halb, -halb / 2., 0., halb / 2., halb].iter().any(|d| {
                let p = bahn.bei(s + d);
                bach(p) || self.land.im_bach(p) || self.land.am_bach(p, rand)
            })
        };
        // No way about it: the gate itself stands dry at least.
        let durch = |s: f32| !am_wasser(s, 0.7);
        let trocken = |s: f32| {
            let (p, q) = (bahn.bei(s - 0.6), bahn.bei(s + 0.6));
            let l = abstand(p, q).max(1e-3);
            let quer = [-(q[1] - p[1]) / l, (q[0] - p[0]) / l];
            let m = bahn.bei(s);
            let offen = [-7., -5., -3., 3., 5., 7.].iter().all(|t| {
                let o = [m[0] + quer[0] * t, m[1] + quer[1] * t];
                !bach(o) && !natur(o) && Land::feld(o).is_some_and(|f| grund[f] != Grund::Voll)
            });
            offen && [-halb, -0.8, 0.8, halb].iter().map(|d| bahn.bei(s + d)).all(|p| [-1.6, 1.6].iter().all(|x| !bach([p[0] + x, p[1]]) && !bach([p[0], p[1] + x])))
        };
        let passt = |s: f32, gesetzt: &[f32]| {
            let rand = zu || s > halb + 2.4 && s < ganz - halb - 2.4;
            let scharf = ecken.iter().all(|&(i, w)| w < 0.7 || bahn.weit(bahn.lang[i.min(bahn.lang.len() - 1)], s) > halb + 2.2);
            let frei = [-halb, 0., halb].iter().all(|d| !natur(bahn.bei(s + d)));
            rand && scharf && frei && self.pruefe_auf(grund, Tor, bahn.bei(s - halb), bahn.bei(s + halb)).is_ok() && gesetzt.iter().all(|&g| bahn.weit(g, s) > 13.)
        };
        for i in reihe {
            if gesetzt.len() >= 6 || gesetzt.iter().any(|&g| bahn.weit(g, tore[i].1) < 17.) {
                continue;
            }
            // A step aside if a corner is in the way.
            let seitab = || (0..23).map(|k| tore[i].1 + ((k + 1) / 2) as f32 * if k % 2 == 0 { 0.8 } else { -0.8 });
            if let Some(s) = seitab().find(|&s| trocken(s) && passt(s, &gesetzt)).or_else(|| seitab().find(|&s| durch(s) && passt(s, &gesetzt))) {
                gesetzt.push(if zu { s.rem_euclid(ganz) } else { s });
            }
        }
        // Nobody builds a ring without a way out, and a long one wants a back door too.
        while zu && !gesetzt.is_empty() && (gesetzt.len() as f32) < (1. + ganz / 170.).floor().min(3.) {
            let weit = |s: f32| gesetzt.iter().map(|&g| bahn.weit(g, s)).fold(f32::MAX, f32::min);
            let mut alle: Vec<f32> = (0..(ganz / 2.) as usize).map(|k| k as f32 * 2.).filter(|&s| weit(s) > 40.).collect();
            alle.sort_by(|a, b| weit(*b).total_cmp(&weit(*a)));
            let Some(s) = alle.iter().copied().find(|&s| trocken(s) && passt(s, &gesetzt)).or_else(|| alle.into_iter().find(|&s| durch(s) && passt(s, &gesetzt))) else { break };
            gesetzt.push(s);
        }
        if zu && gesetzt.is_empty() {
            let e = self.eingang();
            let mut alle: Vec<f32> = (0..(ganz / 2.) as usize).map(|k| k as f32 * 2.).collect();
            alle.sort_by(|a, b| abstand(bahn.bei(*a), e).total_cmp(&abstand(bahn.bei(*b), e)));
            let s = alle.iter().copied().find(|&s| trocken(s) && passt(s, &[])).or_else(|| alle.iter().copied().find(|&s| durch(s) && passt(s, &[])));
            gesetzt.extend(s);
        }
        // Towers at the corners and at loose ends, and never too far apart. None with its feet in a brook: it moves along the wall.
        let steht_nass = |s: f32| {
            [[0., 0.], [1.5, 0.], [-1.5, 0.], [0., 1.5], [0., -1.5]].iter().any(|d| {
                let p = bahn.bei(s);
                let q = [p[0] + d[0], p[1] + d[1]];
                bach(q) || self.land.im_bach(q) || self.land.am_bach(q, 0.6)
            })
        };
        let trockener = |s: f32| (0..13).map(|k| s + ((k + 1) / 2) as f32 * if k % 2 == 0 { 0.6 } else { -0.6 }).find(|&s| (zu || s > 0. && s < ganz) && !steht_nass(s));
        let mut tuerme: Vec<(f32, f32)> = vec![];
        for (k, &(i, w)) in ecken.iter().enumerate() {
            let s = bahn.lang[i.min(bahn.lang.len() - 1)];
            let ende = !zu && (k == 0 || k == ecken.len() - 1);
            let p = bahn.bei(s);
            if ende && (anschluss(p) || natur(p)) || !ende && (w < 0.2 || natur(p)) {
                continue;
            }
            tuerme.push((s, if ende { 9. } else { w }));
        }
        let fest = tuerme.clone();
        let luecken: Vec<(f32, f32)> = if fest.is_empty() {
            vec![(0., ganz)]
        } else {
            let mut v: Vec<_> = fest.windows(2).map(|p| (p[0].0, p[1].0)).collect();
            if zu {
                v.push((fest[fest.len() - 1].0, fest[0].0 + ganz));
            }
            v
        };
        for (a, b) in luecken {
            let n = ((b - a) / TURMWEIT).floor() as usize;
            tuerme.extend((1..=n).map(|k| (a + (b - a) * k as f32 / (n + 1) as f32, 0.)).filter(|t| !natur(bahn.bei(t.0))));
        }
        tuerme = tuerme.into_iter().filter_map(|(s, w)| if steht_nass(s) { trockener(s).map(|s| (s, w)) } else { Some((s, w)) }).collect();
        // A tower finds itself a spot a few steps on. If there is none, the wall goes through without it: pulling one corner must not block the ring at its far side.
        let steht = |s: f32| self.pruefe_auf(grund, Eckturm, bahn.bei(s), bahn.bei(s)).is_ok();
        tuerme = tuerme
            .into_iter()
            .filter_map(|(s, w)| {
                let neben = (0..13).map(|k| s + ((k + 1) / 2) as f32 * if k % 2 == 0 { 0.6 } else { -0.6 });
                let frei = neben.filter(|&s| zu || s > 0. && s < ganz).find(|&s| steht(s) && !steht_nass(s));
                if !weicht || w >= 9. || steht(s) { Some((s, w)) } else { frei.map(|s| (s, w)) }
            })
            .collect();
        // Many small bends need no tower each.
        tuerme.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.total_cmp(&b.0)));
        let mut genug: Vec<(f32, f32)> = vec![];
        for t in tuerme {
            if t.1 > 9. || genug.iter().all(|g| bahn.weit(g.0, t.0) > if t.1 > 1.1 { 7. } else { 14. }) {
                genug.push(t);
            }
        }
        let mut tuerme = genug;
        // A gate brings two towers of its own.
        tuerme.retain(|&(s, w)| w > 0.7 || gesetzt.iter().all(|&g| bahn.weit(g, s) > halb + 4.6));
        // Everything that stands fast, in its order along the line.
        let mut fest: Vec<(f32, f32, Art)> = gesetzt.iter().map(|&s| (s - halb, s + halb, Tor)).collect();
        for &(s, _) in &tuerme {
            let s = if zu { s.rem_euclid(ganz) } else { s };
            if fest.iter().all(|f| s <= f.0 - 0.4 || s >= f.1 + 0.4) {
                fest.push((s, s, Eckturm));
            }
        }
        fest.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut stelle = if zu { fest.first().map_or(0., |f| f.0) } else { 0. };
        let schluss = if zu { stelle + ganz } else { ganz };
        if zu && fest.is_empty() {
            fest.push((0., 0., Mauer));
        }
        let mauern = |von: f32, bis: f32, z: &mut Zug| {
            let l = bis - von;
            if l < 0.3 {
                return;
            }
            let n = (l / STUECK).round().max(1.);
            // In a bend a piece cuts the corner and may touch a roof the line itself keeps clear of: then other joints.
            let fugen = |n: f32| (0..=n as usize).map(|k| bahn.bei(von + l * k as f32 / n)).collect::<Vec<Ort>>();
            let teile = |f: &[Ort]| f.windows(2).map(|p| self.stueck(grund, Mauer, p[0], p[1])).collect::<Vec<_>>();
            let boese = |v: &[Stueck]| v.iter().filter(|s| s.nein.is_some()).count();
            let mut fuge = fugen(n);
            let mut wahl = teile(&fuge);
            for m in [n + 1., n - 1., n + 2.] {
                if !weicht || boese(&wahl) == 0 {
                    break;
                }
                if m >= 1. && (0.7..1.3).contains(&(l / m / STUECK)) {
                    let f = fugen(m);
                    let neu = teile(&f);
                    if boese(&neu) < boese(&wahl) {
                        (fuge, wahl) = (f, neu);
                    }
                }
            }
            // Or the wall gives way by a step or two. Its ends stay at their tower or gate.
            for i in 0..wahl.len() {
                if !weicht || wahl[i].nein.is_none() {
                    continue;
                }
                let (u, v) = (fuge[i], fuge[i + 1]);
                let lang = abstand(u, v).max(1e-3);
                let quer = [-(v[1] - u[1]) / lang, (v[0] - u[0]) / lang];
                for d in [0.7, -0.7, 1.4, -1.4, 2.1, -2.1] {
                    let mut f = fuge.clone();
                    for k in [i, i + 1] {
                        if k > 0 && k + 1 < f.len() {
                            f[k] = [f[k][0] + quer[0] * d, f[k][1] + quer[1] * d];
                        }
                    }
                    let (ab, bis) = (i.saturating_sub(1), (i + 2).min(wahl.len()));
                    let neu = teile(&f[ab..=bis]);
                    if boese(&neu) < boese(&wahl[ab..bis]) {
                        wahl.splice(ab..bis, neu);
                        fuge = f;
                        break;
                    }
                }
            }
            z.stuecke.extend(wahl);
        };
        for &(a, b, art) in &fest {
            if a > stelle {
                mauern(stelle, a, &mut z);
            }
            match art {
                Tor => z.stuecke.push(self.stueck(grund, Tor, bahn.bei(a), bahn.bei(b))),
                Eckturm => {
                    let (u, v) = (bahn.bei(a - 0.6), bahn.bei(a + 0.6));
                    let mut t = self.stueck(grund, Eckturm, bahn.bei(a), bahn.bei(a));
                    t.dreh = richtung(u, v);
                    z.stuecke.push(t);
                }
                _ => {}
            }
            stelle = b;
        }
        if zu && schluss < stelle {
            // The first gate reaches back over the start.
        } else {
            mauern(stelle, schluss, &mut z);
        }
        // A gate or a tower with no wall beside it keeps nobody out.
        let n = z.stuecke.len();
        let haengt = |i: usize| {
            let s = &z.stuecke[i];
            let da = |k: usize| z.stuecke.get(k).is_some_and(|x| x.natur || x.art == Mauer && x.nein.is_none());
            let neben = i > 0 && da(i - 1) || da(i + 1) || zu && (i == 0 && da(n - 1) || i + 1 == n && da(0));
            neben || self.bauten.iter().filter_map(|b| b.wehr.as_ref()).any(|w| [w.a, w.b].iter().any(|&p| abstand(p, s.a) < 1.8 || abstand(p, s.b) < 1.8))
        };
        let einsam: Vec<usize> = (0..n).filter(|&i| z.stuecke[i].art != Mauer && z.stuecke[i].nein.is_none() && !z.stuecke[i].natur && !haengt(i)).collect();
        for i in einsam {
            z.stuecke[i].nein = Some(Nein::Belegt);
        }
        let stufe = self.neue_stufe();
        let mut muehe = 0.;
        for s in &z.stuecke {
            if s.nein.is_some() || s.natur {
                z.nein = z.nein.or(s.nein);
                continue;
            }
            let (preis, m) = kosten(s.art, stufe).unwrap();
            preis.iter().for_each(|&(w, n)| z.preis[w] += n);
            muehe += m;
        }
        z.tage = self.bautage(muehe, &z.preis);
        z
    }
    /// Days for a handful of builders who also have other things to do. Whatever is not in store yet
    /// has to be felled and broken first, some three a day for each pair of hands.
    fn bautage(&self, muehe: f32, preis: &Vorrat) -> f32 {
        let bau = (muehe / 2.6 + preis.summe() as f32 * 9.) / (0.42 * TAG);
        let nachschub = |w: Ware, art: Art| {
            let fehlt = (preis[w] as f32 - self.bestand(w) as f32).max(0.);
            let haende: usize = self.bauten.iter().filter(|b| b.art == art).map(|b| self.haende(b.id)).sum();
            fehlt / (3. * haende.max(2) as f32)
        };
        bau.max(nachschub(Ware::Stamm, Holzfaeller)).max(nachschub(Ware::Stein, Steinbruch))
    }
    pub fn neue_stufe(&self) -> u8 {
        self.wehrziel.min(1)
    }
    fn stueck(&self, grund: &[Grund], art: Art, a: Ort, b: Ort) -> Stueck {
        let r = self.pruefe_auf(grund, art, a, b);
        Stueck { art, a, b, ort: mitte(a, b), dreh: richtung(a, b), nein: r.err(), natur: r == Ok(true) }
    }
    /// Can a piece stand here? True if nature or an older wall does its work already.
    pub fn pruefe_wehr(&self, art: Art, a: Ort, b: Ort) -> Result<bool, Nein> {
        self.pruefe_auf(self.baugrund(), art, a, b)
    }
    /// What stands in the way of a wall, field by field.
    fn baugrund(&self) -> &[Grund] {
        self.grund.get_or_init(|| self.grund_neu())
    }
    /// Why no wall can stand on this spot, for the picture.
    pub fn wehrgrund(&self, p: Ort) -> Option<Nein> {
        match self.baugrund()[Land::feld(p)?] {
            Grund::Fremd => Some(Nein::Fremd),
            Grund::Voll => Some(Nein::Belegt),
            _ => None,
        }
    }
    fn grund_neu(&self) -> Vec<Grund> {
        // A wall may stand a few steps over the border: no neighbour minds a wall that faces him.
        let eigen = |p: Ort| self.land.gebiete[self.land.gebiet(p)].eigen;
        // Asking for a territory is dear: only within reach of the border does it take nine questions.
        let feld: Vec<bool> = (0..N * N).map(|f| eigen(Land::ort(f))).collect();
        let fern = nahe(&feld, 11);
        let unser = |f: usize| {
            feld[f]
                || fern[f] && {
                    let p = Land::ort(f);
                    (0..8).any(|k| eigen([p[0] + 8. * (k as f32 * TAU / 8.).sin(), p[1] + 8. * (k as f32 * TAU / 8.).cos()]))
                }
        };
        let mut g: Vec<Grund> = (0..N * N)
            .map(|f| {
                let p = Land::ort(f);
                if !unser(f) {
                    Grund::Fremd
                } else if self.land.sperrt(p, f) {
                    Grund::Wild
                } else {
                    Grund::Frei
                }
            })
            .collect();
        for b in self.bauten.iter().filter(|b| !b.art.wehr() && b.art != Weg) {
            let r = b.mass()[0].hypot(b.mass()[1]) / 2. + 9.;
            let n = r.ceil() as i32;
            let tuer = b.tuer();
            for i in -n..=n {
                for j in -n..=n {
                    let p = [b.ort[0] + i as f32, b.ort[1] + j as f32];
                    let Some(f) = Land::feld(p) else { continue };
                    let p = Land::ort(f);
                    // Nobody walls up a door.
                    if b.drin(p, 0.55) || b.im_fluegel(p, 1.) || self.an_der_kapelle(p, 0.8) || !matches!(b.art, Acker | Weide) && abstand(p, tuer) < 1.3 || b.im_garten(p, 0.4) {
                        g[f] = Grund::Voll;
                    }
                }
            }
        }
        let n = 5;
        for i in -n..=n {
            for j in -n..=n {
                let p = [crate::hof::PLATZ[0] + i as f32, crate::hof::PLATZ[1] + j as f32];
                if let Some(f) = Land::feld(p).filter(|_| i * i + j * j < 22) {
                    g[f] = Grund::Voll;
                }
            }
        }
        g
    }
    fn pruefe_auf(&self, grund: &[Grund], art: Art, a: Ort, b: Ort) -> Result<bool, Nein> {
        if !self.erlaubt(art) {
            return Err(Nein::Gesperrt);
        }
        let m = mitte(a, b);
        if self.ring.gibt_es
            && self.bauten.iter().any(|x| match &x.wehr {
                Some(w) if x.art != Eckturm && !x.abriss => zur_strecke(m, w.a, w.b).0 < 0.9,
                Some(w) => art == Eckturm && abstand(w.a, m) < 3.,
                None => false,
            })
        {
            return Ok(true);
        }
        // No roof hangs over the walk, whichever of the two stood there first.
        // A tower turns with the walls beside it, which are not settled yet.
        let probe = |k: i32| Bau { ort: m, dreh: richtung(a, b) + k as f32 * 0.26, wehr: Some(Wehr { a, b, ..Wehr::neu() }), ..self.leer(art) };
        let proben: Vec<Bau> = (0..if art == Eckturm { 6 } else { 1 }).map(probe).collect();
        let weit = abstand(a, b) / 2. + 13.;
        if self.bauten.iter().any(|x| !x.art.wehr() && x.art != Burg && abstand(x.ort, m) < weit && proben.iter().any(|p| x.dach_zu_nah(p))) {
            return Err(Nein::Belegt);
        }
        let turm = art == Eckturm;
        let quer = if turm { 1.4 } else { 0.6 };
        let l = abstand(a, b).max(1e-3);
        let n = (l / 0.6).ceil().max(1.) as usize;
        let u = if turm { [1., 0.] } else { [(b[0] - a[0]) / l, (b[1] - a[1]) / l] };
        let (mut wild, mut zahl, mut tief, mut hoch) = (0, 0, f32::MAX, f32::MIN);
        for k in 0..=n {
            let o = zwischen(a, b, k as f32 / n as f32);
            for q in [-quer, 0., quer] {
                for l in if turm { &[-1.4, 0., 1.4][..] } else { &[0.][..] } {
                    let p = [o[0] - u[1] * q + u[0] * l, o[1] + u[0] * q + u[1] * l];
                    match Land::feld(p).map(|f| grund[f]) {
                        None | Some(Grund::Fremd) => return Err(Nein::Fremd),
                        Some(Grund::Voll) => return Err(Nein::Belegt),
                        Some(Grund::Wild) => wild += 1,
                        Some(Grund::Frei) => {
                            let y = self.land.y(p);
                            (tief, hoch) = (tief.min(y), hoch.max(y));
                        }
                    }
                    zahl += 1;
                }
            }
        }
        if wild * 100 >= zahl * 88 {
            return Ok(true);
        }
        if art == Tor && wild > 0 {
            return Err(Nein::Wasser);
        }
        if hoch - tief > 5.2 {
            return Err(Nein::Hang);
        }
        Ok(false)
    }
    /// The pointer catches the start, older walls, and the edge of water and rock.
    pub fn rastet(&self, p: Ort, punkte: &[Ort]) -> (Ort, Rast) {
        if punkte.len() >= 3 && abstand(punkte[0], p) < 4.5 {
            return (punkte[0], Rast::Schluss);
        }
        let enden = self.bauten.iter().filter_map(|b| b.wehr.as_ref()).flat_map(|w| [w.a, w.b]).map(|q| (abstand(q, p), q)).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((d, q)) = enden
            && d < 3.2
        {
            return (q, Rast::Wehr);
        }
        let Some(f) = Land::feld(p) else { return (p, Rast::Frei) };
        let wild = |p: Ort| Land::feld(p).is_some_and(|f| self.land.sperrt(p, f));
        if wild(p) {
            // Not far out into the lake: the wall ends at the bank.
            for r in 1..=8 {
                for k in 0..16 {
                    let w = k as f32 * TAU / 16.;
                    let q = [p[0] + r as f32 * 0.7 * w.sin(), p[1] + r as f32 * 0.7 * w.cos()];
                    if !wild(q) {
                        return ([q[0] - 1.1 * w.sin(), q[1] - 1.1 * w.cos()], Rast::Natur);
                    }
                }
            }
            return (p, Rast::Natur);
        }
        let _ = f;
        for r in 1..=6 {
            for k in 0..16 {
                let w = k as f32 * TAU / 16.;
                let q = [p[0] + r as f32 * 0.6 * w.sin(), p[1] + r as f32 * 0.6 * w.cos()];
                if wild(q) {
                    return ([q[0] + 0.9 * w.sin(), q[1] + 0.9 * w.cos()], Rast::Natur);
                }
            }
        }
        (p, Rast::Frei)
    }
    /// Stakes it out. What cannot stand is left out and told.
    pub(crate) fn zug_bauen(&mut self, punkte: &[Ort], zu: bool) -> Result<(), Nein> {
        let z = self.zug(punkte, zu, &self.wege_hinaus());
        if z.versperrt() {
            return Err(z.nein.unwrap_or(Nein::Belegt));
        }
        let mut steht = false;
        for s in z.stuecke.iter().filter(|s| s.nein.is_none() && !s.natur) {
            self.setze_wehr(s.art, s.a, s.b, s.dreh, self.neue_stufe(), false);
            steht = true;
        }
        if self.strassen_an_mauern() {
            self.bruecken_neu();
            self.hauptweg_neu();
        }
        match z.nein {
            Some(_) if steht => Err(Nein::Luecke),
            Some(n) => Err(n),
            None if steht => Ok(()),
            None => Err(Nein::Belegt),
        }
    }
    pub(crate) fn mauer_weg(&mut self) -> Result<(), Nein> {
        let alle: Vec<(u32, bool)> =
            self.bauten.iter().filter(|b| b.wehr.is_some() && !b.abriss).map(|b| (b.id, b.fortschritt < 1. && b.wehr.as_ref().is_some_and(|w| w.steht.is_none()))).collect();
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
        let alle = self.bauten.iter().filter(|b| b.wehr.is_some() && !b.abriss);
        alle.fold((0, 0), |n, b| (n.0 + (b.fortschritt >= 1. && b.stufe >= self.wehrziel.min(hoechste(b.art))) as usize, n.1 + 1))
    }
    /// There is no wall yet to speak of, so a ring can be proposed.
    pub fn ring_fehlt(&self) -> bool {
        !self.ring.zu && self.bauten.iter().filter(|b| b.wehr.is_some() && !b.abriss).count() < 12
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
            x.fortschritt = 1.;
            x.verbaut = x.preis();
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
    /// Puts a gate where a piece of wall stands or is staked out.
    pub(crate) fn tor_setzen(&mut self, ort: Ort) -> Result<(), Nein> {
        let (id, a, b, dreh, stufe) = self.tor_moeglich(ort).ok_or(Nein::Belegt)?;
        let l = abstand(a, b);
        let m = mitte(a, b);
        let (u, v) = (zwischen(a, b, (0.5 - TORWEIT / 2. / l).max(0.)), zwischen(a, b, (0.5 + TORWEIT / 2. / l).min(1.)));
        // The ends stay where the neighbours are.
        let (u, v) = if l < TORWEIT + 1.6 { (a, b) } else { (u, v) };
        self.pruefe_tor(m)?;
        let alt = self.bau(id).unwrap().clone();
        self.bauten_fort(&[id]);
        if u != a {
            self.setze_wehr(Mauer, a, u, dreh, stufe, alt.fortschritt >= 1.);
            self.setze_wehr(Mauer, v, b, dreh, stufe, alt.fortschritt >= 1.);
        }
        self.setze_wehr(Tor, u, v, dreh, stufe.min(1), false);
        Ok(())
    }
    fn pruefe_tor(&self, ort: Ort) -> Result<(), Nein> {
        if !self.erlaubt(Tor) {
            return Err(Nein::Gesperrt);
        }
        if self.bauten.iter().any(|b| b.art == Tor && abstand(b.ort, ort) < 9.) {
            return Err(Nein::Belegt);
        }
        if [-2., 0., 2.].iter().any(|x| [-2., 0., 2.].iter().any(|z| self.land.nass([ort[0] + x, ort[1] + z]) || self.land.im_bach([ort[0] + x, ort[1] + z])))
            || self.land.am_bach(ort, 2.4)
        {
            return Err(Nein::Wasser);
        }
        Ok(())
    }
    /// The piece of wall under the pointer that could become a gate.
    pub fn tor_moeglich(&self, ort: Ort) -> Option<(u32, Ort, Ort, f32, u8)> {
        let nah = |b: &&Bau| b.art == Mauer && !b.abriss && b.wehr.as_ref().is_some_and(|w| w.steht.is_none() && abstand(w.a, w.b) > 3.6 && zur_strecke(ort, w.a, w.b).0 < 3.);
        let b = self.bauten.iter().filter(nah).min_by(|a, b| abstand(a.ort, ort).total_cmp(&abstand(b.ort, ort)))?;
        self.pruefe_tor(b.ort).ok()?;
        let w = b.wehr.as_ref()?;
        Some((b.id, w.a, w.b, b.dreh, b.stufe))
    }

    // Upkeep

    /// Fields that walls take away; `dicht` also counts gates as shut.
    pub(crate) fn waende_mit(&self, dicht: bool) -> Vec<bool> {
        self.waende_auf(self.waende(), dicht)
    }
    fn waende_auf(&self, mut w: Vec<bool>, dicht: bool) -> Vec<bool> {
        if dicht {
            for b in self.bauten.iter().filter(|b| b.haelt()) {
                let x = b.wehr.as_ref().unwrap();
                if b.art == Tor || x.pforte {
                    verbaut(&mut w, Tor, x.a, x.b, b.dreh, true);
                }
            }
        }
        w
    }
    pub(crate) fn wehr_waende(&self, w: &mut [bool]) {
        for b in self.bauten.iter().filter(|b| b.haelt()) {
            let x = b.wehr.as_ref().unwrap();
            verbaut(w, if x.pforte { Tor } else { b.art }, x.a, x.b, b.dreh, false);
        }
    }
    /// After every change of the walls: who is inside, and can everybody still get everywhere?
    /// `haeuser`: the fields that belong to houses and yards.
    pub(crate) fn ring_pruefen(&mut self, haeuser: &[bool]) {
        let war = self.ring.zu;
        let gibt = self.bauten.iter().any(|b| b.wehr.is_some());
        if !gibt {
            self.ring = Ring::default();
            return;
        }
        self.pforten(haeuser);
        let mut w = haeuser.to_vec();
        self.wehr_waende(&mut w);
        let w = self.waende_auf(w, true);
        let (innen, dicht) = self.haelt_dicht(&w);
        // The village has grown over the end of the road: whoever comes to us comes from farther out now.
        if let Ok(Some(p)) = dicht {
            self.einfahrt = Some(p);
        }
        let mut r = Ring { zu: dicht.is_ok(), innen, gibt_es: true, ..Ring::default() };
        let stuecke: Vec<(u32, Ort, Ort)> = self.bauten.iter().filter_map(|b| b.wehr.as_ref().filter(|_| b.art != Eckturm).map(|w| (b.id, w.a, w.b))).collect();
        for (i, a, b) in &stuecke {
            let n = stuecke.iter().filter(|(j, c, d)| i != j && [(a, c), (a, d), (b, c), (b, d)].iter().any(|(p, q)| abstand(**p, **q) < 0.2)).map(|x| x.0).collect();
            r.nachbarn.insert(*i, n);
        }
        // A ladder beside each gate, where a wall goes on.
        for t in self.bauten.iter().filter(|b| b.art == Tor && b.gangbar()) {
            let tw = t.wehr.as_ref().unwrap();
            let gut = r.nachbarn[&t.id]
                .iter()
                .filter_map(|&i| self.bau(i))
                .filter(|m| m.art == Mauer && m.gangbar() && !m.wehr.as_ref().unwrap().pforte && (m.stufe > 0) == (t.stufe > 0));
            let mut gut: Vec<_> = gut.filter(|m| abstand(m.wehr.as_ref().unwrap().a, m.wehr.as_ref().unwrap().b) > 2.6).collect();
            gut.sort_by_key(|m| (m.id ^ t.id) % 7);
            if let Some(m) = gut.first() {
                // Foot and head lie in the frame of the wall it leans on, near the gate.
                let mw = m.wehr.as_ref().unwrap();
                let l = abstand(mw.a, mw.b);
                let vorn = abstand(mw.a, tw.a).min(abstand(mw.a, tw.b)) < 0.2;
                let x = (l / 2. - 1.45) * if vorn { -1. } else { 1. };
                r.aufgaenge.push(Aufgang { tor: t.id, mauer: m.id, fuss: m.welt([x, -2.55]), oben: m.welt([x, GANG_Z - 0.35]) });
            }
        }
        r.tore = std::mem::take(&mut self.ring.tore);
        self.ring = r;
        if self.ring.zu && !war && !self.geschichte.ring {
            self.geschichte.ring = true;
            let stufe = self.wehrstufe();
            let ort = self.bauten.iter().find(|b| b.art == Tor).map_or(self.bauten[0].tuer(), |b| b.ort);
            self.melde(Was::Ring(stufe), ort);
        }
    }
    /// Who is inside these walls, and whether they keep the valley out. If the end of the road lies inside as well, the
    /// place farther out where strangers come from then: on along the road, a good way past the wall.
    fn haelt_dicht(&self, w: &[bool]) -> (Vec<bool>, Result<Option<Ort>, ()>) {
        let burg = self.bauten[0].tuer();
        let (innen, dabei) = self.karte.erreicht(w, burg, self.eingang());
        if !dabei {
            return (innen, Ok(None));
        }
        let (b, e) = (self.bauten[0].ort, self.eingang_roh());
        let l = abstand(b, e).max(1.);
        let weiter = (0..200).map(|k| k as f32).map(|k| [e[0] + (e[0] - b[0]) / l * k, e[1] + (e[1] - b[1]) / l * k]);
        let draussen = |p: &Ort| Land::feld(*p).is_some_and(|f| !innen[f] && !w[f] && self.karte.kosten[f] > 0);
        let vorn: Vec<Ort> = weiter.filter(draussen).collect();
        let Some(&p) = vorn.get(14).or(vorn.last()) else { return (innen, Err(())) };
        // Not some corner behind a hedge: the valley itself lies out there, and a gate leads to it.
        let aussen = self.karte.erreicht(w, p, p).0.iter().filter(|x| **x).count();
        (innen, if aussen < 4000 { Err(()) } else { Ok(Some(p)) })
    }
    /// Walls from before the plan kept clear of the end of the road: strangers came out of the grass inside, and the
    /// ring never counted as shut. The wall stays, they come from farther out.
    pub(crate) fn alte_einfahrt(&mut self) {
        if !self.ring.gibt_es || self.ring.zu {
            return;
        }
        let Ok(Some(p)) = self.haelt_dicht(&self.waende_mit(true)).1 else { return };
        self.einfahrt = Some(p);
        // Nobody blows a trumpet for a wall that has stood for years.
        self.geschichte.ring = true;
        self.nach_dem_laden();
    }
    /// Whoever walks half round the village to his trees gets a little door in the morning.
    pub(crate) fn arbeitspforte(&mut self) {
        let pforten = self.bauten.iter().filter(|b| b.wehr.as_ref().is_some_and(|w| w.pforte)).count();
        if !self.ring.zu || pforten >= 4 || self.bauten.iter().any(|b| b.wehr.is_some() && !b.haelt()) {
            return;
        }
        let mut wege: Vec<(Ort, Ort)> = vec![];
        for b in self.bauten.iter().filter(|b| b.fertig() && !b.art.wehr()) {
            match b.art {
                Forsthuette | Holzfaeller => {
                    let mut nah: Vec<Ort> = self
                        .land
                        .baeume
                        .iter()
                        .filter(|x| x.reif() && abstand(x.ort, b.ort) < crate::bauen::REVIER && self.land.gebiete[self.land.gebiet(x.ort)].eigen)
                        .map(|x| x.ort)
                        .collect();
                    nah.sort_by(|p, q| abstand(*p, b.ort).total_cmp(&abstand(*q, b.ort)));
                    wege.extend(nah.into_iter().step_by(2).take(4).map(|z| (b.tuer(), z)));
                }
                Fischer | Uferhaus | Steinbruch | Berghuette | Bauernhof | Muehle | Stollen | Weide => {
                    let ziel = self
                        .bauten
                        .iter()
                        .filter(|x| matches!(x.art, Lager | Burg) && x.fertig())
                        .map(|x| x.tuer())
                        .min_by(|p, q| abstand(*p, b.ort).total_cmp(&abstand(*q, b.ort)));
                    wege.extend(ziel.map(|z| (b.tuer(), z)));
                }
                _ => {}
            }
        }
        let tore: Vec<Ort> = self.bauten.iter().filter(|b| b.art == Tor || b.wehr.as_ref().is_some_and(|w| w.pforte)).map(|b| b.ort).collect();
        let kann: Vec<&Bau> =
            self.bauten.iter().filter(|b| b.art == Mauer && tore.iter().all(|t| abstand(*t, b.ort) > 20.) && b.wehr.as_ref().is_some_and(|w| abstand(w.a, w.b) > 3.2)).collect();
        let kann: Vec<&Bau> = kann.into_iter().filter(|b| [2.5, -2.5].iter().all(|z| self.karte.frei(b.welt([0., *z])))).collect();
        let wert = kann.iter().map(|b| (b.id, 0.)).collect();
        self.pfortenwahl = Some((wege, wert));
    }
    /// One of the ways with every step, and after the last the wall that saves the most gets its postern.
    pub(crate) fn pforte_waehlen(&mut self) {
        let Some((mut wege, mut wert)) = self.pfortenwahl.take() else { return };
        if let Some((von, nach)) = wege.pop() {
            if let Some(p) = self.karte.suche(von, nach) {
                let um = p.windows(2).map(|q| abstand(q[0], q[1])).sum::<f32>() - 1.25 * abstand(von, nach);
                for (id, x) in wert.iter_mut().filter(|_| um >= 12.) {
                    if let Some(b) = self.bau(*id) {
                        *x += (um - 2.5 * zur_strecke(b.ort, von, nach).0).max(0.);
                    }
                }
            }
            self.pfortenwahl = Some((wege, wert));
            return;
        }
        let Some((id, _)) = wert.into_iter().filter(|x| x.1 > 12.).max_by(|a, b| a.1.total_cmp(&b.1)) else { return };
        // The piece may be gone by now, or somebody has begun to take it down.
        let Some(w) = self.bau_mut(id).filter(|b| b.haelt() && !b.abriss).and_then(|b| b.wehr.as_mut()) else { return };
        (w.pforte, w.arbeit) = (true, true);
        self.hof_geaendert();
    }
    /// A wall that would lock somebody in or out gets a little door.
    fn pforten(&mut self, haeuser: &[bool]) {
        let vorher: Vec<u32> = self.bauten.iter().filter(|b| b.wehr.as_ref().is_some_and(|w| w.pforte)).map(|b| b.id).collect();
        for b in &mut self.bauten {
            if let Some(w) = &mut b.wehr {
                w.pforte = w.arbeit;
            }
        }
        let ziele: Vec<Ort> = std::iter::once(self.eingang_roh())
            .chain(self.bauten.iter().filter(|b| !b.art.wehr() && b.art != Weg && !b.an.is_some_and(|_| b.art == Fischer)).map(|b| b.tuer()))
            .collect();
        let waende = |s: &Self| {
            let mut w = haeuser.to_vec();
            s.wehr_waende(&mut w);
            w
        };
        let ohne = self.karte.erreicht(haeuser, self.bauten[0].tuer(), ziele[0]).0;
        let mut neu = !vorher.is_empty();
        for _ in 0..8 {
            let w = waende(self);
            let innen = self.karte.erreicht(&w, self.bauten[0].tuer(), ziele[0]).0;
            let abseits = ziele.iter().filter_map(|&z| self.karte.nah_in(&ohne, z)).find(|&f| !innen[f] && !w[f]);
            let Some(f) = abseits else { break };
            let dort = self.karte.erreicht(&w, Land::ort(f), ziele[0]).0;
            // The piece with us on one side and them on the other, an old door first.
            let seite = |b: &Bau, s: f32, feld: &[bool]| (2..5).any(|r| Land::feld(b.welt([0., s * r as f32 * 0.6])).is_some_and(|f| feld[f]));
            let gut = |b: &&Bau| b.art == Mauer && b.haelt() && !b.wehr.as_ref().unwrap().pforte;
            let trennt = |b: &&Bau| gut(b) && (seite(b, 1., &innen) && seite(b, -1., &dort) || seite(b, -1., &innen) && seite(b, 1., &dort));
            let rand = |b: &&Bau| gut(b) && (seite(b, 1., &dort) || seite(b, -1., &dort));
            let wert = |b: &&Bau| (!vorher.contains(&b.id), (abstand(b.ort, Land::ort(f)) * 10.) as u32);
            let id = self.bauten.iter().filter(trennt).min_by_key(wert).or_else(|| self.bauten.iter().filter(rand).min_by_key(wert)).map(|b| b.id);
            let Some(id) = id else { break };
            self.bau_mut(id).unwrap().wehr.as_mut().unwrap().pforte = true;
            neu = true;
        }
        if neu {
            let mut alt = std::mem::take(&mut self.karte);
            alt.beet = self.beete();
            self.karte = crate::weg::Karte::neu(&self.land, &waende(self), alt);
            self.karte.sperre();
        }
    }
    pub fn drinnen(&self, p: Ort) -> bool {
        self.ring.zu && Land::feld(p).is_some_and(|f| self.ring.innen[f])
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
        if ziel <= self.wehrziel || self.rang < [Rang::Weiler, Rang::Dorf, Rang::Marktflecken][ziel as usize] || ziel == 1 && !self.erlaubt(Steinbruch) {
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
        alt && neu.all(|b| b.wehr.as_ref().is_some_and(|w| w.steht.is_some()) && b.verbaut.summe() == 0 && b.fortschritt <= 0.)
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
            (b.stufe, b.fortschritt) = (alt, 1.);
            b.verbaut = b.preis();
            let (tuer, rest) = (b.tuer(), std::mem::take(&mut b.lager));
            for (w, n) in rest.paare() {
                self.lege_hin(tuer, w, n);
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
        let laufen = self.bauten.iter().filter(|b| b.wehr.is_some() && b.fortschritt < 1. && !b.abriss).count();
        if laufen >= 3 {
            return;
        }
        let ziel = self.wehrziel;
        let Some(von) = self.bauten.iter().find(|b| b.art == Tor).or(self.bauten.iter().find(|b| b.wehr.is_some())).map(|b| b.ort) else { return };
        let reif = |b: &&Bau| b.stufe < ziel.min(hoechste(b.art)) && b.wehr.as_ref().is_some_and(|w| w.steht.is_none() && w.schaden < 0.1) && b.fortschritt >= 1. && !b.abriss;
        let wert = |b: &&Bau| (b.stufe, (abstand(b.ort, von) * 10.) as u32);
        let Some((id, art, stufe)) = self.bauten.iter().filter(reif).min_by_key(wert).map(|b| (b.id, b.art, b.stufe + 1)) else { return };
        // Not a stone in sight: then the scaffold stays at home.
        if !kosten(art, stufe).unwrap().0.iter().all(|&(w, n)| self.bestand(w) >= n as u32) {
            return;
        }
        let b = self.bau_mut(id).unwrap();
        let alt = b.stufe;
        b.stufe = stufe;
        b.fortschritt = 0.;
        b.verbaut = Vorrat::default();
        b.wehr.as_mut().unwrap().steht = Some(alt);
        self.hof_geaendert();
    }
    /// The last blow of the hammer on a piece.
    pub(crate) fn wehr_fertig(&mut self, id: u32) {
        let erstes = self.bauten.iter().filter(|b| b.art == Tor && b.fortschritt >= 1.).count() == 1;
        let Some(b) = self.bau_mut(id) else { return };
        let (art, tuer) = (b.art, b.tuer());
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
        let offen: u32 = self.bauten.iter().filter(|b| b.wehr.is_some() && b.fortschritt < 1. && !b.abriss).map(|b| b.fehlt(w) as u32).sum();
        let spaeter: u32 = self
            .bauten
            .iter()
            .filter(|b| b.wehr.is_some() && b.fortschritt >= 1. && b.stufe < self.wehrziel.min(hoechste(b.art)))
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
    /// Gates open and shut by themselves, and for whoever knocks.
    pub(crate) fn tore_schritt(&mut self, dt: f32) {
        self.ring.tore.clear();
        if !self.ring.gibt_es {
            return;
        }
        let h = self.stunde();
        let alarm = self.alarm();
        // With an army on the meadow nobody leaves the door open. Whoever knocks gets in.
        let offen = (5.4..20.8).contains(&h) && !alarm && !self.banden.iter().any(|b| b.wartet);
        for i in 0..self.bauten.len() {
            let b = &self.bauten[i];
            if b.art != Tor || !b.haelt() {
                if b.art == Tor && b.wehr.as_ref().is_some_and(|w| w.offen < 1.) {
                    self.bauten[i].wehr.as_mut().unwrap().offen = 1.;
                }
                continue;
            }
            let ist = b.wehr.as_ref().unwrap().offen;
            let mut soll = if offen { 1. } else { 0. };
            if !offen {
                let (s, c) = b.dreh.sin_cos();
                let t = Torzu { ort: b.ort, sin: s, cos: c };
                // The field right behind the leaves belongs to nobody: ask three steps further in.
                let innen = if self.drinnen(b.welt([0., 3.])) { 1. } else { -1. };
                for m in &self.leute {
                    if (m.ort[0] - b.ort[0]).abs() > 3. || (m.ort[1] - b.ort[1]).abs() > 3. || m.drin.is_some() || m.tot.is_some() || m.hoch > 0. {
                        continue;
                    }
                    let [x, z] = t.lokal(m.ort);
                    if x.abs() > 2.1 || z.abs() > 1.9 {
                        continue;
                    }
                    let fremd = matches!(m.rolle, Rolle::Raeuber(_)) && z * innen <= 0.;
                    // With a cart or an ox one cannot get to the wood: the watch sees who waits.
                    let klopft = (m.haltung == Haltung::Klopfen || m.fuhre != Fuhre::Hand && m.haltung == Haltung::Stehen) && m.seit > if alarm { 0.8 } else { 2.2 } && !fremd;
                    // Nobody gets a leaf in the back.
                    let mitten = ist > 0.02 && z.abs() < 0.9 && x.abs() < 1.5 && !fremd;
                    if klopft || mitten || ist > 0.2 && !fremd && m.tempo > 0. {
                        soll = f32::max(soll, 0.5);
                    }
                }
            }
            let w = self.bauten[i].wehr.as_mut().unwrap();
            w.offen += (soll - w.offen).clamp(-dt / if alarm { 2.6 } else { 5. }, dt / 2.2);
            if w.offen < SPALT {
                let b = &self.bauten[i];
                let (sin, cos) = b.dreh.sin_cos();
                self.ring.tore.push(Torzu { ort: b.ort, sin, cos });
            }
        }
    }

    // On top

    /// The boards under somebody's feet up there.
    pub fn gang_y(&self, p: Ort) -> f32 {
        if let Some((_, y)) = self.festleiter(p) {
            return y;
        }
        if let Some((y, _)) = self.laube(p) {
            return y;
        }
        let boden = self.land.y(p);
        let nah = self.bauten.iter().filter(|b| b.art != Eckturm).filter_map(|b| b.wehr.as_ref().map(|w| (zur_strecke(p, w.a, w.b), b, w))).min_by(|a, b| a.0.0.total_cmp(&b.0.0));
        let Some(((d, t), b, w)) = nah else { return boden };
        if d > 3.2 {
            return boden;
        }
        let grund = self.land.y(w.a) * (1. - t) + self.land.y(w.b) * t;
        let g = GANG[b.steht_als().min(2) as usize];
        // Steps on both sides of a wooden gate.
        let steigt = if b.art == Tor && b.steht_als() == 0 { ((abstand(w.a, w.b) / 2. - (t - 0.5).abs() * abstand(w.a, w.b)) / 0.95).clamp(0., 1.) * (BRUECKE - g) } else { 0. };
        grund + g + steigt
    }
    /// Behind stone, in a tower or the room over a gate.
    pub fn verborgen(&self, m: &Mensch) -> bool {
        m.hoch > 0.9
            && self.bauten.iter().any(|b| match b.art {
                Eckturm => b.steht_als() > 0 && b.haelt() && abstand(b.ort, m.ort) < 1.75,
                Tor => b.steht_als() > 0 && b.haelt() && b.drin(m.ort, 0.1),
                _ => false,
            })
    }
    /// The point on the boards at a joint.
    fn eckpunkt(&self, p: Ort) -> Ort {
        let mut n = [0f32; 2];
        for b in self.bauten.iter().filter(|b| b.art != Eckturm && b.ende(p)) {
            let (s, c) = b.dreh.sin_cos();
            n = [n[0] + s, n[1] + c];
        }
        let l = n[0].hypot(n[1]).max(0.2);
        // Two pieces at an angle: the boards meet a little further in.
        let weit = GANG_Z / (l / 2.).clamp(0.6, 1.);
        [p[0] + n[0] / l * weit, p[1] + n[1] / l * weit]
    }
    /// Over the boards from one piece to another: the corners on the way.
    pub(crate) fn gang(&self, von: u32, nach: u32) -> Option<Vec<Ort>> {
        let stein = self.bau(von)?.stufe > 0;
        let geht = |id: u32| self.bau(id).is_some_and(|b| b.gangbar() && (b.stufe > 0) == stein);
        let mut her: HashMap<u32, u32> = HashMap::from([(von, von)]);
        let mut offen = VecDeque::from([von]);
        while let Some(i) = offen.pop_front() {
            if i == nach {
                break;
            }
            for &j in self.ring.nachbarn.get(&i).into_iter().flatten() {
                if !her.contains_key(&j) && geht(j) {
                    her.insert(j, i);
                    offen.push_back(j);
                }
            }
        }
        let mut k = nach;
        let mut kette = vec![k];
        while k != von {
            k = *her.get(&k)?;
            kette.push(k);
        }
        kette.reverse();
        let ecke = |i: u32, j: u32| {
            let (a, b) = (self.bau(i)?.wehr.as_ref()?, self.bau(j)?);
            Some(if b.ende(a.a) { a.a } else { a.b })
        };
        kette.windows(2).map(|p| ecke(p[0], p[1]).map(|e| self.eckpunkt(e))).collect()
    }
    /// Pieces one can reach on top from this one, and how many joints away.
    pub(crate) fn gangweite(&self, von: u32) -> Vec<(u32, usize)> {
        let Some(b) = self.bau(von) else { return vec![] };
        let stein = b.stufe > 0;
        let mut aus = vec![(von, 0)];
        let mut k = 0;
        while k < aus.len() {
            let (i, n) = aus[k];
            k += 1;
            for &j in self.ring.nachbarn.get(&i).into_iter().flatten() {
                if aus.iter().all(|x| x.0 != j) && self.bau(j).is_some_and(|b| b.gangbar() && (b.stufe > 0) == stein) {
                    aus.push((j, n + 1));
                }
            }
        }
        aus
    }
    /// The piece somebody stands on.
    pub(crate) fn unter_fuss(&self, p: Ort) -> Option<u32> {
        let auf = |b: &&Bau| b.art != Eckturm && b.gangbar();
        self.bauten
            .iter()
            .filter(auf)
            .filter_map(|b| b.wehr.as_ref().map(|w| (zur_strecke(p, w.a, w.b).0, b.id)))
            .filter(|x| x.0 < 2.)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|x| x.1)
    }
    /// Off the ladder one steps onto the middle of the boards.
    pub(crate) fn vom_gelaender(&self, a: &Aufgang) -> Ort {
        let Some(m) = self.bau(a.mauer) else { return a.oben };
        let (s, c) = m.dreh.sin_cos();
        m.welt([(a.oben[0] - m.ort[0]) * c - (a.oben[1] - m.ort[1]) * s, GANG_Z])
    }
    /// Climbing down: along the boards to the nearest ladder and down it.
    pub(crate) fn hinab(&self, ort: Ort) -> Option<Vec<crate::leute::Tun>> {
        use crate::leute::Tun;
        if let Some((fuss, _)) = self.festleiter(ort) {
            return Some(vec![Tun::Steig(fuss, false)]);
        }
        let hier = self.unter_fuss(ort)?;
        let weg = |a: &Aufgang| self.gang(hier, a.mauer).map(|w| (w.len(), w));
        let (a, (_, w)) = self.ring.aufgaenge.iter().filter_map(|a| weg(a).map(|w| (a, w))).min_by_key(|x| x.1.0)?;
        let mut p: Vec<Tun> = w.into_iter().map(Tun::Gang).collect();
        p.push(Tun::Gang(a.oben));
        p.push(Tun::Steig(a.fuss, false));
        Some(p)
    }
    // Fight

    /// Somebody batters it.
    pub(crate) fn beschaedigen(&mut self, id: u32, n: f32) -> bool {
        let Some(b) = self.bau_mut(id) else { return true };
        let (art, ort) = (b.art, b.ort);
        let Some(w) = &mut b.wehr else { return true };
        if w.bruch {
            return true;
        }
        w.schaden = (w.schaden + n).min(1.);
        if w.schaden >= 1. {
            (w.bruch, w.offen) = (true, 1.);
            self.hof_geaendert();
            self.melde(Was::Bruch(art), ort);
            return true;
        }
        false
    }
    /// A map on which gates are walls: that is how robbers see it.
    pub(crate) fn raeuberkarte(&self) -> Option<Arc<Karte>> {
        if !self.bauten.iter().any(|b| b.art == Tor && b.haelt()) {
            return None;
        }
        let neu = || Arc::new(self.karte.ohne(&self.waende_mit(true)));
        let (wie, k) = self.raub.get_or_init(|| (self.waende_wie(), neu()));
        Some(if *wie == self.waende_wie() { k.clone() } else { neu() })
    }
    /// A number for everything the walls on the map follow from.
    pub(crate) fn waende_wie(&self) -> u64 {
        // Good enough for telling apart, and quick.
        struct Mische(u64);
        impl Hasher for Mische {
            fn write(&mut self, b: &[u8]) {
                b.iter().for_each(|&b| self.write_u64(b as u64));
            }
            fn write_u8(&mut self, x: u8) {
                self.write_u64(x as u64);
            }
            fn write_u32(&mut self, x: u32) {
                self.write_u64(x as u64);
            }
            fn write_u64(&mut self, x: u64) {
                self.0 = (self.0 ^ x).wrapping_mul(0x9e37_79b9_7f4a_7c15);
                self.0 ^= self.0 >> 29;
            }
            fn write_usize(&mut self, x: usize) {
                self.write_u64(x as u64);
            }
            fn finish(&self) -> u64 {
                self.0
            }
        }
        let mut h = Mische(1);
        let bits = |o: Ort| o.map(f32::to_bits);
        (self.karte.stand, self.land.gestalt, self.land.belegt, self.bauten.len()).hash(&mut h);
        for b in &self.bauten {
            (b.id, b.art, bits(b.ort), b.dreh.to_bits(), b.saat, b.stufe, b.abriss, b.fortschritt >= 1., b.fortschritt > 0.07, b.zug.len()).hash(&mut h);
            if let Some(w) = &b.wehr {
                (bits(w.a), bits(w.b), w.pforte, w.bruch, w.steht).hash(&mut h);
            }
        }
        for (o, w, m) in &self.gestelle {
            (bits(*o), w.to_bits(), bits(*m)).hash(&mut h);
        }
        h.finish()
    }
}
impl Wehr {
    pub fn neu() -> Self {
        Self { a: [0.; 2], b: [0.; 2], schaden: 0., bruch: false, offen: 1., steht: None, pforte: false, arbeit: false }
    }
}
/// Fields under a piece. A gate leaves its passage free unless it is shut.
/// Is one of these fields no further off than `r` fields either way?
fn nahe(felder: &[bool], r: usize) -> Vec<bool> {
    let mut quer = vec![false; N * N];
    for f in (0..N * N).filter(|&f| felder[f]) {
        let (x, y) = (f % N, f / N);
        quer[y * N + x.saturating_sub(r)..=y * N + (x + r).min(N - 1)].fill(true);
    }
    let mut aus = vec![false; N * N];
    for y in 0..N {
        for z in y.saturating_sub(r)..=(y + r).min(N - 1) {
            for x in 0..N {
                aus[y * N + x] |= quer[z * N + x];
            }
        }
    }
    aus
}
fn verbaut(felder: &mut [bool], art: Art, a: Ort, b: Ort, dreh: f32, dicht: bool) {
    let (m, l) = (mitte(a, b), abstand(a, b));
    match art {
        Eckturm => wand(felder, m, dreh, [2.9, 2.9], 0.15),
        Tor if !dicht => {
            let (s, c) = dreh.sin_cos();
            let weit = (l / 2. + 0.4 - DURCH).max(0.6);
            for q in [-1., 1.] {
                let x = q * (DURCH + weit / 2.);
                wand(felder, [m[0] + x * c, m[1] - x * s], dreh, [weit - 0.3, 1.2], 0.15);
            }
        }
        _ => wand(felder, m, dreh, [l + 0.4, 1.2], 0.15),
    }
}

// The proposal

const STRAHLEN: usize = 72;
impl Welt {
    /// The houses that belong inside: whatever stands close together around the castle.
    fn kern(&self, nah: f32) -> Vec<&Bau> {
        let draussen = |a: Art| {
            matches!(a, Acker | Weide | Steinbruch | Stollen | Berghuette | Forsthuette | Holzfaeller | Saege | Foerster | Vorposten | Weg | Fischer | Uferhaus | Salzerei)
                || a.wehr()
                || a.burgteil()
        };
        let alle: Vec<&Bau> = self.bauten.iter().filter(|b| !draussen(b.art) && !b.abriss && self.land.gebiete[self.land.gebiet(b.ort)].eigen).collect();
        let mut drin = vec![0usize];
        let mut k = 0;
        while k < drin.len() {
            let b = alle[drin[k]];
            let weit = nah + if b.art == Burg { 12. } else { 0. };
            for (i, x) in alle.iter().enumerate() {
                if !drin.contains(&i) && abstand(x.ort, b.ort) < weit {
                    drin.push(i);
                }
            }
            k += 1;
        }
        drin.into_iter().map(|i| alle[i]).collect()
    }
    /// A sensible ring round the village: the corners, still to be moved.
    pub fn ring_vorschlag(&self) -> Option<Vec<Ort>> {
        if !self.erlaubt(Mauer) {
            return None;
        }
        // Under the rock there is often room for a single quarry: a ring that took it would leave the village without a stone, and so without a mill.
        let mut w = self.clone();
        w.grund = Default::default();
        w.offen = crate::wunsch::REIHE.len() - 1;
        w.bauten.iter_mut().filter(|b| b.art == Berghuette).for_each(|b| b.fortschritt = 1.);
        if !w.bauten.iter().any(|b| b.art == Steinbruch)
            && let Some(&(ort, dreh)) = w.anbauplaetze(Steinbruch).first()
        {
            w.bauten.push(Bau { id: u32::MAX, ort, dreh, fortschritt: 1., ..w.leer(Steinbruch) });
        }
        w.ring_vorschlagen()
    }
    fn ring_vorschlagen(&self) -> Option<Vec<Ort>> {
        let dorn = self.dornen();
        let grund = self.baugrund();
        // A close ring round the middle or a wide one round everything: whatever is worth its length.
        let mut wahl: Vec<(f32, Vec<Ort>, bool, Vec<u32>)> = vec![];
        let mut geschlossen = false;
        // Gates where people walk shift the pieces between them: only with them in place one sees whether it closes.
        let wege = self.wege_hinaus();
        // In a tight spot more houses stay outside, but only if nothing else closes.
        for (rund, wohin) in [(11.5, &[][..]), (20., &wege[..])] {
            if geschlossen {
                break;
            }
            let mut zahl = 0;
            for (nah, kapelle) in [15.5, 18., 21., 25.].into_iter().flat_map(|n| [(n, true), (n, false)]) {
                let mut kern = self.kern(nah);
                if kern.len() < zahl || kapelle && kern.len() == zahl || !kapelle && self.kapelle.is_none() {
                    continue;
                }
                zahl = kern.len();
                // Whoever lives right on the border or among the fields stays outside, if that saves the ring.
                let (mut dorn, mut versucht) = (dorn.clone(), 0);
                for _ in 0..9 {
                    let Some((w, p, neins)) = self.ring_um(&kern, &dorn, grund, kapelle, wohin) else { break };
                    // A ring with a hole is no ring, nor is one round the end of the road: only if there is no other.
                    let zu = neins.is_empty() && {
                        let z = self.zug_mit(&p, true, &wege, false);
                        z.zu && z.stuecke.iter().all(|s| s.nein.is_none())
                    };
                    geschlossen |= zu;
                    wahl.push((w - kern.len() as f32 * 13. + if zu { 0. } else { 1500. }, p, kapelle, kern.iter().map(|b| b.id).collect()));
                    let vorher = kern.len();
                    kern.retain(|b| b.art == Burg || neins.iter().all(|n| abstand(*n, b.ort) > rund));
                    if neins.is_empty() {
                        break;
                    }
                    if kern.len() == vorher {
                        // Nobody to leave outside: the line itself keeps away from where it was refused, a few times.
                        versucht += 1;
                        if versucht > 4 {
                            break;
                        }
                        for n in &neins {
                            for (i, j) in (-5..=5).flat_map(|i| (-5..=5).map(move |j| (i, j))).filter(|(i, j)| i * i + j * j < 26) {
                                if let Some(f) = Land::feld([n[0] + i as f32, n[1] + j as f32]) {
                                    dorn[f] += 900.;
                                }
                            }
                        }
                    }
                }
            }
        }
        // The chapel belongs to the village, but no ring stays open, leaves a house outside or goes a long way round for its sake.
        let beste = |v: &mut dyn Iterator<Item = &(f32, Vec<Ort>, bool, Vec<u32>)>| v.min_by(|a, b| a.0.total_cmp(&b.0)).cloned();
        let ohne = beste(&mut wahl.iter().filter(|x| !x.2 || self.kapelle.is_none()))?;
        let mit = beste(&mut wahl.iter().filter(|x| x.2 && x.0 < ohne.0 + 60. && ohne.3.iter().all(|b| x.3.contains(b))));
        Some(mit.unwrap_or(ohne).1)
    }
    /// What a wall on each field would cost us.
    fn dornen(&self) -> Vec<f32> {
        let mut dorn = vec![0f32; N * N];
        for f in 0..N * N {
            let p = Land::ort(f);
            if self.baugrund()[f] == Grund::Fremd {
                dorn[f] = 4000.;
            } else if self.land.nass(p) || self.land.fels[f] {
                dorn[f] = 1.5;
            } else {
                dorn[f] = self.land.steil(p) * 6.;
            }
        }
        let nah: Vec<&Bau> = self.bauten.iter().filter(|b| !b.art.wehr() && b.art != Weg).collect();
        for b in &nah {
            let r = b.mass()[0].hypot(b.mass()[1]) / 2. + 9.;
            let n = r.ceil() as i32;
            for i in -n..=n {
                for j in -n..=n {
                    let p = [b.ort[0] + i as f32, b.ort[1] + j as f32];
                    let Some(f) = Land::feld(p) else { continue };
                    let dach = b.art.traufe().map_or(0., |t| t.into_iter().fold(0., f32::max));
                    if b.drin(p, 2.2 + 0.5 * dach) || b.im_garten(p, 1.6) || b.im_fluegel(p, 1.5) {
                        dorn[f] = dorn[f].max(if matches!(b.art, Acker | Weide) { 1200. } else { 2400. });
                    }
                }
            }
        }
        for t in self.land.baeume.iter().filter(|t| t.gefaellt.is_none()) {
            if let Some(f) = Land::feld(t.ort) {
                dorn[f] += 1.6;
            }
        }
        dorn
    }
    fn ring_um(&self, kern: &[&Bau], dorn: &[f32], grund: &[Grund], kapelle: bool, wege: &[Vec<Ort>]) -> Option<(f32, Vec<Ort>, Vec<Ort>)> {
        let mut ecken: Vec<Ort> = vec![];
        for b in kern {
            let [x, z] = b.mass().map(|m| m / 2. + if b.art == Burg { 3.5 } else { 5. });
            for i in -1..=1 {
                for j in -1..=1 {
                    ecken.push(b.welt([x * i as f32, z * j as f32]));
                }
            }
            ecken.push(b.welt([0., z + 3.]));
        }
        if let Some((o, _)) = self.kapelle.filter(|_| kapelle) {
            ecken.extend([[5., 0.], [-5., 0.], [0., 5.], [0., -5.]].map(|d| [o[0] + d[0], o[1] + d[1]]));
        }
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for e in &ecken {
            for k in 0..2 {
                lo[k] = lo[k].min(e[k]);
                hi[k] = hi[k].max(e[k]);
            }
        }
        let m = mitte(lo, hi);
        const STUFEN: usize = 56;
        let winkel = |k: usize| k as f32 * TAU / STRAHLEN as f32;
        let mut innen = [14f32; STRAHLEN];
        for e in &ecken {
            let (d, w) = (abstand(*e, m), (e[0] - m[0]).atan2(e[1] - m[1]));
            for (k, r) in innen.iter_mut().enumerate() {
                let q = (w - winkel(k) + PI).rem_euclid(TAU) - PI;
                // A corner pushes its neighbours out as well, or the wall would cut it off.
                if q.abs() < 0.5 {
                    *r = r.max(d * q.cos() - 0.6 * (d * q.sin().abs() - 4.).max(0.));
                }
            }
        }
        // Whoever comes into the valley comes from outside: the wall stays on this side of the road's end.
        let e = self.eingang_roh();
        let e = [e[0] - m[0], e[1] - m[1]];
        let halt: Vec<f32> = (0..STRAHLEN)
            .map(|k| {
                let (s, c) = winkel(k).sin_cos();
                let (laengs, quer) = (e[0] * s + e[1] * c, e[0] * c - e[1] * s);
                if laengs > 0. && quer.abs() < 12. { laengs - 8. } else { f32::MAX }
            })
            .collect();
        innen.iter_mut().zip(&halt).for_each(|(r, h)| *r = r.min(*h));
        let r_bei = |k: usize, j: usize| (innen[k] - 14. + j as f32 * 1.1).max(8.);
        let mut kosten = vec![[0f32; STUFEN]; STRAHLEN];
        for (k, zeile) in kosten.iter_mut().enumerate() {
            for (j, x) in zeile.iter_mut().enumerate() {
                let r = r_bei(k, j);
                let (s, c) = winkel(k).sin_cos();
                let mut sum = 0f32;
                for d in [-0.7, 0., 0.7] {
                    for t in [-1.8f32, 0., 1.8] {
                        let p = [m[0] + s * (r + d) + c * t, m[1] + c * (r + d) - s * t];
                        sum += Land::feld(p).map_or(4000., |f| dorn[f]) / 9.;
                    }
                }
                *x = sum + if r > halt[k] { 4000. } else { 0. } + if r < innen[k] { (innen[k] - r) * 1.6 } else { (r - innen[k]) * 0.6 };
            }
        }
        // The best closed line: dynamic programming, once for every radius it could start at.
        let sprung = |k: usize, i: usize, j: usize| {
            let (a, b) = (r_bei(k, i), r_bei((k + 1) % STRAHLEN, j));
            let d = (a - b) / (a * TAU / STRAHLEN as f32);
            d * d * 9.
        };
        let mut bester: Option<(f32, Vec<usize>)> = None;
        for start in (0..STUFEN).step_by(3) {
            let mut wert = [f32::MAX; STUFEN];
            wert[start] = kosten[0][start];
            let mut her = vec![[0u8; STUFEN]; STRAHLEN];
            for k in 0..STRAHLEN {
                let mut neu = [f32::MAX; STUFEN];
                for j in 0..STUFEN {
                    for i in j.saturating_sub(9)..(j + 10).min(STUFEN) {
                        if wert[i] < f32::MAX {
                            let w = wert[i] + sprung(k, i, j);
                            if w < neu[j] {
                                (neu[j], her[k][j]) = (w, i as u8);
                            }
                        }
                    }
                    if neu[j] < f32::MAX && k + 1 < STRAHLEN {
                        neu[j] += kosten[k + 1][j];
                    }
                }
                wert = neu;
            }
            if wert[start] < bester.as_ref().map_or(f32::MAX, |b| b.0) {
                let mut j = start;
                let mut v = vec![0; STRAHLEN];
                for k in (0..STRAHLEN).rev() {
                    j = her[k][j] as usize;
                    v[k] = j;
                }
                bester = Some((wert[start], v));
            }
        }
        let v = bester?.1;
        let form: Vec<Ort> = (0..STRAHLEN)
            .map(|k| {
                // Take the jitter of the grid out of it.
                let r = (0..5).map(|d| r_bei((k + STRAHLEN + d - 2) % STRAHLEN, v[(k + STRAHLEN + d - 2) % STRAHLEN]) * [1., 2., 3., 2., 1.][d]).sum::<f32>() / 9.;
                let (s, c) = winkel(k).sin_cos();
                [m[0] + r * s, m[1] + r * c]
            })
            .collect();
        let urteil = |p: &[Ort]| {
            let z = self.zug_roh(grund, p, true, wege, false);
            let n = z.stuecke.iter().filter(|s| s.nein.is_some()).count();
            n as f32 * 60. + z.laenge * 0.45
        };
        let neins = |p: &[Ort]| -> Vec<Ort> { self.zug_roh(grund, p, true, wege, false).stuecke.iter().filter(|s| s.nein.is_some()).map(|s| s.ort).collect() };
        // As few corners as follow the line well enough.
        let mut gut: Option<(f32, Vec<Ort>)> = None;
        for eng in [3.2, 2.2, 1.4] {
            let mut p = vereinfacht(&form, eng);
            // Long straight stretches get a corner to take hold of.
            let mut k = 0;
            while k < p.len() {
                let (a, b) = (p[k], p[(k + 1) % p.len()]);
                if abstand(a, b) > 34. {
                    p.insert(k + 1, mitte(a, b));
                } else {
                    k += 1;
                }
            }
            let w = urteil(&p) + p.len() as f32 * 1.5;
            if gut.as_ref().is_none_or(|g| w < g.0) {
                gut = Some((w, p));
            }
        }
        let (mut wert, mut p) = gut?;
        // Where a piece is still refused, the corners beside it give way.
        for _ in 0..3 {
            let rot = neins(&p);
            if rot.is_empty() {
                break;
            }
            for i in 0..p.len() {
                if rot.iter().all(|r| abstand(*r, p[i]) > 22.) {
                    continue;
                }
                let d = abstand(p[i], m).max(1.);
                let (alt, r) = (p[i], [(p[i][0] - m[0]) / d, (p[i][1] - m[1]) / d]);
                let mut best = (wert, alt);
                for (a, b) in [(3., 0.), (-2., 0.), (6., 0.), (0., 3.), (0., -3.), (3., 3.), (3., -3.)] {
                    p[i] = [alt[0] + r[0] * a + r[1] * b, alt[1] + r[1] * a - r[0] * b];
                    let w = urteil(&p);
                    if w < best.0 {
                        best = (w, p[i]);
                    }
                }
                (wert, p[i]) = best;
            }
        }
        // What still stands in the way gets a corner of its own, outside or inside.
        for r in neins(&p) {
            let k = (0..p.len()).min_by(|&a, &b| zur_strecke(r, p[a], p[(a + 1) % p.len()]).0.total_cmp(&zur_strecke(r, p[b], p[(b + 1) % p.len()]).0)).unwrap();
            let d = abstand(r, m).max(1.);
            let hin = [(r[0] - m[0]) / d, (r[1] - m[1]) / d];
            let mut best = None;
            for a in [5., -5., 8., -8., 11., -11., 15., -15.] {
                let ecke = |b: f32| [r[0] + hin[0] * a + hin[1] * b, r[1] + hin[1] * a - hin[0] * b];
                // One corner is enough for a hut, a long house needs two.
                for neu in [vec![ecke(0.)], vec![ecke(7.), ecke(-7.)], vec![ecke(-7.), ecke(7.)]] {
                    let mut q = p.clone();
                    q.splice(k + 1..k + 1, neu);
                    let w = urteil(&q);
                    if w < best.as_ref().map_or(wert, |b: &(f32, Vec<Ort>)| b.0) {
                        best = Some((w, q));
                    }
                }
            }
            if let Some(b) = best {
                (wert, p) = b;
            }
        }
        let v = neins(&p);
        Some((wert, p, v))
    }
}
/// The closed line with every corner left out that lies within this of the rest.
fn vereinfacht(p: &[Ort], eng: f32) -> Vec<Ort> {
    let n = p.len();
    let fern = (0..n).max_by(|&a, &b| abstand(p[0], p[a]).total_cmp(&abstand(p[0], p[b]))).unwrap_or(0);
    let mut bleibt = vec![false; n];
    (bleibt[0], bleibt[fern]) = (true, true);
    let mut offen = vec![(0, fern), (fern, n)];
    while let Some((a, b)) = offen.pop() {
        let weit = (a + 1..b).map(|k| (zur_strecke(p[k], p[a], p[b % n]).0, k)).max_by(|x, y| x.0.total_cmp(&y.0));
        if let Some((d, k)) = weit
            && d > eng
        {
            bleibt[k] = true;
            offen.extend([(a, k), (k, b)]);
        }
    }
    let v: Vec<Ort> = (0..n).filter(|&k| bleibt[k]).map(|k| p[k]).collect();
    // Corners too close to each other melt into one.
    let mut aus: Vec<Ort> = vec![];
    for q in v {
        match aus.last_mut() {
            Some(l) if abstand(*l, q) < 7. => *l = mitte(*l, q),
            _ => aus.push(q),
        }
    }
    aus
}

#[test]
fn der_grund_kennt_die_grenze_wie_feld_fuer_feld() {
    for saat in 1..7 {
        let mut w = Welt::neu(saat);
        for k in 0..3 {
            let n = w.land.gebiete.len();
            w.land.gebiete[(saat as usize * 5 + k * 3) % n].eigen = true;
            let g = w.grund_neu();
            for f in 0..N * N {
                let p = Land::ort(f);
                let eigen = |p: Ort| w.land.gebiete[w.land.gebiet(p)].eigen;
                let unser = eigen(p) || (0..8).any(|k| eigen([p[0] + 8. * (k as f32 * TAU / 8.).sin(), p[1] + 8. * (k as f32 * TAU / 8.).cos()]));
                assert!(unser == (g[f] != Grund::Fremd) || g[f] == Grund::Voll, "valley {saat} at {p:?}");
            }
        }
    }
}
