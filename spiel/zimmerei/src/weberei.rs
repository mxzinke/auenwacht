//! What the craftsmen have before their house: the upright loom, the yarn for it, what comes off it, and the goods on the counter.
use super::*;
use std::f32::consts::TAU;

/// Turned so far that the cloth shows from the street, past the shoulder of whoever weaves. As in regeln::stube.
const BLICK: f32 = -50. * std::f32::consts::PI / 180.;
const ORT: V = V(0.55, 0., 6.02);
/// Half the width of the cloth.
const HALB: f32 = 0.5;
const KRAPP: V = V(0.56, 0.085, 0.05);
const WAID: V = V(0.1, 0.22, 0.42);
const WAU: V = V(1.05, 0.6, 0.12);
const WALNUSS: V = V(0.2, 0.1, 0.05);
const MOOS: V = V(0.2, 0.3, 0.09);
const NATUR: V = V(1.9, 1.6, 1.12);
const LEDER: V = V(0.42, 0.19, 0.08);

/// How a rug is striped: its colours, the step from one band to the next, and which bands carry a row of teeth.
/// One more rug is one more line here.
pub struct Muster {
    farben: &'static [V],
    schritt: usize,
    zahn: usize,
}
pub const MUSTER: [Muster; 4] = [
    Muster { farben: &[KRAPP, NATUR, WAID, WAU, KNOCHEN, MOOS, ROST, WALNUSS, NATUR], schritt: 4, zahn: 3 },
    Muster { farben: &[WAID, NATUR, NACHT, WAID, KNOCHEN, WALNUSS, NATUR], schritt: 3, zahn: 4 },
    Muster { farben: &[ROST, WAU, KRAPP, WALNUSS, WAU, NATUR], schritt: 1, zahn: 5 },
    Muster { farben: &[MOOS, KNOCHEN, WALNUSS, MOOS, WAU, NATUR, TANNE], schritt: 2, zahn: 2 },
];
const KNOCHEN: V = V(1.63, 1.38, 0.96);
const ROST: V = V(0.35, 0.053, 0.031);
const NACHT: V = V(0.045, 0.085, 0.19);
const TANNE: V = V(0.09, 0.15, 0.055);
/// So high is one band, and so many make a rug.
pub const BAND: f32 = 0.062;
pub const BAHNEN: usize = 32;
/// Bands to be seen on the loom between the beam and the hands of the weaver.
pub const SICHTBAR: usize = 10;

