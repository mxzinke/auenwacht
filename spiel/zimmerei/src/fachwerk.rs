use super::*;

pub const SOHLE: f32 = 0.46;
pub const UNTEN: f32 = SOHLE + 0.18;
pub const TRAUFE: f32 = 3.52;
pub const OBEN: f32 = TRAUFE - 0.18;
const BRUST: f32 = 1.48;
const STURZ: f32 = 2.76;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Feld {
    Strebe(f32),
    Wand,
    Tuer,
    Fenster,
}
#[derive(Clone, Copy, Debug)]
struct Fach {
    links: f32,
    rechts: f32,
    art: Feld,
}
impl Fach {
    fn mitte(self) -> f32 {
        (self.links + self.rechts) * 0.5
    }
    fn strebe(self, r: f32) -> [V; 4] {
        let (l, h) = (self.links, self.rechts);
        let (a, b) = if r > 0. { (l, h - 0.17) } else { (h - 0.17, l) };
        [V(a + 0.17, UNTEN, 0.), V(b + 0.17, OBEN, 0.), V(b, OBEN, 0.), V(a, UNTEN, 0.)]
    }
}
pub struct Wand {
    rand: f32,
    felder: Vec<Fach>,
    knie: f32,
}
impl Wand {
    pub fn neu(l: f32, seite: usize, variante: bool) -> Self {
        let rand = l / 2. - 0.14;
        let n = (rand * 2. / 1.2).round() as i32;
        let d = 2. * rand / n as f32;
        let tuer = if seite == 0 { if variante { n - 2 } else { 1 } } else { -1 };
        let felder = (0..n)
            .map(|j| {
                let art = if j == 0 {
                    Feld::Strebe(1.)
                } else if j == n - 1 {
                    Feld::Strebe(-1.)
                } else if j == tuer {
                    Feld::Tuer
                } else if (seite == 0 && (j == 1 && variante || j == n - 2 && !variante)) || (seite != 0 && (j == 1 || j == n - 2 && n >= 5)) || (n >= 7 && j == 3 && variante) {
                    Feld::Fenster
                } else {
                    Feld::Wand
                };
                let x = -rand + j as f32 * d;
                Fach { links: x + 0.09, rechts: x + d - 0.09, art }
            })
            .collect();
        Self { rand, felder, knie: 0. }
    }
    pub fn kniestock(mut self, h: f32) -> Self {
        self.knie = h;
        self
    }
    pub fn tuer(&self) -> Option<f32> {
        self.felder.iter().find(|f| f.art == Feld::Tuer).map(|f| f.mitte())
    }
    pub fn fenster(&self) -> Option<f32> {
        self.felder.iter().find(|f| f.art == Feld::Fenster).map(|f| f.mitte())
    }
    pub fn stelle(&self, w: &mut Werk, giebel: bool, k: f32, s: Stoff, c: V, blumen: bool) {
        let a = self.rand;
        let ende = if giebel { a + 0.09 } else { a - 0.09 };
        for (f, y) in [(0.19, SOHLE), (0.37, OBEN)] {
            holz(w, f, -ende, ende, y, y + 0.18, false);
        }
        for (j, fach) in self.felder.iter().enumerate() {
            let Fach { links: l, rechts: r, art } = *fach;
            let f = j as f32 / self.felder.len() as f32;
            if j != 0 || giebel {
                holz(w, 0.24 + f * 0.09, l - 0.18, l, UNTEN, OBEN, true);
            }
            let fuellung = |w: &mut Werk, lo, hi| gefach(w, 0.58 + 0.11 * f, s, c, l, r, lo, hi);
            match art {
                Feld::Strebe(richtung) => {
                    kantholz(w, 0.406, fach.strebe(richtung));
                    fuellung(w, UNTEN, OBEN);
                }
                Feld::Wand => {
                    holz(w, 0.39, l, r, BRUST - 0.14, BRUST, false);
                    fuellung(w, UNTEN, BRUST - 0.14);
                    fuellung(w, BRUST, OBEN);
                }
                Feld::Tuer | Feld::Fenster => {
                    holz(w, 0.412, l, r, STURZ, STURZ + 0.15, false);
                    fuellung(w, STURZ + 0.15, OBEN);
                    if art == Feld::Tuer {
                        tuer(w, fach.mitte(), r - l);
                    } else {
                        holz(w, 0.395, l, r, BRUST - 0.14, BRUST, false);
                        fuellung(w, UNTEN, BRUST - 0.14);
                        fenster(w, fach.mitte(), BRUST, STURZ, r - l, self.felder.len() > 4, blumen && (j == 1 || self.tuer().is_some()));
                    }
                }
            }
        }
        if !giebel && !w.nah {
            for r in [-1., 1.] {
                w.tafel(0.325, Balken, EICHE, V(r * a, (TRAUFE + SOHLE) / 2., 0.09), Y * ((TRAUFE - SOHLE) / 2.), -X * 0.09);
            }
        }
        if giebel {
            holz(w, 0.325, a - 0.09, a + 0.09, UNTEN, OBEN, true);
        }
        let (s, c) = if s == Bruchstein { (Putz, KALK) } else { (s, c) };
        if self.knie > 0. {
            let oben = TRAUFE + self.knie - 0.151;
            for (j, fach) in self.felder.iter().enumerate() {
                let (l, r) = (fach.links, fach.rechts);
                if j != 0 || giebel {
                    w.pfahl(0.418, V(l - 0.09, TRAUFE, 0.), self.knie - 0.151, 0.18);
                }
                if matches!(fach.art, Feld::Fenster) && j == 1 {
                    w.block(0.426, Balken, EICHE, V(fach.mitte(), TRAUFE + 0.189, 0.), V(r - l, 0.117, 0.167));
                    fenster(w, fach.mitte(), TRAUFE + 0.247, oben, r - l, false, false);
                    w.tafel(0.668, s, c, V(fach.mitte(), TRAUFE + 0.066, 0.065), X * ((r - l) / 2.), Y * 0.066);
                } else {
                    w.tafel(0.668, s, c, V(fach.mitte(), (TRAUFE + oben) / 2., 0.065), X * ((r - l) / 2.), Y * ((oben - TRAUFE) / 2.));
                }
            }
            if giebel {
                w.pfahl(0.418, V(a, TRAUFE, 0.), self.knie - 0.151, 0.18);
            }
            holz(w, 0.431, -ende, ende, oben, oben + 0.151, false);
        }
        if giebel {
            w.lokal(Y * self.knie, X, |w| giebelwand(w, a, k, s, c));
        }
    }
}

