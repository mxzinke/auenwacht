//! Swept roofs: straight rafters with sprockets at their feet, so that the tiles
//! run steeply down from the ridge and out gently over wide eaves. Battens,
//! boards, tiles, verge and snow all follow the one surface of `Dach`.
use super::*;

pub const BEGINN: f32 = 0.72;
pub const ENDE: f32 = 0.91;
/// The straight strips of one course break at the same places, so nothing pokes through.
pub const QUER: [f32; 5] = [-1., -0.5, 0., 0.5, 1.];
/// Top of the battens above the middle of the rafters.
pub(super) const LATTE: f32 = 0.178;

fn quer(nah: bool, gross: bool) -> &'static [f32] {
    match (nah, gross) {
        (true, _) => &QUER,
        (_, true) => &[-1., -0.5, 0.5, 1.],
        _ => &[-1., 1.],
    }
}
pub fn zeitpunkt(i: i32, n: i32) -> f32 {
    BEGINN + (ENDE - BEGINN) * (1. - (i + 1) as f32 / n as f32)
}
pub fn dachton(s: Stoff, c: V) -> V {
    if s == Ziegel { V(c.0 * 2.1, c.1 * 1.8, c.2 * 2.) } else { c }
}
pub fn dach(w: &mut Werk, b: f32, t: f32, h: f32, k: f32, s: Stoff, c: V) {
    Dach::neu(b, t, h, k).decke(w, s, c);
}

