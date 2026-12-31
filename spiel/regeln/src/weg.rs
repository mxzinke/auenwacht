//! Finding the way: over grass, better over paths, never through walls or water.
use crate::bestand::{FLAECHE, Geteilt};
use crate::land::Land;
use crate::teile::Teile;
use crate::{Ort, Raster, abstand};
use std::collections::{HashMap, HashSet};

/// What a step onto each field costs in tenths, 0 where nobody can walk.
#[derive(Clone, Default)]
pub struct Karte {
    pub raster: Raster,
    /// Counts up with every change.
    pub(crate) stand: u32,
    pub kosten: Geteilt<u8>,
    /// Slope and water only change where somebody digs, so they are looked up once: 255 is closed.
    grund: Geteilt<u8>,
    /// The brooks, as wide as they are and not only down their middle.
    bach: Geteilt<bool>,
    fels: Geteilt<bool>,
    /// Where no wall, no rock and no water is, and how that hangs together.
    teile: Teile,
    /// Fields with cabbages on them: nobody lingers there, and it takes some hurry to cross one.
    pub(crate) beet: Vec<usize>,
    /// One bit per open direction, including the two corners of a diagonal.
    offen: Geteilt<u8>,
    /// The same ground for a cart, that keeps clear of walls and trunks where there is room. Made when the first one sets out.
    wagen: Option<Box<Karte>>,
    /// Little doors in the wall: wide enough for somebody with a basket, not for a wagon.
    eng: Vec<Ort>,
    /// Along the parapets of the bridges and a little beyond: a wagon comes straight on and off, or it takes the pillar along.
    gelaender: Vec<Zaun>,
    /// Open workshops have a raised floor and steps. Only people on foot use them.
    pub(crate) sockel: Vec<(&'static str, Zaun)>,
    /// Fences thinner than a field: whoever stands close to one does not set out from its other side.
    zaeune: std::sync::Arc<Zaeune>,
    /// Those of them nobody steps over from field to field either.
    sperren: std::sync::Arc<Vec<Zaun>>,
    /// Closed only because nobody gets on from there. No wall stands on them.
    tasche: Geteilt<bool>,
    /// The town wall as lines. The free field nearest to a spot deep in the corn may lie behind it.
    mauern: std::sync::Arc<Zaeune>,
    /// Share grid routes as long as no cost changes where the search looked. The exact endpoints still vary.
    spuren: HashMap<(usize, usize), (Spur, Kacheln)>,
    /// Where one gets to from the place that was asked for first. Nearly always that is all there is.
    hin: std::sync::OnceLock<Geteilt<bool>>,
}
/// A trunk is worth a detour of several fields.
const BAUM: u8 = 100;
const BEET: u8 = 60;
/// Through a bush only where there is no other way.
const BUSCH: u8 = 42;
/// What a wagon pays for squeezing through under the boughs, for brushing past them, and for leaving the road.
const UNTER_AESTEN: u8 = 34;
const AN_AESTEN: u8 = 14;
const WIESE: u8 = 8;
type Spur = Vec<(usize, u32)>;
/// One bit for each of the 32 by 32 squares the land falls into, eight metres a side in a small one.
#[derive(Clone, Copy, Default)]
struct Kacheln([u64; 16]);
impl Kacheln {
    #[inline]
    fn setze(&mut self, r: Raster, f: usize) {
        let [i, j] = r.xz(f).map(|k| r.kachel(k));
        self.0[j / 2] |= 1 << (j % 2 * 32 + i);
    }
    /// A field and all its neighbours.
    fn umkreis(&mut self, r: Raster, f: usize) {
        let (n, [i, j]) = (r.n(), r.xz(f));
        for i in [i.saturating_sub(1), (i + 1).min(n - 1)] {
            for j in [j.saturating_sub(1), (j + 1).min(n - 1)] {
                self.setze(r, j * n + i);
            }
        }
    }
    fn trifft(&self, o: &Self) -> bool {
        self.0.iter().zip(&o.0).any(|(a, b)| a & b != 0)
    }
}
#[derive(Clone, Copy, Default)]
struct Eintrag {
    lauf: u32,
    gut: u32,
    her: u32,
    wert: u32,
}
struct Tafel {
    /// As many as the widest land that was searched so far has fields.
    feld: Vec<Eintrag>,
    // Group equal A* scores. Within a group the latest field goes first: it is the furthest on.
    faecher: Vec<(u32, Vec<u32>)>,
    nr: u32,
    /// Where the last search looked.
    gesehen: Kacheln,
    /// How many fields have been looked at since somebody last asked.
    felder: usize,
}
/// How much has been searched since the last time this was asked with `neu`.
pub(crate) fn gesucht(neu: bool) -> usize {
    TAFEL.with_borrow_mut(|t| if neu { std::mem::take(&mut t.felder) } else { t.felder })
}
thread_local!(static TAFEL: std::cell::RefCell<Tafel> = std::cell::RefCell::new(Tafel {
    feld: vec![],
    faecher: vec![],
    nr: 0,
    gesehen: Kacheln::default(),
    felder: 0,
}));
/// What a diagonal step costs.
const SCHRAEG: [u16; 256] = {
    let mut t = [0; 256];
    let mut k = 0;
    while k < 256 {
        let x = k * 14 / 10;
        t[k] = x as u16;
        k += 1;
    }
    t
};
/// Everything open around `a`, a whole horizontal span at a time.
pub(crate) fn fluten(frei: &[bool], n: usize, a: usize) -> Vec<bool> {
    let mut da = vec![false; frei.len()];
    let mut stapel = vec![a];
    while let Some(f) = stapel.pop() {
        if da[f] {
            continue;
        }
        let j = f / n * n;
        let l = j + frei[j..f].iter().rposition(|x| !x).map_or(0, |k| k + 1);
        let r = frei[f + 1..j + n].iter().position(|x| !x).map_or(j + n, |k| f + 1 + k);
        da[l..r].fill(true);
        for a in [l.wrapping_sub(n), l + n].into_iter().filter(|&a| a < frei.len()) {
            let mut offen = false;
            for k in a..a + (r - l) {
                let neu = frei[k] && !da[k];
                if neu && !offen {
                    stapel.push(k);
                }
                offen = neu;
            }
        }
    }
    da
}
/// The highest value of each field and the eight around it.
fn um_eins(v: &[u8], n: usize) -> Vec<u8> {
    let mut quer = v.to_vec();
    for (q, v) in quer.chunks_mut(n).zip(v.chunks(n)) {
        q[1..].iter_mut().zip(v).for_each(|(q, v)| *q = (*q).max(*v));
        q.iter_mut().zip(&v[1..]).for_each(|(q, v)| *q = (*q).max(*v));
    }
    let mut aus = quer.clone();
    aus[n..].iter_mut().zip(&quer).for_each(|(a, q)| *a = (*a).max(*q));
    aus.iter_mut().zip(&quer[n..]).for_each(|(a, q)| *a = (*a).max(*q));
    aus
}
type Zaun = (Ort, f32, Ort);
/// Fences by the squares of 8 m they touch.
#[derive(Default)]
struct Zaeune(Raster, Vec<Vec<Zaun>>);
impl Zaeune {
    fn neu(raster: Raster, liste: &[Zaun]) -> Self {
        Self::default().mit(raster, liste)
    }
    /// The same fences and these.
    fn mit(&self, raster: Raster, liste: &[Zaun]) -> Self {
        let mut v = if self.1.is_empty() { vec![vec![]; raster.felder() / 64] } else { self.1.clone() };
        for z in liste {
            let (r, q) = (z.2[0] * 0.5 + 0.4, z.2[1] * 0.5);
            let (s, c) = (z.1.sin().abs(), z.1.cos().abs());
            let (s, c) = (s * r + c * q + 0.4, c * r + s * q + 0.4);
            for e in Self::eimer(raster, [z.0[0] - c, z.0[1] - s], [z.0[0] + c, z.0[1] + s]) {
                v[e].push(*z);
            }
        }
        Self(raster, v)
    }
    fn eimer(raster: Raster, a: Ort, b: Ort) -> impl Iterator<Item = usize> {
        let seite = raster.n() / 8;
        let nr = |x: f32| ((x / 8.).max(0.) as usize).min(seite - 1);
        let (a, b) = (raster.ab_ecke(a), raster.ab_ecke(b));
        let k = [0, 1].map(|i| nr(a[i].min(b[i]))..=nr(a[i].max(b[i])));
        let [x, y] = k;
        y.flat_map(move |j| x.clone().map(move |i| j * seite + i))
    }
    /// Does the straight line cut a fence, or brush against one it does not start or end at?
    fn quer(&self, a: Ort, b: Ort) -> bool {
        !self.1.is_empty() && Self::eimer(self.0, a, b).any(|e| self.1[e].iter().any(|z| streift(a, b, z)))
    }
}
/// So much longer than its parapet is the stretch a wagon would rather not touch, both ends together.
pub(crate) const VOR_DER_BRUECKE: f32 = 4.;
/// What the bits of a field stand for.
const RICHTUNG: [[i32; 2]; 8] = [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]];
/// Cuts it, or comes too close to it on the way between two places that are clear of it.
fn streift(a: Ort, b: Ort, z: &Zaun) -> bool {
    let breit = (z.0, z.1, z.2.map(|l| l + 0.36));
    kreuzt(a, b, &breit) && (kreuzt(a, b, z) || !kreuzt(a, a, &breit) && !kreuzt(b, b, &breit))
}
/// Does the straight line cross this box? Even a thin, rotated fence counts.
pub fn kreuzt(a: Ort, z: Ort, &(o, w, mass): &(Ort, f32, Ort)) -> bool {
    let (s, c) = w.sin_cos();
    let lokal = |[x, y]: Ort| [(x - o[0]) * c - (y - o[1]) * s, (x - o[0]) * s + (y - o[1]) * c];
    let (a, z) = (lokal(a), lokal(z));
    let (mut von, mut bis) = (0f32, 1f32);
    for k in 0..2 {
        let r = mass[k] * 0.5;
        let d = z[k] - a[k];
        if d.abs() < 1e-6 {
            if a[k].abs() > r {
                return false;
            }
            continue;
        }
        let (l, h) = ((-r - a[k]) / d, (r - a[k]) / d);
        von = von.max(l.min(h));
        bis = bis.min(l.max(h));
    }
    von <= bis
}
/// From field to field over a corner: is the border to the side crossed first?
fn quer_zuerst(a: Ort, b: Ort) -> bool {
    let bis = |k: usize| (a[k].max(b[k]).floor() - a[k]) / (b[k] - a[k]);
    bis(0) < bis(1)
}
impl Karte {
    /// Only what a save remembers of it.
    pub(crate) fn gemerkt(kosten: Vec<u8>) -> Self {
        Self { kosten: kosten.into(), ..Self::default() }
    }
    pub fn neu(land: &Land, wand: &[bool], alt: Karte) -> Self {
        let (raster, n, felder) = (land.raster, land.n(), land.felder());
        let vorher = alt.kosten.clone();
        let (mut grund, mut bach) = (alt.grund, alt.bach);
        if grund.is_empty() {
            grund = crate::raster::verteilt(felder, |f| Self::boden(land, f)).into();
            bach = Self::baeche(land).into();
        }
        let frei: Vec<bool> = wand.iter().zip(&grund).zip(&land.fels).map(|((&w, &g), &x)| !w & (g != 255) & !x).collect();
        // Pockets nobody can leave or reach do not count as ground.
        let teile = alt.teile.mit(raster, frei);
        let v = teile.verbunden();
        let da = v.groesstes().map_or_else(|| vec![false; felder], |k| teile.felder(&v, k));
        let tasche: Vec<bool> = teile.frei().iter().zip(&da).map(|(&f, &d)| f & !d).collect();
        let kosten: Vec<u8> = da.into_iter().map(|d| d as u8).collect();
        let mut karte = Self {
            raster,
            stand: alt.stand,
            offen: Self::richtungen(&kosten, n).into(),
            kosten: kosten.into(),
            beet: alt.beet,
            fels: land.fels.clone(),
            grund,
            bach,
            teile,
            spuren: alt.spuren,
            wagen: None,
            eng: alt.eng,
            gelaender: alt.gelaender,
            sockel: alt.sockel,
            zaeune: alt.zaeune,
            sperren: alt.sperren,
            tasche: tasche.into(),
            mauern: alt.mauern,
            hin: Default::default(),
        };
        karte.kosten_neu(land);
        karte.spuren_pruefen(&vorher);
        karte
    }
    fn baeche(land: &Land) -> Vec<bool> {
        let raster = land.raster;
        let mut bach: Vec<bool> = if land.bach.is_empty() { vec![false; raster.felder()] } else { land.bach.iter().map(|b| *b > 100).collect() };
        for &[x, z, _, r] in land.laeufe.iter().flatten() {
            for p in (-1..=1).flat_map(|i| (-1..=1).map(move |j| [x + i as f32, z + j as f32])) {
                if let Some(f) = raster.feld(p).filter(|&f| abstand(raster.ort(f), [x, z]) < r) {
                    bach[f] = true;
                }
            }
        }
        bach
    }
    fn boden(land: &Land, f: usize) -> u8 {
        let p = land.ort(f);
        let steil = land.steil(p);
        if land.alte_bruecke(p).is_some() {
            return 0;
        }
        if land.nass(p) && !land.furt(p) || steil > 0.95 { 255 } else { (steil * 260.) as u8 }
    }
    /// The ground has been dug up around here: slope and water once more, as a loaded save finds them.
    pub(crate) fn umgegraben(&mut self, land: &Land, mitte: Ort, weit: f32) {
        let [x, z] = land.raster.ab_ecke(mitte).map(|v| land.raster.spanne(v - weit, v + weit));
        for f in z.flat_map(|z| x.clone().map(move |x| z * land.n() + x)) {
            if f < self.grund.len() && abstand(land.ort(f), mitte) < weit {
                self.grund[f] = Self::boden(land, f);
            }
        }
    }
    fn richtungen(kosten: &[u8], n: usize) -> Vec<u8> {
        let kosten = |k: std::ops::Range<usize>| kosten[k].iter().map(|&k| (k > 0) as u8);
        let fuelle = |z: &mut [u8], k: std::ops::Range<usize>| z[1..=n].iter_mut().zip(kosten(k)).for_each(|(z, k)| *z = k);
        let mut offen = vec![0; n * n];
        // A zero border lets the same loop handle the four edges.
        let mut rand = [(); 3].map(|_| vec![0u8; n + 2]);
        for j in 0..n {
            if j == 0 {
                fuelle(&mut rand[1], 0..n);
            }
            if j + 1 < n {
                fuelle(&mut rand[2], (j + 1) * n..(j + 2) * n);
            } else {
                rand[2].fill(0);
            }
            let [oben, mitte, unten] = &rand;
            let zeile = &mut offen[j * n..(j + 1) * n];
            for i in 1..=n {
                let (r, l, u, o) = (mitte[i + 1], mitte[i - 1], unten[i], oben[i]);
                let gerade = r | l << 1 | u << 2 | o << 3;
                let schraeg = (r & u & unten[i + 1]) << 4 | (r & o & oben[i + 1]) << 5 | (l & u & unten[i - 1]) << 6 | (l & o & oben[i - 1]) << 7;
                zeile[i - 1] = if mitte[i] == 0 { 0 } else { gerade | schraeg };
            }
            rand.rotate_left(1);
        }
        offen
    }
    /// A copy without the known routes.
    pub(crate) fn nackt(&self) -> Self {
        Self {
            raster: self.raster,
            stand: self.stand,
            offen: self.offen.clone(),
            beet: self.beet.clone(),
            wagen: None,
            kosten: self.kosten.clone(),
            fels: self.fels.clone(),
            grund: self.grund.clone(),
            bach: self.bach.clone(),
            teile: self.teile.clone(),
            spuren: HashMap::new(),
            eng: self.eng.clone(),
            gelaender: self.gelaender.clone(),
            sockel: self.sockel.clone(),
            zaeune: self.zaeune.clone(),
            sperren: self.sperren.clone(),
            tasche: self.tasche.clone(),
            mauern: self.mauern.clone(),
            hin: Default::default(),
        }
    }
    /// The same map with these fields closed as well.
    pub(crate) fn ohne(&self, zu: &[bool]) -> Self {
        let kosten: Vec<u8> = self.kosten.iter().zip(zu).map(|(&k, &zu)| if zu { 0 } else { k }).collect();
        let mut k = Self { offen: Self::richtungen(&kosten, self.raster.n()).into(), kosten: kosten.into(), ..self.nackt() };
        k.uebergaenge();
        k
    }
    /// All fields one gets to from here if these are walls, and whether that goal is among them.
    pub(crate) fn erreicht(&self, wand: &[bool], von: Ort, nach: Ort) -> (Vec<bool>, bool) {
        let nichts = || (vec![false; self.raster.felder()], false);
        if self.teile.leer() {
            return nichts();
        }
        let teile = self.teile.clone().mit(self.raster, self.unverbaut(wand));
        let (Some(a), z) = (self.nah_in(teile.frei(), von), self.nah_in(teile.frei(), nach)) else { return nichts() };
        let v = teile.verbunden();
        let Some(a) = teile.kopf(&v, a) else { return nichts() };
        (teile.felder(&v, a), z.is_some_and(|z| teile.kopf(&v, z) == Some(a)))
    }
    /// Neither walled up like that, nor rock, nor water.
    fn unverbaut(&self, wand: &[bool]) -> Vec<bool> {
        wand.iter().zip(&self.grund).zip(&self.fels).map(|((&w, &g), &x)| !w & (g != 255) & !x).collect()
    }
    /// The way through, field by field, if there is one: for whoever looks for the hole in a wall.
    pub(crate) fn schlupf(&self, wand: &[bool], von: Ort, nach: Ort) -> Option<Vec<Ort>> {
        let frei = self.unverbaut(wand);
        if frei.len() < self.raster.felder() {
            return None;
        }
        let (a, z) = (self.nah_in(&frei, von)?, self.nah_in(&frei, nach)?);
        let n = self.raster.n();
        let mut her = vec![usize::MAX; self.raster.felder()];
        let mut reihe = std::collections::VecDeque::from([a]);
        her[a] = a;
        while let Some(f) = reihe.pop_front() {
            if f == z {
                break;
            }
            for h in [f.wrapping_sub(1), f + 1, f.wrapping_sub(n), f + n] {
                if h < self.raster.felder() && (h / n == f / n || h % n == f % n) && frei[h] && her[h] == usize::MAX {
                    her[h] = f;
                    reihe.push_back(h);
                }
            }
        }
        let mut weg = vec![z];
        while her[*weg.last()?] != a {
            weg.push(*her.get(*weg.last()?).filter(|x| **x != usize::MAX)?);
        }
        Some(weg.into_iter().map(|f| self.raster.ort(f)).collect())
    }
    /// All fields somebody gets to on this map.
    pub(crate) fn von_hier(&self, von: Ort) -> Geteilt<bool> {
        let frei: Vec<bool> = self.kosten.iter().map(|&k| k > 0).collect();
        let Some(a) = self.nah_in(&frei, von) else { return vec![false; self.raster.felder()].into() };
        let neu = || fluten(&frei, self.raster.n(), a).into();
        let da = self.hin.get_or_init(neu);
        if da[a] { da.clone() } else { neu() }
    }
    /// The nearest of these fields.
    pub(crate) fn nah_in(&self, frei: &[bool], p: Ort) -> Option<usize> {
        let mut gut: Option<(f32, usize)> = None;
        for j in -6..=6 {
            for i in -6..=6 {
                if let Some(f) = self.raster.feld([p[0] + i as f32, p[1] + j as f32]).filter(|&f| frei[f]) {
                    let d = abstand(self.raster.ort(f), p);
                    if gut.is_none_or(|g| d < g.0) {
                        gut = Some((d, f));
                    }
                }
            }
        }
        gut.map(|g| g.1)
    }
    /// Paths and trees affect cost, never connectivity.
    pub(crate) fn auffrischen(&mut self, land: &Land) {
        let vorher = self.kosten.clone();
        self.kosten_neu(land);
        self.spuren_pruefen(&vorher);
    }
    /// Takes over the costs from a save, if the same fields are open.
    /// Says whether they still fit: between the stall going up and the next step the save has the ways of before.
    pub(crate) fn erinnern(&mut self, kosten: &Geteilt<u8>) -> bool {
        let passt = kosten.len() == self.kosten.len() && kosten.iter().zip(&self.kosten).all(|(a, b)| (*a == 0) == (*b == 0));
        if passt {
            self.kosten = kosten.clone();
            self.wagen = None;
        }
        passt
    }
    /// A search that never looked at a changed field would find the same again.
    fn spuren_pruefen(&mut self, vorher: &[u8]) {
        if self.spuren.is_empty() {
            return;
        }
        let mut anders = Kacheln::default();
        for (k, (a, b)) in vorher.chunks(FLAECHE).zip(self.kosten.chunks(FLAECHE)).enumerate().filter(|(_, (a, b))| a != b) {
            for f in (0..a.len()).filter(|&f| a[f] != b[f]) {
                anders.umkreis(self.raster, k * FLAECHE + f);
            }
        }
        self.spuren.retain(|_, s| !s.1.trifft(&anders));
    }
    fn kosten_neu(&mut self, land: &Land) {
        self.stand += 1;
        self.wagen = None;
        let (raster, n) = (land.raster, land.n());
        // Without a path it only depends on the slope.
        let preis = |g: u8, pfad: f32, belag: u8, bach: bool| {
            // Across a brook, yes, but nobody walks along in it. Above 50 it would count as overgrown.
            let trocken = 15. + g as f32 * 0.1 - 4. * pfad - [0., 1.5, 3.][belag as usize];
            if bach && belag == 0 { (trocken + 26.).min(50.) as u8 } else { trocken as u8 }
        };
        let wild: [[u8; 256]; 2] = [false, true].map(|b| std::array::from_fn(|g| preis(g as u8, 0., 0, b)));
        let kosten: &mut [u8] = &mut self.kosten;
        let (alle_gruende, alle_baeche): (&[u8], &[bool]) = (&self.grund, &self.bach);
        crate::raster::zerlegt(kosten, FLAECHE, |ab, kosten| {
            let (pfad, belag, grund, bach) = (&land.pfad[ab..ab + FLAECHE], &land.belag[ab..ab + FLAECHE], &alle_gruende[ab..ab + FLAECHE], &alle_baeche[ab..ab + FLAECHE]);
            let begangen = pfad.iter().fold(false, |x, p| x | (*p != 0.)) || belag.iter().fold(0, |x, b| x | *b) > 0;
            for (f, k) in kosten.iter_mut().enumerate() {
                let neu = if begangen { preis(grund[f], pfad[f], belag[f], bach[f]) } else { wild[bach[f] as usize][grund[f] as usize] };
                *k = if *k == 0 { 0 } else { neu };
            }
        });
        for &f in &self.beet {
            if kosten[f] > 0 {
                kosten[f] = kosten[f].saturating_add(BEET);
            }
        }
        let mut meide = |f: usize| {
            if (1..=50).contains(&kosten[f]) {
                kosten[f] += BUSCH;
            }
        };
        land.buschfelder().for_each(&mut meide);
        for k in &land.dickicht.beiwerk {
            let r = k.2[0].hypot(k.2[1]) / 2. + 0.3;
            let [i, j] = raster.ab_ecke(k.0).map(|v| raster.spanne(v - r, v + r));
            j.flat_map(|j| i.clone().map(move |i| j * n + i)).filter(|&f| crate::platz::abstand_kasten(raster.ort(f), k).1 < 0.3).for_each(&mut meide);
        }
        for b in &land.baeume {
            if let (Some(f), true) = (raster.feld(b.ort), b.gefaellt.is_none() && b.wuchs > 0.3) {
                if kosten[f] > 0 {
                    kosten[f] = kosten[f].saturating_add(BAUM);
                }
            }
        }
    }
    /// Use the same slope for the walking speed as for route selection.
    pub(crate) fn steigung(&self, f: usize) -> f32 {
        self.grund[f] as f32 / 260.
    }
    pub fn frei(&self, p: Ort) -> bool {
        self.raster.feld(p).is_some_and(|f| self.kosten[f] > 0)
    }
    /// Free, and nobody's cabbages. A bush may be there.
    pub fn ohne_beet(&self, p: Ort) -> bool {
        self.frei(p) && self.raster.feld(p).is_some_and(|f| !self.beet.contains(&f))
    }
    /// Free, nobody's cabbages, no bush, no trunk, and not on a fence or a trestle.
    pub fn gut(&self, p: Ort) -> bool {
        self.raster.feld(p).is_some_and(|f| (1..=50).contains(&self.kosten[f])) && !self.zaeune.quer(p, p)
    }
    /// One step: the ground is free and no fence between here and there.
    pub(crate) fn tritt(&self, a: Ort, b: Ort) -> bool {
        self.frei(b) && !self.zaeune.quer(a, b)
    }
    /// A route goes round a fence, but the shoulder of a neighbour can still
    /// push the last step into it. Slide along the side we came from.
    /// `schub`: how far it may push beyond the length of the step itself.
    pub(crate) fn am_zaun_entlang(&self, von: Ort, mut p: Ort, rand: f32, schub: f32) -> Ort {
        let (z, tritt) = (&self.zaeune, p);
        if z.1.is_empty() {
            return p;
        }
        // Each bucket includes 40 cm beyond its edges.
        let mehr = (rand - 0.4).max(0.);
        for e in Zaeune::eimer(z.0, p.map(|x| x - mehr), p.map(|x| x + mehr)) {
            for k in &z.1[e] {
                if !crate::platz::nah(k.0, p, 0.5 * (k.2[0] + k.2[1]) + rand) {
                    continue;
                }
                let (mut n, d) = crate::platz::abstand_kasten(p, k);
                if d >= rand {
                    continue;
                }
                let (alt, vor) = crate::platz::abstand_kasten(von, k);
                // Already in the middle of it, say of a load just set down: simply walk out.
                if vor <= 0. {
                    continue;
                }
                let mut raus = rand - d;
                if n[0] * alt[0] + n[1] * alt[1] < 0. {
                    n = alt;
                    raus = rand - vor - (p[0] - von[0]) * n[0] - (p[1] - von[1]) * n[1];
                }
                // On an old path the starting point can already be too close.
                let weg = raus.min((vor - d).max(0.) + schub);
                p = [0, 1].map(|i| p[i] + n[i] * weg);
            }
        }
        // Several laths at once must not add up to a leap.
        let (weit, darf) = (abstand(tritt, p), abstand(von, tritt) + schub);
        if weit > darf { [0, 1].map(|i| tritt[i] + (p[i] - tritt[i]) * darf / weit) } else { p }
    }
    /// How far it is to the nearest fence, looking no further than `weit`.
    pub(crate) fn zaun_bis(&self, p: Ort, weit: f32) -> f32 {
        let z = &self.zaeune;
        if z.1.is_empty() {
            return weit;
        }
        Zaeune::eimer(z.0, p.map(|x| x - weit), p.map(|x| x + weit))
            .flat_map(|e| &z.1[e])
            .filter(|k| crate::platz::nah(k.0, p, 0.5 * (k.2[0] + k.2[1]) + weit))
            .fold(weit, |n, k| n.min(crate::platz::abstand_kasten(p, k).1))
    }
    /// Is there a fence or a trestle between here and there?
    pub(crate) fn am_zaun(&self, a: Ort, b: Ort) -> bool {
        self.zaeune.quer(a, b)
    }
    /// The middle of the nearest field one can stand on.
    pub fn nah_ort(&self, p: Ort) -> Option<Ort> {
        self.nah(p).map(|f| self.raster.ort(f))
    }
    /// Can a hand on this side get at what lies there? A wall may have shut it off for good.
    pub fn greifbar(&self, p: Ort) -> bool {
        !self.raster.feld(p).is_some_and(|f| self.tasche[f]) || self.nah_ort(p).is_some_and(|q| abstand(p, q) < 3.)
    }
    /// The nearest field one can stand on.
    pub fn nah(&self, p: Ort) -> Option<usize> {
        let q = self.raster.klemme(p, 0.5);
        // The middle of the field may lie on the other side of a fence.
        if let Some(f) = self.raster.feld(q).filter(|&f| self.kosten[f] > 0 && !self.zaeune.quer(q, self.raster.ort(f))) {
            return Some(f);
        }
        let f = self.nah_ohne(q, true).or_else(|| self.nah_ohne(q, false))?;
        let f = if self.wand(q, self.raster.ort(f)) == 0 { f } else { self.nah_diesseits(q).unwrap_or(f) };
        let hinter = |f: usize| self.mauern.quer(q, self.raster.ort(f));
        if hinter(f) { self.nah_bis(q, 14, hinter).or(Some(f)) } else { Some(f) }
    }
    /// How many walled fields lie on the straight line, not counting the one it starts from.
    fn wand(&self, a: Ort, b: Ort) -> usize {
        let n = (abstand(a, b) / 0.2).ceil().max(1.);
        let mut alt = self.raster.feld(a);
        let mut zahl = 0;
        for i in 1..=n as usize {
            let f = self.raster.feld([0, 1].map(|k| a[k] + (b[k] - a[k]) * i as f32 / n));
            zahl += (f != alt && f.is_some_and(|f| self.kosten[f] == 0 && !self.tasche[f])) as usize;
            alt = f;
        }
        zahl
    }
    /// Rather a few steps along the fence than over it, and rather over the fence than through a wall.
    fn nah_diesseits(&self, q: Ort) -> Option<usize> {
        let felder = (-3..=3).flat_map(|j| (-3..=3).filter_map(move |i| self.raster.feld([q[0] + i as f32, q[1] + j as f32])));
        let preis = |f: usize| {
            let o = self.raster.ort(f);
            abstand(o, q) + 8. * self.wand(q, o) as f32 + if self.zaeune.quer(q, o) { 4. } else { 0. }
        };
        felder.filter(|&f| self.kosten[f] > 0).map(|f| (preis(f), f)).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
    }
    fn nah_ohne(&self, q: Ort, zaun: bool) -> Option<usize> {
        self.nah_bis(q, if zaun { 4 } else { 14 }, |f| zaun && self.zaeune.quer(q, self.raster.ort(f)))
    }
    fn nah_bis(&self, q: Ort, weit: i32, nicht: impl Fn(usize) -> bool) -> Option<usize> {
        for r in 0..weit {
            let mut gut: Option<(f32, usize)> = None;
            for j in -r..=r {
                for i in -r..=r {
                    if i.abs().max(j.abs()) != r {
                        continue;
                    }
                    if let Some(f) = self.raster.feld([q[0] + i as f32, q[1] + j as f32]).filter(|&f| self.kosten[f] > 0) {
                        let d = abstand(self.raster.ort(f), q);
                        if gut.is_none_or(|g| d < g.0) && !nicht(f) {
                            gut = Some((d, f));
                        }
                    }
                }
            }
            if let Some(g) = gut {
                return Some(g.1);
            }
        }
        None
    }
    /// The dearness of the straight line, or none if something is in the way. `streng`: a bush, a trunk or a bed is.
    fn linie(&self, a: Ort, b: Ort, streng: bool) -> Option<f32> {
        let (l, n) = (abstand(a, b), self.raster.n());
        let zahl = (l / 0.4).ceil().max(1.) as usize;
        let mut summe = 0.;
        let mut alt: Option<(usize, Ort)> = None;
        for i in 0..=zahl {
            let t = i as f32 / zahl as f32;
            let p = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
            let f = self.raster.feld(p)?;
            // Over a corner: the field that is just touched counts too, or one slips through a wall that stands askew.
            if let Some((g, o)) = alt.filter(|x| x.0 % n != f % n && x.0 / n != f / n)
                && self.kosten[if quer_zuerst(o, p) { g / n * n + f % n } else { f / n * n + g % n }] == 0
            {
                return None;
            }
            alt = Some((f, p));
            let k = self.kosten[f];
            if k == 0 || streng && k > 50 && i > 1 && i + 1 < zahl {
                return None;
            }
            summe += k as f32;
        }
        if self.zaeune.quer(a, b) {
            return None;
        }
        Some(summe / (zahl + 1) as f32 * l)
    }
    /// A spot some steps away in this direction, or in the next one from where the middle can be seen:
    /// three steps on behind the wall may be a walk of half the night.
    pub(crate) fn neben(&self, mitte: Ort, weit: f32, richtung: f32) -> Ort {
        let mitte = self.nah_ort(mitte).unwrap_or(mitte);
        let rings = (0..8).map(|k| richtung + k as f32 * std::f32::consts::FRAC_PI_4);
        rings.map(|w| [mitte[0] + weit * w.sin(), mitte[1] + weit * w.cos()]).find(|&o| self.frei(o) && self.sieht(mitte, o)).unwrap_or(mitte)
    }
    /// Is there open ground all along the straight line?
    pub(crate) fn sieht(&self, a: Ort, b: Ort) -> bool {
        self.linie(a, b, false).is_some()
    }
    /// On watch, go round a spring or take the nearest bridge or stepping stones.
    /// Keep these detours out of the shared cache: a carter may ford the brook anywhere.
    pub(crate) fn wachweg(&self, weg: &mut Vec<Ort>, land: &Land, bruecken: &[crate::strasse::Bruecke]) -> bool {
        let trocken = |p| land.trockener_tritt(p, bruecken);
        let gerade = |a: Ort, b: Ort| {
            let n = (abstand(a, b) * 6.).ceil().max(1.) as usize;
            (0..=n).all(|i| trocken([0, 1].map(|j| a[j] + (b[j] - a[j]) * i as f32 / n as f32)))
        };
        if weg.windows(2).all(|p| gerade(p[0], p[1])) {
            return true;
        }
        let (von, nach) = (weg[0], *weg.last().unwrap());
        let (Some(a), Some(b)) = (self.nah(von), self.nah(nach)) else { return false };
        // A march home must not turn into a circuit of the whole valley.
        let weit = crate::strasse::laenge(weg) * 1.35 + 12.;
        let frei = |f: usize, g: usize| {
            let n = self.raster.n();
            let quer = f % n != g % n && f / n != g / n && (self.bach[f / n * n + g % n] || self.bach[g / n * n + f % n]);
            g == b || !quer && !self.bach[g] && !self.bach[f] || gerade(self.raster.ort(f), self.raster.ort(g))
        };
        let Some(spur) = TAFEL.with_borrow_mut(|t| self.finde_ueber(t, a, b, (weit * 25.) as usize, frei)) else { return false };
        let trocken = self.glaetten_ueber(&spur, von, nach, gerade);
        if crate::strasse::laenge(&trocken) > weit {
            return false;
        }
        *weg = trocken;
        true
    }
    pub fn suche(&self, von: Ort, nach: Ort) -> Option<Vec<Ort>> {
        let (start, ziel) = (self.nah(von)?, self.nah(nach)?);
        let ende = if self.frei(nach) { nach } else { self.raster.ort(ziel) };
        if let Some(spur) = self.spuren.get(&(start, ziel)) {
            return Some(self.glaetten(&spur.0, von, ende));
        }
        let spur = TAFEL.with_borrow_mut(|t| self.finde(t, start, ziel))?;
        Some(self.glaetten(&spur, von, ende))
    }
    pub(crate) fn laufweg(&mut self, von: Ort, nach: Ort) -> Option<Vec<Ort>> {
        let (a, b) = (self.nah(von)?, self.nah(nach)?);
        self.merke_spur(a, b);
        let ende = if self.frei(nach) { nach } else { self.raster.ort(b) };
        Some(self.glaetten(&self.spuren.get(&(a, b))?.0, von, ende))
    }
    /// `orte`: what has to stay within reach, doors and places of work. Where a fence would cut one off, it can be stepped over.
    pub(crate) fn umzaeunt(&mut self, zaeune: &[Zaun], orte: &[Ort]) {
        self.zaeune = std::sync::Arc::new(Zaeune::neu(self.raster, zaeune));
        self.sperren = std::sync::Arc::new(zaeune.to_vec());
        // As it was without any fence, for one try after the other.
        let mut roh = vec![];
        zaeune.iter().for_each(|z| self.um_zaun(z, |f| roh.push((f, self.offen[f]))));
        let rand = self.uebergaenge();
        let mut taschen = self.taschen(rand);
        let zu: Vec<Ort> = orte.iter().copied().filter(|&o| self.abgeschnitten(o, &taschen)).collect();
        // Of the fences around it only those give way without which nobody gets there. What is thick stays first: nobody walks through a trestle.
        // The gardens of several houses together may fence in a whole yard: then those further off have to give way too.
        let (mut stehen, mut frei) = (zaeune.to_vec(), 0);
        for weit in [7., 18., 45.] {
            if frei == zu.len() {
                break;
            }
            let nah = |z: &Zaun| zu.iter().any(|&o| kreuzt(o, o, &(z.0, z.1, z.2.map(|l| l + weit))));
            let (mut probe, mut bleibt): (Vec<Zaun>, Vec<Zaun>) = zaeune.iter().partition(|z| nah(z));
            let ohne = self.versuche(&bleibt, &roh);
            // What no fence shuts off no missing fence opens.
            let hilft: Vec<Ort> = zu.iter().copied().filter(|&o| !self.abgeschnitten(o, &ohne)).collect();
            if hilft.len() <= frei {
                continue;
            }
            probe.sort_by(|a, b| b.2[0].min(b.2[1]).total_cmp(&a.2[0].min(a.2[1])));
            for z in probe {
                bleibt.push(z);
                let taschen = self.versuche(&bleibt, &roh);
                if hilft.iter().any(|&o| self.abgeschnitten(o, &taschen)) {
                    bleibt.pop();
                }
            }
            (stehen, frei) = (bleibt, hilft.len());
        }
        if !zu.is_empty() {
            taschen = self.versuche(&stehen, &roh);
        }
        self.zumachen(&taschen);
    }
    pub(crate) fn ummauert(&mut self, mauern: &[Zaun]) {
        self.mauern = std::sync::Arc::new(Zaeune::neu(self.raster, mauern));
    }
    fn versuche(&mut self, zaeune: &[Zaun], roh: &[(usize, u8)]) -> HashSet<usize> {
        self.sperren = std::sync::Arc::new(zaeune.to_vec());
        let offen: &mut [u8] = &mut self.offen;
        roh.iter().for_each(|&(f, o)| offen[f] = o);
        let rand = self.uebergaenge();
        self.taschen(rand)
    }
    /// The same fences on a map made anew.
    pub(crate) fn sperre(&mut self) {
        let rand = self.uebergaenge();
        let taschen = self.taschen(rand);
        self.zumachen(&taschen);
    }
    /// Nobody gets in or out, so nobody is sent there.
    fn zumachen(&mut self, taschen: &HashSet<usize>) {
        for &f in taschen {
            (self.kosten[f], self.offen[f], self.tasche[f]) = (0, 0, true);
        }
        self.hin.take();
    }
    fn abgeschnitten(&self, o: Ort, taschen: &HashSet<usize>) -> bool {
        let mut da = false;
        for (i, j) in (-1..=1).flat_map(|j| (-1..=1).map(move |i| (i as f32, j as f32))) {
            let Some(f) = self.raster.feld([o[0] + i, o[1] + j]).filter(|&f| self.kosten[f] > 0) else { continue };
            if abstand(o, self.raster.ort(f)) < 1.3 && !self.zaeune.quer(o, self.raster.ort(f)) {
                if !taschen.contains(&f) {
                    return false;
                }
                da = true;
            }
        }
        da
    }
    /// Fields from which one gets no further than a yard, starting from those beside a fence.
    fn taschen(&self, rand: Vec<usize>) -> HashSet<usize> {
        const HOF: usize = 500;
        let n = self.raster.n() as i32;
        let (mut weit, mut taschen) = (HashSet::new(), HashSet::new());
        for a in rand {
            if weit.contains(&a) || taschen.contains(&a) {
                continue;
            }
            let (mut da, mut reihe) = (HashSet::from([a]), std::collections::VecDeque::from([a]));
            let mut hinaus = false;
            while let Some(f) = reihe.pop_front() {
                hinaus = da.len() > HOF || weit.contains(&f);
                if hinaus {
                    break;
                }
                reihe
                    .extend(RICHTUNG.iter().enumerate().filter(|(k, _)| self.offen[f] & 1 << k != 0).map(|(_, &[x, y])| (f as i32 + x + y * n) as usize).filter(|&h| da.insert(h)));
            }
            if hinaus { weit.extend(da) } else { taschen.extend(da) }
        }
        taschen
    }
    /// From field to field nobody steps through a fence either, as thin as it may be. Returns the fields that lost a way.
    fn uebergaenge(&mut self) -> Vec<usize> {
        let mut rand = vec![];
        let sperren = self.sperren.clone();
        for z in sperren.iter() {
            let mut hier = vec![];
            self.um_zaun(z, |f| hier.push(f));
            for f in hier {
                let a = self.raster.ort(f);
                let vorher = self.offen[f];
                for (k, [x, y]) in RICHTUNG.into_iter().enumerate() {
                    if self.offen[f] & 1 << k != 0 && streift(a, [a[0] + x as f32, a[1] + y as f32], z) {
                        self.offen[f] &= !(1 << k);
                    }
                }
                if self.offen[f] != vorher {
                    rand.push(f);
                }
            }
        }
        rand
    }
    /// Every field a fence may take a way from.
    fn um_zaun(&self, z: &Zaun, mut was: impl FnMut(usize)) {
        let r = z.2[0].hypot(z.2[1]) * 0.5 + 1.6;
        let von = [z.0[0] - r, z.0[1] - r];
        let n = (2. * r).ceil() as usize;
        (0..=n).flat_map(|j| (0..=n).map(move |i| (i, j))).filter_map(|(i, j)| self.raster.feld([von[0] + i as f32, von[1] + j as f32])).for_each(&mut was);
    }
    pub(crate) fn pforten(&mut self, eng: Vec<Ort>, gelaender: Vec<Zaun>) {
        if self.eng != eng || self.gelaender != gelaender {
            (self.eng, self.gelaender, self.wagen) = (eng, gelaender, None);
        }
    }
    pub(crate) fn fuer_wagen(&mut self) -> &mut Self {
        if self.wagen.is_none() {
            let (raster, n) = (self.raster, self.raster.n());
            // Water, cliff and wall alike: a wheel has no business next to them. The wagon cuts the corners its ox goes round.
            let nah: Vec<u8> = self.kosten.iter().map(|&k| if k == 0 { 70 } else { (k > 50) as u8 * 24 + (k > BAUM) as u8 * 21 }).collect();
            let zu: Vec<u8> = self.kosten.iter().map(|&k| (k == 0) as u8 * 14).collect();
            let knapp = um_eins(&zu, n);
            let knapp = um_eins(&knapp, n);
            let fern: Vec<u8> = um_eins(&knapp, n).into_iter().map(|w| w * 3 / 4).collect();
            let mut teuer: Vec<u8> = um_eins(&nah, n).into_iter().zip(knapp).zip(fern).map(|((a, b), c)| a.max(b).max(c)).collect();
            // The cover is as high as the boughs hang low: it keeps clear of the crown and not only of the trunk.
            let mut krone: Vec<u8> = self.kosten.iter().map(|&k| (k > BAUM) as u8).collect();
            for t in [UNTER_AESTEN, UNTER_AESTEN, AN_AESTEN] {
                krone = um_eins(&krone, n);
                teuer.iter_mut().zip(&krone).filter(|(_, k)| **k > 0).for_each(|(a, _)| *a = (*a).max(t));
            }
            // Wheels belong on the road. Where nobody has trodden anything down they sink in and the ox labours.
            for ((t, &k), &g) in teuer.iter_mut().zip(&*self.kosten).zip(&*self.grund) {
                let wiese = 15. + g as f32 * 0.1;
                if k > 0 && k as f32 + 2. > wiese {
                    *t = t.saturating_add(WIESE);
                }
            }
            let um = |p: Ort, r: i32| (-r..=r).flat_map(move |j| (-r..=r).filter_map(move |i| raster.feld([p[0] + i as f32, p[1] + j as f32])));
            for &p in &self.eng {
                um(p, 3).filter(|&f| abstand(raster.ort(f), p) < 2.6).for_each(|f| teuer[f] = u8::MAX);
            }
            for z in &self.gelaender {
                for f in um(z.0, (z.2[0] / 2.).ceil() as i32 + 1).filter(|&f| kreuzt(raster.ort(f), raster.ort(f), z)) {
                    teuer[f] = teuer[f].max(30);
                }
            }
            // To a wagon the parapet itself is as thick as a wheel is wide. Beside water every field is dear: only the dearest of all keeps it in the middle.
            let mut pfeiler: Vec<Zaun> = self.gelaender.iter().map(|z| (z.0, z.1, [z.2[0] - VOR_DER_BRUECKE + 0.2, 0.8])).collect();
            // Leave room for the wheels when cutting a corner. Like bridge piers these remain
            // passable at high cost if a narrow approach is the only way to the store.
            pfeiler.extend(self.sockel.iter().map(|&(_, (o, d, mass))| (o, d, mass.map(|l| l + 1.4))));
            let mut offen = self.offen.clone();
            for z in &pfeiler {
                for f in um(z.0, (z.2[0].hypot(z.2[1]) / 2.).ceil() as i32 + 2) {
                    let a = raster.ort(f);
                    if kreuzt(a, a, z) {
                        teuer[f] = u8::MAX;
                        continue;
                    }
                    for (k, [x, y]) in RICHTUNG.into_iter().enumerate() {
                        let b = [a[0] + x as f32, a[1] + y as f32];
                        if kreuzt(a, b, z) && !kreuzt(b, b, z) {
                            offen[f] &= !(1 << k);
                        }
                    }
                }
            }
            let kosten: Vec<u8> = self.kosten.iter().zip(&teuer).map(|(&k, &t)| if k == 0 { 0 } else { k.saturating_add(t) }).collect();
            let zaeune = std::sync::Arc::new(self.zaeune.mit(raster, &pfeiler));
            self.wagen = Some(Box::new(Self { stand: 0, kosten: kosten.into(), offen, zaeune, eng: vec![], gelaender: vec![], ..self.nackt() }));
        }
        self.wagen.as_mut().unwrap()
    }
    pub(crate) fn vormerken(&mut self, von: Ort, nach: Ort) {
        if let (Some(a), Some(b)) = (self.nah(von), self.nah(nach)) {
            self.merke_spur(a, b);
        }
    }
    fn merke_spur(&mut self, a: usize, b: usize) {
        if !self.spuren.contains_key(&(a, b)) {
            if let Some(spur) = TAFEL.with_borrow_mut(|t| self.finde(t, a, b).map(|s| (s, t.gesehen))) {
                self.spuren.insert((a, b), spur);
            }
        }
    }
    fn finde(&self, t: &mut Tafel, start: usize, ziel: usize) -> Option<Spur> {
        self.finde_ueber(t, start, ziel, usize::MAX, |_, _| true)
    }
    fn finde_ueber(&self, t: &mut Tafel, start: usize, ziel: usize, bis: usize, erlaubt: impl Fn(usize, usize) -> bool) -> Option<Spur> {
        let raster = self.raster;
        let felder = raster.felder();
        let [zx, zy] = raster.xz(ziel);
        let schaetze = |f: usize| {
            let [x, y] = raster.xz(f);
            let (dx, dy) = (x.abs_diff(zx) as u32, y.abs_diff(zy) as u32);
            dx.max(dy) * 10 + dx.min(dy) * 4
        };
        let (Some(kosten), Some(richtungen)) = (self.kosten.get(..felder), self.offen.get(..felder)) else { return None };
        if t.feld.len() < felder {
            t.feld.resize(felder, Eintrag::default());
        }
        // The slate is wiped by counting up, not by writing every field.
        t.nr = t.nr.wrapping_add(1);
        if t.nr == 0 {
            t.feld.fill(Eintrag::default());
            t.faecher.clear();
            t.nr = 1;
        }
        let Tafel { feld, faecher, nr, gesehen, felder: zahl } = t;
        let feld = &mut feld[..felder];
        let nr = *nr;
        *gesehen = Kacheln::default();
        gesehen.umkreis(raster, start);
        let mut wert = schaetze(start) as usize;
        feld[start] = Eintrag { lauf: nr, gut: 0, her: 0, wert: wert as u32 };
        let mut ende_fach = wert;
        if faecher.len() <= wert {
            faecher.resize_with(wert + 256, Default::default);
        }
        faecher[wert].0 = nr;
        faecher[wert].1.clear();
        faecher[wert].1.push(start as u32);
        let w = raster.n() as u32;
        let richtung: [u32; 8] = [1, 1u32.wrapping_neg(), w, w.wrapping_neg(), w + 1, 1u32.wrapping_sub(w), w - 1, w.wrapping_neg().wrapping_sub(1)];
        while wert <= ende_fach && wert <= bis {
            let (lauf_nr, fach) = &mut faecher[wert];
            let Some(f) = (if *lauf_nr == nr { fach.pop() } else { None }) else {
                wert += 1;
                continue;
            };
            let f = f as usize;
            if f == ziel {
                break;
            }
            let g = feld[f].gut;
            if wert as u32 > feld[f].wert {
                continue;
            }
            *zahl += 1;
            let mut offen = richtungen[f];
            while offen != 0 {
                let i = offen.trailing_zeros() as usize;
                offen &= offen - 1;
                let h = (f as u32).wrapping_add(richtung[i & 7]) as usize;
                let k = kosten[h];
                let neu = g + if i >= 4 { SCHRAEG[k as usize] as u32 } else { k as u32 };
                let e = &mut feld[h];
                if (e.lauf != nr || neu < e.gut) && erlaubt(f, h) {
                    let k = neu + schaetze(h);
                    *e = Eintrag { lauf: nr, gut: neu, her: f as u32, wert: k };
                    gesehen.setze(raster, h);
                    let k = k as usize;
                    if k >= faecher.len() {
                        faecher.resize_with(k + 256, Default::default);
                    }
                    let (lauf_nr, fach) = &mut faecher[k];
                    if *lauf_nr != nr {
                        *lauf_nr = nr;
                        fach.clear();
                    }
                    fach.push(h as u32);
                    wert = wert.min(k);
                    ende_fach = ende_fach.max(k);
                }
            }
        }
        if feld[ziel].lauf != nr {
            return None;
        }
        let mut f = ziel;
        let mut felder = vec![(f, feld[f].gut)];
        while f != start {
            f = feld[f].her as usize;
            felder.push((f, feld[f].gut));
        }
        felder.reverse();
        Some(felder)
    }
    fn glaetten(&self, felder: &[(usize, u32)], von: Ort, ende: Ort) -> Vec<Ort> {
        self.glaetten_ueber(felder, von, ende, |_, _| true)
    }
    fn glaetten_ueber(&self, felder: &[(usize, u32)], von: Ort, ende: Ort, erlaubt: impl Fn(Ort, Ort) -> bool) -> Vec<Ort> {
        // Straight lines wherever they are not dearer than the way over the fields.
        let mut punkte = vec![von];
        let mut k = 0;
        while k + 1 < felder.len() {
            let a = if k == 0 { von } else { self.raster.ort(felder[k].0) };
            let mut m = (k + 24).min(felder.len() - 1);
            // What the way over the fields goes round, the straight line does not cut through.
            let teuer = (k + 1..m).find(|&i| self.kosten[felder[i].0] > 50).unwrap_or(m);
            while m > k + 1 {
                let feld = (felder[m].1 - felder[k].1) as f32;
                if self.linie(a, self.raster.ort(felder[m].0), m <= teuer).is_some_and(|l| l <= feld * 1.03 + 2.) && erlaubt(a, self.raster.ort(felder[m].0)) {
                    break;
                }
                m -= 1;
            }
            // The first step may lead askew over a trestle, though the way from field to field goes past it: then first to the middle of one's own field.
            let hier = self.raster.ort(felder[0].0);
            if k == 0 && self.zaeune.quer(von, self.raster.ort(felder[m].0)) && !self.zaeune.quer(von, hier) && !self.zaeune.quer(hier, self.raster.ort(felder[m].0)) {
                punkte.push(hier);
            }
            k = m;
            punkte.push(self.raster.ort(felder[k].0));
        }
        // The middle of the last field is left out, unless the straight way to the goal cuts a corner.
        let vor = punkte.get(punkte.len().wrapping_sub(2)).copied();
        if vor.is_some_and(|v| erlaubt(v, ende) && if felder.len() < 3 && !self.frei(v) { !self.zaeune.quer(v, ende) } else { self.linie(v, ende, false).is_some() }) {
            punkte.pop();
        }
        punkte.push(ende);
        punkte
    }
}

