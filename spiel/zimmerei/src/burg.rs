use super::*;
use fachwerk::{TRAUFE, Wand};
use std::f32::consts::{PI, TAU};
const GOLD: V = V(0.94, 0.515, 0.082);
const HELL: V = V(1.86, 1.64, 1.28);
fn radial(a: f32) -> V {
    V(a.sin(), 0., a.cos())
}

pub fn burg(w: &mut Werk, bau: &mut Bau, stufe: u8) {
    let k = w.los.zw(0.95, 1.11);
    let farbe = SCHIEFER * w.los.zw(0.84, 1.08);
    ring(w, stufe);
    tor(w, bau, stufe, farbe);
    let ort = V(-6.105, 0., -2.85);
    if stufe < 2 {
        halle(w, bau, stufe);
        if stufe == 0 {
            w.lokal(ort, X, |w| {
                wehr::baue(w, bau, Vorposten);
            });
            // The watchtower supplies local anchors.
            bau.plaetze.pop();
            let licht = bau.lichter.last_mut().unwrap();
            licht[0] += ort.0;
            licht[2] += ort.2;
        } else {
            turm(w, ort, 2.184, 8.48, GRAUHOLZ);
        }
    } else {
        turm(w, ort, 2.353, 12.42 + 1.63 * (stufe - 2) as f32, farbe);
        palas(w, V(-0.57, 0., -3.63), k, farbe, stufe >= 3);
        kapelle(w, V(5.576, 0., -2.393), farbe);
        bau.rauch.push([0.71, 12.71, -5.56]);
        bau.lichter.extend([[-0.57, 3.31, 1.06], [5.576, 3.2, 1.72]]);
    }
    if stufe >= 3 {
        for r in [-1., 1.] {
            turm(w, V(r * 10.54, 0., 2.88), 1.81, if stufe == 4 { 9.12 } else { 7.28 }, farbe);
            if stufe == 4 {
                turm(w, V(r * 5.61, 0., -9.574), 1.416, 7.636, farbe);
                let m = V(r * 6.79, 0., 5.672);
                w.lokal(m, X, |w| {
                    w.block(0.114, Bruchstein, STEIN, Y * 1.961, V(3.35, 5.522, 4.55));
                    for i in [-1., 1.] {
                        w.lokal(Z * (i * 2.275), X * i, |w| {
                            bogen(w, Y * 0.047, 0.613, 1.926, true);
                            bogen(w, Y * 3.018, 0.382, 0.887, false);
                            w.flaeche(0.439, Putz, KALK, &[V(-1.675, 4.722, 0.), V(1.675, 4.722, 0.), Y * 6.263]);
                        });
                        for j in [-1., 0., 1.] {
                            w.lokal(V(i * 1.675, 0., j * 1.382), -Z * i, |w| bogen(w, Y * 2.354, 0.277, 1.218, false));
                        }
                    }
                    dach::dach(w, 3.35, 4.55, 4.722, 0.92, Ziegel, ROT * 1.17);
                });
                bau.lichter.push((m + V(0., 2.764, 2.487)).ort());
            }
        }
    }
    bau.platz("tor", V(0., 0.043, 12.264), 0.);
    bau.platz("hof", V(0., 0.043, 5.14), 0.);
    innenhof::hof(w, bau, stufe);
}