fn holz(w: &mut Werk, f: f32, l: f32, r: f32, b: f32, h: f32, senkrecht: bool) {
    let mut p = [V(l, b, 0.), V(r, b, 0.), V(r, h, 0.), V(l, h, 0.)];
    if senkrecht {
        p.rotate_left(1);
    }
    kantholz(w, f, p);
}

// Keep both bearing surfaces flush. Chamfer only the two long edges.
fn kantholz(w: &mut Werk, f: f32, p: [V; 4]) {
    let tiefe = w.los.zw(0.087, 0.091);
    let c = EICHE * w.los.zw(0.82, 1.15);
    let z = Z * tiefe;
    if !w.nah {
        w.flaeche(f, Balken, c, &p.map(|v| v + z));
        for (i, j) in [(0, 1), (2, 3)] {
            w.flaeche(f, Balken, c, &[p[i] - z, p[j] - z, p[j] + z, p[i] + z]);
        }
        return;
    }
    let fase = (p[3] - p[0]).eins();
    let a = fase * w.los.zw(0.007, 0.015);
    let b = (p[2] - p[1]).eins() * w.los.zw(0.007, 0.015);
    let [l, r, o, u] = p;
    let front = [l + a + z, r + b + z, o - b + z, u - a + z];
    w.flaeche(f, Balken, c, &front);
    let e = z - Z * 0.012;
    for (i, j) in [(0, 1), (2, 3)] {
        let (x, y) = (p[i], p[j]);
        w.flaeche(f, Balken, c * 1.14, &[x + e, y + e, front[j]]);
        w.flaeche(f, Balken, c * 1.14, &[x + e, front[j], front[i]]);
        w.flaeche(f, Balken, c, &[x - z, y - z, y + e, x + e]);
    }
    w.flaeche(f, Balken, c, &[r - z, l - z, u - z, o - z]);
    for (i, j) in [(1, 2), (3, 0)] {
        let (x, y) = (p[i], p[j]);
        w.flaeche(f, Balken, c, &[x - z, y - z, y + e, front[j], front[i], x + e]);
    }
}
#[allow(clippy::too_many_arguments)]
fn gefach(w: &mut Werk, f: f32, s: Stoff, c: V, l: f32, r: f32, b: f32, h: f32) {
    let c = c * w.los.zw(0.94, 1.04);
    let m = V((l + r) * 0.5, (b + h) * 0.5, 0.065);
    let x = X * ((r - l) * 0.5);
    let y = Y * ((h - b) * 0.5);
    if s == Bruchstein {
        w.tafel(f, s, KALK * 0.53, m - Z * 0.012, x, y);
        if w.nah {
            let n = ((h - b) / 0.158).ceil() as i32;
            let d = (h - b) / n as f32;
            for i in 0..n {
                for j in 0..4 + i % 2 {
                    let a = (j as f32 - (i % 2) as f32 * 0.5).max(0.);
                    let e = (j as f32 + 1. - (i % 2) as f32 * 0.5).min(4.);
                    let ton = c * w.los.zw(0.63, 1.34);
                    w.tafel(f, Putz, ton, V(l + (r - l) * (a + e) / 8., b + d * (i as f32 + 0.5), 0.066), X * ((r - l) * (e - a) / 8. - 0.006), Y * (d / 2. - 0.006));
                }
            }
        } else {
            w.tafel(f, Putz, c, m, x, y);
        }
        return;
    }
    if !w.nah || s == Brett {
        w.tafel(f, s, c, m, y, -x);
        return;
    }
    let p = [m - x - y, m + x - y, m + x + y, m - x + y];
    let q = p.map(|a| a + (m - a) * w.los.zw(0.018, 0.069) + Z * w.los.zw(0.001, 0.006));
    let mitte = m + Z * 0.006;
    for i in 0..4 {
        let j = (i + 1) % 4;
        w.flaeche(f, s, c * 0.8, &[p[i], p[j], q[j]]);
        w.flaeche(f, s, c * 0.92, &[q[j], q[i], p[i]]);
        w.flaeche(f, s, c, &[q[i], q[j], mitte]);
    }
}
fn giebelwand(w: &mut Werk, a: f32, k: f32, s: Stoff, c: V) {
    let h = TRAUFE;
    let spitze = h + (a + 0.14) * k;
    let br = 0.48;
    let kehl = (h + 1.53).min(spitze - 0.76 * k - 0.16);
    let e = (spitze - kehl) / k;
    let basis = a + 0.14;
    let p = |x, y| V(x, y, 0.061);
    for r in [-1., 1.] {
        let mut seite = [p(br * r, h), p(basis * r, h), p(e * r, kehl), p(br * r, kehl)];
        if r < 0. {
            seite.reverse();
        }
        w.flaeche(0.684, s, c, &seite);
        holz(w, 0.484, br * r + 0.07 * r - 0.07, br * r + 0.07 * r + 0.07, h, kehl, true);
    }
    w.flaeche(0.685, s, c, &[p(-e, kehl), p(e, kehl), p(0., spitze)]);
    let breite = e - 0.14 / k;
    kantholz(w, 0.49, [V(-e, kehl, 0.), V(e, kehl, 0.), V(breite, kehl + 0.14, 0.), V(-breite, kehl + 0.14, 0.)]);
    holz(w, 0.493, -0.076, 0.076, kehl + 0.14, spitze - 0.076 * k, true);
    holz(w, 0.484, -br, br, h + 0.21, h + 0.34, false);
    gefach(w, 0.645, s, c, -br, br, h, h + 0.21);
    fenster(w, 0., h + 0.34, kehl, br * 2., false, false);
}