/// A wall askew closes fields that touch at their corners only: the straight line slipped through, the search did not, and people went to and fro before it.
#[test]
fn durch_die_schraege_mauer_sieht_keiner() {
    let mut k = crate::Welt::neu(1).karte;
    let f = k.raster.feld([20.5, 20.5]).unwrap();
    for j in 0..12 {
        for i in 0..12 {
            k.kosten[f - 6 * 256 - 6 + j * 256 + i] = if i + j == 11 { 0 } else { 10 };
        }
    }
    for i in 0..60 {
        let [x, y] = [14.6 + i as f32 * 0.07, 14.9 + (i % 7) as f32 * 0.3];
        let (a, b) = ([x, y], [40. - x - 0.03 * (i % 11) as f32, 40.2 - y]);
        assert!(!k.sieht(a, b) && !k.sieht(b, a), "{a:?} {b:?}");
        // Beside a single corner there is still a way.
        assert!(k.sieht([x, y], [x + 2., y + 0.5]));
    }
}
#[test]
fn dieselbe_spur_hat_verschiedene_endpunkte() {
    let mut w = crate::Welt::neu(1);
    let k = &mut w.karte;
    let a = k.raster.ort(k.nah(w.bauten[0].tuer()).unwrap());
    let b = k.raster.ort(k.nah(w.bauten[1].tuer()).unwrap());
    let (von, nach) = ([a[0] + 0.1, a[1]], [b[0], b[1] - 0.2]);
    let vorher = k.suche(von, nach).unwrap();
    k.laufweg(a, b).unwrap();
    assert_eq!(k.laufweg(von, nach).unwrap(), vorher);
    assert_eq!(k.spuren.len(), 1);
    // Nothing has changed: the route is still good.
    k.auffrischen(&w.land);
    assert_eq!(k.spuren.len(), 1);
    // A path far away does not matter, one along the way does.
    let weit = (0..k.raster.felder()).find(|&f| k.kosten[f] > 8 && w.land.belag[f] == 0 && abstand(k.raster.ort(f), a) > 90. && abstand(k.raster.ort(f), b) > 90.).unwrap();
    w.land.pfad[weit] = 1. - w.land.pfad[weit].round();
    k.auffrischen(&w.land);
    assert_eq!(k.spuren.len(), 1);
    let nah = k.nah(b).unwrap();
    w.land.pfad[nah] = 1. - w.land.pfad[nah].round();
    k.auffrischen(&w.land);
    assert!(k.spuren.is_empty());
}

