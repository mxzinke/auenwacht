//! What the castles of the other lords are put together from: walls along any line, square towers, roofs with four slopes,
//! houses with stepped gables, and earth and water around them.
use super::*;
use burg::{bogen, ecksteine};
use fachwerk::{TRAUFE, Wand};
use turm::{Kopf, Turm, quader, steinton};

/// The floor inside the wall, as in our castle.
pub const HOF: f32 = 0.043;

/// Corners on the ground, against the clock seen from above with the gate below: what is right of the way lies outside.
#[derive(Clone)]
pub struct Umriss {
    pub ecken: Vec<V>,
    /// It ends beside the gate and does not close.
    pub offen: bool,
}
impl Umriss {
    pub fn neu(ecken: &[[f32; 2]]) -> Self {
        Self { ecken: ecken.iter().map(|p| V(p[0], 0., p[1])).collect(), offen: true }
    }
    /// Round, or nearly square the higher `eckig` is, `r` from the middle to each side. `tor`: half of what stays open in front.
    pub fn rund(r: f32, eckig: f32, tor: f32, n: usize) -> Self {
        let von = tor / r;
        let ort = |a: f32| {
            let (s, c) = a.sin_cos();
            V(s, 0., c) * (r / (s.abs().powf(eckig) + c.abs().powf(eckig)).powf(1. / eckig))
        };
        let schritte = if tor > 0. { n } else { n - 1 };
        Self { ecken: (0..=schritte).map(|i| ort(von + (TAU - 2. * von) * i as f32 / n as f32)).collect(), offen: tor > 0. }
    }
    pub fn seiten(&self) -> usize {
        self.ecken.len() - self.offen as usize
    }
    /// Which way the side after corner `i` runs.
    fn weg(&self, i: usize) -> V {
        let n = self.ecken.len();
        (self.ecken[(i + 1) % n] - self.ecken[i % n]).eins()
    }
    /// Corner `i`, moved outwards by `d` along its mitre.
    pub fn ecke(&self, i: usize, d: f32) -> V {
        let n = self.ecken.len();
        let i = i % n;
        let nach = if self.offen && i == n - 1 { self.weg(i - 1) } else { self.weg(i) };
        let vor = if self.offen && i == 0 { nach } else { self.weg((i + n - 1) % n) };
        let (a, b) = (vor.kreuz(Y), nach.kreuz(Y));
        let m = (a + b).eins();
        self.ecken[i] + m * (d / m.punkt(a).max(0.4))
    }
    /// Side `i` as a frame: x runs along it, z looks out, the origin in its middle. Gives its length to whoever builds there.
    pub fn an(&self, w: &mut Werk, i: usize, d: f32, bauen: impl FnOnce(&mut Werk, f32)) {
        let (a, b) = (self.ecke(i, d), self.ecke(i + 1, d));
        w.lokal((a + b) * 0.5, (b - a).eins(), |w| bauen(w, (b - a).lang()));
    }
    /// Faces all along it. The profile runs up the outside, across and down the inside: how far out, how high.
    pub fn band(&self, w: &mut Werk, f: f32, s: Stoff, c: V, profil: &[(f32, f32)]) {
        self.streifen(profil, |q| w.flaeche(f, s, c, &q));
    }
    pub fn streifen(&self, profil: &[(f32, f32)], mut lege: impl FnMut([V; 4])) {
        for i in 0..self.seiten() {
            for p in profil.windows(2) {
                let q = |i: usize, (d, y): (f32, f32)| self.ecke(i, d) + Y * y;
                lege([q(i, p[0]), q(i + 1, p[0]), q(i + 1, p[1]), q(i, p[1])]);
            }
        }
    }
    /// The faces at both ends of a wall that stops beside a gate.
    fn stirn(&self, w: &mut Werk, f: f32, c: V, (innen, aussen): (f32, f32), h: f32) {
        if !self.offen {
            return;
        }
        let n = self.ecken.len() - 1;
        for (i, s) in [(0, 1.), (n, -1.)] {
            let (a, b) = (self.ecke(i, innen), self.ecke(i, aussen));
            let q = [a - Y * 0.8, b - Y * 0.8, b + Y * h, a + Y * h];
            w.flaeche(f, Bruchstein, c, &if s > 0. { q } else { [q[1], q[0], q[3], q[2]] });
        }
    }
}

