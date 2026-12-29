//! A vineyard on its slope: three terraces, each behind a low dry wall, with a stake beside every vine. And the shed where the grapes are pressed.
//! Leaves, rods and grapes belong to the land and its seasons, see landschaft::wein.
use super::*;
use std::{
    f32::consts::{PI, TAU},
    sync::LazyLock,
};

/// The rows from uphill down. The face of the wall and the uphill edge of the strip, from the line of the vines.
const REIHEN: [f32; 3] = [-2.78, -0.28, 2.22];
const VORN: f32 = 0.27;
const HINTEN: f32 = -1.02;
const HALB: f32 = 5.3;
/// Where the pickers go up through all three walls, half as wide as it is, and how far the steps reach in.
const TREPPE: (f32, f32, f32) = (1.1, 0.4, 0.8);
/// A stone picture of its own for each stone: living rock with a little moss on top (gestein.gdshaderinc).
const LAGE: V = V(1.18, 1.06, 0.90);
type Hang<'a> = &'a dyn Fn([f32; 2]) -> f32;

/// A dry wall is never quite straight.
fn flucht(x: f32, reihe: usize) -> f32 {
    REIHEN[reihe] + VORN + 0.035 * (x * 0.9 + reihe as f32 * 2.1).sin() + 0.02 * (x * 2.3 + reihe as f32).sin()
}
/// Height of the ground before the wall, of the wall over it, and of the ground behind the strip.
fn stufe(x: f32, reihe: usize, land: Hang) -> (f32, f32, f32) {
    let (vorn, hinten) = (land([x, flucht(x, reihe)]), land([x, REIHEN[reihe] + HINTEN]));
    (vorn, (0.12 + 0.74 * (hinten - vorn)).clamp(0.27, 0.66), hinten)
}
/// The top of the strip at a place that lies on it.
fn erde([x, z]: [f32; 2], reihe: usize, land: Hang) -> f32 {
    let (vorn, hoch, hinten) = stufe(x, reihe, land);
    let f = flucht(x, reihe);
    let t = ((f - z) / (f - REIHEN[reihe] - HINTEN)).clamp(0., 1.);
    let eben = vorn + hoch + (hinten - vorn - hoch) * t + 0.05 * (PI * t).sin();
    eben.max(land([x, z]) + 0.025 * (1. - t))
}
/// How high feet and roots stand in the vineyard: on a strip, on its steps, or on the slope itself. `land`: the bare slope there.
pub fn boden(p: [f32; 2], land: Hang) -> f32 {
    let y = land(p);
    let [x, z] = p;
    if x.abs() > HALB + 0.1 {
        return y;
    }
    for r in 0..3 {
        let tief = flucht(x, r) - z;
        if tief > VORN - HINTEN || tief < -0.16 {
            continue;
        }
        let oben = erde(p, r, land);
        let auf = if (x - TREPPE.0).abs() < TREPPE.1 { tief / TREPPE.2 } else { 1. + tief / 0.16 };
        return y + (oben - y).max(0.) * auf.clamp(0., 1.);
    }
    y
}
/// Every vine: where it stands, and the place the rules know it by. Between two of those one more grows, except where the steps are.
pub fn stoecke() -> &'static [([f32; 2], u8)] {
    static STOECKE: LazyLock<Vec<([f32; 2], u8)>> = LazyLock::new(|| {
        let mut los = Los(311);
        let mut v = vec![];
        for (r, z) in REIHEN.into_iter().enumerate() {
            for i in 0..9 {
                let x = i as f32 * 1.1 - 4.4;
                if (x - TREPPE.0).abs() > 0.3 {
                    let quer = if i % 2 == 0 { 0.05 } else { 0.14 };
                    v.push(([x + los.zw(-quer, quer), z - 0.10 + los.zw(-0.05, 0.05)], (r * 5 + i / 2) as u8));
                }
            }
        }
        v
    });
    &STOECKE
}

