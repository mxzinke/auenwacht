use super::*;
use std::f32::consts::{PI, TAU};

fn leinen(w: &mut Werk, f: f32, c: V, a: V, b: V, d: V) {
    w.flaeche(f, Tuch, c, &[a, b, d]);
    w.flaeche(f, Tuch, c * 0.68, &[d, b, a]);
}

pub fn zelt(w: &mut Werk, art: usize) {
    let c = [LEINEN * 0.66, V(0.73, 0.372, 0.192), V(0.471, 0.592, 0.272)][art];
    let h = [2.36, 2.24, 2.46][art];
    let first = Y * (h - 0.06 * ((h - 0.087_f32) / 1.17).hypot(1.));
    for r in [-1., 1.] {
        w.rund(0.13, Balken, EICHE, V(r * 0.902, -0.086, 1.406), first + Z * 1.406, 0.052);
    }
    w.rund(0.13, Balken, EICHE, V(0., -0.077, -1.384), first - Z * 1.384, 0.058);
    w.rund(0.27, Balken, HOLZ, first - Z * 1.596, first + Z * 1.596, 0.055);
    if w.nah {
        for r in [-1., 1.] {
            w.rund(0.39, Tuch, STROH, first + Z * (r * 1.485), first + Z * (r * 1.538), 0.068);
        }
    }
    // The coarse one casts the shadow too. It sags all along, or the fine cloth would lie in its shade.
    let nah = w.nah;
    let zwischen = |v: f32| if nah { (v * 3. * PI).sin().abs() } else { 1. };
    // Between ridge and pegs a gust gets hold of it.
    let spiel = |p: V| 0.24 * (((h - p.1) / h).clamp(0., 1.) * PI).sin() * (0.35 + 0.65 * zwischen(p.2 / 2.946 + 0.5));
    w.bauscht(spiel, |w| {
        // Three widths of cloth, sewn together, hang from the ridge and are drawn out by the stakes.
        for r in [-1., 1.] {
            let punkt = |u: f32, v: f32| {
                let zwischen = zwischen(v);
                // Pulled at the pegs, slack between them: the folds run fanwise up from every peg.
                let falte = 0.034 * (v * 21. + u * 1.7 * (v - 0.5)).sin() * u * (1. - 0.45 * zwischen);
                let sack = 0.125 * (u * PI).sin().max(0.).powf(1.3) * (0.35 + 0.65 * zwischen);
                V(
                    r * (1.17 * u.powf(1.06) - sack - falte * 0.6).clamp(0., 1.17),
                    h - (h - 0.087) * u - 0.055 * (u * PI).sin() * zwischen - 0.075 * zwischen * u.powi(3) + falte * 0.4,
                    2.946 * v - 1.473,
                )
            };
            let quer = |u: f32, v: f32| {
                let e = 0.02;
                let k = (punkt(u, v + e) - punkt(u, v - e)).kreuz(punkt((u + e).min(1.), v) - punkt((u - e).max(0.), v)).eins();
                if k.0 * r < 0. { k * -1. } else { k }
            };
            let [n, m] = if w.nah { [10, 24] } else { [2, 3] };
            for i in 0..n {
                for j in 0..m {
                    let eck = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| (i as f32 / n as f32, j as f32 / m as f32));
                    let bahn = (3 * j / m) as usize;
                    // Sun has bleached the ridge, mud has climbed up the hem, no two widths come from the same bale.
                    let ton = |(u, v): (f32, f32)| {
                        let naht = 1. - 0.30 * (1. - ((v * 3.).fract() - 0.5).abs() * 2.).min(0.12) / 0.12;
                        let naht = 1.30 - naht * 0.6;
                        let schlamm = ((u - 0.74) / 0.26 + 0.35 * (v * 17.).sin() * u).clamp(0., 1.);
                        let hell = [1.04, 0.90, 0.97][(bahn + art) % 3] * (1.12 - 0.22 * u) * naht.min(1.02);
                        let f = c * hell;
                        let erde = V(0.30, 0.19, 0.11);
                        V(f.0 + (erde.0 - f.0) * schlamm * 0.62, f.1 + (erde.1 - f.1) * schlamm * 0.62, f.2 + (erde.2 - f.2) * schlamm * 0.62)
                    };
                    for d in [[0usize, 1, 2], [0, 2, 3]] {
                        let d = if r < 0. { d } else { [d[0], d[2], d[1]] };
                        let (o, q) = (d.map(|k| punkt(eck[k].0, eck[k].1)), d.map(|k| quer(eck[k].0, eck[k].1)));
                        w.gebogen(0.56, Tuch, c, &o, &q, 0.);
                        w.toene(Tuch, &d.map(|k| ton(eck[k])));
                        w.gebogen(0.56, Tuch, c * 0.42, &[o[2], o[1], o[0]], &[q[2] * -1., q[1] * -1., q[0] * -1.], 0.);
                    }
                }
            }
            if w.nah {
                // Patches of other cloth, sewn on with big stitches, none of them straight.
                for (k, (u, v, b, dreh)) in
                    [(0.36 + 0.07 * art as f32, 0.30, 0.17, 0.16), (0.63, 0.79, 0.13, -0.24), (0.24, 0.60, 0.11, 0.33)].into_iter().enumerate().skip((r > 0.) as usize * (art % 2))
                {
                    let v = if r > 0. { v } else { 1. - v };
                    let (s, co) = f32::sin_cos(dreh);
                    let e = |x: f32, y: f32, hoch: f32| {
                        let (x, y) = (x * b, y * b * 0.82);
                        let (uu, vv) = (u + (x * s + y * co) / 2.3, v + (x * co - y * s) / 2.95);
                        punkt(uu, vv) + quer(uu, vv) * hoch
                    };
                    let f = [V(0.62, 0.20, 0.10), V(0.95, 0.72, 0.42), V(0.24, 0.30, 0.36)][(k + art) % 3];
                    for (x, y) in [(-1., -1.), (0., -1.), (-1., 0.), (0., 0.)] {
                        let mut p = [e(x, y, 0.012), e(x + 1., y, 0.012), e(x + 1., y + 1., 0.012), e(x, y + 1., 0.012)];
                        if r < 0. {
                            p.reverse();
                        }
                        let q = quer(u, v);
                        w.gebogen(0.68, Tuch, f, &p, &[q; 4], 0.);
                    }
                    for i in 0..5 {
                        let t = i as f32 * 0.44 - 0.88;
                        for (a, b) in [((t, -1.13), (t, -0.84)), ((t, 0.84), (t, 1.13)), ((-1.13, t), (-0.84, t)), ((0.84, t), (1.13, t))] {
                            w.balken(0.70, Tuch, STROH * 0.9, e(a.0, a.1, 0.017), e(b.0, b.1, 0.017), 0.013, 0.013);
                        }
                    }
                }
                // The two seams, and the rope in the hem.
                for v in [1. / 3., 2. / 3.] {
                    for i in 0..8 {
                        let q = |i: i32| punkt(i as f32 / 8., v) + quer(i as f32 / 8., v) * 0.006;
                        w.balken(0.58, Tuch, c * 0.5, q(i), q(i + 1), 0.018, 0.018);
                    }
                }
                for j in 0..m {
                    w.brett(0.6, STROH * 0.62, punkt(1., j as f32 / m as f32), punkt(1., (j + 1) as f32 / m as f32), 0.024);
                }
            }
            // The flap is thrown back and tied, the other half hangs a little open.
            let a = punkt(0., 1.);
            let b = punkt(1., 1.);
            let d = V(r * 0.732, 0.063, 1.485);
            let e = V(r * 0.038, h * 0.759, 1.497);
            let mut klappe = |c: V, a: V, b: V, d: V| if r < 0. { leinen(w, 0.62, c, a, b, d) } else { leinen(w, 0.62, c, d, b, a) };
            klappe(c * 0.81, a, b, e);
            klappe(c * 0.74, b, d, e);
            klappe(c * 0.81, a, e, V(0., h * 0.759, 1.497));
            if w.nah {
                w.balken(0.66, Tuch, OXID * 0.84, d, e, 0.041, 0.026);
                for j in 0..4 {
                    let q = punkt(1., j as f32 / 3.);
                    let pflock = q + X * (r * 0.073);
                    w.brett(0.32, HOLZ, pflock - Y * 0.157, pflock + Y * 0.156 + X * (r * 0.026), 0.056);
                    w.brett(0.72, STROH, q, pflock + Y * 0.083, 0.029);
                }
            }
        }
    });
    leinen(w, 0.61, c * 0.82, V(0., h, -1.473), V(-1.17, 0.087, -1.473), V(1.17, 0.087, -1.473));
    w.tafel(0.33, Tuch, ROT, Y * 0.026, X * 1.11, -Z * 1.45);
    if w.nah {
        // A roll under the head of whoever sleeps here, and his blanket beside him by day and by night.
        w.rund(0.88, Tuch, GRAUHOLZ, V(-0.33, 0.11, -0.95), V(0.33, 0.11, -0.95), 0.085);
        w.rund(0.88, Tuch, GRAUHOLZ, V(0.78, 0.17, -0.44), V(0.78, 0.17, 0.4), 0.148);
    }
}

