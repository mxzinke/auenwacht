use super::*;
use dorf::lampe;
use std::f32::consts::{PI, TAU};
pub fn baue(w: &mut Werk, bau: &mut Bau, art: Art) {
    match art {
        Wachturm => turm(w, bau, true),
        Foerster => {
            w.lokal(-Z * 1.14, X, |w| unterstand(w, 3.54, 1.36, 2.218, Schindel, GRAUHOLZ));
            for r in [-1., 1.] {
                let p = V(1.038 * r, 0., 0.681);
                w.block(0.19, Erde, BODEN * 0.556, p + Y * 0.148, V(1.315, 0.296, 2.07));
                for j in [-1., 1.] {
                    w.block(0.26, Brett, HOLZ, p + V(0., 0.183, j * 1.056), V(1.44, 0.361, 0.087));
                    w.block(0.261, Brett, HOLZ, p + V(j * 0.677, 0.18, 0.), V(0.064, 0.36, 2.105));
                }
                for x in [-1., 1.] {
                    for j in 0..3 {
                        let q = p + V(x * 0.314, 0.296, j as f32 * 0.662 - 0.671);
                        // The same young trees the forester carries out, some still small.
                        let (h, w0) = (w.los.zw(0.42, 0.86), w.los.zw(0., TAU));
                        let gruen = GRUEN * w.los.zw(0.95, 1.35);
                        if !w.nah {
                            w.kranz(0.969, Pflanze, gruen, q, &[(0.13, h * 0.2), (0., h)], 4);
                            continue;
                        }
                        w.pfahl(0.935, q, h * 0.96, 0.02);
                        for k in 0..13 {
                            let u = k as f32 / 13.;
                            let a = w0 + k as f32 * 2.4;
                            let (v, s) = (V(a.sin(), 0., a.cos()), V(a.cos(), 0., -a.sin()));
                            let l = 0.24 * h.sqrt() * (1.05 - 0.75 * u);
                            let b = q + Y * (h * (0.2 + 0.78 * u));
                            let blatt = [b, b + v * (l * 0.5) + Y * (l * 0.25) + s * (l * 0.24), b + v * l + Y * (l * 0.5), b + v * (l * 0.5) + Y * (l * 0.25) - s * (l * 0.24)];
                            w.flaeche(0.969, Pflanze, gruen * (0.85 + 0.3 * u), &blatt);
                            w.flaeche(0.969, Pflanze, gruen * 0.75, &[blatt[3], blatt[2], blatt[1], blatt[0]]);
                        }
                    }
                }
            }
            bau.platz("setzling", V(0., 0., 0.56), 0.);
            w.brett(1., HOLZ, V(-0.2, 0., -0.68), V(-0.39, 1.48, -0.87), 0.057);
        }
        Salzerei => {
            unterstand(w, 3.86, 4.42, 2.756, Ziegel, ROT);
            for r in [-1., 1.] {
                w.pfahl(0.339, V(1.433 * r, 0., -0.651), 2.176, 0.111);
            }
            w.block(0.409, Balken, HOLZ, V(0., 2.055, -0.651), V(3.21, 0.104, 0.123));
            laketonne(w, bau, V(-1.28, 0.012, 0.4));
            if w.nah {
                // Salted ones hang there to dry, head down, each on its own cord. On the right the way to the full casks stays free.
                let mut los = Los(77);
                for (j, x) in [-1.19, -0.99, -0.8, -0.6, -0.42, -0.21, -0.02, 1.27].into_iter().enumerate() {
                    let o = V(x, 2.0, -0.651);
                    let l = los.zw(0.33, 0.43);
                    let u = o - Y * los.zw(0.2, 0.3);
                    w.block(0.952, Tuch, STROH, o + Y * 0.055, V(0.018, 0.116, 0.133));
                    w.pendel(j, o, |w| {
                        w.balken(0.954, Tuch, STROH, o, u - Y * (0.07 * l), 0.012, 0.012);
                        w.block(0.956, Tuch, STROH * 0.8, u - Y * (0.075 * l), V(0.034, 0.022, 0.028));
                        fisch(w, Tuch, u, -Y, kreis(los.zw(-0.7, 0.7)), l);
                    });
                }
            }
            // The salting table with its bowl.
            let t = V(-0.35, 0., 1.1);
            for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
                w.pfahl(0.35, t + V(x * 0.58, 0., z * 0.2), 0.78, 0.075);
            }
            w.block(0.95, Brett, HOLZ, t + Y * 0.79, V(1.36, 0.05, 0.56));
            let n = if w.nah { 16 } else { 6 };
            let s = t + V(-0.27, 0.815, -0.05);
            w.kranz(0.9, Balken, EICHE, s, &[(0.07, 0.), (0.12, 0.055), (0.108, 0.055), (0.1, 0.04)], n);
            w.kranz(0.95, Putz, V(0.93, 0.93, 0.9), s, &[(0.102, 0.042), (0.055, 0.066), (0., 0.074)], n);
            bau.platz("fisch", V(1.27, 0.02, 1.25), 0.);
            bau.platz("salz", V(1.27, 0.02, 0.3), 0.);
            bau.platz("salzfisch", V(0.6, 0.02, -1.47), 0.);
            lampe(w, bau, V(1.766, 2.06, 2.361));
        }
        Acker | Weide => {
            let [b, t] = bau.mass;
            let (mut luecke, mut feld) = (0., 0);
            for (l, d, u) in [(b, t, X), (b, t, -X), (t, b, Z), (t, b, -Z)] {
                let n = (l / 2.) as i32;
                w.lokal(u.kreuz(Y) * (d / 2. - 0.078), u, |w| {
                    for i in 0..n {
                        let a = (l - 0.156) / n as f32;
                        feld += 1;
                        if bau.ohne >> (feld - 1) & 1 == 1 {
                            continue;
                        }
                        if u.0 == 1. && (i == n / 2 || i == n / 2 - 1) {
                            luecke += a;
                            continue;
                        }
                        w.lokal(X * (a * (i as f32 + 0.5 - n as f32 / 2.)), X, |w| zaun(w, a, false, false));
                    }
                });
            }
            let halb = luecke * 0.5 - 0.02;
            for r in [-1., 1.] {
                if art == Acker {
                    // Nothing to keep in: the wings stand open for the cart.
                    w.lokal(V(r * 1.945, 0., t / 2. - 1.048), Z, |w| zaun(w, 1.931, false, true));
                } else {
                    // Hinged at the post, the wing reaches to the middle.
                    w.dreh(bau, V(r * -halb, 0., t / 2. - 0.078), Y, |w| w.lokal(X * (r * halb * 0.5), X, |w| zaun(w, halb - 0.03, false, true)));
                }
            }
            if art == Acker {
                scheuche(w, V(3.347, 0., 2.473));
                bau.platz("korn", Z * (t / 2. - 0.93), 0.);
            } else {
                w.lokal(V(-3.514, 0., -4.044), X, |w| unterstand(w, 4.836, 3.317, 2.47, Stroh, reet::REET));
                trog(w, V(3.756, 0., 3.583));
                platz::weide(w);
                bau.platz("wolle", V(-3.74, 0., -1.778), 0.);
            }
        }
        Ochsenstall => {
            unterstand(w, 4.976, 6.854, 3.093, Stroh, reet::REET);
            schalung(w, -Z * 3.281, -X, 4.637, 2.979);
            for r in [-1., 1.] {
                schalung(w, X * (r * 2.347), -Z * r, 6.413, 1.592);
                w.lokal(V(r * 1.663, 0., 1.864), Z, |w| if r > 0. { trog(w, Y * 0.013) } else { krippe(w, Y * 0.013) });
            }
            if w.nah {
                // Straw to lie on, trodden thin where they go in and out.
                platz::wehe(w, V(0., 0.013, 0.35), 0.98, 2.3, 0.05, STROH * 1.15, &platz::Boden::von(art));
                let mut los = Los(78);
                for _ in 0..90 {
                    let (a, r) = (kreis(los.zw(0., 6.283)), los.zw(0.1, 1.08));
                    let m = V(a.0 * r * 0.92, 0.062 - 0.045 * r * r, 0.35 + a.2 * r * 2.2);
                    let d = kreis(los.zw(0., 6.283)) * los.zw(0.08, 0.19);
                    let q = d.kreuz(Y).eins() * 0.008;
                    let k = Y * los.zw(0., 0.03);
                    w.flaeche(0.96, Erde, STROH * los.zw(1.1, 1.9), &[m - d - q, m - d + q, m + d + q + k, m + d - q + k]);
                }
            }
            dorf::heuhaufen(w, V(-1.082, 0., -1.703), 0.962);
            bau.platz("ochse", V(0., 0., 1.36), 0.);
            bau.platz("korn", V(1.11, 0., -1.78), 0.);
            lampe(w, bau, V(2.271, 2.314, 3.481));
        }
        _ => unreachable!(),
    }
}
/// An old coat on a cross, stuffed with straw. It has seen better days, and so has the hat.
fn scheuche(w: &mut Werk, p: V) {
    let n = if w.nah { 10 } else { 5 };
    let (rock, hose) = (V(0.62, 0.2, 0.09), V(0.34, 0.2, 0.11));
    w.brett(0.273, EICHE, p - Y * 0.3, p + V(0.04, 2.1, 0.), 0.09);
    let h = p + Y * 1.52;
    w.brett(0.384, HOLZ, h + V(-0.86, 0.1, 0.), h + V(0.86, -0.06, 0.), 0.07);
    // Trouser legs hang loose, straw comes out below.
    for r in [-1., 1.] {
        let m = p + X * (r * 0.11);
        w.kranz(0.5, Tuch, hose, m, &[(0.105, 0.42), (0.125, 0.7), (0.15, 1.), (0., 1.02)], n);
        w.kranz(0.49, Tuch, STROH, m, &[(0.03, 0.28), (0.085, 0.45)], n);
        // Sleeves along the bar, the hands are bundles of straw.
        let a = h + V(r * 0.17, 0.05 - r * 0.02, 0.);
        let e = h + V(r * 0.68, 0.02 - r * 0.07, 0.);
        w.rund(0.64, Tuch, rock, a, e, 0.115);
        w.rund(0.63, Tuch, STROH, e, e + V(r * 0.2, -0.03, 0.), 0.06);
        if w.nah {
            w.rund(0.65, Tuch, rock * 0.62, e - X * (r * 0.05), e + X * (r * 0.015), 0.128);
            for _ in 0..6 {
                let q = e + V(r * 0.17, -0.03, 0.);
                let d = V(r * w.los.zw(0.08, 0.17), w.los.zw(-0.15, 0.05), w.los.zw(-0.08, 0.08));
                w.brett(0.66, STROH * 1.2, q, q + d, 0.018);
            }
        }
    }
    w.kranz(0.644, Tuch, rock, p, &[(0.27, 0.86), (0.22, 1.1), (0.24, 1.42), (0.21, 1.62), (0.07, 1.7)], n);
    if w.nah {
        w.kranz(0.66, Tuch, STROH, p, &[(0.225, 1.08), (0.245, 1.1), (0.245, 1.15), (0.225, 1.17)], n);
        w.block(0.67, Tuch, V(1.6, 0.62, 0.1), p + V(0.09, 1.38, 0.21), V(0.15, 0.17, 0.06));
        w.kranz(0.67, Tuch, V(1.3, 0.2, 0.08), p, &[(0.1, 1.62), (0.14, 1.67), (0.1, 1.74)], n);
    }
    let k = p + V(0.03, 1.72, 0.);
    w.kranz(0.719, Tuch, V(1.5, 1.05, 0.56), k, &[(0.05, -0.04), (0.14, 0.06), (0.155, 0.17), (0.11, 0.29), (0., 0.32)], n);
    if w.nah {
        for r in [-1., 1.] {
            w.block(0.72, Eisen, METALL * 0.4, k + V(r * 0.055, 0.19, 0.145), V(0.034, 0.038, 0.02));
        }
        w.brett(0.72, METALL * 0.5, k + V(-0.07, 0.09, 0.14), k + V(0.08, 0.11, 0.135), 0.016);
        w.kranz(0.721, Eisen, V(1.8, 0.5, 0.1), k + V(0., 0.13, 0.14), &[(0.03, -0.03), (0.02, 0.02), (0., 0.03)], 5);
    }
    // The hat has slipped a little.
    let o = k + V(0.025, 0.25, -0.01);
    w.kranz(1., Tuch, V(0.36, 0.17, 0.075), o, &[(0.12, -0.02), (0.31, -0.035), (0.32, 0.), (0.15, 0.035), (0.11, 0.2), (0.03, 0.34), (0., 0.35)], n);
}
pub fn schalung(w: &mut Werk, p: V, u: V, b: f32, h: f32) {
    w.lokal(p, u, |w| {
        if !w.nah {
            w.kasten(0.635, Brett, HOLZ, Y * (h / 2.), Y * (h / 2.), -X * (b / 2.), Z * 0.072);
            return;
        }
        for y in [0.18, h - 0.177] {
            w.block(0.386, Balken, EICHE, V(0., y, -0.086), V(b + 0.121, 0.154, 0.146));
        }
        let n = (b / 0.258).round() as i32;
        for i in 0..n {
            let x = b * ((i as f32 + 0.5) / n as f32 - 0.5);
            let d = w.los.zw(0.047, 0.061);
            let hoch = h + w.los.zw(-0.027, 0.021);
            let c = HOLZ * w.los.zw(0.68, 1.107);
            let f = 0.592 + 0.086 * i as f32 / n as f32;
            w.kasten(f, Brett, c, V(x, hoch * 0.5, 0.021), Y * (hoch * 0.5), -X * (b * 0.5 / n as f32 - 0.004), Z * d);
            for y in [0.18, h - 0.177] {
                w.tafel(f, Balken, METALL, V(x, y, d + 0.025), X * 0.019, Y * 0.019);
            }
        }
        if h < 2.1 {
            w.block(0.694, Balken, EICHE, Y * h, V(b + 0.105, 0.1, 0.197));
        }
    });
}
pub fn unterstand(w: &mut Werk, b: f32, t: f32, h: f32, s: Stoff, c: V) {
    let k = 0.94;
    for r in [-1., 1.] {
        let x = r * (b / 2. - 0.139);
        let z = r * (t / 2. - 0.139);
        let p = V(x, h - 0.082, 0.);
        w.brett(0.372, EICHE, p - Z * t * 0.5, p + Z * t * 0.5, 0.188);
        w.block(0.39, Balken, EICHE, V(0., h - 0.088, z), V(b, 0.176, 0.17));
        w.pfahl(0.462, V(0., h, z), k * b / 2., 0.136);
        for j in [-1., 1.] {
            let fuss = V(x, 0., j * (t / 2. - 0.139));
            if w.nah {
                w.block(0.136, Bruchstein, STEIN, fuss - Y * 0.292, V(0.269, 1.016, 0.269));
                let p = fuss + Y * (h - 0.192);
                w.brett(0.398, EICHE, p - Y * 0.667, p - X * (r * 0.636) + Y * 0.071, 0.113);
                w.brett(0.397, EICHE, p - Y * 0.633, p - Z * (j * 0.595) + Y * 0.073, 0.121);
            }
            w.pfahl(0.261, fuss - Y * 0.8, h + 0.651, 0.188);
        }
    }
    for u in [X, -X] {
        w.lokal(u.kreuz(Y) * (t / 2. - 0.11) + Y * (h - fachwerk::TRAUFE), u, |w| fachwerk::brettergiebel(w, b / 2. - 0.14, k, 0., false, &[]));
    }
    dach::Dach::neu(b, t, h, k).weit(0.5, 0.42).decke(w, s, c);
}
pub fn fass(w: &mut Werk, p: V, r: f32, h: f32) {
    let n = if w.nah { 14 } else { 6 };
    let profil = [(r * 0.831, 0.), (r * 0.937, h * 0.17), (r, h * 0.51), (r * 0.947, h * 0.836), (r * 0.831, h), (0., h)];
    if w.nah {
        w.kranz(0.668, Brett, HOLZ, p, &profil, n);
        for (t, k) in [(0.117, 0.945), (0.46, 1.024), (0.829, 0.963)] {
            w.kranz(0.963, Eisen, METALL, p, &[(r * k, h * t), (r * k, h * (t + 0.068))], n);
        }
    } else {
        w.kranz(0.668, Brett, HOLZ, p, &[profil[0], profil[2], profil[4], profil[5]], n);
    }
}
/// The tub for the brine, open, with what lies in it already. The fresh ones fly in from the table (bild::gewerk).
fn laketonne(w: &mut Werk, bau: &mut Bau, p: V) {
    let n = if w.nah { 24 } else { 8 };
    w.kranz(0.668, Brett, HOLZ, p, &[(0.37, 0.), (0.4, 0.34), (0.415, 0.7), (0.384, 0.7), (0.372, 0.4)], n);
    w.kranz(0.95, Putz, V(1.02, 1.05, 1.03), p, &[(0.386, 0.53), (0.24, 0.555), (0., 0.565)], n);
    bau.platz("lake", p + Y * 0.55, 0.);
    if w.nah {
        for (y, r) in [(0.06, 0.376), (0.33, 0.4), (0.6, 0.412)] {
            w.kranz(0.963, Eisen, METALL * 1.5, p, &[(r, y - 0.004), (r + 0.009, y), (r + 0.012, y + 0.05), (r + 0.002, y + 0.054)], n);
        }
        let mut los = Los(91);
        for k in 0..7 {
            let (a, r) = (kreis(k as f32 * 2.4 + 0.5), if k == 0 { 0.05 } else { 0.24 });
            let l = los.zw(0.3, 0.36);
            let d = (a.kreuz(Y) + a * los.zw(-0.3, 0.3)).eins();
            fisch(w, Tuch, p + a * r + Y * 0.565 - d * (l * 0.5), d, d.kreuz(Y), l);
        }
    }
}
/// A cured fish from its tail at `p` towards the head at `d`, flat as it is, `u` across its height.
fn fisch(w: &mut Werk, s: Stoff, p: V, d: V, u: V, l: f32) {
    let v = u.kreuz(d);
    const N: usize = 8;
    // Share of the length, width and thickness against it.
    let mass = [
        (0.12, 0.022, 0.014),
        (0.3, 0.058, 0.032),
        (0.52, 0.094, 0.05),
        (0.74, 0.098, 0.056),
        (0.78, 0.09, 0.05),
        (0.8, 0.094, 0.054),
        (0.91, 0.066, 0.042),
        (0.985, 0.03, 0.022),
        (1., 0.008, 0.008),
    ];
    let rund = |i: usize| (i as f32 * 6.2832 / N as f32).sin_cos();
    let ring = mass.map(|(t, b, k)| [0, 1, 2, 3, 4, 5, 6, 7].map(|i| p + d * (t * l) + u * (rund(i).1 * b * l) + v * (rund(i).0 * k * l)));
    let normale = |t: usize, i: usize| (u * (rund(i).1 / mass[t].1) + v * (rund(i).0 / mass[t].2)).eins();
    for t in 0..ring.len() - 1 {
        for i in 0..N {
            let j = (i + 1) % N;
            let q = [ring[t + 1][i], ring[t + 1][j], ring[t][j], ring[t][i]];
            // A dark back, a pale belly, and gold where salt and air have worked.
            let c = match i {
                0 | 7 => V(0.13, 0.14, 0.13),
                1 | 6 => V(0.5, 0.4, 0.2),
                2 | 5 => V(1.15, 0.86, 0.4),
                _ => V(1.55, 1.4, 1.05),
            } * [1., 1., 1., 0.95, 0.4, 0.62, 0.55, 0.42][t];
            let flach = (q[2] - q[0]).kreuz(q[3] - q[1]).eins();
            let aussen = flach.punkt(normale(t, i) + normale(t, j)) > 0.;
            // Half the round of the body, half the slope towards nose, gill and tail.
            let n = [(t + 1, i), (t + 1, j), (t, j), (t, i)].map(|(t, i)| (normale(t, i) + flach * if aussen { 0.8 } else { -0.8 }).eins());
            if aussen {
                w.gebogen(0.966, s, c, &q, &n, 0.);
            } else {
                w.gebogen(0.966, s, c, &[q[3], q[2], q[1], q[0]], &[n[3], n[2], n[1], n[0]], 0.);
            }
        }
    }
    // The tail in two halves, one fin on the back and one at the belly, seen from both sides.
    let ort = |t: f32, b: f32| p + d * (t * l) + u * (b * l);
    for (c, e) in [
        (0.36, [(0.15, 0.), (0.13, 0.03), (-0.03, 0.13), (0.05, 0.)]),
        (0.36, [(0.15, 0.), (0.05, 0.), (-0.03, -0.13), (0.13, -0.03)]),
        (0.28, [(0.62, 0.085), (0.58, 0.15), (0.45, 0.13), (0.42, 0.07)]),
        (0.5, [(0.42, -0.07), (0.34, -0.12), (0.46, -0.13), (0.54, -0.085)]),
    ] {
        let e = e.map(|(t, b)| ort(t, b));
        for r in [1., -1.] {
            let k = v * (0.002 * r);
            let mut q = e.map(|q| q + k);
            if (q[1] - q[0]).kreuz(q[2] - q[0]).punkt(k) < 0. {
                q.reverse();
            }
            w.flaeche(0.966, s, V(c, 0.86 * c, 0.6 * c), &q);
        }
    }
    for r in [-1., 1.] {
        let m = ort(0.91, 0.02) + v * (r * 0.0425 * l);
        let g = 0.016 * l;
        w.flaeche(0.967, s, V(0.03, 0.03, 0.03), &[m - d * g, m + u * (g * r), m + d * g, m - u * (g * r)]);
    }
}
/// The crib: the trough of the water, but full of hay.
fn krippe(w: &mut Werk, p: V) {
    kasten(w, p);
    let mut los = Los(79);
    let n = if w.nah { 6 } else { 2 };
    for j in 0..n {
        let x = (j as f32 + 0.5) / n as f32 * 2. - 1.;
        let r = if w.nah { 0.3 } else { 0.42 };
        w.kranz(
            1.,
            Stroh,
            reet::REET * los.zw(0.95, 1.2),
            p + V(x * 0.95, 0.42, los.zw(-0.03, 0.03)),
            &[(r, 0.05), (r * 1.05, 0.2), (r * 0.7, 0.34), (0., 0.4)],
            if w.nah { 9 } else { 5 },
        );
    }
    for _ in 0..if w.nah { 40 } else { 0 } {
        let m = p + V(los.zw(-1.05, 1.05), los.zw(0.6, 0.78), los.zw(-0.3, 0.3));
        let d = V(los.zw(-0.14, 0.14), los.zw(-0.1, 0.12), los.zw(-0.2, 0.2));
        w.brett(1., STROH * los.zw(1., 1.5), m - d, m + d, 0.012);
    }
}
fn trog(w: &mut Werk, p: V) {
    kasten(w, p);
    // Standing water over dark wood: nearly black at the rim, and only a dull streak of sky lies on it.
    let (tief, himmel) = (V(0.03, 0.034, 0.03), V(0.12, 0.15, 0.155));
    let q = |x: f32, z: f32| p + V(1.12 * x, 0.545, 0.3 * z);
    let ton = |x: f32, z: f32| {
        let t = (1. - x.abs().powi(4)) * (1. - (z + 0.15).abs().powi(2)).max(0.) * (0.75 + 0.25 * (x * 4. + z * 2.).sin());
        tief * (1. - t) + himmel * t
    };
    let stufen = if w.nah { 6 } else { 2 };
    for i in 0..stufen {
        for z in [-1., 0.] {
            let (a, b) = (i as f32 / stufen as f32 * 2. - 1., (i + 1) as f32 / stufen as f32 * 2. - 1.);
            let ecken = [(a, z), (a, z + 1.), (b, z + 1.), (b, z)];
            w.flaeche(1., Eisen, tief, &ecken.map(|(x, z)| q(x, z)));
            w.toene(Erde, &ecken.map(|(x, z)| ton(x, z)));
        }
    }
}
fn kasten(w: &mut Werk, p: V) {
    for r in [-1., 1.] {
        w.block(0.36, Balken, EICHE, p + V(r * 0.863, 0.176, 0.), V(0.143, 0.352, 0.769));
        w.block(0.69, Brett, HOLZ, p + V(r * 1.17, 0.41, 0.), V(0.11, 0.446, 0.785));
        w.block(0.69, Brett, HOLZ, p + V(0., 0.414, r * 0.342), V(2.31, 0.438, 0.104));
    }
}
pub fn zaun(w: &mut Werk, b: f32, flecht: bool, gatter: bool) {
    for r in [-1., 1.] {
        zaunpfosten(w, X * (r * (b / 2. - 0.056)));
    }
    fuellung(w, b, 0., flecht, gatter);
}
/// Between two posts that stand by themselves; it reaches a little into them.
pub fn zaunfeld(w: &mut Werk, b: f32, flecht: bool) {
    fuellung(w, b, 0.1, flecht, false);
}
pub fn zaunpfosten(w: &mut Werk, p: V) {
    if w.nah {
        w.pfahl(0.251, p - Y * 0.194, 1.42, 0.112);
        w.kranz(0.289, Balken, HOLZ, p, &[(0.081, 1.219), (0., 1.343)], 4);
    } else {
        for j in [-1., 1.] {
            w.tafel(0.251, Balken, EICHE, p + Y * 0.551, Y * 0.745, X * (j * 0.061));
        }
    }
}
/// One withy, bent from stake to stake without a joint.
fn rute(w: &mut Werk, f: f32, c: V, knoten: &[V], r: f32) {
    const SEITEN: usize = 8;
    let letzter = knoten.len() - 1;
    let ringe: Vec<[V; SEITEN]> = (0..=letzter)
        .map(|i| {
            let laengs = (knoten[(i + 1).min(letzter)] - knoten[i.saturating_sub(1)]).eins();
            let quer = laengs.kreuz(Y).eins();
            let hoch = laengs.kreuz(quer);
            std::array::from_fn(|k| {
                let (sn, cs) = (k as f32 * TAU / SEITEN as f32).sin_cos();
                quer * cs + hoch * sn
            })
        })
        .collect();
    for (i, paar) in ringe.windows(2).enumerate() {
        let (a, b) = (knoten[i], knoten[i + 1]);
        for k in 0..SEITEN {
            let l = (k + 1) % SEITEN;
            let [p, q, u, v] = [paar[0][l], paar[1][l], paar[1][k], paar[0][k]];
            w.gebogen(f, Balken, c, &[a + p * r, b + q * r, b + u * r, a + v * r], &[p, q, u, v], 0.);
        }
    }
    let ende = |i: usize, k: usize| knoten[i] + ringe[i][k] * r;
    w.flaeche(f, Balken, HOLZ, &[0, 1, 2, 3, 4, 5, 6, 7].map(|k| ende(letzter, k)));
    w.flaeche(f, Balken, HOLZ, &[7, 6, 5, 4, 3, 2, 1, 0].map(|k| ende(0, k)));
}
fn fuellung(w: &mut Werk, b: f32, mehr: f32, flecht: bool, gatter: bool) {
    if !w.nah {
        for r in [-1., 1.] {
            for j in [-1., 1.] {
                if gatter {
                    w.tafel(0.407, Balken, HOLZ, Y * (0.667 + 0.288 * r), X * (b / 2.), Y * (0.066 * j));
                }
            }
            // As dense from afar as it is close up, or it would shrink to two rails when one zooms out.
            if flecht && !gatter {
                for (i, t) in [1.05, 1.35, 1.2].into_iter().enumerate() {
                    w.tafel(0.612, Balken, V(0.8, 0.42, 0.19) * t, Y * (0.27 + 0.34 * i as f32), X * (b / 2.), Y * (0.17 * r));
                }
            } else if !gatter {
                for i in 0..4 {
                    w.tafel(0.617, Brett, HOLZ, V((i as f32 - 1.5) * b / 4.4, 0.6, 0.), X * (b * 0.065 * r), Y * 0.54);
                }
            }
        }
        if gatter {
            for r in [-1., 1.] {
                w.tafel(0.611, Balken, EICHE, Y * 0.634, V(b * 0.5 - 0.148, 0.273, 0.), Y * 0.072 * r);
            }
        }
        return;
    }
    for h in [0.349, 0.917] {
        w.block(0.406, Balken, HOLZ, Y * h, V(b - 0.148 + 2. * mehr, 0.104, 0.091));
    }
    if gatter {
        for r in [-1., 1.] {
            w.block(0.41, Brett, HOLZ, V(r * (b / 2. - 0.192), 0.626, 0.), V(0.129, 1.038, 0.103));
        }
        w.brett(0.611, EICHE, V(-b / 2. + 0.192, 0.347, 0.034), V(b / 2. - 0.192, 0.92, 0.034), 0.135);
        for y in [0.349, 0.917] {
            w.block(0.445, Eisen, METALL, V(-b / 2. + 0.259, y, 0.067), V(0.444, 0.076, 0.063));
        }
        w.block(0.695, Eisen, METALL, V(b / 2. - 0.144, 0.962, 0.067), V(0.281, 0.061, 0.069));
        return;
    }
    if flecht {
        // Round withies wind around upright stakes, no two of one colour.
        for i in 1..6 {
            let p = X * (b * (i as f32 / 6. - 0.5));
            let h = w.los.zw(1.13, 1.27);
            w.brett(0.52, EICHE * 1.2, p - Y * 0.1, p + Y * h, 0.05);
        }
        for j in 0..13 {
            let ton = V(0.80, 0.42, 0.19) * w.los.zw(0.62, 1.15);
            let (y, dick) = (0.13 + j as f32 * 0.077, w.los.zw(0.030, 0.040));
            let neigt = w.los.zw(-0.018, 0.018);
            let ende = [w.los.zw(0., 0.07) + mehr, w.los.zw(0., 0.07) + mehr];
            let knoten = |i: i32| {
                let aus = if i == 0 {
                    -ende[0]
                } else if i == 6 {
                    ende[1]
                } else {
                    0.
                };
                V(b * (i as f32 / 6. - 0.5) + aus, y + neigt * (i as f32 - 3.) / 3., if (i + j) % 2 == 0 { 0.052 } else { -0.052 })
            };
            rute(w, 0.612, ton, &[0, 1, 2, 3, 4, 5, 6].map(knoten), dick);
        }
    } else {
        for i in 0..8 {
            let p = X * ((i as f32 - 3.5) * b / 9.) + Z * 0.056;
            let h = w.los.zw(1.062, 1.179);
            w.block(0.617, Brett, HOLZ, p + Y * (h / 2. + 0.077), V(0.112, h - 0.154, 0.057));
            w.flaeche(0.617, Brett, HOLZ, &[p + V(-0.056, h, 0.028), p + V(0.056, h, 0.028), p + V(0., h + 0.086, 0.028)]);
        }
    }
}
/// Half the width of the hatch in the platform, and where it begins and ends towards the front.
const LUKE: (f32, f32, f32) = (0.42, 0.52, 1.4);
/// The ladder of a watchtower, `y` metres up: it comes out at the rear edge of the hatch.
fn sprosse(y: f32) -> V {
    V(0., y, 0.6 + (BODEN_OBEN - y) * 0.268)
}
const BODEN_OBEN: f32 = 6.1;
/// What is left of a level face with corners `p` where `d` holds at least `ab`.
fn beschnitten(p: &[V], d: V, ab: f32) -> Vec<V> {
    let mut v = vec![];
    for (i, &a) in p.iter().enumerate() {
        let b = p[(i + 1) % p.len()];
        let (s, t) = (a.punkt(d) - ab, b.punkt(d) - ab);
        if s >= 0. {
            v.push(a);
        }
        if s * t < 0. {
            v.push(a + (b - a) * (s / (s - t)));
        }
    }
    v
}
/// The boards up there with their hatch, its leaf laid open beside it, and the ladder that comes through it.
fn plattform(w: &mut Werk, weit: f32, stein: bool) {
    let o = X * 0.;
    if !w.nah {
        w.kranz(0.38, Brett, HOLZ, o, &[(0., 5.95), (weit, 5.95), (weit, BODEN_OBEN), (0., BODEN_OBEN)], 8);
    } else {
        let (halb, hinten, vorn) = LUKE;
        w.kranz(0.38, Brett, HOLZ, o, &[(weit, 5.95), (weit, BODEN_OBEN)], 8);
        let rund: Vec<V> = (0..8).map(|i| kreis(TAU * (i as f32 + 0.5) / 8.) * weit).collect();
        let streifen = beschnitten(&beschnitten(&rund, Z, hinten), -Z, -vorn);
        for f in [beschnitten(&rund, -Z, -hinten), beschnitten(&rund, Z, vorn), beschnitten(&streifen, X, halb), beschnitten(&streifen, -X, halb)] {
            // The boards run along the first edge: all of them the same way.
            let laengs = |v: &mut Vec<V>| {
                let n = v.len();
                let gut = |i: usize| (v[(i + 1) % n] + v[i] * -1.).eins().0.abs();
                let i = (0..n).max_by(|&a, &b| gut(a).total_cmp(&gut(b))).unwrap_or(0);
                v.rotate_left(i);
            };
            let mut oben: Vec<V> = f.iter().map(|&p| p + Y * BODEN_OBEN).collect();
            let mut unten: Vec<V> = f.iter().rev().map(|&p| p + Y * 5.95).collect();
            for v in [&mut oben, &mut unten] {
                laengs(v);
                w.flaeche(0.38, Brett, HOLZ, v);
            }
        }
        // Trimmers round the opening, they carry the joists that end there.
        let (mitte, tief) = ((hinten + vorn) * 0.5, vorn - hinten);
        for r in [-1., 1.] {
            w.block(0.37, Balken, EICHE, V(r * (halb + 0.05), 5.965, mitte), V(0.1, 0.25, tief + 0.2));
            w.block(0.37, Balken, EICHE, V(0., 5.963, mitte + r * (tief * 0.5 + 0.05)), V(1.3, 0.246, 0.1));
        }
        let blatt = V(-2. * halb - 0.07, BODEN_OBEN + 0.028, mitte);
        w.block(0.655, Brett, HOLZ * 0.86, blatt, V(2. * halb, 0.045, tief));
        for r in [-1., 1.] {
            w.block(0.656, Balken, EICHE, blatt + V(0., 0.042, r * tief * 0.3), V(2. * halb - 0.1, 0.05, 0.11));
            w.block(0.657, Eisen, METALL, V(-halb - 0.07, BODEN_OBEN + 0.055, mitte + r * tief * 0.3), V(0.2, 0.014, 0.05));
        }
        if stein {
            // Down there it is dark.
            w.tafel(0.38, Erde, V(0.012, 0.01, 0.008), V(0., 5.83, mitte), X * (halb + 0.06), Z * -(tief * 0.5 + 0.06));
        }
    }
    // As wide and with rungs as far apart as every ladder in the village: hands and feet know it.
    let ab = if stein { 5.84 } else { 0. };
    for r in [-1., 1.] {
        w.brett(0.624, HOLZ, sprosse(ab) + X * (0.27 * r), sprosse(BODEN_OBEN + 0.95) + X * (0.27 * r), 0.075);
    }
    let n = ((BODEN_OBEN + 0.8) / SPROSSEN) as i32;
    for y in (1..=n).map(|i| i as f32 * SPROSSEN).filter(|&y| y > ab) {
        if w.nah {
            w.rund(0.646, Balken, HOLZ * 0.9, sprosse(y) - X * 0.297, sprosse(y) + X * 0.297, 0.026);
        } else {
            w.brett(0.646, HOLZ * 0.9, sprosse(y) - X * 0.25, sprosse(y) + X * 0.25, 0.05);
        }
    }
}
/// The height between two rungs that are 30 centimetres apart along the ladder.
const SPROSSEN: f32 = 0.2898;
/// A lookout: a round stone foot, or four legs for the outpost in the wood, an open wooden storey and a bell-cast roof.
pub fn turm(w: &mut Werk, bau: &mut Bau, stein: bool) {
    use turm::{BLAUHOLZ, DACHROT, ROSTSTEIN, SAND, WERKSTEIN};
    let o = X * 0.;
    // Corner of the eight-sided platform.
    let weit = 2.55;
    let ecke = |i: i32| kreis(TAU * (i as f32 + 0.5) / 8.);
    if stein {
        let r = |y: f32| 2.04 * (1. - 0.012 * y.max(0.)) + 0.3 * (1. - y / 0.9).clamp(0., 1.).powi(2);
        let hoehen: &[f32] = if w.nah { &[-0.8, 0.12, 0.45, 0.9, 2.6, 4.2, 5.8] } else { &[-0.8, 0.9, 5.8] };
        let profil: Vec<_> = hoehen.iter().map(|&y| (r(y), y)).collect();
        turm::schaft(w, (0.09, 0.3), Bruchstein, SAND, &profil, if w.nah { 28 } else { 10 });
        turm::buckel_offen(w, 0.32, o, r, 0.5, 5.3, 34, 0.42);
        // A doorcase of its own, the wall is too round for one.
        w.block(0.31, Bruchstein, SAND, V(0., 1.2, 1.83), V(1.72, 4., 0.6));
        w.balken(0.33, Erde, WERKSTEIN, V(0., 3.3, 1.7), V(0., 3.2, 2.24), 0.13, 1.92);
        crate::fachwerk::steintuer(w, Z * 2.146 + Y * 0.593, 0.612, 1.7);
        bau.treppe = Some([0., 2.25, 3., 0.588]);
        for i in 0..3 {
            w.block(0.177, Erde, WERKSTEIN * (0.86 + 0.07 * i as f32), V(0., 0.098 * (i + 1) as f32 - 0.4, 2.98 - 0.265 * i as f32), V(1.776, 0.196 * (i + 1) as f32 + 0.8, 0.32));
        }
        for (a, y) in [(1.9, 2.3), (4.1, 1.7), (3.1, 3.7), (5.2, 3.6)] {
            turm::rundum(w, o, a, r(y) - 0.02, |w| burg::bogen(w, Y * y, 0.17, 0.62, false));
        }
        if w.nah {
            turm::mantel(w, (0.34, 0.34), Erde, ROSTSTEIN * 1.4, o, &[(r(4.4) - 0.02, 4.34), (r(4.4) + 0.07, 4.38), (r(4.4) + 0.07, 4.5), (r(4.4) - 0.02, 4.56)], 28);
        }
    } else {
        for r in [-1., 1.] {
            for j in [-1., 1.] {
                w.pfahl(0.273, V(1.687 * r, -0.8, 1.687 * j), 6.62, 0.242);
            }
        }
        for u in [X, -X, Z, -Z] {
            w.lokal(u.kreuz(Y) * 1.691, u, |w| {
                for r in [-1., 1.] {
                    // The ladder needs the front.
                    if u.0 == 1. {
                        w.brett(0.357, EICHE, V(r * 1.62, 4.2, 0.), V(r * 0.86, 5.72, 0.), 0.167);
                    } else {
                        w.brett(0.357, EICHE, V(-r * 1.62, 0.168, 0.05 * r), V(r * 1.62, 5.748, 0.05 * r), 0.15);
                    }
                }
                w.block(0.34, Balken, EICHE, Y * 5.72, V(3.75, 0.2, 0.26));
            });
        }
    }
    for i in 0..8 {
        let d = ecke(i);
        if w.nah || i % 2 == 0 {
            // Two of them would cross the hatch.
            let ab = if w.nah && matches!(i, 0 | 7) { 1.56 } else { 0.4 };
            w.brett(0.36, EICHE, d * ab + Y * 5.86, d * (weit + 0.13) + Y * 5.86, 0.2);
        }
        if stein && (w.nah || i % 2 == 0) {
            w.brett(0.355, EICHE, d * 1.9 + Y * 4.62, d * (weit - 0.12) + Y * 5.8, 0.18);
        }
        w.pfahl(0.39, d * (weit - 0.14) + Y * 6.08, 2.4, 0.17);
        if w.nah {
            for r in [-1., 1.] {
                let v = (ecke(i + r as i32) - d) * weit;
                w.brett(0.44, EICHE, d * (weit - 0.14) + Y * 7.86, d * (weit - 0.14) + v * 0.24 + Y * 8.42, 0.1);
            }
        }
    }
    plattform(w, weit, stein);
    let (a, b) = ((weit - 0.14) * (PI / 8.).cos(), (weit - 0.14) * (PI / 8.).sin());
    for i in 0..8 {
        turm::rundum(w, o, TAU * i as f32 / 8., a, |w| {
            let ton = if stein { BLAUHOLZ } else { HOLZ * 0.8 };
            w.block(0.64, Balken, ton, Y * 7.16, V(b * 1.96, 0.12, 0.2));
            if !w.nah {
                w.block(0.641, Brett, HOLZ, Y * 6.6 + Z * 0.03, V(b * 1.9, 1.02, 0.07));
                return;
            }
            w.block(0.641, Balken, EICHE, Y * 6.2 - Z * 0.02, V(b * 1.9, 0.1, 0.12));
            for j in 0..7 {
                let c = HOLZ * w.los.zw(0.78, 1.16);
                let x = b * 1.86 * ((j as f32 + 0.5) / 7. - 0.5);
                // The boards hang over the floor and end in points.
                let p = |x2: f32, y: f32, z: f32| V(x + x2 * b * 0.128, y, z);
                let form = [(-1., 7.1), (-1., 5.98), (0., 5.87), (1., 5.98), (1., 7.1)];
                w.flaeche(0.651, Brett, c, &form.map(|(x, y)| p(x, y, 0.1)));
                let mut hinten = form.map(|(x, y)| p(x, y, 0.06));
                hinten.reverse();
                w.flaeche(0.651, Brett, c * 0.8, &hinten);
                for k in 0..4 {
                    let ((x, y), (u, v)) = (form[k], form[k + 1]);
                    w.flaeche(0.651, Brett, c * 0.7, &[p(x, y, 0.1), p(x, y, 0.06), p(u, v, 0.06), p(u, v, 0.1)]);
                }
            }
        });
    }
    w.kranz(0.454, Balken, EICHE, o, &[(weit - 0.26, 8.4), (weit - 0.02, 8.4), (weit - 0.02, 8.56), (weit - 0.26, 8.56)], 8);
    for r in [X, Z] {
        w.brett(0.456, EICHE, r * -2.2 + Y * 8.49, r * 2.2 + Y * 8.49, 0.15);
    }
    let traufe = Y * 8.6;
    let mast = if stein {
        turm::laterne(w, bau, traufe, 3.12, 3.5, Ziegel, DACHROT)
    } else {
        turm::kegel(w, traufe, 3.12, 3.2, Schindel, GRAUHOLZ);
        traufe.1 + 3.2
    };
    let p = Y * (mast + 0.35);
    w.brett(0.952, EICHE, p, p + Y * 1.5, 0.07);
    burg::wimpel(w, p + Y * 1.42, 1.25, OXID);
    // Where the ladder begins and where it ends, and the middle of the boards for whoever looks out.
    bau.platz("fuss", sprosse(0.), PI);
    bau.platz("luke", sprosse(BODEN_OBEN), PI);
    bau.platz("wache", Y * (BODEN_OBEN + 0.003), 0.);
    lampe(w, bau, ecke(0) * (weit - 0.14) + V(0., 7.72, 0.5));
}
/// Boards let into the ground, with a low rail behind the sheaves. The floor bends with the slope, so no piece is long.
pub fn tenne(w: &mut Werk) {
    let (b, t) = (4.5f32, 3.7f32);
    if !w.nah {
        // Even from afar single boards, and high enough that no hump of the meadow looks through.
        for i in 0..7 {
            let (z, d) = ((i as f32 + 0.5) / 7. * t - t / 2., t / 14. - 0.02);
            let ton = GRAUHOLZ * w.los.zw(0.85, 1.35);
            let stoss = if i % 2 == 0 { [-1.05, 0.95] } else { [-0.3, 1.5] };
            for (l, r) in [(-b / 2., stoss[0]), (stoss[0], stoss[1]), (stoss[1], b / 2.)] {
                let ton = ton * w.los.zw(0.92, 1.08);
                w.block(0.4, Brett, ton, V((l + r) / 2., 0.0, z), V(r - l - 0.03, 0.13, 2. * d));
            }
        }
        w.brett(0.9, EICHE, V(-b / 2., 0.52, -t / 2.), V(b / 2., 0.52, -t / 2.), 0.09);
        return;
    }
    let n = 16;
    for i in 0..n {
        let z = (i as f32 + 0.5) / n as f32 * t - t / 2.;
        let ton = GRAUHOLZ * w.los.zw(0.9, 1.5);
        // Every other row is cut in another place.
        let stoss = if i % 2 == 0 { [-1.05, 0.95] } else { [-0.3, 1.5] };
        for (l, r) in [(-b / 2., stoss[0]), (stoss[0], stoss[1]), (stoss[1], b / 2.)] {
            let y = w.los.zw(-0.018, -0.012);
            let ton = ton * w.los.zw(0.92, 1.08);
            w.block(0.2 + 0.5 * i as f32 / n as f32, Brett, ton, V((l + r) / 2., y, z), V(r - l - 0.012, 0.13, t / n as f32 - 0.014));
        }
    }
    for s in [-1., 1.] {
        w.balken(0.75, Balken, EICHE, V(s * (b / 2. + 0.05), 0., -t / 2.), V(s * (b / 2. + 0.05), 0., t / 2.), 0.13, 0.12);
        w.pfahl(0.8, V(s * b / 2., -0.2, -t / 2. - 0.02), 0.94, 0.11);
    }
    w.pfahl(0.8, V(0., -0.2, -t / 2. - 0.02), 0.94, 0.1);
    for (y, d) in [(0.32, 0.07), (0.62, 0.08)] {
        w.brett(0.9, HOLZ * 0.8, V(-b / 2. - 0.12, y, -t / 2. + 0.04), V(b / 2. + 0.12, y + 0.02, -t / 2. + 0.04), d);
    }
    // Chaff and stalks that stay in the corners.
    for _ in 0..34 {
        let p = V(w.los.zw(-0.5, 0.5) * b, 0.054, w.los.zw(-0.5, 0.5) * t);
        let l = kreis(w.los.zw(0., TAU)) * w.los.zw(0.06, 0.14);
        let ton = STROH * w.los.zw(0.8, 1.15);
        w.brett(1., ton, p - l, p + l + Y * 0.006, 0.012);
    }
}
/// Straw and dung from the stable between two boards, a little higher at the back.
pub fn misthaufen(w: &mut Werk) {
    let mist = V(0.3, 0.17, 0.075);
    let n = if w.nah { 14 } else { 7 };
    w.kranz(0.4, Erde, mist, V(0.08, 0., -0.06), &[(0.86, -0.1), (0.8, 0.2), (0.62, 0.46), (0.36, 0.66), (0., 0.74)], n);
    w.kranz(0.5, Erde, mist * 1.2, V(-0.34, 0., 0.36), &[(0.5, -0.1), (0.44, 0.18), (0.24, 0.33), (0., 0.38)], n);
    if !w.nah {
        return;
    }
    for (a, e) in [(V(-0.98, 0., -0.84), V(0.98, 0., -0.84)), (V(0.96, 0., -0.86), V(0.96, 0., 0.4))] {
        for k in 0..2 {
            let ton = HOLZ * w.los.zw(0.62, 0.8);
            w.balken(0.2, Brett, ton, a + Y * (0.12 + 0.24 * k as f32), e + Y * (0.13 + 0.24 * k as f32), 0.22, 0.05);
        }
        w.pfahl(0.2, a - Y * 0.2, 0.78, 0.09);
        w.pfahl(0.2, e - Y * 0.2, 0.74, 0.09);
    }
    for j in 0..70 {
        let u = kreis(j as f32 * 2.4);
        let r = 0.1 + 0.74 * w.los.zw(0., 1.);
        let y = 0.76 - 0.86 * r * r;
        let p = V(0.08, 0., -0.06) + u * r + Y * y.max(0.02);
        let q = (kreis(w.los.zw(0., TAU)) + Y * w.los.zw(-0.25, 0.3)).eins() * w.los.zw(0.07, 0.16);
        let ton = STROH * w.los.zw(0.5, 1.);
        w.brett(1., ton, p - q, p + q, 0.016);
    }
}
