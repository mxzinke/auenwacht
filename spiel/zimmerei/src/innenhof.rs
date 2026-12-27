use super::*;

pub fn hof(w: &mut Werk, bau: &mut Bau, stufe: u8) {
    // Leave the entire gate axis clear, even with full stores.
    let boden = Y * 0.043;
    for (name, x, z, breite) in [("stamm", -3.31, 7.36, 2.96), ("bretter", -3.31, 5.04, 3.12), ("stein", -4.04, 3.43, 1.14), ("brennholz", 2.57, 6.53, 1.16)] {
        for j in 0..2 {
            let p = boden + V(x, 0., z) + if breite > 2. { Z * 1.11 } else { X * 1.41 } * j as f32;
            bau.platz(name, p + Y * 0.11, 0.);
            if w.nah {
                // A grating of boards on two sleepers keeps the stores out of the mud, and shows where they go.
                for r in [-1., 1.] {
                    w.block(0.298, Balken, EICHE, p + X * (breite * 0.337 * r) + Y * 0.03, V(0.139, 0.06, 0.96));
                }
                for k in 0..4 {
                    let c = HOLZ * w.los.zw(0.62, 1.02);
                    let kurz = w.los.zw(0.86, 1.);
                    w.block(0.302, Brett, c, p + V(0., 0.085, -0.36 + 0.24 * k as f32), V(breite * kurz, 0.05, 0.17));
                }
            }
        }
    }
    let breit = 0.531 + 0.125 * stufe as f32;
    let ziel = if stufe < 2 { 1.88 } else { -0.57 };
    let weg = |t: f32| V(ziel * (1. - t * 3.).max(0.), 0.048, 1.23 + t * 10.88);
    let n = if w.nah { 28 } else { 6 };
    for j in 0..n {
        let a = weg(j as f32 / n as f32);
        let b = weg((j + 1) as f32 / n as f32);
        let d = X * breit;
        w.flaeche(0.118, Bruchstein, turm::SAND * 0.866, &[a - d, b - d, b + d, a + d]);
        if w.nah {
            for r in [-1., 1.] {
                let u = d * r;
                let x = X * 0.132;
                let m = (a + b) * 0.5 + u + X * (0.154 * r) + Y * 0.001;
                let c = turm::SAND * w.los.zw(0.73, 1.41);
                w.tafel(0.129, Bruchstein, c, m, (b - a) * 0.468, x);
            }
        }
    }
    // The sill of the gate, and a paved ramp for the carts that meets the road wherever it lies.
    w.block(0.117, Bruchstein, turm::SAND * 0.95, V(0., -0.38, 12.02), V(2.86, 0.84, 1.7));
    let n = if w.nah { 7 } else { 1 };
    let rampe = |i: usize, x: f32| {
        let t = i as f32 / n as f32;
        V(x * (1.43 + 0.22 * t), 0.04 - 0.76 * t * (0.72 + 0.28 * t), 12.84 + 2.1 * t)
    };
    for i in 0..n {
        let c = turm::SAND * if n == 1 { 0.86 } else { w.los.zw(0.78, 0.98) };
        let (l, r) = ([rampe(i, -1.), rampe(i + 1, -1.)], [rampe(i, 1.), rampe(i + 1, 1.)]);
        w.flaeche(0.118, Bruchstein, c, &[l[1], r[1], r[0], l[0]]);
        for (o, u) in [(l[0], l[1]), (r[1], r[0])] {
            w.flaeche(0.118, Bruchstein, turm::SAND * 0.7, &[V(o.0, -0.79, o.2), V(u.0, -0.79, u.2), u, o]);
        }
    }
    if stufe >= 2 {
        // A second approach leads around the well to the chapel steps.
        for j in 0..12 {
            let x = j as f32 * 0.438;
            let p = V(x + 0.518, 0.046, 5.417 - ((x - 3.092) * 1.207).max(0.));
            w.tafel(0.124, Bruchstein, turm::SAND * 0.721, p, X * 0.21, -Z * 0.427);
        }
    }
    dorf::heuhaufen(w, V(-7.846, 0.043, 1.893), 0.933);
    let p = V(3.128, 0.043, 3.74);
    if w.nah {
        platz::fleck(w, p + Y * 0.002, X * 1.68, Z * 1.328, BODEN * 0.71);
        for j in 0..14 {
            let d = kreis(j as f32 * std::f32::consts::TAU / 14.);
            let c = turm::SAND * w.los.zw(0.78, 1.22);
            w.tafel(0.138, Bruchstein, c, p + d * 1.072 + Y * 0.009, d * 0.183, Y.kreuz(d) * 0.211);
        }
        for (x, z) in [(2.56, 2.67), (4.17, 4.11), (-4.75, 2.643), (-4.868, 7.37), (4.396, 6.986), (-7.12, 2.349), (-2.39, 8.981)] {
            for j in 0..4 {
                let q = boden + V(x, 0., z) + kreis(j as f32 * 2.29) * 0.194;
                let h = w.los.zw(0.146, 0.35);
                platz::gras(w, q, h);
            }
        }
    }
    w.kranz(
        0.131,
        Bruchstein,
        turm::SAND,
        p,
        &[(0.871, 0.), (0.865, 0.645), (0.928, 0.652), (0.928, 0.82), (0.672, 0.836), (0.663, 0.347), (0., 0.347)],
        if w.nah { 14 } else { 7 },
    );
    w.kranz(0.181, Erde, V(0.11, 0.269, 0.323), p, &[(0.688, 0.49), (0., 0.49)], 10);
    if stufe >= 1 {
        for r in [-1., 1.] {
            w.pfahl(0.359, p + X * (r * 0.769) + Y * 0.804, 1.479, 0.124);
        }
        w.brett(0.412, HOLZ, p + V(-0.922, 2.259, 0.), p + V(0.922, 2.259, 0.), 0.135);
        w.brett(0.519, STROH, p + Y * 2.236, p + Y * 0.779, 0.032);
        w.kranz(0.838, Brett, HOLZ, p, &[(0., 0.766), (0.144, 0.766), (0.183, 1.031), (0.157, 1.031), (0.111, 0.798), (0., 0.798)], if w.nah { 10 } else { 5 });
        if w.nah {
            for y in [0.811, 0.977] {
                let r = 0.16 + (y - 0.811) * 0.137;
                w.kranz(0.865, Eisen, METALL, p, &[(r, y), (r + 0.003, y + 0.024)], 10);
            }
        }
        puppe(w, V(8.049, 0.043, -0.6));
    }
    if stufe >= 2 {
        w.lokal(V(9.215, 0.043, -2.116), Z, |w| zier::waesche(w, OXID));
        w.lokal(V(-9.633, 0.043, -0.98), kreis(1.38), |w| zier::wagen(w, None, Zier::Handkarren));
    }
    if stufe >= 3 {
        beet(w, V(-5.736, 0.043, 1.684));
        schleifstein(w, V(-3.16, 0.043, 1.626));
    }
    if stufe >= 4 {
        land::fass(w, V(-5.742, 0.043, 2.61), 0.396, 0.952);
    }
    if stufe < 4 {
        einrichtung(w, stufe);
    }
    if w.nah {
        for i in 0..27 {
            let p = kreis(i as f32 * 0.139 + 0.613) * 11.74 + boden;
            platz::gras(w, p, 0.351);
        }
    }
}