/// Builds without the tone of the quarry: earth, turf and water are the same everywhere.
pub fn natur(w: &mut Werk, bauen: impl FnOnce(&mut Werk)) {
    let stein = std::mem::replace(&mut w.farben.stein, V(1., 1., 1.));
    bauen(w);
    w.farben.stein = stein;
}
/// Trodden earth within the wall, and slabs from the gate to `bis`.
pub fn boden(w: &mut Werk, rand: &Umriss, gang: V) {
    let art = platz::Boden::fremd();
    let m = if w.nah { 9 } else { 3 };
    // The gate is part of the yard.
    let zu = Umriss { offen: false, ..rand.clone() };
    let n = zu.ecken.len();
    natur(w, |w| {
        w.zertreten(|w| {
            for i in 0..n {
                for k in 0..m {
                    let p = |i: usize, k: usize| zu.ecken[i % n] * (k as f32 / m as f32) + Y * HOF;
                    let q = [p(i, k), p(i, k + 1), p(i + 1, k + 1), p(i + 1, k)];
                    let q = &q[..if k == 0 { 3 } else { 4 }];
                    w.flaeche(0.02, Erde, BODEN, q);
                    let toene: Vec<_> = q.iter().map(|&p| art.ton(p) * 0.6 + BODEN * 0.5).collect();
                    w.toene(Erde, &toene);
                }
            }
        });
    });
    let (von, bis) = (V(0., HOF, 11.9), gang + Y * HOF);
    w.zertreten(|w| innenhof::pflaster(w, 0.118, &|t| bis + (von - bis) * t, (von - bis).lang(), 0.8));
    innenhof::schwelle(w);
}
/// Turf over a bank: green where it lies flat, earth where it is steep.
fn narbe(w: &mut Werk, f: f32, q: &[V]) {
    let n = (q[1] - q[0]).kreuz(q[2] - q[0]);
    if n.lang() < 1e-4 {
        return;
    }
    let steil = 1. - n.eins().1.abs();
    let ton = |p: &V| {
        let t = (0.5 + 0.3 * (1.9 * p.0 + p.2).sin() + 0.2 * (4.7 * p.2 - p.0).cos()).clamp(0., 1.);
        let k = ((steil - 0.4) * 1.1).clamp(0., 0.5) + 0.14 * (2.3 * p.0 + 3.1 * p.2).sin().max(0.);
        (V(0.125, 0.235, 0.045) + V(0.105, 0.12, 0.028) * t) * (1. - k) + V(0.33, 0.275, 0.15) * k
    };
    w.flaeche(f, Erde, V(1., 1., 1.), q);
    w.toene(Erde, &q.iter().map(ton).collect::<Vec<_>>());
    let erde = w.netze.iter_mut().find(|n| matches!(n.stoff, Erde | Eisen)).unwrap();
    // Open to the sky: snow stays on it, and it has no dark foot.
    erde.farbe.iter_mut().rev().take(q.len()).for_each(|c| c[3] = keller::OFFEN);
}
fn bueschel(w: &mut Werk, p: V) {
    let h = w.los.zw(0.14, 0.36);
    platz::rasen(w, p - Y * 0.03, h);
}
/// A mound heaped up by hand: `r` below, `oben` where it is flat, `h` high.
pub fn huegel(w: &mut Werk, m: V, r: f32, oben: f32, h: f32) {
    let (n, k) = if w.nah { (30, 7) } else { (14, 3) };
    natur(w, |w| {
        let ort = |i: usize, j: usize| {
            let (a, t) = (TAU * (i % n) as f32 / n as f32, j as f32 / k as f32);
            let wirr = 0.16 * (3. * a).sin() + 0.1 * (7. * a + 4. * t).sin();
            // Steep in the middle, and it runs out softly below.
            m + kreis(a) * (r + (oben - r) * t + wirr * (1. - t)) + Y * (-0.45 + (h + 0.45) * t.powf(0.86))
        };
        for j in 0..k {
            for i in 0..n {
                narbe(w, 0.03 + 0.03 * j as f32 / k as f32, &[ort(i, j), ort(i + 1, j), ort(i + 1, j + 1), ort(i, j + 1)]);
                if w.nah && j < k - 1 && w.los.zw(0., 1.) < 0.7 {
                    let t = w.los.zw(0.2, 0.9);
                    let p = ort(i, j) * (1. - t) + ort(i + 1, j + 1) * t;
                    if p.1 > 0.05 {
                        bueschel(w, p);
                    }
                }
            }
        }
        w.zertreten(|w| {
            for i in 0..n {
                w.flaeche(0.065, Erde, BODEN, &[m + Y * h, ort(i, k), ort(i + 1, k)]);
            }
        });
    });
}
/// A moat, from `innen` to the bank along `rand`.
pub fn graben(w: &mut Werk, innen: &Umriss, rand: &Umriss) {
    natur(w, |w| {
        let n = innen.ecken.len();
        let bahnen = if w.nah { 4 } else { 2 };
        let ort = |i: usize, t: f32| innen.ecken[i % n] * (1. - t) + rand.ecken[i % n] * t + Y * 0.05;
        // Dark where the bank mirrors in it, the sky in the middle.
        let ton = |t: f32, i: usize| {
            let s = (4. * t * (1. - t)).powf(0.7) * (0.8 + 0.2 * (i as f32 * 1.7).sin());
            V(0.035, 0.045, 0.036) * (1. - s) + V(0.085, 0.13, 0.14) * s
        };
        for i in 0..n {
            for k in 0..bahnen {
                let (a, b) = (k as f32 / bahnen as f32, (k + 1) as f32 / bahnen as f32);
                w.wasser(|w| {
                    w.flaeche(0.04, Eisen, V(1., 1., 1.), &[ort(i, a), ort(i, b), ort(i + 1, b), ort(i + 1, a)]);
                    w.toene(Erde, &[ton(a, i), ton(b, i), ton(b, i + 1), ton(a, i + 1)]);
                });
            }
        }
        let damm = Umriss::rund(12.35, 4., 1.75, n);
        damm.streifen(&[(0.95, -0.5), (0.6, 0.12), (0.2, 0.3), (-0.12, 0.27), (-0.5, -0.1)], |q| narbe(w, 0.045, &q));
        if w.nah {
            for i in 0..n * 5 {
                let a = 0.2 + (TAU - 0.4) * (i as f32 + w.los.zw(0., 1.)) / (n * 5) as f32;
                let k = Umriss::rund(12.35, 4., a * 12.35, 1).ecken[0];
                let p = k * w.los.zw(0.985, 1.045);
                bueschel(w, p + Y * 0.2);
                // Reeds stand in the water.
                if i % 3 == 0 {
                    let h = w.los.zw(0.5, 1.05);
                    let p = k * w.los.zw(0.93, 0.955);
                    platz::gras(w, p, h);
                }
            }
        }
    });
}
/// Planks across the moat from the gate at `von` to the bank, with rails.
pub fn bruecke(w: &mut Werk, von: f32) {
    let bis = 12.5;
    let lang = bis - von;
    w.block(0.12, Bruchstein, SAND * 0.95, V(0., -0.38, 12.45), V(3.3, 0.84, 0.9));
    for x in [-1.1, 1.1] {
        w.block(0.3, Balken, EICHE, V(x, -0.06, (von + bis) * 0.5), V(0.2, 0.14, lang));
    }
    let n = if w.nah { (lang / 0.24) as i32 } else { 1 };
    for i in 0..n {
        let c = HOLZ * w.los.zw(0.55, 0.95);
        let t = lang / n as f32;
        w.block(0.35, Brett, c, V(0., 0.032, von + t * (i as f32 + 0.5)), V(3., 0.06, t - if n > 1 { 0.02 } else { 0. }));
    }
    for s in [-1., 1.] {
        for i in 0..3 {
            let z = von + 0.5 + (lang - 0.7) * i as f32 * 0.5;
            w.pfahl(0.36, V(s * 1.5, -0.8, z), 1.85, 0.14);
        }
        for y in [0.5, 0.95] {
            w.block(0.4, Balken, HOLZ * 0.8, V(s * 1.5, y, (von + bis) * 0.5), V(0.08, 0.1, lang - 0.2));
        }
    }
}