/// `postenplatz` relies on it.
#[test]
fn was_offen_ist_erreicht_man_auch() {
    let mut welten: Vec<_> = [0, 1, 2, 5001, 5004].map(crate::Welt::neu).into();
    welten.push(crate::Welt::gross(5003));
    for mut w in welten {
        for _ in 0..40 {
            w.schritt();
        }
        let hin = w.karte.von_hier(w.bauten[0].tuer());
        let zu = hin.iter().zip(&w.karte.kosten).filter(|(h, k)| **h != (**k > 0)).count();
        assert_eq!(zu, 0, "{}", w.saat);
    }
}
#[test]
fn geflutet_wird_wie_feld_fuer_feld() {
    let n = 256;
    let mut z = crate::Zufall(5);
    for dichte in [0.2, 0.35, 0.45] {
        let mut frei: Vec<bool> = (0..n * n).map(|_| z.zahl() > dichte).collect();
        let a = z.unter(n * n);
        frei[a] = true;
        let (mut da, mut stapel) = (vec![false; n * n], vec![a]);
        da[a] = true;
        while let Some(f) = stapel.pop() {
            for h in [f.wrapping_sub(1), f + 1, f.wrapping_sub(n), f + n] {
                if h < n * n && (h / n == f / n || h % n == f % n) && frei[h] && !da[h] {
                    da[h] = true;
                    stapel.push(h);
                }
            }
        }
        assert!(fluten(&frei, n, a) == da, "{dichte}");
    }
}

