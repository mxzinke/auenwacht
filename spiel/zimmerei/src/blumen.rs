//! What grows in boxes, tubs and wreaths: leaves, blossoms, and the flower box under a window through the whole year.
use super::*;
use std::f32::consts::{PI, TAU};

/// What is in a box in summer. In spring everybody has primroses, late in the year asters and heather, in winter fir and
/// berries: haus.gdshader changes the blossoms and brings the fir (`Werk::topf`).
struct Blume {
    blatt: V,
    bunt: [V; 2],
    /// Many small heads on a stem, or a single open blossom.
    dolde: bool,
    /// Every how manieth plant hangs over the edge.
    haengt: usize,
}
const GERANIE: Blume = Blume { blatt: V(0.15, 0.34, 0.035), bunt: [V(1.75, 0.07, 0.035), V(1.95, 0.24, 0.16)], dolde: true, haengt: 4 };
const NELKE: Blume = Blume { blatt: V(0.17, 0.33, 0.09), bunt: [V(1.5, 1.36, 1.12), V(1.9, 0.45, 0.77)], dolde: false, haengt: 2 };
const KRESSE: Blume = Blume { blatt: V(0.22, 0.42, 0.04), bunt: [V(2.2, 0.7, 0.04), V(2.3, 1.35, 0.1)], dolde: false, haengt: 2 };
const VEILCHEN: Blume = Blume { blatt: V(0.13, 0.31, 0.05), bunt: [V(0.95, 0.3, 1.75), V(2.2, 1.9, 2.1)], dolde: false, haengt: 3 };
/// Which flowers go with which shutters. A box without shutters beside it carries the first.
const WAHL: [(V, &Blume); 5] = [(HOLZ, &GERANIE), (haus::ROST, &NELKE), (haus::TANNE, &GERANIE), (haus::WACHS, &VEILCHEN), (BLAU, &KRESSE)];
fn wahl(laden: Option<V>) -> &'static Blume {
    let fern = |c: V| laden.map_or(0., |l| (l.eins() - c.eins()).lang());
    WAHL.iter().min_by(|a, b| fern(a.0).total_cmp(&fern(b.0))).unwrap().1
}
/// What a part of a plant in a pot is, for haus.gdshader.
#[derive(Clone, Copy, PartialEq)]
pub enum Teil {
    Blatt = 1,
    /// Turns with the seasons.
    Bluete = 2,
    /// Only there in winter.
    Reisig = 3,
}

