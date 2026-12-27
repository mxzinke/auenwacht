//! The palisade, its gate and its tower.
use super::*;

/// How high the trunks stand above the ground, without their points.
pub(super) const ZAUNHOCH: f32 = 2.78;
pub(super) const PFAHL: V = V(0.86, 0.43, 0.19);

/// Pointed trunks side by side. Nearly every one has its own moment, so a battered fence has teeth missing.
pub(super) fn pfaehle(w: &mut Werk, f: (f32, f32), von: f32, bis: f32, hoch: f32, tief: f32) {
    reihe(w, von, bis, &|_, los| f.0 + (f.1 - f.0) * los, &|_| (hoch, tief));
}
/// The same for a whole piece: it is closed in the middle last, and there it breaks first.
fn zaun(w: &mut Werk, von: f32, bis: f32, halb: f32, tief: f32) {
    reihe(w, von, bis, &|x, los| 0.12 + 0.48 * (0.45 * los + 0.55 * (1. - (x / halb).abs().min(1.))), &|_| (ZAUNHOCH, tief));
}
/// How trunk number i has grown, so the axes find its bark again: its radius by its width, where it stands beside its place and where its top leans.
pub(super) fn wuchs(i: usize) -> (f32, V, V) {
    let t = |k: f32| (i as f32 * 0.618 * k + 0.21 * k).fract() - 0.5;
    (0.535 + 0.07 * t(1.), V(0.03 * t(2.9), 0., 0.08 * t(3.7)), V(0.08 * t(4.7), 0., 0.06 * t(5.3)))
}
/// Its seven sides.
pub(super) fn rinde(i: usize) -> [V; 7] {
    std::array::from_fn(|j| kreis(TAU * j as f32 / 7. + i as f32))
}
/// `zeit` says when a trunk is set, from its place and its lot, `mass` how high it stands and how deep.
fn reihe(w: &mut Werk, von: f32, bis: f32, zeit: &dyn Fn(f32, f32) -> f32, mass: &dyn Fn(f32) -> (f32, f32)) {
    let b = if w.nah { 0.27 } else { 0.62 };
    let n = ((bis - von) / b).round().max(1.) as usize;
    let b = (bis - von) / n as f32;
    for i in 0..n {
        let x = von + b * (i as f32 + 0.5);
        let zeit = zeit(x, (i as f32 * 0.618 + 0.3).fract());
        let (hoch, tief) = mass(x);
        let c = PFAHL * w.los.zw(0.66, 1.08);
        let kopf = HOLZ * w.los.zw(1.15, 1.6);
        if !w.nah {
            let y = hoch + 0.02 + 0.09 * (i as f32 * 2.1).sin();
            for s in [1., -1.] {
                let p = |x2: f32, y: f32| V(x + x2 * s * b * 0.5, y, s * 0.12);
                w.flaeche(zeit, Balken, c, &[p(-1., -tief), p(1., -tief), p(1., y), p(-1., y)]);
                w.flaeche(zeit, Balken, kopf, &[p(-0.8, y), p(0.8, y), V(x, y + 0.36, 0.)]);
            }
            continue;
        }
        let (dick, neben, k) = wuchs(i);
        let r = b * dick;
        let y = hoch + w.los.zw(-0.13, 0.13);
        let m = X * x + neben;
        let ring = rinde(i);
        let spitze = m + k + Y * (y + w.los.zw(0.3, 0.42));
        for j in 0..7 {
            let (u, v) = (ring[j], ring[(j + 1) % 7]);
            let p = |d: V, o: bool| m + d * (r * if o { 0.93 } else { 1. }) + if o { k + Y * y } else { Y * -tief };
            w.gebogen(zeit, Balken, c, &[p(v, false), p(v, true), p(u, true), p(u, false)], &[v, v, u, u], i as f32 * 0.43);
            w.flaeche(zeit, Balken, kopf, &[p(u, true), p(v, true), spitze]);
        }
    }
}
/// Thrown-up earth along the outside, with grass that has taken to it. Its foot follows the meadow.
/// Towards a brook and at the ends in `aus` it runs out, or its cut end would stand in the air.
pub(super) fn wall(w: &mut Werk, b: &Wehrbau, (von, bis): (f32, f32), aus: [bool; 2], bach: Option<Gewoelbe>) {
    let z = 0.1;
    let halb = b.laenge * 0.5;
    let (n, m) = if w.nah { (((bis - von) / 0.3).ceil() as usize, 7) } else { (2, 3) };
    // From the foot of the wall down into the meadow: how far out, how high, how much of it lies on the meadow.
    let quer = [(z - 0.1, 0.42, 0.), (z + 0.32, 0.36, 0.25), (z + 0.78, 0.1, 0.8), (z + 1.06, -0.12f32, 1.)];
    let ort = |x: f32, v: f32| {
        let k = (v * 3.).min(2.999);
        let (i, t) = (k as usize, k.fract());
        let (p, q) = (quer[i], quer[i + 1]);
        let wiese = b.boden_vorn(x).clamp(-1.4, 0.4);
        let (vorn, hoch) = (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t + wiese * (p.2 + (q.2 - p.2) * t));
        // Quiet at the joints, where the next bank begins.
        let ruhig = ((x - von).min(bis - x) / 0.6).clamp(0., 1.);
        let a = if n > 2 { ruhig * (0.07 * (x * 3.1 + 3. * v).sin() + 0.04 * (x * 7.7 + 5. * v).cos() + 0.05 * v * (x * 5.3).sin()) } else { 0. };
        let nah = bach.map_or(9., |g| (g.von - x).max(x - g.bis));
        let nah = [aus[0].then(|| x - von), aus[1].then(|| bis - x)].into_iter().flatten().fold(nah, f32::min);
        let t = (nah / 0.95).clamp(0., 1.);
        let voll = t * t * (3. - 2. * t);
        // From afar a little lower: it throws the shadow, and a dark wedge lay where it stuck out of the near one.
        let tief = if n > 2 { 0.55 } else { 0.64 };
        V(x, (hoch + a * 0.8 + 0.55) * voll - tief, z + (vorn + a - z) * (0.3 + 0.7 * voll))
    };
    let normale = |x: f32, v: f32| (ort(x, v + 0.03) + ort(x, v - 0.03) * -1.).kreuz(ort(x + 0.05, v) + ort(x - 0.05, v) * -1.).eins();
    // Bare where the wall stands, further down turf has crept up in tongues.
    let farbe = |x: f32, v: f32| {
        // At the joints one tone, or every piece would end in a line.
        let ruhig = ((halb - x.abs()) / 0.9).clamp(0., 1.);
        let t = 0.5 + ruhig * (0.28 * (x * 2.3 + v).sin() + 0.22 * (x * 6.1 - 4. * v).cos());
        let erde = V(0.36, 0.25, 0.14) * (0.86 + 0.26 * t);
        let gras = V(0.125, 0.235, 0.045) + V(0.1, 0.11, 0.025) * t;
        let k = ((v - 0.62 + 0.42 * t) * 2.6).clamp(0., 0.94);
        erde * (1. - k) + gras * k
    };
    for i in 0..n {
        for j in 0..m {
            let x = |i: usize| von + (bis - von) * i as f32 / n as f32;
            let v = |j: usize| j as f32 / m as f32;
            let k = [(x(i), v(j)), (x(i), v(j + 1)), (x(i + 1), v(j + 1)), (x(i + 1), v(j))];
            let q = k.map(|(x, v)| ort(x, v));
            // Round where it is round, but a fold at the brook stays a fold.
            let [u, o] = [(1, 2), (2, 3)].map(|(a, b)| (q[a] - q[0]).kreuz(q[b] - q[0]).eins());
            let weich = k.map(|(x, v)| {
                let n = normale(x, v.clamp(0.04, 0.96));
                if n.punkt(u).min(n.punkt(o)) > 0.65 { n } else { (u + o).eins() }
            });
            w.gebogen(0.06, Erde, STEIN, &q, &weich, 0.);
            w.toene(Erde, &k.map(|(x, v)| farbe(x, v)));
            w.bild(Erde, &q.map(|q| [q.0, -q.2 - q.1 * 0.6]));
        }
    }
    if w.nah {
        for _ in 0..((bis - von) * 11.) as usize {
            let (x, t) = (w.los.zw(von + 0.1, bis - 0.1), w.los.zw(0.3, 1.));
            let h = w.los.zw(0.12, 0.3);
            // Where the turf is, there the tufts stand.
            if bach.is_none_or(|g| !g.bei(x, 0.9)) && farbe(x, t).0 < 0.27 {
                platz::gras(w, ort(x, t) - Y * 0.03, h);
            }
        }
    }
}
/// Boards across, their beams, posts and a rail on the inner side.
/// `stuetzen`: they stand on posts of their own. `pfosten`: so does the rail, else the posts of a roof carry it.
#[allow(clippy::too_many_arguments)]
pub(super) fn bohlen(w: &mut Werk, f: f32, (von, bis): (f32, f32), y: f32, vorn: f32, stuetzen: bool, pfosten: bool, luecke: Option<f32>) {
    let l = bis - von;
    let n = if w.nah { (l / 0.25).round().max(1.) as usize } else { 1 };
    for i in 0..n {
        let b = l / n as f32;
        let c = HOLZ * w.los.zw(0.66, 1.08);
        let aus = if w.nah { w.los.zw(-0.03, 0.03) } else { 0. };
        w.block(f, Brett, c, V(von + b * (i as f32 + 0.5), y - 0.035, (vorn + RAND + aus) * 0.5), V(b - if w.nah { 0.014 } else { 0. }, 0.07, vorn - RAND - aus));
    }
    let k = (l / 1.6).round().max(1.) as usize;
    for i in 0..k {
        let x = von + l * (i as f32 + 0.5) / k as f32;
        let hinten = RAND + 0.09;
        let im_weg = luecke.is_some_and(|g| (x - g).abs() < 0.65);
        if w.nah {
            w.brett(f - 0.05, EICHE, V(x, y - 0.14, vorn), V(x, y - 0.14, RAND - 0.03), 0.14);
        }
        if stuetzen {
            w.pfahl(f - 0.09, V(x, -0.75, hinten), y + 0.62, 0.15);
            if w.nah {
                w.brett(f - 0.06, EICHE, V(x, y * 0.42, hinten), V(x, y - 0.2, vorn - 0.2), 0.1);
            }
        } else if w.nah && y != BRUECKE {
            w.brett(f - 0.06, EICHE, V(x, y - 0.95, vorn), V(x, y - 0.2, hinten), 0.12);
        }
        if pfosten && !im_weg && (w.nah || i == 0) {
            w.pfahl(f + 0.02, V(x, y - 0.1, hinten), 1.08, 0.1);
        }
    }
    let stuecke = luecke.map_or([(von, bis), (0., 0.)], |g| [(von, g - 0.4), (g + 0.4, bis)]);
    for (u, o) in stuecke.into_iter().filter(|s| s.1 - s.0 > 0.12) {
        for h in [0.52, 0.93] {
            if w.nah || h > 0.6 {
                w.block(f + 0.03, Balken, HOLZ * 0.78, V((u + o) * 0.5, y + h, RAND + 0.09), V(o - u, 0.08, 0.07));
            }
        }
    }
    for x in luecke.into_iter().flat_map(|g| [g - 0.4, g + 0.4]).filter(|x| (von..bis).contains(x)) {
        if !w.nah {
            break;
        }
        w.pfahl(f + 0.02, V(x, y - 0.1, RAND + 0.09), 1.12, 0.1);
    }
}
/// Nobody walks off the end of the boards.
pub(super) fn quergelaender(w: &mut Werk, f: f32, b: &Wehrbau, y: f32, vorn: f32) {
    let h = b.laenge * 0.5;
    for (_, s) in b.auslauf.iter().zip([-1., 1.]).filter(|e| e.0.is_some()) {
        let x = s * (h - 0.06);
        for h in [0.52, 0.93] {
            w.block(f, Balken, HOLZ * 0.78, V(x, y + h, (vorn + RAND) * 0.5), V(0.07, 0.08, vorn - RAND));
        }
        for z in [vorn - 0.06, RAND + 0.09] {
            w.pfahl(f, V(x, y - 0.1, z), 1.12, 0.1);
        }
    }
}
/// Where the palisade ends at rock or water the trunks go on, shorter and shorter.
fn holzzunge(w: &mut Werk, a: &Auslauf, s: f32, h: f32) {
    let weit = a.weit.min(3.4);
    if weit < 0.5 {
        return;
    }
    let mass = |x: f32| {
        let x = s * x - h;
        let t = x / 3.4;
        let y = match a.wasser {
            Some(y) => y + 2.1 * (1. - t) + 0.25,
            None => a.boden(x) + 2.5 * (1. - t) + 0.35,
        };
        (y.min(ZAUNHOCH), 0.7 - a.boden(x))
    };
    let (von, bis) = if s > 0. { (h, h + weit) } else { (-h - weit, -h) };
    reihe(w, von, bis, &|_, los| 0.12 + 0.3 * los, &mass);
    if w.nah {
        // A slanting rail holds them together.
        let p = |x: f32| V(s * (h + x), mass(s * (h + x)).0 - 0.38, -0.2);
        w.brett(0.61, EICHE, p(0.), p(weit - 0.1), 0.12);
    }
}
pub(super) fn palisade(w: &mut Werk, bau: &mut Bau, b: &Wehrbau) {
    let h = b.laenge * 0.5;
    let bach = b.gewoelbe();
    // It runs out where nothing follows, and beside the little door.
    let ende = |x: f32| if x < 0. { b.auslauf[0].is_some() } else { b.auslauf[1].is_some() };
    let tuer = PFORTE + 0.25;
    for (von, bis) in if b.pforte { vec![(-h, -tuer), (tuer, h)] } else { vec![(-h, h)] } {
        for (u, o) in ohne(von, bis, bach) {
            wall(w, b, (u, o), [if u == -h { ende(-1.) } else { u == tuer }, if o == h { ende(1.) } else { o == -tuer }], bach);
        }
    }
    let hoch = ZAUNHOCH;
    for (k, s) in [-1., 1.].into_iter().enumerate() {
        if let Some(a) = &b.auslauf[k] {
            holzzunge(w, a, s, h);
        }
    }
    if b.pforte {
        for s in [-1., 1.] {
            let (u, o) = if s < 0. { (-h, -PFORTE - 0.12) } else { (PFORTE + 0.12, h) };
            for (u, o) in ohne(u, o, bach) {
                pfaehle(w, (0.12, 0.6), u, o, hoch, b.tief);
            }
            w.pfahl(0.11, V(s * (PFORTE + 0.05), -b.tief, 0.), 3.1 + b.tief, 0.2);
        }
        w.block(0.2, Balken, EICHE, V(0., 2.14, 0.), V(PFORTE * 2. + 0.5, 0.2, 0.24));
        pfosten_ueber(w, -PFORTE, PFORTE, 2.24, hoch);
        pforte(w, bau, 2.02, 0.);
    } else {
        for (u, o) in ohne(-h, h, bach) {
            zaun(w, u, o, h, b.tief);
        }
    }
    if let Some(g) = bach {
        rechen(w, &g, hoch);
    }
    if w.nah {
        // Two rails tie them, wound with rope at every other post.
        for y in [0.95f32, 2.36] {
            for (u, o) in if b.pforte && y < 2. { vec![(-h, -PFORTE), (PFORTE, h)] } else { vec![(-h, h)] } {
                // Over the brook the lower one lies on the beam of the rake.
                let y = bach.map_or(y, |g| y.max(g.wasser + 0.62));
                w.brett(0.61, EICHE, V(u, y, -0.21), V(o, y, -0.21), 0.13);
            }
            for i in 0..3 {
                let x = -h + b.laenge * (i as f32 + 0.5) / 3.;
                for j in 0..3 {
                    w.block(0.63, Balken, STROH * 0.8, V(x + j as f32 * 0.05, y, -0.13), V(0.04, 0.17, 0.33));
                }
            }
        }
    }
    let ab = 0.7;
    let gang = b.bretter();
    bohlen(w, ab, gang, GANG[0], -0.17, true, true, b.luecke);
    quergelaender(w, ab + 0.03, b, GANG[0], -0.17);
    match b.saat % 5 {
        1 => {
            for (i, x) in [-0.9, 0.1, 1.05].into_iter().enumerate() {
                let c = [(OXID, LEINEN * 0.8), (BLAU, GOLD * 0.7), (GOLD * 0.7, OXID)][i];
                schild(w, V(x, 2.05 + 0.08 * i as f32, 0.2), 0.27, c.0, c.1);
            }
        }
        3 if !b.pforte && bach.is_none() => {
            // Slanting stakes against whoever comes running.
            // All of them from afar too, for that is what throws the shadows.
            for i in 0..7 {
                let x = -h + b.laenge * (i as f32 + 0.5) / 7.;
                // None in the water and none in a tower.
                if (0..2).any(|k| (b.auslauf[k].is_some() || b.turm[k]) && (x - [-h, h][k]).abs() < 1.9) {
                    continue;
                }
                // Dug in as deep as the foot of the wall, however the bank lies.
                let (u, o) = (V(x - 0.05, -0.49, 0.12), V(x + 0.1, 1.15, 1.42));
                let c = PFAHL * w.los.zw(0.7, 1.);
                w.brett(0.9, c, u, o, 0.12);
                if w.nah {
                    let d = (o - u).eins();
                    let (x2, z2) = (X * 0.06, X.kreuz(d) * 0.06);
                    for (p, q) in [(x2 + z2, z2 - x2), (z2 - x2, -x2 - z2), (-x2 - z2, x2 - z2), (x2 - z2, x2 + z2)] {
                        w.flaeche(0.9, Balken, HOLZ * 1.4, &[o + p, o + d * 0.24, o + q]);
                    }
                }
            }
        }
        _ => {}
    }
    if b.saat % 3 == 0 {
        w.pfahl(0.9, V(0.4, GANG[0], RAND + 0.09), 1.7, 0.1);
        laterne(w, bau, V(0.4, GANG[0] + 1.2, RAND + 0.36));
    }
    // Between two of the posts under the boards.
    let n = ((gang.1 - gang.0) / 1.6).round().max(1.);
    let x = gang.0 + (gang.1 - gang.0) * (n * 0.5).floor().max(0.5) / n;
    kram(w, b, x, b.saat / 5, 0.);
    bau.platz("wehrgang", V(0., GANG[0], -0.95), 0.);
}
/// Over a brook the trunks hang from a beam and end above the water, thin stakes comb what is left below.
pub(super) fn rechen(w: &mut Werk, g: &Gewoelbe, hoch: f32) {
    let y = g.wasser + 0.42;
    pfaehle(w, (0.24, 0.6), g.von, g.bis, hoch, -y);
    let (a, b) = (g.von - 0.25, g.bis + 0.25);
    for z in [0.2, -0.2] {
        w.block(0.23, Balken, EICHE, V((a + b) * 0.5, y + 0.04, z), V(b - a, 0.19, 0.15));
    }
    let n = ((g.bis - g.von) / if w.nah { 0.21 } else { 0.5 }).round().max(1.) as usize;
    for i in 0..n {
        let x = g.von + (g.bis - g.von) * (i as f32 + 0.5) / n as f32;
        let c = PFAHL * w.los.zw(0.55, 0.85);
        let schief = w.los.zw(-0.02, 0.02);
        w.balken(0.61, Balken, c, V(x + schief, g.wasser - 0.75, 0.), V(x, y + 0.02, 0.), 0.075, 0.075);
    }
}
/// Short trunks on a lintel.
pub(super) fn pfosten_ueber(w: &mut Werk, von: f32, bis: f32, y: f32, hoch: f32) {
    pfaehle(w, (0.22, 0.6), von, bis, hoch, -y);
}
/// The leaf of a little door, hinged at the left.
pub(super) fn pforte(w: &mut Werk, bau: &mut Bau, h: f32, z: f32) {
    let breit = PFORTE * 2. - 0.04;
    w.dreh(bau, V(-PFORTE + 0.02, 0.03, z), Y, |w| {
        for i in 0..5 {
            let c = HOLZ * w.los.zw(0.6, 0.86);
            w.block(0.9, Brett, c, V(breit * (i as f32 + 0.5) / 5., h * 0.5, 0.), V(breit / 5. - 0.01, h - 0.04, 0.07));
        }
        for y in [0.35, h - 0.4] {
            w.block(0.92, Eisen, METALL, V(breit * 0.5, y, 0.), V(breit * 0.96, 0.09, 0.1));
        }
        w.rund(0.93, Eisen, METALL * 2., V(breit * 0.84, h * 0.48, -0.1), V(breit * 0.84, h * 0.48, 0.1), 0.06);
    });
}

