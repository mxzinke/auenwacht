use super::*;
use std::f32::consts::PI;

pub fn baue(w: &mut Werk, bau: &mut Bau, art: Art) {
    match art {
        Vorposten => {
            land::turm(w, bau, false);
            for r in [-1., 1.] {
                let p = X * (0.512 * r);
                w.brett(0.624, HOLZ, p + Z * 2.39, p + V(0., 6.121, 1.539), 0.103);
            }
            for i in 1..=16 {
                if w.nah || i % 2 == 0 {
                    let t = i as f32 / 17.;
                    w.block(0.646, Balken, HOLZ, V(0., 6.121 * t, 2.39 - 0.851 * t), V(1.052, 0.071, 0.13));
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
// A turf bank follows the vault at the portal and flattens towards the rear.
fn boeschung(w: &mut Werk) {
    let n = if w.nah { 20 } else { 6 };
    let m = if w.nah { 15 } else { 5 };
    let punkt = |i: i32, j: i32| {
        let u = i as f32 * 2. / n as f32 - 1.;
        let v = j as f32 / m as f32;
        let x = u * (2.43 + 0.065 * (7. * v + u).sin()) - 0.22 * (1. - v) * (1. - u.abs());
        let z = -2.296 + 4.12 * v + 0.126 * (u * 6. + v * 3.).cos();
        let k = (v * 1.17).min(1.);
        let y = (3.08 - 0.77 * u.abs().powi(2)) * (1. - u.abs().powf(2.55)) * k * k * (3. - 2. * k);
        V(x, y - 0.112 + (6. * u + 8. * v).sin() * 0.105 + 0.043 * (u * 23. - v * 13.).cos(), z)
    };
    for j in 0..m {
        for i in 0..n {
            let a = punkt(i, j);
            let b = punkt(i, j + 1);
            let c = punkt(i + 1, j + 1);
            let d = punkt(i + 1, j);
            let t = (0.5 + 0.32 * (2.36 * a.0 + a.2).sin() + 0.18 * (6. * a.2 - a.0).cos()).clamp(0., 1.);
            let farbe = V(0.468, 0.574, 0.102) + V(0.321, 0.49, 0.038) * t;
            for e in [[a, b, c], [a, c, d]] {
                w.flaeche(0.594 + j as f32 * 0.109 / m as f32, Erde, farbe, &e);
            }
            if w.nah && w.los.zw(0., 1.) < 0.086 + 0.176 * t {
                // Sample the actual triangles, including the steep sides.
                let (u, v) = (w.los.zw(0., 1.), w.los.zw(0., 1.));
                let p = if u < v { a + (b - a) * (v - u) + (c - a) * u } else { a + (d - a) * (u - v) + (c - a) * v };
                if p.1 > 0.041 && p.2 < 1.646 {
                    let h = w.los.zw(0.083, 0.196);
                    platz::gras(w, p - Y * 0.022, h);
                }
            }
        }
    }
}
fn mauer(w: &mut Werk, bau: &mut Bau) {
    for j in 0..4 {
        let p = V(0., -0.341 + j as f32 * 0.916, 0.);
        w.block(0.07 + 0.112 * j as f32, Bruchstein, STEIN, p, V(4., 0.918, 1.161));
    }
    w.block(0.553, Brett, HOLZ, Y * 2.921, V(4., 0.124, 1.2));
    w.block(0.637, Bruchstein, STEIN, V(0., 3.151, 0.394), V(4., 0.382, 0.411));
    for j in 0..4 {
        let p = V(j as f32 - 1.5, 3.682, 0.397);
        w.block(0.771, Bruchstein, STEIN, p, V(0.58, 0.721, 0.396));
        if w.nah {
            w.block(0.815, Bruchstein, KALK * 0.674, p + Y * 0.358, V(0.632, 0.116, 0.405));
        }
    }
    if w.nah {
        for r in [-1., 1.] {
            for j in 0..8 {
                let p = V(j as f32 * 0.5 - 1.75, 0., r * 0.574);
                for i in 0..4 {
                    w.block(
                        0.12 + i as f32 * 0.17,
                        Bruchstein,
                        STEIN * (0.947 + 0.087 * (i as f32 * 2.79 + j as f32).sin()),
                        p + Y * (0.304 + i as f32 * 0.727),
                        V(0.49, 0.719, 0.049),
                    );
                }
            }
        }
    }
    w.block(1., Bruchstein, KALK * 0.545, V(0., 3.327, 0.397), V(4., 0.097, 0.406));
    bau.platz("wehrgang", V(0., 2.986, -0.213), 0.);
}
fn tor(w: &mut Werk, bau: &mut Bau) {
    for r in [-1., 1.] {
        let p = X * (r * 1.941);
        w.block(0.141, Bruchstein, STEIN, p + Y * 1.319, V(1.116, 4.238, 2.382));
        w.block(0.172, Bruchstein, STEIN * 1.145, p + Y * 0.285, V(1.119, 0.57, 2.399));
        w.block(0.366, Bruchstein, STEIN, p + Y * 4.477, V(1.117, 2.081, 2.382));
        w.block(0.433, Balken, EICHE, p + Y * 5.49, V(1.964, 0.14, 2.131));
        w.haube(p + Y * 5.49, 1.344, 1.248, Schindel, SCHIEFER, 4);
        for s in [-1., 1.] {
            let q = p + Z * (1.134 * s);
            if !w.nah {
                continue;
            }
            w.block(0.732, Eisen, METALL, q + Y * 4.497, V(0.272, 0.846, 0.164));
            for i in 0..6 {
                let m = q + Y * (i as f32 * 0.646 + 0.788);
                w.block(0.517, Bruchstein, STEIN * 1.096, m, V(1.121, 0.164, 0.126));
            }
            if w.nah {
                for y in [4.032, 4.969] {
                    w.block(0.716, Bruchstein, KALK * 0.664, q + Y * y, V(0.569, 0.123, 0.252));
                }
            }
        }
        let fluegel = X * (r * 1.291) + Y * 1.441;
        w.block(0.94, Brett, HOLZ, fluegel, V(0.153, 2.867, 1.447));
        if w.nah {
            for y in [-1., 0., 1.] {
                w.block(0.959, Eisen, METALL, fluegel + Y * y, V(0.196, 0.094, 1.484));
            }
        }
    }
    for j in 0..16 {
        let punkt = |j: i32| {
            let a = j as f32 * PI / 16.;
            V(a.cos() * 1.406, 2.938 + a.sin() * 1.17, 0.)
        };
        let a = punkt(j);
        let b = punkt(j + 1);
        if w.nah {
            w.balken(0.412, Bruchstein, STEIN * 1.146, a, b, 0.38, 2.397);
            for r in [-1., 1.] {
                let d = Z * (r * 1.118);
                let mut q = [a + d, V(a.0, 4.484, d.2), V(b.0, 4.484, d.2), b + d];
                if r < 0. {
                    q.reverse();
                }
                w.flaeche(0.418, Bruchstein, STEIN, &q);
            }
        } else if j % 4 == 0 {
            w.balken(0.412, Bruchstein, STEIN, a, punkt(j + 4), 0.592, 2.33);
        }
    }
    w.block(0.492, Balken, EICHE, Y * 4.551, V(3.163, 0.313, 2.352));
    for j in -1..=1 {
        w.block(0.818, Bruchstein, STEIN, V(j as f32 * 0.954, 4.984, 0.971), V(0.56, 0.622, 0.427));
    }
    dorf::lampe(w, bau, V(-1.936, 2.56, 1.457));
    bau.platz("tor", Z * 1.341, 0.);
}