#[derive(Clone, Debug, PartialEq)]
pub struct Dach {
    b: f32,
    t: f32,
    pub(super) h: f32,
    pub k: f32,
    /// How far eaves and verge reach over the walls.
    pub aus: f32,
    pub ort: f32,
    /// The ridge runs out further than the eaves, and both its ends rise.
    pub nase: f32,
    auf: f32,
    /// Where the sprockets start, measured from the ridge.
    fuss: f32,
    pub zierde: u8,
    gaube: bool,
}
impl Dach {
    pub fn neu(b: f32, t: f32, h: f32, k: f32) -> Self {
        let gross = b > 3.;
        let ort = if gross { 0.48 } else { 0.36 };
        Self {
            b,
            t,
            h,
            k,
            aus: (0.28 + 0.052 * b).min(0.6),
            ort,
            nase: if gross { 0.2 } else { 0.07 },
            auf: (0.034 * (t / 2. + ort)).min(0.19),
            fuss: b * 0.29,
            zierde: 9,
            gaube: t < 1.,
        }
    }
    pub fn gaube(mut self) -> Self {
        self.gaube = true;
        self
    }
    pub fn weit(mut self, aus: f32, ort: f32) -> Self {
        (self.aus, self.ort) = (aus, ort);
        self
    }
    pub fn mit(mut self, zierde: u8) -> Self {
        self.zierde = zierde;
        self
    }
    fn rand(&self) -> f32 {
        self.b / 2. + self.aus
    }
    fn steigung(&self, x: f32) -> f32 {
        let u = ((x - self.fuss) / (self.rand() - self.fuss)).max(0.);
        self.k * (1. - 0.66 * u.min(1.))
    }
    /// Height of the middle of the rafters or sprockets.
    fn y(&self, x: f32) -> f32 {
        let oben = self.h + 0.136 + self.k * (self.b / 2. - x.min(self.fuss));
        let d = (x - self.fuss).max(0.);
        oben - d * (self.k + self.steigung(x)) / 2.
    }
    pub fn neigung(&self, x: f32) -> f32 {
        self.steigung(x.abs()).atan()
    }
    /// Underside of the boards over a gable wall.
    pub fn unter(&self, x: f32) -> f32 {
        self.y(x.abs()) + 0.03
    }
    /// Top of the tiles at `quer` metres across from the ridge and `laengs` along it. Beside the roof it goes on as at the edge.
    pub fn haut(&self, quer: f32, laengs: f32) -> f32 {
        let (x, t) = (quer.abs(), (quer.abs() / self.rand()).min(1.));
        let q = (laengs / self.tiefe(t)).clamp(-1., 1.);
        self.y(x) + (LATTE + 0.05) * self.steigung(x).hypot(1.) + self.auf * q * q * (1. - 0.6 * t)
    }
    /// How far the tiles reach across from the ridge, where they drip, and along it.
    pub fn reicht(&self) -> [f32; 2] {
        [self.rand() + 0.09, self.tiefe(1.)]
    }
    pub fn first(&self) -> f32 {
        self.y(0.)
    }
    /// Rounds the sweep into short straight pieces.
    pub(super) fn linie(&self) -> [[f32; 3]; 9] {
        let mut p = [[0.; 3]; 9];
        for i in 0..9 {
            let x = if i == 0 { 0. } else { self.fuss + (self.rand() - self.fuss) * (i - 1) as f32 / 7. };
            let y = self.y(x);
            let l = if i == 0 { 0. } else { p[i - 1][2] + (x - p[i - 1][0]).hypot(y - p[i - 1][1]) };
            p[i] = [x, y, l];
        }
        p
    }
    fn stufen(&self, nah: bool) -> &'static [usize] {
        match nah {
            true => &[0, 1, 2, 3, 4, 5, 6, 7, 8],
            _ if self.b < 3. => &[0, 2, 8],
            _ => &[0, 1, 3, 5, 8],
        }
    }
    /// Half the ridge with its overhang.
    pub(super) fn tiefe(&self, t: f32) -> f32 {
        self.t / 2. + self.ort + self.nase * (1. - t).powi(2)
    }
    /// Side `r`, distance `l` from the ridge, `q` from -1 to 1 along it, `hub` above the rafters.
    pub(super) fn punkt(&self, linie: &[[f32; 3]; 9], r: f32, l: f32, q: f32, hub: f32) -> V {
        let i = (1..8).find(|&i| l <= linie[i][2]).unwrap_or(8);
        let ([x, y, a], [u, v, b]) = (linie[i - 1], linie[i]);
        let g = (l - a) / (b - a);
        let (x, y) = (x + (u - x) * g, y + (v - y) * g);
        let m = self.steigung(x.max(0.));
        let n = V(m, 1., 0.).eins();
        let t = (l / linie[8][2]).clamp(0., 1.);
        V(r * (x + n.0 * hub), y + n.1 * hub + self.auf * q * q * (1. - 0.6 * t), -r * q * self.tiefe(t))
    }
    /// The same with its middle at `m`.
    pub fn decke_bei(&self, w: &mut Werk, m: V, s: Stoff, c: V) {
        w.lokal(m, X, |w| self.decke(w, s, c));
    }
    pub fn decke(&self, w: &mut Werk, s: Stoff, c: V) {
        let c = dachton(s, c);
        let (b, t, h, k) = (self.b, self.t, self.h, self.k);
        // Dormers bear on the main roof battens.
        let gaube = self.gaube;
        let zeit = |f: f32| if gaube { 0.551 + (f - 0.44) * 0.141 } else { f };
        let linie = self.linie();
        let ganz = linie[8][2];
        let mitte = Y * (h + k * b / 2.);
        let tiefe = self.tiefe(0.);
        w.brett(zeit(0.495), EICHE, mitte - Z * (tiefe - 0.03), mitte + Z * (tiefe - 0.03), 0.18);
        // Straight above the sprockets, then in steps.
        let stufen = self.stufen(w.nah);
        for r in [-1., 1.] {
            let p = |l: f32, q: f32, hub: f32| self.punkt(&linie, r, l, q, hub);
            // The plate carries the rafter at the post centre line.
            let auflager = 0.136 + k * 0.14 - 0.0815 * (1. + k * k).sqrt();
            let pfette = V(r * (b / 2. - 0.14), h + auflager * 0.5, 0.);
            w.kasten(zeit(0.452), Balken, EICHE, pfette, Z * (t / 2. + 0.201), Y * (auflager.abs() / 2.), -X * 0.09);
            if w.nah || b > 3. {
                self.sparren(w, r, mitte, &linie, zeit);
            }
            for paar in stufen.windows(2) {
                let (a, e) = (linie[paar[0]][2], linie[paar[1]][2]);
                for q in quer(w.nah, b >= 4.5).windows(2) {
                    for hub in [0.113, 0.047] {
                        let mut ecken = [p(a, q[0], hub), p(e, q[0], hub), p(e, q[1], hub), p(a, q[1], hub)];
                        if hub < 0.1 {
                            ecken.reverse();
                            ecken.rotate_left(1);
                        }
                        w.flaeche(zeit(0.527), Brett, if hub < 0.1 { HOLZ * 0.62 } else { EICHE * 1.25 }, &ecken);
                    }
                    if paar[1] == 8 {
                        w.flaeche(zeit(0.527), Balken, EICHE * 1.35, &[p(e, q[0], 0.113), p(e, q[0], -0.03), p(e, q[1], -0.03), p(e, q[1], 0.113)]);
                    }
                }
            }
            self.schluss(w, r, zeit(0.56));
            let feld = Feld { laenge: ganz, halb: self.tiefe(0.5), ort: &|l, q, hub| p(l, q, LATTE + hub) };
            if w.nah {
                feld.latten(w, sorte(s).reihe, zeit);
            }
            if s == Stroh {
                reet::seite(w, &feld, c);
            } else {
                feld.legen(w, s, c, b >= 4.5);
            }
            for z in [-1., 1.] {
                self.ortgang(w, r, z, &linie, s, c, zeit);
            }
        }
        self.reiter(w, s, c);
    }
    /// Rafters bear on ridge and plate, the sprockets are nailed onto them.
    fn sparren(&self, w: &mut Werk, r: f32, mitte: V, linie: &[[f32; 3]; 9], zeit: impl Fn(f32) -> f32) {
        let (b, t, k) = (self.b, self.t, self.k);
        let n = (t / 0.82).ceil() as i32;
        let a = mitte + Y * 0.136;
        let e = V(r * (b / 2. + 0.1), self.h - 0.1 * k + 0.136, 0.);
        let q = |j: i32| (t - 0.28) * (j as f32 / n as f32 - 0.5);
        for j in 0..=n {
            let z = Z * q(j);
            let f = zeit(0.497 + j as f32 / n as f32 * 0.028);
            if !w.nah && j != 0 && j != n / 2 && j != n {
                continue;
            }
            w.brett(f, EICHE, a + z, e + z, 0.163);
            if !w.nah {
                continue;
            }
            let ring = |i: usize| {
                let [x, y, _] = linie[i];
                let m = self.steigung(x);
                let n = V(r * m, 1., 0.).eins();
                let kopf = if i == 8 { 0.06 } else { 0. };
                [(-0.085 + kopf, -0.07), (-0.085 + kopf, 0.07), (0.05, 0.07), (0.05, -0.07)].map(|(hub, breit)| V(r * x, y, 0.) + n * hub + z + Z * breit)
            };
            w.zug(f, Balken, EICHE * 1.15, &[ring(2), ring(4), ring(6), ring(8)], false);
        }
    }
    /// Closes the wedge between plate, rafters and sweep.
    fn schluss(&self, w: &mut Werk, r: f32, f: f32) {
        let (x, t) = (self.b / 2. - 0.052, self.t / 2. - 0.075);
        for q in quer(w.nah, self.b >= 4.5).windows(2) {
            let (a, b) = (r * q[1] * t, r * q[0] * t);
            let hoch = |q: f32| self.unter(x) + self.auf * 0.5 * q * q * (t / (t + self.ort)).powi(2);
            w.flaeche(f, Brett, HOLZ * 0.5, &[V(r * x, self.h, b), V(r * x, hoch(q[0]), b), V(r * x, hoch(q[1]), a), V(r * x, self.h, a)]);
        }
        let n = if w.nah { 3 } else { 1 };
        for z in [-1., 1.] {
            for i in 0..n {
                let x = |i: i32| self.fuss + (self.b / 2. - self.fuss) * i as f32 / n as f32;
                let gerade = |x: f32| self.h + self.k * (self.b / 2. - x) - 0.04;
                let p = |x: f32, y: f32| V(r * x, y, z * t);
                let (a, b) = (x(i), x(i + 1));
                let hoch = |x: f32| self.unter(x) + self.auf * 0.45;
                let mut ecken = [p(b, gerade(b)), p(b, hoch(b)), p(a, hoch(a)), p(a, gerade(a))];
                if r * z < 0. {
                    ecken.reverse();
                    ecken.rotate_left(2);
                }
                w.flaeche(f, Brett, HOLZ * 0.8, &ecken);
            }
        }
    }
    /// Barge board with a carved edge and the fat roll of verge tiles on it.
    fn ortgang(&self, w: &mut Werk, r: f32, z: f32, linie: &[[f32; 3]; 9], s: Stoff, c: V, zeit: impl Fn(f32) -> f32) {
        let ganz = linie[8][2];
        let p = |l: f32, hub: f32, aus: f32| self.punkt(linie, r, l, -r * z, hub) + Z * (z * aus);
        let stufen: Vec<f32> = self.stufen(w.nah).iter().map(|&i| linie[i][2]).collect();
        let gross = self.b > 3.;
        let tief = if gross { -0.21 } else { -0.1 };
        let brett: Vec<_> = stufen.iter().map(|&l| [p(l, tief, -0.03), p(l, tief, 0.055), p(l, 0.16, 0.055), p(l, 0.16, -0.03)]).collect();
        let ton = EICHE * 1.35;
        w.zug(zeit(0.54), Balken, ton, &brett, false);
        if w.nah && gross {
            let n = (ganz / 0.27).round() as i32;
            for i in 0..n {
                let l = |t: f32| ganz * (i as f32 + t) / n as f32;
                let mut zunge = [
                    p(l(0.04), tief + 0.01, 0.03),
                    p(l(0.04), tief - 0.045, 0.03),
                    p(l(0.3), tief - 0.105, 0.03),
                    p(l(0.7), tief - 0.105, 0.03),
                    p(l(0.96), tief - 0.045, 0.03),
                    p(l(0.96), tief + 0.01, 0.03),
                ];
                if r * z < 0. {
                    zunge.reverse();
                }
                w.flaeche(zeit(0.543), Balken, ton * 0.86, &zunge);
            }
            let m = p(ganz - 0.03, tief + 0.12, 0.);
            w.rund(zeit(0.543), Balken, ton * 1.1, m - Z * 0.055, m + Z * 0.085, 0.165);
        }
        let dick = if s == Stroh {
            0.27
        } else if gross {
            0.112
        } else {
            0.07
        };
        let hoch = LATTE + if s == Stroh { -0.01 } else { 0.022 };
        let halb = |l: f32, d: f32, nah: bool| {
            let winkel: &[f32] = if nah { &[-0.5, 0.35, 1.2, 1.94, 2.8, 3.64] } else { &[-0.4, 1.57, 3.54] };
            let h = hoch + if nah { 0. } else { 0.02 };
            winkel.iter().map(|a| p(l, h + d * a.sin(), d * a.cos() * if a.cos() > 0. { 1. } else { 1.2 })).collect::<Vec<_>>()
        };
        if !w.nah {
            let rohr: Vec<_> = stufen.iter().map(|&l| halb(l * 1.012, dick, false)).collect();
            w.zug_offen(0.914, s, c * 1.05, &rohr);
            return;
        }
        let n = (ganz / if s == Stroh { 1.1 } else { 0.4 }).round() as i32;
        for i in 0..n {
            let e = ganz / n as f32;
            let l = i as f32 * e;
            let farbe = tonwahl(s, c, &mut w.los) * 1.08;
            let ende = halb(l + e * 1.1, dick * w.los.zw(1., 1.1), true);
            let mitte = halb(l + e * 0.55, dick * 0.94, true);
            w.zug_offen(0.914, s, farbe, &[halb(l, dick * 0.82, true), mitte, ende.clone()]);
            let m = ende.iter().fold(X * 0., |a, &b| a + b) * (1. / ende.len() as f32);
            for q in ende.windows(2) {
                let mut d = [m, q[0], q[1]];
                if r * z > 0. {
                    d.reverse();
                }
                w.flaeche(0.914, s, farbe * 0.5, &d);
            }
        }
    }
    /// Ridge tiles lap one another, the last ones rise a little.
    fn reiter(&self, w: &mut Werk, s: Stoff, c: V) {
        let gross = self.b > 3.;
        let tiefe = self.tiefe(0.) + 0.07;
        let first = |t: f32| V(0., self.first() + self.auf * t * t + LATTE * (1. + self.k * self.k).sqrt(), t * tiefe);
        if s == Stroh {
            return reet::first(w, &first, tiefe, self.k, c);
        }
        let g = if gross { 1. } else { 0.62 };
        let k = self.k;
        let ring = |t: f32, d: f32, hub: f32| {
            let (a, d) = (first(t) + Y * hub, d * g);
            [(0.27, -0.27 * k + 0.02), (0.235, -0.13 * k + 0.05), (0.13, 0.1), (0., 0.15), (-0.13, 0.1), (-0.235, -0.13 * k + 0.05), (-0.27, -0.27 * k + 0.02)]
                .map(|(x, y)| a + V(x * d, y * d, 0.))
                .to_vec()
        };
        let n = if w.nah {
            (tiefe * 4.4).ceil() as i32
        } else if gross {
            4
        } else {
            1
        };
        for j in 0..n {
            let t = |i: f32| 2. * i / n as f32 - 1.;
            let farbe = tonwahl(s, c, &mut w.los) * 1.12;
            let (von, bis) = (j as f32, (j + 1) as f32);
            if !w.nah {
                w.zug_offen(0.918, s, c * 1.12, &[ring(t(von), 1., 0.), ring(t(bis), 1., 0.)]);
            } else {
                w.zug_offen(0.918, s, farbe, &[ring(t(von), 0.94, 0.), ring(t(bis), 1.07, 0.02)]);
            }
            let lippe = ring(t(bis), if w.nah { 1.07 } else { 1. }, if w.nah { 0.02 } else { 0. });
            for (i, z) in [(j == 0, -1.), (w.nah || j == n - 1, 1.)] {
                if i {
                    let rand = if z < 0. { ring(-1., 0.94, 0.) } else { lippe.clone() };
                    let m = first(if z < 0. { -1. } else { t(bis) }) - Y * (0.2 * g);
                    for q in rand.windows(2) {
                        let mut d = [m, q[0], q[1]];
                        if z < 0. {
                            d.reverse();
                        }
                        w.flaeche(0.918, s, farbe * 0.6, &d);
                    }
                }
            }
        }
        if !gross {
            return;
        }
        // Both levels of detail must choose alike.
        let zierde = if self.zierde < 9 { self.zierde } else { ((self.t * 71. + self.b * 37.) as u32 % 3) as u8 };
        for z in [-1., 1.] {
            let m = V(0., self.first() + self.auf, z * (self.tiefe(0.) + 0.02));
            match zierde {
                // A turned post in the point of the gable.
                0 => {
                    w.pfahl(0.922, m - Y * 0.62, 1.2, 0.13);
                    let o = m + Y * 0.5;
                    if w.nah {
                        w.kranz(0.924, Balken, HOLZ, o, &[(0.05, 0.), (0.13, 0.07), (0.14, 0.15), (0.05, 0.25), (0.07, 0.3), (0., 0.52)], 8);
                        w.rund(0.924, Balken, HOLZ, m - Y * 0.7, m - Y * 0.6, 0.11);
                    } else {
                        w.kranz(0.924, Balken, HOLZ, o, &[(0.13, 0.), (0., 0.52)], 4);
                    }
                }
                // The barge boards cross and end in horns.
                1 => {
                    for r in [-1., 1.] {
                        let d = V(-r, k, 0.).eins();
                        let a = m + V(0., 0., z * 0.06 * r) + V(r * 0.22, -0.22 * k, 0.);
                        w.balken(0.922, Balken, HOLZ, a, a + d * 0.86, 0.2, 0.06);
                        let e = a + d * 0.8;
                        w.balken(0.924, Balken, HOLZ, e, e + V(-r * 0.25, 0.06, 0.), 0.13, 0.06);
                    }
                }
                // A small hood with a knob.
                _ => {
                    let o = m + Y * 0.3 - Z * (z * 0.03);
                    w.block(0.922, Balken, EICHE, m + Y * 0.16, V(0.17, 0.5, 0.17));
                    w.kranz(0.924, Eisen, KUPFER, o, &[(0.17, 0.02), (0.15, 0.13), (0.06, 0.2), (0., 0.42)], if w.nah { 8 } else { 4 });
                }
            }
        }
    }
}

