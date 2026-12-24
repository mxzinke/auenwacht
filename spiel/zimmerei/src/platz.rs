use super::*;
use std::f32::consts::{PI, TAU};
use turm::{BLAUHOLZ, DACHROT, GOLD, HONIG, ROSTSTEIN, SAND, WERKSTEIN};

pub fn stein(w: &mut Werk, p: V, r: f32, h: f32) {
    let c = STEIN * w.los.zw(0.49, 1.08);
    w.kranz(0.076, Erde, c * 0.78, p, &[(r * 0.81, -h * 0.8), (r, h * 0.13), (r * 0.68, h * 0.85), (0., h)], 5);
}
pub fn gras(w: &mut Werk, p: V, h: f32) {
    let c = V(0.293, 0.425, 0.071) * w.los.zw(0.84, 1.44);
    for j in 0..7 {
        let d = kreis(j as f32 * 2.39 + h * 22.);
        let b = Y.kreuz(d) * (h * 0.144);
        let a = p + d * (h * 0.183);
        let e = a + Y * w.los.zw(h * 0.47, h) + d * w.los.zw(h * 0.19, h * 0.59);
        let f = c * w.los.zw(0.76, 1.35);
        w.flaeche(0.96, Pflanze, f, &[a - b, e, a + b]);
        w.flaeche(0.96, Pflanze, f, &[a + b, e, a - b]);
    }
}

pub fn fleck(w: &mut Werk, p: V, x: V, z: V, c: V) {
    let mut ring = [p; 11];
    for (i, q) in ring.iter_mut().enumerate() {
        let a = kreis(TAU * i as f32 / 11.);
        *q = p + (x * a.0 + z * a.2) * w.los.zw(0.67, 1.05);
    }
    for i in 0..11 {
        w.flaeche(0.088, Erde, c, &[p, ring[i], ring[(i + 1) % 11]]);
    }
}