pub const KALT: V = V(0.4, 0.385, 0.37);
pub const KOHLE: V = V(0.034, 0.031, 0.03);
/// `brennt`: or it has gone cold, and only ash and black ends are left between the stones.
pub fn feuer(w: &mut Werk, bau: &mut Bau, brennt: bool) {
    if brennt {
        bau.lichter.push([0., 0.407, 0.]);
        bau.rauch.push([0., 0.893, 0.]);
    }
    let null = X * 0.;
    let n = if w.nah { 12 } else { 6 };
    w.kranz(0.082, Erde, METALL, null, &[(0.66, -0.062), (0.574, 0.055), (0., 0.072)], n);
    if w.nah {
        for i in 0..14 {
            let p = kreis(i as f32 * TAU / 14.) * 0.646;
            let h = w.los.zw(0.148, 0.243);
            let c = STEIN * w.los.zw(0.59, 1.23);
            w.kranz(0.156, Bruchstein, c, p, &[(0.14, -0.036), (0.163, h * 0.52), (0.111, h), (0., h + 0.021)], 6);
        }
        for i in 0..6 {
            let p = kreis(i as f32 * TAU / 6.);
            let c = if brennt { GRAUHOLZ } else { KOHLE };
            // Burnt through, what is left has sunk into the ash.
            let innen = if brennt { p * 0.067 + Y * 0.244 } else { p * 0.2 + Y * 0.13 };
            w.rund(0.271, Balken, c, p * 0.469 + Y * 0.123, innen, 0.074);
        }
    } else {
        w.kranz(0.156, Bruchstein, STEIN, null, &[(0.767, 0.), (0.724, 0.164), (0.539, 0.179), (0.482, 0.)], 9);
    }
    for i in 0..3 {
        let d = kreis(PI + i as f32 * TAU / 3.);
        let a = d * 0.755 - Y * 0.04;
        let b = Y * 1.725 - d * 0.119;
        if w.nah {
            w.rund(0.347, Balken, EICHE, a, b, 0.043);
        } else {
            w.brett(0.347, EICHE, a, b, 0.074);
        }
    }
    w.brett(0.463, METALL, Y * 1.529, Y * 0.991, 0.032);
    for r in [-1., 1.] {
        w.brett(0.512, METALL, Y * 1.014, V(r * 0.243, 0.702, 0.), 0.03);
    }
    w.kranz(0.512, Eisen, METALL * 1.65, null, &[(0., 0.473), (0.196, 0.515), (0.258, 0.654), (0.231, 0.743), (0., 0.72)], n);
    if w.nah {
        w.kranz(0.57, Eisen, GRAUHOLZ, null, &[(0.241, 0.709), (0.259, 0.756), (0.207, 0.752), (0.198, 0.711)], 12);
        w.kranz(0.58, Erde, BODEN, null, &[(0.205, 0.74), (0., 0.743)], 12);
        w.rund(0.484, Balken, STROH, Y * 1.414, Y * 1.531, 0.098);
    }
    if !brennt {
        // The ground around it is black, the heap in the middle pale.
        w.kranz(0.94, Erde, KOHLE * 1.6, null, &[(0.52, 0.06), (0.36, 0.1), (0., 0.1)], n);
        w.kranz(0.95, Erde, KALT, V(0.03, 0., -0.02), &[(0.37, 0.07), (0.25, 0.145), (0.1, 0.175), (0., 0.18)], n);
        for i in 0..if w.nah { 7 } else { 0 } {
            let p = kreis(i as f32 * 2.4) * w.los.zw(0.08, 0.34);
            w.kranz(0.96, Erde, if i % 3 == 0 { KALT * 1.5 } else { KOHLE }, p, &[(0.05, 0.08), (0.04, 0.17), (0., 0.19)], 5);
        }
        return;
    }
    // Ash and coal. What glows and burns on it is not carpentry, see bild/src/feuer.rs.
    w.kranz(0.94, Erde, ASCHE, null, &[(0.42, 0.06), (0.26, 0.095), (0., 0.105)], n);
}
/// Embers and burnt wood under a fire.
pub const ASCHE: V = V(0.075, 0.062, 0.056);

