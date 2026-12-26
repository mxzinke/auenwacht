//! Ways over the brook: stepping stones, a footbridge of oak, an arch of stone.
//! They run along +Z around the middle, y = 0 is the straight line between both banks.
use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Uebergang {
    Furt,
    Steg,
    Bogen,
}

/// `bahn` tells how high one walks above the banks, from 0 to 1 along the way. `gefaelle` is how much the far bank lies higher.
pub fn uebergang(art: Uebergang, lang: f32, breit: f32, gefaelle: f32, saat: u64, bahn: impl Fn(f32) -> f32) -> Bau {
    // A point across, over the deck, and along in metres from the near bank.
    let p = |x: f32, y: f32, s: f32| V(x, bahn(s / lang) + gefaelle * (s / lang - 0.5) + y, s - lang / 2.);
    modell([breit, lang], Los(saat), |w, _| match art {
        Uebergang::Furt => furt(w, lang, gefaelle),
        Uebergang::Steg => steg(w, lang, breit, &p),
        Uebergang::Bogen => bogen(w, lang, breit, &p),
    })
}

fn furt(w: &mut Werk, lang: f32, gefaelle: f32) {
    let n = (lang / 0.62).round().max(2.) as usize;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        for (reihe, x) in [(0, if i % 2 == 0 { 0.17 } else { -0.15 }), (1, 0.9), (2, -0.94)] {
            // The outer ones only show where the water parts around them.
            let r = if reihe == 0 { w.los.zw(0.27, 0.35) } else { w.los.zw(0.12, 0.24) };
            let (dx, dz) = (w.los.zw(-0.06, 0.06), w.los.zw(-0.07, 0.07));
            if reihe > 0 && w.los.zw(0., 1.) < 0.45 {
                continue;
            }
            let h = if reihe == 0 { 0.075 } else { w.los.zw(0.02, 0.07) };
            let m = V(x + dx, gefaelle * (t - 0.5), (t - 0.5) * lang + dz);
            let c = STEIN * w.los.zw(0.78, 1.12);
            let ecken = if w.nah { 9 } else { 6 };
            let ring = |f: f32, y: f32| -> Vec<V> {
                (0..ecken)
                    .map(|k| {
                        let a = k as f32 * std::f32::consts::TAU / ecken as f32;
                        let beule = 1. + 0.15 * (a * 2. + i as f32 * 2.1 + reihe as f32).sin() + 0.07 * (a * 3. + i as f32).cos();
                        m + kreis(a) * (r * f * beule) + Y * y
                    })
                    .collect()
            };
            stein(w, 0.4, c, &[ring(1.08, -0.16), ring(1., h - 0.04), ring(0.86, h)]);
        }
    }
}
/// A flat stone from its rings, closed on top.
fn stein(w: &mut Werk, f: f32, c: V, ringe: &[Vec<V>]) {
    let n = ringe[0].len();
    for paar in ringe.windows(2) {
        for k in 0..n {
            let l = (k + 1) % n;
            w.flaeche(f, Bruchstein, c, &[paar[0][k], paar[0][l], paar[1][l], paar[1][k]]);
        }
    }
    w.flaeche(f, Bruchstein, c * 1.12, &ringe[ringe.len() - 1]);
}