fn ring(w: &mut Werk, stufe: u8) {
    let r = 12.52;
    let winkel = 0.246;
    let n = if w.nah { 60 } else { 30 };
    let h = [1.57, 1.65, 2.202, 2.883, 3.697][stufe as usize];
    let weg = stufe >= 3;
    for j in 0..n {
        let richtung = |i| winkel + (TAU - 2. * winkel) * (i as f32 / n as f32);
        let (a, b) = (richtung(j), richtung(j + 1));
        let (d, e) = (radial(a), radial(b));
        w.flaeche(0.02, Erde, BODEN * 1.35, &[Y * 0.043, d * r + Y * 0.043, e * r + Y * 0.043]);
        let m = radial((a + b) * 0.5);
        let breite = (b - a) * r;
        let f = 0.08 + 0.07 * j as f32 / n as f32;
        let c = STEIN * w.los.zw(0.93, 1.07);
        if stufe == 0 {
            let anzahl = if w.nah { 4 } else { 1 };
            for i in 0..anzahl {
                let t = a + (b - a) * ((i as f32 + 0.5) / anzahl as f32);
                let u = radial(t);
                let p = u * r;
                let x = Y.kreuz(u) * (breite * 0.502 / anzahl as f32);
                let y = h + w.los.zw(-0.085, 0.093);
                let holz = EICHE * w.los.zw(0.84, 1.54);
                if w.nah {
                    w.kasten(f, Balken, holz, p + Y * ((y - 0.8) * 0.5), x, Y * ((y + 0.8) * 0.5), u * 0.103);
                    let spitze = p + Y * (y + 0.287);
                    let kranz = [x + u * 0.103, -x + u * 0.103, -x - u * 0.103, x - u * 0.103];
                    for j in 0..4 {
                        w.flaeche(f, Balken, holz * 1.43, &[p + Y * y + kranz[(j + 1) % 4], p + Y * y + kranz[j], spitze]);
                    }
                } else {
                    for s in [-1., 1.] {
                        w.tafel(f, Balken, holz, p + Y * 0.553, Y * 1.353, x * s);
                    }
                }
            }
            if w.nah {
                for y in [0.43, 1.267] {
                    w.brett(0.167, EICHE, d * 12.361 + Y * y, e * 12.361 + Y * y, 0.16);
                }
            }
            continue;
        }
        // Adjacent sectors share one radial edge, even on the coping.
        let mut band = |f, s, c, r1: f32, y1: f32, r2: f32, y2: f32| {
            w.flaeche(f, s, c, &[d * r1 + Y * y1, e * r1 + Y * y1, e * r2 + Y * y2, d * r2 + Y * y2]);
        };
        let (innen, aussen) = (r - 0.412, r + 0.412);
        band(f, Bruchstein, c, aussen, -0.8, aussen, h);
        band(f, Bruchstein, c, innen, h, innen, -0.8);
        band(f, Bruchstein, c, aussen, h, innen, h);
        band(0.157, Bruchstein, HELL, aussen + 0.044, h - 0.034, aussen + 0.044, h + 0.108);
        band(0.157, Bruchstein, HELL, aussen + 0.044, h + 0.108, innen - 0.046, h + 0.108);
        band(0.157, Bruchstein, HELL, innen - 0.046, h + 0.108, innen - 0.046, h - 0.034);
        if weg {
            band(0.37, Brett, HOLZ, innen, h - 0.593, innen - 1.144, h - 0.593);
            band(0.37, Balken, EICHE, innen - 1.144, h - 0.73, innen - 1.144, h - 0.593);
            if w.nah {
                w.brett(0.338, EICHE, m * innen + Y * (h - 1.641), m * (innen - 1.071) + Y * (h - 0.63), 0.15);
                w.pfahl(0.405, m * (innen - 1.102) + Y * (h - 0.645), 0.995, 0.106);
                w.brett(0.411, HOLZ, d * (innen - 1.09) + Y * (h + 0.297), e * (innen - 1.09) + Y * (h + 0.297), 0.107);
            }
        }
        if stufe >= 2 {
            w.lokal(m * (r * ((b - a) * 0.5).cos()), Y.kreuz(m), |w| {
                w.block(0.179, Bruchstein, STEIN, Y * (h + 0.416), V(breite * 0.5, 0.624, 0.754));
                if w.nah {
                    w.block(0.182, Bruchstein, HELL, Y * (h + 0.763), V(breite * 0.5 + 0.12, 0.115, 0.844));
                }
            });
        }
    }
    w.flaeche(0.02, Erde, BODEN * 1.35, &[Y * 0.043, radial(-winkel) * r + Y * 0.043, radial(winkel) * r + Y * 0.043]);
}