pub fn stamm(w: &mut Werk) {
    // Split the trunk along a chord, leaving a flat 51 cm seat.
    let n = if w.nah { 16 } else { 6 };
    let mut ring = Vec::new();
    for i in 0..=n {
        let a = PI * (0.2 + 1.6 * i as f32 / n as f32);
        ring.push(V(0., 0.51 + 0.282 * (a.cos() - (0.2 * PI).cos()), 0.276 * a.sin()));
    }
    let x = X * 0.95;
    for i in 0..=n {
        let p = ring[i];
        let q = ring[(i + 1) % (n + 1)];
        let c = if i == n { HOLZ * 1.54 } else { EICHE * w.los.zw(0.62, 1.14) };
        w.flaeche(0.43, Balken, c, &[p + x, p - x, q - x, q + x]);
        if w.nah && i < n {
            let a = p + (q - p) * 0.39 + (q - p).kreuz(X).eins() * 0.002;
            let l = w.los.zw(0.194, 0.87);
            let d = (q - p).kreuz(X).eins() * 0.008;
            w.flaeche(0.43, Balken, c * 0.58, &[a + x * 0.986, a - X * l + d, a - X * l + (q - p) * 0.184]);
        }
        let k = if w.nah { 5 } else { 1 };
        for r in [-1., 1.] {
            let (a, b) = if r > 0. { (p, q) } else { (q, p) };
            let mitte = Y * 0.254;
            let ort = |p: V, j: i32| x * r + mitte + (p - mitte) * (1. - j as f32 / k as f32);
            for j in 0..k {
                let c = HOLZ * if j % 2 == 0 { 1.46 } else { 1.065 };
                let p = [ort(a, j), ort(b, j), ort(b, j + 1), ort(a, j + 1)];
                w.flaeche(0.43, Balken, c, if j == k - 1 { &p[..3] } else { &p });
            }
        }
    }
}

