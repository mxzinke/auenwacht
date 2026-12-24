use super::*;
use fachwerk::{TRAUFE, Wand};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
pub fn baue(w: &mut Werk, bau: &mut Bau, art: Art) {
    match art {
        Marktplatz => markt(w, bau),
        Muehle => muehle(w, bau),
        Bauernhof | Berghuette | Handwerkerhaus | Taverne => langhaus(w, bau, art),
        _ => unreachable!(),
    }
}

fn langhaus(w: &mut Werk, bau: &mut Bau, art: Art) {
    let [b, t] = bau.mass;
    let rot = |a: f32, b: f32| V(ROT.0 * a, ROT.1 * b, ROT.2 * b.min(1.1));
    let (s, c, k, sockel, putz, laden) = match art {
        Bauernhof => (Stroh, reet::REET, 1.02, 0., (Putz, haus::HONIG), haus::TANNE),
        Berghuette => (Schindel, GRAUHOLZ, 0.96, 0.862, (Brett, HOLZ), haus::ROST),
        Taverne => (Ziegel, rot(0.92, 0.85), 1.04, 2.794, (Putz, haus::CREME), haus::ROST),
        _ => (Ziegel, rot(1.1, 1.4), 1.06, 0., (Putz, haus::ROSE), haus::TANNE),
    };
    let k = k * w.los.zw(0.97, 1.03);
    let z = t / 2.;
    let h = TRAUFE + sockel;
    let kragt = if art == Taverne { 0.24 } else { 0. };
    let vor = 0.16;
    let tiefe = t + 2. * kragt;
    w.block(0.106, Bruchstein, STEIN, Y * ((sockel - 0.34) * 0.5), V(b, sockel + 1.26, t));
    haus::ecksteine(w, b, t, sockel + if art == Taverne { 0.28 } else { 0.4 });
    if art == Taverne {
        for (u, _, d) in [(X, b, t), (-X, b, t), (Z, t, b), (-Z, t, b)] {
            w.lokal(u.kreuz(Y) * (d / 2.), u, |w| {
                for j in -2..=2 {
                    let p = X * (j as f32 * 1.72);
                    if j == 0 && u.0 > 0. {
                        burg::bogen(w, p + Y * 0.04, 0.816, 1.944, true);
                    } else {
                        burg::bogen(w, p + Y * 1.088, 0.478, 1.145, false);
                    }
                }
            });
        }
        // The upper floor stands out on carved brackets.
        w.block(0.182, Balken, EICHE, Y * (sockel + 0.38), V(b, 0.18, tiefe));
        for u in [X, -X] {
            w.lokal(X * 0., u, |w| {
                for j in 0..6 {
                    if w.nah || j % 5 == 0 {
                        fachwerk::knagge(w, 0.184, HOLZ * 0.72, V((b / 2. - 0.25) * (j as f32 / 2.5 - 1.), sockel + 0.3, z - 0.02), kragt + 0.06, 0.55, 0.2);
                    }
                }
            });
        }
    }
    let mut tuer = 0.;
    for (i, u) in [X, -Z, -X, Z].into_iter().enumerate() {
        let (l, d) = if i % 2 == 0 { (b, tiefe) } else { (tiefe, b) };
        let wand = Wand::neu(l, i + if art == Taverne { 4 } else { 0 }, true).laden(laden).bretter(vor, i == 0 && art != Handwerkerhaus && art != Bauernhof);
        if let Some(x) = wand.tuer() {
            tuer = x;
        }
        w.lokal(Y * sockel + u.kreuz(Y) * (d / 2. - 0.14), u, |w| wand.stelle(w, i % 2 == 0, k, putz.0, putz.1, i == 0));
    }
    let first = tiefe + 2. * vor;
    let form = dach::Dach::neu(b, first, TRAUFE, k).weit(0.66, 0.42);
    w.lokal(Y * sockel, X, |w| form.decke(w, s, c));
    dachdecker::plane(w, bau, X, first, &form);
    if art != Handwerkerhaus && art != Bauernhof {
        fachwerk::balkon(w, V(0., h + 0.02, tiefe / 2. + vor - 0.05), 2.3, 0.84, vor + 0.02);
    }
    if art != Taverne {
        let n = if art == Berghuette { 7 } else { 3 };
        for j in 1..=n {
            let y = (sockel + 0.63) * j as f32 / n as f32;
            w.block(0.167, Bruchstein, STEIN, V(tuer, y / 2., z + (n - j) as f32 * 0.291 + 0.132), V(1.46, y, 0.292));
        }
    }
    bau.tuer = [tuer, z + if art == Berghuette { 2.25 } else { 1.15 }];
    lampe(w, bau, V(tuer - 0.92, 2.42 + if art == Berghuette { sockel } else { 0. }, z + 0.231));
    let schlot = V(-1.154, h + b * k * 0.5 + 0.9, -z * 0.5);
    kamin(w, bau, schlot, 0.84);
    match art {
        Bauernhof => {
            heuhaufen(w, V(-0.74, 0., z + 0.91), 0.971);
            bau.platz("korn", V(-2.893, 0., z + 0.74), 0.);
            bau.platz("wolle", V(1., 0., z + 0.66), 0.);
        }
        Berghuette => {
            w.lokal(Y * sockel, X, |w| haus::vordach(w, tuer, z, false));
            for i in 0..6 {
                let m = V(-2.64 + (i % 3) as f32 * 0.712, 0.329 + (i / 3) as f32 * 0.551, z + 0.446);
                w.kranz(0.968, Bruchstein, STEIN * 0.63, m, &[(0.38, -0.292), (0.512, 0.056), (0.284, 0.297), (0., 0.388)], if w.nah { 8 } else { 4 });
            }
            bau.platz("stein", V(-1.371, 0., z + 1.325), 0.);
            bau.platz("eisen", V(-0.35, 0., z + 0.83), 0.);
        }
        Handwerkerhaus => {
            markise(w, V(-1.42, 3.124, z), 4.675, 1.612, BLAU, 0.52);
            tisch(w, V(-1.42, 0., z + 0.971), 3.051);
            for (j, name) in ["werkzeug", "eisen", "tuch"].into_iter().enumerate() {
                bau.platz(name, V(-2.36 + j as f32, 0.935, z + 0.977), 0.);
            }
        }
        _ => {
            for r in [-1., 1.] {
                w.lokal(Y * sockel, X, |w| haus::gaube(w, b, k, r, s, c));
                let p = V(3.128 * r, 0., z + 0.918);
                tisch(w, p, 2.17);
                for j in [-1., 1.] {
                    bank(w, p + Z * (j * 0.802), 2.245);
                }
            }
            haus::haengeturm(w, V(b / 2. - 0.52, 0., tiefe / 2. - 0.48), 0.98, sockel + 0.47, h + 2.3, 3., dach::dachton(s, c));
            haus::haengeturm(w, V(0.52 - b / 2., 0., 0.48 - tiefe / 2.), 0.98, sockel + 0.47, h + 2.3, 3., dach::dachton(s, c));
            haus::vordach(w, 0., z, false);
            bau.platz("bier", V(3.135, 0.935, z + 0.993), 0.);
            bau.platz("wein", V(-3.135, 0.935, z + 0.993), 0.);
        }
    }
}