fn tuer(w: &mut Werk, x: f32, b: f32) {
    let m = V(x, (STURZ + UNTEN) * 0.5, 0.04);
    let y = (STURZ - UNTEN) * 0.5;
    w.tafel(0.94, Brett, HOLZ, m, Y * y, -X * (b / 2.));
    if !w.nah {
        return;
    }
    for r in [-1., 1.] {
        let p = m + Y * (y - 0.23) * r;
        w.block(0.954, Balken, EICHE, p + Z * 0.035, V(b - 0.02, 0.145, 0.067));
        w.block(0.96, Eisen, METALL, p + Z * 0.08 - X * (b * 0.31), V(b * 0.49, 0.053, 0.026));
    }
    w.rund(0.961, Eisen, METALL, m + X * (b / 2. - 0.12), m + X * (b / 2. - 0.12) + Z * 0.108, 0.059);
}
pub fn fenster(w: &mut Werk, x: f32, b: f32, h: f32, breite: f32, laden: bool, blumen: bool) {
    let m = V(x, (b + h) / 2., 0.018);
    let dx = breite / 2.;
    let dy = (h - b) / 2.;
    w.tafel(0.936, Glas, FENSTER, m, X * dx, Y * dy);
    if !w.nah {
        w.tafel(0.944, Balken, HOLZ, m + Z * 0.015, Y * dy, -X * 0.031);
        w.tafel(0.945, Balken, HOLZ, m + Z * 0.019, X * dx, Y * 0.031);
    }
    if w.nah {
        for r in [-1., 0., 1.] {
            let d = if r == 0. { 0.043 } else { 0.067 };
            w.block(0.944, Balken, HOLZ, m + X * ((dx - 0.033) * r) + Z * 0.036, V(d, h - b, 0.08));
            w.block(0.945, Balken, HOLZ, m + Y * ((dy - 0.033) * r) + Z * 0.024, V(breite - 0.13, d, 0.064));
        }
        w.block(0.95, Brett, HOLZ, V(x, b - 0.022, 0.14), V(breite + 0.21, 0.075, 0.23));
    }
    if laden {
        for r in [-1., 1.] {
            let p = m + X * ((dx * 1.5 + 0.055) * r) + Z * 0.121;
            if !w.nah {
                w.tafel(0.96, Brett, BLAU, p, Y * dy, -X * (dx * 0.48));
                continue;
            }
            w.kasten(0.956, Brett, BLAU, p, Y * dy, -X * (dx * 0.48), Z * 0.034);
            for j in [-1., 1.] {
                let scharnier = p + Y * ((dy - 0.135) * j) - X * (r * dx * 0.37);
                w.block(0.962, Eisen, METALL, scharnier + Z * 0.085, V(0.168, 0.038, 0.022));
                w.block(0.961, Balken, BLAU * 1.36, p + Y * ((dy - 0.135) * j) + Z * 0.056, V(dx, 0.093, 0.044));
            }
        }
    }
    if blumen && w.nah {
        let p = V(x, b - 0.082, 0.286);
        w.block(0.971, Brett, EICHE * 1.42, p, V(breite + 0.17, 0.194, 0.25));
        w.block(0.975, Balken, HOLZ, p + Y * 0.077, V(breite + 0.204, 0.043, 0.28));
        for j in 0..13 {
            let a = p + X * (breite * (j as f32 / 12. - 0.5)) + Y * 0.1 + Z * w.los.zw(-0.08, 0.095);
            let b = a + Y * w.los.zw(0.045, 0.23) + Z * w.los.zw(0.03, 0.14);
            let gruen = V(0.137, 0.297, 0.024) * w.los.zw(0.55, 1.34);
            w.pflanze(j, |w| {
                w.laub(a, b, gruen, 0.094);
                if j % 3 != 0 {
                    w.laub(b - Y * 0.033, b + Y * 0.054, if j % 4 == 0 { V(1., 0.64, 0.04) } else { V(0.98, 0.095, 0.027) }, 0.056);
                }
            });
        }
    }
}
impl Werk {
    pub fn laub(&mut self, a: V, b: V, c: V, r: f32) {
        let m = (a + b) * 0.5;
        let ring = [m + X * r, m - Z * r, m - X * r, m + Z * r];
        for i in 0..4 {
            let p = ring[i];
            let q = ring[(i + 1) % 4];
            self.flaeche(0.99, Pflanze, c, &[p, q, b]);
            self.flaeche(0.99, Pflanze, c, &[q, p, a]);
        }
    }
}