pub fn beute(w: &mut Werk) {
    w.lokal(V(-0.601, 0., -0.306), X, |w| zier::kiste(w, 0.));
    w.lokal(V(0.373, 0., -0.354), X, |w| zier::kiste(w, 0.));
    w.lokal(V(-0.231, 0.678, -0.262), kreis(1.412), |w| zier::kiste(w, 0.77));
    land::fass(w, V(0.697, 0., 0.341), 0.381, 0.97);
    // Near by, the game stands its own sacks here.
    if !w.nah {
        for j in 0..3 {
            let p = V(j as f32 * 0.429 - 0.836, 0., 0.42);
            w.kranz(0.56, Tuch, LEINEN * 0.86, p, &[(0.24, 0.), (0.2, 0.4), (0., 0.62)], 4);
        }
    }
    // Thrown over in a hurry: it lies on the crates, falls down between them and hangs over their front.
    let schnitt = [
        (-1.105, 0.47),
        (-1.08, 0.7),
        (-0.75, 0.76),
        (-0.73, 1.32),
        (-0.67, 1.38),
        (-0.23, 1.363),
        (0.235, 1.385),
        (0.28, 1.32),
        (0.285, 0.78),
        (0.78, 0.7),
        (0.86, 0.71),
        (0.9, 0.5),
    ];
    let n = if w.nah { 8 } else { 2 };
    let punkt = |(x, y): (f32, f32), i: i32| {
        let t = i as f32 / n as f32;
        let (vorn, haengt) = if y > 1. { (0.23, 0.2) } else { (0.06, 0.24) };
        let ab = ((t - 0.62) / 0.38).max(0.);
        let falte = (t * 13. + x * 5.).sin();
        let z = -0.76 + (vorn + 0.76) * (t / 0.62).min(1.) + (0.05 + 0.02 * falte) * ab.min(0.5);
        // Down its sides it goes with the upper crate, and that one stands askew.
        let schief = if (-0.76..0.3).contains(&x) { -0.16 * (z + 0.262) } else { 0. };
        V(x + schief + 0.012 * falte, y + 0.007 * falte - haengt * ab * (1. + 0.18 * (x * 9.).sin()), z)
    };
    w.bauscht(
        |p| 0.12 * ((p.2 - 0.05) / 0.2).clamp(0., 1.),
        |w| {
            for (j, paar) in schnitt.windows(2).enumerate() {
                for i in 0..n {
                    let [a, b, d, e] = [punkt(paar[0], i), punkt(paar[1], i), punkt(paar[1], i + 1), punkt(paar[0], i + 1)];
                    // One light stripe along the hem.
                    let c = if n > 2 && i == n - 2 || j == 1 { STROH } else { BLAU * 0.752 };
                    leinen(w, 0.973, c, a, d, b);
                    leinen(w, 0.973, c, a, e, d);
                }
            }
        },
    );
}