pub fn lampe(w: &mut Werk, bau: &mut Bau, p: V) {
    w.block(0.955, Eisen, METALL, p + V(0., 0.218, -0.157), V(0.142, 0.073, 0.573));
    for r in [-1., 1.] {
        w.block(if w.nah { 0.984 } else { 1. }, Eisen, METALL, p + Y * (r * 0.182), V(0.278, 0.062, 0.278));
    }
    if w.nah {
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                w.block(0.975, Eisen, METALL, p + V(x, 0., z) * 0.11, V(0.031, 0.36, 0.031));
            }
        }
    }
    w.block(1., Glas, STROH, p, V(0.211, 0.326, 0.211));
    bau.lichter.push((p + Z * 0.123).ort());
}
pub fn schacht(w: &mut Werk, p: V, b: f32) {
    if !w.nah {
        w.block(0.555, Bruchstein, STEIN * 1.05, V(p.0, p.1 / 2., p.2), V(b, p.1, b));
        return;
    }
    for j in 0..4 {
        let h = p.1 * 0.25;
        w.block(0.172 + j as f32 * 0.128, Bruchstein, STEIN * 1.05, V(p.0, h * (j as f32 + 0.5), p.2), V(b, h, b));
    }
    eckziegel(w, p, b);
}
/// Brick and stone take turns at the corners of what stands in the open.
pub fn eckziegel(w: &mut Werk, p: V, b: f32) {
    let l = b * 0.4;
    for i in 0..7 {
        let y = p.1 - 0.34 - i as f32 * 0.32;
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                let c = if i % 2 == 0 { V(0.98, 0.33, 0.17) } else { STEIN * 1.3 } * w.los.zw(0.88, 1.12);
                let d = if (i % 2 == 0) == (x * z > 0.) { V(l, 0.3, l * 0.68) } else { V(l * 0.68, 0.3, l) };
                w.block(0.565, Bruchstein, c, V(p.0 + x * (b * 0.5 + 0.022 - d.0 * 0.5), y, p.2 + z * (b * 0.5 + 0.022 - d.2 * 0.5)), d);
            }
        }
    }
}
/// A flared crown with iron round it and a pot of sheet metal under a hood.
pub fn kopf(w: &mut Werk, p: V, b: f32) {
    w.block(0.913, Bruchstein, STEIN * 1.25, p - Y * 0.06, V(b + 0.2, 0.17, b + 0.2));
    let r = b * 0.36;
    if !w.nah {
        w.kranz(0.918, Eisen, METALL * 2.4, p, &[(r, 0.), (r * 0.86, 0.52), (0., 0.56)], 5);
        return;
    }
    w.block(0.911, Bruchstein, STEIN, p - Y * 0.2, V(b + 0.1, 0.12, b + 0.1));
    w.block(0.914, Eisen, METALL * 1.7, p - Y * 0.52, V(b + 0.075, 0.09, b + 0.075));
    w.kranz(0.918, Eisen, METALL * 2.6, p, &[(r * 1.2, 0.02), (r, 0.1), (r * 0.86, 0.5), (r * 0.97, 0.53), (r * 0.97, 0.58), (r * 0.7, 0.58), (r * 0.7, 0.4)], 12);
    w.kranz(0.92, Eisen, KUPFER, p, &[(r * 0.99, 0.2), (r * 1.02, 0.21), (r * 0.99, 0.29), (r * 0.93, 0.3)], 12);
    w.kranz(0.919, Eisen, METALL * 0.3, p, &[(r * 0.72, 0.42), (0., 0.42)], 12);
}
pub fn kamin(w: &mut Werk, bau: &mut Bau, p: V, b: f32) {
    schacht(w, p, b);
    kopf(w, p, b);
    bau.rauch.push((p + Y * 0.62).ort());
}
pub fn tisch(w: &mut Werk, p: V, b: f32) {
    for r in [-1., 1.] {
        for j in [-1., 1.] {
            w.pfahl(0.943, p + V(r * (b / 2. - 0.199), 0., j * 0.302), 0.84, 0.115);
        }
    }
    w.block(0.949, Brett, HOLZ, p + Y * 0.886, V(b, 0.098, 0.853));
}
pub fn bank(w: &mut Werk, p: V, b: f32) {
    for r in [-1., 1.] {
        w.block(0.944, Balken, EICHE, p + V(r * (b / 2. - 0.182), 0.218, 0.), V(0.141, 0.436, 0.398));
    }
    w.block(0.956, Brett, HOLZ, p + Y * 0.471, V(b, 0.085, 0.467));
}
pub fn heuhaufen(w: &mut Werk, p: V, f: f32) {
    w.kranz(f, Stroh, reet::REET, p, &[(0.786, 0.), (0.848, 0.34), (0.75, 0.551), (0.76, 0.611), (0.52, 1.168), (0.34, 1.406), (0., 1.63)], if w.nah { 16 } else { 8 });
    if w.nah {
        for j in 0..45 {
            let r = kreis(j as f32 * 2.4);
            let h = w.los.zw(0.341, 0.584);
            w.brett(f, STROH * 1.26, p + r * 0.876, p + r * 0.734 + Y * h, 0.029);
        }
    }
}

