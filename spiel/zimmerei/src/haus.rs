use super::*;
use fachwerk::{TRAUFE, UNTEN, Wand};

pub fn haus(w: &mut Werk, bau: &mut Bau, art: Art, typ: u8) {
    let [b, t] = bau.mass;
    let wohnen = art == Wohnhaus;
    let quer = wohnen && matches!(typ, 1 | 4 | 7);
    let knie = if wohnen && matches!(typ, 2 | 4 | 6) { 1.287 } else { 0. };
    let sockel = if wohnen && matches!(typ, 1 | 6) { 0.648 } else { 0. };
    let (spannweite, first, achse) = if quer { (t, b, -Z) } else { (b, t, X) };
    let k = w.los.zw(0.91, 1.105)
        * if quer {
            0.682
        } else if knie > 0. {
            0.845
        } else {
            1.
        };
    let (s, c, putz) = if wohnen {
        match typ {
            0 => (Ziegel, ROT, V(2.84, 2.38, 1.836)),
            1 => (Schindel, V(0.209, 0.251, 0.279), V(2.53, 1.377, 0.547)),
            2 => (Ziegel, V(0.336, 0.103, 0.057), V(1.562, 2.032, 2.016)),
            3 => (Ziegel, V(0.214, 0.054, 0.034), KALK),
            4 => (Schindel, SCHIEFER * 0.91, V(2.386, 1.726, 1.183)),
            5 => (Schindel, V(0.382, 0.285, 0.162), V(2.414, 1.297, 0.793)),
            6 => (Ziegel, V(0.258, 0.071, 0.045), V(2.699, 2.348, 1.873)),
            _ => (Ziegel, V(0.367, 0.123, 0.068), V(1.384, 1.962, 1.358)),
        }
    } else if art == Uferhaus {
        (Stroh, reet::REET * 0.84, KALK)
    } else if art == Gaestekammer {
        (Schindel, SCHIEFER, KALK)
    } else {
        (Schindel, GRAUHOLZ, KALK)
    };
    let dachfarbe = c * w.los.zw(0.93, 1.09);
    let putz = putz * w.los.zw(0.91, 1.04);
    let variante = typ.is_multiple_of(2);
    let links = w.los.zw(0., 1.) < 0.5;
    if art == Uferhaus {
        for x in [-1., 0., 1.] {
            for z in [-1., 0., 1.] {
                let m = V(x * (b / 2. - 0.2), 0., z * (t / 2. - 0.2));
                w.rund(0.09, Balken, EICHE, m - Y * 0.8, m + Y * 0.36, 0.184);
            }
        }
        w.block(0.153, Bruchstein, STEIN, Y * 0.369, V(b, 0.182, t));
    } else {
        w.block(0.09, Bruchstein, STEIN, Y * (sockel * 0.5 - 0.205), V(b - 0.045, 1.19 + sockel, t - 0.045));
        w.block(0.152, Bruchstein, STEIN * 1.16, Y * (0.416 + sockel), V(b, 0.088, t));
    }
    for (i, u) in [X, -Z, -X, Z].into_iter().enumerate() {
        let (l, d) = if i % 2 == 0 { (b, t) } else { (t, b) };
        w.achse = u;
        w.ursprung = u.kreuz(Y) * (d / 2. - 0.14) + Y * sockel;
        let wand = Wand::neu(l, i, if i % 2 == 0 { variante } else { links }).kniestock(knie);
        if let Some(x) = wand.tuer() {
            bau.tuer = [x, t / 2. + if sockel > 0. { 1.997 } else { 0.98 }];
            // Where wreaths hang and boards are nailed.
            bau.platz("schwelle", V(x, UNTEN + sockel, t / 2. - 0.04), 0.);
            if let Some(f) = wand.fenster() {
                bau.platz("scheibe", V(f, 2.12 + sockel, t / 2. - 0.06), 0.);
            }
        }
        let (stoff, farbe) = if art == Wohnhaus && i == 0 && matches!(typ, 3 | 6) {
            (Bruchstein, V(0.523, 0.169, 0.079))
        } else if matches!(art, Wohnhaus | Gaestekammer) || (art == Forsthuette && i == 0) {
            (Putz, putz)
        } else {
            (Brett, HOLZ)
        };
        wand.stelle(w, (i % 2 == 0) != quer, k, stoff, farbe, art != Uferhaus && i < 2 && !(wohnen && typ == 5 && i == 1));
    }
    w.achse = X;
    w.ursprung = X * 0.;
    let traufe = TRAUFE + knie + sockel;
    let form = dach::Dach::neu(spannweite, first, traufe, k).weit(0.72, 0.5);
    w.lokal(X * 0., achse, |w| form.decke(w, s, dachfarbe));
    dachdecker::plane(w, bau, if quer { -Z } else { -X }, first, &form);
    let x = bau.tuer[0];
    let n = if sockel > 0. { 7 } else { 3 };
    for j in 1..=n {
        let y = j as f32 * (0.636 + sockel) / n as f32;
        let p = V(x, y * 0.5, t / 2. + (n - j) as f32 * 0.277 + 0.138);
        w.block(0.152 + j as f32 * 0.003, Bruchstein, STEIN * 1.1, p, V(1.46, y, 0.278));
        if sockel > 0. && (j == 1 || j == 4 || j == n) {
            for r in [-1., 1.] {
                w.pfahl(0.223, p + V(0.657 * r, y * 0.5, 0.), 0.842, 0.089);
            }
        }
    }
    if sockel > 0. {
        for r in [-1., 1.] {
            let p = V(x + 0.657 * r, 1.478 + sockel, t / 2. + 0.138);
            w.brett(0.343, HOLZ, p, p + V(0., -(0.636 + sockel) * 6. / 7., 6. * 0.277), 0.114);
        }
    }
    let schlot = achse * (if links { -0.94 } else { 0.94 }) + Y * (traufe + spannweite * k * 0.5 + 0.78) - achse.kreuz(Y) * (first * 0.26);
    dorf::schacht(w, schlot, 0.55);
    dorf::kopf(w,schlot,0.55);
    w.block(0.921, Eisen, METALL, schlot + Y * 0.085, V(0.42, 0.012, 0.46));
    bau.rauch.push((schlot + Y * 0.12).ort());
    let licht = V(x - x.signum() * 0.71, 2.57 + sockel, t / 2. + 0.16);
    w.block(0.979, Eisen, METALL, licht + Y * 0.153 - Z * 0.106, V(0.19, 0.057, 0.37));
    if w.nah {
        w.block(0.987, Eisen, METALL, licht - Y * 0.142, V(0.177, 0.034, 0.177));
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                w.block(0.984, Eisen, METALL, licht + V(x, 0., z) * 0.071, V(0.016, 0.254, 0.016));
            }
        }
    }
    w.block(1., Glas, V(1., 0.49, 0.12), licht, V(0.142, 0.25, 0.142));
    bau.lichter.push((licht + Z * 0.13).ort());
    match art {
        Wohnhaus => {
            if matches!(typ, 4..=6) {
                w.lokal(Y * sockel, X, |w| vordach(w, x, t / 2., false));
            }
            if matches!(typ, 2 | 3 | 4 | 7) {
                w.lokal(Y * (knie + sockel), achse, |w| gaube(w, spannweite, k, if quer { -1. } else { 1. }, s, dachfarbe));
            }
            if typ == 5 {
                anbau(w, b, t);
            }
            if matches!(typ, 0 | 1 | 3 | 6 | 7) {
                efeu(w, V(-x.signum() * (b * 0.5 - 0.37), 0., t * 0.5));
            }
            let m = V(-x, 0., t / 2. + 0.32);
            w.block(0.978, Brett, HOLZ, m + Y * 0.49, V(1.74, 0.105, 0.43));
            for r in [-1., 1.] {
                w.block(0.967, Balken, EICHE, m + X * (r * 0.64) + Y * 0.22, V(0.145, 0.44, 0.375));
            }
            let p = V(b / 2. + 0.4, 0., if typ == 5 { -2.41 } else { 0. });
            bau.platz("holz", p + Y * 0.15, std::f32::consts::FRAC_PI_2);
            for r in [-1., 1.] {
                w.brett(0.974, EICHE, p + X * (0.19 * r) - Z * 0.83 + Y * 0.075, p + X * (0.19 * r) + Z * 0.83 + Y * 0.075, 0.15);
            }
        }
        Gaestekammer => {
            vordach(w, x, t / 2., false);
            gaube(w, b, k, 1., s, c);
            bau.platz("gast", V(x, 0., t / 2. + 1.195), 0.);
        }
        Forsthuette => vordach(w, x, t / 2., true),
        _ => {}
    }
}
fn anbau(w: &mut Werk, b: f32, t: f32) {
    let m = V(b / 2., 0., t * 0.197);
    w.lokal(m, -Z, |w| {
        w.block(0.147, Bruchstein, STEIN, V(0., -0.269, 0.327), V(3.627, 1.062, 0.786));
        for r in [-1., 1.] {
            let p = X * (r * 1.729);
            w.pfahl(0.237, p + V(0., 0.262, 0.646), 2.047, 0.16);
            w.block(0.631, Brett, HOLZ, p + V(0., 1.271, 0.32), V(0.129, 2.01, 0.665));
            w.brett(0.443, EICHE, p + V(0., 2.674, -0.133), p + V(0., 2.183, 0.936), 0.143);
            w.block(0.636, Brett, HOLZ, V(r * 1.194, 1.26, 0.654), V(0.986, 1.997, 0.073));
        }
        for y in [0.343, 1.275, 2.21] {
            w.block(0.365, Balken, EICHE, V(0., y, 0.654), V(3.507, 0.142, 0.164));
        }
        w.block(0.639, Brett, HOLZ, V(0., 0.82, 0.648), V(1.41, 0.824, 0.127));
        w.lokal(Z * 0.648, X, |w| fachwerk::fenster(w, 0., 1.346, 2.139, 1.42, false, false));
        let a = V(0., 2.674, -0.133);
        let fall = V(0., -0.491, 1.069);
        let oben = fall.kreuz(X).eins();
        w.kasten(0.56, Brett, EICHE, a + fall * 0.5 + oben * 0.087, X * 1.985, oben * 0.053, fall * 0.5);
        if w.nah {
            dach::deckung(w, a + oben * 0.163, fall, X * 1.985, Ziegel, dach::dachton(Ziegel, ROT));
        } else {
            w.tafel(0.848, Ziegel, dach::dachton(Ziegel, ROT), a + fall * 0.5 + oben * 0.17, fall * 0.5, X * 1.985);
        }
    });
}
pub fn vordach(w: &mut Werk, x: f32, z: f32, geweih: bool) {
    let a = V(x, 3.21, z - 0.114);
    let b = V(x, 2.72, z + 1.41);
    for r in [-1., 1.] {
        let d = X * (r * 0.986);
        w.brett(0.295, EICHE, b + d - Y * (2.85 + w.ursprung.1), b + d, 0.173);
        w.brett(0.537, EICHE, a + d, b + d, 0.166);
    }
    let fall = (b - a) * 1.17;
    let oben = V(0., 0.086, 0.027);
    w.kasten(0.562, Brett, EICHE, a + fall * 0.5 + oben, X * 1.24, oben, fall * 0.5);
    if w.nah {
        dach::deckung(w, a + oben * 2.34, fall, X * 1.24, Schindel, GRAUHOLZ);
    } else {
        w.kasten(0.844, Schindel, GRAUHOLZ, a + fall * 0.5 + oben * 2.34, X * 1.24, oben * 0.47, fall * 0.5);
    }
    let p = V(x, 2.77, z + 1.768);
    w.block(0.855, Balken, EICHE, p - Z * 0.147, V(2.48, 0.243, 0.158));
    if !geweih {
        return;
    }
    w.block(0.979, Balken, HOLZ, p - Z * 0.044, V(0.254, 0.28, 0.133));
    for r in [-1., 1.] {
        let e = p + V(r * 0.435, 0.244, 0.12);
        w.brett(0.988, KALK, p, e, 0.044);
        for i in 1..=3 {
            let q = p + (e - p) * (i as f32 / 3.);
            w.brett(0.988, KALK, q, q + V(r * 0.045, 0.174, 0.067), 0.032);
        }
    }
}
fn efeu(w: &mut Werk, p: V) {
    if !w.nah {
        return;
    }
    let mut a = p;
    for i in 1..=16 {
        let t = i as f32;
        let b = p + V((t * 1.65).sin() * 0.13, t * 0.204, 0.062);
        w.brett(0.993, EICHE, a, b, 0.024);
        for r in [-1., 1.] {
            let m = b + V(r * w.los.zw(0.02, 0.17), w.los.zw(-0.11, 0.07), 0.031);
            let farbe = V(0.186, 0.405, 0.053) * w.los.zw(0.5, 1.3);
            w.flaeche(0.995, Pflanze, farbe, &[m - Y * 0.143, m + X * 0.108, m + Y * 0.118, m - X * 0.108]);
        }
        a = b;
    }
}

