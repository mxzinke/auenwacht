//! The cellar: a vault under turf, a portal of stone and a gate with two leaves before the stairs.
use super::*;
use std::f32::consts::PI;

/// Half the width of the gate and how high its jambs stand.
const TOR: (f32, f32) = (1.026, 1.368);
/// The alpha of open turf. Nothing above keeps the snow off it, and it is not the dark foot of a wall (haus.gdshader).
pub const OFFEN: f32 = 0.999;

pub fn keller(w: &mut Werk, bau: &mut Bau) {
    boeschung(w);
    let p = Z * 1.96;
    w.block(0.113, Bruchstein, STEIN, p + V(0., 0.302, -0.326), V(3.3, 2.204, 0.668));
    if w.nah {
        for r in [-1., 1.] {
            for j in 0..5 {
                let y = j as f32 * 0.253;
                // No step reaches out through the turf that lies against it, see `boeschung`.
                let rasen = 2.42 * (1. - (y + 0.4) / 3.26).powf(1. / 2.3) - 0.38;
                // The lowest one goes into the ground, however it slopes.
                let tief = if j == 0 { 0.6 } else { 0. };
                let v = V(r * (1.944 - y * 0.27).min(rasen), y - tief * 0.5, 1.687 - y * 0.087);
                w.block(0.126 + 0.036 * j as f32, Bruchstein, STEIN * (0.945 + 0.125 * r), v, V(0.658, 0.266 + tief, 0.784));
            }
        }
        for j in 0..18 {
            let a = PI * j as f32 / 18.;
            let b = a + PI / 18.;
            // Cut as wedges, or every joint would gape at the back of the arch.
            let punkt = |t: f32, r: f32, z: f32| p + V(t.cos() * r, 1.42 + t.sin() * r, z);
            let c = STEIN * (1. + 0.19 * (a * 22.).cos());
            let (r, q, z) = (1.133, 1.585, 0.188);
            for f in [
                [punkt(a, r, z), punkt(a, q, z), punkt(b, q, z), punkt(b, r, z)],
                [punkt(a, q, z), punkt(a, q, -z), punkt(b, q, -z), punkt(b, q, z)],
                [punkt(b, r, z), punkt(b, r, -z), punkt(a, r, -z), punkt(a, r, z)],
            ] {
                w.flaeche(0.453, Bruchstein, c, &f);
            }
            w.flaeche(0.451, Bruchstein, STEIN, &[p + Y * 1.42, punkt(a, 1.359, 0.), punkt(b, 1.359, 0.)]);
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
    tor(w, p + Z * 0.072);
    for r in [-1., 1.] {
        // No wider than the turf behind it, or its corner would stick out there like a thorn.
        w.block(0.313, Bruchstein, STEIN, p + V(r * 1.408, 0.689, 0.), V(0.482, 1.438, 0.368));
        bau.platz(if r > 0. { "bier" } else { "wein" }, V(r * 1.894, 0., 2.326), 0.);
    }
    dorf::lampe(w, bau, p + V(1.493, 1.733, 0.373));
}
/// A turf bank follows the vault at the portal, flattens towards the rear and runs out into the meadow.
fn boeschung(w: &mut Werk) {
    let (n, m) = if w.nah { (30, 22) } else { (12, 9) };
    let ort = |u: f32, v: f32| {
        // Behind the portal its foot runs in and out, dug by hand and washed by the rain.
        let hinten = (1. - v * 1.25).clamp(0., 1.);
        let breit = 2.42 + 0.34 * (v * PI).sin() + hinten * (0.13 * (v * 17. + u).sin() + 0.08 * (v * 31.).cos());
        let x = u * breit + 0.07 * (7. * v + 2. * u).sin();
        let z = -2.45 + 4.27 * v + 0.1 * (u * 5. + v * 3.).cos() + hinten * 0.12 * (u * 9.).sin();
        let k = (v * 1.2).min(1.);
        let rund = 1. - u.abs().powf(2.3);
        // Its rim dives into the ground, or on a slope it would lie on the grass like a carpet.
        let tief = |t: f32| 0.26 * t + 0.8 * t.powi(5);
        let y = 3. * rund * k * k * (3. - 2. * k) - tief(1. - rund * k);
        // It slips in under the back of the arch and never lies on it.
        let unter = 2.2 * (v - 0.955).max(0.);
        V(x, y + 0.055 * (4.4 * u + 6. * v).sin() * rund - unter, z)
    };
    // Where it is steep one sees earth, the crown is bleached by the sun.
    let farbe = |p: V, steil: f32| {
        let t = (0.5 + 0.3 * (1.9 * p.0 + p.2).sin() + 0.2 * (4.7 * p.2 - p.0).cos()).clamp(0., 1.);
        let gras = V(0.125, 0.235, 0.045) + V(0.105, 0.12, 0.028) * t;
        // Trodden and washed bare at the foot, in patches further up.
        let fuss = ((0.5 + 0.22 * (2.3 * p.0 + 3.1 * p.2).sin() - p.1) * 1.9).clamp(0., 0.55);
        let k = ((steil - 0.62) * 1.6).clamp(0., 0.42).max(fuss);
        // Always a little greener than red: by that the shader knows turf, and the snow holds on it.
        gras * (1. - k) + V(0.33, 0.275, 0.15) * k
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
            // Every corner has its own tone, so that no patch of turf ends in a straight line.
            let [ta, tb, tc, td] = k.map(|(u, v)| farbe(ort(u, v), 1. - normale(u, v).1));
            let f = 0.594 + j as f32 * 0.109 / m as f32;
            // The picture runs on from one patch to the next, or every seam would show.
            let [ua, ub, uc, ud] = k.map(|(u, v)| [u * 3.4, v * -4.7]);
            for (ecken, normalen, toene, bild) in [([a, b, c], [na, nb, nc], [ta, tb, tc], [ua, ub, uc]), ([a, c, d], [na, nc, nd], [ta, tc, td], [ua, uc, ud])] {
                w.gebogen(f, Erde, ta, &ecken, &normalen, 0.);
                w.toene(Erde, &toene);
                w.bild(Erde, &bild);
            }
            let erde = w.netze.iter_mut().find(|n| matches!(n.stoff, Erde | Eisen)).unwrap();
            erde.farbe.iter_mut().rev().take(6).for_each(|c| c[3] = OFFEN);
            for _ in 0..if w.nah { 5 } else { 1 } {
                let (u, v) = (w.los.zw(0., 1.), w.los.zw(0., 1.));
                let p = if u < v { a + (b - a) * (v - u) + (c - a) * u } else { a + (d - a) * (u - v) + (c - a) * v };
                let dicht = 0.5 + 0.34 * (p.0 * 2.7 + p.2 * 1.9).sin();
                if p.1 > 0.03 && p.2 < 1.76 && w.los.zw(0., 1.) < dicht {
                    let h = w.los.zw(0.12, 0.34 - 0.12 * (p.1 / 2.9).clamp(0., 1.));
                    platz::rasen(w, p - Y * 0.03, h);
                }
            }
        }
    }
    // The vault breathes through a shaft of boards under a little roof, or everything in it would go mouldy.
    let p = V(0.34, 1.74, -0.42);
    w.block(0.72, Balken, HOLZ * 0.8, p + Y * 0.32, V(0.4, 1.14, 0.4));
    for r in [-1., 1.] {
        w.kasten(0.74, Brett, HOLZ * (0.92 + 0.1 * r), p + V(r * 0.17, 1.03, 0.), V(0.2, r * -0.13, 0.), V(0.02, 0.03, 0.), Z * 0.34);
        if w.nah {
            w.block(0.73, Balken, HOLZ * 0.62, p + V(0., 0.7, r * 0.202), V(0.26, 0.16, 0.02));
            w.block(0.73, Balken, HOLZ, p + V(r * 0.19, 0.3, 0.), V(0.05, 1.12, 0.44));
        }
    }
    // Stones that rolled down and stayed at the foot.
    for (x, z, r) in [(-2.55, 0.9, 0.2), (2.62, 0.35, 0.16), (-2.35, -0.6, 0.13), (2.3, -1.5, 0.18)] {
        gewerbe::bruchstueck(w, 0.76, V(x, -0.09, z), r * 1.15, STEIN * 1.3, true);
    }
}

/// The gate, shut. What opens is `kellertor`.
fn tor(w: &mut Werk, p: V) {
    let (r, h) = TOR;
    w.blaetter.push(((w.ursprung + p).ort(), 2. * r + 0.18, h + r + 0.1));
    w.loch(p + Z * 0.006, r, h);
    for s in [-1., 1.] {
        fluegel(w, p + X * (s * r), s);
    }
    if w.nah {
        burg::laibung(w, p, r, h, 9);
        // A sill of stone, hollowed by boots.
        w.block(0.32, Bruchstein, STEIN * 1.1, p + V(0., 0.01, 0.13), V(2. * r + 0.3, 0.07, 0.3));
    }
}
/// One leaf from its hinge at `p` to the middle. `s`: on which side the hinge is.
fn fluegel(w: &mut Werk, p: V, s: f32) {
    let (r, h) = TOR;
    let n = if w.nah { 5 } else { 1 };
    // How high the arch is so far from the hinge.
    let oben = |x: f32| h + (r * r - (r - x).powi(2)).max(0.).sqrt();
    let q = |x: f32, y: f32, z: f32| p + V(-s * x, y, z);
    for i in 0..n {
        let x = |i: usize| r * i as f32 / n as f32;
        let (a, b) = (x(i), x(i + 1) - if w.nah { 0.008 } else { 0. });
        let c = V(0.8, 0.37, 0.155) * [0.92, 1.1, 0.98, 0.86, 1.04][(i as f32 + s + 1.) as usize % 5];
        // Upright edge first: the grain runs along it.
        let mut ecken = vec![q(a, oben(a), 0.045), q(a, 0., 0.045), q(b, 0., 0.045), q(b, oben(b), 0.045)];
        let zwischen = if w.nah { 1 } else { 3 };
        ecken.extend((1..=zwischen).rev().map(|k| a + (b - a) * k as f32 / (zwischen + 1) as f32).map(|x| q(x, oben(x), 0.045)));
        if s > 0. {
            ecken.reverse();
            ecken.rotate_left(zwischen);
        }
        w.flaeche(0.94, Brett, c, &ecken);
    }
    if !w.nah {
        return;
    }
    let rundum = [Z, X, -X, Y, -Y];
    // Straps that end in a fork, and a brace under them against sagging.
    let ton = METALL * 1.5;
    for y in [0.3, h - 0.02] {
        w.seiten(0.96, Eisen, ton, q(r * 0.39, y, 0.056), V(r * 0.78, 0.062, 0.024), &rundum);
        for k in [-1., 1.] {
            w.kasten(0.96, Eisen, ton, q(r * 0.8, y + 0.045 * k, 0.056), V(-s * 0.07, 0.042 * k, 0.), V(s * 0.012 * k, 0.02, 0.), Z * (-0.012 * s));
        }
        for x in [0.12, 0.42, 0.7] {
            w.seiten(0.961, Eisen, METALL * 2.4, q(r * x, y, 0.07), V(0.032, 0.032, 0.016), &rundum);
        }
    }
    let (a, b) = (q(0.07, 0.4, 0.052), q(r - 0.1, h - 0.12, 0.052));
    w.balken(0.955, Balken, HOLZ * 0.62, a, b, 0.11, 0.03);
    // A hole for the cold air to fall through, cut as a cross.
    for m in [V(0.05, 0.17, 0.), V(0.17, 0.05, 0.)] {
        w.tafel(0.957, Erde, V(0.012, 0.01, 0.009), q(r * 0.62, h + 0.42, 0.048), X * (m.0 * 0.5), Y * (m.1 * 0.5));
    }
    // The ring to pull it by, next to the middle.
    let m = q(r - 0.13, h * 0.66, 0.062);
    w.seiten(0.961, Eisen, ton, m, V(0.07, 0.13, 0.02), &rundum);
    let ring = |i: i32| m + V((PI * i as f32 / 4.).sin() * 0.055, -0.045 + (PI * i as f32 / 4.).cos() * 0.055, 0.02);
    for i in 0..8 {
        w.balken(0.962, Eisen, METALL * 2.6, ring(i), ring(i + 1), 0.014, 0.014);
    }
    if s > 0. {
        // The strip that covers the joint is on this leaf.
        w.balken(0.956, Balken, HOLZ * 0.62, q(r, 0.02, 0.06), q(r, h + r - 0.03, 0.06), 0.075, 0.03);
    }
}
/// The gate open: the stairs behind it, painted on the opening, and both leaves with their hinges at the origin, the left one first.
pub fn kellertor() -> (Vec<Netz>, Vec<Vec<Netz>>) {
    let neu = || Werk { netze: vec![], nah: true, los: Los(17), ursprung: X * 0., achse: X, blaetter: vec![], loecher: vec![], steht: vec![] };
    let mut treppe = neu();
    stiege(&mut treppe);
    let blaetter = [-1., 1.].map(|s| {
        let mut w = neu();
        fluegel(&mut w, X * 0., s);
        w.netze
    });
    (treppe.netze, blaetter.into())
}
/// Steps down into the vault with a light at their end, in perspective: there is no room for real ones, see `fachwerk::flur`.
fn stiege(w: &mut Werk) {
    let (r, h) = TOR;
    let n = 16;
    // The sill lies in the middle of the picture's lower edge, and every ring further in belongs to a step further down.
    let ring = |t: f32| {
        let p = |x: f32, y: f32| V(x * t, (y - 0.9) * t + 0.9, 0.);
        let mut q = vec![p(-r, 0.), p(r, 0.)];
        q.extend((0..=n).map(|i| {
            let (s, c) = (PI * i as f32 / n as f32).sin_cos();
            p(r * c, h + r * s)
        }));
        q
    };
    let stufen = 7;
    let weit = |i: usize| 1. / (1. + 0.27 * i as f32);
    for i in 0..stufen {
        let (a, b) = (ring(weit(i)), ring(weit(i + 1)));
        // Daylight from outside, then dark, then the lantern below.
        let t = i as f32 / stufen as f32;
        let hell = (1. - t).powf(1.6) + 0.55 * t * t;
        for k in 1..a.len() {
            let j = (k + 1) % a.len();
            // Courses of the vault, stone by stone.
            let stein = [1., 0.8, 0.92, 0.74, 0.88][(k * 3 + i * 2) % 5];
            w.flaeche(1., Bruchstein, V(0.72, 0.64, 0.55) * (hell * stein), &[a[k], a[j], b[j], b[k]]);
        }
        // Each tread is worn bright in front and lies in the shadow of the one above it behind.
        let m = |t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        for (von, bis, ton) in [(0., 0.14, 1.75), (0.14, 0.62, 1.15), (0.62, 1., 0.36)] {
            let ([p, q], [u, v]) = (m(von), m(bis));
            w.flaeche(1., Bruchstein, V(0.95, 0.86, 0.74) * (hell * ton), &[p, q, v, u]);
        }
    }
    // At the bottom the lantern shines on the heads of two rows of casks.
    let t = weit(stufen);
    w.flaeche(1., Putz, V(1.15, 0.62, 0.26), &ring(t));
    for (x, y) in [(-0.62, 0.2), (0., 0.2), (0.62, 0.2), (-0.31, 0.72), (0.31, 0.72)] {
        let m = V(x * t, (y + 0.1 - 0.9) * t + 0.9, 0.004);
        for (g, c, z) in [(0.3, V(0.16, 0.07, 0.03), 0.), (0.24, V(0.78, 0.36, 0.13), 0.002)] {
            let rund: Vec<_> = (0..10).map(|i| m + V((PI * i as f32 / 5.).cos() * g * t, (PI * i as f32 / 5.).sin() * g * t, z)).collect();
            w.flaeche(1., Brett, c, &rund);
        }
    }
}