/// The box: painted like the shutters beside it, earth up to a hand below its rim. `p` is its middle, z looks away from the wall.
pub fn blumenkasten(w: &mut Werk, p: V, breite: f32, laden: Option<V>) {
    w.fuer_sich(if w.nah { 52 } else { 0 }, |w| bepflanzt(w, p, breite, laden));
}
fn bepflanzt(w: &mut Werk, p: V, breite: f32, laden: Option<V>) {
    let blume = wahl(laden);
    let holz = laden.map_or(EICHE * 1.42, |c| c * 0.82);
    if !w.nah {
        w.block(0.971, Brett, holz, p - Z * 0.02, V(breite, 0.19, 0.3));
        let m = p + V(0., 0.17, 0.135);
        w.topf(0, Teil::Blatt, m, |w| w.tafel(0.98, Pflanze, blume.blatt * 1.2, m, X * (breite * 0.5), Y * 0.09));
        w.topf(0, Teil::Bluete, m, |w| w.tafel(0.98, Pflanze, (blume.bunt[0] + blume.bunt[1]) * 0.4, m + V(0., 0.05, 0.006), X * (breite * 0.42), Y * 0.03));
        w.topf(0, Teil::Reisig, m, |w| w.tafel(0.98, Pflanze, haus::TANNE * 0.4, m - Y * 0.04, X * (breite * 0.46), Y * 0.05));
        return;
    }
    let (halb, tief) = (breite * 0.5, 0.125);
    w.block(0.971, Brett, holz * 0.7, p - Y * 0.07, V(breite - 0.06, 0.05, tief * 2. - 0.04));
    for r in [-1., 1.] {
        w.block(0.972, Brett, holz, p + V(0., 0., r * (tief - 0.014)), V(breite, 0.19, 0.028));
        w.block(0.973, Brett, holz * 0.9, p + V(r * (halb - 0.03), 0.004, 0.), V(0.032, 0.2, tief * 2. - 0.05));
        // It stands on two irons.
        let q = p + V(r * (halb - 0.17), -0.1, 0.);
        w.balken(0.968, Eisen, METALL, q - Z * 0.17, q + Z * (tief + 0.01), 0.035, 0.018);
        w.balken(0.969, Eisen, METALL, q + V(0., -0.17, -0.17), q + Z * (tief - 0.05), 0.028, 0.018);
    }
    w.tafel(0.974, Erde, V(0.2, 0.12, 0.065), p + Y * 0.058, X * (halb - 0.03), Z * -(tief - 0.02));
    let n = 12;
    for j in 0..n {
        let x = (breite - 0.2) * (j as f32 / (n - 1) as f32 - 0.5) + w.los.zw(-0.02, 0.02);
        let haengt = j % blume.haengt == 1;
        let (a, b) = if haengt {
            let a = p + V(x, 0.095, 0.07);
            (a, a + V(w.los.zw(-0.06, 0.06), w.los.zw(-0.16, -0.06), w.los.zw(0.12, 0.16)))
        } else {
            let a = p + V(x, 0.055, w.los.zw(-0.07, 0.05));
            (a, a + V(w.los.zw(-0.05, 0.05), w.los.zw(0.13, 0.22), w.los.zw(-0.01, 0.07)))
        };
        let blatt = blume.blatt * w.los.zw(0.7, 1.35);
        let bunt = blume.bunt[(j / 2) % 2] * w.los.zw(0.85, 1.1);
        w.topf(j, Teil::Blatt, a, |w| w.blaetter(a, b, blatt, 0.115, 0.6, Seite::Vorn));
        if j % 4 == 2 && !haengt {
            continue;
        }
        let u = (b - a).eins();
        let hin = (V(u.0 * 0.6, 0.45, 0.8) + V(w.los.zw(-0.3, 0.3), w.los.zw(-0.1, 0.3), 0.)).eins();
        let kopf = b + if haengt { V(0., -0.01, 0.035) } else { V(0., 0.045, 0.03) };
        w.topf(j, Teil::Blatt, a, |w| {
            let d = (kopf - a).kreuz(Z).eins() * 0.006;
            w.flaeche(0.985, Pflanze, blatt * 1.1, &[a + d, kopf + d, kopf - d, a - d]);
        });
        w.topf(j, Teil::Bluete, a, |w| if blume.dolde { w.dolde(kopf, hin, bunt, 0.052) } else { w.stern(kopf, hin, bunt, 0.056, Seite::Vorn) });
        if !blume.dolde {
            w.topf(j, Teil::Blatt, a, |w| w.auge(kopf, hin, 0.056));
        }
    }
    // Fir instead, once nothing blooms any more, and a few berries in it.
    for j in 0..7 {
        let x = (breite - 0.18) * (j as f32 / 6. - 0.5);
        let a = p + V(x, 0.06, w.los.zw(-0.06, 0.04));
        let b = a + V(w.los.zw(-0.09, 0.09), w.los.zw(0.03, 0.13), w.los.zw(0.11, 0.17));
        let gruen = V(0.05, 0.155, 0.06) * w.los.zw(0.75, 1.4);
        w.topf(j, Teil::Reisig, a, |w| {
            w.blaetter(a, b, gruen, 0.1, 0.24, Seite::Vorn);
            if j % 2 == 0 {
                w.blaetter(a + (b - a) * 0.45, b + (b - a) * 0.3, gruen * 1.2, 0.075, 0.24, Seite::Vorn);
            } else {
                w.dolde(b - Z * 0.02 + Y * 0.02, V(0., 0.5, 0.85), OXID * 1.3, 0.03);
            }
        });
    }
}