fn tor(w: &mut Werk, bau: &mut Bau, stufe: u8, farbe: V) {
    if stufe < 2 {
        for r in [-1., 1.] {
            for j in [-1., 1.] {
                w.pfahl(0.274, V(r * 1.804, -0.8, 11.38 + j * 0.629), 4.268, 0.256);
            }
            w.block(0.161, if stufe == 0 { Balken } else { Bruchstein }, if stufe == 0 { EICHE } else { STEIN }, V(r * 2.504, 0.633, 11.967), V(1.395, 2.866, 0.412));
        }
        for r in [-1., 1.] {
            w.block(0.374, Balken, HOLZ, V(0., 3.244, 11.38 + r * 0.632), V(4.291, 0.307, 0.238));
        }
        if stufe == 1 {
            w.lokal(Z * 11.38, X, |w| {
                for j in [-1., 1.] {
                    w.pfahl(0.429, Z * (j * 0.632) + Y * 3.381, 1.467, 0.147);
                }
                dach::dach(w, 3.873, 1.527, 3.399, 0.74, Schindel, GRAUHOLZ);
            });
        }
    } else {
        let h = 4.84 + 1.437 * (stufe - 2) as f32;
        for r in [-1., 1.] {
            turm(w, V(r * 2.997, 0., 11.37), 1.25, h, farbe);
            if stufe >= 3 {
                let p = V(r * 2.997, h + 2.25, 11.37);
                w.pfahl(0.963, p, 1.754, 0.081);
                wimpel(w, p + Y * 1.645, 1.47, if r < 0. { OXID } else { BLAU });
            }
        }
        w.block(0.41, Bruchstein, STEIN, V(0., 3.077 + (h - 3.372) * 0.5, 11.38), V(4.53, h - 3.372, 1.44));
        w.block(0.418, Bruchstein, HELL, V(0., h - 0.219, 11.38), V(4.73, 0.185, 1.59));
        for j in -2..=2 {
            w.block(0.426, Bruchstein, HELL, V(j as f32 * 0.835, h + 0.191, 11.92), V(0.448, 0.698, 0.443));
        }
        if stufe >= 3 {
            for j in -1..=1 {
                bogen(w, V(j as f32 * 1.021, 3.604, 12.112), 0.251, 0.882, false);
            }
        }
        if stufe == 4 {
            w.lokal(Z * 11.38, X, |w| {
                for r in [-1., 1.] {
                    w.pfahl(0.44, X * (r * 1.566) + Y * (h - 0.149), 1.181, 0.122);
                }
                w.lokal(X * 0., Z, |w| dach::dach(w, 2.039, 3.217, h - 0.084, 1.01, Ziegel, ROT));
            });
        }
    }
    for s in [-1., 1.] {
        let p = V(s * 1.72, 1.561, 10.824);
        w.block(0.948, Brett, HOLZ, p, V(0.168, 3.04, 1.85));
        for y in [-1., 1.] {
            w.block(0.961, Eisen, METALL, p + Y * y, V(0.21, 0.129, 1.83));
        }
        dorf::lampe(w, bau, V(s * 1.888, 2.444, 12.216));
    }
}

pub fn wimpel(w: &mut Werk, p: V, l: f32, c: V) {
    let n = if w.nah { 9 } else { 2 };
    let rand = |i: i32| {
        let t = i as f32 / n as f32;
        let q = p + V(t, -0.072 * (t * PI).sin(), 0.102 * (t * 7.).sin()) * l;
        (q, q - Y * ((1. - 0.68 * t) * 0.502 * l))
    };
    for i in 0..n {
        let (a, b) = rand(i);
        let (d, e) = rand(i + 1);
        for mut teil in [[a, b, d], [b, e, d]] {
            let farbe = if i == 0 && w.nah { LEINEN } else { c };
            w.flaeche(0.996, Tuch, farbe, &teil);
            teil.reverse();
            w.flaeche(0.996, Tuch, farbe, &teil);
        }
    }
}

fn halle(w: &mut Werk, bau: &mut Bau, stufe: u8) {
    let (b, t) = (6.142, 8.166);
    let m = V(0.716, 0., -2.737);
    let k = if stufe == 0 { 0.677 } else { 0.915 };
    w.block(0.121, Bruchstein, STEIN, m - Y * 0.17, V(b, 1.26, t));
    for (i, u) in [X, -Z, -X, Z].into_iter().enumerate() {
        let (l, d) = if i % 2 == 0 { (b, t) } else { (t, b) };
        w.lokal(m + u.kreuz(Y) * (d * 0.5 - 0.14), u, |w| {
            let wand = Wand::neu(l, i, true);
            if let Some(x) = wand.tuer() {
                for j in 1..=3 {
                    w.block(0.161, Bruchstein, STEIN, V(x, 0.106 * j as f32, 1.04 - 0.257 * j as f32), V(1.32, 0.212 * j as f32, 0.26));
                }
            }
            let (s, c) = if stufe == 0 { (Brett, HOLZ) } else { (Putz, KALK) };
            wand.stelle(w, i % 2 == 0, k, s, c, false);
        });
    }
    w.lokal(m, X, |w| dach::dach(w, b, t, TRAUFE, k, if stufe == 0 { Stroh } else { Schindel }, if stufe == 0 { reet::REET * 0.81 } else { GRAUHOLZ }));
    dorf::kamin(w, bau, m + V(-0.879, TRAUFE + k * b * 0.5 + 0.625, -1.814), 0.524);
    bau.lichter.push((m + V(1.142, 2.441, t / 2. + 0.222)).ort());
}

