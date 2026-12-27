use super::*;
use std::f32::consts::PI;

pub fn baue(w: &mut Werk, bau: &mut Bau, art: Art) {
    match art {
        Vorposten => {
            land::turm(w, bau, false);
            for r in [-1., 1.] {
                let p = X * (0.512 * r);
                w.brett(0.624, HOLZ, p + Z * 2.39, p + V(0., 5.94, 1.26), 0.103);
            }
            for i in 1..=16 {
                if w.nah || i % 2 == 0 {
                    let t = i as f32 / 17.;
                    w.block(0.646, Balken, HOLZ, V(0., 5.94 * t, 2.39 - 1.13 * t), V(1.052, 0.071, 0.13));
                }
            }
        }
        Keller => {
            boeschung(w);
            let p = Z * 1.96;
            w.block(0.113, Bruchstein, STEIN, p + V(0., 0.302, -0.326), V(3.541, 2.204, 0.668));
            if w.nah {
                for r in [-1., 1.] {
                    for j in 0..5 {
                        let y = j as f32 * 0.253;
                        // No step reaches out through the turf that lies against it, see `boeschung`.
                        let rasen = 2.42 * (1. - (y + 0.4) / 3.26).powf(1. / 2.3) - 0.38;
                        let v = V(r * (1.944 - y * 0.27).min(rasen), y, 1.687 - y * 0.087);
                        w.block(0.126 + 0.036 * j as f32, Bruchstein, STEIN * (0.945 + 0.125 * r), v, V(0.658, 0.266, 0.784));
                    }
                }
                for j in 0..18 {
                    let a = PI * j as f32 / 18.;
                    let b = a + PI / 18.;
                    // Cut as wedges, or every joint would gape at the back of the arch.
                    let punkt = |t: f32, r: f32, z: f32| p + V(t.cos() * r, 1.42 + t.sin() * r, z);
                    let c = STEIN * (1. + 0.19 * (a * 22.).cos());
                    let (r, q, z) = (1.133, 1.585, 0.188);
                    for f in [
                        [punkt(a, r, z), punkt(a, q, z), punkt(b, q, z), punkt(b, r, z)],
                        [punkt(a, q, z), punkt(a, q, -z), punkt(b, q, -z), punkt(b, q, z)],
                        [punkt(b, r, z), punkt(b, r, -z), punkt(a, r, -z), punkt(a, r, z)],
                    ] {
                        w.flaeche(0.453, Bruchstein, c, &f);
                    }
                    w.flaeche(0.451, Bruchstein, STEIN, &[p + Y * 1.42, punkt(a, 1.359, 0.), punkt(b, 1.359, 0.)]);
                    let ruecken = |z: f32, t: f32| V(t.cos() * 1.46, 1.42 + t.sin() * 1.46, z);
                    w.flaeche(0.464, Bruchstein, STEIN, &[ruecken(1.91, a), ruecken(1.91, b), ruecken(0.87, b), ruecken(0.87, a)]);
                }
            } else {
                for i in 0..8 {
                    let punkt = |j| {
                        let a = PI * j as f32 / 8.;
                        p + V(1.56 * a.cos(), 1.42 + 1.56 * a.sin(), 0.)
                    };
                    w.flaeche(0.453, Bruchstein, STEIN, &[p + Y * 1.42, punkt(i), punkt(i + 1)]);
                }
            }
            burg::bogen(w, p + Z * 0.072, 1.026, 1.368, true);
            for r in [-1., 1.] {
                w.block(0.313, Bruchstein, STEIN, p + V(r * 1.493, 0.689, 0.), V(0.652, 1.438, 0.368));
                bau.platz(if r > 0. { "bier" } else { "wein" }, V(r * 1.894, 0., 2.326), 0.);
            }
            dorf::lampe(w, bau, p + V(1.493, 1.733, 0.373));
        }
        _ => unreachable!(),
    }
}
// A turf bank follows the vault at the portal, flattens towards the rear and runs out into the meadow.
fn boeschung(w: &mut Werk) {
    let (n, m) = if w.nah { (30, 22) } else { (12, 9) };
    let ort = |u: f32, v: f32| {
        // Behind the portal its foot runs in and out, dug by hand and washed by the rain.
        let hinten = (1. - v * 1.25).clamp(0., 1.);
        let breit = 2.42 + 0.34 * (v * PI).sin() + hinten * (0.13 * (v * 17. + u).sin() + 0.08 * (v * 31.).cos());
        let x = u * breit + 0.07 * (7. * v + 2. * u).sin();
        let z = -2.45 + 4.27 * v + 0.1 * (u * 5. + v * 3.).cos() + hinten * 0.12 * (u * 9.).sin();
        let k = (v * 1.2).min(1.);
        let rund = 1. - u.abs().powf(2.3);
        // Its rim dives into the ground, or on a slope it would lie on the grass like a carpet.
        let tief = |t: f32| 0.26 * t + 0.8 * t.powi(5);
        let y = 3. * rund * k * k * (3. - 2. * k) - tief(1. - rund * k);
        V(x, y + 0.055 * (4.4 * u + 6. * v).sin() * rund, z)
    };
    // Where it is steep one sees earth, the crown is bleached by the sun.
    let farbe = |p: V, steil: f32| {
        let t = (0.5 + 0.3 * (1.9 * p.0 + p.2).sin() + 0.2 * (4.7 * p.2 - p.0).cos()).clamp(0., 1.);
        let gras = V(0.125, 0.235, 0.045) + V(0.105, 0.12, 0.028) * t;
        // Trodden and washed bare at the foot, in patches further up.
        let fuss = ((0.5 + 0.22 * (2.3 * p.0 + 3.1 * p.2).sin() - p.1) * 1.9).clamp(0., 0.9);
        let k = ((steil - 0.62) * 1.6).clamp(0., 0.42).max(fuss);
        gras * (1. - k) + V(0.34, 0.255, 0.15) * k
    };
    let normale = |u: f32, v: f32| {
        let e = 0.02;
        (ort(u, v + e) + ort(u, v - e) * -1.).kreuz(ort(u + e, v) + ort(u - e, v) * -1.).eins()
    };
    let ecke = |i: i32, j: i32| (i as f32 * 2. / n as f32 - 1., j as f32 / m as f32);
    for j in 0..m {
        for i in 0..n {
            let k = [ecke(i, j), ecke(i, j + 1), ecke(i + 1, j + 1), ecke(i + 1, j)];
            let [a, b, c, d] = k.map(|(u, v)| ort(u, v));
            let [na, nb, nc, nd] = k.map(|(u, v)| normale(u, v));
            // Every corner has its own tone, so that no patch of turf ends in a straight line.
            let [ta, tb, tc, td] = k.map(|(u, v)| farbe(ort(u, v), 1. - normale(u, v).1));
            let f = 0.594 + j as f32 * 0.109 / m as f32;
            w.gebogen(f, Erde, ta, &[a, b, c], &[na, nb, nc], 0.);
            w.toene(Erde, &[ta, tb, tc]);
            w.gebogen(f, Erde, ta, &[a, c, d], &[na, nc, nd], 0.);
            w.toene(Erde, &[ta, tc, td]);
            // Open turf is not the dark foot of a wall.
            let erde = w.netze.iter_mut().find(|n| matches!(n.stoff, Erde | Eisen)).unwrap();
            erde.farbe.iter_mut().rev().take(6).for_each(|c| c[3] = 1.);
            for _ in 0..if w.nah { 5 } else { 1 } {
                let (u, v) = (w.los.zw(0., 1.), w.los.zw(0., 1.));
                let p = if u < v { a + (b - a) * (v - u) + (c - a) * u } else { a + (d - a) * (u - v) + (c - a) * v };
                let dicht = 0.5 + 0.34 * (p.0 * 2.7 + p.2 * 1.9).sin();
                if p.1 > 0.03 && p.2 < 1.62 && w.los.zw(0., 1.) < dicht {
                    let h = w.los.zw(0.12, 0.34 - 0.12 * (p.1 / 2.9).clamp(0., 1.));
                    platz::rasen(w, p - Y * 0.03, h);
                }
            }
        }
    }
    // The vault breathes through a shaft of boards under a little roof, or everything in it would go mouldy.
    let p = V(0.34, 1.74, -0.42);
    w.block(0.72, Balken, HOLZ * 0.8, p + Y * 0.32, V(0.4, 1.14, 0.4));
    for r in [-1., 1.] {
        w.kasten(0.74, Brett, HOLZ * (0.92 + 0.1 * r), p + V(r * 0.17, 1.03, 0.), V(0.2, r * -0.13, 0.), V(0.02, 0.03, 0.), Z * 0.34);
        if w.nah {
            w.block(0.73, Balken, HOLZ * 0.62, p + V(0., 0.7, r * 0.202), V(0.26, 0.16, 0.02));
            w.block(0.73, Balken, HOLZ, p + V(r * 0.19, 0.3, 0.), V(0.05, 1.12, 0.44));
        }
    }
    // Stones that rolled down and stayed at the foot.
    for (x, z, r) in [(-2.55, 0.9, 0.2), (2.62, 0.35, 0.16), (-2.35, -0.6, 0.13), (2.3, -1.5, 0.18)] {
        platz::stein(w, V(x, -0.05, z), r, r * 1.2);
    }
}