/// `alter`: autumns behind it, 2 and more is grown up. `land`: how the slope lies, from the height the vineyard is set to.
pub fn berg(mass: [f32; 2], alter: u16, land: Hang) -> Bau {
    modell(mass, Los(21), |w, bau| {
        bau.stufen = vec![(0.05, "Mauern"), (0.5, "Erde"), (0.62, "Pfähle"), (0.8, "Reben")];
        for r in 0..3 {
            streifen(w, r, land);
            mauer(w, r, land);
        }
        for (i, &(p, _)) in stoecke().iter().enumerate() {
            let mut los = Los(977 + i as u64 * 131);
            let fuss = V(p[0], boden(p, land), p[1]);
            pfahl(w, fuss + V(0.09, 0., -0.05), 0.62 + 0.007 * i as f32, &mut los);
            stamm(w, fuss, 0.81 + 0.007 * i as f32, [0.42, 0.72, 1.][alter.min(2) as usize], &mut los);
        }
    })
}
/// Soil behind the wall. It runs out into the slope above it.
fn streifen(w: &mut Werk, r: usize, land: Hang) {
    let (n, quer): (usize, &[f32]) = if w.nah { (26, &[0.02, 0.2, 0.5, 0.8, 1.]) } else { (6, &[0., 1.]) };
    let ort = |x: f32, t: f32| {
        let z = flucht(x, r) - 0.03 - t * (VORN - HINTEN);
        // Hoed in clods.
        let krume = if t > 0.1 && t < 0.95 { 0.018 * ((x * 7.3 + t * 5.).sin() + (x * 12.7 - t * 9.).sin()) } else { 0. };
        // The upper edge dips under the turf.
        V(x, boden([x, z], land) + krume - if t > 0.95 { 0.05 } else { 0.02 }, z)
    };
    let c = V(0.215, 0.146, 0.092);
    let mut rand: Vec<f32> = (0..=n).map(|i| (2. * i as f32 / n as f32 - 1.) * (HALB - 0.02)).collect();
    // A corner on each side of the steps.
    for s in [-1., 1.] {
        rand.extend([TREPPE.0 + s * (TREPPE.1 - 0.01), TREPPE.0 + s * (TREPPE.1 + 0.01)]);
    }
    rand.sort_by(f32::total_cmp);
    for x in rand.windows(2) {
        for t in quer.windows(2) {
            let e = [ort(x[0], t[0]), ort(x[1], t[0]), ort(x[1], t[1]), ort(x[0], t[1])];
            let glatt = |p: V| {
                let d = 0.12;
                let y = |x: f32, z: f32| boden([x, z.min(flucht(x, r) - 0.04)], land);
                V(y(p.0 - d, p.2) - y(p.0 + d, p.2), 2. * d, y(p.0, p.2 - d) - y(p.0, p.2 + d)).eins()
            };
            let weich = e.map(glatt);
            w.gebogen(0.52 + 0.004 * r as f32, Erde, c, &e, if w.nah { &weich } else { &[] }, 0.);
            w.bild(Erde, &e.map(|p| [p.0, -p.2]));
            // Darker where it was turned last, dry and pale at the wall.
            let tone = e.map(|p| c * (0.92 + 0.14 * (p.0 * 3.1 + p.2 * 4.7).sin() + if t[0] < 0.1 { 0.08 } else { 0. }));
            w.toene(Erde, &tone);
        }
    }
}
/// One stone of a dry wall: `m` the middle of its face, `u` along the wall, `n` out of it. No edge is sharp and no two are alike.
#[allow(clippy::too_many_arguments)]
fn stein(w: &mut Werk, f: f32, m: V, u: V, n: V, [l, h, vor]: [f32; 3], deckt: bool, c: V) {
    let los = &mut w.los;
    let auf = u.kreuz(-n);
    let auf = if auf.1 < 0. { -auf } else { auf };
    let (a, b) = (l / 2., h / 2.);
    // Six corners: the long sides have a bend.
    let knick = los.zw(-0.3, 0.3) * a;
    let umriss = [(-a, -b), (knick, -b * 1.06), (a, -b), (a, b), (-knick, b * 1.08), (-a, b)];
    let schief = [0; 6].map(|_| (los.zw(0.76, 1.02), los.zw(0.78, 1.04)));
    let bauch = los.zw(0.7, 1.2) * vor;
    let neigt = (los.zw(-0.12, 0.12), los.zw(-0.10, 0.18));
    let ring = |k: f32, aus: f32| -> [V; 6] {
        std::array::from_fn(|i| {
            let (x, y) = (umriss[i].0 * schief[i].0, umriss[i].1 * schief[i].1);
            let x = x - x.signum() * (1. - k) * a.min(b) * 1.0;
            let y = y * (1. - (1. - k) * 0.95);
            m + u * x + auf * y + n * (aus + (x * neigt.0 - y * neigt.1) * k.min(1.))
        })
    };
    let (hinten, rand, vorn) = (ring(1., -0.10), ring(1., 0.), ring(0.66, bauch));
    let mitte = vorn.iter().fold(X * 0., |s, &p| s + p) * (1. / 6.) + n * (0.12 * bauch);
    let mut lege = |q: &[V], hell: &[f32], weich: &[V]| {
        w.gebogen(f, Erde, c, q, weich, 0.);
        w.bild(Erde, &vec![[gewerbe::LEBEND, 0.]; q.len()]);
        w.toene(Erde, &hell.iter().map(|k| c * *k).collect::<Vec<_>>());
    };
    for i in 0..6 {
        let j = (i + 1) % 6;
        let radial = |i: usize| (u * (umriss[i].0 / a) + auf * (umriss[i].1 / b)).eins();
        let (ri, rj) = (radial(i), radial(j));
        // Dark towards the joint.
        let schatten = |v: V| 0.62 + 0.30 * v.punkt(Y).max(0.);
        lege(
            &[rand[i], rand[j], vorn[j], vorn[i]],
            &[schatten(ri), schatten(rj), 1., 1.],
            &[(ri + n * 0.5).eins(), (rj + n * 0.5).eins(), (rj * 0.4 + n).eins(), (ri * 0.4 + n).eins()],
        );
        lege(&[vorn[i], vorn[j], mitte], &[1., 1., 1.06], &[(ri * 0.35 + n).eins(), (rj * 0.35 + n).eins(), n]);
        if deckt && (3..5).contains(&i) {
            // The top one is seen from above as well.
            let tief = |p: V| p - n * 0.27 - Y * 0.01;
            lege(&[rand[i], hinten[i], hinten[j], rand[j]], &[0.95; 4], &[(Y + n * 0.5).eins(), Y, Y, (Y + n * 0.5).eins()]);
            lege(&[hinten[i], tief(hinten[i]), tief(hinten[j]), hinten[j]], &[1., 0.8, 0.8, 1.], &[Y; 4]);
        }
    }
}
/// The wall of a row and its two short ends, stone on stone without mortar, and the steps through it.
fn mauer(w: &mut Werk, r: usize, land: Hang) {
    let vorn = |x: f32| (V(x, land([x, flucht(x, r)]), flucht(x, r)), stufe(x, r, land).1);
    let (gang, weit, tief) = TREPPE;
    zug(w, r, &vorn, [-HALB, gang - weit - 0.02], Z);
    zug(w, r, &vorn, [gang + weit + 0.02, HALB], Z);
    // Round the corner the wall runs back until the slope has caught up with the strip. Beside the steps it does the same.
    for (x, aus) in [(-HALB, -X), (HALB, X), (gang - weit, X), (gang + weit, -X)] {
        let lang = if x.abs() > 5. { 0.95 } else { tief };
        let seite = |s: f32| {
            let z = flucht(x, r) - s;
            let (unten, innen) = (land([x, z]), boden([x - aus.0 * 0.05, z], land));
            (V(x, unten, z), (innen - unten + 0.01).max(0.02))
        };
        zug(w, r, &seite, [0.05, lang], aus);
    }
    let (y, h, _) = stufe(gang, r, land);
    let n = if h > 0.42 { 3 } else { 2 };
    for i in 0..n {
        let auf = tief / n as f32;
        let z = flucht(gang, r) - auf * (i as f32 + 0.5);
        let oben = y + (erde([gang, flucht(gang, r) - tief], r, land) - y) * (i + 1) as f32 / n as f32;
        let schief = w.los.zw(-0.03, 0.03);
        let c = LAGE * w.los.zw(0.92, 1.1);
        let (a, b) = (V(weit - 0.015, schief * 0.4, 0.), V(schief * 0.4, 0., auf * 0.5 + 0.03));
        let m = V(gang, oben - 0.16, z);
        w.kasten(0.35 + 0.03 * i as f32, Erde, c, m, a, Y * 0.16, b);
        // Six faces of four corners each.
        w.bild(Erde, &[[gewerbe::LEBEND, 0.]; 24]);
    }
}
/// A stretch of dry wall. `weg`: its foot and its height at each place along it, `aus`: the side one sees.
fn zug(w: &mut Werk, r: usize, weg: &dyn Fn(f32) -> (V, f32), [von, bis]: [f32; 2], aus: V) {
    let zeit = 0.06 + 0.14 * r as f32;
    if !w.nah {
        let n = ((bis - von) / 1.3).ceil().max(1.) as usize;
        for i in 0..n {
            let q = |i: usize| weg(von + (bis - von) * i as f32 / n as f32);
            let ((a, h), (b, k)) = (q(i), q(i + 1));
            let mut e = [a - Y * 0.25, b - Y * 0.25, b + Y * k, a + Y * h];
            if (e[1] - e[0]).kreuz(e[2] - e[0]).punkt(aus) < 0. {
                e.reverse();
            }
            w.flaeche(zeit, Bruchstein, STEIN * 0.72, &e);
            let mut t = [a + Y * h, b + Y * k, b + Y * k - aus * 0.24, a + Y * h - aus * 0.24];
            if (t[1] - t[0]).kreuz(t[2] - t[0]).1 < 0. {
                t.reverse();
            }
            w.flaeche(zeit, Bruchstein, STEIN * 0.95, &t);
        }
        return;
    }
    // What one sees in the joints: the dark behind them.
    let n = ((bis - von) / 0.5).ceil().max(1.) as usize;
    for i in 0..n {
        let q = |i: usize| weg(von + (bis - von) * i as f32 / n as f32);
        let ((a, h), (b, k)) = (q(i), q(i + 1));
        let mut e = [a - Y * 0.3, b - Y * 0.3, b + Y * (k - 0.03), a + Y * (h - 0.03)].map(|p| p - aus * 0.035);
        if (e[1] - e[0]).kreuz(e[2] - e[0]).punkt(aus) < 0. {
            e.reverse();
        }
        w.flaeche(zeit, Erde, V(0.150, 0.112, 0.078), &e);
    }
    let mut lage = 0;
    let mut unten = -0.10;
    loop {
        let hoch = w.los.zw(0.125, 0.215);
        let mut s = von + w.los.zw(-0.12, 0.);
        let mut gelegt = false;
        while s < bis - 0.03 {
            let l = (0.24 + 0.46 * w.los.zw(0., 1.).powf(1.5)).min(bis - s).max(0.1);
            let m = (s + l * 0.5).clamp(von, bis);
            let ((p, h), (a, _), (b, _)) = (weg(m), weg(m - 0.1), weg(m + 0.1));
            // No course runs level for long.
            let unten = unten + 0.034 * (m * 2.1 + r as f32 * 2.).sin() + 0.016 * (m * 5.3).sin();
            let rest = h - unten;
            if rest > 0.045 {
                gelegt = true;
                // The last course makes up for what is missing.
                let letzte = rest < hoch * 1.45;
                let hier = if letzte { rest } else { hoch * w.los.zw(0.88, 1.10) };
                let u = (b - a).eins();
                let u = if u.kreuz(Y).punkt(aus) < 0. { -u } else { u };
                let vor = w.los.zw(0.035, 0.07) + if letzte { 0.015 } else { 0. };
                let c = LAGE * w.los.zw(0.62, 1.12);
                let c = V(c.0 * w.los.zw(0.90, 1.05), c.1, c.2 * w.los.zw(0.80, 1.06));
                stein(w, zeit + 0.05 * lage as f32 + 0.004 * (s - von), p + Y * (unten + hier * 0.5) - aus * 0.01, u, aus, [l - 0.012, hier, vor], letzte, c);
            }
            s += l;
        }
        if !gelegt {
            return;
        }
        unten += hoch;
        lage += 1;
    }
}
/// Split chestnut, grey from the weather, a little askew and pointed by the axe.
fn pfahl(w: &mut Werk, p: V, f: f32, los: &mut Los) {
    let oben = p + V(los.zw(-0.07, 0.07), los.zw(1.58, 1.82), los.zw(-0.05, 0.05));
    let c = V(0.42, 0.285, 0.185) * los.zw(0.82, 1.15);
    w.rund(f, Balken, c, p - Y * 0.35, oben, if w.nah { 0.031 } else { 0.036 });
    if w.nah {
        // Tied with a willow rod.
        for t in [0.32, 0.58] {
            let m = p + (oben - p) * t;
            for j in 0..2 {
                let y = j as f32 * 0.02;
                w.kranz(f + 0.2, Brett, STROH * 0.8, m, &[(0.034, y - 0.01), (0.046, y), (0.034, y + 0.01)], 7);
            }
        }
    }
}
/// The old wood: it turns round itself, thick at the foot and at its head, where every winter has left a scar. Two arms carry the rods.
fn stamm(w: &mut Werk, p: V, f: f32, dick: f32, los: &mut Los) {
    let (dreht, phase) = (los.zw(0.8, 1.6) * if los.zw(0., 1.) < 0.5 { -1. } else { 1. }, los.zw(0., TAU));
    let hoch = los.zw(0.66, 0.80) * (0.5 + 0.5 * dick);
    let n = if w.nah { 7 } else { 2 };
    let weg = |t: f32| {
        let aus = 0.085 * (PI * t).sin() + 0.02 * (t * 9. + phase).sin();
        p + kreis(phase + dreht * t * 2.6) * aus + V(0.05 * t, -0.08 + (hoch + 0.08) * t, -0.03 * t)
    };
    let knorrig = |t: f32| (0.062 - 0.030 * t + 0.022 * (-(t / 0.13).powi(2)).exp() + 0.022 * (-((t - 1.) / 0.14).powi(2)).exp() + 0.006 * (t * 21. + phase).sin()) * dick;
    let punkte: Vec<_> = (0..=n).map(|i| i as f32 / n as f32).map(|t| (weg(t), knorrig(t))).collect();
    let kopf = weg(1.);
    holz(w, f, &punkte, if w.nah { 7 } else { 4 }, phase);
    if w.nah {
        for s in [-1f32, 1.] {
            let (l, h) = (los.zw(0.15, 0.27) * dick, los.zw(0.07, 0.16) * dick);
            let q = |t: f32| kopf + V(s * l * t, h * t * t - 0.02 * (1. - t) + 0.02 * (t * 7. + phase).sin(), 0.03 * (t * 5. + phase).sin());
            let arm: Vec<_> = (0..4).map(|i| i as f32 / 3.).map(|t| (q(t), (0.036 - 0.016 * t) * dick)).collect();
            holz(w, f + 0.02, &arm, 5, phase + s);
        }
    }
}
/// Bark round a crooked line, with ridges that wind about it.
fn holz(w: &mut Werk, f: f32, punkte: &[(V, f32)], n: usize, phase: f32) {
    let c = V(0.205, 0.138, 0.095);
    let ringe: Vec<Vec<(V, V, f32)>> = punkte
        .iter()
        .enumerate()
        .map(|(k, &(m, r))| {
            let u = (punkte[(k + 1).min(punkte.len() - 1)].0 - punkte[k.saturating_sub(1)].0).eins();
            let x = u.kreuz(if u.1.abs() > 0.8 { Z } else { Y }).eins();
            let y = u.kreuz(x);
            (0..n)
                .map(|i| {
                    let a = TAU * i as f32 / n as f32 + k as f32 * 0.42;
                    let grat = (a * 3. + phase + k as f32 * 0.7).sin();
                    let d = x * a.cos() + y * a.sin();
                    (m + d * (r * (1. + 0.17 * grat)), d, 1. + 0.42 * grat)
                })
                .collect()
        })
        .collect();
    let mut lang = 0.;
    for k in 1..ringe.len() {
        let weiter = lang + (punkte[k].0 - punkte[k - 1].0).lang();
        for i in 0..n {
            let j = (i + 1) % n;
            let e = [ringe[k - 1][i], ringe[k - 1][j], ringe[k][j], ringe[k][i]];
            let aussen = (e[1].0 - e[0].0).kreuz(e[2].0 - e[0].0).punkt(e[0].1) > 0.;
            let um = |i: usize| BORKE + i as f32 * 0.05;
            let mut e = [(e[0], [um(i), lang]), (e[1], [um(i + 1), lang]), (e[2], [um(i + 1), weiter]), (e[3], [um(i), weiter])];
            if !aussen {
                e.reverse();
            }
            w.gebogen(f, Balken, c, &e.map(|e| e.0.0), &e.map(|e| e.0.1), 0.);
            w.bild(Balken, &e.map(|e| e.1));
            w.toene(Balken, &e.map(|e| c * e.0.2));
        }
        lang = weiter;
    }
    // A blunt end.
    let (m, d) = (punkte[punkte.len() - 1].0, (punkte[punkte.len() - 1].0 - punkte[punkte.len() - 2].0).eins());
    let letzter = &ringe[ringe.len() - 1];
    let spitze = m + d * punkte[punkte.len() - 1].1 * 0.7;
    for i in 0..n {
        let mut e = [letzter[i].0, letzter[(i + 1) % n].0, spitze];
        if (e[1] - e[0]).kreuz(e[2] - e[0]).punkt(d) < 0. {
            e.swap(0, 1);
        }
        w.flaeche(f, Balken, c * 1.25, &e);
        w.bild(Balken, &[[BORKE, 0.], [BORKE + 0.05, 0.], [BORKE + 0.02, 0.05]]);
    }
}

