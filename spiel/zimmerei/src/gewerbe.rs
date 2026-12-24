use super::*;
use dorf::{kamin, lampe, tisch};
use land::{fass, unterstand};
use std::f32::consts::TAU;

pub fn baue(w: &mut Werk, bau: &mut Bau, art: Art) {
    match art {
        Steinbruch => bruch(w, bau),
        Stollen => stollen(w, bau),
        Backstube => backstube(w, bau),
        Schmiede => schmiede(w, bau),
        Braukeller => {
            unterstand(w, 4.832, 5.824, 2.894, Ziegel, ROT);
            w.block(0.629, Bruchstein, STEIN, V(0., 1.414, -2.61), V(4.406, 2.782, 0.28));
            for r in [-1., 1.] {
                w.block(0.633, Brett, HOLZ, V(r * 2.226, 0.987, 0.), V(0.136, 1.942, 5.298));
                fass(w, V(r * 1.107, 0.012, -1.161), 0.964, 1.93);
                fass(w, V(r * 1.738, 0.012, 1.782), 0.405, 0.892);
            }
            w.kranz(0.729, Eisen, V(0.826, 0.282, 0.059), V(-1.107, 1.934, -1.161), &[(0.869, 0.), (0.669, 0.387), (0.239, 0.673), (0.239, 3.376)], 14);
            bau.rauch.push([-1.107, 5.36, -1.161]);
            bau.platz("korn", V(-1.26, 0., 0.746), 0.);
            bau.platz("bier", V(1.256, 0., 0.693), 0.);
            lampe(w, bau, V(-2.218, 2.393, 2.886));
        }
        Karrenschuppen => {
            unterstand(w, 5.88, 5.846, 3.188, Schindel, GRAUHOLZ);
            w.block(0.633, Brett, HOLZ, V(0., 1.529, -2.732), V(5.623, 3.034, 0.144));
            for r in [-1., 1.] {
                w.block(0.647, Brett, HOLZ, V(2.708 * r, 0.821, 0.), V(0.147, 1.617, 5.367));
                rad(w, V(r * 2.103, 0.71, 2.941), 0.704);
                w.lokal(X * (r * 1.374), X, |w| {
                    for j in [-1., 1.] {
                        w.brett(0.948, EICHE, V(j * 0.694, 0.488, -2.472), V(j * 0.694, 0.488, 1.882), 0.161);
                    }
                    w.block(0.949, Brett, HOLZ, V(0., 0.208, -0.283), V(1.867, 0.415, 0.414));
                });
            }
            bau.platz("karren", V(0., 0., 1.886), 0.);
            lampe(w, bau, V(2.698, 2.536, 2.923));
        }
        _ => unreachable!(),
    }
}
pub fn rad(w: &mut Werk, p: V, r: f32) {
    let n = if w.nah { 16 } else { 8 };
    let punkt = |j| {
        let a = j as f32 * TAU / n as f32;
        X * a.cos() + Y * a.sin()
    };
    for i in 0..n {
        let a = punkt(i);
        let b = punkt(i + 1);
        if !w.nah {
            for f in [-1., 1.] {
                let (a, b) = if f > 0. { (a, b) } else { (b, a) };
                w.flaeche(0.964, Balken, EICHE, &[p + a * r * 0.784, p + a * r, p + b * r, p + b * r * 0.784]);
            }
            continue;
        }
        w.balken(0.963, Balken, HOLZ, p + a * (r * 0.92), p + b * (r * 0.92), 0.143 * r, 0.218 * r);
        w.balken(0.971, Eisen, METALL, p + a * r, p + b * r, 0.037 * r, 0.231 * r);
        if i % 2 == 0 {
            w.brett(0.957, HOLZ, p, p + a * r * 0.913, r * 0.091);
        }
    }
    if w.nah {
        w.rund(0.952, Balken, EICHE, p - Z * r * 0.213, p + Z * r * 0.212, r * 0.158);
    } else {
        for i in 0..3 {
            let d = punkt(i) * r;
            w.tafel(0.956, Balken, HOLZ, p, d, Z.kreuz(d) * 0.064);
        }
    }
}
fn bruch(w: &mut Werk, bau: &mut Bau) {
    let p = V(1.562, 0., -0.913);
    w.block(0.124, Bruchstein, STEIN, p + Y * 0.132, V(2.754, 0.264, 2.776));
    w.pfahl(0.243, p + Y * 0.264, 5.406, 0.369);
    for r in [-1., 1.] {
        for dir in [X, Z] {
            w.brett(0.376, EICHE, p + dir * r * 1.203 + Y * 0.265, p + Y * 1.661, 0.188);
        }
        w.brett(0.432, HOLZ, p + V(0., 2.55, r * 0.143), p + V(-2.876, 5.389, r * 0.143), 0.17);
    }
    let kopf = p + V(-3.854, 5.498, 0.);
    w.brett(0.384, EICHE, kopf, p + V(0.636, 5.498, 0.), 0.281);
    w.rund(0.51, Balken, HOLZ, p + Y * 2.121 - Z * 0.688, p + Y * 2.121 + Z * 0.74, 0.278);
    rad(w, p + Y * 2.121 + Z * 0.793, 1.017);
    w.brett(0.974, HOLZ, kopf + Z * 0.258, p + Y * 2.121 + Z * 0.261, 0.045);
    w.brett(0.972, HOLZ, kopf, kopf - Y * 4.366, 0.051);
    for i in 0..6 {
        let m = V(-2.462 + 1.316 * (i % 3) as f32, 0.36 + 0.706 * (i / 3) as f32, 2.783);
        w.block(0.726, Bruchstein, STEIN, m, V(1.292, 0.685, 1.162));
        if w.nah {
            for j in [-1., 1.] {
                w.block(0.743, Bruchstein, STEIN * 1.145, m + X * (0.317 * j) + Y * 0.349, V(0.581, 0.035, 0.98));
            }
        }
    }
    tisch(w, V(2.368, 0., 2.846), 2.521);
    bau.platz("stein", kopf - Y * 5.49, 0.);
    bau.platz("werkzeug", V(2.368, 0.937, 2.846), 0.);
    if w.nah {
        for j in 0..10 {
            let m = p + Y * 2.121 + Z * (j as f32 * 0.06 - 0.42);
            w.rund(0.957, Tuch, HOLZ, m, m + Z * 0.052, 0.304);
        }
        for _ in 0..26 {
            let p = V(w.los.zw(-4., -0.5), 0., w.los.zw(-3.81, -2.42));
            let r = w.los.zw(0.158, 0.408);
            w.kranz(0.164, Bruchstein, STEIN, p, &[(r, 0.), (r * 0.687, r * 0.812), (0., r)], 6);
        }
    }
    w.block(1., Eisen, METALL, kopf - Y * 4.379, V(0.119, 0.282, 0.127));
}
fn stollen(w: &mut Werk, bau: &mut Bau) {
    wehr::huegel(w, 3.434, 3.992, 3.644, -0.516);
    w.block(0.102, Erde, BODEN * 0.6, V(0., 1.537, -1.343), V(4.294, 3.074, 1.336));
    w.block(0.163, Eisen, METALL * 0.166, V(0., 1.51, -0.647), V(3.686, 2.951, 0.071));
    for i in 0..3 {
        let p = Z * (i as f32 * 0.534 - 0.541);
        for r in [-1., 1.] {
            let q = p + X * (r * 1.963);
            w.brett(0.27, EICHE, q, q + V(-0.334 * r, 3.031, 0.), 0.296);
            w.brett(0.379, HOLZ, q + V(-0.176 * r, 2.053, 0.), q + V(-1.032 * r, 2.968, 0.), 0.213);
        }
        w.block(0.347, Balken, HOLZ, p + Y * 3.097, V(4.298, 0.298, 0.326));
    }
    for j in 0..9 {
        if !w.nah && j % 2 != 0 {
            continue;
        }
        if w.nah {
            for r in [-1., 1.] {
                let p = V(r * 0.806, 0.123, j as f32 * 0.486 - 0.404);
                w.rund(0.222, Eisen, METALL, p, p + Y * 0.037, 0.043);
            }
        }
        w.block(0.19, Balken, EICHE, V(0., 0.065, j as f32 * 0.486 - 0.404), V(1.863, 0.131, 0.133));
    }
    for r in [-1., 1.] {
        w.block(0.226, Eisen, METALL, V(0.622 * r, 0.148, 1.686), V(0.102, 0.091, 4.37));
        w.pfahl(0.33, V(2.638, 0., r * 0.664), 1.566, 0.138);
        w.lokal(V(r * 0.622, 0.467, 1.946), Z, |w| {
            for j in [-1., 1.] {
                rad(w, X * (0.524 * j), 0.279);
            }
        });
    }
    w.rund(0.438, Balken, HOLZ, V(2.638, 1.329, -0.811), V(2.638, 1.329, 0.863), 0.316);
    rad(w, V(2.638, 1.329, 0.874), 0.618);
    let p = V(0., 0.993, 1.946);
    w.block(0.969, Brett, HOLZ, p, V(1.12, 0.841, 1.64));
    for j in [-1., 1.] {
        w.block(0.974, Eisen, METALL, p + Y * (j * 0.297), V(1.17, 0.098, 1.664));
    }
    w.block(0.982, Erde, METALL, p + Y * 0.418, V(1.048, 0.017, 1.476));
    bau.platz("eisen", p + Y * 0.427, 0.);
    bau.platz("kohle", V(-2.32, 0., 2.122), 0.);
    lampe(w, bau, V(-1.54, 2.314, 0.89));
}
fn backstube(w: &mut Werk, bau: &mut Bau) {
    let p = V(0., 0., -0.472);
    w.kranz(0.146, Bruchstein, STEIN, p, &[(1.944, -0.8), (1.944, 0.936), (0., 0.936)], if w.nah { 24 } else { 8 });
    w.kranz(
        0.364,
        Bruchstein,
        KALK * 0.766,
        p,
        &[(1.892, 0.93), (1.885, 1.628), (1.743, 2.136), (1.542, 2.529), (1.074, 2.924), (0.65, 3.088), (0., 3.143)],
        if w.nah { 32 } else { 8 },
    );
    let m = V(0., 0.932, 1.494);
    w.block(0.311, Bruchstein, STEIN, m - Y * 0.155 - Z * 0.16, V(2.86, 0.293, 1.174));
    w.block(0.452, Bruchstein, STEIN, m + Y * 0.471 - Z * 0.384, V(2.151, 0.964, 0.964));
    w.tafel(0.705, Eisen, METALL * 0.29, m + Y * 0.368 + Z * 0.112, X * 0.793, Y * 0.39);
    w.brett(0.547, EICHE, m + V(-1.264, -0.175, 0.428), m + V(1.264, -0.175, 0.428), 0.176);
    if !w.nah {
        w.block(0.753, Ziegel, ROT, m + Y * 0.86 + Z * 0.113, V(1.982, 0.305, 0.39));
    } else {
        for i in 0..14 {
            let punkt = |i: f32, r: f32| {
                let a = i * std::f32::consts::PI / 14.;
                m + V(r * a.cos(), r * a.sin(), 0.127)
            };
            let a = punkt(i as f32, 0.801);
            let b = punkt(i as f32 + 1., 0.801);
            w.flaeche(0.715, Eisen, METALL * 0.229, &[m + Z * 0.126, a, b]);
            w.balken(0.753, Ziegel, ROT * (1. + 0.122 * (i as f32 * 4.).sin()), punkt(i as f32, 0.953), punkt(i as f32 + 1., 0.953), 0.32, 0.393);
            if w.nah {
                for j in 0..3 {
                    let p = punkt(i as f32 + 0.271 + j as f32 * 0.217, 1.129);
                    w.brett(0.815, STROH, p, p + Y * 0.029, 0.033);
                }
            }
        }
        for j in 0..4 {
            let p = V(1.716 + j as f32 * 0.081, 0.711, 1.341 - j as f32 * 0.097);
            w.rund(0.951, Balken, HOLZ, p - Y * 0.71, p + V(0., 0.989, -0.241), 0.042);
            w.rund(0.96, Brett, HOLZ, p + V(0., 1.053, -0.263), p + V(0., 1.053, -0.214), 0.239);
        }
    }
    kamin(w, bau, V(0.456, 4.259, -1.137), 0.641);
    tisch(w, V(-0.987, 0., 2.336), 2.657);
    bau.platz("mehl", V(2.04, 0., 1.49), 0.);
    bau.platz("brot", V(-1.11, 0.934, 2.33), 0.);
    lampe(w, bau, V(1.324, 1.171, 1.502));
}
fn schmiede(w: &mut Werk, bau: &mut Bau) {
    unterstand(w, 4.92, 5.896, 3.274, Schindel, GRAUHOLZ);
    let p = V(-0.694, 0., -1.446);
    w.block(0.128, Bruchstein, STEIN, p + Y * 0.44, V(2.338, 0.876, 1.861));
    w.block(0.428, Bruchstein, STEIN, p + V(0., 1.623, -0.827), V(2.113, 1.514, 0.283));
    w.kranz(0.553, Bruchstein, STEIN, p, &[(1.42, 2.165), (1.012, 2.527), (0.636, 3.223), (0.452, 3.25)], 8);
    kamin(w, bau, p + Y * 5.914, 0.861);
    w.block(0.955, Erde, METALL, p + Y * 0.936, V(1.848, 0.166, 1.124));
    for j in -2..=2 {
        w.kranz(0.978, Glas, OXID, p + V(j as f32 * 0.284, 1., 0.), &[(0.185, 0.), (0.091, 0.157), (0., if j % 2 == 0 { 0.472 } else { 0.297 })], 5);
    }
    let q = V(0.712, 0., 1.523);
    w.rund(0.935, Balken, EICHE, q, q + Y * 0.613, 0.422);
    w.block(0.941, Eisen, METALL, q + Y * 0.792, V(0.36, 0.392, 0.273));
    w.block(0.948, Eisen, METALL, q + Y * 1.043, V(0.852, 0.173, 0.387));
    w.balken(0.956, Eisen, METALL, q + V(-0.389, 1.041, 0.), q + V(-0.772, 1.093, 0.), 0.113, 0.146);
    for r in [-1., 1.] {
        w.pfahl(0.427, V(1.547, 0., -1.25 + r * 0.39), 1.361, 0.117);
    }
    for j in 0..6 {
        let m = V(1.314, 1.023 + j as f32 * 0.071, -1.247);
        w.block(0.698, Brett, if j % 2 == 0 { HOLZ } else { EICHE }, m, V(1.364 - j as f32 * 0.055, 0.068, 0.785));
    }
    bau.lichter.push((p + Y * 1.531).ort());
    bau.platz("eisen", q + Y * 1.129, 0.);
    bau.platz("kohle", V(1.622, 0., 0.177), 0.);
    bau.platz("werkzeug", V(-1.34, 0., 1.942), 0.);
    w.brett(1., HOLZ, q + Y * 1.179, q + V(0.44, 1.179, 0.17), 0.066);
}
