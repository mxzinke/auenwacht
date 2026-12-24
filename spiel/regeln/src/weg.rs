//! Finding the way: over grass, better over paths, never through walls or water.
use crate::land::{Land, N};
use crate::{Ort, abstand};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// What a step onto each field costs in tenths, 0 where nobody can walk.
#[derive(Clone, Default)]
pub struct Karte {
    pub kosten: Vec<u8>,
    /// Slope and water never change, so they are looked up once: 255 is closed.
    grund: Vec<u8>,
    fels: Vec<bool>,
    /// Fields with cabbages on them: nobody lingers there, and it takes some hurry to cross one.
    pub(crate) beet: Vec<usize>,
    /// One bit per open direction, including the two corners of a diagonal.
    offen: Vec<u8>,
    /// Share grid routes until the next cost update. The exact endpoints still vary.
    spuren: HashMap<(usize, usize), Spur>,
    /// The same ground for a cart, that keeps clear of walls and trunks where there is room. Made when the first one sets out.
    wagen: Option<Box<Karte>>,
}
/// A trunk is worth a detour of several fields.
const BAUM: u8 = 100;
const BEET: u8 = 60;
type Spur = Vec<(usize, u32)>;
#[derive(Clone, Copy, Default)]
struct Eintrag {
    lauf: u32,
    gut: u32,
    her: u32,
    wert: u32,
}
#[derive(Default)]
struct Tafel {
    feld: Vec<Eintrag>,
    // Group equal A* scores. Within a group the lowest field still wins.
    faecher: Vec<(u32, BinaryHeap<Reverse<usize>>)>,
    nr: u32,
}
thread_local!(static TAFEL: std::cell::RefCell<Tafel> = std::cell::RefCell::default());
fn fluten(frei: &[bool], a: usize) -> Vec<bool> {
    let mut da = vec![false; N * N];
    let mut stapel = vec![a];
    da[a] = true;
    while let Some(f) = stapel.pop() {
        for h in [f.wrapping_sub(1), f + 1, f.wrapping_sub(N), f + N] {
            if h < N * N && (h / N == f / N || h % N == f % N) && frei[h] && !da[h] {
                da[h] = true;
                stapel.push(h);
            }
        }
    }
    da
}
impl Karte {
    pub fn neu(land: &Land, wand: &[bool], alt: Karte) -> Self {
        let mut grund = alt.grund;
        if grund.is_empty() {
            grund = (0..N * N)
                .map(|f| {
                    let p = Land::ort(f);
                    let steil = land.steil(p);
                    if land.nass(p) || steil > 0.95 { 255 } else { (steil * 260.) as u8 }
                })
                .collect();
        }
        let mut kosten: Vec<u8> = (0..N * N).map(|f| (!wand[f] && !land.fels[f] && grund[f] != 255) as u8).collect();
        // Pockets nobody can leave or reach do not count as ground.
        let mut teil = vec![0u32; N * N];
        let (mut nr, mut groesste, mut stapel) = (0, (0, 0), vec![]);
        for f in 0..N * N {
            if kosten[f] == 0 || teil[f] != 0 {
                continue;
            }
            nr += 1;
            let mut n = 0;
            stapel.push(f);
            // Flood a whole horizontal span at once. Above and below it,
            // a single seed per connected stretch suffices.
            while let Some(f) = stapel.pop() {
                if teil[f] != 0 {
                    continue;
                }
                let (mut l, mut r) = (f, f + 1);
                while l % N > 0 && kosten[l - 1] != 0 {
                    l -= 1;
                }
                while r % N > 0 && kosten[r] != 0 {
                    r += 1;
                }
                n += r - l;
                teil[l..r].fill(nr);
                for a in [l.wrapping_sub(N), l + N] {
                    if a >= N * N {
                        continue;
                    }
                    let mut offen = false;
                    for k in a..a + (r - l) {
                        let frei = kosten[k] != 0 && teil[k] == 0;
                        if frei && !offen {
                            stapel.push(k);
                        }
                        offen = frei;
                    }
                }
            }
            if n > groesste.0 {
                groesste = (n, nr);
            }
        }
        for f in 0..N * N {
            if teil[f] != groesste.1 {
                kosten[f] = 0;
            }
        }
        let mut karte = Self { offen: Self::richtungen(&kosten), kosten, fels: land.fels.clone(), beet: alt.beet, grund, spuren: HashMap::new(), wagen: None };
        karte.auffrischen(land);
        karte
    }
    fn richtungen(kosten: &[u8]) -> Vec<u8> {
        let kosten = |k: std::ops::Range<usize>| kosten[k].iter().map(|&k| (k > 0) as u8);
        let fuelle = |z: &mut [u8; N + 2], k: std::ops::Range<usize>| z[1..=N].iter_mut().zip(kosten(k)).for_each(|(z, k)| *z = k);
        let mut offen = vec![0; N * N];
        // A zero border lets the same loop handle the four edges.
        let mut rand = [[0u8; N + 2]; 3];
        for j in 0..N {
            if j == 0 {
                fuelle(&mut rand[1], 0..N);
            }
            if j + 1 < N {
                fuelle(&mut rand[2], (j + 1) * N..(j + 2) * N);
            } else {
                rand[2].fill(0);
            }
            let [oben, mitte, unten] = &rand;
            let zeile = &mut offen[j * N..(j + 1) * N];
            for i in 1..=N {
                let (r, l, u, o) = (mitte[i + 1], mitte[i - 1], unten[i], oben[i]);
                let gerade = r | l << 1 | u << 2 | o << 3;
                let schraeg = (r & u & unten[i + 1]) << 4 | (r & o & oben[i + 1]) << 5 | (l & u & unten[i - 1]) << 6 | (l & o & oben[i - 1]) << 7;
                zeile[i - 1] = if mitte[i] == 0 { 0 } else { gerade | schraeg };
            }
            rand.rotate_left(1);
        }
        offen
    }
    /// The same map with these fields closed as well.
    pub(crate) fn ohne(&self, zu: &[bool]) -> Self {
        let mut kosten = self.kosten.clone();
        kosten.iter_mut().zip(zu).filter(|x| *x.1).for_each(|x| *x.0 = 0);
        Self { offen: Self::richtungen(&kosten), kosten, fels: self.fels.clone(), beet: self.beet.clone(), grund: self.grund.clone(), spuren: HashMap::new(), wagen: None }
    }
    /// All fields one gets to from here if these are walls, and whether that goal is among them.
    pub(crate) fn erreicht(&self, wand: &[bool], von: Ort, nach: Ort) -> (Vec<bool>, bool) {
        let geht = |f: usize| !wand[f] && self.grund.get(f).is_some_and(|&g| g != 255) && !self.fels.get(f).is_some_and(|&x| x);
        let frei: Vec<bool> = (0..N * N).map(geht).collect();
        let (Some(a), z) = (self.nah_in(&frei, von), self.nah_in(&frei, nach)) else { return (vec![false; N * N], false) };
        let da = fluten(&frei, a);
        let gut = z.is_some_and(|z| da[z]);
        (da, gut)
    }
    /// All fields somebody gets to on this map.
    pub(crate) fn von_hier(&self, von: Ort) -> Vec<bool> {
        let frei: Vec<bool> = self.kosten.iter().map(|&k| k > 0).collect();
        self.nah_in(&frei, von).map_or_else(|| vec![false; N * N], |a| fluten(&frei, a))
    }
    /// The nearest of these fields.
    pub(crate) fn nah_in(&self, frei: &[bool], p: Ort) -> Option<usize> {
        let mut gut: Option<(f32, usize)> = None;
        for j in -6..=6 {
            for i in -6..=6 {
                if let Some(f) = Land::feld([p[0] + i as f32, p[1] + j as f32]).filter(|&f| frei[f]) {
                    let d = abstand(Land::ort(f), p);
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
        self.spuren.clear();
        self.wagen = None;
        let Self { kosten, grund, beet, .. } = self;
        for f in 0..N * N {
            if kosten[f] == 0 {
                continue;
            }
            kosten[f] = (15. + grund[f] as f32 * 0.1 - 4. * land.pfad[f] - [0., 1.5, 3.][land.belag[f] as usize] + if land.im_bach(Land::ort(f)) && land.belag[f] == 0 { 9. } else { 0. }) as u8;
        }
        for &f in beet.iter() {
            if kosten[f] > 0 {
                kosten[f] = kosten[f].saturating_add(BEET);
            }
        }
        for b in &land.baeume {
            if let (Some(f), true) = (Land::feld(b.ort), b.gefaellt.is_none() && b.wuchs > 0.3) {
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
        Land::feld(p).is_some_and(|f| self.kosten[f] > 0)
    }
    /// Free, and nobody's cabbages.
    pub fn gut(&self, p: Ort) -> bool {
        self.frei(p) && Land::feld(p).is_some_and(|f| !self.beet.contains(&f))
    }
    /// The nearest field one can stand on.
    pub fn nah(&self, p: Ort) -> Option<usize> {
        let q = [p[0].clamp(-126., 126.), p[1].clamp(-126., 126.)];
        for r in 0..14i32 {
            let mut gut: Option<(f32, usize)> = None;
            for j in -r..=r {
                for i in -r..=r {
                    if i.abs().max(j.abs()) != r {
                        continue;
                    }
                    if let Some(f) = Land::feld([q[0] + i as f32, q[1] + j as f32]).filter(|&f| self.kosten[f] > 0) {
                        let d = abstand(Land::ort(f), q);
                        if gut.is_none_or(|g| d < g.0) {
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
    /// The dearness of the straight line, or none if something is in the way.
    fn linie(&self, a: Ort, b: Ort) -> Option<f32> {
        let l = abstand(a, b);
        let n = (l / 0.4).ceil().max(1.) as usize;
        let mut summe = 0.;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let k = self.kosten[Land::feld([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t])?];
            if k == 0 {
                return None;
            }
            summe += k as f32;
        }
        Some(summe / (n + 1) as f32 * l)
    }
    pub fn suche(&self, von: Ort, nach: Ort) -> Option<Vec<Ort>> {
        let (start, ziel) = (self.nah(von)?, self.nah(nach)?);
        let ende = if self.frei(nach) { nach } else { Land::ort(ziel) };
        if let Some(spur) = self.spuren.get(&(start, ziel)) {
            return Some(self.glaetten(spur, von, ende));
        }
        let spur = TAFEL.with_borrow_mut(|t| self.finde(t, start, ziel))?;
        Some(self.glaetten(&spur, von, ende))
    }
    pub(crate) fn laufweg(&mut self, von: Ort, nach: Ort) -> Option<Vec<Ort>> {
        let (a, b) = (self.nah(von)?, self.nah(nach)?);
        self.merke_spur(a, b);
        let ende = if self.frei(nach) { nach } else { Land::ort(b) };
        Some(self.glaetten(self.spuren.get(&(a, b))?, von, ende))
    }
    pub(crate) fn fuer_wagen(&mut self) -> &mut Self {
        let Self { kosten, offen, grund, fels, beet, wagen, .. } = self;
        wagen.get_or_insert_with(|| {
            let mut teuer = vec![0u8; N * N];
            for f in 0..N * N {
                // Water, cliff and wall alike: a wheel has no business next to them.
                let (eng, weit) = if kosten[f] == 0 {
                    (70, 14)
                } else if kosten[f] > BAUM {
                    (45, 0)
                } else {
                    continue;
                };
                let (x, y) = (f % N, f / N);
                for j in y.saturating_sub(2)..(y + 3).min(N) {
                    for i in x.saturating_sub(2)..(x + 3).min(N) {
                        let t = &mut teuer[j * N + i];
                        *t = (*t).max(if i.abs_diff(x).max(j.abs_diff(y)) < 2 { eng } else { weit });
                    }
                }
            }
            let kosten = kosten.iter().zip(&teuer).map(|(&k, &t)| if k == 0 { 0 } else { k.saturating_add(t) }).collect();
            Box::new(Self { kosten, offen: offen.clone(), grund: grund.clone(), fels: fels.clone(), beet: beet.clone(), spuren: HashMap::new(), wagen: None })
        })
    }
    pub(crate) fn vormerken(&mut self, von: Ort, nach: Ort) {
        if let (Some(a), Some(b)) = (self.nah(von), self.nah(nach)) {
            self.merke_spur(a, b);
        }
    }
    fn merke_spur(&mut self, a: usize, b: usize) {
        if !self.spuren.contains_key(&(a, b)) {
            if let Some(spur) = TAFEL.with_borrow_mut(|t| self.finde(t, a, b)) {
                self.spuren.insert((a, b), spur);
            }
        }
    }
    fn finde(&self, t: &mut Tafel, start: usize, ziel: usize) -> Option<Spur> {
        let schaetze = |f: usize| {
            let (dx, dy) = ((f % N).abs_diff(ziel % N) as u32, (f / N).abs_diff(ziel / N) as u32);
            dx.max(dy) * 10 + dx.min(dy) * 4
        };
        // The slate is wiped by counting up, not by writing 65,000 fields.
        if t.feld.is_empty() {
            t.feld.resize(N * N, Eintrag::default());
        }
        t.nr = t.nr.wrapping_add(1);
        if t.nr == 0 {
            t.feld.fill(Eintrag::default());
            t.faecher.clear();
            t.nr = 1;
        }
        let Tafel { feld, faecher, nr } = t;
        let nr = *nr;
        let mut wert = schaetze(start) as usize;
        feld[start] = Eintrag { lauf: nr, gut: 0, her: 0, wert: wert as u32 };
        let mut ende_fach = wert;
        if faecher.len() <= wert {
            faecher.resize_with(wert + 256, Default::default);
        }
        faecher[wert].0 = nr;
        faecher[wert].1.clear();
        faecher[wert].1.push(Reverse(start));
        while wert <= ende_fach {
            let (lauf_nr, fach) = &mut faecher[wert];
            let Some(Reverse(f)) = (if *lauf_nr == nr { fach.pop() } else { None }) else {
                wert += 1;
                continue;
            };
            if f == ziel {
                break;
            }
            let g = feld[f].gut;
            if wert as u32 > feld[f].wert {
                continue;
            }
            const RICHTUNG: [isize; 8] = [1, -1, N as isize, -(N as isize), N as isize + 1, 1 - N as isize, N as isize - 1, -1 - N as isize];
            let mut offen = self.offen[f];
            while offen != 0 {
                let i = offen.trailing_zeros() as usize;
                offen &= offen - 1;
                let h = f.wrapping_add_signed(RICHTUNG[i]);
                let k = self.kosten[h] as u32;
                let neu = g + if i >= 4 { k * 14 / 10 } else { k };
                let e = &mut feld[h];
                if e.lauf != nr || neu < e.gut {
                    let k = neu + schaetze(h);
                    *e = Eintrag { lauf: nr, gut: neu, her: f as u32, wert: k };
                    let k = k as usize;
                    if k >= faecher.len() {
                        faecher.resize_with(k + 256, Default::default);
                    }
                    let (lauf_nr, fach) = &mut faecher[k];
                    if *lauf_nr != nr {
                        *lauf_nr = nr;
                        fach.clear();
                    }
                    fach.push(Reverse(h));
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
        // Straight lines wherever they are not dearer than the way over the fields.
        let mut punkte = vec![von];
        let mut k = 0;
        while k + 1 < felder.len() {
            let a = if k == 0 { von } else { Land::ort(felder[k].0) };
            let mut m = (k + 24).min(felder.len() - 1);
            while m > k + 1 {
                let feld = (felder[m].1 - felder[k].1) as f32;
                if self.linie(a, Land::ort(felder[m].0)).is_some_and(|l| l <= feld * 1.03 + 2.) {
                    break;
                }
                m -= 1;
            }
            k = m;
            punkte.push(Land::ort(felder[k].0));
        }
        if punkte.len() > 1 {
            punkte.pop();
        }
        punkte.push(ende);
        punkte
    }
}

#[test]
fn dieselbe_spur_hat_verschiedene_endpunkte() {
    let mut w = crate::Welt::neu(1);
    let k = &mut w.karte;
    let a = Land::ort(k.nah(w.bauten[0].tuer()).unwrap());
    let b = Land::ort(k.nah(w.bauten[1].tuer()).unwrap());
    let (von, nach) = ([a[0] + 0.1, a[1]], [b[0], b[1] - 0.2]);
    let vorher = k.suche(von, nach).unwrap();
    k.laufweg(a, b).unwrap();
    assert_eq!(k.laufweg(von, nach).unwrap(), vorher);
    assert_eq!(k.spuren.len(), 1);
    k.auffrischen(&w.land);
    assert!(k.spuren.is_empty());
}