const WEIN: V = V(0.080, 0.011, 0.028);
/// The tub the rules tread in (Bau::bottich), how wide it is, how high its rim and how deep the grapes lie in it.
pub const BOTTICH: ([f32; 3], f32, f32, f32) = ([0., 0.013, 1.4], 0.70, 0.40, 0.17);
/// Where the barrels lie along one side, three deep in height, and where the baskets stand. Each list has room for all the shed can hold.
pub fn faesser() -> impl Iterator<Item = [f32; 3]> {
    [(10, 0.), (9, 0.5), (5, 1.)].into_iter().enumerate().flat_map(|(k, (n, ab))| (0..n).map(move |i| [1.72, 0.10 + 0.40 * k as f32, -2.42 + 0.495 * (i as f32 + ab)]))
}
pub fn koerbe() -> impl Iterator<Item = [f32; 3]> {
    (0..24).map(|i| {
        let (lage, i) = (i / 12, i % 12);
        let (x, z) = if i < 10 { ([0.98, 0.42][i % 2], -0.05 - 0.56 * (i / 2) as f32) } else { (0.98, 0.52 + 0.56 * (i - 10) as f32) };
        [x - 0.05 * lage as f32, 0.013 + 0.36 * lage as f32, z + 0.06 * lage as f32]
    })
}
/// An open shed over the tree press: a beam as long as the house, a wooden screw at its end and a stone that hangs from it.
pub fn kelter(saat: u64) -> Bau {
    modell([5., 6.], Los(saat), |w, bau| {
        platz::sockel(w, Braukeller, 5., 6.);
        let (s, c) = w.deckung(Schindel, GRAUHOLZ);
        land::unterstand(w, 4.832, 5.824, 2.894, s, c);
        w.block(0.629, Bruchstein, STEIN, V(0., 0.55, -2.66), V(4.406, 1.1, 0.28));
        w.block(0.64, Bruchstein, STEIN * 1.1, V(0., 1.14, -2.66), V(4.5, 0.09, 0.36));
        presse(w, V(-1.32, 0.013, 0.));
        bottich(w);
        // Two beams on which the barrels lie.
        for x in [1.52, 1.92] {
            w.block(0.7, Balken, EICHE, V(x, 0.06, -0.2), V(0.1, 0.12, 5.));
        }
        if w.nah {
            // Funnel and ladle on the back wall, a jug on it.
            let p = V(0.5, 1.185, -2.62);
            w.kranz(0.95, Brett, HOLZ * 0.9, p, &[(0.10, 0.), (0.12, 0.16), (0.10, 0.16), (0.08, 0.03)], 10);
            w.kranz(0.95, Putz, V(0.62, 0.27, 0.13), p + X * 0.42, &[(0.05, 0.), (0.09, 0.08), (0.08, 0.16), (0.04, 0.22), (0.05, 0.26), (0.03, 0.25)], 10);
        }
        bau.platz("bottich", V(BOTTICH.0[0], BOTTICH.0[1], BOTTICH.0[2]), 0.);
        dorf::lampe(w, bau, V(2.218, 2.393, 2.886));
    })
}
fn bottich(w: &mut Werk) {
    let ([x, y, z], r, h, _) = BOTTICH;
    let (p, n) = (V(x, y, z), if w.nah { 26 } else { 10 });
    w.kranz(0.668, Brett, HOLZ * 0.92, p, &[(r - 0.03, 0.), (r, h * 0.5), (r + 0.015, h), (r - 0.035, h), (r - 0.07, 0.05)], n);
    w.kranz(0.669, Brett, HOLZ * 0.5, p, &[(r - 0.06, 0.05), (0., 0.051)], n);
    if w.nah {
        for (t, k) in [(0.05, 0.976), (0.29, 1.014)] {
            // Bound with split willow, not with iron.
            w.kranz(0.90, Brett, STROH * 0.62, p, &[(r * k, t - 0.01), (r * k + 0.018, t + 0.005), (r * k + 0.018, t + 0.05), (r * k, t + 0.062)], n);
        }
    }
}
/// `p` lies on the ground under the middle of the beam.
fn presse(w: &mut Werk, p: V) {
    let n = if w.nah { 20 } else { 8 };
    let korb = p - Z * 0.85;
    // The bed: a slab of stone with a rim on two blocks, its lip over a small tub.
    for z in [-0.42, 0.42] {
        w.block(0.60, Bruchstein, STEIN * 0.9, korb + V(0., 0.15, z), V(1.0, 0.36, 0.26));
    }
    w.block(0.62, Balken, EICHE, korb + Y * 0.40, V(1.24, 0.16, 1.3));
    for (m, d) in [
        (V(-0.59, 0.51, 0.), V(0.07, 0.08, 1.3)),
        (V(0.59, 0.51, 0.), V(0.07, 0.08, 1.3)),
        (V(0., 0.51, -0.62), V(1.24, 0.08, 0.07)),
        (V(-0.36, 0.51, 0.62), V(0.52, 0.08, 0.07)),
        (V(0.36, 0.51, 0.62), V(0.52, 0.08, 0.07)),
    ] {
        w.block(0.63, Balken, EICHE * 1.2, korb + m, d);
    }
    w.block(0.64, Balken, EICHE * 1.3, korb + V(0., 0.455, 0.74), V(0.17, 0.05, 0.24));
    let zuber = korb + V(0., 0., 0.92);
    w.kranz(0.66, Brett, HOLZ * 0.9, zuber, &[(0.19, 0.), (0.225, 0.29), (0.19, 0.29), (0.17, 0.05)], n.min(14));
    w.kranz(0.67, Erde, WEIN, zuber, &[(0.19, 0.2), (0., 0.201)], n.min(14));
    // The cage of slats, full of husks, and what the beam presses on.
    let (r, unten, oben) = (0.45, 0.50, 1.12);
    w.kranz(0.70, Erde, WEIN * 0.8, korb, &[(r - 0.045, unten), (r - 0.045, oben - 0.12), (0., oben - 0.09)], n);
    if w.nah {
        for i in 0..22 {
            let d = kreis(TAU * i as f32 / 22.);
            let c = HOLZ * w.los.zw(0.62, 0.92);
            w.kasten(0.71, Brett, c, korb + d * r + Y * ((unten + oben) * 0.5), d.kreuz(Y) * 0.05, Y * ((oben - unten) * 0.5), d * 0.013);
        }
        for y in [0.60, 0.96] {
            w.kranz(0.73, Eisen, METALL * 1.4, korb, &[(r + 0.012, y), (r + 0.026, y + 0.004), (r + 0.026, y + 0.05), (r + 0.012, y + 0.054)], n);
        }
    } else {
        w.kranz(0.71, Brett, HOLZ * 0.75, korb, &[(r + 0.01, unten), (r + 0.01, oben)], n);
    }
    w.kranz(0.74, Brett, HOLZ * 0.85, korb + Y * (oben - 0.10), &[(r - 0.06, 0.), (r - 0.06, 0.07), (0., 0.071)], n);
    for (i, x) in [(0, false), (1, true), (2, false)] {
        let d = if x { V(0.2, 0.12, 0.66) } else { V(0.66, 0.12, 0.2) };
        w.block(0.75, Balken, EICHE * (1.1 + 0.15 * i as f32), korb + Y * (oben + 0.03 + 0.12 * i as f32), d);
    }
    // The tree itself: thick where it is held down, thinner towards the screw.
    let achse = |z: f32| p + V(0., 1.66 - 0.035 * (z + 0.85), z);
    let halb = |z: f32| 0.205 - 0.022 * (z + 2.4);
    let ring = |z: f32| {
        let (m, h) = (achse(z), halb(z));
        [m + V(-h * 0.9, -h, 0.), m + V(h * 0.9, -h, 0.), m + V(h * 0.9, h, 0.), m + V(-h * 0.9, h, 0.)]
    };
    let stellen: &[f32] = if w.nah { &[-2.46, -1.6, -0.7, 0.3, 1.4, 2.0, 2.62] } else { &[-2.46, 2.62] };
    w.zug(0.80, Balken, EICHE * 1.35, &stellen.iter().map(|&z| ring(z)).collect::<Vec<_>>(), false);
    // Two pairs of posts hold it between them, a wedge over it behind.
    for (z, h) in [(-2.2, 2.35), (0.85, 2.2)] {
        for s in [-1., 1.] {
            w.block(0.66, Balken, EICHE * 1.1, p + V(s * 0.31, h * 0.5 - 0.1, z), V(0.17, h + 0.2, 0.2));
        }
        w.block(0.78, Balken, EICHE * 1.2, p + V(0., h - 0.09, z), V(0.98, 0.15, 0.17));
        if z < 0. {
            w.block(0.82, Balken, HOLZ * 0.8, p + V(0., (achse(z).1 - p.1 + halb(z) + h - 0.165) * 0.5, z), V(0.5, h - 0.165 - (achse(z).1 - p.1) - halb(z), 0.15));
        }
    }
    // The screw, cut from pear wood, with the stone it lifts.
    let m = p + Z * 2.36;
    let gang = 0.085;
    let mut profil = vec![(0.085, 0.62), (0.085, 1.05)];
    if w.nah {
        let k = ((2.42 - 1.05) / gang) as usize;
        profil.extend((0..k).flat_map(|i| [(0.058, 1.05 + gang * (i as f32 + 0.45)), (0.083, 1.05 + gang * (i as f32 + 0.95))]));
    }
    profil.extend([(0.07, 2.42), (0., 2.44)]);
    w.kranz(0.84, Brett, HOLZ * 0.95, m, &profil, if w.nah { 12 } else { 6 });
    // Its nut in the beam, and the bar to walk round with.
    w.block(0.83, Balken, HOLZ * 0.8, achse(2.36) + Y * (halb(2.36) + 0.05), V(0.40, 0.12, 0.36));
    w.rund(0.86, Balken, HOLZ * 0.9, m + V(-0.52, 0.86, -0.14), m + V(0.52, 0.86, 0.14), 0.032);
    w.kranz(0.65, Bruchstein, STEIN * 1.05, m, &[(0.36, 0.05), (0.40, 0.12), (0.39, 0.48), (0.34, 0.54), (0., 0.55)], if w.nah { 14 } else { 7 });
    w.kranz(0.85, Eisen, METALL * 1.6, m, &[(0.12, 0.54), (0.12, 0.60), (0.09, 0.63)], n.min(12));
}