/// From where one looks at a leaf: what stands before a wall needs no back.
#[derive(Clone, Copy, PartialEq)]
pub enum Seite {
    Beide,
    Vorn,
}
impl Werk {
    /// Marks what is built inside as part of plant `nr` in a pot, with its root at `fuss`: it nods in the wind, and it comes
    /// and goes with the seasons as its part does.
    pub fn topf(&mut self, nr: usize, teil: Teil, fuss: V, bauen: impl FnOnce(&mut Werk)) {
        let zahl = |w: &Werk| w.netze.iter().find(|n| matches!(n.stoff, Tuch | Pflanze)).map_or(0, |n| n.uv.len());
        let vorher = zahl(self);
        bauen(self);
        let o = self.ursprung + self.achse * fuss.0 + Y * fuss.1 + self.achse.kreuz(Y) * fuss.2;
        if let Some(n) = self.netze.iter_mut().find(|n| matches!(n.stoff, Tuch | Pflanze)) {
            n.uv[vorher..].iter_mut().zip(&n.ort[vorher..]).for_each(|(u, p)| {
                let h = (V(p[0], p[1], p[2]) - o).lang().min(1.);
                *u = [1000. + 10. * nr as f32 + u[0].clamp(-4., 4.), 200. * teil as i32 as f32 + h];
            });
        }
    }
    fn blatt4(&mut self, c: V, q: [V; 4], seite: Seite) {
        if seite == Seite::Vorn {
            // Turned to where people look from: the street, and from above.
            let n = (q[2] - q[0]).kreuz(q[3] - q[1]);
            let (q, n) = if n.1 * 0.5 + n.2 < 0. { ([q[3], q[2], q[1], q[0]], n * -1.) } else { (q, n) };
            // Light comes through a leaf: one that hangs away from the sun is dim, not black.
            let (n, hell) = (n.eins(), V(0., 0.74, 0.67));
            let weich = (n + (hell - n * n.punkt(hell)) * 0.6).eins();
            self.gebogen(0.99, Pflanze, c, &q, &[weich; 4], 0.);
        } else {
            self.flaeche(0.99, Pflanze, c, &q);
            self.flaeche(0.99, Pflanze, c * 0.8, &[q[3], q[2], q[1], q[0]]);
        }
    }
    /// Five leaves from `a` towards `b`, reaching `r` to the side. `breit`: 0.4 is a lance, 0.6 nearly round.
    pub fn blaetter(&mut self, a: V, b: V, c: V, r: f32, breit: f32, seite: Seite) {
        if !self.nah || r <= 0.045 {
            return self.knospe(a, b, c, r);
        }
        let (u, e, g, dreh) = rahmen(a, b);
        let lang = (b - a).lang();
        for k in 0..5 {
            let w = dreh + k as f32 * TAU / 5.;
            let d = e * w.cos() + g * w.sin();
            let t = u.kreuz(d);
            let wuchs = 0.8 + 0.35 * ((dreh * 7. + k as f32 * 2.3).sin() * 0.5 + 0.5);
            let c = c * (0.8 + 0.45 * ((dreh * 3. + k as f32 * 1.7).sin() * 0.5 + 0.5));
            let m = a + u * (lang * 0.55 * wuchs) + d * (r * 0.62);
            self.blatt4(c, [a + d * (r * 0.06), m + t * (r * breit), a + u * (lang * wuchs) + d * (r * 1.3), m - t * (r * breit)], seite);
        }
    }
    /// An open blossom at `b` that looks along `u`, without its eye.
    pub fn stern(&mut self, b: V, u: V, c: V, r: f32, seite: Seite) {
        let (u, e, g, dreh) = rahmen(b - u, b);
        for k in 0..5 {
            let w = dreh + k as f32 * TAU / 5.;
            let d = e * w.cos() + g * w.sin();
            let t = u.kreuz(d);
            let wuchs = 0.8 + 0.35 * ((dreh * 7. + k as f32 * 2.3).sin() * 0.5 + 0.5);
            let c = c * (0.8 + 0.45 * ((dreh * 3. + k as f32 * 1.7).sin() * 0.5 + 0.5));
            // Wide near its rim, so that the five close to a round.
            let m = b + d * (r * 0.8) + u * (r * 0.18);
            self.blatt4(c, [b, m + t * (r * 0.6), b + d * (r * 1.14 * wuchs) + u * (r * 0.27), m - t * (r * 0.6)], seite);
        }
    }
    /// The yellow in the middle of it.
    pub fn auge(&mut self, b: V, u: V, r: f32) {
        let (u, e, g, _) = rahmen(b - u, b);
        let r = r * 0.3;
        for k in 0..4 {
            let p = |k: i32| b + (e * (k as f32 * PI * 0.5).cos() + g * (k as f32 * PI * 0.5).sin()) * r + u * (r * 0.3);
            self.flaeche(0.99, Pflanze, V(1.3, 0.75, 0.1), &[p(k), p(k + 1), b + u * (r * 1.3)]);
        }
    }
    /// A round head of many small blossoms, seen from the side `u`.
    fn dolde(&mut self, m: V, u: V, c: V, r: f32) {
        let (u, e, g, dreh) = rahmen(m - u, m);
        for k in 0..6 {
            let w = dreh + k as f32 * TAU / 5.;
            let d = e * w.cos() + g * w.sin();
            let o = if k == 5 { m + u * (r * 0.75) } else { m + d * (r * 0.68) + u * (r * 0.2) };
            let c = c * (0.72 + 0.5 * ((dreh * 5. + k as f32 * 2.9).sin() * 0.5 + 0.5));
            let k = r * 0.55;
            let p = [o + e * k, o + g * k, o - e * k, o - g * k];
            for i in 0..4 {
                self.flaeche(0.99, Pflanze, c * [1., 0.86, 0.94, 1.08][i], &[p[i], p[(i + 1) % 4], o + u * (k * 1.1)]);
            }
        }
    }
    /// A plain bud: far away and very small it will do for everything.
    fn knospe(&mut self, a: V, b: V, c: V, r: f32) {
        let m = (a + b) * 0.5;
        let ring = [m + X * r, m - Z * r, m - X * r, m + Z * r];
        for i in 0..4 {
            let p = ring[i];
            let q = ring[(i + 1) % 4];
            self.flaeche(0.99, Pflanze, c, &[p, q, b]);
            self.flaeche(0.99, Pflanze, c, &[q, p, a]);
        }
    }
    /// A tuft from `a` to `b`: leaves if it is green, a blossom if not.
    pub fn laub(&mut self, a: V, b: V, c: V, r: f32) {
        if !self.nah || r <= 0.045 {
            self.knospe(a, b, c, r);
        } else if c.1 > c.0 * 1.15 {
            self.blaetter(a, b, c, r, 0.4, Seite::Beide);
        } else {
            self.stern(b, (b - a).eins(), c, r, Seite::Beide);
            self.auge(b, (b - a).eins(), r);
        }
    }
}
/// The way from `a` to `b`, two directions across it, and a turn that comes from the place itself, so that nothing built
/// afterwards changes.
fn rahmen(a: V, b: V) -> (V, V, V, f32) {
    let u = (b - a).eins();
    let e = u.kreuz(if u.0.abs() > 0.8 { Z } else { X }).eins();
    (u, e, u.kreuz(e), (a.0 * 37. + a.2 * 53. + a.1 * 17.).rem_euclid(TAU))
}
