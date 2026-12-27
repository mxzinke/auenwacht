//! What is left where a wall was broken, and the ram that did it.
use super::*;

/// What lies about where a wall was broken: stones or splintered trunks.
pub fn truemmer(stein: bool, saat: u64) -> Bau {
    modell([4.4, 3.6], Los(saat + 77), |w, _| {
        let n = match (stein, w.nah) {
            (true, true) => 26,
            (false, true) => 13,
            _ => 4,
        };
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let d = kreis(i as f32 * 2.399) * t.sqrt();
            let p = V(d.0 * 1.9, 0., d.2 * 1.5);
            let f = 0.5 + 0.5 * (i + 1) as f32 / n as f32;
            if stein {
                let c = steinton(w);
                let r = if w.nah { w.los.zw(0.12, 0.3) } else { 0.6 };
                let hoch = (1. - t) * if w.nah { 0.4 } else { 0.2 };
                brocken(w, f, c, p + Y * hoch, r);
                continue;
            }
            // Hacked off trunks across each other, the longer ones below, and chips on top.
            let a = w.los.zw(-1., 1.) + if i % 3 == 0 { 1.4 } else { 0. };
            let c = PFAHL * w.los.zw(0.66, 1.05);
            if i % 2 == 0 || !w.nah {
                let lang = if w.nah { w.los.zw(0.7, 1.9) * 0.5 } else { 0.8 };
                let q = V(a.cos(), 0., a.sin()) * lang + Y * w.los.zw(0., 0.09);
                stamm(w, f, c, p + Y * 0.13 - q, p + Y * (0.15 + 0.12 * (1. - t)) + q, i % 4 == 0);
            } else {
                for _ in 0..3 {
                    let (a, l) = (w.los.zw(0., 6.), w.los.zw(0.1, 0.24));
                    let o = p + kreis(w.los.zw(0., 6.)) * w.los.zw(0.05, 0.4);
                    let c = HOLZ * w.los.zw(1.2, 1.7);
                    w.kasten(f, Brett, c, o + Y * 0.03, kreis(a) * l, Y * 0.018, kreis(a + PI * 0.5) * 0.045);
                }
            }
        }
    })
}
/// A trunk on the ground: from `a` with its point or a clean cut, to `b`, where the axe went through and the wood tore.
fn stamm(w: &mut Werk, f: f32, c: V, a: V, b: V, spitz: bool) {
    let r = 0.125;
    w.rund(f, Balken, c, a, b, r);
    let u = (b - a).eins();
    let x = u.kreuz(Y).eins();
    let y = x.kreuz(u);
    if spitz {
        let n = if w.nah { 7 } else { 4 };
        let ring = |i: usize| {
            let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
            a + (x * c + y * s) * r
        };
        for i in 0..n {
            w.flaeche(f, Balken, HOLZ * 1.4, &[ring(i + 1), a - u * 0.36, ring(i)]);
        }
    }
    if w.nah {
        riss(w, f, b, u, x, y, r);
    }
}
/// Pale splinters where a trunk of radius `r` ends at `m` and points along `u`.
fn riss(w: &mut Werk, f: f32, m: V, u: V, x: V, y: V, r: f32) {
    for i in 0..6 {
        let (s, c) = (i as f32 * 2.399).sin_cos();
        let o = m + (x * c + y * s) * (r * (0.35 + 0.09 * i as f32));
        let quer = (x * s - y * c) * w.los.zw(0.035, 0.06);
        let e = o + u * w.los.zw(0.08, 0.26);
        let c = HOLZ * w.los.zw(1.25, 1.75);
        w.flaeche(f, Balken, c, &[o - quer - u * 0.02, o + quer - u * 0.02, e]);
        w.flaeche(f, Balken, c * 0.9, &[o + quer - u * 0.02, o - quer - u * 0.02, e]);
    }
}
/// What the axes have done to a palisade of `n` trunks, laid over it: `stufe` from 0 to 3 for the notches, 4 for the stumps
/// that are left once it is through. As long as the piece, one metre of it for each metre.
pub fn hiebe(n: usize, stufe: usize) -> Bau {
    let b = 0.27;
    modell([n as f32 * b, 1.], Los(n as u64 * 5 + 3), |w, _| {
        for i in 0..n {
            let x = b * (i as f32 + 0.5 - n as f32 * 0.5);
            if stufe >= 4 {
                // Inside the trunks that still stand nobody sees them.
                let hoch = w.los.zw(0.55, 0.85);
                let c = PFAHL * w.los.zw(0.66, 1.05);
                w.kranz(0.5, Balken, c, X * x, &[(0.115, -0.3), (0.108, hoch)], 7);
                w.kranz(0.5, Balken, HOLZ * 1.5, V(x, hoch, 0.), &[(0.108, 0.), (0., 0.03)], 7);
                riss(w, 0.6, V(x, hoch, 0.), Y, X, Z, 0.11);
                continue;
            }
            // Three men stand there with their axes, 1.2 metres apart, and each keeps to a trunk or two.
            let dort = [0., 1.2, -1.2].iter().map(|m| (x - m).abs()).fold(9., f32::min);
            if dort > 0.14 + 0.07 * stufe as f32 {
                continue;
            }
            {
                let (dick, vor, schief) = super::holz::wuchs(i);
                // The rim of the cut lies on the bark.
                let z = b * dick * 0.96 + vor + schief * 0.36 - 0.022;
                for k in 0..=stufe.min(2) {
                    let y = 0.98 + 0.17 * k as f32 + w.los.zw(-0.05, 0.05);
                    let (h, t) = (w.los.zw(0.05, 0.08) + 0.012 * stufe as f32, 0.03);
                    // A cut from above and one from below, dark where they meet.
                    let p = |x2: f32, y2: f32, tief: f32| V(x + x2 * 0.078, y + y2 * h, z + 0.032 - tief);
                    let c = HOLZ * w.los.zw(1.35, 1.75);
                    w.flaeche(0.5, Balken, c, &[p(-0.7, 0.05, t), p(0.7, 0.05, t), p(1., 1., 0.), p(-1., 1., 0.)]);
                    w.flaeche(0.5, Balken, c * 0.75, &[p(-1., -1., 0.), p(1., -1., 0.), p(0.7, 0.05, t), p(-0.7, 0.05, t)]);
                    w.flaeche(0.55, Balken, HOLZ * 0.3, &[p(-0.75, -0.08, t - 0.004), p(0.75, -0.08, t - 0.004), p(0.75, 0.12, t - 0.004), p(-0.75, 0.12, t - 0.004)]);
                }
            }
        }
    })
}
/// What is left of a rammed gate: split boards, bent iron, a corner of the grating. No stone, for the arch still stands.
pub fn torbruch(viel: bool, saat: u64) -> Bau {
    modell([3.2, 3.2], Los(saat + 31), |w, _| {
        let n = match (viel, w.nah) {
            (true, true) => 17,
            (false, true) => 6,
            (v, _) => 2 + 3 * v as i32,
        };
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let d = kreis(i as f32 * 2.399 + 0.4) * t.sqrt();
            // The big pieces lie at the bottom, splinters on top of them.
            let lang = if i % 3 == 0 { w.los.zw(1.1, 1.7) } else { w.los.zw(0.35, 0.95) };
            let a = w.los.zw(-0.9, 0.9) + if i % 4 == 0 { PI * 0.5 } else { 0. };
            let kipp = if i % 3 == 0 { w.los.zw(-0.03, 0.03) } else { w.los.zw(-0.05, 0.2) };
            let x = V(a.sin(), kipp, a.cos()).eins() * (lang * 0.5);
            let quer = x.kreuz(Y).eins();
            let oben = quer.kreuz(x).eins();
            let c = HOLZ * w.los.zw(0.5, 0.86);
            let halb = w.los.zw(0.085, 0.115);
            let m = V(d.0 * 1.05, 0.035 + 0.045 * (i % 3) as f32 + x.1.abs(), d.2 * 1.25);
            w.kasten(0.5, Brett, c, m, quer * halb, oben * 0.026, x);
            if w.nah {
                // Fresh wood shows where it broke.
                for (k, s) in [-0.66f32, 0.02, 0.6].into_iter().enumerate() {
                    let l = w.los.zw(0.1, 0.32);
                    let e = m + x + quer * (halb * s);
                    w.kasten(
                        0.6,
                        Brett,
                        c * 1.45,
                        e + x.eins() * (l * 0.45),
                        quer * (halb * 0.24),
                        oben * (0.02 - 0.004 * k as f32),
                        x.eins() * (l * 0.5) + quer * (halb * 0.12 * s),
                    );
                }
                if i % 5 == 0 {
                    w.kasten(0.7, Eisen, METALL * 1.4, m + oben * 0.034 - x * 0.45, quer * (halb * 1.12), oben * 0.012, x.eins() * 0.05);
                }
            }
        }
        if !viel {
            return;
        }
        // A corner of the grating leans where it fell, bands of iron lie bent beside it.
        let (hoch, quer) = (V(0.18, 0.34, 0.92).eins(), V(0.96, 0.02, -0.2).eins());
        let fuss = V(-0.95, 0.06, -0.2);
        for i in 0..4 {
            let p = fuss + quer * (0.36 * i as f32);
            let l = [1.35, 1.05, 1.5, 0.7][i];
            w.brett(0.7, HOLZ * 0.66, p, p + hoch * l, 0.1);
        }
        for t in [0.3, 0.85] {
            w.brett(0.72, HOLZ * 0.58, fuss + hoch * t - quer * 0.12, fuss + hoch * t + quer * if t < 0.5 { 1.25 } else { 0.8 }, 0.085);
        }
        if w.nah {
            for (o, r) in [(V(0.7, 0.05, 0.75), 0.5f32), (V(0.35, 0.09, -0.95), 2.2)] {
                let mut p = o;
                for i in 0..5 {
                    let u = V((r + i as f32 * 0.16).sin(), 0.05 + 0.05 * i as f32, (r + i as f32 * 0.16).cos());
                    let q = p + u * 0.2;
                    w.balken(0.75, Eisen, METALL * 1.5, p, q, 0.014, 0.09);
                    p = q;
                }
            }
        }
    })
}
/// The ram of four robbers: a trunk along z with an iron nose at +z and ropes to hold it by.
pub fn ramme() -> Bau {
    modell([0.9, 4.6], Los(3), |w, _| {
        w.rund(0.5, Balken, HOLZ * 0.62, Z * -2.2, Z * 2., 0.19);
        let kopf = METALL * 3.;
        for (r, u, o) in [(0.22, 1.72, 2.05), (0.15, 2.05, 2.25)] {
            w.rund(1., Eisen, kopf, Z * u, Z * o, r);
        }
        if w.nah {
            for z in [-0.63, -0.37, 0.77, 1.03] {
                w.rund(0.7, Tuch, STROH, Z * (z - 0.05), Z * (z + 0.05), 0.205);
                for s in [-1., 1.] {
                    w.brett(0.8, STROH * 0.7, V(s * 0.17, 0.05, z), V(s * 0.33, 0.2, z), 0.04);
                }
            }
            for i in 0..5 {
                let a = i as f32 * 1.9;
                let p = V(a.sin() * 0.17, a.cos() * 0.17, -1.4 + 0.7 * i as f32);
                w.brett(0.6, HOLZ * 0.5, p, p + V(a.sin(), a.cos(), 0.3) * 0.13, 0.07);
            }
        }
    })
}