/// The wall of a stage: hurdles, stakes, stone under slabs, or stone with merlons and boards to walk on.
/// `h`: how high it is in stone.
pub fn wehr(w: &mut Werk, u: &Umriss, stufe: u8, h: f32) {
    match stufe {
        0 => {
            for i in 0..u.seiten() {
                u.an(w, i, 0., |w, l| {
                    let n = (l / 2.4).round().max(1.);
                    for k in 0..n as i32 {
                        let x = (k as f32 + 0.5 - n * 0.5) * l / n;
                        w.lokal(X * x, X, |w| {
                            land::zaunfeld(w, l / n - 0.1, true);
                            land::zaunpfosten(w, X * (l / n * -0.5));
                        });
                    }
                });
            }
        }
        1 => pfaehle(w, u, 2.05),
        _ => {
            let (innen, aussen) = if w.nah { (-0.4, 0.4) } else { (-0.33, 0.36) };
            u.band(w, 0.08, Bruchstein, SAND * 0.95, &[(aussen + 0.14, -0.8), (aussen + 0.12, 0.42)]);
            u.band(w, 0.085, Erde, WERKSTEIN * 0.9, &[(aussen + 0.12, 0.42), (aussen, 0.6)]);
            // In layers, so that it grows.
            let lagen = ((h - 0.6) / 1.1).round().max(1.);
            for k in 0..lagen as i32 {
                let y = |k: f32| 0.6 + (h - 0.6) * k / lagen;
                u.band(w, 0.1 + 0.05 * k as f32 / lagen, Bruchstein, SAND, &[(aussen, y(k as f32)), (aussen, y(k as f32 + 1.))]);
                u.band(w, 0.1 + 0.05 * k as f32 / lagen, Bruchstein, SAND * 0.93, &[(innen, y(k as f32 + 1.)), (innen, if k == 0 { -0.3 } else { y(k as f32) })]);
            }
            u.stirn(w, 0.15, SAND * 0.9, (innen, aussen), h);
            let krone = if stufe == 2 { 0.16 } else { 0.42 };
            if stufe == 2 {
                u.band(
                    w,
                    0.157,
                    Erde,
                    WERKSTEIN,
                    &[(aussen + 0.09, h - 0.03), (aussen + 0.09, h + 0.08), (0., h + krone), (innen - 0.09, h + 0.08), (innen - 0.09, h - 0.03), (innen, h - 0.03)],
                );
            } else {
                u.band(w, 0.16, Erde, WERKSTEIN * 0.9, &[(aussen, h - 0.26), (aussen + 0.14, h - 0.14), (aussen + 0.14, h)]);
                u.band(w, 0.162, Bruchstein, SAND, &[(aussen + 0.14, h), (aussen + 0.14, h + krone), (aussen - 0.22, h + krone), (aussen - 0.22, h), (innen, h)]);
            }
            for i in 0..u.seiten() {
                u.an(w, i, aussen, |w, l| {
                    steine(w, 0.152, l, 0.7, h - 0.3);
                    if stufe < 3 {
                        return;
                    }
                    let n = (l / 1.25).round().max(1.);
                    for k in 0..n as i32 {
                        let x = (k as f32 + 0.5 - n * 0.5) * l / n;
                        zinne(w, V(x, h + krone, -0.04), 0.7);
                    }
                });
                if stufe == 3 {
                    u.an(w, i, innen - 0.48, |w, l| gang(w, l, h - 0.62));
                }
            }
        }
    }
}
/// A merlon under its slab.
fn zinne(w: &mut Werk, p: V, b: f32) {
    w.seiten(0.18, Bruchstein, SAND, p + Y * 0.3, V(b, 0.6, 0.36), &[Z, X, -Z, -X, Y][..if w.nah { 4 } else { 5 }]);
    if w.nah {
        w.block(0.183, Erde, WERKSTEIN, p + Y * 0.65, V(b + 0.1, 0.11, 0.48));
    }
}
/// Boards along the inside of the wall on struts, with a rail.
fn gang(w: &mut Werk, l: f32, y: f32) {
    w.block(0.37, Brett, HOLZ * 0.75, Y * (y - 0.05), V(l, 0.1, 0.95));
    let n = (l / 2.2).round().max(1.);
    for k in 0..n as i32 {
        let x = (k as f32 + 0.5 - n * 0.5) * l / n;
        w.brett(0.34, EICHE, V(x, y - 0.95, 0.44), V(x, y - 0.1, -0.4), 0.14);
        w.pfahl(0.39, V(x, y, -0.42), 0.95, 0.1);
    }
    for q in [0.9, 0.48] {
        w.block(0.4, Balken, HOLZ * 0.8, V(0., y + q, -0.42), V(l, 0.08, 0.07));
    }
}
/// Stones that stand out of a flat wall, z looks out of it.
fn steine(w: &mut Werk, f: f32, l: f32, von: f32, bis: f32) {
    if !w.nah {
        return;
    }
    for _ in 0..(l * (bis - von) * 0.55) as usize {
        let (b, h) = (w.los.zw(0.3, 0.54), w.los.zw(0.2, 0.31));
        let p = V(w.los.zw(-0.5, 0.5) * (l - b - 0.2), w.los.zw(von, bis - 0.2), 0.);
        let c = steinton(w);
        quader(w, f, c, p, b, h, 0.026);
    }
}
/// Split trunks side by side, each with a hewn point.
pub fn pfaehle(w: &mut Werk, u: &Umriss, h: f32) {
    let seiten = u.seiten();
    for i in 0..seiten {
        u.an(w, i, 0., |w, l| {
            let n = (l / if w.nah { 0.33 } else { 1.65 }).round().max(1.);
            let b = l / n;
            for k in 0..n as i32 {
                let x = (k as f32 + 0.5 - n * 0.5) * b;
                let f = 0.08 + 0.07 * (i as f32 + k as f32 / n) / seiten as f32;
                let y = h + if w.nah { w.los.zw(-0.14, 0.14) } else { 0. };
                let holz = HOLZ * w.los.zw(0.5, 0.82);
                if !w.nah {
                    for s in [-1., 1.] {
                        w.tafel(f, Balken, holz, V(x, (y - 0.6) * 0.5, 0.), Y * ((y + 0.8) * 0.5), X * (-s * b * 0.5));
                    }
                    continue;
                }
                let ring: [V; 6] = std::array::from_fn(|j| kreis(TAU * j as f32 / 6.) * (b * 0.56) + X * x);
                let spitze = V(x, y + 0.32, 0.);
                for j in 0..6 {
                    let (u, v) = (ring[j], ring[(j + 1) % 6]);
                    w.flaeche(f, Balken, holz, &[u - Y * 0.8, v - Y * 0.8, v + Y * y, u + Y * y]);
                    w.flaeche(f, Balken, holz * 1.75, &[u + Y * y, v + Y * y, spitze]);
                }
            }
            if w.nah {
                for y in [0.5, h - 0.45] {
                    w.block(0.167, Balken, EICHE, V(0., y, -0.22), V(l, 0.15, 0.12));
                }
            }
        });
    }
}

