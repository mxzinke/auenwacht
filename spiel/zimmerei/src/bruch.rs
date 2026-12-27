//! The quarry: the face itself, the crane before it, and the stone in every state between the two.
use super::*;
use gewerbe::{LEBEND, berg, bruchstueck};
use std::f32::consts::{PI, TAU};

/// Blocks of the face: middle, and reach across, up and along. The left ones are struck, the others close the corner towards the hill.
/// They stand where the wall round the yard would be and go down as deep as it does.
const WAND: [([f32; 3], [f32; 3]); 14] = [
    ([-4.0, 0., -1.55], [1., 2.45, 1.05]),
    ([-3.95, 0., -0.1], [1.02, 1.9, 0.95]),
    ([-4.0, 0., 1.05], [1.02, 1.45, 0.92]),
    ([-3.95, 0., 2.25], [1.02, 1.15, 0.95]),
    ([-3.95, 0., 3.4], [0.85, 0.72, 0.8]),
    ([-4.2, 1.3, 0.45], [0.62, 0.95, 0.85]),
    ([-4.2, 0.95, 1.85], [0.56, 0.6, 0.65]),
    ([-3.75, 0., -3.15], [1.15, 2.95, 1.2]),
    ([-2.35, 0., -4.0], [1.15, 2.4, 0.85]),
    ([-0.85, 0., -4.05], [1.05, 1.75, 0.8]),
    ([0.6, 0., -4.1], [1., 1.2, 0.72]),
    ([1.85, 0., -4.15], [0.8, 0.66, 0.6]),
    ([-3.0, 2.0, -3.75], [0.85, 1.15, 0.75]),
    ([-3.7, 0., -4.0], [0.95, 0.95, 0.85]),
];
/// Where rock stands instead of the wall round the yard.
pub fn am_fels(p: V) -> bool {
    p.0 < -3.7 && p.2 < 3.9 || p.2 < -3.7 && p.0 < 2.3
}
/// Top of the paving under the crane.
const PFLASTER: f32 = 0.2;
/// Foot of the mast, and how high the wheel turns before it.
const MAST: V = V(1.562, 0., -0.913);
const NABE: f32 = 1.12;
pub fn bruch(w: &mut Werk, bau: &mut Bau) {
    for ([x, y, z], [b, h, t]) in WAND {
        berg(w, V(x, y, z), V(b, h, t), if y > 0. { -0.4 } else { -2. }, false);
    }
    if w.nah {
        // Green holds on where nobody strikes, and rubble lies at the foot.
        for (x, y, z, h) in [
            (-4.3, 2.42, -1.7, 0.3),
            (-4.45, 1.86, -0.3, 0.26),
            (-4.45, 0.7, 3.55, 0.3),
            (-3.9, 2.9, -3.3, 0.34),
            (-2.5, 2.36, -4.2, 0.3),
            (-1., 1.72, -4.2, 0.28),
            (0.7, 1.16, -4.2, 0.26),
        ] {
            for j in 0..3 {
                let (dz, h) = (w.los.zw(-0.2, 0.2), h * w.los.zw(0.7, 1.1));
                platz::gras(w, V(x + 0.22 * (j as f32 - 1.), y - 0.06, z + dz), h);
            }
        }
        for j in 0..42 {
            let p = if j < 30 { V(w.los.zw(-3.2, -2.65), 0., w.los.zw(-0.4, 3.6)) } else { V(w.los.zw(-2.6, 1.6), 0., w.los.zw(-3.35, -3.05)) };
            let r = if j % 4 == 0 { w.los.zw(0.12, 0.2) } else { w.los.zw(0.04, 0.1) };
            bruchstueck(w, 0.164, p, r, V(1.05, 1., 0.94), true);
        }
    }
    kran(w, bau);
    // Dressed and ready for the cart.
    for (i, (y, z)) in [(0., -0.76), (0., 0.08), (1., -0.74), (1., 0.05), (2., -0.36)].into_iter().enumerate() {
        werkstein(w, 0.726, V(3.72, 0.235 + 0.455 * y, z), V(0.62, 0.45, 0.8), i);
    }
    if w.nah {
        // Split off the face and waiting: a row of wedges shows where they go apart next.
        rohblock(w, V(3.62, 0., 1.1), V(0.78, 0.6, 0.62), 0.12);
        rohblock(w, V(3.7, 0., 1.82), V(0.6, 0.48, 0.52), -0.35);
        // The one in work lies on two timbers, dressed as far as they got.
        let m = V(0.1, 0., 3.3);
        for x in [-0.32, 0.32] {
            w.block(0.735, Balken, EICHE, m + V(x, 0.07, 0.), V(0.13, 0.14, 0.78));
        }
        werkstein(w, 0.74, m + V(-0.2, 0.4, 0.), V(0.56, 0.52, 0.56), 1);
        rohblock(w, m + V(0.27, 0.14, 0.), V(0.44, 0.56, 0.6), 0.04);
        for _ in 0..34 {
            let (a, r) = (kreis(w.los.zw(0., TAU)), w.los.zw(0.3, 1.));
            let g = w.los.zw(0.018, 0.05);
            bruchstueck(w, 0.75, m + V(a.0 * r * 0.95, 0.013, a.2 * r * 0.75), g, V(1.25, 1.15, 1.), true);
        }
    }
    dorf::tisch(w, V(2.368, 0., 2.846), 2.521);
    bau.platz("werkzeug", V(2.368, 0.937, 2.846), 0.);
}
/// A mast on struts with its jib, and before it the drum and the wheel that is turned by hand (regeln::werk::HASPEL).
/// What moves on it, rope, hook and load, hangs bild::bruchkran between "trommel" and "rolle".
fn kran(w: &mut Werk, bau: &mut Bau) {
    let p = MAST;
    w.block(0.124, Bruchstein, STEIN, V(p.0, PFLASTER * 0.5 - 0.1, -0.79), V(2.3, PFLASTER + 0.2, 2.22));
    w.pfahl(0.243, p + Y * PFLASTER, 5.47, 0.369);
    for d in [X, -X, -Z] {
        w.brett(0.376, EICHE, p + d * 0.99 + Y * PFLASTER, p + Y * 1.661, 0.188);
        w.block(0.37, Balken, EICHE, p + d * 0.62 + Y * (PFLASTER + 0.07), V(0.2 + 0.85 * d.0.abs(), 0.14, 0.2 + 0.85 * d.2.abs()));
    }
    let kopf = p + V(-3.854, 5.498, 0.);
    for r in [-1., 1.] {
        w.brett(0.432, HOLZ, p + V(0., 2.55, r * 0.143), p + V(-2.876, 5.389, r * 0.143), 0.17);
    }
    w.brett(0.384, EICHE, kopf, p + V(0.636, 5.498, 0.), 0.281);
    w.brett(0.44, HOLZ, p + V(0., 4.72, 0.), p + V(0.54, 5.4, 0.), 0.15);
    if w.nah {
        // Iron where the timbers meet.
        for (m, d) in [(p + Y * 5.498, V(0.4, 0.07, 0.4)), (p + Y * 2.66, V(0.4, 0.09, 0.4)), (kopf + X * 0.32, V(0.07, 0.31, 0.31))] {
            w.block(0.45, Eisen, METALL * 1.6, m, d);
        }
    }
    // The sheave runs beside the jib, so that the rope goes past the braces.
    let rolle = kopf + V(0.12, -0.02, 0.22);
    w.rund(0.96, Balken, HOLZ, rolle - Z * 0.045, rolle + Z * 0.045, 0.16);
    w.rund(0.96, Eisen, METALL * 1.6, rolle - Z * 0.1, rolle + Z * 0.09, 0.035);
    w.block(1., Eisen, METALL * 1.6, rolle + V(0., 0.05, 0.075), V(0.07, 0.3, 0.02));
    // The bearing at the mast, and the crossed legs that carry the axle in front.
    let nabe = V(p.0, NABE, 0.42);
    w.block(0.5, Balken, EICHE, V(p.0, NABE, p.2 + 0.245), V(0.32, 0.38, 0.13));
    for r in [-1., 1.] {
        w.brett(0.5, EICHE, V(p.0 + 0.62 * r, PFLASTER, 0.17 + 0.05 * r), V(p.0 - 0.3 * r, 1.31, 0.17 + 0.05 * r), 0.12);
    }
    w.block(0.51, Balken, EICHE, V(p.0, 0.52, 0.17), V(0.98, 0.11, 0.1));
    let rad = |w: &mut Werk, m: V| {
        // Its axle with the drum behind it, the rope wound on it.
        w.rund(0.97, Balken, EICHE, m - Z * 1.1, m + Z * 0.1, 0.07);
        w.rund(0.97, Balken, HOLZ, m - Z * 1.0, m - Z * 0.36, 0.15);
        if w.nah {
            for z in [-1.0, -0.4] {
                w.rund(0.97, Balken, EICHE, m + Z * z, m + Z * (z + 0.045), 0.24);
            }
            for j in 0..9 {
                let a = m + Z * (-0.93 + 0.052 * j as f32);
                w.rund(0.97, Tuch, STROH * 0.9, a, a + Z * 0.047, 0.178);
            }
        }
        let n = if w.nah { 16 } else { 8 };
        let d = |i: usize| {
            let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
            V(c, s, 0.)
        };
        for i in 0..n {
            w.balken(0.98, Balken, HOLZ * if i % 2 == 0 { 1. } else { 0.92 }, m + d(i) * 0.64, m + d(i + 1) * 0.64, 0.1, 0.07);
        }
        // Eight spokes, each with a grip towards whoever turns it.
        for i in 0..8 {
            let d = d(i * n / 8);
            w.brett(0.98, EICHE, m, m + d * 0.86, 0.06);
            if w.nah {
                w.rund(0.985, Balken, HOLZ, m + d * GRIFF + Z * 0.02, m + d * GRIFF + Z * 0.2, 0.022);
            }
        }
        if w.nah {
            w.rund(0.98, Balken, HOLZ, m - Z * 0.07, m + Z * 0.08, 0.13);
        }
    };
    if w.nah {
        w.dreh(bau, nabe, Z, |w| rad(w, X * 0.))
    } else {
        rad(w, nabe)
    }
    bau.platz("rolle", rolle, 0.);
    bau.platz("trommel", nabe - Z * 0.7, 0.);
    bau.platz("rad", nabe, 0.);
    bau.platz("stein", V(rolle.0 - 0.165, 0., p.2), 0.);
}
/// From the hub to the grips on the wheel. Also in bewegung/arbeit.py.
pub(crate) const GRIFF: f32 = 0.54;
/// The iron at the end of the rope. The origin is where the rope ends.
pub fn bruchhaken() -> Bau {
    modell([0.3, 0.3], Los(5), |w, _| {
        w.block(1., Eisen, METALL * 2., Y * -0.03, V(0.075, 0.14, 0.075));
        let bogen = |i: i32| {
            let a = PI * (-0.35 + 1.25 * i as f32 / 5.);
            V(0.06 * a.sin(), -0.17 - 0.06 * a.cos(), 0.)
        };
        w.brett(1., METALL * 2., Y * -0.09, bogen(5), 0.03);
        for i in 0..5 {
            w.brett(1., METALL * 2., bogen(i), bogen(i + 1), 0.03);
        }
    })
}
/// Two slings round a stone of the size people carry, from the hook down and under it. The origin is that of the hook.
pub fn schlinge() -> Bau {
    modell([0.6, 0.6], Los(6), |w, _| {
        let oben = Y * -0.22;
        for x in [-0.12, 0.12] {
            let ecken = [oben, V(x, -SCHLINGE + 0.25, 0.17), V(x, -SCHLINGE - 0.008, 0.17), V(x, -SCHLINGE - 0.008, -0.17), V(x, -SCHLINGE + 0.25, -0.17), oben];
            for e in ecken.windows(2) {
                w.brett(1., STROH * 0.9, e[0], e[1], 0.026);
            }
        }
    })
}
/// From the end of the rope down to the bottom of a stone in the sling.
pub const SCHLINGE: f32 = 0.6;
/// A dressed block: straight, its edges broken a little, and no two of quite the same tone.
fn werkstein(w: &mut Werk, f: f32, m: V, d: V, nr: usize) {
    let c = V(1.3, 1.1, 0.86) * [1., 0.86, 1.08, 0.93, 1.03, 0.82][nr % 6];
    if !w.nah {
        w.block(f, Erde, c, m, d);
        return;
    }
    let k = 0.03;
    let halb = [d.0 * 0.5, d.1 * 0.5, d.2 * 0.5];
    let achse = [X, Y, Z];
    let ecke = |s: [f32; 3], vorn: usize| (0..3).fold(m, |p, i| p + achse[i] * (s[i] * (halb[i] - if i == vorn { 0. } else { k })));
    for i in 0..3 {
        let (j, l) = ((i + 1) % 3, (i + 2) % 3);
        for s in [-1., 1.] {
            let p = |a: f32, b: f32| {
                let mut q = [0.; 3];
                (q[i], q[j], q[l]) = (s, a * s, b);
                ecke(q, i)
            };
            w.flaeche(f, Erde, c, &[p(-1., -1.), p(1., -1.), p(1., 1.), p(-1., 1.)]);
            // Worn towards the lower edge, and paler where the chisel went last.
            w.toene(Erde, &[c * 0.84, c * 0.93, c * 1.06, c * 0.98]);
            // The broken edge to the next side.
            for r in [-1., 1.] {
                let e = |b: f32, vorn: usize| {
                    let mut q = [0.; 3];
                    (q[i], q[j], q[l]) = (s, r, b);
                    ecke(q, vorn)
                };
                let mut v = [e(-1., i), e(-1., j), e(1., j), e(1., i)];
                if s * r < 0. {
                    v.reverse();
                }
                w.flaeche(f, Erde, c * 1.12, &v);
            }
        }
    }
    for x in [-1., 1.] {
        for y in [-1., 1.] {
            for z in [-1., 1.] {
                let mut v = [ecke([x, y, z], 0), ecke([x, y, z], 1), ecke([x, y, z], 2)];
                if x * y * z < 0. {
                    v.reverse();
                }
                w.flaeche(f, Erde, c * 1.12, &v);
            }
        }
    }
}
/// A block as it came from the face, standing on the ground at `m`.
fn rohblock(w: &mut Werk, m: V, d: V, dreh: f32) {
    w.lokal(m, kreis(PI * 0.5 + dreh), |w| {
        let e: [V; 8] = std::array::from_fn(|i| {
            let s = |k: usize| if i >> k & 1 == 1 { 1. } else { -1. };
            let j = 0.09;
            V(s(0) * d.0 * (0.5 + w.los.zw(-j, j)), if i & 2 == 0 { -0.04 } else { d.1 * (1. + w.los.zw(-j, j)) }, s(2) * d.2 * (0.5 + w.los.zw(-j, j)))
        });
        for q in [[4, 5, 7, 6], [1, 0, 2, 3], [5, 1, 3, 7], [0, 4, 6, 2], [6, 7, 3, 2]] {
            let mitte = q.iter().fold(X * 0., |s, &i| s + e[i]) * 0.25;
            let quer = (e[q[1]] - e[q[0]]).kreuz(e[q[3]] - e[q[0]]).eins();
            let mitte = mitte + quer * w.los.zw(-0.03, 0.04);
            for i in 0..4 {
                let c = V(1.18, 1.1, 0.98) * w.los.zw(0.88, 1.08);
                w.flaeche(0.73, Erde, c, &[e[q[i]], e[q[(i + 1) % 4]], mitte]);
                w.bild(Erde, &[[LEBEND, 0.]; 3]);
            }
        }
        // The wedges sit in a row across the uneven top, half driven in.
        for i in 0..5 {
            let (u, v) = (0.14 + 0.18 * i as f32, 0.56);
            let hoch = [(2, (1. - u) * (1. - v)), (3, u * (1. - v)), (6, (1. - u) * v), (7, u * v)].iter().map(|&(k, g)| e[k].1 * g).sum::<f32>();
            w.block(0.731, Eisen, METALL * 2.2, V(d.0 * (u - 0.5), hoch + 0.025, d.2 * (v - 0.5)), V(0.042, 0.1, 0.024));
        }
    });
}