/// What gathers along a wall where people live and stand watch. The city castle has houses there instead.
fn einrichtung(w: &mut Werk, stufe: u8) {
    // From the gate round to one's right, looking inwards; how far from the middle.
    let an = |w: &mut Werk, a: f32, r: f32, was: &mut dyn FnMut(&mut Werk)| {
        // Each with its own dice, so that it stays as it is while the castle grows, see `schnitt`.
        w.los = Los(((a + 9.) * 1e5) as u64);
        w.lokal(V(a.sin() * r, 0.043, a.cos() * r), V(-a.cos(), 0., a.sin()), |w| was(w));
    };
    // Lances and shields out of the rain.
    an(w, 0.92, 9.3, &mut |w| {
        land::unterstand(w, 3., 1.7, 2.05, Schindel, GRAUHOLZ);
        w.brett(0.72, EICHE, V(-1.2, 1.25, -0.62), V(1.2, 1.25, -0.62), 0.1);
        for i in 0..6 {
            let x = -1. + 0.38 * i as f32;
            let neigt = w.los.zw(-0.05, 0.05);
            let (u, o) = (V(x, 0.03, -0.3), V(x + neigt, 1.98, -0.66));
            w.brett(0.93, HOLZ, u, o, 0.045);
            w.rund(0.94, Eisen, METALL, o, o + (o - u).eins() * 0.24, 0.035);
        }
        if w.nah {
            for (x, c) in [(-0.7, BLAU), (0.25, OXID)] {
                w.rund(0.95, Brett, c, V(x, 0.42, 0.02), V(x, 0.46, -0.06), 0.38);
                w.rund(0.955, Eisen, METALL, V(x, 0.42, 0.02), V(x, 0.41, 0.09), 0.1);
            }
        }
    });
    an(w, -0.92, 10.2, &mut |w| {
        for (x, z, r, h) in [(-1.35, 0.1, 0.42, 1.), (-0.45, -0.1, 0.42, 1.), (-0.9, 0.85, 0.36, 0.86)] {
            land::fass(w, V(x, 0., z), r, h);
        }
        w.lokal(V(0.75, 0., 0.), V(0.995, 0., 0.1), |w| zier::kiste(w, 0.7));
        w.lokal(V(0.7, 0.67, -0.03), V(0.98, 0., -0.2), |w| zier::kiste(w, 0.8));
        w.lokal(V(1.75, 0., 0.12), V(0.97, 0., -0.24), |w| zier::kiste(w, 0.75));
    });
    // Firewood split and stacked, and the block it was split on.
    an(w, 1.62, 10.7, &mut |w| {
        for i in if w.nah { 0..30 } else { 0..0 } {
            let (reihe, lage) = (i % 10, i / 10);
            let r = w.los.zw(0.085, 0.12);
            let m = V(-1.08 + 0.24 * reihe as f32 + 0.1 * (lage % 2) as f32, 0.11 + 0.2 * lage as f32, 0.);
            let c = HOLZ * w.los.zw(0.6, 1.05);
            let lang = w.los.zw(0.3, 0.4);
            w.rund(0.86, Balken, c, m - Z * 0.36, m + Z * lang, r);
        }
        if !w.nah {
            w.block(0.86, Balken, HOLZ * 0.8, Y * 0.33, V(2.4, 0.66, 0.72));
        }
        w.rund(0.87, Balken, EICHE, V(-0.2, 0., 1.35), V(-0.2, 0.46, 1.35), 0.27);
        w.brett(0.9, HOLZ, V(-0.24, 0.5, 1.36), V(0.34, 0.84, 1.3), 0.045);
        w.block(0.91, Eisen, METALL, V(-0.22, 0.52, 1.36), V(0.05, 0.2, 0.16));
    });
    an(w, -1.95, 10.6, &mut |w| dorf::bank(w, X * 0., 1.7));
    // Behind the hall: a shed for hay and harness, washing, and beds along the sunny side.
    an(w, 2.25, 9.55, &mut |w| {
        land::unterstand(w, 3., 1.9, 2.1, Schindel, GRAUHOLZ * 0.92);
        dorf::heuhaufen(w, V(-0.6, 0., -0.1), 0.88);
        land::fass(w, V(1.05, 0., -0.45), 0.36, 0.86);
    });
    if stufe < 2 {
        w.lokal(V(7.5, 0.043, -2.5), V(0.2, 0., 0.98), |w| zier::waesche(w, if stufe == 0 { LEINEN * 0.8 } else { BLAU }));
    }
    an(w, -2.5, 9.6, &mut |w| {
        beet(w, V(-1.35, 0., 0.));
        beet(w, V(1.35, 0., 0.));
    });
    if stufe < 3 {
        // The castle grows its own herbs.
        for (x, z) in [(6.9, 3.45), (6.9, 2.1)] {
            beet(w, V(x, 0.043, z));
        }
    }
    if stufe < 2 {
        w.lokal(V(-9.633, 0.043, -0.98), kreis(1.38), |w| zier::wagen(w, None, Zier::Handkarren));
    }
}