/// A gate between tall posts, a guard's bridge over it under a shingle roof.
pub(super) fn holztor(w: &mut Werk, bau: &mut Bau, b: &Wehrbau) {
    let halb = b.laenge * 0.5;
    let innen = 1.35;
    let oben = 5.05;
    for s in [-1., 1.] {
        let (u, o) = if s < 0. { (-halb, -innen - 0.36) } else { (innen + 0.36, halb) };
        pfaehle(w, (0.12, 0.6), u, o, 2.95, b.tief);
        for z in [0.12, RAND + 0.02] {
            w.pfahl(0.1, V(s * (innen + 0.18), -b.tief, z), oben + b.tief, 0.3);
            if w.nah {
                w.brett(0.44, EICHE, V(s * (innen + 0.16), oben - 0.75, z), V(s * (innen - 0.45), oben - 0.12, z), 0.15);
                w.brett(0.3, EICHE, V(s * (innen + 0.1), BRUECKE - 0.7, z), V(s * (innen - 0.4), BRUECKE - 0.24, z), 0.14);
            }
        }
        if w.nah {
            // Foot stones keep the wheels off the posts.
            let c = STEIN * w.los.zw(0.95, 1.2);
            w.kranz(0.3, Bruchstein, c, V(s * (innen + 0.1), 0., 0.62), &[(0.29, -0.5), (0.26, 0.2), (0.19, 0.4), (0.07, 0.48), (0., 0.49)], 7);
        }
        // Steps up to the bridge.
        let n = if w.nah { 4 } else { 1 };
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let x = s * (halb - 0.95 * t);
            let y = GANG[0] + (BRUECKE - GANG[0]) * (i as f32 + 1.) / (n as f32 + 0.2);
            w.block(0.68, Brett, HOLZ * 0.9, V(x, y - 0.03, -0.92), V(0.95 / n as f32 + 0.05, 0.06, 0.98));
        }
        if w.nah {
            for z in [-0.42, -1.42] {
                w.brett(0.66, EICHE, V(s * (halb + 0.05), GANG[0] - 0.12, z), V(s * (halb - 0.97), BRUECKE - 0.14, z), 0.12);
            }
        }
        laterne(w, bau, V(s * (innen + 0.02), 2.3, RAND - 0.12));
    }
    for z in [0.12, RAND + 0.02] {
        w.block(0.32, Balken, EICHE, V(0., BRUECKE - 0.19, z), V(2. * innen + 0.9, 0.22, 0.24));
        w.block(0.43, Balken, EICHE, V(0., oben, z), V(2. * innen + 1.1, 0.2, 0.22));
    }
    bohlen(w, 0.64, (-halb + 0.94, halb - 0.94), BRUECKE, 0.1, false, true, None);
    // A breastwork of short points, and a painted board on it.
    pfaehle(w, (0.62, 0.7), -innen, innen, BRUECKE + 0.86, -BRUECKE + 0.2);
    schild(w, V(0., BRUECKE + 0.55, 0.3), 0.42, OXID, LEINEN * 0.8);
    // The ridge runs along the bridge.
    let (vorn, hinten) = (0.12 + 0.5, RAND - 0.48);
    let hoch = 1.18 + 0.2 * (b.saat % 3) as f32;
    satteldach(w, -innen - 0.72, innen + 0.72, oben + 0.02, vorn, hinten, hoch, Schindel, GRAUHOLZ * 1.35, [true; 2]);
    if b.saat % 2 == 0 {
        let p = V(-innen - 0.2, oben + hoch - 0.1, (vorn + hinten) * 0.5);
        w.pfahl(0.94, p, 1.5, 0.07);
        burg::wimpel(w, p + Y * 1.45, 1.05, OXID);
    }
    for s in [1., -1.] {
        w.dreh(bau, V(-s * innen, 0.04, 0.04), Y, |w| {
            let h = 2.56;
            let breit = innen - 0.02;
            for i in 0..5 {
                let c = HOLZ * w.los.zw(0.6, 0.92);
                let k = h - 0.05 * ((i * 3) % 4) as f32;
                w.block(0.9, Brett, c, V(s * breit * (i as f32 + 0.5) / 5., k * 0.5, 0.), V(breit / 5. - 0.012, k, 0.09));
            }
            for y in [0.42, h - 0.55] {
                w.block(0.92, Balken, EICHE, V(s * breit * 0.5, y, -0.08), V(breit * 0.97, 0.17, 0.1));
                w.block(0.93, Eisen, METALL, V(s * breit * 0.42, y, 0.055), V(breit * 0.8, 0.09, 0.03));
            }
            w.brett(0.925, EICHE, V(s * 0.08, 0.45, -0.08), V(s * (breit - 0.1), h - 0.6, -0.08), 0.12);
        });
    }
    bau.platz("tor", Z * 1.341, 0.);
}

