//! The scarecrow in the field: old clothes on a cross, stuffed with straw. They hang and swing, the cross stands still.
use super::*;
use std::f32::consts::TAU;

#[derive(Clone, Copy)]
enum Hut {
    /// Pointed felt, and the point has given in.
    Spitz,
    Stroh,
    /// Knitted, with a bobble.
    Muetze,
}
/// What the farmer had no more use for.
struct Tracht {
    rock: V,
    hose: V,
    schal: V,
    flicken: V,
    hut: Hut,
    filz: V,
}
/// One more line here is one more scarecrow.
const TRACHTEN: [Tracht; 4] = [
    Tracht { rock: V(0.6, 0.2, 0.09), hose: V(0.3, 0.2, 0.12), schal: V(1.15, 0.72, 0.16), flicken: V(1.3, 0.62, 0.16), hut: Hut::Spitz, filz: V(0.3, 0.16, 0.08) },
    Tracht { rock: V(0.2, 0.31, 0.42), hose: V(0.52, 0.34, 0.19), schal: V(0.95, 0.17, 0.08), flicken: V(1.1, 0.85, 0.5), hut: Hut::Stroh, filz: V(0.95, 0.6, 0.24) },
    Tracht { rock: V(0.34, 0.4, 0.13), hose: V(0.36, 0.2, 0.12), schal: V(0.22, 0.36, 0.6), flicken: V(0.9, 0.28, 0.12), hut: Hut::Muetze, filz: V(0.95, 0.2, 0.09) },
    Tracht { rock: V(0.72, 0.5, 0.28), hose: V(0.22, 0.24, 0.27), schal: V(0.3, 0.5, 0.16), flicken: V(0.62, 0.2, 0.1), hut: Hut::Spitz, filz: V(0.2, 0.22, 0.15) },
];
const SACK: V = V(1.45, 1.02, 0.56);