fn steg(w: &mut Werk, lang: f32, breit: f32, p: &impl Fn(f32, f32, f32) -> V) {
    let b = breit / 2.;
    let n = if w.nah { 8 } else { 4 };
    let s = |i: usize| lang * i as f32 / n as f32;
    for r in [-1., 1.] {
        for i in 0..n {
            w.balken(0.24, Balken, EICHE, p(r * (b - 0.35), -0.19, s(i)), p(r * (b - 0.35), -0.19, s(i + 1)), 0.2, 0.17);
        }
        // Posts down into the bed, a rail to hold on to.
        let m = (lang / 1.7).ceil().max(2.) as usize;
        let pfosten = |i: usize| 0.12 + (lang - 0.24) * i as f32 / m as f32;
        for i in 0..=m {
            let u = p(r * (b + 0.07), 0., pfosten(i));
            w.pfahl(0.1 + 0.1 * i as f32 / m as f32, u - Y * 1.1, 2.1, 0.125);
            if w.nah {
                w.kranz(0.62, Balken, HOLZ, u + Y, &[(0.085, 0.), (0.085, 0.025), (0.03, 0.08), (0., 0.08)], 6);
            }
        }
        for i in 0..m {
            let (a, e) = (p(r * (b + 0.07), 0., pfosten(i)), p(r * (b + 0.07), 0., pfosten(i + 1)));
            w.brett(0.72 + 0.1 * i as f32 / m as f32, HOLZ, a + Y * 0.9, e + Y * 0.9, 0.085);
            if w.nah {
                w.brett(0.84 + 0.1 * i as f32 / m as f32, EICHE * 1.2, a + Y * 0.5, e + Y * 0.5, 0.06);
            }
        }
    }
    let n = if w.nah { (lang / 0.235).round() as usize } else { 7 };
    let d = lang / n as f32;
    for i in 0..n {
        let m = p(w.los.zw(-0.03, 0.03), -0.045, d * (i as f32 + 0.5));
        let laengs = (p(0., 0., d * (i as f32 + 0.96)) - p(0., 0., d * (i as f32 + 0.04))) * 0.5;
        let (c, x) = (HOLZ * w.los.zw(0.72, 1.08), X * (b + w.los.zw(-0.02, 0.05)));
        w.kasten(0.32 + 0.35 * i as f32 / n as f32, Brett, c, m, x, laengs.kreuz(X).eins() * 0.042, laengs);
    }
}

