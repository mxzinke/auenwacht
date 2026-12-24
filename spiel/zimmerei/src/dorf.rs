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
    let (s, c, k, sockel) = match art {
        Bauernhof => (Stroh, reet::REET, 0.835, 0.),
        Berghuette => (Schindel, GRAUHOLZ, 0.659, 0.862),
        Taverne => (Ziegel, ROT, 0.922, 2.794),
        _ => (Schindel, SCHIEFER, 0.746, 0.),
    };
    let k = k * w.los.zw(0.94, 1.05);
    let z = t / 2.;
    let h = TRAUFE + sockel;
    w.block(0.106, Bruchstein, STEIN, Y * ((sockel - 0.34) * 0.5), V(b, sockel + 1.26, t));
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
    }
    let mut tuer = 0.;
    for (i, u) in [X, -Z, -X, Z].into_iter().enumerate() {
        let (l, d) = if i % 2 == 0 { (b, t) } else { (t, b) };
        let wand = Wand::neu(l, i + if art == Taverne { 4 } else { 0 }, true);
        if let Some(x) = wand.tuer() {
            tuer = x;
        }
        w.lokal(Y * sockel + u.kreuz(Y) * (d / 2. - 0.14), u, |w| {
            let (s, c) = if art == Berghuette { (Brett, HOLZ) } else { (Putz, KALK) };
            wand.stelle(w, i % 2 == 0, k, s, c, i == 0);
        });
    }
    w.lokal(Y * sockel, X, |w| dach::dach(w, b, t, TRAUFE, k, s, c));
    dachdecker::plane(w, bau, X, t, k);
    if art != Taverne {
        let n = if art == Berghuette { 7 } else { 3 };
        for j in 1..=n {
            let y = (sockel + 0.63) * j as f32 / n as f32;
            w.block(0.167, Bruchstein, STEIN, V(tuer, y / 2., z + (n - j) as f32 * 0.291 + 0.132), V(1.46, y, 0.292));
        }
    }
    bau.tuer = [tuer, z + if art == Berghuette { 2.25 } else { 1.15 }];
    lampe(w, bau, V(tuer - 0.92, 2.42 + if art == Berghuette { sockel } else { 0. }, z + 0.231));
    let schlot = V(-1.154, h + b * k * 0.5 + 0.791, -z * 0.57);
    kamin(w, bau, schlot, 0.681);
    match art {
        Bauernhof => {
            for r in [-1., 1.] {
                let p = V(r * 2.351, h + 1.433, z + 0.026);
                w.block(0.69, Brett, HOLZ, p, V(1.104, 1.346, 0.095));
                for j in [-1., 1.] {
                    w.block(0.961, Balken, EICHE, p + Y * j * 0.479 + Z * 0.067, V(1.11, 0.114, 0.081));
                }
            }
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
        w.block(0.555, Bruchstein, STEIN, V(p.0, p.1 / 2., p.2), V(b, p.1, b));
        return;
    }
    for j in 0..4 {
        let h = p.1 * 0.25;
        w.block(0.172 + j as f32 * 0.128, Bruchstein, STEIN, V(p.0, h * (j as f32 + 0.5), p.2), V(b, h, b));
    }
}
pub fn kopf(w:&mut Werk,p:V,b:f32){
    let ton=if b>0.7 { STEIN*0.71 } else { ROT*1.72 };
    w.block(0.913, Ziegel, ton, p, V(b + 0.185, 0.165, b + 0.185));
    if w.nah {
        w.block(0.911, Bruchstein, STEIN*0.69, p-Y*0.269,V(b+0.094,0.095,b+0.094));
        for u in [X,Z,-X,-Z] {
            w.lokal(p,u,|w|{
                w.block(0.918,Ziegel,ton*0.82,V(0.045,0.126,b*0.45),V(b*0.9,0.098,0.09));
            });
        }
    }
}
pub fn kamin(w: &mut Werk, bau: &mut Bau, p: V, b: f32) {
    schacht(w, p, b);
    kopf(w,p,b);
    w.block(0.923, Eisen, METALL, p + Y * 0.081, V(b * 0.788, 0.012, b * 0.788));
    bau.rauch.push((p + Y * 0.139).ort());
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

/// How far the cloth of an awning hangs down at the share `u` of its depth and `x` of its half width.
fn bauch(u: f32, x: f32) -> f32 {
    0.23 * (PI * u.powf(0.85)).sin() * (1. - x.abs().powf(1.6)) + 0.05 * u * (1. - x * x)
}
/// Striped cloth on two poles, sagging between them, with a scalloped edge.
pub fn markise(w: &mut Werk, p: V, b: f32, t: f32, c: V, rahmen: f32) {
    for r in [-1., 1.] {
        let a = p + X * (r * (b / 2. - 0.118));
        let e = a + Z * t - Y * 0.622;
        w.pfahl(0.294, e - Y * e.1, e.1, 0.121);
        // Below the cloth where it sags beside the pole.
        w.brett(rahmen, EICHE, a - Y * 0.055, e - Y * 0.055, 0.1);
    }
    let bahnen = 9;
    let n = if w.nah { 7 } else { 3 };
    // The far cloth throws the shadow: it has to hang as low as the near one.
    let tiefer = if w.nah { 0. } else { 0.035 };
    for i in 0..bahnen {
        let x = (i as f32 + 0.5) / bahnen as f32 * 2. - 1.;
        let farbe = if i % 2 == 0 { c } else { LEINEN };
        let punkt = |j: i32, seite: f32| {
            let u = j as f32 / n as f32;
            let x = x + seite / bahnen as f32;
            p + V(x * b * 0.5, 0.081 - 0.622 * u - bauch(u, x) - tiefer, u * t)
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
        let vorn = [lv, zunge(0), zunge(1), zunge(2), zunge(3), zunge(4), rv];
        let mut hinten = vorn;
        hinten.reverse();
        w.flaeche(0.817, Tuch, farbe * 1.04, &vorn);
        w.flaeche(0.817, Tuch, farbe * 0.7, &hinten);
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