/// Stakes cut from thin trunks and driven in aslant, the points outward (+z). A rail holds them together, badly.
pub fn pfaehle(w: &mut Werk) {
    let hell = V(0.95, 0.62, 0.33);
    for k in 0..5 {
        let x = (k as f32 - 2.) * 0.39 + w.los.zw(-0.05, 0.05);
        let (lang, r) = (w.los.zw(1.55, 2.05), w.los.zw(0.058, 0.075));
        let neig = w.los.zw(0.52, 0.66);
        let vor = V(w.los.zw(-0.12, 0.12), neig.cos(), neig.sin()).eins();
        let fuss = V(x, -0.12, -0.5);
        let hals = fuss + vor * lang;
        let rinde = EICHE * w.los.zw(1.1, 1.6);
        w.rund(0.3 + 0.1 * k as f32, Balken, rinde, fuss, hals, r);
        // Fresh from the axe: the point is pale.
        let n = if w.nah { 7 } else { 3 };
        let (a, b) = (vor.kreuz(X).eins(), vor.kreuz(vor.kreuz(X).eins()));
        let ring: Vec<V> = (0..n)
            .map(|i| {
                let (s, c) = (i as f32 * std::f32::consts::TAU / n as f32).sin_cos();
                hals + (a * c + b * s) * r
            })
            .collect();
        for i in 0..n {
            w.aussen(0.8, Balken, hell, [ring[i], ring[(i + 1) % n], hals + vor * 0.3, hals + vor * 0.3], hals);
        }
        if w.nah {
            // Earth heaped up where it goes in.
            w.kranz(0.35, Erde, BODEN * 0.5, V(x, 0., -0.44), &[(0.2, -0.05), (0.12, 0.05), (0., 0.08)], 7);
        }
    }
    let (von, bis) = (V(-0.95, 0.5, -0.1), V(0.95, 0.56, -0.08));
    if !w.nah {
        w.brett(0.9, EICHE * 1.3, von, bis, 0.07);
    } else {
        w.rund(0.9, Balken, EICHE * 1.3, von, bis, 0.042);
        for k in 0..5 {
            let x = (k as f32 - 2.) * 0.39;
            w.rund(0.95, Stroh, STROH * 0.7, V(x - 0.05, 0.53, -0.16), V(x + 0.06, 0.55, -0.02), 0.052);
        }
    }
}
/// An iron basket on three legs, the fire of whoever is on watch. `brennt`: or it has gone cold.
pub fn korb(w: &mut Werk, bau: &mut Bau, brennt: bool) {
    let eisen = METALL * 1.3;
    let nah = w.nah;
    // From afar a stick with four sides will do.
    let stab = |w: &mut Werk, f: f32, s: Stoff, c: V, a: V, b: V, d: f32| if nah { w.rund(f, s, c, a, b, d) } else { w.balken(f, s, c, a, b, d * 1.7, d * 1.7) };
    let ort = |a: f32, r: f32, y: f32| kreis(a) * r + Y * y;
    for k in 0..3 {
        let a = k as f32 * std::f32::consts::TAU / 3.;
        stab(w, 0.3, Eisen, eisen, ort(a, 0.3, -0.05), ort(a, 0.1, 0.86), 0.016);
    }
    let n = if nah { 8 } else { 3 };
    for k in 0..n {
        let a = k as f32 * std::f32::consts::TAU / n as f32;
        stab(w, 0.6, Eisen, eisen, ort(a, 0.13, 0.76), ort(a, 0.23, 1.12), 0.011);
    }
    for (r, y) in [(0.232, 1.11), (0.19, 0.95), (0.14, 0.77)].into_iter().take(if nah { 3 } else { 1 }) {
        w.kranz(0.7, Eisen, eisen, V(0., 0., 0.), &[(r - 0.004, y - 0.014), (r + 0.01, y), (r - 0.004, y + 0.014)], if nah { 14 } else { 5 });
    }
    w.kranz(0.8, Erde, if brennt { V(0.06, 0.035, 0.03) } else { KALT }, V(0., 0., 0.), &[(0.13, 0.78), (0.17, 0.9), (0., 0.93)], if nah { 8 } else { 5 });
    if !brennt {
        return;
    }
    for k in 0..if nah { 5 } else { 3 } {
        let a = k as f32 * 2.4;
        stab(w, 0.9, Balken, EICHE * 0.5, ort(a, 0.15, 0.86), ort(a + 2.7, 0.13, 1.16), 0.03);
    }
    bau.lichter.push([0., 1.35, 0.]);
}