/// A roof with four slopes over `b` by `t`, its foot bent out like that of the round ones. Longer than wide it has a ridge.
pub fn zelt(w: &mut Werk, m: V, [b, t]: [f32; 2], h: f32, (s, c): (Stoff, V)) {
    let c = dach::dachton(s, c);
    let (hb, ht) = (b * 0.5 + 0.42, t * 0.5 + 0.42);
    let r = hb.min(ht);
    // How far in from the eaves and how high, by the way up along the slope.
    let fein: Vec<(f32, f32)> = (0..=24)
        .map(|i| {
            let (a, y) = turm::schwung(i as f32 / 24.);
            (r * (1. - a), h * y)
        })
        .collect();
    let mut weg = vec![0f32];
    for p in fein.windows(2) {
        weg.push(weg[weg.len() - 1] + (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1));
    }
    let lang = weg[24];
    let stelle = |l: f32| {
        let i = weg.partition_point(|&x| x < l).clamp(1, 24);
        let g = ((l - weg[i - 1]) / (weg[i] - weg[i - 1])).clamp(0., 1.);
        (fein[i - 1].0 + (fein[i].0 - fein[i - 1].0) * g, fein[i - 1].1 + (fein[i].1 - fein[i - 1].1) * g)
    };
    w.block(0.515, Brett, EICHE * 0.8, m - Y * 0.05, V(2. * hb - 0.12, 0.1, 2. * ht - 0.12));
    if w.nah {
        for (d, l, tief) in [(X, hb, ht), (Z, ht, hb)] {
            let k = (l * 2. / 0.6).round();
            for i in 0..k as i32 {
                let q = d * ((i as f32 + 0.5 - k * 0.5) * 2. * l / k);
                for s in [-1., 1.] {
                    let n = Y.kreuz(d) * (s * (tief - 0.22));
                    w.brett(0.518, HOLZ * 0.8, m + q + n * 0.75 - Y * 0.12, m + q + n - Y * 0.12, 0.12);
                }
            }
        }
    }
    let reihen = if w.nah { (lang / 0.42).round().max(3.) as usize } else { 3 };
    let e = lang / reihen as f32;
    let zeit = |i: usize| 0.725 + 0.16 * i as f32 / reihen as f32;
    for (d, halb, tief) in [(Z, hb, ht), (X, ht, hb), (-Z, hb, ht), (-X, ht, hb)] {
        w.lokal(m, Y.kreuz(d), |w| {
            let ort = |x: f32, (ein, y): (f32, f32)| V(x, y, tief - ein);
            for i in 0..reihen {
                let unten = stelle(e * i as f32);
                if !w.nah {
                    let oben = stelle(e * (i + 1) as f32);
                    let (u, o) = (halb - unten.0, halb - oben.0);
                    let farbe = c * w.los.zw(0.88, 1.1);
                    let q = [ort(-u, unten), ort(u, unten), ort(o, oben), ort(-o, oben)];
                    w.flaeche(zeit(i), s, farbe, &q[..if o < 0.02 { 3 } else { 4 }]);
                    continue;
                }
                let oben = stelle((e * (i as f32 + 1.4)).min(lang));
                let (hu, ho) = (halb - unten.0, (halb - oben.0).max(0.));
                let fall = V(0., unten.1 - oben.1, oben.0 - unten.0).eins();
                let aus = V(0., fall.2, -fall.1);
                // Dark boards behind the joints.
                let grund = [ort(-hu, unten), ort(hu, unten), ort(ho, oben), ort(-ho, oben)].map(|p| p - aus * 0.02);
                w.flaeche(0.7, Brett, HOLZ * 0.25, &grund[..if ho < 0.02 { 3 } else { 4 }]);
                let ton = c * w.los.zw(0.94, 1.06) * if i == 0 { 0.84 } else { 1. };
                const BREIT: f32 = 0.38;
                let n = (hu / BREIT).ceil() as i32 + 1;
                for j in -n..n {
                    let x = (j as f32 + (i % 2) as f32 * 0.5) * BREIT;
                    let (l, r) = (x.max(-hu), (x + BREIT - 0.015).min(hu));
                    if r - l < 0.03 {
                        continue;
                    }
                    let farbe = dach::tonwahl(s, ton, &mut w.los);
                    let vor = fall * (e * w.los.zw(0.1, 0.2)) + aus * w.los.zw(0.045, 0.07);
                    let (bl, br) = (ort(l, unten) + vor, ort(r, unten) + vor);
                    let (tl, tr) = (ort(l.clamp(-ho, ho), oben), ort(r.clamp(-ho, ho), oben));
                    let platte = [tl, bl, br, tr];
                    w.flaeche(zeit(i), s, farbe * 1.08, &platte[..if tr.0 - tl.0 < 0.01 { 3 } else { 4 }]);
                    let lippe = fall * 0.026 - aus * 0.06;
                    dach::kante(w, zeit(i), s, farbe, &[bl, bl + lippe, br + lippe, br], aus);
                }
            }
        });
    }
    // Round tiles over the four edges and the ridge.
    let k = if w.nah { 7 } else { 2 };
    let grat = |x: f32, z: f32, t: f32| {
        let (ein, y) = stelle(lang * t);
        m + V(x * (hb - ein), y + 0.05, z * (ht - ein))
    };
    for (x, z) in [(1., 1.), (1., -1.), (-1., -1.), (-1., 1.)] {
        for i in 0..k {
            let c = c * w.los.zw(0.95, 1.2);
            w.rund(0.9, s, c, grat(x, z, i as f32 / k as f32), grat(x, z, (i + 1) as f32 / k as f32), 0.1);
        }
    }
    let spitzen = if (hb - ht).abs() < 0.1 {
        vec![m + Y * h]
    } else {
        let v = [V(hb - r, h, ht - r), V(r - hb, h, r - ht)].map(|v| m + v);
        w.rund(0.905, s, c * 1.1, v[0] + Y * 0.05, v[1] + Y * 0.05, 0.12);
        v.to_vec()
    };
    for p in spitzen {
        turm::knauf(w, p, 0.65);
    }
}

