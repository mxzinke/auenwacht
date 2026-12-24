use super::*;
pub const REET: V = V(1.045, 0.665, 0.326);

// The exposed face runs down the slope. Roll both edges back under the bundles.
pub fn seite(w: &mut Werk, a: V, fall: V, quer: V, k: f32, c: V) {
    let u = fall.eins();
    let v = quer.eins();
    let n = u.kreuz(v);
    let oben = a + n * 0.281 - u * (0.459 * k);
    let weg = fall + u * (0.459 * k);
    let anzahl = (weg.lang() / 0.425).round() as i32;
    let schritt = weg * (1. / anzahl as f32);
    let m = if w.nah { (quer.lang() * 2. / 0.431).round() as i32 } else { 1 };
    let d = quer * (2. / m as f32);
    for i in 0..anzahl {
        let f = dach::zeitpunkt(i, anzahl);
        let start = oben + schritt * i as f32 - quer;
        let ende = i == anzahl - 1;
        let nah = w.nah;
        let kante = move |j: i32| {
            let x = j as f32;
            let y = i as f32;
            if nah { 0.037 * (1.9 * x + 2.7 * y).sin() + 0.028 * (0.63 * x - 1.6 * y).cos() } else { 0. }
        };
        let reihe = c * (1. + 0.035 * (i as f32 * 2.7).sin());
        for j in 0..m {
            let punkt = |j: i32| {
                let versatz = if j == 0 || j == m { 0. } else { 0.29 * (1.654 * j as f32 + i as f32 * 2.35).sin() };
                start + d * (j as f32 + versatz)
            };
            let (l, r) = (punkt(j), punkt(j + 1));
            let rand = |p: V, j| p + schritt + u * (kante(j) + 0.064) + n * 0.019;
            let (p, q) = (rand(l, j), rand(r, j + 1));
            let x = j as f32;
            let fleck = ((x * 0.7 + i as f32 * 0.42).sin() + (x * 0.51 - i as f32 * 0.9).cos() - 1.36).max(0.);
            let ton = if w.nah { reihe * w.los.zw(0.925, 1.062) * (1. - 0.5 * fleck) + GRUEN * (0.48 * fleck) } else { reihe };
            w.flaeche(f, Stroh, ton, &[l, p, q, r]);
            if w.nah && fleck > 0.38 {
                let ort = l + (p - l) * 0.566 + (r - l) * 0.51;
                for k in 0..5 {
                    let h = ort + (p - l) * w.los.zw(-0.141, 0.154) + (r - l) * w.los.zw(-0.203, 0.241) + n * (0.003 + k as f32 * 0.0007);
                    let a = (p - l) * w.los.zw(0.06, 0.149);
                    let b = (r - l) * w.los.zw(0.047, 0.137);
                    let ton = V(0.328, 0.337, 0.087) * w.los.zw(0.71, 1.24);
                    w.flaeche(f, Pflanze, ton, &[h - a, h - b - a * 0.31, h + a - b * 0.36, h + a * 0.738 + b * 0.72, h + b]);
                }
            }
            if ende {
                let mut a = p;
                let mut b = q;
                for (vor, tief, hell) in [(0.052, 0.054, 0.93), (0.06, 0.171, 0.77), (0.014, 0.291, 0.57), (-0.044, 0.334, 0.38), (-0.157, 0.333, 0.33)] {
                    let s = p + u * vor - n * tief;
                    let t = q + u * vor - n * tief;
                    w.flaeche(f, Stroh, ton * hell, &[a, s, t, b]);
                    if nah {
                        for (rand, dreieck) in [(j == 0, [p - n * 0.178, s, a]), (j == m - 1, [q - n * 0.178, b, t])] {
                            if rand {
                                w.flaeche(f, Stroh, ton * 0.668, &dreieck);
                            }
                        }
                    }
                    (a, b) = (s, t);
                }
            } else {
                w.flaeche(f, Stroh, ton * 0.64, &[p, p - n * 0.029, q - n * 0.029, q]);
            }
        }
        // The cut face of the uppermost course is visible during construction.
        let ende_oben = start + quer * 2.;
        w.flaeche(f, Stroh, reihe * 0.68, &[start, ende_oben, ende_oben - n * 0.303, start - n * 0.303]);
        for r in [-1., 1.] {
            let mut a = start + quer * (1. + r);
            let mut b = a + schritt + u * (0.064 + kante(if r > 0. { m } else { 0 })) + n * 0.019;
            let o = a;
            let e = b;
            let saum = [(0.083, 0.046, 0.94), (0.131, 0.188, 0.84), (0.092, 0.302, 0.69), (-0.039, 0.333, 0.49)];
            for &(breite, tief, hell) in if w.nah { &saum[..] } else { &saum[1..3] } {
                let p = o + v * (r * breite) - n * tief;
                let q = e + v * (r * breite) - n * tief;
                let mut band = [a, b, q, p];
                if r < 0. {
                    band.reverse();
                }
                w.flaeche(f, Stroh, reihe * hell, &band);
                if ende && nah {
                    let mut ecke = [e - n * 0.178, b, q];
                    if r > 0. {
                        ecke.reverse();
                    }
                    w.flaeche(f, Stroh, reihe * hell, &ecke);
                }
                (a, b) = (p, q);
            }
        }
    }
}

pub fn first(w: &mut Werk, mitte: V, t: f32, k: f32, c: V) {
    let anzahl = if w.nah { (t * 3.2).round() as i32 } else { 1 };
    let profil = [(-0.39, -0.39 * k), (-0.37, 0.057 - 0.31 * k), (-0.179, 0.117), (0., 0.153), (0.179, 0.117), (0.37, 0.057 - 0.31 * k), (0.39, -0.39 * k), (0., -0.126)];
    for j in 0..anzahl {
        let p = mitte + Z * ((2. * j as f32 / anzahl as f32 - 1.) * (t + 0.116));
        let q = p + Z * (2. * (t + 0.116) / anzahl as f32);
        for i in 0..profil.len() {
            let (x, y) = profil[i];
            let (u, v) = profil[(i + 1) % profil.len()];
            let a = V(x, y, 0.);
            let b = V(u, v, 0.);
            w.flaeche(0.918, Stroh, c * (0.638 + 0.059 * (j as f32 * 3.7).sin()), &[p + a, q + a, q + b, p + b]);
        }
        if j == 0 || j == anzahl - 1 {
            for r in [-1., 1.] {
                if (r < 0. && j != 0) || (r > 0. && j != anzahl - 1) {
                    continue;
                }
                let pos = if r < 0. { p } else { q };
                let deckel = profil.map(|(x, y)| pos + V(x, y, 0.));
                for rand in deckel[..7].windows(2) {
                    let mut ecken = [deckel[7], rand[0], rand[1]];
                    if r > 0. {
                        ecken.reverse();
                    }
                    w.flaeche(0.918, Stroh, c * 0.65, &ecken);
                }
            }
        }
        if w.nah {
            for r in [-1., 1.] {
                let m = (p + q) * 0.5;
                w.brett(0.921, EICHE, m + V(-r * 0.179, 0.264, 0.), m + V(r * 0.524, -k * 0.539, 0.), 0.058);
            }
        }
    }
}