pub struct Sorte {
    pub reihe: f32,
    pub breit: f32,
    pub dick: f32,
    pub ecke: f32,
    pub wirr: f32,
}
pub fn sorte(s: Stoff) -> Sorte {
    match s {
        Stroh => Sorte { reihe: 0.62, breit: 0.27, dick: 0.115, ecke: 0.05, wirr: 0.5 },
        Schindel => Sorte { reihe: 0.4, breit: 0.31, dick: 0.052, ecke: 0.035, wirr: 0.36 },
        _ => Sorte { reihe: 0.36, breit: 0.34, dick: 0.058, ecke: 0.085, wirr: 0.05 },
    }
}
/// No two tiles come out of the kiln alike, but they stay one family.
pub fn tonwahl(s: Stoff, c: V, los: &mut Los) -> V {
    let c = c * if s == Stroh { los.zw(0.87, 1.12) } else { los.zw(0.8, 1.2) };
    let z = los.zw(0., 1.);
    if c.2 > c.0 {
        return if z < 0.12 {
            V(c.0 * 1.7, c.1 * 1.25, c.2 * 0.95)
        } else if z < 0.3 {
            c * 0.8
        } else {
            c
        };
    }
    match s {
        Stroh => V(c.0, c.1 * (0.96 + 0.09 * z), c.2),
        Schindel if z < 0.2 => V(c.0 * 1.2, c.1 * 1.25, c.2 * 1.3),
        Schindel if z < 0.36 => V(c.0 * 0.74, c.1 * 0.68, c.2 * 0.66),
        Schindel => c,
        _ if z < 0.16 => V(c.0 * 1.12, c.1 * 1.55, c.2 * 1.25),
        _ if z < 0.32 => V(c.0 * 0.72, c.1 * 0.62, c.2 * 0.8),
        _ if z < 0.42 => V(c.0 * 0.86, c.1 * 1.08, c.2 * 1.25),
        _ => c,
    }
}

