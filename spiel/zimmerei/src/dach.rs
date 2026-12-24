use super::*;

pub const BEGINN: f32 = 0.72;
pub const ENDE: f32 = 0.91;
pub fn zeitpunkt(i: i32, n: i32) -> f32 {
    BEGINN + (ENDE - BEGINN) * (1. - (i + 1) as f32 / n as f32)
}
pub fn dachton(s: Stoff, c: V) -> V {
    if s == Ziegel { V(c.0 * 1.58, c.1 * 1.71, c.2 * 1.46) } else { c }
}
pub fn dach(w: &mut Werk, b: f32, t: f32, h: f32, k: f32, s: Stoff, c: V) {
    let c = dachton(s, c);
    // Dormers bear on the main roof battens.
    let gaube = t < 1.;
    let zeit = |f: f32| if gaube { 0.551 + (f - 0.44) * 0.141 } else { f };
    let mitte = Y * (h + k * b / 2.);
    let tiefe = t / 2. + 0.48;
    let n = (t / 0.82).ceil() as i32;
    w.brett(zeit(0.495), EICHE, mitte - Z * tiefe, mitte + Z * tiefe, 0.18);
    for r in [-1., 1.] {
        // The plate carries the rafter at the post centre line.
        let auflager = 0.136 + k * 0.14 - 0.0815 * (1. + k * k).sqrt();
        let pfette = V(r * (b / 2. - 0.14), h + auflager * 0.5, 0.);
        w.kasten(zeit(0.452), Balken, EICHE, pfette, Z * (t / 2. + 0.201), Y * (auflager / 2.), -X * 0.09);
        let a = mitte + Y * 0.136;
        let e = V(r * (b / 2. + 0.49), h - 0.49 * k + 0.136, 0.);
        for j in 0..=n {
            if !w.nah {
                continue;
            }
            let z = Z * ((t - 0.28) * (j as f32 / n as f32 - 0.5));
            w.brett(zeit(0.497 + j as f32 / n as f32 * 0.028), EICHE, a + z, e + z, 0.163);
        }
        let u = (e - a).eins();
        let v = Z * (-r);
        let normal = u.kreuz(v);
        let fuss = e + normal * 0.08;
        let kopf = a + normal * 0.08;
        w.kasten(zeit(0.527), Brett, EICHE * 1.25, (kopf + fuss) * 0.5, (fuss - kopf) * 0.5, v * tiefe, normal * 0.033);
        if w.nah {
            let n = ((kopf - fuss).lang() / 0.345).round() as i32;
            let schritt = (kopf - fuss) * (1. / n as f32);
            // Omit the underside and ends concealed by the verge boards.
            for i in 0..n {
                let f = zeit(0.529 + i as f32 / n as f32 * 0.01);
                let m = fuss + schritt * (i as f32 + 0.788) + normal * 0.054;
                let quer = v * (tiefe - 0.042);
                w.tafel(f, Balken, EICHE, m + normal * 0.022, u * 0.042, quer);
                for r in [-1., 1.] {
                    w.tafel(f, Balken, EICHE * 0.72, m + u * (0.042 * r), quer, normal * (0.022 * r));
                }
            }
            for z in [-1., 1.] {
                let d = Z * (z * (tiefe - 0.031)) + normal * 0.048;
                w.balken(zeit(0.54), Balken, EICHE * 1.36, a + d, e + d + u * 0.095, 0.245, 0.115);
                let ortgang = d + Z * (z * 0.054) + normal * 0.078;
                w.balken(zeit(0.543), Balken, HOLZ, a + ortgang, e + ortgang + u * 0.123, 0.066, 0.048);
            }
        }
        let start = kopf + normal * 0.098;
        if s == Stroh {
            reet::seite(w, start, fuss - kopf, v * tiefe, k, c);
        } else if w.nah {
            deckung(w, start, fuss - kopf, v * tiefe, s, c);
        } else if b >= 4.5 {
            // Keep the laying order and overlap at distance.
            let anzahl = ((fuss - kopf).lang() / 0.345).round();
            let schritt = (fuss - kopf) * (1. / anzahl);
            for i in 0..anzahl as i32 {
                let f = zeitpunkt(i, anzahl as i32);
                let a = start + schritt * i as f32 - normal * 0.017;
                let b = a + schritt + normal * 0.043;
                let farbe = c * w.los.zw(0.885, 1.09) * if i + 1 == anzahl as i32 { 0.64 } else { 1. };
                let d = v * tiefe;
                w.flaeche(f, s, farbe, &[a - d, b - d, b + d, a + d]);
                w.flaeche(f, s, farbe * 0.58, &[b - d, b - d - normal * 0.042, b + d - normal * 0.042, b + d]);
            }
        } else {
            w.kasten(0.805, s, c, start + (fuss - kopf) * 0.5, (fuss - kopf) * 0.5, v * tiefe, normal * 0.039);
        }
    }
    if s == Stroh {
        return reet::first(w, mitte + Y * (0.136 + 0.459 * (1. + k * k).sqrt()), tiefe, k, c);
    }
    // The skirt laps the top course even at the high ends of the ridge.
    let p = mitte + Y * (0.136 + 0.178 * (1. + k*k).sqrt());
    let n = if w.nah { (tiefe * 4.65).ceil() as i32 } else { 2 };
    let durchhang = (tiefe * 0.029).min(0.146);
    let punkt = |j: i32| {
        let t = 2. * j as f32 / n as f32 - 1.;
        p + Z * ((tiefe + 0.055) * t) + Y * (durchhang*t*t)
    };
    let profil = [V(-0.19,-0.22,0.),V(0.19,-0.22,0.),V(0.19,-0.053,0.),V(0.106,0.043,0.),V(0.,0.078,0.),V(-0.106,0.043,0.),V(-0.19,-0.053,0.)];
    for j in 0..n {
        let a = punkt(j);
        let ende = punkt(j + 1);
        let farbe = c * w.los.zw(1.09, 1.53);
        let saum = if w.nah { Y * 0.031 } else { Y * 0. };
        for i in 0..profil.len() {
            let (p, q) = (profil[i], profil[(i + 1) % profil.len()]);
            w.flaeche(0.918, s, farbe, &[a + q, ende + q + saum, ende + p + saum, a + p]);
            if w.nah && (2..=5).contains(&i) && j+1<n {
                w.flaeche(0.918, s, farbe*0.52, &[ende+q,ende+p,ende+p+saum,ende+q+saum]);
            }
        }
        if j == 0 {
            let mut deckel = profil.map(|v| a + v);
            deckel.reverse();
            w.flaeche(0.918, s, farbe, &deckel);
        }
        if j == n - 1 {
            w.flaeche(0.918, s, farbe, &profil.map(|v| ende + v + saum));
        }
    }
}