/// Everything around the loom except the cloth on it, which grows with the work and is drawn there (gewerk.rs).
pub fn weberei(w: &mut Werk, z: f32) {
    let n = kreis(BLICK);
    w.lokal(ORT, V(n.2, 0., -n.0), stuhl);
    garne(w, V(-0.28, 2.02, z + 0.03));
    // The one finished last airs on the pole beside the door, see `teppich`.
    let p = V(3.17, 2.3, z + 0.17);
    for r in [-1., 1.] {
        w.brett(0.962, EICHE, p + V(r * 0.6, -0.05, -0.2), p + V(r * 0.6, -0.05, 0.05), 0.05);
    }
    w.rund(0.963, Balken, HOLZ, p - X * 0.72, p + X * 0.72, 0.026);
}
/// A finished rug over its pole at the origin, longer in front. Heavy: only a storm moves it, and never into the wall.
pub fn teppich(w: &mut Werk, muster: usize) {
    let m = &MUSTER[muster % MUSTER.len()];
    w.haengend(0, Y * 0.03, 0.55, |w| {
        w.lokal(V(0., 0.03, 0.032), X, |w| tuch(w, 0.98, 0.49, 21, m, 11, true));
        w.lokal(V(0., 0.03, -0.032), X, |w| tuch(w, 0.98, 0.485, 11, m, 0, false));
        w.tafel(0.98, Tuch, m.farbe(10), Y * 0.031, X * 0.49, -Z * 0.036);
    });
}
/// The counter under the awning, `p` on the ground in its middle: bolts of cloth, folded pieces and the shears of the tailor,
/// a pair of shoes and a jug. The buckets of the cooper below stand on the ground, see `Spur::Eimer`.
pub fn auslage(w: &mut Werk, p: V) {
    let oben = p + Y * 0.935;
    for (x, y, d, r, c) in [(-0.33, 0.085, -0.06, 0.085, KRAPP), (-0.33, 0.078, -0.24, 0.078, WAID), (-0.31, 0.215, -0.15, 0.075, WAU)] {
        let m = oben + V(x, y, d);
        w.rund(0.985, Balken, HOLZ, m - X * 0.31, m + X * 0.31, 0.018);
        w.rund(0.986, Tuch, c, m - X * 0.26, m + X * 0.26, r);
    }
    // The end of the nearest bolt hangs over the edge.
    let bahn = |w: &mut Werk, a: V, b: V| w.flaeche(0.987, Tuch, KRAPP, &[a - X * 0.25, b - X * 0.25, b + X * 0.25, a + X * 0.25]);
    let (a, k) = (oben + V(-0.33, 0.012, 0.), oben + V(-0.33, 0.008, 0.437));
    bahn(w, a, k);
    w.lose_vorn(k.1, |w| {
        bahn(w, k, k - Y * 0.17);
        bahn(w, k - Y * 0.17, k - Y * 0.34);
        for i in 0..if w.nah { 12 } else { 0 } {
            let x = k + V((i as f32 - 5.5) * 0.042, -0.34, 0.);
            w.flaeche(0.987, Tuch, NATUR, &[x - V(0.008, 0.045, 0.), x + V(0.008, -0.045, 0.), x + X * 0.004, x - X * 0.004]);
        }
    });
    for (j, c) in [NATUR, MOOS, WAID * 1.4, KNOCHEN].into_iter().enumerate() {
        let schief = X * w.los.zw(-0.012, 0.012);
        w.block(0.985, Tuch, c, oben + V(0.16, 0.024 + 0.045 * j as f32, -0.2) + schief, V(0.3, 0.042, 0.33));
    }
    w.lokal(oben + V(0.17, 0.2, -0.2), kreis(0.9), schere);
    for (x, a) in [(0.42, 1.35), (0.55, 1.6)] {
        w.lokal(oben + V(x, 0., 0.2), kreis(a), schuh);
    }
    krug(w, oben + V(0.52, 0., -0.24));
    // Before the house the ground may lie lower than its floor.
    for (x, d) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        w.pfahl(0.943, p + V(0.476 * x, -0.4, 0.302 * d), 0.4, 0.115);
    }
}
/// Lies flat, the points along +x.
fn schere(w: &mut Werk) {
    for r in [-1., 1.] {
        w.balken(0.99, Eisen, METALL * 3., V(-0.07, 0., -0.035 * r), V(0.14, 0.004, 0.022 * r), 0.006, 0.018);
        if w.nah {
            w.kranz(0.99, Eisen, METALL * 2., V(-0.1, -0.004, -0.05 * r), &[(0.02, 0.), (0.034, 0.), (0.034, 0.01), (0.02, 0.01)], 8);
        }
    }
}
/// A low shoe, its toe along +x.
fn schuh(w: &mut Werk) {
    let ring = |x: f32, b: f32, h: f32| [V(x, 0., -b), V(x, 0., b), V(x, h, b * 0.62), V(x, h, -b * 0.62)];
    let form = [ring(-0.13, 0.026, 0.085), ring(-0.09, 0.04, 0.1), ring(-0.01, 0.036, 0.085), ring(0.06, 0.047, 0.058), ring(0.115, 0.036, 0.04), ring(0.14, 0.014, 0.024)];
    w.zug(0.99, Tuch, LEDER, &form, false);
    if w.nah {
        w.tafel(0.992, Tuch, LEDER * 0.25, V(-0.06, 0.099, 0.), X * 0.045, -Z * 0.02);
        w.block(0.992, Tuch, LEDER * 0.4, V(0.005, 0.006, 0.), V(0.25, 0.012, 0.088));
    }
}
pub(super) fn krug(w: &mut Werk, p: V) {
    let ton = V(0.62, 0.26, 0.12);
    let n = if w.nah { 12 } else { 5 };
    w.kranz(0.988, Erde, ton, p, &[(0.05, 0.), (0.085, 0.06), (0.09, 0.12), (0.055, 0.2), (0.058, 0.25), (0.046, 0.25), (0.04, 0.2)], n);
    if w.nah {
        w.kranz(0.989, Erde, ton * 0.45, p, &[(0.089, 0.1), (0.092, 0.115), (0.088, 0.13)], n);
        let bogen = [V(0.052, 0.235, 0.), V(0.105, 0.225, 0.), V(0.12, 0.17, 0.), V(0.082, 0.1, 0.)];
        for q in bogen.windows(2) {
            w.balken(0.989, Erde, ton * 0.9, p + q[0], p + q[1], 0.018, 0.022);
        }
    }
}
/// The warp hangs from the beam, weighed down with rings of clay. +z looks at the weaver.
fn stuhl(w: &mut Werk) {
    let b = HALB + 0.13;
    // Its feet reach the ground, even where that lies lower than the floor of the house.
    for r in [-1., 1.] {
        w.balken(0.945, Balken, EICHE, V(r * b, -0.4, -0.05), V(r * b, 2.02, -0.05), 0.095, 0.095);
        w.balken(0.946, Balken, EICHE * 0.9, V(r * b, 1.45, -0.09), V(r * b, -0.4, -0.537), 0.065, 0.065);
        // Forks for the beam above and for the heddle rod.
        w.balken(0.948, Balken, EICHE * 1.1, V(r * b, 1.8, -0.02), V(r * b, 1.89, 0.09), 0.06, 0.05);
        w.balken(0.948, Balken, EICHE * 1.1, V(r * b, 0.9, -0.02), V(r * b, 0.94, 0.1), 0.045, 0.045);
    }
    w.balken(0.947, Balken, EICHE * 0.8, V(-b, 0.16, -0.05), V(b, 0.16, -0.05), 0.06, 0.08);
    w.balken(0.947, Balken, EICHE * 0.8, V(-b, 1.96, -0.05), V(b, 1.96, -0.05), 0.07, 0.06);
    w.rund(0.95, Balken, HOLZ * 0.9, V(-b - 0.12, 1.86, 0.), V(b + 0.12, 1.86, 0.), 0.045);
    let faeden = if w.nah { 34 } else { 8 };
    for i in 0..faeden {
        let x = ((i as f32 + 0.5) / faeden as f32 * 2. - 1.) * HALB;
        let z = if i % 2 == 0 { 0.012 } else { -0.035 };
        // Thin enough for one face to each side.
        let (o, u, d) = (V(x, 1.84, 0.), V(x, 0.36, z), if w.nah { 0.0045 } else { 0.016 });
        for r in [-1., 1.] {
            w.flaeche(0.957, Tuch, NATUR, &[u - X * (d * r), u + X * (d * r), o + X * (d * r), o - X * (d * r)]);
        }
    }
    let ringe = if w.nah { 12 } else { 5 };
    for i in 0..ringe {
        let x = ((i as f32 + 0.5) / ringe as f32 * 2. - 1.) * HALB;
        let ton = V(0.42, 0.18, 0.1) * w.los.zw(0.75, 1.2);
        let y = 0.25 + w.los.zw(0., 0.03);
        w.kranz(0.958, Erde, ton, V(x, y, -0.01), &[(0.016, 0.), (0.04, 0.025), (0.042, 0.07), (0.018, 0.1), (0., 0.1)], if w.nah { 8 } else { 4 });
    }
}
/// Dyed hanks on a rail under the eaves.
fn garne(w: &mut Werk, p: V) {
    for r in [-1., 1.] {
        w.brett(0.96, EICHE, p + V(r * 0.5, 0., -0.06), p + V(r * 0.5, 0., 0.1), 0.045);
    }
    w.rund(0.961, Balken, HOLZ, p + V(-0.58, 0., 0.09), p + V(0.58, 0., 0.09), 0.018);
    for (i, c) in [KRAPP, WAU, NATUR, WAID, MOOS, KRAPP * 0.6].into_iter().enumerate() {
        let l = w.los.zw(0.46, 0.6);
        let o = p + V(-0.42 + 0.168 * i as f32, 0.025, 0.09);
        w.haengend(i, o, 0.8, |w| strang(w, o, c, l));
    }
}
/// One of them, `l` long. The wind sways it.
fn strang(w: &mut Werk, o: V, c: V, l: f32) {
    if !w.nah {
        w.kranz(0.97, Tuch, c, o, &[(0.012, -l), (0.05, 0.07 - l), (0.045, -0.02), (0., 0.)], 4);
        return;
    }
    // A loop laid over the rail and twisted once: four strands, each with its own tone.
    for (k, ton) in [0.82, 1.12, 0.94, 1.22].into_iter().enumerate() {
        let punkt = |t: f32| {
            let a = k as f32 * TAU / 4. + 2.6 * t;
            let weit = 0.03 * (1. - (2. * t - 1.).powi(4)) + 0.008;
            o + V(a.sin() * weit, -l * t + 0.015, a.cos() * weit * 0.8 + 0.012)
        };
        for j in 0..4 {
            let (a, b) = (punkt(j as f32 / 4.), punkt((j + 1) as f32 / 4.));
            let ecke = |i: usize| kreis(TAU * i as f32 / 4.) * 0.019;
            for i in 0..4 {
                let (n, m) = (ecke(i), ecke(i + 1));
                w.gebogen(0.97, Tuch, c * ton, &[b + n, b + m, a + m, a + n], &[n.eins(), m.eins(), m.eins(), n.eins()], 0.);
            }
        }
    }
    w.kranz(0.971, Tuch, NATUR, o - Y * (l * 0.16), &[(0.05, 0.), (0.054, 0.012), (0.05, 0.026)], 8);
    w.kranz(0.97, Tuch, c * 0.7, o - Y * (l + 0.02), &[(0.02, 0.), (0.03, 0.025), (0.022, 0.05)], 6);
}
/// A basket of wound yarn.
pub fn korb(w: &mut Werk, k: V, r: f32) {
    w.kranz(0.959, Stroh, STROH * 0.7, k, &[(r * 0.75, 0.), (r, 0.12), (r * 1.06, 0.25), (r * 0.98, 0.27), (r * 0.9, 0.21), (0., 0.19)], if w.nah { 14 } else { 6 });
    for j in 0..if w.nah { 9 } else { 0 } {
        let c = [KRAPP, WAID, NATUR, WAU, MOOS][j % 5];
        let u = kreis(j as f32 * 2.4) * (r * 0.23 * (j as f32).sqrt());
        w.kranz(0.96, Tuch, c, k + u + Y * (0.25 - 0.012 * j as f32), &[(0.02, -0.052), (0.05, -0.028), (0.058, 0.), (0.05, 0.028), (0.02, 0.052), (0., 0.056)], 8);
    }
}
impl Muster {
    /// The colour of a band counted from the beginning of the rug. Before that comes the linen by which the warp hangs from the beam.
    fn farbe(&self, j: i32) -> V {
        if j < 0 { KNOCHEN * if j % 2 == 0 { 0.86 } else { 0.8 } } else { self.farben[j as usize * self.schritt % self.farben.len()] }
    }
    fn zacken(&self, j: i32) -> Option<V> {
        let (c, grund) = (self.farbe(j + 3), self.farbe(j));
        (j >= 0 && j as usize % self.zahn == 1 && (c - grund).lang() > 0.1).then_some(c)
    }
}
/// `zahl` woven bands from the middle of the upper edge downwards, half as wide as `b`, the first of them number `von` of the rug.
/// `seiten`: seen from +z, from the back, or both.
fn bahnen(w: &mut Werk, f: f32, b: f32, zahl: usize, m: &Muster, von: i32, seiten: &[f32]) {
    let rand = |j: i32| b - 0.006 * (j * 7).rem_euclid(3) as f32;
    for k in 0..zahl {
        let (oben, unten) = (-(k as f32) * BAND, -(k as f32 + 1.) * BAND);
        let j = von + k as i32;
        for &s in seiten {
            // Every other band lies a little further out and laps over its neighbours, or one sees through between them.
            let (d, u) = if j % 2 == 0 { (0.007 * s, 0.) } else { (0.009 * s, 0.003) };
            let (x, y) = (rand(j), rand(j + 1));
            let mut p = [V(-y, unten - u, d), V(y, unten - u, d), V(x, oben + u, d), V(-x, oben + u, d)];
            if s < 0. {
                p.reverse();
            }
            w.flaeche(f, Tuch, m.farbe(j), &p);
            let Some(c) = m.zacken(j).filter(|_| w.nah) else { continue };
            let zahl = (b * 2. / 0.075).round() as usize;
            for k in 0..zahl {
                let m = (k as f32 + 0.5) / zahl as f32 * 2. - 1.;
                let (l, r) = (m * b * 0.98 - 0.033, m * b * 0.98 + 0.033);
                let e = d + 0.002 * s;
                let mut p = [V(l, unten + 0.006, e), V(r, unten + 0.006, e), V((l + r) * 0.5, oben - 0.006, e)];
                if s < 0. {
                    p.reverse();
                }
                w.flaeche(f, Tuch, c, &p);
            }
        }
    }
}
/// A rug hanging down, with the knotted ends of the warp.
fn tuch(w: &mut Werk, f: f32, b: f32, zahl: usize, m: &Muster, von: i32, vorn: bool) {
    bahnen(w, f, b, zahl, m, von, if vorn { &[1.] } else { &[-1.] });
    let lang = zahl as f32 * BAND;
    let n = if w.nah { 20 } else { 0 };
    for i in 0..n {
        let x = ((i as f32 + 0.5) / n as f32 * 2. - 1.) * b * 0.96;
        let s = if vorn { 1. } else { -1. };
        let l = w.los.zw(0.055, 0.075);
        w.flaeche(
            f,
            Tuch,
            NATUR,
            &[V(x - 0.009 * s, -lang - l, 0.004 * s), V(x + 0.009 * s, -lang - l, 0.004 * s), V(x + 0.004 * s, -lang, 0.007 * s), V(x - 0.004 * s, -lang, 0.007 * s)],
        );
    }
}
/// What is woven so far, from the beam down to where the shuttle goes: the last bands of `fertig`.
pub fn webstueck(muster: usize, fertig: usize) -> Bau {
    let m = &MUSTER[muster % MUSTER.len()];
    modell([1., 0.1], Los(3), |w, _| bahnen(w, 1., HALB, SICHTBAR, m, fertig as i32 - SICHTBAR as i32, &[1., -1.]))
}
/// A single band, whole: the one being woven below it, or the last one on its way up to the beam.
pub fn webbahn(muster: usize, nummer: i32) -> Bau {
    let m = &MUSTER[muster % MUSTER.len()];
    modell([1., 0.1], Los(3), |w, _| bahnen(w, 1., HALB, 1, m, nummer, &[1., -1.]))
}
/// The heddle rod with its loops round every other thread. It opens the shed for the shuttle, so it moves, and is drawn where the cloth is.
pub fn litzenstab() -> Bau {
    modell([1.4, 0.2], Los(6), |w, _| {
        let b = HALB + 0.18;
        w.rund(1., Balken, HOLZ, X * -b, X * b, 0.018);
        for i in 0..17 {
            let x = ((i as f32 + 0.25) / 17. * 2. - 1.) * HALB;
            w.tafel(1., Tuch, NATUR * 0.8, V(x, 0.015, -0.04), X * 0.003, V(0., 0.012, 0.042));
        }
    })
}
/// What the beam has wound up of it, the last bands outside.
pub fn webrolle(muster: usize, fertig: usize) -> Bau {
    let m = &MUSTER[muster % MUSTER.len()];
    modell([1., 0.2], Los(4), |w, _| rolle(w, m, fertig as i32 - SICHTBAR as i32))
}
fn rolle(w: &mut Werk, m: &Muster, bis: i32) {
    // Three faces to a band, six bands once round, from the front upwards and over.
    let (n, r) = (18, 0.06);
    let k = |i: i32| {
        let (s, c) = (i as f32 * TAU / n as f32).sin_cos();
        V(0., s * r, c * r)
    };
    for i in 0..n {
        let (p, q) = (k(i), k(i + 1));
        let x = X * (HALB - 0.004);
        w.flaeche(1., Tuch, m.farbe(bis - 1 - i / 3), &[p + x, q + x, q - x, p - x]);
    }
    for s in [-1., 1.] {
        let mut p: Vec<_> = (0..n).map(|i| k(i) + X * (s * (HALB - 0.006))).collect();
        if s < 0. {
            p.reverse();
        }
        w.flaeche(1., Tuch, NATUR * 0.6, &p);
    }
}