pub fn sockel(w: &mut Werk, art: Art, b: f32, t: f32) {
    let saat = w.los;
    let hoch = if matches!(art, Saege | Holzfaeller) { 0.04 } else { 0.013 };
    let rund = matches!(art, Muehle | Wachturm);
    let farbe = match art {
        Steinbruch => V(0.943, 0.821, 0.64),
        Schmiede => BODEN * 0.69,
        _ => BODEN * 1.14,
    };
    // A continuous foundation below the dry stone edging.
    let m = if w.nah { 40 } else { 20 };
    let rand: Vec<_> = (0..m)
        .map(|i| {
            let p = kreis(i as f32 * TAU / m as f32);
            let bogen = if rund { 1. } else { (p.0.powi(10) + p.2.powi(10)).powf(-0.1) };
            let d = if w.nah { w.los.zw(0.066, 0.156) } else { 0.301 };
            V((b * 0.5 + d) * bogen * p.0, hoch, (t * 0.5 + d) * bogen * p.2)
        })
        .collect();
    for i in 0..m {
        let (a, b) = (rand[i], rand[(i + 1) % m]);
        // On a slope the lower side shows a wall of its own.
        let tief = Y * (hoch + 2.);
        w.flaeche(0.02, Erde, farbe, &[Y * hoch, a, b]);
        w.flaeche(0.02, Bruchstein, STEIN * 0.95, &[a - tief, b - tief, b, a]);
        if !w.nah || (a.2 > 0. && (a.0 + b.0).abs() < 2.26) {
            continue;
        }
        let d = (b - a).kreuz(Y).eins();
        let p = (a + b) * 0.5;
        let h = w.los.zw(0.066, 0.173);
        let c = STEIN * w.los.zw(0.66, 1.076);
        let u = (b - a) * 0.489;
        let oben = p + Y * h;
        let vorne = oben + d * 0.086;
        let unten = p + d * 0.114 - Y * 0.164;
        w.flaeche(0.055, Erde, c, &[unten - u, unten + u, vorne + u * 0.92, vorne - u * 0.92]);
        w.flaeche(0.055, Erde, c * 1.19, &[vorne - u * 0.92, vorne + u * 0.92, oben + u * 0.89 - d * 0.123, oben - u * 0.89 - d * 0.123]);
        w.flaeche(0.055, Erde, c, &[oben - u * 0.89 - d * 0.123, oben + u * 0.89 - d * 0.123, p + u - d * 0.17, p - u - d * 0.17]);
        for r in [-1., 1.] {
            let mut q = [vorne + u * (0.92 * r), unten + u * r, p + u * r - d * 0.17, oben + u * (0.89 * r) - d * 0.123];
            if r < 0. {
                q.reverse();
            }
            w.flaeche(0.055, Erde, c * 0.82, &q[..3]);
            w.flaeche(0.055, Erde, c * 0.82, &[q[0], q[2], q[3]]);
        }
        if i % 3 == 0 {
            stein(w, p + d * 0.073, 0.157, h * 1.227);
        }
        if i % 5 == 2 {
            stein(w, p + d * 0.052 - Y * 0.277, 0.191, 0.186);
        }
        if i % 4 == 1 {
            gras(w, p - d * 0.211, 0.284);
        }
    }
    if w.nah {
        let (grund, c) = match art {
            Muehle | Backstube => (Z * (t * 0.434), KALK),
            Steinbruch => (Z * 1.68, STEIN),
            Schmiede => (Z * 1.49, METALL * 2.52),
            Saege | Holzfaeller => (Z * (t * 0.314), STROH * 1.52),
            _ => (Z * (t * 0.33), BODEN * 0.86),
        };
        for j in 0..4 {
            let p = grund + V(w.los.zw(-b * 0.23, b * 0.23), hoch + 0.004 + j as f32 * 0.001, w.los.zw(-0.52, 0.133));
            fleck(w, p, X * 0.661, Z * 0.324, farbe * 0.56 + c * 0.44);
            for _ in 0..11 {
                let q = p + V(w.los.zw(-0.71, 0.71), 0.008, w.los.zw(-0.325, 0.217));
                let x = kreis(w.los.zw(0., TAU)) * w.los.zw(0.045, 0.143);
                let d = x.kreuz(Y) * if matches!(art, Saege | Holzfaeller) { 0.24 } else { 0.76 };
                w.flaeche(0.934, Erde, c, &[q - x, q + d + Y * 0.019, q + x]);
                w.flaeche(0.934, Erde, c * 0.81, &[q - x, q + x, q - d]);
            }
        }
    }
    w.los = saat;
}

pub fn weide(w: &mut Werk) {
    let trog = V(3.756, 0., 3.583);
    fleck(w, trog + Y * 0.017, X * 2.08, Z * 1.42, BODEN * 1.22);
    fleck(w, V(0., 0.019, 5.88), X * 1.59, Z * 1.01, BODEN * 1.44);
    if !w.nah {
        return;
    }
    for _ in 0..54 {
        let p = V(w.los.zw(-6.46, 6.46), 0., w.los.zw(-6.46, 6.46));
        if (p - trog).lang() < 2.1 || (p.0.abs() < 1.6 && p.2 > 3.7) || (p.0 < -0.5 && p.2 < -1.3) {
            continue;
        }
        let h = w.los.zw(0.146, 0.394);
        gras(w, p, h);
        if h > 0.27 {
            for _ in 0..2 {
                let q = p + kreis(w.los.zw(0., TAU)) * w.los.zw(0.115, 0.33);
                gras(w, q, h * 0.763);
            }
        }
        if h > 0.331 {
            let a = p + Y * (1.37 * h);
            w.brett(0.971, GRUEN, p, a, 0.024);
            w.kranz(0.984, Pflanze, V(0.884, 0.218, 0.583), a, &[(0.026, -0.052), (0.063, 0.018), (0., 0.089)], 5);
        }
    }
}

/// How far the paving reaches at an angle: a square with soft corners and a ragged edge.
fn pflasterrand(a: f32) -> f32 {
    let d = kreis(a);
    8.75 * (d.0.abs().powi(5) + d.2.abs().powi(5)).powf(-0.2) + 0.17 * (5. * a + 1.).sin() + 0.12 * (11. * a).sin() + 0.07 * (23. * a + 2.).sin()
}
/// The drain leaves the well between two pitches.
const RINNE: f32 = 1.1236;

