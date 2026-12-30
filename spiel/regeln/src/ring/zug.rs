//! From the drawn line to towers, gates and pieces of wall, and what the ground says to it.
use super::{Grund, Rast, STUECK, Stueck, TORWEIT, TURMWEIT, Wehr, Zug, kosten, mitte, richtung, zur_strecke, zwischen};
use crate::bauen::{Art, Art::*, Bau, Nein};
use crate::{Ort, TAG, Vorrat, Ware, Welt, abstand};
use std::f32::consts::TAU;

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
    pub(super) fn neu(punkte: Vec<Ort>, zu: bool) -> Self {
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
    pub(super) fn weit(&self, a: f32, b: f32) -> f32 {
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
    pub(super) fn zug_mit(&self, punkte: &[Ort], zu: bool, wege: &[Vec<Ort>], weicht: bool) -> Zug {
        let mut z = self.zug_roh(self.baugrund(), punkte, zu, wege, weicht);
        // Would it keep anybody out?
        let mut w = self.waende_mit(true);
        for s in z.stuecke.iter().filter(|s| s.nein.is_none()) {
            self.land.raster.verbaut(&mut w, s.art, s.a, s.b, s.dreh, true);
        }
        z.zu = !z.stuecke.is_empty() && self.haelt_dicht(&w).1.is_ok();
        z
    }
    /// How many fields the farm worst off could still have with this line there, counting those it has. Only if the line costs it one of
    /// the two it wants; a field may lie on either side of the wall.
    pub fn felder_nach(&self, z: &Zug) -> Option<usize> {
        const WILL: usize = 2;
        let hat = |hof: &Bau| self.bauten.iter().filter(|b| b.art == Acker && b.an == Some(hof.id)).count();
        let hoefe: Vec<&Bau> = self.bauten.iter().filter(|b| b.art == Bauernhof && !b.abriss() && hat(b) < WILL).collect();
        if hoefe.is_empty() || !z.stuecke.iter().any(|s| s.nein.is_none() && !s.natur) {
            return None;
        }
        let mut w = self.clone();
        w.offen = w.offen.max(crate::wunsch::REIHE.iter().position(|a| *a == Acker).unwrap());
        // One still going up counts as well: that is when the ring gets drawn too early.
        w.bauten.iter_mut().filter(|b| b.art == Bauernhof).for_each(|b| b.stelle_bau(1., None));
        let vorher = w.clone();
        for (i, s) in z.stuecke.iter().filter(|s| s.nein.is_none() && !s.natur).enumerate() {
            let mut b = Bau::neu(u32::MAX - i as u32, s.art, s.ort, s.dreh, 0.);
            b.wehr = Some(Wehr { a: s.a, b: s.b, ..Wehr::neu() });
            w.bauten.push(b);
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
    pub(super) fn zug_roh(&self, grund: &[Grund], punkte: &[Ort], zu: bool, wege: &[Vec<Ort>], weicht: bool) -> Zug {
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
        let burg = if self.lagerplatz() { self.beim_herrn() } else { self.bauten[0].ort };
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
        let natur = |p: Ort| self.land.feld(p).is_none_or(|f| self.land.sperrt(p, f));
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
            let spur = |t: f32| self.land.feld([p[0] + quer[0] * t, p[1] + quer[1] * t]).map_or(0., |f| if self.land.belag[f] > 0 { 1. } else { self.land.pfad[f] });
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
        let bach = |p: Ort| self.land.feld(p).is_some_and(|f| self.land.bach.get(f).is_some_and(|b| *b > 40));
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
                !bach(o) && !natur(o) && self.land.feld(o).is_some_and(|f| grund[f] != Grund::Voll)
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
    /// has to be felled and broken first, some four or five a day for each pair of hands.
    pub(super) fn bautage(&self, muehe: f32, preis: &Vorrat) -> f32 {
        // The walks overlap on several pieces. With bundles and the crews working
        // straight from the load, allow half the former time per item.
        let bau = (muehe / 2.6 + preis.summe() as f32 * 4.5) / (0.62 * TAG);
        let nachschub = |w: Ware, art: Art| {
            let fehlt = (preis[w] as f32 - self.bestand(w) as f32).max(0.);
            let haende: usize = self.bauten.iter().filter(|b| b.art == art).map(|b| self.haende(b.id)).sum();
            fehlt / (4.5 * haende.max(2) as f32)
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
    pub(super) fn baugrund(&self) -> &[Grund] {
        self.grund.get_or_init(|| self.grund_neu())
    }
    pub(super) fn grund_neu(&self) -> Vec<Grund> {
        // A wall may stand a few steps over the border: no neighbour minds a wall that faces him.
        let eigen = |p: Ort| self.land.gebiete[self.land.gebiet(p)].eigen;
        // Asking for a territory is dear: only within reach of the border does it take nine questions.
        let feld: Vec<bool> = (0..self.land.felder()).map(|f| eigen(self.land.ort(f))).collect();
        let fern = self.land.raster.nahe(&feld, 11);
        let unser = |f: usize| {
            feld[f]
                || fern[f] && {
                    let p = self.land.ort(f);
                    (0..8).any(|k| eigen([p[0] + 8. * (k as f32 * TAU / 8.).sin(), p[1] + 8. * (k as f32 * TAU / 8.).cos()]))
                }
        };
        let mut g: Vec<Grund> = (0..self.land.felder())
            .map(|f| {
                let p = self.land.ort(f);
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
            let ort = if b.zeltlager { self.beim_herrn() } else { b.ort };
            for i in -n..=n {
                for j in -n..=n {
                    let p = [ort[0] + i as f32, ort[1] + j as f32];
                    let Some(f) = self.land.feld(p) else { continue };
                    let p = self.land.ort(f);
                    // Nobody walls up a door.
                    if b.zeltlager && self.im_lager(p)
                        || b.drin(p, 0.55)
                        || b.im_fluegel(p, 1.)
                        || self.geweiht(p, 0.8)
                        || !matches!(b.art, Acker | Weide) && abstand(p, tuer) < 1.3
                        || b.im_garten(p, 0.4)
                    {
                        g[f] = Grund::Voll;
                    }
                }
            }
        }
        let n = 5;
        for i in -n..=n {
            for j in -n..=n {
                let p = [crate::hof::PLATZ[0] + i as f32, crate::hof::PLATZ[1] + j as f32];
                if let Some(f) = self.land.feld(p).filter(|_| i * i + j * j < 22) {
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
                Some(w) if x.art != Eckturm && !x.abriss() => zur_strecke(m, w.a, w.b).0 < 0.9,
                Some(w) => art == Eckturm && abstand(w.a, m) < 3.,
                None => false,
            })
        {
            return Ok(true);
        }
        // No roof hangs over the walk, whichever of the two stood there first.
        // A tower turns with the walls beside it, which are not settled yet.
        let probe = |k: i32| {
            let mut probe = Bau::probe(art, m, richtung(a, b) + k as f32 * 0.131);
            probe.wehr = Some(Wehr { a, b, ..Wehr::neu() });
            probe
        };
        let proben: Vec<Bau> = (0..if art == Eckturm { 12 } else { 1 }).map(probe).collect();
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
                    match self.land.feld(p).map(|f| grund[f]) {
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
        let Some(f) = self.land.feld(p) else { return (p, Rast::Frei) };
        let wild = |p: Ort| self.land.feld(p).is_some_and(|f| self.land.sperrt(p, f));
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
}