fn puppe(w: &mut Werk, p: V) {
    w.pfahl(0.721, p, 1.793, 0.118);
    w.brett(0.731, EICHE, p + V(-0.61, 1.297, 0.), p + V(0.61, 1.297, 0.), 0.092);
    let n = if w.nah { 10 } else { 5 };
    w.kranz(0.855, Stroh, STROH, p, &[(0.202, 0.768), (0.234, 1.27), (0.136, 1.423), (0., 1.434)], n);
    w.kranz(0.892, Tuch, LEINEN, p, &[(0.096, 1.408), (0.191, 1.609), (0.132, 1.781), (0., 1.827)], n);
    if w.nah {
        for (y, r) in [(0.846, 0.214), (1.154, 0.236), (1.334, 0.196)] {
            w.kranz(0.94, Tuch, OXID, p, &[(r, y), (r - 0.008, y + 0.043)], n);
        }
        for r in [-1., 1.] {
            w.rund(0.946, Balken, METALL, p + V(-0.184, 1.646, r * 0.063), p + V(-0.201, 1.646, r * 0.063), 0.021);
        }
    }
}
fn schleifstein(w: &mut Werk, p: V) {
    for r in [-1., 1.] {
        w.pfahl(0.522, p + X * (r * 0.237), 0.677, 0.106);
        w.block(0.551, Balken, EICHE, p + V(0., 0.091, r * 0.278), V(0.814, 0.176, 0.677));
    }
    let m = p + Y * 0.618;
    w.rund(0.714, Eisen, METALL, m - X * 0.344, m + X * 0.457, 0.068);
    w.rund(0.732, Bruchstein, turm::SAND * 0.647, m - X * 0.136, m + X * 0.136, 0.396);
    w.brett(0.913, HOLZ, m + X * 0.436, m + X * 0.436 - Y * 0.246, 0.056);
}
fn beet(w: &mut Werk, p: V) {
    w.block(0.094, Erde, BODEN * 0.56, p + Y * 0.079, V(2.42, 0.158, 1.008));
    for r in [-1., 1.] {
        w.block(0.213, Brett, HOLZ, p + V(1.202 * r, 0.105, 0.), V(0.084, 0.211, 1.057));
        w.block(0.213, Brett, HOLZ, p + V(0., 0.105, 0.511 * r), V(2.425, 0.211, 0.072));
        for j in -2..=2 {
            let m = p + V(j as f32 * 0.431, 0.145, r * 0.221);
            if w.nah {
                platz::gras(w, m, 0.446);
                // In winter only the grass stays in the bed.
                w.pflanze((j + 2) as usize, |w| w.kranz(0.978, Pflanze, if j % 2 == 0 { STROH } else { OXID }, m, &[(0.017, 0.), (0.091, 0.317), (0., 0.393)], 6));
            } else {
                w.kranz(0.959, Pflanze, GRUEN, m, &[(0.192, 0.), (0., 0.362)], 5);
            }
        }
    }
}
