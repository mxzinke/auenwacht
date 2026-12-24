use super::*;
use fachwerk::{TRAUFE, Wand};

pub fn haus(w: &mut Werk, bau: &mut Bau, art: Art) {
    let [b, t] = bau.mass;
    let k = w.los.zw(0.91, 1.105);
    let ziegel = art == Wohnhaus && w.los.zw(0., 1.) > 0.15;
    let (s, c) = if ziegel {
        (Ziegel, ROT)
    } else {
        (Schindel, HOLZ * 0.81)
    };
    let dachfarbe = c * w.los.zw(0.93, 1.13);
    let putz = KALK * w.los.zw(0.91, 1.07);
    let variante = w.los.zw(0., 1.) < 0.5;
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
        w.block(
            0.09,
            Bruchstein,
            STEIN,
            -Y * 0.205,
            V(b - 0.045, 1.19, t - 0.045),
        );
        w.block(0.152, Bruchstein, STEIN * 1.16, Y * 0.416, V(b, 0.088, t));
    }
    for (i, u) in [X, -Z, -X, Z].into_iter().enumerate() {
        let (l, d) = if i % 2 == 0 { (b, t) } else { (t, b) };
        w.achse = u;
        w.ursprung = u.kreuz(Y) * (d / 2. - 0.14);
        let wand = Wand::neu(l, i, if i % 2 == 0 { variante } else { links });
        if let Some(x) = wand.tuer() {
            bau.tuer = [x, t / 2. + 0.98];
        }
        let (stoff, farbe) = if art == Wohnhaus || (art == Forsthuette && i == 0) {
            (Putz, putz)
        } else {
            (Brett, HOLZ)
        };
        wand.stelle(w, i % 2 == 0, k, stoff, farbe, art != Uferhaus && i < 2);
    }
    w.achse = X;
    w.ursprung = X * 0.;
    dach::dach(w, b, t, TRAUFE, k, s, dachfarbe);
    let x = bau.tuer[0];
    for j in 1..=3 {
        let y = j as f32 * 0.106;
        w.block(
            0.166,
            Bruchstein,
            STEIN * 1.1,
            V(x, y, t / 2. + 1.06 - j as f32 * 0.303),
            V(1.46, 2. * y, 0.304),
        );
    }
    let schlot = V(
        if links { -0.94 } else { 0.94 },
        TRAUFE + b * k / 2. + 0.78,
        -t * 0.26,
    );
    w.block(
        0.568,
        Bruchstein,
        STEIN,
        schlot - Y * 1.23,
        V(0.55, 2.46, 0.62),
    );
    w.block(0.917, Ziegel, ROT, schlot, V(0.68, 0.17, 0.75));
    w.block(
        0.921,
        Eisen,
        METALL,
        schlot + Y * 0.085,
        V(0.42, 0.012, 0.46),
    );
    bau.rauch.push((schlot + Y * 0.12).ort());
    let licht = V(x - x.signum() * 0.71, 2.57, t / 2. + 0.16);
    w.block(
        0.979,
        Eisen,
        METALL,
        licht + Y * 0.153 - Z * 0.106,
        V(0.19, 0.057, 0.37),
    );
    if w.nah {
        w.block(
            0.987,
            Eisen,
            METALL,
            licht - Y * 0.142,
            V(0.177, 0.034, 0.177),
        );
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                w.block(
                    0.984,
                    Eisen,
                    METALL,
                    licht + V(x, 0., z) * 0.071,
                    V(0.016, 0.254, 0.016),
                );
            }
        }
    }
    w.block(1., Glas, V(1., 0.49, 0.12), licht, V(0.142, 0.25, 0.142));
    bau.lichter.push((licht + Z * 0.13).ort());
    match art {
        Wohnhaus => {
            let m = V(-x, 0., t / 2. + 0.32);
            w.block(0.978, Brett, HOLZ, m + Y * 0.49, V(1.74, 0.105, 0.43));
            for r in [-1., 1.] {
                w.block(
                    0.967,
                    Balken,
                    EICHE,
                    m + X * (r * 0.64) + Y * 0.22,
                    V(0.145, 0.44, 0.375),
                );
            }
            let p = V(b / 2. + 0.4, 0., 0.);
            bau.platz("holz", p + Y * 0.15, std::f32::consts::FRAC_PI_2);
            for r in [-1., 1.] {
                w.brett(
                    0.974,
                    EICHE,
                    p + X * (0.19 * r) - Z * 0.83 + Y * 0.075,
                    p + X * (0.19 * r) + Z * 0.83 + Y * 0.075,
                    0.15,
                );
            }
        }
        Forsthuette => vordach(w, x, t / 2.),
        _ => {}
    }
}
fn vordach(w: &mut Werk, x: f32, z: f32) {
    let a = V(x, 3.21, z - 0.114);
    let b = V(x, 2.72, z + 1.41);
    for r in [-1., 1.] {
        let d = X * (r * 0.986);
        w.brett(0.295, EICHE, b + d - Y * 2.85, b + d, 0.173);
        w.brett(0.537, EICHE, a + d, b + d, 0.166);
    }
    let fall = (b - a) * 1.17;
    let oben = V(0., 0.086, 0.027);
    w.kasten(
        0.562,
        Brett,
        EICHE,
        a + fall * 0.5 + oben,
        X * 1.24,
        oben,
        fall * 0.5,
    );
    if w.nah {
        dach::deckung(w, a + oben * 2.34, fall, X * 1.24, Schindel, HOLZ);
    } else {
        w.kasten(
            0.844,
            Schindel,
            HOLZ,
            a + fall * 0.5 + oben * 2.34,
            X * 1.24,
            oben * 0.47,
            fall * 0.5,
        );
    }
    let p = V(x, 2.77, z + 1.768);
    w.block(0.855, Balken, EICHE, p - Z * 0.147, V(2.48, 0.243, 0.158));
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