/// A heap of grapes `r` wide up to `y`: bunches as they were laid in, round berries with their bloom.
pub fn traubenhaufen(r: f32, y: f32) -> Vec<Netz> {
    let mut w = Werk::neu(true, Los(33));
    let blau = V(0.080, 0.048, 0.150);
    w.kranz(1., Putz, blau * 0.22, Y * y, &[(r * 0.98, -0.04), (r * 0.80, 0.012), (r * 0.45, 0.042), (0., 0.055)], 9);
    let hoch = |a: f32| y + 0.075 * (1. - (a / r).powi(2));
    for b in 0..11 {
        let a = r * 0.80 * ((b as f32 + 0.2) / 11.).sqrt();
        let m = kreis(2.4 * b as f32) * a;
        let d = kreis(w.los.zw(0., TAU));
        let c = V(blau.0 * w.los.zw(0.8, 1.5), blau.1, blau.2 * w.los.zw(0.85, 1.1)) * w.los.zw(0.85, 1.25);
        for i in 0..11 {
            let t = i as f32 / 11.;
            // Broad at the stalk, one berry at the point.
            let breit = 0.042 * (1. - t * t);
            let q = m + d * (0.11 * t - 0.05) + d.kreuz(Y) * (breit * (i as f32 * 2.4).sin());
            let weit = V(q.0, 0., q.2).lang().min(r * 0.99);
            let q = V(q.0, hoch(weit) + 0.012 + 0.6 * breit * (i as f32 * 2.4).cos().max(-0.3), q.2);
            let g = w.los.zw(0.0145, 0.0185);
            beere(&mut w, q, g, c * (0.86 + 0.05 * (i % 5) as f32));
        }
    }
    w.netze
}
fn beere(w: &mut Werk, p: V, r: f32, c: V) {
    let q = |k: usize, j: usize| {
        let (a, h) = (TAU * (j as f32 + 0.5 * (k % 2) as f32) / 6., [-0.5f32, 0.45, 1.25][k]);
        kreis(a) * h.cos() + Y * h.sin()
    };
    // The bloom lies on top.
    let hell = |d: V| c * (0.62 + 0.75 * (d.1 * 0.5 + 0.5)) + V(0.03, 0.034, 0.045) * d.1.max(0.);
    for k in 0..2 {
        for j in 0..6 {
            let d = [q(k, j), q(k, j + 1), q(k + 1, j + 1), q(k + 1, j)];
            let mut d = d;
            if (d[1] - d[0]).kreuz(d[2] - d[0]).punkt(d[0]) < 0. {
                d.reverse();
            }
            w.gebogen(1., Putz, c, &d.map(|v| p + v * r), &d, 0.);
            w.toene(Putz, &d.map(hell));
        }
    }
}
/// What lies in the tub in October: skins and juice, whole berries here and there. The origin is the middle of its floor.
pub fn maische() -> Vec<Netz> {
    let mut w = Werk::neu(true, Los(57));
    let (_, r, _, y) = BOTTICH;
    let r = r - 0.045;
    let hoch = |p: V| y + 0.012 * ((p.0 * 17.).sin() + (p.2 * 21. + p.0 * 6.).sin());
    let ringe = [0., 0.22, 0.45, 0.68, 0.88, 1.];
    for j in 0..20 {
        let [a, b] = [j, j + 1].map(|j| kreis(TAU * j as f32 / 20.));
        for k in ringe.windows(2) {
            let mut e = vec![a * (r * k[1]), b * (r * k[1]), b * (r * k[0])];
            if k[0] > 0. {
                e.push(a * (r * k[0]));
            }
            let e: Vec<V> = e.into_iter().map(|p| p + Y * hoch(p)).collect();
            w.gebogen(1., Putz, WEIN, &e, &vec![Y; e.len()], 0.);
            w.toene(Putz, &e.iter().map(|p| WEIN * (0.9 + 9. * (hoch(*p) - y))).collect::<Vec<_>>());
        }
    }
    for i in 0..85 {
        let p = kreis(2.4 * i as f32) * (r * 0.97 * ((i as f32 + 0.5) / 85.).sqrt());
        let g = w.los.zw(0.016, 0.022);
        let c = V(0.052, 0.019, 0.050) * w.los.zw(0.7, 1.7);
        beere(&mut w, p + Y * (hoch(p) - 0.004), g, c);
    }
    w.netze
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hang(steil: f32, quer: f32) -> impl Fn([f32; 2]) -> f32 {
        move |[x, z]| -z * steil + x * quer + 0.12 * (x * 0.6).sin()
    }
    #[test]
    fn wein_passt_an_jeden_hang() {
        for (steil, quer) in [(0.15, 0.), (0.3, 0.1), (0.6, 0.), (0.55, -0.2)] {
            let land = hang(steil, quer);
            let b = berg([11., 7.5], 2, &land);
            // Nothing floats: every wall reaches into the ground, and nothing but stakes rises far above it.
            for n in b.nah.iter().chain(&b.fern).filter(|n| matches!(n.stoff, Erde | Bruchstein)) {
                for p in &n.ort {
                    let ueber = p[1] - land([p[0], p[2]]);
                    assert!((-1.3..0.95).contains(&ueber), "{steil} {quer} {p:?} {ueber}");
                }
            }
            for r in 0..3 {
                for i in -10..=10 {
                    let x = i as f32 * 0.5;
                    let (_, h, _) = stufe(x, r, &land);
                    assert!((0.27..=0.66).contains(&h));
                    // Whoever works at a vine stands before the wall, on the slope.
                    let o = [x, REIHEN[r] + 0.58];
                    assert_eq!(boden(o, &land), land(o));
                }
            }
        }
    }
    #[test]
    fn wein_bleibt_bezahlbar() {
        let d = |n: &[Netz]| n.iter().map(|n| n.index.len() / 3).sum::<usize>();
        let b = berg([11., 7.5], 2, &hang(0.35, 0.05));
        let k = kelter(0);
        eprintln!("Weinberg {} {}, Kelter {} {}, Trauben {}, Maische {}", d(&b.nah), d(&b.fern), d(&k.nah), d(&k.fern), d(&traubenhaufen(0.19, 0.195)), d(&maische()));
        assert!(d(&b.fern) < 2200);
    }
    #[test]
    fn wein_hat_vierundzwanzig_plaetze() {
        assert_eq!((faesser().count(), koerbe().count(), stoecke().len()), (24, 24, 24));
    }
}