/// The bank round a levelled square reaches furthest at its corners. There the map kept the old slope, and only a loaded save knew the new one.
#[test]
fn wo_umgegraben_ist_stimmt_die_neigung() {
    let mut w = crate::Welt::neu(1);
    let mut gegraben = 0;
    for k in 0..60 {
        let (r, v) = (30. + k as f32, k as f32 * 2.399);
        let id = w.stelle_hin(crate::Art::Marktplatz, [r * v.sin(), r * v.cos()], k as f32 * 0.4);
        w.karte_pruefen();
        let soll = |w: &crate::Welt| (0..w.land.felder()).map(|f| Karte::boden(&w.land, f)).collect::<Vec<_>>();
        let falsch: Vec<Ort> = soll(&w).iter().zip(&w.karte.grund).enumerate().filter(|(_, (a, b))| a != b).map(|(f, _)| w.land.ort(f)).collect();
        assert!(falsch.is_empty(), "{k}: {falsch:?} um {:?}", w.bau(id).unwrap().ort);
        gegraben = w.land.gestalt;
    }
    assert!(gegraben > 20, "{gegraben}");
}

/// Close to a fence, with the town wall behind one's back: the way must not start beyond the wall.
#[test]
fn am_zaun_beginnt_der_weg_nicht_hinter_der_mauer() {
    let mut k = crate::Welt::neu(1).karte;
    k.spuren.clear();
    k.kosten.iter_mut().for_each(|c| *c = 15);
    for j in -20..20 {
        k.kosten[k.raster.feld([56.5, j as f32 + 0.5]).unwrap()] = 0;
    }
    k.offen = Karte::richtungen(&k.kosten, 256).into();
    k.umzaeunt(&[([55.5, 0.], std::f32::consts::FRAC_PI_2, [6., 0.12])], &[]);
    for (x, z) in (0..10).flat_map(|i| (0..20).map(move |j| (55.02 + 0.1 * i as f32, 0.05 * j as f32))) {
        let f = k.raster.ort(k.nah([x, z]).unwrap());
        assert!(f[0] < 56., "von {:?} nach {f:?}", [x, z]);
    }
}