/// A lookout in the bend of a palisade: trunks round about, a floor, a pointed hat.
pub(super) fn holzturm(w: &mut Werk, bau: &mut Bau, b: &Wehrbau) {
    let r = 1.5;
    let traufe = 4.35 + 0.25 * (b.saat % 3) as f32;
    let n = if w.nah { 34 } else { 12 };
    for i in 0..n {
        let a = TAU * i as f32 / n as f32;
        // Where the walks come in the trunks stay below the boards.
        let offen = b.arme.iter().zip(b.neige).filter(|(t, _)| ((a - *t + PI).rem_euclid(TAU) - PI).abs() < 0.42).map(|(_, n)| n.min(0.) * (r + 0.2)).reduce(f32::min);
        let hoch = if let Some(ab) = offen { GANG[0] - 0.12 + ab } else { 2.75 + 0.1 * (i as f32 * 2.3).sin() };
        let f = 0.1 + 0.3 * (i as f32 * 0.618).fract();
        rundum(w, X * 0., a, r, |w| {
            let c = PFAHL * w.los.zw(0.66, 1.05);
            let d = TAU * r / n as f32 * 0.54;
            if w.nah {
                w.kranz(f, Balken, c, X * 0., &[(d, -b.tief), (d * 0.95, hoch)], 6);
                w.kranz(f, Balken, HOLZ * 1.4, X * 0., &[(d * 0.95, hoch), (0., hoch + if offen.is_some() { 0.02 } else { 0.34 })], 6);
            } else {
                for s in [1., -1.] {
                    w.tafel(f, Balken, c, V(0., (hoch - b.tief) * 0.5, s * 0.1), X * (s * d), Y * ((hoch + b.tief) * 0.5));
                }
                if offen.is_none() {
                    w.flaeche(f, Balken, HOLZ * 1.4, &[V(-d, hoch, 0.1), V(d, hoch, 0.1), V(0., hoch + 0.34, 0.)]);
                }
            }
        });
    }
    // Two hoops hold them together.
    if w.nah {
        // The upper one below the lower of both walks.
        let ab = b.neige.iter().fold(0f32, |a, n| a.min(n * (r + 0.2)));
        for y in [0.7, 1.62 + ab] {
            w.kranz(0.42, Balken, EICHE, Y * y, &[(r + 0.1, 0.), (r + 0.17, 0.02), (r + 0.17, 0.13), (r + 0.1, 0.15)], 20);
        }
        let bretter = 11;
        for i in 0..bretter {
            let x = (i as f32 + 0.5) / bretter as f32 * 2. - 1.;
            let l = (1. - x * x).max(0.02).sqrt() * (r - 0.06);
            let c = HOLZ * w.los.zw(0.66, 1.05);
            // A finger higher than the walks that run into it, or the two would flicker.
            w.block(0.44, Brett, c, V(x * r, GANG[0] - 0.022, 0.), V(2. * r / bretter as f32 - 0.012, 0.07, 2. * l));
        }
    } else {
        w.kranz(0.44, Brett, HOLZ * 0.9, Y * (GANG[0] - 0.057), &[(r - 0.1, 0.), (r - 0.1, 0.07), (0., 0.07)], 8);
    }
    for i in 0..6 {
        let d = kreis(TAU * (i as f32 + 0.5) / 6.) * (r - 0.06);
        if w.nah || i % 2 == 0 {
            w.pfahl(0.45, d + Y * (GANG[0] - 0.1), traufe - GANG[0] + 0.1, 0.13);
        }
        if w.nah {
            let e = kreis(TAU * (i as f32 + 1.5) / 6.) * (r - 0.06);
            w.brett(0.46, EICHE, d + Y * (traufe - 0.08), e + Y * (traufe - 0.08), 0.12);
        }
    }
    turm::kegel(w, Y * traufe, r + 0.55, 2. + 0.3 * (b.saat % 2) as f32, Schindel, GRAUHOLZ * 1.35);
    if w.nah {
        dorf::lampe(w, bau, V(0., traufe - 0.75, 0.));
        w.brett(0.94, METALL, V(0., traufe - 0.5, 0.), V(0., traufe, 0.), 0.03);
    } else {
        bau.lichter.push([0., traufe - 0.75, 0.]);
    }
    bau.platz("wache", V(0., GANG[0], 0.), 0.);
}