fn bogen(w: &mut Werk, lang: f32, breit: f32, p: &impl Fn(f32, f32, f32) -> V) {
    let b = breit / 2. + 0.12;
    let n = if w.nah { 18 } else { 8 };
    // Each opening is half an ellipse; a long bridge has two and a pier between them.
    let boegen: &[f32] = if lang > 6.8 { &[0.32, 0.68] } else { &[0.5] };
    let halb = lang * if boegen.len() > 1 { 0.145 } else { 0.31 };
    let rand = |i: usize| lang * i as f32 / n as f32;
    let oben = p(0., 0., lang * boegen[0]).1.min(p(0., 0., lang * boegen[boegen.len() - 1]).1) - 0.3;
    let unten = |s: f32| {
        let x = boegen.iter().map(|b| (s - lang * b) / halb).fold(9f32, |a, x| if x.abs() < a.abs() { x } else { a });
        if x.abs() < 1. { oben * (1. - x * x).sqrt() - 0.02 } else { -0.45 }
    };
    // Even steps, with the ends of the arches among them.
    let enden: Vec<f32> = boegen.iter().flat_map(|b| [lang * b - halb, lang * b + halb]).collect();
    let mut stellen: Vec<f32> = (0..=n).map(rand).filter(|s| enden.iter().all(|e| (s - e).abs() > 0.13)).collect();
    for b in boegen {
        stellen.extend([-1., 1.].into_iter().flat_map(|r| [0., 0.02, 0.12].map(|k| lang * b + r * (halb - k))));
    }
    stellen.sort_by(f32::total_cmp);
    let mauer = Bruchstein;
    for q in stellen.windows(2) {
        let (s, e) = (q[0], q[1]);
        let f = |s: f32| 0.12 + 0.3 * (1. - ((s - lang / 2.) / (lang / 2.)).abs());
        let (u, v) = (unten(s), unten(e));
        for r in [-1., 1.] {
            let punkt = |x: f32, y: f32, s: f32| V(x, y, s - lang / 2.);
            let (h, i) = (p(0., 0.5, s).1, p(0., 0.5, e).1);
            w.aussen(f(s), mauer, STEIN, [punkt(r * b, u, s), punkt(r * b, v, e), punkt(r * b, i, e), punkt(r * b, h, s)], punkt(0., 0.3, s));
            // The inner face of the parapet looks at the road.
            let k = b - 0.25;
            w.aussen(
                0.6,
                mauer,
                STEIN * 1.04,
                [punkt(r * k, p(0., -0.1, s).1, s), punkt(r * k, p(0., -0.1, e).1, e), punkt(r * k, i, e), punkt(r * k, h, s)],
                punkt(r * (b + 1.), 0.3, s),
            );
        }
        if u > -0.4 && v > -0.4 {
            let l = |x: f32, y: f32, s: f32| V(x, y, s - lang / 2.);
            w.aussen(f(s), mauer, STEIN * 0.7, [l(-b, u, s), l(-b, v, e), l(b, v, e), l(b, u, s)], l(0., u + 2., s));
        }
    }
    // Wedges around the arch, a little proud of the wall.
    let keile = if w.nah { 13 } else { 0 };
    for (i, mitte) in boegen.iter().flat_map(|b| (0..keile).map(move |i| (i, lang * (b - 0.5)))) {
        let a = |k: f32| std::f32::consts::PI * (i as f32 + k) / keile as f32;
        let ort = |a: f32, f: f32| V(0., (oben + f) * a.sin() - 0.02, mitte - (halb + f) * a.cos());
        let c = STEIN * w.los.zw(1.02, 1.3);
        let hoch = if i == keile / 2 { 0.27 } else { 0.2 };
        for r in [-1., 1.] {
            let q = [ort(a(0.04), 0.), ort(a(0.96), 0.), ort(a(0.96), hoch), ort(a(0.04), hoch)];
            let ringe = [b - 0.05, b + 0.045].map(|x| q.map(|q| q + X * (r * x)));
            w.zug(0.16 + 0.2 * (1. - (2. * i as f32 / (keile - 1) as f32 - 1.).abs()), mauer, c, &ringe, false);
        }
    }
    // Caps on the parapet, and a stout stone at each end of it.
    let m = if w.nah { (lang / 0.62).round() as usize } else { 4 };
    for r in [-1., 1.] {
        let x = r * (b - 0.125);
        for i in 0..m {
            let (s, e) = (lang * (i as f32 + 0.02) / m as f32, lang * (i as f32 + 0.98) / m as f32);
            let c = STEIN * w.los.zw(1.1, 1.32);
            w.balken(0.78 + 0.1 * i as f32 / m as f32, mauer, c, p(x, 0.54, s), p(x, 0.54, e), 0.11, 0.34);
        }
        for s in [0., lang] {
            let u = p(x, 0., s);
            w.block(0.55, mauer, STEIN * 1.1, u + Y * 0.12, V(0.44, 1.14, 0.44));
            w.kranz(0.9, mauer, STEIN * 1.25, u + Y * 0.69, &[(0.33, 0.), (0.33, 0.07), (0.12, 0.2), (0., 0.2)], if w.nah { 8 } else { 4 });
        }
    }
    // The road itself: laid stones over a bed.
    let innen = b - 0.25;
    for i in 0..n {
        let (s, e) = (rand(i), rand(i + 1));
        w.aussen(0.5, Erde, BODEN * 0.8, [p(-innen, -0.03, s), p(-innen, -0.03, e), p(innen, -0.03, e), p(innen, -0.03, s)], p(0., -2., s));
    }
    if !w.nah {
        for i in 0..n {
            let (s, e) = (rand(i), rand(i + 1));
            w.aussen(0.7, mauer, STEIN * 1.15, [p(-innen, 0., s), p(-innen, 0., e), p(innen, 0., e), p(innen, 0., s)], p(0., -2., s));
        }
        return;
    }
    let reihen = (lang / 0.44).round() as usize;
    let tief = lang / reihen as f32;
    for i in 0..reihen {
        let mut x = -innen;
        while x < innen - 0.05 {
            let mut weit = w.los.zw(0.36, 0.66);
            if innen - x - weit < 0.25 {
                weit = innen - x;
            }
            let (s, e) = ((i as f32 + w.los.zw(0.03, 0.07)) * tief, (i as f32 + w.los.zw(0.93, 0.98)) * tief);
            let (l, r) = (x + 0.02, x + weit - 0.02);
            let hoch = w.los.zw(-0.004, 0.012);
            let c = STEIN * w.los.zw(1., 1.34);
            let ring = |d: f32, y: f32| vec![p(l + d, y, s + d), p(l + d, y, e - d), p(r - d, y, e - d), p(r - d, y, s + d)];
            stein(w, 0.6 + 0.28 * i as f32 / reihen as f32, c, &[ring(0., -0.05), ring(0., hoch - 0.018), ring(0.022, hoch)]);
            x += weit;
        }
    }
}