/// A new field with its fence has closed the strip before the town wall: whoever still stands there steps over the fence and not through the wall.
#[test]
fn aus_der_tasche_geht_es_ueber_den_zaun() {
    let mut k = crate::Welt::neu(1).karte;
    k.spuren.clear();
    k.kosten.iter_mut().for_each(|c| *c = 15);
    for j in -20..20 {
        k.kosten[k.raster.feld([56.5, j as f32 + 0.5]).unwrap()] = 0;
        for f in [57.5, 58.5].map(|x| k.raster.feld([x, j as f32 + 0.5]).unwrap()) {
            k.kosten[f] = 0;
            k.tasche[f] = true;
        }
    }
    k.zaeune = std::sync::Arc::new(Zaeune::neu(k.raster, &[([59.1, 0.], std::f32::consts::FRAC_PI_2, [30., 0.12])]));
    for j in 0..20 {
        let p = [57.05 + 0.04 * j as f32, 0.3 * j as f32];
        let f = k.raster.ort(k.nah(p).unwrap());
        assert!(f[0] > 59., "von {p:?} nach {f:?}");
    }
}

/// Corn lies deep in a field along the town wall: the way there ends at the open side of the field, even if the ground behind the wall is nearer.
#[test]
fn ins_feld_an_der_mauer_geht_es_nicht_von_aussen() {
    let mut k = crate::Welt::neu(1).karte;
    k.spuren.clear();
    k.kosten.iter_mut().for_each(|c| *c = 15);
    for (x, j) in (44..57).flat_map(|x| (-20..20).map(move |j| (x, j))) {
        k.kosten[k.raster.feld([x as f32 + 0.5, j as f32 + 0.5]).unwrap()] = 0;
    }
    let ziel = [52.3, 0.4];
    assert!(k.raster.ort(k.nah(ziel).unwrap())[0] > 57.);
    k.ummauert(&[([56.5, 0.], std::f32::consts::FRAC_PI_2, [40., 0.2])]);
    assert!(k.raster.ort(k.nah(ziel).unwrap())[0] < 44.);
}