/// Flagstones laid in rings round the well, warm and uneven, with sand and grass in the joints.
fn pflaster(w: &mut Werk) {
    let sand = V(0.86, 0.6, 0.36);
    let unten = 0.028;
    let n = if w.nah { 72 } else { 36 };
    let p = |i: usize, r: f32, y: f32| kreis(TAU * i as f32 / n as f32) * (pflasterrand(TAU * i as f32 / n as f32) + r) + Y * y;
    // From afar joints and stones run into one tone.
    let grund = if w.nah { sand } else { V(1.22, 0.86, 0.55) };
    for i in 0..n {
        w.flaeche(0.051, Erde, grund, &[Y * unten, p(i, 0., unten), p(i + 1, 0., unten)]);
        w.flaeche(0.051, Erde, sand * 0.9, &[p(i, 0.3, -0.25), p(i + 1, 0.3, -0.25), p(i + 1, 0., unten), p(i, 0., unten)]);
    }
    let (r0, breit) = (1.76, 0.58);
    let rot = [0, 6, 11];
    if !w.nah {
        // The joints between the rings, barely darker.
        for ring in 1..=12 {
            let r = r0 + ring as f32 * breit;
            for i in 0..30 {
                let (a, b) = (TAU * i as f32 / 30., TAU * (i + 1) as f32 / 30.);
                if pflasterrand(a).min(pflasterrand(b)) < r + 0.1 {
                    continue;
                }
                let y = Y * (unten + 0.012);
                w.flaeche(0.06, Erde, grund * 0.55, &[kreis(a) * (r - 0.045) + y, kreis(a) * r + y, kreis(b) * r + y, kreis(b) * (r - 0.045) + y]);
            }
        }
        for r in [r0 + 0.02, r0 + 6. * breit] {
            for i in 0..20 {
                let (a, b) = (kreis(TAU * i as f32 / 20.), kreis(TAU * (i + 1) as f32 / 20.));
                let y = Y * (unten + 0.012);
                w.flaeche(0.06, Erde, V(1., 0.5, 0.28), &[a * r + y, a * (r + breit - 0.05) + y, b * (r + breit - 0.05) + y, b * r + y]);
            }
        }
        return;
    }
    let quer = Y.kreuz(kreis(RINNE));
    for ring in 0..18 {
        let r = r0 + ring as f32 * breit;
        let zahl = (TAU * (r + breit * 0.5) / 0.8).round();
        let dreh = w.los.zw(0., 1.);
        for i in 0..zahl as i32 {
            let a = TAU * (i as f32 + dreh) / zahl;
            let m = kreis(a) * (r + breit * 0.5);
            let d = pflasterrand(a) - r - breit;
            // The last ones have wandered off.
            let fehlt = w.los.zw(0., 1.) < 0.55 * (1. - d / 1.1);
            if d < -0.08 || fehlt || (m.punkt(quer).abs() < 0.72 && m.punkt(kreis(RINNE)) > 0.) {
                if d > -0.3 && w.los.zw(0., 1.) < 0.55 {
                    let h = w.los.zw(0.12, 0.27);
                    gras(w, m + Y * 0.02, h);
                }
                continue;
            }
            let halb = TAU / zahl * 0.5;
            let c = if rot.contains(&ring) {
                V(1.16, 0.62, 0.39) * w.los.zw(0.85, 1.12)
            } else {
                [V(1.62, 1.2, 0.78), V(1.46, 1.02, 0.63), V(1.3, 1.02, 0.74), V(1.58, 1.08, 0.62), V(1.22, 0.82, 0.54), V(1.12, 0.94, 0.76)][w.los.zw(0., 5.99) as usize] * w.los.zw(0.84, 1.06)
            };
            stein_platte(w, c, unten, |s, t| kreis(a + s * halb) * (r + breit * (0.5 + 0.5 * t)));
            if w.los.zw(0., 1.) < if d < 1.2 { 0.4 } else { 0.05 } {
                let h = w.los.zw(0.07, 0.16);
                let weit = r + breit * w.los.zw(0.1, 0.9);
                gras(w, kreis(a + halb) * weit + Y * 0.02, h);
            }
        }
    }
    rinne(w, quer, unten);
}