/// What a square tower wears.
#[derive(Clone, Copy, PartialEq)]
pub enum Haube {
    Zinnen,
    /// Four slopes right on the wall, so high.
    Zelt(f32),
    /// A timber room that stands out on all sides, so high, and its roof.
    Stube(f32, f32),
    /// A steep roof between stepped gables.
    Staffel(f32),
}
#[derive(Clone, Copy)]
pub struct Vierkant {
    pub b: f32,
    pub t: f32,
    pub h: f32,
    pub haube: Haube,
    /// Boards on posts instead of stone.
    pub holz: bool,
}
impl Vierkant {
    /// Where its mast stands.
    pub fn spitze(&self) -> f32 {
        self.h
            + match self.haube {
                Haube::Zinnen => 0.1,
                Haube::Zelt(d) => d + 0.4,
                Haube::Stube(h, d) => h + d + 0.45,
                Haube::Staffel(k) => k * self.b * 0.5 + 0.7,
            }
    }
    fn seiten(&self) -> [(V, f32, f32); 4] {
        [(Z, self.b, self.t), (X, self.t, self.b), (-Z, self.b, self.t), (-X, self.t, self.b)]
    }
    /// Its door looks towards +Z.
    pub fn baue(&self, w: &mut Werk) {
        let Self { b, t, h, haube, holz } = *self;
        w.block(0.075, Bruchstein, SAND * 0.95, Y * -0.17, V(b + 0.24, 1.26, t + 0.24));
        w.block(0.08, Erde, WERKSTEIN * 0.92, Y * 0.5, V(b + 0.18, 0.1, t + 0.18));
        let lagen = (h / 2.3).round().max(1.);
        for k in 0..lagen as i32 {
            let (u, o) = (h * k as f32 / lagen, h * (k as f32 + 1.) / lagen);
            let f = 0.09 + 0.26 * k as f32 / lagen;
            if holz {
                for (d, l, tief) in self.seiten() {
                    let von = u.max(0.5);
                    land::schalung(w, d * (tief * 0.5 - 0.09) + Y * von, Y.kreuz(d), l - 0.16, o - von);
                    w.lokal(d * (tief * 0.5), Y.kreuz(d), |w| w.block(0.38, Balken, EICHE, Y * o, V(l + 0.1, 0.2, 0.2)));
                }
                continue;
            }
            w.block(f, Bruchstein, SAND, Y * ((u + o) * 0.5), V(b, o - u, t));
            ecksteine(w, f + 0.004, b, t, u.max(0.55), o);
            for (i, (d, l, tief)) in self.seiten().into_iter().enumerate() {
                w.lokal(d * (tief * 0.5), Y.kreuz(d), |w| {
                    steine(w, f + 0.005, l - 0.9, u.max(0.7), o);
                    // Slits climb with the stair inside.
                    if k > 0 && (i as i32 + k) % 2 == 0 {
                        bogen(w, Y * (u + 0.7), 0.17, 0.66, false);
                    }
                });
            }
        }
        if holz {
            for (x, z) in [(1., 1.), (1., -1.), (-1., -1.), (-1., 1.)] {
                w.pfahl(0.274, V(x * (b * 0.5 - 0.1), -0.8, z * (t * 0.5 - 0.1)), h + 0.8, 0.26);
            }
        }
        w.lokal(Z * (t * 0.5 + if holz { 0.03 } else { 0. }), X, |w| bogen(w, Y * 0.12, 0.5, 1.72, true));
        match haube {
            Haube::Zinnen => {
                w.block(0.39, Erde, WERKSTEIN * 0.9, Y * (h - 0.1), V(b + 0.44, 0.22, t + 0.44));
                w.block(0.392, Bruchstein, SAND * 0.8, Y * (h + 0.04), V(b, 0.1, t));
                for (d, l, tief) in self.seiten() {
                    w.lokal(d * (tief * 0.5 + 0.04) + Y * h, Y.kreuz(d), |w| {
                        let l = l + 0.4;
                        w.block(0.4, Bruchstein, SAND, V(0.17, 0.28, 0.), V(l - 0.34, 0.56, 0.34));
                        let n = (l / 1.2).round().max(2.);
                        for k in 0..n as i32 {
                            w.lokal(V((k as f32 + 0.5 - n * 0.5) * (l - 0.1) / n, 0.56, 0.), X, |w| zinne(w, X * 0., 0.66));
                        }
                    });
                }
            }
            Haube::Zelt(d) => {
                w.block(0.39, Erde, WERKSTEIN, Y * (h - 0.06), V(b + 0.2, 0.16, t + 0.2));
                zelt(w, Y * (h + 0.06), [b, t], d, w.farben.dach);
            }
            Haube::Stube(hoch, d) => {
                let (b, t) = (b + 0.7, t + 0.7);
                w.block(0.392, Balken, EICHE, Y * (h + 0.02), V(b + 0.08, 0.22, t + 0.08));
                for (n, l, tief) in (Vierkant { b, t, ..*self }).seiten() {
                    if w.nah {
                        w.lokal(n * (tief * 0.5 - 0.35), Y.kreuz(n), |w| {
                            for x in [-0.5, 0., 0.5] {
                                w.balken(0.36, Balken, EICHE, V(x * (l - 1.), h - 0.8, 0.02), V(x * (l - 1.), h - 0.04, 0.34), 0.16, 0.16);
                            }
                        });
                    }
                    w.lokal(n * (tief * 0.5) + Y * (h + 0.1), Y.kreuz(n), |w| stubenwand(w, l, hoch, holz));
                }
                zelt(w, Y * (h + hoch + 0.12), [b, t], d, w.farben.dach);
            }
            Haube::Staffel(k) => {
                staffeln(w, 0.4, b, t, h, k);
                steildach(w, b, t, h, k, w.farben.dach);
            }
        }
    }
}
/// One side of a timber room: posts, braces, and windows in the bays between.
fn stubenwand(w: &mut Werk, l: f32, h: f32, bretter: bool) {
    let Farben { laden, putz, .. } = w.farben;
    if bretter {
        w.tafel(0.6, Brett, HOLZ * 0.85, Y * (h * 0.5), X * (l * 0.5), Y * (h * 0.5));
    } else {
        w.tafel(0.6, Putz, putz, Y * (h * 0.5), X * (l * 0.5), Y * (h * 0.5));
    }
    let n = (l / 1.05).round().max(3.) as i32;
    let feld = l / n as f32;
    for y in [0.09, h - 0.09] {
        w.block(0.43, Balken, EICHE, Y * y + Z * 0.02, V(l + 0.12, 0.18, 0.2));
    }
    for i in 0..=n {
        w.block(0.437, Balken, EICHE, V((i as f32 - n as f32 * 0.5) * feld, h * 0.5, 0.02), V(0.16, h - 0.3, 0.17));
    }
    for i in 0..n {
        let x = (i as f32 + 0.5 - n as f32 * 0.5) * feld;
        if i > 0 && i < n - 1 {
            turm::fenster(w, V(x, 0.46, 0.01), feld * 0.52, (h * 0.52).min(1.), laden);
        } else {
            let s = if i == 0 { -1. } else { 1. };
            w.balken(0.459, Balken, EICHE, V(x - s * feld * 0.4, h - 0.2, 0.02), V(x + s * feld * 0.4, 0.2, 0.02), 0.13, 0.13);
        }
    }
}
/// Gables that climb in steps above the roof between them.
fn staffeln(w: &mut Werk, f: f32, b: f32, t: f32, h: f32, k: f32) {
    let n = (b * 0.5 / 0.62).round().max(2.);
    let breit = b * 0.5 / n;
    for z in [-1., 1.] {
        w.lokal(Z * (z * (t * 0.5 - 0.17)), X * z, |w| {
            for j in 0..n as i32 {
                let halb = b * 0.5 + 0.13 - j as f32 * breit;
                let (u, o) = (h + k * breit * j as f32, h + k * breit * (j as f32 + 1.));
                let ueber = 0.34;
                w.block(
                    f + 0.01 * j as f32,
                    Bruchstein,
                    SAND,
                    Y * ((u + o) * 0.5 + if j == 0 { ueber * 0.5 } else { ueber }),
                    V(halb * 2., o - u + if j == 0 { ueber } else { 0. }, 0.38),
                );
                for x in [-1., 1.] {
                    w.block(f + 0.01 * j as f32 + 0.004, Erde, WERKSTEIN, V(x * (halb - breit * 0.5), o + ueber + 0.05, 0.), V(breit + 0.1, 0.11, 0.5));
                }
            }
            if b > 4. {
                bogen(w, V(0., h + 0.5, 0.19), 0.24, 0.7, false);
            }
        });
    }
}
/// A saddle roof that ends between two gables of stone.
fn steildach(w: &mut Werk, b: f32, t: f32, h: f32, k: f32, (s, c): (Stoff, V)) -> dach::Dach {
    let mut form = dach::Dach::neu(b, t, h, k).weit(0.4, -0.36).mit(9);
    form.nase = 0.;
    // No knobs: the gables stand higher than the ridge.
    form.zierde = 2;
    form.decke(w, s, c);
    form
}

