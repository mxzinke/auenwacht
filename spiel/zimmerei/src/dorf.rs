use super::*;
use fachwerk::{TRAUFE, Wand};
use std::f32::consts::PI;
pub fn baue(w: &mut Werk, bau: &mut Bau, art: Art) {
    match art {
        Marktplatz => platz::markt(w, bau),
        Muehle => muehle::muehle(w, bau),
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
    let (s, c, k, putz, laden) = match w.mundart {
        // The tavern has turrets, no thatcher goes near them.
        Some(m) => {
            let (dach, wand, laden) = (0..4).map(|i| m.wahl(w.los.0 % 8 + i)).find(|x| art != Taverne || x.0.0 != Stroh).unwrap_or(m.wahl(0));
            (dach.0, dach.1, m.steil(k), wand, laden)
        }
        None => (s, c, k, putz, laden),
    };
    let k = k * w.los.zw(0.97, 1.03);
    let z = t / 2.;
    let h = TRAUFE + sockel;
    let kragt = if art == Taverne { 0.24 } else { 0. };
    let vor = 0.16;
    let tiefe = t + 2. * kragt;
    let unten = |w: &mut Werk| {
        w.block(0.106, Bruchstein, STEIN, Y * ((sockel - 0.34) * 0.5), V(b, sockel + 1.26, t));
        haus::ecksteine(w, b, t, sockel + if art == Taverne { 0.28 } else { 0.4 });
    };
    if art != Taverne {
        unten(w);
    } else {
        // A close neighbour narrows the eaves, not the stone storey: its windows reach above `schmiege`'s head height.
        w.eigen(|w| {
            unten(w);
            for (u, d) in [(X, t), (-X, t), (Z, b), (-Z, b)] {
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
        });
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
        // The turrets hang on both ends of one diagonal.
        let wand = if art == Taverne { wand.turm(if i % 2 == 0 { 1. } else { -1. }) } else { wand };
        w.lokal(Y * sockel + u.kreuz(Y) * (d / 2. - 0.14), u, |w| wand.stelle(w, i % 2 == 0, k, putz.0, putz.1, i == 0));
    }
    let first = tiefe + 2. * vor;
    let form = dach::Dach::neu(b, first, h, k).weit(0.66, 0.42);
    let turm = |r: f32| (art == Taverne).then_some(ecke::Durchlass { m: V(b / 2. - 0.08, 0., tiefe / 2. - 0.08) * r, r: 0.89, n: 8 });
    ecke::mit_durchlass(w, turm(1.), |w| ecke::mit_durchlass(w, turm(-1.), |w| form.decke(w, s, c)));
    dachdecker::plane(w, bau, X, first, &form);
    if art != Handwerkerhaus && art != Bauernhof {
        fachwerk::balkon(w, V(0., h + 0.02, tiefe / 2. + vor - 0.05), 2.3, 0.84, vor + 0.02);
    }
    if art != Taverne {
        bau.treppe = Some(haus::treppe(w, tuer, t, sockel));
    }
    bau.tuer = [tuer, z + if art == Berghuette { 2.25 } else { 1.15 }];
    // At the tavern between two windows: beside the door stands the post of its porch.
    let neben = if art == Taverne { 2.58 } else { 0.92 };
    lampe(w, bau, V(tuer - neben, 2.42 + if art == Berghuette { sockel } else { 0. }, z + 0.231));
    let schlot = V(-1.154, h + b * k * 0.5 + 0.9, -z * 0.5);
    kamin(w, bau, schlot, 0.84);
    form.kragen(w, schlot, 0.84, s);
    match art {
        Bauernhof => {
            heu::haufen(w, V(-0.74, 0., z + 0.93), 0.971, 0);
            bau.platz("korn", V(-2.893, 0., z + 0.74), 0.);
            bau.platz("wolle", V(1., 0., z + 0.66), 0.);
        }
        Berghuette => {
            w.lokal(Y * sockel, X, |w| haus::vordach(w, tuer, z, Some(haus::schlaegel_und_eisen)));
            // What they brought down for the wall that never gets finished: rough stones beside the house, the large ones below.
            for (l, y, vor, r) in [
                (1.55, 0., 0.42, 0.3),
                (2.1, 0., 0.5, 0.34),
                (2.7, 0., 0.43, 0.29),
                (3.18, 0., 0.5, 0.24),
                (1.82, 0.3, 0.36, 0.25),
                (2.4, 0.33, 0.38, 0.27),
                (2.9, 0.27, 0.34, 0.2),
            ] {
                let c = V(1.24, 1.1, 0.92) * w.los.zw(0.85, 1.1);
                gewerbe::bruchstueck(w, 0.968, V(-b / 2. - vor, y, l), r, c, true);
            }
            bau.platz("stein", V(-1.371, 0., z + 1.325), 0.);
            bau.platz("eisen", V(-0.35, 0., z + 0.83), 0.);
        }
        Handwerkerhaus => {
            w.eigen(|w| markise(w, V(-2.8, 3.124, z), 2.02, 1.612, BLAU, 0.52));
            // Only the goods lie under the awning. Bench and loom stand in the open, where one can see what is done there.
            let p = V(-2.8, 0., z + 0.971);
            tisch(w, p, 1.35);
            weberei::auslage(w, p);
            w.eigen(|w| weberei::weberei(w, z));
        }
        _ => {
            for r in [-1., 1.] {
                w.lokal(Y * sockel, X, |w| haus::gaube(w, b, k, r, s, c, 1.03));
                let p = V(3.128 * r, 0., z + 0.918);
                tisch(w, p, 2.17);
                for j in [-1., 1.] {
                    bank(w, p + Z * (j * 0.802), 2.245);
                }
            }
            let decke = ecke::Decke { form: &form, achse: X, um: X * 0. };
            for d in [1., -1.].into_iter().filter_map(turm) {
                ecke::erker(w, d, decke, sockel + 0.47, h - 0.1, 2.8, dach::dachton(s, c));
            }
            haus::vordach(w, 0., z, None);
            bau.platz("bier", V(3.135, 0.935, z + 0.993), 0.);
            bau.platz("wein", V(-3.135, 0.935, z + 0.993), 0.);
        }
    }
}

pub fn lampe(w: &mut Werk, bau: &mut Bau, p: V) {
    // Small enough for any alley: `schmiege` would press it flat into the wall.
    w.eigen(|w| {
        w.block(0.955, Eisen, METALL, p + V(0., 0.218, -0.157), V(0.142, 0.073, 0.573));
        laternenkorb(w, p);
    });
    bau.lichter.push((p + Z * 0.123).ort());
}
/// The lantern alone, without the iron that carries it. `p` is the middle of the glass.
pub fn laternenkorb(w: &mut Werk, p: V) {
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
/// A flared crown with iron round it and a pot of fired clay. In dark metal with a hoop it looked like a barrel.
pub fn kopf(w: &mut Werk, p: V, b: f32) {
    const TON: V = V(0.46, 0.17, 0.085);
    w.block(0.913, Bruchstein, STEIN * 1.25, p - Y * 0.06, V(b + 0.2, 0.17, b + 0.2));
    let r = b * 0.36;
    if !w.nah {
        w.kranz(0.918, Erde, TON, p, &[(r, 0.), (r * 0.86, 0.52), (0., 0.56)], 5);
        return;
    }
    w.block(0.911, Bruchstein, STEIN, p - Y * 0.2, V(b + 0.1, 0.12, b + 0.1));
    w.block(0.914, Eisen, METALL * 1.7, p - Y * 0.52, V(b + 0.075, 0.09, b + 0.075));
    w.kranz(0.918, Erde, TON, p, &[(r * 1.2, 0.02), (r, 0.1), (r * 0.86, 0.5), (r * 0.97, 0.53), (r * 0.97, 0.58), (r * 0.7, 0.58), (r * 0.7, 0.4)], 12);
    w.kranz(0.92, Erde, TON * 1.25, p, &[(r * 0.99, 0.2), (r * 1.02, 0.21), (r * 0.99, 0.29), (r * 0.93, 0.3)], 12);
    w.kranz(0.919, Erde, V(0.02, 0.017, 0.015), p, &[(r * 0.72, 0.42), (0., 0.42)], 12);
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
/// Thrown down for the flock: flat, ragged, trodden at the edge. It is fresh every day, so no snow stays on it.
pub fn futterheu(w: &mut Werk, p: V) {
    w.gewischt(|w| {
        w.kranz(0.49, Brett, reet::REET * 1.1, p, &[(0.62, -0.02), (0.5, 0.09), (0.3, 0.2), (0., 0.25)], if w.nah { 11 } else { 6 });
        for j in 0..if w.nah { 90 } else { 0 } {
            let weit = ((j as f32 + 0.5) / 90.).sqrt();
            let r = kreis(j as f32 * 2.4) * (0.7 * weit);
            let hoch = 0.02 + 0.24 * (1. - weit);
            let d = kreis(j as f32 * 5.1) * w.los.zw(0.09, 0.2);
            let ton = STROH * w.los.zw(0.9, 1.4);
            let auf = w.los.zw(-0.02, 0.07);
            w.balken(0.49, Brett, ton, p + r + Y * hoch - d, p + r + Y * (hoch + auf) + d, 0.014, 0.014);
        }
    });
}

/// How far the cloth of an awning hangs down at the share `u` of its depth and `x` of its half width.
fn bauch(u: f32, x: f32) -> f32 {
    0.23 * (PI * u.powf(0.95)).sin() * (1. - x.abs().powf(1.6)) + 0.05 * u * (1. - x * x)
}
/// Striped cloth on two poles, sagging between them, with a scalloped edge.
pub fn markise(w: &mut Werk, p: V, b: f32, t: f32, c: V, rahmen: f32) {
    // The far cloth throws the shadow: it has to hang as low as the near one.
    let tiefer = if w.nah { 0. } else { 0.035 };
    for r in [-1., 1.] {
        let a = p + X * (r * (b / 2. - 0.118));
        let e = a + Z * t - Y * 0.622;
        w.pfahl(0.294, e - Y * e.1, e.1, 0.121);
        // Right below the cloth where it sags beside the pole.
        let unter = Y * (0.045 + tiefer);
        w.brett(rahmen, EICHE, a - unter, e - unter, 0.1);
    }
    let bahnen = if b < 2.2 { 5 } else { 9 };
    let n = if w.nah { 10 } else { 3 };
    // It lies on the upper pole before it falls.
    let auflage = 0.06;
    let ganz = t + auflage;
    for i in 0..bahnen {
        let x = (i as f32 + 0.5) / bahnen as f32 * 2. - 1.;
        let farbe = if i % 2 == 0 { c } else { LEINEN };
        let punkt = |j: i32, seite: f32| {
            let z = j as f32 / n as f32 * ganz - auflage;
            let (u, x) = ((z / t).max(0.), x + seite / bahnen as f32);
            p + V(x * b * 0.5, 0.081 - 0.622 * u - bauch(u, x) - tiefer, z)
        };
        w.gespannt(p.2 - auflage, ganz, |w| {
            let auf = AUFGEROLLT[0];
            let beide = |w: &mut Werk, p: &[V], c: V, d: V| {
                w.flaeche(auf, Tuch, c, p);
                if w.nah {
                    let mut q = p.to_vec();
                    q.reverse();
                    w.flaeche(auf, Tuch, d, &q);
                }
            };
            for j in 0..n {
                let (a, b, d, e) = (punkt(j, -1.), punkt(j + 1, -1.), punkt(j + 1, 1.), punkt(j, 1.));
                for p in [[a, b, d], [a, d, e]] {
                    beide(w, &p, farbe, farbe * 0.789);
                }
                // The hem at the sides and behind the pole, or it is cut out of paper.
                let saum = Y * -0.05;
                if w.nah && i == 0 {
                    beide(w, &[a + saum, b + saum, b, a], farbe * 0.9, farbe * 0.7);
                }
                if w.nah && i == bahnen - 1 {
                    beide(w, &[d + saum, e + saum, e, d], farbe * 0.9, farbe * 0.7);
                }
                if w.nah && j == 0 {
                    beide(w, &[e + saum * 2., a + saum * 2., a, e], farbe * 0.9, farbe * 0.7);
                }
            }
        });
        let (l, r) = (punkt(n, -1.), punkt(n, 1.));
        if !w.nah {
            continue;
        }
        // The valance: one rounded tongue to each stripe.
        let zunge = |k: i32| {
            let s = k as f32 / 4.;
            l + (r - l) * (0.5 - 0.5 * (PI * s).cos()) - Y * (0.13 + 0.15 * (PI * s).sin()) + Z * 0.056
        };
        let (lv, rv) = (l + Z * 0.056, r + Z * 0.056);
        w.flaeche(0.817, Tuch, farbe, &[l, lv, rv, r]);
        let fest = l.1.min(r.1);
        let vorn = [lv, zunge(0), zunge(1), zunge(2), zunge(3), zunge(4), rv];
        let mut hinten = vorn;
        // Both fans start at the same corner, or one shows through the other when they bend.
        hinten[1..].reverse();
        w.lose_vorn(fest, |w| {
            w.flaeche(0.817, Tuch, farbe * 1.04, &vorn);
            w.flaeche(0.817, Tuch, farbe * 0.7, &hinten);
        });
    }
}
pub fn stand(w: &mut Werk, c: V) {
    for r in [-1., 1.] {
        w.pfahl(0.274, V(r * 1.395, 0., -0.891), 2.8, 0.137);
    }
    w.block(0.361, Balken, EICHE, V(0., 2.808, -0.891), V(3.135, 0.136, 0.128));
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
