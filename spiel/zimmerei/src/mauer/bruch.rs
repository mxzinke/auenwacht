//! What is left where a wall was broken, and the ram that did it.
use super::*;

/// What lies about where a wall was broken: stones or splintered trunks.
pub fn truemmer(stein: bool, saat: u64) -> Bau {
    modell([4.4, 3.6], Los(saat + 77), |w, _| {
        let n = if w.nah { 26 } else { 4 };
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let d = kreis(i as f32 * 2.399) * t.sqrt();
            let p = V(d.0 * 1.9, 0., d.2 * 1.5);
            if stein {
                let c = steinton(w);
                let r = if w.nah { w.los.zw(0.13, 0.34) } else { 0.62 };
                let a = w.los.zw(0., PI);
                let hoch = (1. - t) * if w.nah { 0.45 } else { 0.2 };
                let kipp = r * w.los.zw(-0.3, 0.3);
                w.lokal(p + Y * hoch, kreis(a), |w| {
                    w.kasten(0.5 + 0.5 * (i + 1) as f32 / n as f32, Erde, c, Y * (r * 0.4), V(r, kipp, 0.), V(0., r * 0.6, r * 0.1), Z * (r * 0.8))
                });
            } else if w.nah || i < 4 {
                let a = w.los.zw(-1., 1.);
                let q = V(a.cos(), w.los.zw(0., 0.35), a.sin()) * if w.nah { w.los.zw(0.35, 1.2) } else { 1.2 };
                let c = PFAHL * w.los.zw(0.6, 1.1);
                let dick = if w.nah { w.los.zw(0.06, 0.2) } else { 0.3 };
                w.brett(0.5 + 0.5 * (i + 1) as f32 / n as f32, c, p + Y * 0.1, p + q + Y * 0.12, dick);
            }
        }
    })
}
/// What is left of a rammed gate: split boards, bent iron, of the stone gate also a corner of the grating. No stone, for the arch still stands.
pub fn torbruch(viel: bool, gitter: bool, saat: u64) -> Bau {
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
        if gitter {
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