// Each tile overlaps the next course. Only the exposed edges need triangles.
pub fn deckung(w: &mut Werk, a: V, fall: V, quer: V, s: Stoff, c: V) {
    let n = (fall.lang() / 0.345).round() as i32;
    let m = (quer.lang() * 2. / 0.307).round() as i32;
    let normal = fall.kreuz(quer).eins();
    let schritt = fall * (1. / n as f32);
    let breite = quer * (2. / m as f32);
    let mut los = w.los;
    let flicken = (los.zw(0.23,0.76)*m as f32,los.zw(0.23,0.76)*n as f32);
    let neu = if s == Ziegel { V(0.85,0.305,0.113) } else if c.2>c.0 { V(0.096,0.178,0.293) } else { V(0.88,0.59,0.309) };
    let phase = los.zw(0.,6.28);
    // Few roofs were ever mended, and the new tiles have weathered since.
    let geflickt = m >= 13 && los.zw(0., 1.) < 0.2;
    let frisch = los.zw(0.25, 0.6);
    for i in 0..n {
        let f = zeitpunkt(i, n);
        let r = a + schritt * i as f32 - quer;
        let reihe = c
            * w.los.zw(0.92, 1.08)
            * if i == n - 1 {
                0.61
            } else if i == n - 2 {
                0.82
            } else {
                1.
            };
        // Dark backing visible in the narrow gaps between the plates.
        let bett = r - normal * 0.0195;
        w.flaeche(f, s, reihe * 0.26, &[bett, bett + schritt, bett + schritt + quer * 2., bett + quer * 2.]);
        for j in 0..m + i % 2 {
            let x = j as f32 - (i % 2) as f32 * 0.5;
            let rand = (0.56 * i as f32 + phase).sin() * 0.044;
            let l = r + breite * (x.max(0.) + if j==0 {rand-0.041} else {0.015});
            let h = r + breite * ((x + 1.).min(m as f32) - if j==m+i%2-1 {rand-0.041} else {0.015});
            let welle = (phase + x*0.62 + i as f32*0.34).sin();
            let unten = schritt * (w.los.zw(1.061, 1.157) + 0.041*welle) + normal * w.los.zw(0.021, 0.041);
            let oben = normal * (-0.017);
            let mut farbe = reihe * w.los.zw(0.754, 1.247);
            if s == Schindel {
                farbe = schiefer(farbe, w.los);
            }
            let dx = x-flicken.0;
            let dy = i as f32-flicken.1;
            if geflickt && dx*dx+dy*dy*1.67 < los.zw(3.1,8.35) {
                farbe = farbe*(1.-frisch) + neu*(frisch*los.zw(0.69,1.06));
            }
            w.platte(f, s, farbe, [l + oben, l + unten, h + unten, h + oben]);
            // Rake the lip so the thickness also reads from directly above.
            let d = normal * (unten.punkt(normal) + 0.026) - schritt * 0.071;
            w.flaeche(f, s, farbe * 0.361, &[l + unten, l + unten - d, h + unten - d, h + unten]);
            if j == 0 {
                w.flaeche(f, s, farbe * 0.85, &[l + oben, l + oben - d, l + unten - d, l + unten]);
            }
            if j == m + i % 2 - 1 {
                w.flaeche(f, s, farbe * 0.85, &[h + unten, h + unten - d, h + oben - d, h + oben]);
            }
        }
    }
}

// Occasional plates of green and purple slate.
pub fn schiefer(c: V, los: Los) -> V {
    if c.2 < c.0 * 1.35 {
        return c;
    }
    // Brightness uses the high bits. Keep the hue independent.
    match (los.0 >> 24) & 31 {
        0 => V(c.0 * 1.016, c.1 * 1.056, c.2 * 0.939),
        1 => V(c.0 * 1.083, c.1 * 0.967, c.2 * 1.005),
        _ => c,
    }
}