/// One worn flagstone. `ort` maps the square from -1 to 1 to the ground.
fn stein_platte(w: &mut Werk, c: V, unten: f32, ort: impl Fn(f32, f32) -> V) {
    let hoch = unten + w.los.zw(0.022, 0.036);
    let ecken = [(-0.88, -0.9), (0.88, -0.9), (1.02, 0.1), (0.88, 0.9), (-0.88, 0.92), (-1.02, -0.1)];
    let ecken = ecken.map(|(s, t)| (s + w.los.zw(-0.04, 0.03), t + w.los.zw(-0.07, 0.05)));
    let kipp = (w.los.zw(-0.004, 0.004), w.los.zw(-0.004, 0.004));
    let oben = ecken.map(|(s, t)| ort(s * 0.93, t * 0.9) + Y * (hoch + s * kipp.0 + t * kipp.1));
    // Seen from above the ring runs the other way round.
    let fuss = ecken.map(|(s, t)| ort(s, t) + Y * (unten - 0.004));
    let mut deckel = oben;
    deckel.reverse();
    let f = 0.055 + 0.03 * w.los.zw(0., 1.);
    let auf = (oben[1] - oben[0]).kreuz(oben[3] - oben[0]).1 > 0.;
    w.flaeche(f, Erde, c, &if auf { oben } else { deckel });
    for i in 0..6 {
        let j = (i + 1) % 6;
        w.flaeche(f, Erde, c * 0.72, &if auf { [fuss[i], fuss[j], oben[j], oben[i]] } else { [fuss[j], fuss[i], oben[i], oben[j]] });
    }
}

/// A shallow channel of hollowed stones between two rows of flat ones.
fn rinne(w: &mut Werk, quer: V, unten: f32) {
    let lang = kreis(RINNE);
    let ende = pflasterrand(RINNE) - 0.35;
    let zahl = ((ende - 1.74) / 0.56) as i32;
    let schritt = (ende - 1.74) / zahl as f32;
    for i in 0..zahl {
        let m = 1.74 + (i as f32 + 0.5) * schritt;
        for s in [-1., 1.] {
            let c = V(1.4, 1.02, 0.66) * w.los.zw(0.82, 1.1);
            stein_platte(w, c, unten, |x, y| lang * (m + x * schritt * 0.5) + quer * (s * 0.4 + y * 0.22));
            // The bed falls towards the middle.
            let p = |x: f32, q: f32, y: f32| lang * (m + x * schritt * 0.49) + quer * (s * q) + Y * (unten + y);
            let c = V(0.98, 0.76, 0.54) * w.los.zw(0.86, 1.08);
            let mut q = [p(-1., 0.185, 0.02), p(1., 0.185, 0.02), p(1., 0., 0.003), p(-1., 0., 0.003)];
            if (q[1] - q[0]).kreuz(q[2] - q[0]).1 < 0. {
                q.reverse();
            }
            w.flaeche(0.07, Erde, c, &q);
        }
    }
    let m = lang * (ende + 0.1) + Y * (unten + 0.012);
    w.lokal(m, quer, |w| {
        w.block(0.075, Erde, METALL * 2., X * 0., V(0.5, 0.02, 0.36));
        for j in -2..=2 {
            w.block(0.94, Eisen, METALL * 4., V(j as f32 * 0.1, 0.018, 0.), V(0.045, 0.03, 0.38));
        }
    });
}

/// Keeps the six interchangeable pitches and the approaches to the well open.
pub fn markt(w: &mut Werk, bau: &mut Bau) {
    pflaster(w);
    brunnen::marktbrunnen(w, bau);
    for i in 0..6 {
        let a = i as f32 * 1.047 + 0.6;
        bau.platz("stand", kreis(a) * (5.8 - 0.372) + Y * 0.044, a + PI);
    }
    let boden = 0.03;
    marktkreuz(w, V(-5.8, boden, -8.0));
    linde(w, V(-7.8, boden, 6.05));
    waage(w, V(5.96, 0.044, 7.76));
    // Seats and tubs of flowers along the edge, looking at the well.
    for (p, a) in [(V(-8.8, boden, 0.35), PI * 0.5), (V(8.85, boden, -0.55), -PI * 0.5), (V(-1.2, boden, -8.75), 0.), (V(3.2, boden, -8.7), 0.), (V(1.3, boden, 8.75), PI)] {
        w.lokal(p, Y.kreuz(kreis(a)), |w| {
            ruhebank(w);
            zuber(w, V(1.32, 0., -0.02));
        });
    }
}

