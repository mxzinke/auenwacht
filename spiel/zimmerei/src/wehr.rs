use super::*;
use std::f32::consts::PI;
use turm::{BLAUHOLZ, DACHROT, SAND, WERKSTEIN, quader, steinton};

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
        Mauer => mauer(w, bau),
        Tor => tor(w, bau),
        Keller => {
            boeschung(w);
            let p = Z * 1.96;
            w.block(0.113, Bruchstein, STEIN, p + V(0., 0.302, -0.326), V(3.541, 2.204, 0.668));
            if w.nah {
                for r in [-1., 1.] {
                    for j in 0..5 {
                        let y = j as f32 * 0.253;
                        let v = V(r * (1.944 - y * 0.27), y, 1.687 - y * 0.087);
                        w.block(0.126 + 0.036 * j as f32, Bruchstein, STEIN * (0.945 + 0.125 * r), v, V(0.658, 0.266, 0.784));
                    }
                }
                for j in 0..18 {
                    let a = PI * j as f32 / 18.;
                    let b = a + PI / 18.;
                    let punkt = |t: f32| p + V(t.cos() * 1.359, 1.42 + t.sin() * 1.359, 0.);
                    let u = punkt(a);
                    let v = punkt(b);
                    w.balken(0.453, Bruchstein, STEIN * (1. + 0.19 * (a * 22.).cos()), u, v, 0.452, 0.375);
                    w.flaeche(0.451, Bruchstein, STEIN, &[p + Y * 1.42, u, v]);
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
    let (n, m) = if w.nah { (26, 20) } else { (10, 8) };
    let ort = |u: f32, v: f32| {
        let breit = 2.42 + 0.34 * (v * PI).sin();
        let x = u * breit + 0.07 * (7. * v + 2. * u).sin();
        let z = -2.45 + 4.27 * v + 0.1 * (u * 5. + v * 3.).cos();
        let k = (v * 1.2).min(1.);
        let rund = 1. - u.abs().powf(2.3);
        let y = 3. * rund * k * k * (3. - 2. * k) - 0.26 * (1. - rund) - 0.26 * (1. - k);
        V(x, y + 0.055 * (4.4 * u + 6. * v).sin() * rund, z)
    };
    // Where it is steep one sees earth, the crown is bleached by the sun.
    let farbe = |p: V, steil: f32| {
        let t = (0.5 + 0.3 * (1.9 * p.0 + p.2).sin() + 0.2 * (4.7 * p.2 - p.0).cos()).clamp(0., 1.);
        let gras = V(0.215, 0.322, 0.068) + V(0.1, 0.1, 0.02) * t;
        let k = ((steil - 0.62) * 1.6).clamp(0., 0.42);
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
            let (u, v) = ((k[0].0 + k[2].0) / 2., (k[0].1 + k[2].1) / 2.);
            let ton = farbe(ort(u, v), 1. - normale(u, v).1);
            let f = 0.594 + j as f32 * 0.109 / m as f32;
            w.gebogen(f, Erde, ton, &[a, b, c], &[na, nb, nc], 0.);
            w.gebogen(f, Erde, ton, &[a, c, d], &[na, nc, nd], 0.);
            if !w.nah {
                continue;
            }
            for _ in 0..3 {
                let (u, v) = (w.los.zw(0., 1.), w.los.zw(0., 1.));
                let p = if u < v { a + (b - a) * (v - u) + (c - a) * u } else { a + (d - a) * (u - v) + (c - a) * v };
                let dicht = 0.42 + 0.3 * (p.0 * 2.7 + p.2 * 1.9).sin();
                if p.1 > 0.03 && p.2 < 1.62 && w.los.zw(0., 1.) < dicht {
                    let h = w.los.zw(0.1, 0.24 - 0.1 * (p.1 / 2.9).clamp(0., 1.));
                    platz::gras(w, p - Y * 0.03, h);
                }
            }
        }
    }
    // Stones that rolled down and stayed at the foot.
    for (x, z, r) in [(-2.55, 0.9, 0.2), (2.62, 0.35, 0.16), (-2.35, -0.6, 0.13), (2.3, -1.5, 0.18)] {
        platz::stein(w, V(x, -0.05, z), r, r * 1.2);
    }
}
/// Level of the walk on the free-standing wall.
const GANG: f32 = 2.983;

/// Four metres of town wall, its outside at +z. Some of them carry a roofed hoarding.
fn mauer(w: &mut Werk, bau: &mut Bau) {
    let dach = w.los.zw(0., 1.) < 0.34;
    let halb = 0.58;
    w.block(0.07, Bruchstein, SAND * 0.95, -Y * 0.2, V(4., 1.2, 1.42));
    for s in [-1., 1.] {
        // The foot slopes back to the wall.
        let (u, o) = (V(0., 0.4, s * 0.71), V(0., 0.62, s * halb));
        w.flaeche(0.08, Erde, WERKSTEIN * 0.9, &[u - X * (2. * s), u + X * (2. * s), o + X * (2. * s), o - X * (2. * s)]);
    }
    for (j, (u, o)) in [(0.1, 1.), (1., 1.9), (1.9, 2.72)].into_iter().enumerate() {
        w.block(0.12 + 0.1 * j as f32, Bruchstein, SAND, Y * ((u + o) * 0.5), V(4., o - u, halb * 2.));
    }
    for s in [1., -1.] {
        w.lokal(Z * (s * halb), X * s, |w| {
            if !w.nah {
                return;
            }
            for i in 0..18 {
                let (x, y) = (((i as f32 * 0.618).fract() - 0.5) * 3.3, 0.75 + (i as f32 * 0.381).fract() * 1.55);
                let c = steinton(w);
                let (b, h) = (w.los.zw(0.32, 0.56), w.los.zw(0.2, 0.31));
                quader(w, 0.33, c, V(x, y, 0.), b, h, 0.026);
            }
        });
    }
    burg::strebe(w, 0.34, 0., halb - 0.01, 2.36);
    // Round arches on corbels carry the breastwork, half ones at both ends.
    let vor = halb + 0.16;
    if w.nah {
        for i in 0..=8 {
            let m = V(-2. + i as f32 * 0.5, 0., halb);
            if i < 8 {
                let c = steinton(w);
                w.block(0.35, Erde, c, m + V(0.25, 2.4, 0.07), V(0.15, 0.22, 0.2));
                w.tafel(0.36, Bruchstein, SAND, m + V(0.25, 2.62, 0.163), X * 0.081, Y * 0.12);
            }
            for j in if i == 0 { 0..2 } else if i == 8 { 2..4 } else { 0..4 } {
                let p = |j: i32| {
                    let (s, c) = (PI * j as f32 / 4.).sin_cos();
                    m + V(if j == 2 { 0. } else { c * 0.17 }, 2.5 + s * 0.17, 0.16)
                };
                let (u, o) = (p(j), p(j + 1));
                w.flaeche(0.36, Bruchstein, SAND, &[u, V(u.0, 2.74, vor), V(o.0, 2.74, vor), o]);
                w.flaeche(0.36, Bruchstein, SAND * 0.5, &[u, o, o - Z * 0.17, u - Z * 0.17]);
            }
        }
    }
    let unten = if w.nah { 2.74 } else { 2.62 };
    let vorn = vor - if w.nah { 0. } else { 0.04 };
    w.block(0.4, Bruchstein, SAND, V(0., (unten + 3.32) * 0.5, (vorn + 0.24) * 0.5), V(4., 3.32 - unten, vorn - 0.24));
    w.block(0.39, Bruchstein, SAND, V(0., 2.8, -0.17), V(4., 0.24, 0.82));
    // The walk of planks reaches out over the inside.
    let rand = -1.12;
    let n = if w.nah { 16 } else { 1 };
    for i in 0..n {
        let b = 4. / n as f32;
        let c = HOLZ * w.los.zw(0.72, 1.05);
        w.block(0.553, Brett, c, V(-2. + b * (i as f32 + 0.5), 2.92, (rand + 0.24) * 0.5), V(b - if w.nah { 0.012 } else { 0. }, 0.126, 0.24 - rand));
    }
    for x in [-1.5f32, -0.5, 0.5, 1.5] {
        if w.nah || (dach && x.abs() > 1.) {
            w.brett(0.43, EICHE, V(x, 2.79, -0.3), V(x, 2.79, rand + 0.04), 0.13);
            w.brett(0.425, EICHE, V(x, 1.95, -halb + 0.04), V(x, 2.76, rand + 0.12), 0.12);
        }
        if w.nah || x.abs() > 1. {
            w.pfahl(if dach { 0.44 } else { 0.6 }, V(x, 2.8, rand + 0.07), if dach { 2.14 } else { 1.12 }, 0.1);
        }
    }
    for y in [3.5, 3.88] {
        if w.nah || y > 3.6 {
            w.block(0.61, Balken, HOLZ * 0.8, V(0., y, rand + 0.07), V(4., 0.09, 0.08));
        }
    }
    for j in 0..4 {
        let x = j as f32 - 1.5;
        w.block(0.771, Bruchstein, SAND, V(x, 3.6, 0.49), V(0.56, 0.6, 0.46));
        let c = if w.nah { steinton(w) } else { WERKSTEIN };
        w.block(1., Erde, c, V(x, 3.95, 0.49), V(0.68, 0.12, 0.6));
        if w.nah {
            w.block(0.97, Erde, WERKSTEIN * 0.9, V(x + 0.5 - if j == 3 { 0.11 } else { 0. }, 3.35, 0.49), V(if j == 3 { 0.2 } else { 0.42 }, 0.07, 0.56));
            if j == 0 {
                w.block(0.97, Erde, WERKSTEIN * 0.9, V(-1.89, 3.35, 0.49), V(0.2, 0.07, 0.56));
            }
        }
    }
    if dach {
        hurde(w, rand + 0.07);
    }
    bau.platz("wehrgang", V(0., GANG + 0.003, -0.213), 0.);
}

/// Posts on the merlons, shutters between them and a tiled roof over the walk.
fn hurde(w: &mut Werk, hinten: f32) {
    let (vorn, h) = (0.52, 4.94);
    for x in [-1.5f32, -0.5, 0.5, 1.5] {
        if !w.nah && x.abs() < 1. {
            continue;
        }
        w.pfahl(0.44, V(x, 3.3, vorn), h - 3.3, 0.12);
        w.brett(0.452, EICHE, V(x, h - 0.06, vorn), V(x, h - 0.06, hinten), 0.12);
    }
    for z in [vorn, hinten] {
        w.block(0.45, Balken, EICHE, V(0., h - 0.06, z), V(3.2, 0.14, 0.13));
    }
    for x in if w.nah { &[-1., 0., 1.][..] } else { &[0.] } {
        let (x, b) = (*x, if w.nah { 0.44 } else { 1.44 });
        w.block(0.93, Balken, BLAUHOLZ, V(x, h - 0.22, vorn + 0.02), V(b * 2., 0.07, 0.07));
        w.kasten(0.94, Brett, BLAUHOLZ, V(x, h - 0.42, vorn + 0.24), X * (b - 0.02), V(0., -0.2, 0.2), V(0., 0.017, 0.017));
    }
    let (m, b) = ((vorn + hinten) * 0.5, vorn - hinten + 0.24);
    w.lokal(V(0., h, m), Z, |w| {
        for z in [-1.5, 1.5] {
            w.pfahl(0.46, V(0., -0.1, z), b * 0.45, 0.12);
        }
        dach::dach(w, b, 2.85, 0., 0.92, Ziegel, ROT);
        for s in [-1., 1.] {
            // Boarded gables.
            let p = [V(-b * 0.5, 0.02, s * 1.42), V(b * 0.5, 0.02, s * 1.42), V(0., b * 0.46 + 0.02, s * 1.42)];
            for r in [1., -1.] {
                let f = p.map(|p| p + Z * (r * 0.02));
                w.flaeche(0.65, Brett, HOLZ * if r == s { 1. } else { 0.6 }, &if r > 0. { f } else { [f[1], f[0], f[2]] });
            }
            for i in if w.nah { -3..=3 } else { 0..=-1 } {
                let x = i as f32 * b / 7.;
                let hoch = (b * 0.5 - x.abs()) * 0.92;
                w.block(0.652, Balken, HOLZ * 0.7, V(x, hoch * 0.5, s * 1.45), V(0.05, hoch, 0.03));
            }
        }
    });
}

/// A gatehouse with a round turret on either side.
fn tor(w: &mut Werk, bau: &mut Bau) {
    let (r, kampf, decke) = (1.4, 2.75, 4.85);
    burg::torbogen(w, 0.3, r, kampf, 2.3, decke, -1.05, 0.72);
    burg::fallgitter(w, 0.43, r - 0.02, kampf, 2.68, 0.46);
    w.block(0.31, Erde, WERKSTEIN, V(0., decke + 0.05, -0.165), V(4.4, 0.14, 2.06));
    for s in [-1., 1.] {
        w.tafel(0.3, Bruchstein, SAND, V(s * 2.3, 2.025, -0.6), Z * (-0.5 * s), Y * 2.824);
        w.lokal(V(s * 2.3, 0., 0.33), X, |w| {
            let r = |y: f32| 0.98 * (1. - 0.022 * y.max(0.)) + 0.14 * (1. - y / 0.8).clamp(0., 1.).powi(2);
            let h = 6.15;
            let n = if w.nah { 18 } else { 8 };
            let hoehen = if w.nah { vec![-0.8, 0.12, 0.4, 0.8, 2.6, 4.4, h] } else { vec![-0.8, 0.8, h] };
            let profil: Vec<_> = hoehen.iter().map(|&y| (r(y), y)).collect();
            turm::schaft(w, (0.1, 0.36), Bruchstein, SAND, &profil, n);
            turm::buckel(w, 0.37, X * 0., r, 0.6, 5.6, 15);
            w.kranz(0.39, Erde, WERKSTEIN, X * 0., &[(r(h) - 0.02, h - 0.34), (r(h) + 0.1, h - 0.26), (r(h) + 0.13, h - 0.06), (r(h) - 0.1, h)], n);
            w.kranz(0.505, Balken, EICHE, X * 0., &[(r(h) + 0.05, h - 0.05), (r(h) + 0.05, h)], n);
            for y in [2., 4.75] {
                turm::rundum(w, X * 0., s * 0.7, r(y) - 0.01, |w| burg::bogen(w, Y * y, 0.13, 0.6, false));
            }
            turm::kegel(w, Y * h, 1.1, 2.7, Ziegel, DACHROT);
            let p = Y * (h + 3.);
            w.pfahl(0.963, p, 1.2, 0.06);
            burg::wimpel(w, p + Y * 1.15, 1.1, if s < 0. { OXID } else { BLAU });
        });
        // The leaves stand open against the passage.
        let fluegel = X * (s * 1.3) + V(0., 1.441, -0.2);
        w.block(0.94, Brett, HOLZ, fluegel, V(0.153, 2.4, 1.32));
        if w.nah {
            for y in [-0.85, 0., 0.85] {
                w.block(0.959, Eisen, METALL, fluegel + Y * y, V(0.196, 0.094, 1.36));
            }
        }
    }
    burg::torstube(w, V(0., decke + 0.1, -0.165), 2.75, 1.62, 2.1);
    dorf::lampe(w, bau, V(-1.936, 2.56, 1.66));
    bau.platz("tor", Z * 1.341, 0.);
}