pub fn markise(w: &mut Werk, p: V, b: f32, t: f32, c: V, rahmen: f32) {
    for r in [-1., 1.] {
        let a = p + X * (r * (b / 2. - 0.118));
        let e = a + Z * t - Y * 0.622;
        w.pfahl(0.294, e - Y * e.1, e.1, 0.121);
        w.brett(rahmen, EICHE, a, e, 0.105);
    }
    let n = if w.nah { 6 } else { 1 };
    for i in 0..9 {
        let x = (i as f32 - 4.) * b / 9.;
        let farbe = if i % 2 == 0 { c } else { LEINEN };
        let punkt = |j: i32, seite: f32| {
            let u = j as f32 / n as f32;
            let x = x + seite * b / 18.;
            let bauch = (1. - (2. * x / b).powi(2) * 1.68).max(0.);
            p + V(x, 0.081 - 0.622 * u - 0.152 * (PI * u).sin() * bauch, u * t)
        };
        for j in 0..n {
            let (a, b, d, e) = (punkt(j, -1.), punkt(j + 1, -1.), punkt(j + 1, 1.), punkt(j, 1.));
            for [p, q, r] in [[a, b, d], [a, d, e]] {
                w.flaeche(0.784, Tuch, farbe, &[p, q, r]);
                if w.nah {
                    w.flaeche(0.784, Tuch, farbe * 0.789, &[r, q, p]);
                }
            }
        }
        if !w.nah {
            continue;
        }
        let q = punkt(n, 0.);
        let d = X * (b / 18.);
        w.flaeche(0.817, Tuch, farbe, &[q - d, q - d - Y * 0.188, q - Y * 0.279, q + d - Y * 0.188, q + d]);
    }
}
pub fn stand(w: &mut Werk, c: V) {
    for r in [-1., 1.] {
        w.pfahl(0.274, V(r * 1.395, 0., -0.891), 2.826, 0.137);
    }
    w.block(0.361, Balken, EICHE, V(0., 2.846, -0.891), V(3.135, 0.136, 0.128));
    markise(w, V(0., 2.837, -0.89), 3.081, 1.865, c, 0.52);
    w.block(0.622, Brett, HOLZ, V(0., 0.436, 0.501), V(2.843, 0.872, 0.739));
    if w.nah {
        for j in 0..16 {
            let p = V((j as f32 - 7.5) * 0.172, 0.456, 0.881);
            w.block(0.673, Brett, HOLZ * (0.78 + 0.24 * (j as f32).sin()), p, V(0.168, 0.883, 0.062));
        }
    }
    if w.nah {
        for j in -2..=2 {
            let p = V(j as f32 * 0.531, 0.973, 0.49);
            for r in [-1., 1.] {
                w.block(0.977, Brett, HOLZ, p + X * (0.243 * r), V(0.03, 0.172, 0.63));
                w.block(0.978, Brett, HOLZ, p + Z * (0.302 * r), V(0.496, 0.15, 0.031));
            }
        }
        w.block(0.991, Balken, EICHE, V(0., 0.88, 0.5), V(2.919, 0.094, 0.816));
    }
}
pub fn brunnen(w: &mut Werk) {
    let n = if w.nah { 18 } else { 6 };
    w.kranz(0.137, Bruchstein, STEIN, X * 0., &[(1.18, -0.8), (1.18, 0.83), (0.836, 0.83), (0.836, 0.12), (0., 0.12)], n);
    w.kranz(0.181, Erde, V(0.11, 0.269, 0.323), X * 0., &[(0.85, 0.44), (0., 0.44)], n);
    w.kranz(0.179, Bruchstein, KALK * 0.658, X * 0., &[(1.242, 0.802), (1.242, 0.998), (0.814, 0.998), (0.814, 0.802)], n);
    for r in [-1., 1.] {
        w.pfahl(0.275, X * (r * 1.049) + Y * 0.974, 1.743, 0.156);
    }
    for r in [-1., 1.] {
        w.brett(0.403, EICHE, V(r * 1.049, 2.673, -0.659), V(r * 1.049, 2.673, 0.659), 0.178);
    }
    if !w.nah {
        w.block(0.41, Balken, EICHE, Y * 2.675, V(2.243, 0.14, 0.148));
        w.pfahl(0.467, Y * 2.744, 0.817, 0.139);
    }
    if w.nah {
        for j in -5..=5 {
            let p = V(j as f32 * 0.046, 1.942, 0.);
            w.rund(0.452, Tuch, STROH, p - X * 0.022, p + X * 0.022, 0.119);
        }
        for r in [-1., 1.] {
            w.block(0.412, Balken, EICHE, V(0., 2.676, 0.536 * r), V(2.346, 0.173, 0.143));
            w.pfahl(0.467, Z * (r * 0.536) + Y * 2.744, 0.817, 0.139);
        }
    }
    w.rund(0.401, Balken, HOLZ, V(-1.164, 1.942, 0.), V(1.264, 1.942, 0.), 0.103);
    w.brett(1., EICHE, V(1.213, 1.942, 0.), V(1.213, 1.587, 0.), 0.085);
    dach::dach(w, 2.344, 1.64, 2.733, 0.693, Ziegel, ROT);
}
fn markt(w: &mut Werk, bau: &mut Bau) {
    w.block(0.051, Bruchstein, STEIN, -Y * 0.378, V(18., 0.844, 18.));
    brunnen(w);
    for i in 0..6 {
        let a = i as f32 * 1.047 + 0.6;
        bau.platz("stand", kreis(a) * (5.8 - 0.372) + Y * 0.044, a + PI);
    }
    if w.nah {
        for j in 0..32 {
            let a = TAU * j as f32 / 32.;
            let r = kreis(a);
            let c = if j % 4 == 0 { STEIN * 0.621 } else { KALK * 0.749 };
            for k in 0..3 {
                w.tafel(0.083, Bruchstein, c, r * (1.513 + k as f32 * 0.459) + Y * 0.051, Y.kreuz(r) * (0.121 + k as f32 * 0.042), -r * 0.224);
            }
        }
    }
    lampe(w, bau, V(1.031, 2.252, 0.36));
    platz::markt(w);
}
fn muehle(w: &mut Werk, bau: &mut Bau) {
    let n = 8;
    w.kranz(0.118, Bruchstein, STEIN, X * 0., &[(3.42, -0.8), (3.42, 0.57), (3.205, 0.57), (2.81, 4.216), (0., 4.216)], n);
    w.kranz(0.598, Putz, KALK, Y * 4.216, &[(2.814, 0.), (2.283, 4.175), (0., 4.175)], n);
    w.kranz(0.362, Brett, HOLZ, Y * 4.122, &[(0., 0.), (3.951, 0.), (3.951, 0.211), (0., 0.211)], n);
    for j in 0..n {
        let r = kreis(TAU * (j as f32 - 0.5) / n as f32);
        let s = kreis(TAU * (j as f32 + 0.5) / n as f32);
        w.brett(0.264, EICHE, r * 2.787 + Y * 4.186, r * 2.276 + Y * 8.393, 0.171);
        if w.nah {
            w.brett(0.37, EICHE, r * 2.851 + Y * 2.982, r * 3.857 + Y * 4.176, 0.173);
        }
        w.brett(0.932, EICHE, r * 3.876 + Y * 5.214, s * 3.876 + Y * 5.214, 0.108);
        for k in 0..if w.nah { 5 } else { 1 } {
            w.pfahl(0.93, (r + (s - r) * (k as f32 / 5.)) * 3.876 + Y * 4.319, 0.899, 0.074);
        }
        if j % 2 == 0 && j != 0 {
            let mitte = (r + s).eins();
            w.lokal(mitte * 2.464, Y.kreuz(mitte), |w| burg::bogen(w, Y * 5.36, 0.317, 0.81, false));
        }
    }
    burg::bogen(w, Z * 3.042 + Y * 0.082, 0.821, 2.019, true);
    w.kranz(0.412, Balken, EICHE, Y * 8.367, &[(0., -0.083), (2.93, -0.083), (2.93, 0.061), (0., 0.061)], 8);
    w.haube(Y * 8.367, 2.929, 2.854, Ziegel, dach::dachton(Ziegel, ROT), n);
    let p = V(0., 7.381, 4.387);
    w.rund(0.691, Balken, EICHE, p - Z * 2.51, p + Z * 0.138, 0.259);
    w.dreh(bau, p, Z, |rad| {
        rad.rund(0.936, Balken, HOLZ, -Z * 0.156, Z * 0.222, 0.381);
        for i in 0..4 {
            let a = kreis(PI * 0.25 + i as f32 * FRAC_PI_2);
            let u = V(a.0, a.2, 0.);
            let v = Z.kreuz(u);
            rad.brett(0.942, EICHE, u * 0.26, u * 6.488, 0.154);
            rad.brett(0.956, HOLZ, u * 1.594 + v * 1.271, u * 6.463 + v * 1.271, 0.09);
            for j in 0..=10 {
                let q = u * (1.59 + j as f32 * 0.487);
                rad.brett(0.955, HOLZ, q, q + v * 1.346, 0.073);
                if j < 10 {
                    rad.tafel(0.977, Tuch, LEINEN, q + u * 0.244 + v * 0.648 - Z * 0.052, v * 0.614, u * 0.244);
                    rad.tafel(0.977, Tuch, LEINEN, q + u * 0.244 + v * 0.648 - Z * 0.051, u * 0.244, v * 0.614);
                }
            }
        }
    });
    bau.platz("korn", V(-1.565, 0., 2.981), 0.);
    bau.platz("mehl", V(1.565, 0., 2.981), 0.);
    lampe(w, bau, V(1.036, 2.277, 3.179));
}