/// A plank on two hewn stones.
fn ruhebank(w: &mut Werk) {
    for r in [-1., 1.] {
        w.block(0.3, Erde, WERKSTEIN * 0.9, V(r * 0.62, 0.19, 0.), V(0.26, 0.44, 0.36));
    }
    for z in if w.nah { &[-0.11, 0.11][..] } else { &[0.] } {
        let c = HOLZ * w.los.zw(0.85, 1.1);
        w.block(0.92, Brett, c, V(0., 0.445, *z), V(1.8, 0.08, if w.nah { 0.2 } else { 0.42 }));
    }
}

/// Half a barrel full of flowers.
pub fn zuber(w: &mut Werk, p: V) {
    w.kranz(0.9, Brett, HOLZ * 0.85, p, &[(0.27, -0.02), (0.33, 0.4), (0.28, 0.4), (0.27, 0.34), (0., 0.34)], if w.nah { 14 } else { 5 });
    if !w.nah {
        w.pflanze(0, |w| w.kranz(0.99, Pflanze, GRUEN * 1.4, p, &[(0.3, 0.36), (0.26, 0.56), (0., 0.66)], 5));
        return;
    }
    for y in [0.07, 0.29] {
        let r = 0.272 + y * 0.145;
        w.kranz(0.905, Eisen, METALL * 1.8, p, &[(r + 0.004, y), (r + 0.013, y + 0.045)], 14);
    }
    for j in 0..18 {
        let d = kreis(j as f32 * 2.4) * (0.27 * ((j as f32 + 0.5) / 18.).sqrt());
        let (a, h) = (p + d + Y * 0.32, w.los.zw(0.16, 0.34));
        let b = a + d * 0.35 + Y * h;
        let gruen = V(0.17, 0.36, 0.04) * w.los.zw(0.6, 1.3);
        let bunt = [V(1.5, 0.12, 0.05), V(1.7, 0.95, 0.08), V(1.9, 1.7, 1.35), V(1.2, 0.2, 0.5)][j % 4];
        w.pflanze(j, |w| {
            w.laub(a, b, gruen, 0.1);
            if j % 3 != 0 {
                w.laub(b - Y * 0.03, b + Y * 0.05, bunt, 0.062);
            }
        });
    }
}

/// A little house for a saint nobody remembers the name of, on a column with steps.
fn marktkreuz(w: &mut Werk, p: V) {
    let n = if w.nah { 8 } else { 6 };
    for (i, r) in [1.08f32, 0.83, 0.58].into_iter().enumerate() {
        let y = i as f32 * 0.2;
        w.kranz(0.114 + 0.01 * i as f32, Erde, WERKSTEIN * (0.8 + 0.08 * i as f32), p, &[(r, y - 0.1), (r, y + 0.17), (r - 0.04, y + 0.2), (0., y + 0.2)], n);
    }
    w.kranz(0.2, Erde, SAND * 1.05, p, &[(0.27, 0.58), (0.27, 0.86), (0.17, 0.98), (0.145, 2.35), (0.2, 2.42), (0.3, 2.55), (0.3, 2.64), (0., 2.64)], n);
    if w.nah {
        w.kranz(0.21, Erde, ROSTSTEIN * 1.2, p, &[(0.155, 1.6), (0.21, 1.64), (0.21, 1.72), (0.15, 1.76)], n);
    }
    w.block(0.3, Erde, HONIG * 0.8, p + Y * 2.94, V(0.34, 0.62, 0.34));
    for i in 0..4 {
        turm::rundum(w, p, PI * (0.25 + 0.5 * i as f32), 0.27, |w| w.block(0.32, Balken, BLAUHOLZ, Y * 2.94, V(0.07, 0.62, 0.07)));
        if w.nah {
            turm::rundum(w, p, PI * 0.5 * i as f32, 0.18, |w| {
                // A golden figure in every niche.
                w.flaeche(0.96, Eisen, GOLD, &[V(-0.09, 2.7, 0.), V(0.09, 2.7, 0.), V(0.045, 3., 0.), V(-0.045, 3., 0.)]);
                w.rund(0.962, Eisen, GOLD, V(0., 3.06, -0.03), V(0., 3.06, 0.015), 0.055);
            });
        }
    }
    turm::kegel(w, p + Y * 3.27, 0.52, 0.85, Ziegel, DACHROT);
    let s = p + Y * 4.55;
    w.brett(0.996, GOLD, s, s + Y * 0.42, 0.045);
    w.block(1., Eisen, GOLD, s + Y * 0.27, V(0.26, 0.045, 0.045));
}