/// A house in the yard. Its door looks towards +Z.
#[derive(Clone, Copy)]
pub struct Haus {
    pub b: f32,
    pub t: f32,
    /// How far the floor lies above the yard.
    pub keller: f32,
    /// Stone below, timber above.
    pub zwei: bool,
    /// Stone up to the eaves, with stepped gables.
    pub stein: bool,
    /// The ridge runs along the front.
    pub quer: bool,
    pub k: f32,
    pub wand: (Stoff, V),
    pub dach: (Stoff, V),
    pub schlot: bool,
}
impl Haus {
    pub fn neu(b: f32, t: f32) -> Self {
        Self { b, t, keller: 0., zwei: false, stein: false, quer: b > t, k: 1.08, wand: (Putz, haus::HONIG), dach: (Schindel, GRAUHOLZ), schlot: true }
    }
    /// Ridge above the ground.
    pub fn first(&self) -> f32 {
        self.traufe() + self.k * if self.quer { self.t } else { self.b } * 0.5 + 0.35
    }
    fn traufe(&self) -> f32 {
        self.keller + if self.zwei || self.stein { 5.1 } else { TRAUFE }
    }
    pub fn baue(&self, w: &mut Werk, bau: &mut Bau) {
        let Self { b, t, keller, zwei, stein, quer, k, wand: (stoff, putz), dach: (s, c), schlot } = *self;
        let traufe = self.traufe();
        let laden = w.farben.laden;
        // Where stone ends.
        let sockel = if stein {
            traufe
        } else if zwei {
            keller + 2.72
        } else {
            keller + 0.46
        };
        w.block(0.08, Bruchstein, SAND * 0.95, Y * (keller * 0.5 - 0.17), V(b + 0.16, 1.26 + keller, t + 0.16));
        let lagen = (sockel / 1.8).ceil();
        for i in 0..lagen as i32 {
            let (u, o) = (sockel * i as f32 / lagen, sockel * (i as f32 + 1.) / lagen);
            w.block(0.1 + 0.1 * i as f32 / lagen, Bruchstein, SAND, Y * ((u + o) * 0.5), V(b, o - u, t));
        }
        if sockel > 1. {
            ecksteine(w, 0.205, b, t, 0.05, sockel);
        }
        let vorn = Wand::neu(b, 0, true);
        let tuer = if stein || zwei { 0. } else { vorn.tuer().unwrap_or(0.) };
        for (i, (d, l, tief)) in [(Z, b, t), (X, t, b), (-Z, b, t), (-X, t, b)].into_iter().enumerate() {
            let giebel = (i % 2 == 0) != quer;
            if sockel > 1.5 {
                w.lokal(d * (tief * 0.5), Y.kreuz(d), |w| {
                    steine(w, 0.206, l - 1., 0.5, sockel);
                    let n = (l / 2.1).round().max(2.) as i32;
                    for j in 0..n {
                        let x = (j as f32 + 0.5 - n as f32 * 0.5) * l / n as f32;
                        if i > 0 || (x - tuer).abs() > 1.1 {
                            bogen(w, V(x, keller + 1.05, 0.), 0.27, 0.7, false);
                        }
                        if stein {
                            // The hall upstairs has the light.
                            bogen(w, V(x, keller + 3.25, 0.), 0.36, 0.95, false);
                        }
                    }
                    if i == 0 {
                        bogen(w, V(tuer, keller + 0.12, 0.), 0.62, 1.55, true);
                    }
                });
            }
            if !stein {
                let mut bild = Wand::neu(l, if zwei { i + 4 } else { i }, i == 0).laden(laden);
                let mut hoch = keller;
                if zwei {
                    (hoch, bild) = (0., bild.stock(sockel, traufe));
                }
                w.lokal(d * (tief * 0.5 - 0.14) + Y * hoch, Y.kreuz(d), |w| bild.stelle(w, giebel, k, stoff, putz, false));
            }
        }
        let (spanne, lang, achse) = if quer { (t, b, -Z) } else { (b, t, X) };
        let mut oben = None;
        w.lokal(X * 0., achse, |w| {
            let form = if stein {
                staffeln(w, 0.4, spanne, lang, traufe, k);
                steildach(w, spanne, lang, traufe, k, (s, c))
            } else {
                dach::dach(w, spanne, lang, traufe, k, s, c)
            };
            if schlot {
                let p = V(-0.9, traufe + k * spanne * 0.5 + 0.55, -lang * 0.22);
                form.kragen(w, p, 0.62, s);
                oben = Some(p);
            }
        });
        if let Some(p) = oben {
            // `kamin` smokes in the frame of the yard.
            dorf::kamin(w, bau, achse * p.0 + Y * p.1 + achse.kreuz(Y) * p.2, 0.62);
            if let Some(r) = bau.rauch.last_mut() {
                *r = welt(w, V(r[0], r[1], r[2])).ort();
            }
        }
        if keller > 0. || !(stein || zwei) {
            let hoch = keller + if stein || zwei { 0.12 } else { fachwerk::UNTEN };
            burg::stufen(w, tuer, t * 0.5, (hoch / 0.2).round().max(2.) as i32, hoch, 1.5);
        }
        licht(w, bau, V(tuer - 1.0, keller + 2.35, t * 0.5 + 0.4));
    }
}
/// From the frame one builds in to that of the plot.
pub fn welt(w: &Werk, p: V) -> V {
    w.ursprung + w.achse * p.0 + Y * p.1 + w.achse.kreuz(Y) * p.2
}
/// A lantern, also where the frame is turned. No castle has more than eight.
pub fn licht(w: &mut Werk, bau: &mut Bau, p: V) {
    dorf::lampe(w, bau, p);
    if let Some(l) = bau.lichter.last_mut() {
        *l = welt(w, V(l[0], l[1], l[2])).ort();
    }
}
/// A round tower with their roof.
pub fn rundturm(w: &mut Werk, p: V, r: f32, h: f32, kopf: Kopf, dach: f32) -> V {
    let (stoff, farbe) = w.farben.dach;
    let t = Turm { r, h, kopf, dach, stoff, farbe: dach::dachton(stoff, farbe) };
    w.lokal(p, X, |w| t.baue(w));
    p + Y * t.spitze()
}