/// At the rim of the valley the nearest field is the one somebody stands on, or the way begins with a step back, again and again.
#[test]
fn am_rand_des_tals_beginnt_der_weg_wo_man_steht() {
    let k = crate::Welt::neu(1).karte;
    let mut zahl = 0;
    for f in (0..k.raster.felder()).filter(|&f| k.kosten[f] > 0 && k.raster.xz(f).iter().any(|&q| !(2..=253).contains(&q))) {
        assert_eq!(k.nah(k.raster.ort(f)), Some(f), "{:?}", k.raster.ort(f));
        zahl += 1;
    }
    assert!(zahl > 100, "{zahl}");
}
#[cfg(test)]
mod proben {
    use super::*;
    /// The gardens of several houses closed off a yard of twelve metres with two doors in it: everybody who wanted home stood before the fence for days.
    #[test]
    fn auch_ein_grosser_hof_bleibt_offen() {
        let land = &crate::Welt::neu(7).land;
        let eben = |o: Ort| (-12..=12).all(|j| (-12..=12).all(|i| land.feld([o[0] + i as f32, o[1] + j as f32]).is_some_and(|f| !land.fels[f] && Karte::boden(land, f) != 255)));
        let mitte = (0..1600).map(|k| [(k % 40) as f32 * 4. - 79.5, (k / 40) as f32 * 4. - 79.5]).find(|&o| eben(o)).unwrap();
        let ring =
            |r: f32| [[0., -r], [0., r], [-r, 0.], [r, 0.]].map(|d| ([mitte[0] + d[0], mitte[1] + d[1]], 0., if d[0] == 0. { [2. * r + 0.2, 0.1] } else { [0.1, 2. * r + 0.2] }));
        for r in [2.3, 6.3, 10.3] {
            let mut karte = Karte::neu(land, &vec![false; land.felder()], Karte::default());
            karte.umzaeunt(&ring(r), &[mitte]);
            let weg = karte.suche([mitte[0] - 16., mitte[1]], mitte).unwrap();
            let bis = abstand(*weg.last().unwrap(), mitte);
            assert!(bis < 1.3, "Hof von {r} m: der Weg endet {bis} m davor");
            assert_eq!(karte.sperren.len(), 3, "mehr Zäune als nötig weg");
        }
    }
}

