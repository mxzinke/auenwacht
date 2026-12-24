use super::*;
use std::f32::consts::{PI, TAU};

fn leinen(w: &mut Werk, f: f32, c: V, a: V, b: V, d: V) {
    w.flaeche(f, Tuch, c, &[a, b, d]);
    w.flaeche(f, Tuch, c * 0.68, &[d, b, a]);
}

pub fn zelt(w: &mut Werk, art: usize) {
    let c = [LEINEN * 0.66, V(0.73, 0.372, 0.192), V(0.471, 0.592, 0.272)][art];
    let h = [2.19, 2.025, 2.31][art];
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
    // Cloth sags between ridge and stakes. Patches follow the same grid.
    for r in [-1., 1.] {
        let bahn = |w: &mut Werk, f, c, a, b, d| if r < 0. { leinen(w, f, c, a, b, d) } else { leinen(w, f, c, d, b, a) };
        let punkt =
            |u: f32, v: f32| V(r * (1.17 * u - 0.064 * (u * PI).sin().powi(2) * (v * PI).sin()), h - (h - 0.087) * u - 0.053 * (v * 3. * PI).sin().abs() * u, 2.946 * v - 1.473);
        let n = if w.nah { 9 } else { 1 };
        for i in 0..n {
            for j in 0..n {
                let p = |i: i32, j: i32| punkt(i as f32 / n as f32, j as f32 / n as f32);
                let (a, b, d, e) = (p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1));
                let flicken = (i == 3 + art as i32 && (2..4).contains(&j)) || (i == 6 && j == 7) || (r < 0. && i == 2 && j == 5);
                let farbe = if flicken { c * 0.53 } else { c * (0.952 + 0.048 * (j as f32 * 4.58).sin()) };
                bahn(w, 0.56, farbe, a, b, d);
                bahn(w, 0.56, farbe, a, d, e);
                if w.nah && (i == 8 || j == 0 || j == 8 || flicken) {
                    let k = if i == 8 {
                        b
                    } else if j == 8 {
                        d
                    } else {
                        a
                    };
                    let l = if i == 8 {
                        d
                    } else if j == 8 {
                        e
                    } else {
                        b
                    };
                    w.balken(0.68, Tuch, c * 0.58, k, l, 0.022, 0.022);
                }
            }
        }
        let a = punkt(0., 1.);
        let b = punkt(1., 1.);
        let d = V(r * 0.732, 0.063, 1.485);
        let e = V(r * 0.038, h * 0.759, 1.497);
        bahn(w, 0.62, c * 0.81, a, b, e);
        bahn(w, 0.62, c * 0.74, b, d, e);
        bahn(w, 0.62, c * 0.81, a, e, V(0., h * 0.759, 1.497));
        if w.nah {
            w.balken(0.66, Tuch, OXID * 0.84, d, e, 0.041, 0.026);
            for j in 0..4 {
                let q = punkt(1., j as f32 / 3.);
                let stake = q + X * (r * 0.073);
                w.brett(0.32, HOLZ, stake - Y * 0.157, stake + Y * 0.156 + X * (r * 0.026), 0.056);
                w.brett(0.72, STROH, q, stake + Y * 0.083, 0.029);
            }
        }
    }
    leinen(w, 0.61, c * 0.82, V(0., h, -1.473), V(-1.17, 0.087, -1.473), V(1.17, 0.087, -1.473));
    w.tafel(0.33, Tuch, ROT, Y * 0.026, X * 1.11, -Z * 1.45);
    if w.nah {
        for r in [-1., 1.] {
            w.rund(0.88, Tuch, GRAUHOLZ, V(-0.406, 0.169, r * 0.481), V(0.406, 0.169, r * 0.481), 0.148);
        }
    }
}

pub fn feuer(w: &mut Werk, bau: &mut Bau) {
    bau.lichter.push([0., 0.407, 0.]);
    bau.rauch.push([0., 0.893, 0.]);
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
            w.rund(0.271, Balken, GRAUHOLZ, p * 0.469 + Y * 0.123, p * 0.067 + Y * 0.244, 0.074);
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
    let glut = V(2.98, 0.492, 0.026);
    w.kranz(0.94, Erde, glut, null, &[(0.326, 0.066), (0.236, 0.241), (0., 0.402)], n);
    if w.nah {
        for i in 0..9 {
            let p = kreis(i as f32 * TAU / 9.) * 0.233;
            let h = w.los.zw(0.277, 0.527);
            w.kranz(0.94, Erde, if i % 2 == 0 { glut } else { V(2.98, 1.46, 0.111) }, p, &[(0.083, 0.115), (0.067, 0.232), (0., h)], 5);
        }
    }
}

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
    for j in 0..3 {
        let p = V(j as f32 * 0.429 - 0.836, 0., 0.399 + 0.066 * (j as f32 * 2.7).sin());
        let h = w.los.zw(0.542, 0.766);
        let c = if j == 1 { STROH } else { LEINEN * 0.71 };
        if w.nah {
            w.kranz(0.56, Tuch, c, p, &[(0.146, 0.), (0.228, 0.16), (0.216, h * 0.67), (0.057, h), (0.105, h + 0.09), (0., h + 0.039)], 9);
            w.kranz(0.61, Tuch, GRAUHOLZ, p, &[(0.083, h - 0.04), (0.069, h + 0.032)], 9);
        } else {
            w.kranz(0.56, Tuch, c, p, &[(0.196, 0.), (0.219, h * 0.56), (0., h + 0.087)], 5);
        }
    }
    let schnitt = [(-1.018, 0.521), (-0.842, 1.069), (-0.785, 1.403), (0.372, 1.395), (0.468, 0.956), (0.654, 0.62)];
    let n = if w.nah { 8 } else { 1 };
    for (j, paar) in schnitt.windows(2).enumerate() {
        let punkt = |(x, y): (f32, f32), i: i32| {
            let t = i as f32 / n as f32;
            V(x - 0.045 * t, y + 0.014 * (t * 19. + x * 3.).sin(), -0.727 + t * (0.847 + 0.094 * (x * 5.).sin()))
        };
        for i in 0..n {
            let [a, b, d, e] = [punkt(paar[0], i), punkt(paar[1], i), punkt(paar[1], i + 1), punkt(paar[0], i + 1)];
            let c = if i == 1 && j != 0 { STROH } else { BLAU * 0.752 };
            leinen(w, 0.973, c, a, d, b);
            leinen(w, 0.973, c, a, e, d);
        }
    }
}