/// The lime tree everyone meets under, with a seat round its trunk. Its leaves go with the seasons.
fn linde(w: &mut Werk, p: V) {
    let rinde = V(0.42, 0.29, 0.19);
    let n = if w.nah { 9 } else { 5 };
    let krone = p + Y * 4.35;
    w.kranz(0.06, Erde, V(0.5, 0.34, 0.2), p, &[(0.98, 0.), (0.9, 0.035), (0., 0.06)], if w.nah { 16 } else { 6 });
    w.kranz(0.2, Balken, rinde, p, &[(0.42, -0.1), (0.27, 0.3), (0.22, 1.2), (0.21, 2.2), (0.13, 3.4), (0.05, 5.2)], n);
    let lappen: Vec<(V, f32)> = (0..7)
        .map(|i| {
            if i == 6 {
                (krone + Y * 0.95, 1.3)
            } else {
                (krone + kreis(i as f32 * 1.047 + 0.3) * 0.9 + Y * (0.24 * (i as f32 * 2.1).sin() - 0.2), 1.06)
            }
        })
        .collect();
    for (i, &(m, _)) in lappen.iter().enumerate().take(6) {
        if w.nah || i % 2 == 0 {
            let a = p + Y * (2. + 0.2 * (i % 3) as f32);
            let knie = a + (m - a) * 0.5 - Y * 0.15;
            w.brett(0.3, rinde, a, knie, 0.12);
            w.brett(0.31, rinde, knie, m + (m - knie) * 0.35, 0.075);
            if w.nah {
                // Twigs all round, for the winter.
                for k in 0..7 {
                    let von = knie + (m - knie) * (0.35 + 0.12 * k as f32);
                    let zu = m + kreis(k as f32 * 2.4 + i as f32) * 0.62 + Y * (0.15 + 0.13 * k as f32);
                    let mitte = von + (zu - von) * 0.55 - Y * 0.07;
                    w.brett(0.32, rinde, von, mitte, 0.045);
                    w.brett(0.33, rinde, mitte, zu, 0.028);
                }
            }
        }
    }
    // Around its own origin: the picture coordinates of a plant also carry its number.
    w.lokal(krone, X, |w| laubkrone(w, &lappen.iter().map(|&(m, r)| (m - krone, r)).collect::<Vec<_>>()));
    // The seat goes round in eight planks.
    let k = 8;
    for i in 0..k {
        turm::rundum(w, p, TAU * i as f32 / k as f32, 0.72, |w| {
            let c = HOLZ * w.los.zw(0.85, 1.1);
            w.block(0.92, Brett, c, Y * 0.45, V(0.6, 0.07, 0.34));
        });
        if w.nah {
            w.pfahl(0.9, p + kreis(TAU * (i as f32 + 0.5) / k as f32) * 0.76, 0.44, 0.1);
        }
    }
    if !w.nah {
        w.kranz(0.9, Balken, EICHE, p, &[(0.6, 0.), (0.6, 0.42)], 6);
    }
}