fn turm(w: &mut Werk, m: V, r: f32, h: f32, c: V) {
    let gross = h > 8.;
    let n = if w.nah { if gross { 32 } else { 20 } } else { 10 };
    let spitze = h + if gross { 6.22 } else { 2.32 };
    for j in 0..n {
        let a = TAU * j as f32 / n as f32;
        let b = TAU * (j + 1) as f32 / n as f32;
        let d = radial(a);
        let e = radial(b);
        let fuss = m - Y * 0.8;
        let oben = m + Y * h;
        let p = m + Y * (h + 0.09);
        let farbe = STEIN * w.los.zw(0.94, 1.04);
        let teile = if w.nah { 5 } else { 1 };
        for i in 0..teile {
            let u = fuss + (oben - fuss) * (i as f32 / teile as f32);
            let v = fuss + (oben - fuss) * ((i + 1) as f32 / teile as f32);
            w.flaeche(0.086 + 0.259 * i as f32 / teile as f32, Bruchstein, farbe, &[u + d * r, u + e * r, v + e * r, v + d * r]);
        }
        let aussen = r + 0.324;
        let ende = m + Y * spitze;
        w.flaeche(0.515, Brett, EICHE, &[oben, oben + e * aussen, oben + d * aussen]);
        w.flaeche(0.523, Balken, EICHE, &[oben + d * aussen, oben + e * aussen, p + e * aussen, p + d * aussen]);
        if !w.nah {
            w.flaeche(0.821, Schindel, c, &[p + d * aussen, p + e * aussen, ende]);
            continue;
        }
        let reihen = if gross { 17 } else { 7 };
        for i in 0..reihen {
            let t = i as f32 / reihen as f32;
            let u = (i + 1) as f32 / reihen as f32;
            let unten = p + (ende - p) * t;
            let oben = p + (ende - p) * u;
            let r1 = aussen * (1. - t);
            let r2 = aussen * (1. - u);
            let a = unten + d * (r1 + 0.061);
            let b = unten + e * (r1 + 0.061);
            let farbe = dach::schiefer(c * w.los.zw(0.72, 1.29), w.los);
            let f = 0.725 + t * 0.165;
            w.flaeche(f, Schindel, farbe * 0.49, &[unten + d * r1, unten + e * r1, b, a]);
            if i + 1 == reihen {
                w.flaeche(f, Schindel, farbe, &[a, b, ende]);
            } else {
                w.platte(f, Schindel, farbe, [oben + d * r2, a, b, oben + e * r2]);
            }
        }
        if j % 2 == 0 {
            let dir = radial((a + b) * 0.5);
            w.achse = Y.kreuz(dir);
            w.ursprung = m + dir * (r * (PI / n as f32).cos());
            w.block(0.376, Bruchstein, HELL, Y * (h - 0.306), V(0.28, 0.596, 0.423));
            if j % 4 == 0 {
                for y in if gross { vec![2.73, 6.17, h - 1.74] } else { vec![h - 1.59] } {
                    let p = Y * y;
                    w.tafel(0.947, Glas, FENSTER * 0.38, p + Z * 0.009, X * 0.112, Y * 0.51);
                    for s in [-1., 1.] {
                        w.block(0.632, Bruchstein, HELL, p + Y * (s * 0.548), V(0.479, 0.136, 0.15));
                    }
                }
            }
            w.ursprung = X * 0.;
            w.achse = X;
        }
    }
    for (y, d) in [(0.23, 0.46), (h - 0.13, 0.26)] {
        w.rund(if y < 1. { 0.13 } else { 0.389 }, Bruchstein, HELL, m + Y * (y - d / 2.), m + Y * (y + d / 2.), r + 0.187);
    }
    let p = m + Y * spitze;
    w.brett(0.932, GOLD, p - Y * 0.18, p + Y * if gross { 1.523 } else { 0.4 }, 0.079);
    if gross {
        banner(w, p + Y * 1.414);
    }
}