pub fn gaube(w: &mut Werk, b: f32, k: f32, r: f32, s: Stoff, c: V) {
    let (u, m) = (w.achse, w.ursprung);
    w.achse = u.kreuz(Y) * (-r);
    w.ursprung = m + u * (r * b * 0.31) + u.kreuz(Y) * 1.03 + Y * (TRAUFE + b * 0.19 * k + 0.21);
    let h = 1.228;
    let a = 0.735;
    for j in [-1., 1.] {
        let p = X * (a * j);
        w.brett(0.542, EICHE, p - Y * 0.115, p + Y * h, 0.124);
        w.brett(0.549, EICHE, p + Y * h, p + Y * h - Z * (h / k), 0.145);
        let mut q = [p, p + Y * h, p + Y * h - Z * (h / k)];
        if j < 0. {
            q.reverse();
        }
        w.flaeche(0.67, Brett, HOLZ, &q);
        w.brett(0.551, EICHE, p + Y * h, Y * (h + 0.587), 0.122);
    }
    w.tafel(0.671, Putz, KALK, Y * h * 0.5, X * a, Y * h * 0.5);
    w.flaeche(0.671, Putz, KALK, &[Y * h - X * a, Y * h + X * a, Y * (h + 0.587)]);
    for y in [0.193, 1.137] {
        w.block(0.55, Balken, EICHE, Y * y, V(1.47, 0.123, 0.16));
    }
    w.tafel(0.94, Glas, FENSTER, Y * 0.662 + Z * 0.032, X * 0.457, Y * 0.423);
    for x in [-0.481, 0., 0.481] {
        w.block(0.945, Balken, HOLZ, V(x, 0.656, 0.065), V(0.077, 0.872, 0.073));
    }
    w.block(0.551, Balken, EICHE, Y * (h + 0.047), V(1.47, 0.121, 0.165));
    let mitte = w.ursprung;
    w.ursprung = mitte - w.achse.kreuz(Y) * 0.661;
    dach::dach(w, 1.108, 0.828, h + 0.106, 0.79, s, c);
    w.achse = u;
    w.ursprung = m;
}