/// A sheet of cloth over a net of points, `n` by `m`. Seen from the side away from `kern`, or from both.
struct Bahn<'a> {
    n: usize,
    m: usize,
    ort: &'a dyn Fn(f32, f32) -> V,
    kern: &'a dyn Fn(f32) -> V,
    ton: &'a dyn Fn(f32, f32) -> V,
    /// Which piece of the washing it is and how deep a point hangs, see `Werk::haengt`.
    tief: Option<(usize, &'a dyn Fn(V) -> f32)>,
    beide: bool,
}
impl Bahn<'_> {
    fn naehen(&self, w: &mut Werk, f: f32) {
        let (n, m) = (self.n, self.m);
        let uv = |i: usize, k: usize| (i as f32 / n as f32, k as f32 / m as f32);
        for i in 0..n {
            for k in 0..m {
                let e = [(i, k), (i + 1, k), (i + 1, k + 1), (i, k + 1)].map(|(i, k)| uv(i, k));
                let p = e.map(|(u, v)| (self.ort)(u, v));
                let quer = (p[1] - p[0]).lang().max((p[2] - p[3]).lang());
                if quer < 1e-4 {
                    continue;
                }
                let flach = (p[2] - p[0]).kreuz(p[3] - p[1]).eins();
                let mitte = (p[0] + p[2]) * 0.5 - (self.kern)((e[0].1 + e[2].1) * 0.5);
                let aussen = if flach.punkt(mitte) < 0. { -1. } else { 1. };
                let weich = e.map(|(u, v)| {
                    let d = 0.02;
                    let nn = ((self.ort)(u + d, v) - (self.ort)(u - d, v)).kreuz((self.ort)(u, (v + d).min(1.)) - (self.ort)(u, (v - d).max(0.)));
                    let nn = if nn.lang() < 1e-7 { flach } else { nn.eins() };
                    if nn.punkt(flach) < 0.8 { (nn + flach * 1.6).eins() } else { nn }
                });
                for s in if self.beide { &[1f32, -1.][..] } else { &[1f32][..] } {
                    // Two triangles each, the corners of loose cloth are not flat.
                    for mut d in [[0, 1, 2], [0, 2, 3]] {
                        if aussen * s < 0. {
                            d.swap(1, 2);
                        }
                        let q = d.map(|j| p[j]);
                        let flaeche = (q[1] - q[0]).kreuz(q[2] - q[0]);
                        if flaeche.lang() < 1e-6 {
                            continue;
                        }
                        let flaeche = flaeche.eins();
                        let nn = d.map(|j| weich[j] * (aussen * s)).map(|v| if v.punkt(flaeche) < 0.7 { (v + flaeche * 1.6).eins() } else { v });
                        let ton = d.map(|j| (self.ton)(e[j].0, e[j].1) * if *s < 0. { 0.6 } else { 1. });
                        w.gebogen(f, Tuch, ton[0], &q, &nn, 0.);
                        w.bild(Tuch, &d.map(|j| [e[j].0 * quer * n as f32, q[0].1 + (p[j] - q[0]).1]));
                        w.toene(Tuch, &ton);
                        if let Some((nr, tief)) = self.tief {
                            w.haengt(nr, d.map(|j| [2. + (e[j].0 * TAU).sin() * 0.4, tief(p[j])]), |_| {});
                        }
                    }
                }
            }
        }
    }
}
/// Between the points of a list, softly.
fn zug(v: &[[f32; 3]], t: f32) -> [f32; 3] {
    let q = t.clamp(0., 1.) * (v.len() - 1) as f32;
    let k = (q as usize).min(v.len() - 2);
    let u = q - k as f32;
    std::array::from_fn(|i| v[k][i] + (v[k + 1][i] - v[k][i]) * u)
}
/// `los` has to be the same near and far.
pub fn scheuche(w: &mut Werk, p: V, mut los: Los) {
    // Neighbours in number are close in their first lot.
    los.zw(0., 1.);
    let k = &TRACHTEN[(los.zw(0., 1.) * TRACHTEN.len() as f32) as usize % TRACHTEN.len()];
    let phase: [f32; 4] = std::array::from_fn(|_| los.zw(0., TAU));
    // Nobody has set it upright since spring.
    let schief = V(los.zw(-0.07, 0.07), 0., los.zw(-0.02, 0.05));
    let arm = los.zw(-0.09, 0.09);
    let an = |q: V| p + q + schief * (q.1 * 0.5);
    let nah = w.nah;
    let n = if nah { 20 } else { 7 };

    w.brett(0.27, EICHE * 1.1, an(V(0., -0.3, -0.02)), an(V(0., 1.85, -0.02)), 0.08);
    let schulter = 1.55;
    let stange = |x: f32| an(V(x, schulter + x * arm, 0.));
    w.brett(0.38, HOLZ * 0.8, stange(-0.93), stange(0.93), 0.055);

    // Trouser legs, held by a rope, the straw comes out below.
    for (j, r) in [-1f32, 1.].into_iter().enumerate() {
        let ph = phase[j];
        let bein = |u: f32, t: f32| {
            let a = u * TAU;
            let [y, x, z] = zug(&[[1.08, 0.075, 0.09], [0.9, 0.11, 0.115], [0.68, 0.1, 0.1], [0.5, 0.125, 0.12], [0.36, 0.135, 0.12]], t);
            let falte = 1. + 0.1 * (3. * a + ph + 5. * t).sin() * (0.5 + t) + 0.07 * (5. * a - ph - 9. * t).sin();
            let saum = if t > 0.99 { 0.045 * (4. * a + ph).sin() + 0.03 * (7. * a).sin() } else { 0. };
            let q = kreis(a);
            an(V(r * (0.075 + 0.08 * t) + q.0 * x * falte, y + saum, q.2 * z * falte))
        };
        let tief = |q: V| (p.1 + 1.1 - q.1).max(0.) * 0.55;
        let kern = |t: f32| an(V(r * 0.12, 1.08 - 0.7 * t, 0.));
        let ton = |u: f32, t: f32| k.hose * ((1.05 - 0.25 * t) * (1. + 0.16 * (3. * u * TAU + ph + 5. * t).sin()));
        Bahn { n: if nah { 14 } else { 5 }, m: if nah { 6 } else { 2 }, ort: &bein, kern: &kern, ton: &ton, tief: Some((3 + j, &tief)), beide: true }.naehen(w, 0.5);
        if nah {
            for i in 0..13 {
                let a = kreis(i as f32 * 2.4);
                let von = an(V(r * 0.155 + a.0 * 0.06, 0.44, a.2 * 0.06));
                let bis = von + V(a.0 * los.zw(0.02, 0.09), -los.zw(0.12, 0.24), a.2 * los.zw(0.02, 0.09));
                halm(w, 0.49, von, bis, 0.022, STROH * los.zw(0.8, 1.25), Some((3 + j, &tief)));
            }
        }
    }
    // The coat: tight over the straw down to the rope, below it falls loose and stands open in front.
    let rumpf = |u: f32, t: f32| {
        let a = u * TAU;
        let [y, x, z] = zug(&[[1.09, 0.175, 0.15], [1.2, 0.235, 0.195], [1.36, 0.25, 0.2], [1.52, 0.235, 0.155], [1.62, 0.15, 0.1], [1.67, 0.075, 0.07]], t);
        let falte = 1. + (0.06 * (4. * a + phase[2] + 6. * t).sin() + 0.045 * (9. * a - 7. * t).sin()) * (1. - t * 0.6);
        let q = kreis(a);
        an(V(q.0 * x * falte, y, q.2 * z * falte + 0.01))
    };
    let falten = |a: f32, t: f32| 1. + 0.15 * (6. * a + phase[3]).sin() * t + 0.06 * (11. * a + phase[2]).sin();
    let schoss = |u: f32, t: f32| {
        let a = 0.34 + u * (TAU - 0.68);
        let [y, x, z] = zug(&[[1.11, 0.18, 0.155], [1., 0.235, 0.21], [0.84, 0.275, 0.245], [0.66, 0.31, 0.27]], t);
        let riss = if t > 0.99 { 0.035 * (5. * a + phase[0]).sin() + 0.03 * (13. * a).sin() } else { 0. };
        let q = kreis(a);
        an(V(q.0 * x * falten(a, t), y + riss, q.2 * z * falten(a, t) + 0.01))
    };
    let tief = |q: V| (p.1 + 1.1 - q.1).max(0.);
    let mitte = |t: f32| an(V(0., 1.1 + 0.5 * t, 0.));
    let unten = |t: f32| an(V(0., 1.1 - 0.45 * t, 0.));
    let ton = |u: f32, t: f32| k.rock * (1. + 0.13 * (4. * u * TAU + phase[2] + 6. * t).sin() - 0.12 * (1. - t));
    let ton_schoss = |u: f32, t: f32| k.rock * ((1.02 - 0.16 * t) * (1. + 0.24 * (6. * (0.34 + u * (TAU - 0.68)) + phase[3]).sin()));
    Bahn { n, m: if nah { 7 } else { 3 }, ort: &rumpf, kern: &mitte, ton: &ton, tief: None, beide: false }.naehen(w, 0.64);
    Bahn { n: n + n / 3, m: if nah { 5 } else { 2 }, ort: &schoss, kern: &unten, ton: &ton_schoss, tief: Some((5, &tief)), beide: true }.naehen(w, 0.63);

    // Sleeves hang from the bar like laundry.
    for (j, r) in [-1f32, 1.].into_iter().enumerate() {
        let ph = phase[j + 1];
        let aermel = |u: f32, t: f32| {
            let a = u * TAU;
            let x = 0.13 + 0.6 * t;
            let (dick, sack) = (0.075 + 0.02 * (t * 7. + ph).sin() + 0.015 * t, 0.1 + 0.09 * (t * std::f32::consts::PI * 1.1).sin());
            let falte = 1. + 0.09 * (13. * t + 2. * a + ph).sin();
            let saum = if t > 0.99 { 0.025 * (3. * a + ph).sin() } else { 0. };
            let (s, c) = a.sin_cos();
            stange(r * (x + saum)) + V(0., 0.012 + if c > 0. { c * dick } else { c * (dick + sack) } * falte, s * dick * 0.95 * falte)
        };
        let kern = |t: f32| stange(r * (0.13 + 0.6 * t)) - Y * 0.04;
        let haengt = |q: V| (stange(q.0 - p.0).1 + 0.02 - q.1).max(0.) * 1.5;
        let ton = |u: f32, t: f32| k.rock * (0.98 + 0.16 * (13. * t + 2. * u * TAU + ph).sin());
        Bahn { n: if nah { 14 } else { 5 }, m: if nah { 9 } else { 2 }, ort: &aermel, kern: &kern, ton: &ton, tief: Some((6 + j, &haengt)), beide: true }.naehen(w, 0.64);
        let hand = stange(r * 0.7) - Y * 0.01;
        for i in 0..if nah { 17 } else { 5 } {
            let a = i as f32 * 2.4;
            let (hoch, vor) = (a.sin() * los.zw(0.02, 0.09), a.cos() * los.zw(0.02, 0.09));
            let bis = hand + V(r * los.zw(0.17, 0.3), hoch - 0.04, vor);
            let locker = |q: V| (r * (q.0 - hand.0)).max(0.) * 0.45;
            let von = hand + V(0., hoch * 0.4, vor * 0.4);
            halm(w, 0.66, von, bis, if nah { 0.022 } else { 0.06 }, STROH * los.zw(0.8, 1.3), Some((6 + j, &locker)));
        }
        if nah {
            w.kranz_quer(0.65, STROH * 0.55, hand + V(-r * 0.035, -0.015, 0.), 0.05);
        }
    }

    // A sack for a head, tied at the neck.
    let k0 = an(V(0.01, 1.7, 0.015));
    let kopf = |u: f32, t: f32| {
        let a = u * TAU;
        let [y, x, z] = zug(&[[-0.06, 0.075, 0.07], [0.0, 0.062, 0.058], [0.06, 0.125, 0.118], [0.15, 0.155, 0.145], [0.24, 0.142, 0.135], [0.31, 0.08, 0.08], [0.33, 0., 0.]], t);
        let beule = 1. + 0.045 * (3. * a + phase[1]).sin() + if t < 0.35 { 0.09 * (8. * a).sin() } else { 0. };
        let q = kreis(a);
        k0 + V(q.0 * x * beule, y, q.2 * z * beule)
    };
    let kern = |t: f32| k0 + Y * (0.3 * t);
    let ton = |u: f32, t: f32| SACK * (0.92 + 0.12 * t + 0.06 * (3. * u * TAU).sin());
    Bahn { n, m: if nah { 12 } else { 4 }, ort: &kopf, kern: &kern, ton: &ton, tief: None, beide: false }.naehen(w, 0.72);
    if nah {
        gesicht(w, k0);
        for i in 0..15 {
            // Hair, more of it at the back.
            let a = i as f32 / 15. * TAU + los.zw(-0.12, 0.12);
            if a.cos() > 0.72 {
                continue;
            }
            let q = kreis(a);
            let von = k0 + V(q.0 * 0.13, 0.225, q.2 * 0.125);
            let bis = k0 + V(q.0 * los.zw(0.17, 0.24), los.zw(0.05, 0.13), q.2 * los.zw(0.16, 0.22));
            halm(w, 0.73, von, bis, 0.03, STROH * los.zw(0.85, 1.3), None);
        }
        // Rope, patch and buttons.
        let strick = |u: f32, t: f32| {
            let q = kreis(u * TAU);
            an(V(q.0 * (0.188 + 0.012 * (t * std::f32::consts::PI).sin()), 1.085 + 0.035 * t, q.2 * 0.166 + 0.01))
        };
        Bahn { n, m: 2, ort: &strick, kern: &|_| an(Y * 1.1), ton: &|_, _| STROH * 0.75, tief: None, beide: false }.naehen(w, 0.66);
        for (u, t, b) in [(0.09f32, 0.42f32, 0.075f32), (0.6, 0.3, 0.09)] {
            let stueck = |x: f32, y: f32| {
                let q = rumpf(u + (x - 0.5) * b * 0.75, t + (y - 0.5) * b * 1.5);
                let m = an(V(0., q.1 - p.1, 0.));
                q + (q - m) * 0.045
            };
            Bahn { n: 3, m: 3, ort: &stueck, kern: &mitte, ton: &|_, _| k.flicken, tief: None, beide: false }.naehen(w, 0.67);
        }
        for t in [0.14, 0.32, 0.5] {
            let q = rumpf(0.985, t);
            w.lokal(q + Z * 0.004, X, |w| w.kranz_vorn(0.67, METALL * 1.6, 0.017));
        }
    }
    schal(w, k.schal, &an, p, &phase);
    hut(w, k, k0 + Y * 0.24, los.zw(-0.12, 0.12), phase[0]);
}
/// A single stalk, pointed and seen from both sides.
fn halm(w: &mut Werk, f: f32, a: V, b: V, dick: f32, c: V, tief: Option<(usize, &dyn Fn(V) -> f32)>) {
    let d = (b - a).eins();
    let quer = d.kreuz(if d.2.abs() > 0.8 { Y } else { Z }).eins() * (dick * 0.5);
    for q in [[a - quer, b, a + quer], [a + quer, b, a - quer]] {
        w.flaeche(f, Tuch, c, &q);
        if let Some((nr, tief)) = tief {
            w.haengt(nr, q.map(|p| [2., tief(p)]), |_| {});
        }
    }
}
/// Two buttons that do not match, a nose of rag and a mouth sewn in a hurry.
fn gesicht(w: &mut Werk, k: V) {
    let faden = METALL * 0.7;
    for (x, r) in [(-0.056, 0.021), (0.056, 0.025)] {
        w.lokal(k + V(x, 0.168, 0.145 - r * 0.2), X, |w| w.kranz_vorn(0.725, faden, r));
    }
    let auf = |x: f32, y: f32| k + V(x, y, 0.152 - 1.9 * x * x);
    let mund: Vec<V> = (-3..=3).map(|i| auf(i as f32 * 0.027, 0.07 + 0.0026 * (i * i) as f32)).collect();
    for q in mund.windows(2) {
        w.brett(0.725, faden, q[0], q[1], 0.011);
    }
    for i in [1, 3, 5] {
        w.brett(0.725, faden, mund[i] - Y * 0.017, mund[i] + V(0.004, 0.017, 0.), 0.009);
    }
    let nase = k + V(0.003, 0.122, 0.145);
    let ring: Vec<V> = (0..6).map(|i| (i as f32 / 6. * TAU).sin_cos()).map(|(s, c)| nase + V(c * 0.024, s * 0.024, 0.)).collect();
    for i in 0..6 {
        w.flaeche(0.725, Tuch, V(1.25, 0.36, 0.11), &[ring[i], ring[(i + 1) % 6], nase + V(0.012, -0.018, 0.085)]);
    }
}
/// Wound once round the neck, and both ends fly.
fn schal(w: &mut Werk, c: V, an: &dyn Fn(V) -> V, p: V, phase: &[f32; 4]) {
    let n = if w.nah { 16 } else { 6 };
    let ring = |u: f32, t: f32| {
        let q = kreis(u * TAU);
        let bauch = 0.03 * (t * std::f32::consts::PI).sin() * (1. + 0.3 * (3. * u * TAU + phase[0]).sin());
        an(V(q.0 * (0.095 + bauch), 1.625 + 0.085 * t + 0.012 * (u * TAU + 1.).sin(), q.2 * (0.09 + bauch) + 0.012))
    };
    Bahn { n, m: if w.nah { 4 } else { 2 }, ort: &ring, kern: &|_| an(Y * 1.66), ton: &|_, t| c * (0.85 + 0.2 * t), tief: None, beide: false }.naehen(w, 0.71);
    for (j, (x, lang)) in [(-0.045, 0.42), (0.035, 0.31)].into_iter().enumerate() {
        let oben = 1.65;
        let ende = |u: f32, t: f32| {
            let y = oben - lang * t;
            let z = 0.125 + 0.1 * (t * 3.).min(1.) + 0.012 * (t * 9. + phase[j]).sin();
            an(V(x + (u - 0.5) * 0.085 * (1. + 0.25 * t) + (t - 0.2) * x * 1.2, y, z + 0.01 * (u - 0.5)))
        };
        // Striped at the ends.
        let ton = |_: f32, t: f32| if (0.62..0.72).contains(&t) || (0.82..0.92).contains(&t) { c * 0.45 } else { c };
        let tief = |q: V| (p.1 + oben - q.1).max(0.) * 1.3;
        let m = if w.nah { 8 } else { 2 };
        Bahn { n: if w.nah { 2 } else { 1 }, m, ort: &ende, kern: &|t| an(V(0., oben - lang * t, 0.)), ton: &ton, tief: Some((8 + j, &tief)), beide: true }.naehen(w, 0.72);
    }
}
fn hut(w: &mut Werk, k: &Tracht, p: V, schief: f32, ph: f32) {
    // Ring by ring: height, radius, and how far the middle has moved to the side.
    let form: &[[f32; 3]] = match k.hut {
        Hut::Spitz => &[[-0.03, 0.3, 0.], [-0.005, 0.24, 0.], [0.012, 0.15, 0.], [0.1, 0.13, 0.], [0.19, 0.1, 0.012], [0.27, 0.065, 0.05], [0.31, 0.035, 0.11], [0.29, 0., 0.17]],
        Hut::Stroh => &[[-0.015, 0.34, 0.], [0.005, 0.25, 0.], [0.016, 0.145, 0.], [0.08, 0.142, 0.], [0.135, 0.132, 0.], [0.16, 0.09, 0.], [0.166, 0., 0.]],
        Hut::Muetze => {
            &[[-0.045, 0.152, 0.], [-0.02, 0.17, 0.], [0.02, 0.168, 0.], [0.032, 0.156, 0.], [0.1, 0.135, 0.01], [0.16, 0.085, 0.035], [0.19, 0.03, 0.06], [0.195, 0., 0.065]]
        }
    };
    let krempe = !matches!(k.hut, Hut::Muetze);
    let ort = |u: f32, t: f32| {
        let a = u * TAU;
        let [y, r, seit] = zug(form, t);
        let q = kreis(a);
        let rand = if krempe && r > 0.16 { (r - 0.16) * (0.2 * (2. * a + ph).sin() + 0.14 * (5. * a - ph).sin()) } else { 0. };
        let zerfranst = if t < 0.01 && krempe { 1. + 0.04 * (7. * a + ph).sin() } else { 1. };
        p + V(q.0 * r * zerfranst + seit + (y + rand) * schief, y + rand - q.0 * r * schief, q.2 * r * zerfranst - seit * 0.35)
    };
    let kern = |t: f32| p + V(zug(form, t)[2], zug(form, t)[0].min(0.12) - 0.05, 0.);
    let ton = |u: f32, t: f32| k.filz * (0.9 + 0.16 * (5. * u * TAU + ph).sin() * (1. - t) + 0.2 * t);
    let m = if w.nah { 2 * (form.len() - 1) } else { form.len() - 1 };
    Bahn { n: if w.nah { 20 } else { 7 }, m, ort: &ort, kern: &kern, ton: &ton, tief: None, beide: false }.naehen(w, 0.95);
    if krempe {
        // From below one looks into it.
        let innen = |u: f32, t: f32| {
            let q = ort(u, t * 0.29);
            q - Y * (0.012 + 0.004 * t)
        };
        Bahn { n: if w.nah { 20 } else { 7 }, m: 2, ort: &innen, kern: &|_| p + Y * 0.4, ton: &|_, _| k.filz * 2.2, tief: None, beide: false }.naehen(w, 0.94);
        let band = |u: f32, t: f32| {
            let b = p + V(0., 0.03 + 0.035 * t, 0.);
            let q = kreis(u * TAU);
            b + V(q.0 * 0.152 + 0.05 * schief, -q.0 * 0.15 * schief, q.2 * 0.152)
        };
        Bahn { n: if w.nah { 20 } else { 7 }, m: 1, ort: &band, kern: &|_| p + Y * 0.05, ton: &|_, _| k.schal * 0.8, tief: None, beide: false }.naehen(w, 0.97);
    } else {
        w.kranz(0.97, Tuch, LEINEN * 0.8, p + V(0.07, 0.19, -0.02), &[(0., -0.035), (0.04, -0.012), (0.042, 0.02), (0., 0.045)], if w.nah { 8 } else { 4 });
    }
    // The last of it, so that the field is finished with it.
    w.brett(1., STROH, p + V(0.12, 0.03, 0.08), p + V(0.2, 0.17, 0.05), if w.nah { 0.012 } else { 0.02 });
}
impl Werk {
    /// A small disc that looks to the front.
    fn kranz_vorn(&mut self, f: f32, c: V, r: f32) {
        let ring: Vec<V> = (0..8).map(|i| (i as f32 / 8. * TAU).sin_cos()).map(|(s, c)| V(c * r, s * r, 0.012)).collect();
        self.flaeche(f, Tuch, c, &ring);
        for i in 0..8 {
            let (a, b) = (ring[i], ring[(i + 1) % 8]);
            self.flaeche(f, Tuch, c * 0.7, &[a - Z * 0.03, b - Z * 0.03, b, a]);
        }
    }
    /// The string round a wrist.
    fn kranz_quer(&mut self, f: f32, c: V, p: V, r: f32) {
        self.rund(f, Tuch, c, p - X * 0.012, p + X * 0.012, r);
    }
}