#[test]
fn streben_sind_eingepasst() {
    for l in [5., 6., 6.15, 6.83, 7., 8.12, 8.66, 8.9] {
        for i in 0..4 {
            for variante in [true, false] {
                let wand = Wand::neu(l, i, variante);
                let mut paar = vec![];
                for fach in &wand.felder {
                    assert!((1.0..=1.4).contains(&(fach.rechts - fach.links + 0.18)));
                    let Feld::Strebe(r) = fach.art else { continue };
                    paar.push(r);
                    let p = fach.strebe(r);
                    assert_eq!([p[0].1, p[3].1], [UNTEN; 2]);
                    assert_eq!([p[1].1, p[2].1], [OBEN; 2]);
                    for v in p {
                        assert!(v.0 >= fach.links - 1e-5 && v.0 <= fach.rechts + 1e-5 && v.0.abs() <= wand.rand);
                        assert!((UNTEN..=OBEN).contains(&v.1));
                    }
                    for offen in &wand.felder {
                        if matches!(offen.art, Feld::Fenster | Feld::Tuer) {
                            assert!(p.iter().all(|v| v.0 < offen.links) || p.iter().all(|v| v.0 > offen.rechts));
                        }
                    }
                }
                assert_eq!(paar, [1., -1.]);
            }
        }
    }
}