#[test]
fn wache_am_bach_nimmt_die_furt_oder_die_bruecke() {
    let mut w = crate::Welt::probeland(4, None);
    let k = &mut w.karte;
    let land = &mut w.land;
    let n = k.raster.felder();
    land.bach = vec![0; n].into();
    land.laeufe = Default::default();
    for f in 0..n {
        let [x, _] = k.raster.ort(f);
        if (-26. ..-23.).contains(&x) {
            land.bach[f] = 160;
        }
        k.kosten[f] = 15;
    }
    k.bach = Karte::baeche(land).into();
    k.offen = Karte::richtungen(&k.kosten, k.raster.n()).into();
    for decke in [None, Some(crate::Decke::Kies)] {
        let b = crate::strasse::Bruecke { von: [-27., 48.5], nach: [-22., 48.5], decke, hoch: [0.; 2], quer: [0.; 2] };
        for mut p in [vec![[-34., 42.], [-14., 42.]], vec![[-14., 42.], [-34., 42.]]] {
            k.wachweg(&mut p, land, &[b]);
            let l = crate::strasse::laenge(&p);
            let mut ueber = false;
            for i in 0..=(l * 10.) as usize {
                let o = crate::strasse::punkt(&p, i as f32 / 10.).0;
                if land.im_bach(o) {
                    ueber = true;
                    assert!(b.hoehe(o).is_some() || (o[1] - 48.5).abs() < 0.62, "{o:?} {p:?}");
                }
            }
            assert!(ueber);
        }
    }
    // An old save without stones here must not send the troop all the way to a distant ford.
    let mut p = vec![[-34., 42.], [-14., 42.]];
    w.bruecken = vec![crate::strasse::Bruecke { von: [-27., 85.5], nach: [-22., 85.5], decke: None, hoch: [0.; 2], quer: [0.; 2] }];
    w.wachweg(&mut p);
    assert!(crate::strasse::laenge(&p) < 30.);
    assert!(w.land.trockener_tritt([-24., 42.], &w.bruecken));
    assert_eq!(w.bruecken.len(), 2);
    w.wachweg(&mut p);
    assert_eq!(w.bruecken.len(), 2);
}

/// Behind the wall it is three steps on as well, and a walk round the whole valley.
#[test]
fn daneben_heisst_diesseits_der_mauer() {
    let mut w = crate::Welt::neu(1);
    let mitte = (0..4000)
        .map(|k| [(k % 63) as f32 * 2. - 62.5, (k / 63) as f32 * 2. - 62.5])
        .find(|&p| (0..49).all(|i| w.karte.frei([p[0] + (i % 7) as f32 - 3., p[1] + (i / 7) as f32 - 3.])))
        .unwrap();
    for j in -3..=3 {
        let f = w.karte.raster.feld([mitte[0] + 2., mitte[1] + j as f32]).unwrap();
        w.karte.kosten[f] = 0;
    }
    for k in 0..16 {
        let o = w.karte.neben(mitte, 3., k as f32 * std::f32::consts::TAU / 16.);
        assert!(w.karte.frei(o) && w.karte.sieht(mitte, o) && o[0] < mitte[0] + 2., "{k}: {o:?} von {mitte:?}");
        assert!(abstand(mitte, o) > 2.5, "{k}: {o:?} steht in der Mitte");
    }
}