/// The gate at `z`, open: two posts, a roof on four of them, an arch of stone, or a house of timber on that arch.
pub fn tor(w: &mut Werk, bau: &mut Bau, b: &Bauherr, z: f32) {
    let holz = HOLZ * 0.68;
    let dach = w.farben.dach;
    match b.stufe {
        0 => {
            for r in [-1., 1.] {
                w.pfahl(0.274, V(r * 1.75, -0.8, z), 4., 0.28);
                w.brett(0.36, holz, V(r * 1.75, 2.3, z), V(r * 1.05, 3.02, z), 0.14);
            }
            w.block(0.374, Balken, holz, V(0., 3.12, z), V(4.5, 0.26, 0.26));
        }
        1 => {
            for r in [-1., 1.] {
                for j in [-1., 1.] {
                    w.pfahl(0.274, V(r * 1.8, -0.8, z + j * 0.75), 4.3, 0.28);
                    w.brett(0.36, holz, V(r * 1.8, 2.5, z + j * 0.75), V(r * 1.1, 3.2, z + j * 0.75), 0.15);
                }
                w.block(0.372, Balken, holz, V(r * 1.8, 3.3, z), V(0.26, 0.24, 2.1));
            }
            for j in [-1., 1.] {
                w.block(0.374, Balken, holz, V(0., 3.52, z + j * 0.75), V(4.5, 0.26, 0.26));
            }
            zelt(w, V(0., 3.72, z), [4.2, 2.], 1.75, dach);
        }
        s => {
            let (h, breit) = (4.6 * b.hoch(), 2.75);
            burg::torbogen(w, 0.34, 1.5, 2.6, breit, h, z - 1.2, z + 1.2);
            w.lokal(V(0., 0., z), X, |w| ecksteine(w, 0.35, breit * 2., 2.4, 0.05, h));
            burg::fallgitter(w, 0.43, 1.47, 2.6, 2.72, z + 0.85);
            w.lokal(V(0., h, z), X, |w| {
                let krone = Vierkant { b: breit * 2., t: 2.4, h: 0., haube: Haube::Zinnen, holz: false };
                if s == 2 {
                    w.block(0.39, Erde, WERKSTEIN * 0.9, Y * -0.1, V(breit * 2. + 0.3, 0.2, 2.7));
                    for (d, l, tief) in krone.seiten() {
                        let n = (l / 1.3).round();
                        for k in 0..n as i32 {
                            w.lokal(d * (tief * 0.5 - 0.08) + Y.kreuz(d) * ((k as f32 + 0.5 - n * 0.5) * l / n), Y.kreuz(d), |w| zinne(w, X * 0., 0.7));
                        }
                    }
                    return;
                }
                w.block(0.392, Balken, EICHE, Y * 0.05, V(breit * 2. + 0.5, 0.2, 2.9));
                for (d, l, tief) in (Vierkant { b: breit * 2. + 0.4, t: 2.8, ..krone }).seiten() {
                    w.lokal(d * (tief * 0.5) + Y * 0.14, Y.kreuz(d), |w| stubenwand(w, l, 1.75, false));
                }
                zelt(w, Y * 1.95, [breit * 2. + 0.4, 2.8], 2.9, dach);
            });
            for r in if b.von.gemuet == Gemuet::Prunk || s == 3 { &[-1., 1.][..] } else { &[] } {
                b.behang(w, V(r * 2.12, h - 0.5, z + 1.26), 1.9);
            }
        }
    }
    for s in [-1., 1.] {
        // The leaves stand open, inwards.
        let p = V(s * 1.62, 1.4, z - if b.stufe < 2 { 0.9 } else { 1.95 });
        w.block(0.948, Brett, HOLZ * 0.8, p, V(0.14, 2.6, 1.45));
        for y in [-0.9, 0.9] {
            w.block(0.961, Eisen, METALL, p + Y * y, V(0.18, 0.12, 1.4));
        }
        licht(w, bau, V(s * if b.stufe < 2 { 1.95 } else { 2.45 }, 2.45, z + if b.stufe < 2 { 0.4 } else { 1.65 }));
    }
}
/// Steps of timber up a slope from `von` to `bis`, with a rail on both sides.
pub fn stiege(w: &mut Werk, von: V, bis: V, breit: f32) {
    let weg = bis - von;
    let flach = V(weg.0, 0., weg.2);
    let n = (weg.1 / 0.22).round().max(1.);
    w.lokal(von, Y.kreuz(flach.eins()), |w| {
        let (l, h) = (flach.lang(), weg.1);
        for x in [-1., 1.] {
            let x = x * breit * 0.5;
            w.balken(0.375, Balken, EICHE, V(x, -0.2, -0.1), V(x, h - 0.12, l), 0.26, 0.1);
            for i in 0..4 {
                let t = i as f32 / 3.;
                w.brett(0.39, EICHE, V(x, h * t - 0.3, l * t), V(x, h * t + 0.95, l * t), 0.1);
            }
            w.brett(0.4, HOLZ * 0.8, V(x, 0.92, 0.), V(x, h + 0.92, l), 0.085);
        }
        if !w.nah {
            w.flaeche(0.38, Brett, HOLZ * 0.8, &[V(breit * 0.5, 0., 0.), V(-breit * 0.5, 0., 0.), V(-breit * 0.5, h, l), V(breit * 0.5, h, l)]);
            return;
        }
        for i in 0..n as i32 {
            let t = (i as f32 + 0.5) / n;
            let c = HOLZ * w.los.zw(0.68, 1.);
            w.block(0.38, Brett, c, V(0., h * (i as f32 + 1.) / n - 0.03, l * t), V(breit - 0.04, 0.06, l / n + 0.04));
        }
    });
}
/// A thing from our yard at `p`, looking towards `blick`.
pub fn stelle(w: &mut Werk, p: V, blick: f32, bauen: impl FnOnce(&mut Werk)) {
    w.lokal(p + Y * HOF, Y.kreuz(kreis(blick)), bauen);
}