/// The leaves on round lobes. Every plant number has its share of them, so the crown thins out in autumn.
fn laubkrone(w: &mut Werk, lappen: &[(V, f32)]) {
    let gruen = V(0.33, 0.46, 0.07);
    for (&(m, r), nr) in lappen.iter().zip([0, 5, 4, 7, 8, 2, 4]) {
        w.pflanze(nr, |w| {
            if w.nah {
                // Dark inside, single leaves outside.
                w.kranz(0.975, Pflanze, gruen * 0.45, m, &[(0.02, -r * 0.76), (r * 0.62, -r * 0.42), (r * 0.76, 0.1), (r * 0.5, r * 0.56), (0., r * 0.76)], 9);
            } else {
                w.kranz(0.98, Pflanze, gruen * 0.9, m, &[(0.02, -r * 0.9), (r, -0.2), (r * 0.8, r * 0.5), (0., r * 0.89)], 8);
            }
        });
    }
    if !w.nah {
        return;
    }
    let mut nr = 0;
    for &(m, r) in lappen {
        for i in 0..260 {
            let y = 1. - 2. * (i as f32 + 0.5) / 260.;
            let d = kreis(i as f32 * 2.399) * (1. - y * y).sqrt() + Y * y;
            let o = m + d * (r * w.los.zw(0.74, 0.95));
            // Nothing to see inside the neighbour.
            if lappen.iter().any(|&(k, s)| (o - k).lang() < s * 0.72) {
                continue;
            }
            nr += 1;
            let normal = (d + V(w.los.zw(-0.45, 0.45), w.los.zw(-0.1, 0.6), w.los.zw(-0.45, 0.45))).eins();
            let laengs = normal.kreuz(kreis(w.los.zw(0., TAU)) + Y * 0.3).eins() * w.los.zw(0.12, 0.18);
            let breit = normal.kreuz(laengs) * 0.62;
            let c = gruen * w.los.zw(0.72, 1.4) * (0.8 + 0.3 * y);
            let c = if w.los.zw(0., 1.) < 0.1 { V(c.0 * 1.8, c.1 * 1.2, c.2) } else { c };
            w.pflanze(nr % 48, |w| {
                let mut q = [o - laengs, o - laengs * 0.25 - breit, o + laengs * 0.45 - breit * 0.7, o + laengs * 1.1, o + laengs * 0.45 + breit * 0.7, o - laengs * 0.25 + breit];
                if (q[1] - q[0]).kreuz(q[2] - q[0]).punkt(normal) < 0. {
                    q.reverse();
                }
                w.flaeche(0.99, Pflanze, c, &q);
            });
        }
    }
}

/// The town scales. They are right, more or less.
fn waage(w: &mut Werk, p: V) {
    let messing = GOLD * 0.8;
    w.block(0.126, Erde, WERKSTEIN * 0.9, p + Y * 0.118, V(0.609, 0.236, 0.571));
    w.pfahl(0.317, p + Y * 0.227, 1.969, 0.179);
    let m = p + V(0., 1.978, 0.171);
    w.brett(0.413, HOLZ, m - Z * 0.409, m + Z * 0.117, 0.13);
    w.brett(0.524, METALL, m - X * 1.117, m + X * 1.117, 0.064);
    if w.nah {
        w.rund(0.55, Eisen, messing, m + Z * 0.102, m + Z * 0.152, 0.091);
        w.brett(0.551, METALL, m + Z * 0.133, m + Z * 0.133 - Y * 0.349, 0.029);
        w.block(0.36, Balken, HOLZ, p + Y * 2.222, V(0.262, 0.104, 0.27));
        w.kranz(0.369, Eisen, messing, p, &[(0.104, 2.273), (0.123, 2.347), (0., 2.501)], 8);
    }
    for r in [-1., 1.] {
        let a = m + X * (r * 0.902);
        let b = a - Y * 0.765;
        w.kranz(0.712, Eisen, messing, b, &[(0., -0.147), (0.319, -0.05), (0.352, 0.), (0.316, 0.), (0., -0.114)], if w.nah { 10 } else { 5 });
        for j in 0..3 {
            w.brett(0.651, METALL, a, b + kreis(TAU * j as f32 / 3.) * 0.337, 0.021);
        }
    }
}
