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
                land::schalung(w, X * (r * 2.226), -Z * r, 5.298, 1.942);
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
            land::schalung(w, -Z * 2.732, -X, 5.623, 3.034);
            for r in [-1., 1.] {
                land::schalung(w, X * (r * 2.708), -Z * r, 5.367, 1.617);
                rad(w, V(r * 2.103, 0.71, 2.941), 0.704);
                w.lokal(X * (r * 1.374), X, |w| {
                    for j in [-1., 1.] {
                        w.brett(0.948, EICHE, V(j * 0.694, 0.488, -2.472), V(j * 0.694, 0.488, 1.882), 0.161);
                    }
                    for z in [-1.987, 1.467] {
                        w.block(0.941, Brett, HOLZ, V(0., 0.208, z), V(1.867, 0.415, 0.253));
                    }
                });
            }
            bau.platz("karren", V(0., 0., 1.886), 0.);
            lampe(w, bau, V(2.698, 2.536, 2.923));
        }
        _ => unreachable!(),
    }
}
pub fn rad(w: &mut Werk, p: V, r: f32) {
    wagenrad(w, p, r, 0.963);
}

pub fn wagenrad(w: &mut Werk, p: V, r: f32, zeit: f32) {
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
                w.flaeche(zeit, Balken, EICHE, &[p + a * r * 0.784, p + a * r, p + b * r, p + b * r * 0.784]);
            }
            continue;
        }
        w.balken(zeit, Balken, HOLZ, p + a * (r * 0.92), p + b * (r * 0.92), 0.143 * r, 0.218 * r);
        w.balken(zeit, Eisen, METALL, p + a * r, p + b * r, 0.037 * r, 0.231 * r);
        if i % 2 == 0 {
            w.brett(zeit, HOLZ, p, p + a * r * 0.913, r * 0.091);
        }
    }
    if w.nah {
        w.rund(zeit, Balken, EICHE, p - Z * r * 0.213, p + Z * r * 0.212, r * 0.158);
    } else {
        for i in 0..3 {
            let d = punkt(i) * r;
            w.tafel(zeit, Balken, HOLZ, p, d, Z.kreuz(d) * 0.064);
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
    // Tilted rock faces frame a recessed timber portal.
    for (x, z, b, t, h) in [
        (-1.84, -2.61, 1.58, 1.29, 3.98),
        (0.31, -2.271, 1.925, 1.42, 4.417),
        (1.852, -2.344, 1.536, 1.557, 3.492),
        (-2.409, -0.673, 1.044, 1.56, 3.231),
        (2.368, -0.829, 1.051, 1.396, 2.658),
        (-2.811, 0.661, 0.663, 0.931, 1.832),
        (-0.647, -1.132, 1.814, 0.501, 3.616),
    ] {
        let p = V(x, 0., z);
        let punkt = |j: i32, k: i32| {
            let a = (j % 7) as f32 * TAU / 7. + x;
            let r = [1., 0.872, 0.649][k as usize] * (0.942 + 0.053 * (a * 3. + z).sin());
            p + V(b * r * a.sin() + k as f32 * 0.088, [-0.38, h * 0.68, h][k as usize] + 0.237 * (3. * a + z).cos(), t * r * a.cos() - k as f32 * 0.084)
        };
        for j in 0..7 {
            let c = V(0.697, 0.668, 0.637) * (0.941 + 0.187 * (x + j as f32 * 2.1).cos());
            for k in 0..2 {
                let a = punkt(j, k);
                let b = punkt(j + 1, k);
                let d = punkt(j, k + 1);
                let e = punkt(j + 1, k + 1);
                w.flaeche(0.063, Putz, c, &[a, b, d]);
                w.flaeche(0.063, Putz, c * 1.058, &[b, e, d]);
            }
            w.flaeche(0.063, Putz, c * 1.134, &[punkt(j, 2), punkt(j + 1, 2), p + Y * h]);
        }
    }
    if w.nah {
        for j in 0..42 {
            let p = V(w.los.zw(2.258, 3.179) * if j % 2 == 0 { 1. } else { -1. }, 0., w.los.zw(0.667, 3.672));
            let r = w.los.zw(0.079, 0.332);
            w.kranz(0.073, Putz, STEIN * 0.56, p, &[(r, -0.043), (r * 0.718, r * 0.68), (0., r)], 5);
        }
    }
    w.block(0.102, Erde, BODEN * 0.6, V(0., 1.537, -1.343), V(4.294, 3.074, 1.336));
    w.block(0.163, Eisen, METALL * 0.166, V(0., 1.51, -0.647), V(3.686, 2.951, 0.071));
    for r in [-1., 1.] {
        w.block(0.416, Brett, EICHE, V(1.99 * r, 1.465, -0.023), V(0.112, 2.93, 1.19));
        w.block(0.432, Balken, EICHE, V(1.857 * r, 3.081, -0.204), V(0.178, 0.277, 1.964));
    }
    w.block(0.426, Brett, EICHE, V(0., 3.282, -0.463), V(4.024, 0.142, 2.427));
    for i in 0..3 {
        if !w.nah && i != 2 {
            continue;
        }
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
        w.block(0.212, Brett, HOLZ, V(0.622 * r, 0.154, 1.686), V(0.271, 0.064, 4.37));
        w.block(0.226, Eisen, METALL, V(0.622 * r, 0.194, 1.686), V(0.102, 0.019, 4.37));
        w.pfahl(0.33, V(2.638, 0., r * 0.664), 1.566, 0.138);
        w.lokal(V(r * 0.622, 0.477, 1.946), Z, |w| {
            for j in [-1., 1.] {
                rad(w, X * (0.524 * j), 0.279);
            }
        });
    }
    w.rund(0.438, Balken, HOLZ, V(2.638, 1.329, -0.811), V(2.638, 1.329, 0.863), 0.316);
    w.dreh(bau, V(2.638, 1.329, 0.874), Z, |w| rad(w, X * 0., 0.618));
    for r in [-1., 1.] {
        let a = V(0., 0.477, 1.946 + 0.524 * r);
        w.rund(0.966, Eisen, METALL, a - X * 0.643, a + X * 0.643, 0.082);
        w.block(0.967, Balken, EICHE, a + Y * 0.08, V(1.078, 0.14, 0.189));
    }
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
    let oben = V(0., 3.061, 0.325);
    let unten = V(0., 2.474, 2.824);
    let fall = unten - oben;
    let normal = fall.kreuz(X).eins();
    for r in [-1., 1.] {
        let x = X * (r * 2.114);
        for t in [0.072, 0.788] {
            let a = oben + x + fall * t;
            let fuss = V(a.0, 0., a.2);
            w.block(0.13, Bruchstein, STEIN, fuss - Y * 0.252, V(0.368, 1.096, 0.368));
            w.pfahl(0.248, fuss + Y * 0.296, a.1 - 0.372, 0.186);
            if w.nah {
                w.brett(0.392, EICHE, a - Y * 0.852, a - Y * 0.194 - X * (r * 0.678), 0.122);
            }
        }
        let m = oben + fall * if r < 0. { 0.072 } else { 0.788 } - Y * 0.179;
        w.block(0.364, Balken, EICHE, m, V(4.625, 0.22, 0.173));
    }
    for i in -3..=3 {
        if i == 0 || !w.nah && i32::abs(i) != 3 {
            continue;
        }
        let x = X * (i as f32 * 0.707);
        w.brett(0.463, EICHE, oben + x, unten + x, 0.169);
    }
    w.kasten(0.551, Brett, HOLZ, oben + fall * 0.5 + normal * 0.119, X * 2.471, normal * 0.043, fall * 0.5);
    if w.nah {
        dach::deckung(w, oben + normal * 0.194, fall, X * 2.471, Ziegel, dach::dachton(Ziegel, ROT) * 1.22);
    } else {
        w.tafel(0.822, Ziegel, dach::dachton(Ziegel, ROT), oben + fall * 0.5 + normal * 0.198, fall * 0.5, X * 2.471);
    }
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
    tisch(w, V(-0.982, 0., 2.317), 2.257);
    if w.nah {
        for j in -1..=1 {
            let m = V(-0.982 + j as f32 * 0.628, 0.964, 2.298);
            w.block(0.954, Brett, HOLZ * 1.37, m, V(0.563, 0.055, 0.739));
            w.block(0.954, Brett, HOLZ * 1.37, m + Z * 0.454, V(0.087, 0.054, 0.184));
        }
    }
    bau.platz("mehl", V(2.04, 0., 1.49), 0.);
    bau.platz("ofen", m + Y * 0.21 + Z * 0.16, 0.);
    bau.platz("brot", V(-1.11, 0.993, 2.33), 0.);
    lampe(w, bau, V(2.114, 2.066, 2.487));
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
    let q = V(0., 0., 0.2);
    w.rund(0.935, Balken, EICHE, q, q + Y * 0.233, 0.422);
    w.block(0.941, Eisen, METALL, q + Y * 0.412, V(0.36, 0.392, 0.273));
    w.block(0.948, Eisen, METALL, q + Y * 0.663, V(0.852, 0.173, 0.387));
    w.balken(1., Eisen, METALL, q + V(-0.389, 0.661, 0.), q + V(-0.772, 0.713, 0.), 0.113, 0.146);
    for r in [-1., 1.] {
        w.pfahl(0.427, V(1.547, 0., -1.25 + r * 0.39), 1.361, 0.117);
    }
    for j in 0..6 {
        let m = V(1.314, 1.023 + j as f32 * 0.071, -1.247);
        w.block(0.698, Brett, if j % 2 == 0 { HOLZ } else { EICHE }, m, V(1.364 - j as f32 * 0.055, 0.068, 0.785));
    }
    bau.platz("esse", p + Z * 0.51 + Y * 1.23, 0.);
    bau.lichter.push((p + Y * 1.531).ort());
    bau.platz("eisen", q + Y * 0.749, 0.);
    bau.platz("kohle", V(1.622, 0., 0.177), 0.);
    bau.platz("werkzeug", V(-1.34, 0., 1.942), 0.);
}
