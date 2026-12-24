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