/// A stretch of roof to be covered: `ort` takes the way down, the place across from -1 to 1 and the height.
pub struct Feld<'a> {
    pub laenge: f32,
    pub halb: f32,
    pub ort: &'a dyn Fn(f32, f32, f32) -> V,
}
impl Feld<'_> {
    pub fn reihen(&self, reihe: f32) -> i32 {
        (self.laenge / reihe).round().max(1.) as i32
    }
    fn latten(&self, w: &mut Werk, reihe: f32, zeit: impl Fn(f32) -> f32) {
        let n = self.reihen(reihe);
        for i in 0..n {
            let l = self.laenge * (i as f32 + 0.76) / n as f32;
            let f = zeit(0.529 + i as f32 / n as f32 * 0.01);
            for q in QUER.windows(2) {
                let p = |l: f32, q: f32, hub| (self.ort)(l, q * 0.99, hub);
                w.flaeche(f, Balken, EICHE, &[p(l, q[0], -0.022), p(l + 0.08, q[0], -0.022), p(l + 0.08, q[1], -0.022), p(l, q[1], -0.022)]);
                w.flaeche(f, Balken, EICHE * 0.6, &[p(l + 0.08, q[0], -0.022), p(l + 0.08, q[0], -0.066), p(l + 0.08, q[1], -0.066), p(l + 0.08, q[1], -0.022)]);
            }
        }
    }
    /// Every tile with its own thick lip. From afar whole courses, on which the shader draws the joints.
    pub fn legen(&self, w: &mut Werk, s: Stoff, c: V, reihenweise: bool) {
        let Sorte { reihe, breit, dick, ecke, wirr } = sorte(s);
        let n = self.reihen(reihe);
        let m = (self.halb * 2. / breit).round().max(2.) as i32;
        let e = self.laenge / n as f32;
        let p = self.ort;
        if !w.nah {
            let schritt = if reihenweise { 1 } else { ((n + 2) / 3).max(1) };
            let mut i = 0;
            while i < n {
                let j = (i + schritt).min(n);
                let f = if reihenweise { zeitpunkt(i, n) } else { 0.805 };
                let (a, b) = (i as f32 * e, j as f32 * e + 0.035);
                let farbe = c * if reihenweise { w.los.zw(0.93, 1.07) } else { 1. };
                let quer = quer(false, reihenweise);
                for q in quer.windows(2) {
                    let ecken = [p(a, q[0], -0.01), p(b, q[0], dick), p(b, q[1], dick), p(a, q[1], -0.01)];
                    w.flaeche(f, s, farbe * 1.03, &ecken);
                    let u = |q: f32| 500. + (q + 1.) * 0.5 * m as f32;
                    w.bild(s, &[[u(q[0]), i as f32], [u(q[0]), j as f32], [u(q[1]), j as f32], [u(q[1]), i as f32]]);
                    w.flaeche(f, s, farbe * 0.42, &[p(b, q[0], dick), p(b + 0.02, q[0], -0.02), p(b + 0.02, q[1], -0.02), p(b, q[1], dick)]);
                }
                i = j;
            }
            return;
        }
        let mut los = w.los;
        // Few roofs were ever mended, and the new tiles have weathered since.
        let geflickt = m >= 13 && los.zw(0., 1.) < 0.25;
        let flicken = (los.zw(0.23, 0.76) * m as f32, los.zw(0.23, 0.76) * n as f32);
        let phase = los.zw(0., 6.28);
        for i in 0..n {
            let f = zeitpunkt(i, n);
            let l = i as f32 * e;
            let reihe = c * w.los.zw(0.94, 1.06) * if i == n - 1 { 0.85 } else { 1. };
            // Dark backing visible in the narrow gaps between the plates.
            for q in QUER.windows(2) {
                w.flaeche(f, s, reihe * 0.2, &[p(l, q[0], -0.02), p(l + e, q[0], -0.02), p(l + e, q[1], -0.02), p(l, q[1], -0.02)]);
            }
            let versatz = (i % 2) as f32 * 0.5;
            let mut links = 0.;
            let ende = m + i % 2;
            for j in 0..ende {
                let rechts = if j + 1 == ende { m as f32 } else { j as f32 + 1. - versatz + w.los.zw(-wirr, wirr) * 0.5 };
                let x = |x: f32| 2. * x / m as f32 - 1.;
                let luft = if s == Stroh { 0. } else { 0.02 };
                let (a, b) = (x(links + luft), x(rechts - luft));
                let breite = rechts - links;
                links = rechts;
                let welle = (phase + j as f32 * 0.62 + i as f32 * 0.34).sin();
                // Bundles end where they like.
                let lang = if s == Stroh { w.los.zw(0.02, if i == n - 1 { 0.08 } else { 0.24 }) } else { w.los.zw(0.06, 0.16) };
                let unten = l + e * (1. + lang) + 0.018 * welle;
                let hub = dick * w.los.zw(0.86, 1.28);
                let kipp = w.los.zw(-0.013, 0.013) * breite.min(1.) * if s == Stroh { 0.5 } else { 1. };
                let mut farbe = tonwahl(s, reihe, &mut w.los);
                if geflickt {
                    let (dx, dy) = (j as f32 - flicken.0, i as f32 - flicken.1);
                    if dx * dx + dy * dy * 1.67 < los.zw(3.1, 8.35) {
                        farbe = V(farbe.0 * 1.25, farbe.1 * 1.5, farbe.2 * 1.3);
                    }
                }
                let cut = ecke.min(e * 0.4);
                let quer = (cut * 1.1 / breit / breite.max(0.3)).min(0.27) * (b - a);
                let flach = if s == Stroh { 0.97 } else { 0.86 };
                let platte = [
                    p(l, a, -0.017),
                    p(unten - cut, a, hub * flach + kipp),
                    p(unten, a + quer, hub + kipp),
                    p(unten, b - quer, hub - kipp),
                    p(unten - cut, b, hub * flach - kipp),
                    p(l, b, -0.017),
                ];
                w.platte(f, s, farbe, platte);
                // Rake the lip so the thickness also reads from directly above.
                let tief = [p(unten - cut + 0.012, a, -0.02), p(unten + 0.018, a + quer, -0.02), p(unten + 0.018, b - quer, -0.02), p(unten - cut + 0.012, b, -0.02)];
                for g in 0..3 {
                    w.flaeche(f, s, farbe * if g == 1 { 0.44 } else { 0.36 }, &[platte[g + 1], tief[g], tief[g + 1], platte[g + 2]]);
                }
            }
        }
    }
}
/// A flat stretch: from `a` down along `fall`, `quer` is half the width.
pub fn deckung(w: &mut Werk, a: V, fall: V, quer: V, s: Stoff, c: V) {
    let (u, normal) = (fall.eins(), fall.kreuz(quer).eins());
    let ort = |l: f32, q: f32, hub: f32| a + u * l + quer * q + normal * hub;
    Feld { laenge: fall.lang(), halb: quer.lang(), ort: &ort }.legen(w, s, c, false);
}

// Occasional plates of green and purple slate.
pub fn schiefer(c: V, los: Los) -> V {
    if c.2 < c.0 * 1.35 {
        return c;
    }
    // Brightness uses the high bits. Keep the hue independent.
    match (los.0 >> 24) & 31 {
        0 => V(c.0 * 1.016, c.1 * 1.056, c.2 * 0.939),
        1 => V(c.0 * 1.083, c.1 * 0.967, c.2 * 1.005),
        _ => c,
    }
}