// A swallowtail with a fixed hoist. Reserve one repeating UV tile for the arms.
fn banner(w: &mut Werk, mast: V) {
    let (breite, hoehe) = if w.nah { (16, 6) } else { (8, 2) };
    let punkt = |i: usize, j: usize| {
        let u = i as f32 / breite as f32;
        let v = j as f32 / hoehe as f32;
        let saum = u.powi(5) * (1. - (v * 2. - 1.).abs());
        let d = V(u * 2.19 - saum * 0.39, -1.13 * v - 0.13 * (PI * u).sin(), (9. * u + v * 0.71).sin() * 0.095 * u);
        (mast + d, [64. + 2. * u, 2. * v])
    };
    for i in 0..breite {
        for j in 0..hoehe {
            let (a, b) = (punkt(i, j), punkt(i + 1, j + 1));
            for e in [[a, punkt(i, j + 1), b], [a, b, punkt(i + 1, j)]] {
                for dreieck in [e, [e[2], e[1], e[0]]] {
                    w.flaeche(0.993, Tuch, OXID, &dreieck.map(|q| q.0));
                    let netz = w.netze.iter_mut().find(|n| matches!(n.stoff, Tuch | Pflanze)).unwrap();
                    let ende = netz.uv.len();
                    netz.uv[ende - 3..].copy_from_slice(&dreieck.map(|q| q.1));
                }
            }
        }
    }
}

fn palas(w: &mut Werk, m: V, k: f32, c: V, ziegel: bool) {
    let (b, t) = (6.61, 8.35);
    let basis = 5.015;
    w.ursprung = m;
    w.block(0.126, Bruchstein, STEIN, Y * 0.974, V(b - 0.34, 3.548, t - 0.34));
    w.block(0.165, Bruchstein, STEIN, Y * 4.116, V(b - 0.34, 2.736, t - 0.34));
    w.block(0.186, Bruchstein, HELL, Y * 5.38, V(b, 0.21, t));
    w.block(0.175, Bruchstein, HELL, Y * 0.282, V(b - 0.12, 0.51, t - 0.12));
    treppe(w, t / 2., 3);
    for (i, u) in [X, -Z, -X, Z].into_iter().enumerate() {
        let (l, d) = if i % 2 == 0 { (b, t) } else { (t, b) };
        w.achse = u;
        let z = u.kreuz(Y);
        w.ursprung = m + z * (d / 2. - 0.17);
        for x in [-1.87, 0., 1.87] {
            if i == 0 && x == 0. {
                bogen(w, X * x + Y * 0.527, 0.875, 2.152, true);
            } else {
                bogen(w, X * x + Y * 1.162, 0.408, 1.097, false);
            }
            if w.nah {
                bogen(w, X * x + Y * 3.556, 0.408, 1.043, false);
            }
        }
        w.ursprung = m + z * (d / 2. - 0.14) + Y * basis;
        Wand::neu(l, i + 4, false).stelle(w, i % 2 == 0, k, Putz, KALK, true);
    }
    w.achse = X;
    w.ursprung = m + Y * basis;
    let (stoff, farbe) = if ziegel { (Ziegel, ROT) } else { (Schindel, c) };
    dach::dach(w, b, t, TRAUFE, k, stoff, farbe);
    w.block(0.543, Bruchstein, STEIN, V(1.28, 4.024, -1.93), V(0.68, 7.116, 0.74));
    w.block(0.959, Ziegel, ROT, V(1.28, 7.595, -1.93), V(0.82, 0.155, 0.87));
    w.ursprung = X * 0.;
}

pub fn bogen(w: &mut Werk, p: V, r: f32, h: f32, tuer: bool) {
    let p = p + Z * 0.016;
    let m = p + Y * h;
    let (s, c) = if tuer { (Brett, HOLZ) } else { (Glas, FENSTER) };
    w.tafel(0.946, s, c, p + Y * (h / 2.), Y * (h / 2.), -X * r);
    if !w.nah {
        return;
    }
    let n = 11;
    let richtung = |i| {
        let a = i as f32 / n as f32 * PI;
        X * a.cos() + Y * a.sin()
    };
    for i in 0..n {
        let a = richtung(i);
        let b = richtung(i + 1);
        w.flaeche(0.946, s, c, &[m, m + a * r, m + b * r]);
        let farbe = HELL * w.los.zw(0.79, 1.06);
        let d = m + Z * 0.057;
        let breite = if i == 5 { 0.268 } else { 0.168 };
        w.flaeche(0.624, Bruchstein, farbe, &[d + a * r, d + a * (r + breite), d + b * (r + breite), d + b * r]);
    }
    for j in [-1., 1.] {
        w.block(0.621, Bruchstein, HELL, p + Y * (h / 2.) + X * (j * (r + 0.084)), V(0.168, h, 0.159));
    }
    if !tuer {
        w.block(0.635, Bruchstein, HELL, p, V(r * 2. + 0.46, 0.144, 0.231));
        w.brett(0.954, HOLZ, p + Z * 0.019, m + Y * r + Z * 0.019, 0.058);
        w.block(0.956, Balken, HOLZ, m + Z * 0.02, V(2. * r, 0.071, 0.051));
    } else {
        for y in [0.42, 1.57] {
            w.block(0.971, Eisen, METALL, p + Y * y + Z * 0.028, V(2. * r, 0.097, 0.055));
        }
    }
}

fn kapelle(w: &mut Werk, m: V, c: V) {
    let (b, t, h, k) = (4.263, 7.751, 5.08, 1.24);
    w.ursprung = m;
    w.block(0.119, Bruchstein, HELL, Y * 0.082, V(b + 0.202, 1.764, t + 0.204));
    treppe(w, t / 2. + 0.102, 5);
    w.block(0.225, Bruchstein, STEIN * 1.25, Y * ((h + 0.95) * 0.5), V(b, h - 0.95, t));
    for (i, u) in [X, -Z, -X, Z].into_iter().enumerate() {
        w.achse = u;
        let z = u.kreuz(Y);
        if i % 2 == 0 {
            w.ursprung = m + z * (t / 2.);
            w.flaeche(0.395, Bruchstein, HELL, &[V(-b / 2., h, 0.), V(b / 2., h, 0.), V(0., h + b * k / 2., 0.)]);
            bogen(w, Y * 0.954, 0.796, 2.136, true);
            bogen(w, Y * 3.683, 0.368, 1.003, false);
        } else {
            w.ursprung = m + z * (b / 2.);
            for x in [-2.4, 0., 2.4] {
                bogen(w, V(x, 1.38, 0.), 0.372, 2.15, false);
            }
            for x in [-3.6, -1.2, 1.2, 3.6] {
                w.block(0.309, Bruchstein, HELL, V(x, 2.116, 0.), V(0.432, 4.232, 0.678));
            }
        }
    }
    w.achse = X;
    w.ursprung = m;
    dach::dach(w, b, t, h, k, Schindel, c * 1.07);
    let p = V(0., 6.612, 2.835);
    w.block(0.418, Bruchstein, HELL, p + Y * 0.536, V(1.531, 4.4, 1.536));
    for r in [-1., 1.] {
        w.block(0.948, Glas, FENSTER, p + V(0., 2.104, r * 0.77), V(0.634, 0.94, 0.024));
    }
    w.block(0.477, Balken, EICHE, p + Y * 2.694, V(2.073, 0.134, 2.073));
    let spitze = p + Y * 4.85;
    for j in 0..4 {
        let e = radial(PI * (0.25 + j as f32 * 0.5));
        let d = Y.kreuz(e);
        w.brett(0.512, EICHE, p + Y * 2.736 + e * 1.39, spitze, 0.102);
        w.flaeche(0.879, Schindel, c, &[p + Y * 2.736 + e * 1.39, p + Y * 2.736 + d * 1.39, spitze]);
    }
    w.brett(0.996, GOLD, spitze - Y * 0.106, spitze + Y * 1.07, 0.119);
    w.block(1., Eisen, GOLD, spitze + Y * 0.703, V(0.767, 0.114, 0.109));
    w.ursprung = X * 0.;
}

fn treppe(w: &mut Werk, z: f32, n: i32) {
    for j in 1..=n {
        let h = if n == 3 { 0.164 } else { 0.184 } * j as f32;
        w.block(0.193, Bruchstein, HELL, Y * (0.04 + h * 0.5) + Z * (z + 0.29 * (n - j) as f32 + 0.144), V(2.61, h, 0.296));
    }
}
