// Sweep snow over the open edges of the finished roof, following every sag.
use super::*;

/// What falls more than this across its edge is an eaves, the rest a verge. The flattest eaves fall by 0.16.
const TRAUFE: f32 = -0.1;

struct Kante {
    a: V,
    b: V,
    normal: V,
}

fn kanten(netze: &[Netz]) -> Vec<Kante> {
    let v = |[x, y, z]: [f32; 3]| V(x, y, z);
    let mut alle = vec![];
    let mut decken: Vec<[V; 3]> = vec![];
    for n in netze.iter().filter(|n| matches!(n.stoff, Ziegel | Schindel | Stroh)) {
        for d in n.index.as_chunks::<3>().0 {
            let i = d[0] as usize;
            let [a, b, c] = d.map(|i| v(n.ort[i as usize]));
            // From the corners, not from the shading: beside a close neighbour the verge is pushed together and its normals lean.
            let normal = (b - a).kreuz(c - a).eins();
            // Finished parts of a building that still grows keep their order in small, see `kirche`.
            let folge = if n.folge[i] <= FERTIG { n.folge[i] / FERTIG } else { n.folge[i] };
            // Up to nearly level: the lowest course of a flat roof is the one with the eaves.
            // The cap over the ridge gets no roll, but it covers the topmost edges.
            let haube = (folge - 0.918).abs() < 1e-4;
            if !(0.28..0.995).contains(&normal.1) || !(haube || (0.7199..=0.9101).contains(&folge)) || n.ort[i][1] < 1.65 {
                continue;
            }
            decken.push([a, b, c]);
            if haube {
                continue;
            }
            for (a, b) in [(a, b), (b, c), (c, a)] {
                if (b - a).lang() > 0.19 {
                    alle.push(Kante { a, b, normal });
                }
            }
        }
    }
    // Where a roof ends at a wall there is lead, and nothing hangs over.
    let blei: Vec<[V; 2]> = (netze.iter())
        .flat_map(|n| n.index.as_chunks::<3>().0.iter().filter(|d| n.folge[d[0] as usize] == ecke::BLEIZEIT).map(|d| d.map(|i| v(n.ort[i as usize]))))
        .flat_map(|[a, b, c]| [[a, b], [b, c], [c, a]])
        .collect();
    let am_blei = |m: V| {
        blei.iter().any(|&[a, b]| {
            let d = b - a;
            (a + d * ((m - a).punkt(d) / d.punkt(d).max(1e-6)).clamp(0., 1.) - m).lang() < 0.25
        })
    };
    // The back end of a dormer sticks in the big roof: just outside of it there is roof again, as high or higher.
    let steckt = |q: V| {
        decken.iter().any(|&[a, b, c]| {
            let s = |u: V, v: V| (v.0 - u.0) * (q.2 - u.2) - (v.2 - u.2) * (q.0 - u.0);
            let (r, s, t) = (s(b, c), s(c, a), s(a, b));
            let ganz = r + s + t;
            ganz.abs() > 1e-3 && [r, s, t].iter().all(|x| x / ganz >= 0.) && (-0.2..2.5).contains(&((a.1 * r + b.1 * s + c.1 * t) / ganz - q.1))
        })
    };
    // Adjacent rows can overlap by a few centimetres. Their edges run in opposite directions,
    // like the two long sides of one narrow strip, but there the other one lies further in.
    let mut offen = vec![];
    for k in &alle {
        let aus = (k.b - k.a).eins().kreuz(k.normal);
        if aus.1 > 0.15 || alle.iter().any(|q| (q.a - k.b).lang() < 0.15 && (q.b - k.a).lang() < 0.15 && (q.a - k.b).punkt(aus) > -0.08) || steckt((k.a + k.b) * 0.5 + aus * 0.1) {
            continue;
        }
        if am_blei((k.a + k.b) * 0.5) {
            continue;
        }
        offen.push(Kante { ..*k });
    }
    // Up the verge each course begins lower than the one above it ends: the snow on it lies in one piece.
    let steigt = |k: &Kante| (k.b - k.a).eins().kreuz(k.normal).1 > TRAUFE;
    for i in 0..offen.len() {
        let k = &offen[i];
        let gleich = |q: &Kante| steigt(q) && (q.b - q.a).eins().punkt((k.b - k.a).eins()) > 0.9 && (q.a - k.b).lang() < 0.25;
        if let Some(j) = (0..offen.len()).find(|&j| j != i && steigt(k) && gleich(&offen[j])) {
            let m = (offen[i].b + offen[j].a) * 0.5;
            (offen[i].b, offen[j].a) = (m, m);
        }
    }
    offen
}

/// An icicle at `p`; it goes with the snow at `fuss`. Thick at the top, it draws out into a needle.
fn zapfen(w: &mut Werk, halt: &mut Vec<(V, f32)>, p: V, fuss: V, blick: f32, eis: V) {
    let tiefe = w.los.zw(0.13, 0.46);
    let dick = tiefe * 0.09 + 0.014;
    let schief = V(w.los.zw(-0.03, 0.03), 0., w.los.zw(-0.03, 0.03));
    for i in 0..4 {
        let [v, u] = [i, i + 1].map(|i| werk::kreis(std::f32::consts::TAU * i as f32 / 4.));
        let (mitte, spitze) = (p + (schief - Y) * (tiefe * 0.4), p + (schief - Y) * tiefe);
        let k = dick * 0.45;
        w.gebogen(1., Putz, eis, &[p + u * dick, p + v * dick, mitte + v * k, mitte + u * k], &[u, v, v, u], 0.);
        w.gebogen(1., Putz, eis, &[mitte + u * k, mitte + v * k, spitze], &[u, v, (u + v).eins()], 0.);
        halt.extend([(fuss, blick); 7]);
    }
}
/// From afar a round roof has eight or twelve corners, near it is round: along the straight edges its tiles would stick
/// out through the snow, and at the corners the snow would gape. The middle and radius of the eaves this edge is cut from.
fn rund(k: &Kante, alle: &[Kante]) -> Option<(V, f32)> {
    let flach = |k: &Kante| (k.a.1 - k.b.1).abs() < 0.01;
    let d = k.b - k.a;
    let aus = d.eins().kreuz(k.normal);
    let quer = V(aus.0, 0., aus.2).eins();
    alle.iter().filter(|q| flach(k) && flach(q) && (q.a.1 - k.a.1).abs() < 0.01).find_map(|q| {
        let anders = if (q.a - k.b).lang() < 0.02 {
            q.b
        } else if (q.b - k.a).lang() < 0.02 {
            q.a
        } else {
            return None;
        };
        let e = q.b - q.a;
        let dreh = d.eins().punkt(e.eins()).clamp(-1., 1.).acos();
        if (e.lang() - d.lang()).abs() > 0.03 * d.lang() || !(0.1..0.9).contains(&dreh) {
            return None;
        }
        let r = d.lang() * 0.5 / (dreh * 0.5).sin();
        let m = (k.a + k.b) * 0.5 - quer * (r * (dreh * 0.5).cos());
        ((anders - m).lang() - r).abs().lt(&(0.02 * r)).then_some((m, r))
    })
}

pub fn saum(netze: &[Netz]) -> Option<Netz> {
    let mut w = Werk { netze: vec![], nah: false, los: Los(361), ursprung: X * 0., achse: X, blaetter: vec![], loecher: vec![], steht: vec![] };
    let weiss = V(2.16, 2.30, 2.46);
    let eis = V(1.34, 2.09, 2.73);
    // Where each corner goes when the snow there has melted: under the tiles. And which way that side of the roof looks.
    let mut halt: Vec<(V, f32)> = vec![];
    let alle = kanten(netze);
    for k in &alle {
        let Some((m, r)) = rund(k, &alle) else { continue };
        // One even roll all the way round. Every corner of it hangs on its angle alone, so the pieces of all edges join.
        let aus = (k.b - k.a).eins().kreuz(k.normal);
        let mitte = ((k.a + k.b) * 0.5 - m).eins();
        // Along the slope and out of it, each as a share outwards and one upwards.
        let (fall, hoch) = ((aus.punkt(mitte), aus.1), (k.normal.punkt(mitte), k.normal.1));
        let winkel = |p: V| (p.2 - m.2).atan2(p.0 - m.0);
        let von = winkel(k.a);
        let weit = (winkel(k.b) - von + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        let anzahl = (weit.abs() * r / 0.2).ceil().max(3.) as i32;
        const ROLLE: [(f32, f32); 7] = [(-0.3, -0.05), (-0.17, 0.05), (-0.04, 0.092), (0.06, 0.09), (0.118, 0.055), (0.125, 0.), (0.07, -0.035)];
        // A small roof carries a small roll, else it looks like a tyre.
        let voll = (0.6 + 0.16 * r).min(1.);
        // Which way the roll looks at each of these corners.
        let nach = |j: usize| {
            let (a, b) = (ROLLE[j.saturating_sub(1)], ROLLE[(j + 1).min(6)]);
            (-(b.1 - a.1), b.0 - a.0)
        };
        let punkt = |i: i32| {
            let w = von + weit * i as f32 / anzahl as f32;
            let d = V(w.cos(), 0., w.sin());
            let dick = 1. + 0.16 * (3. * w).sin() + 0.12 * (7. * w + m.0).sin();
            // Up the slope it ends in bays and tongues.
            let zunge = 1. + 0.3 * (5. * w + m.2).sin() + 0.24 * (11. * w).sin();
            let richtung = |x: f32, y: f32| d * (fall.0 * x + hoch.0 * y) + Y * (fall.1 * x + hoch.1 * y);
            let ecken: [(V, V); 7] = std::array::from_fn(|j| {
                let (x, y) = ROLLE[j];
                let (nx, ny) = nach(j);
                (m + d * r + richtung(if j < 2 { x * zunge } else { x } * voll, if j == 0 { y } else { y * dick * voll }), richtung(nx, ny).eins())
            });
            (ecken, richtung(0., 1.))
        };
        for i in 0..anzahl {
            let ((l, n), (r, o)) = (punkt(i), punkt(i + 1));
            let seite = |n: V| n.2.atan2(n.0) / std::f32::consts::TAU + 0.5;
            let (sl, sr) = (seite(n), seite(o));
            for j in 0..6 {
                let c = if j >= 4 { weiss * 0.8 } else { weiss };
                w.gebogen(1., Putz, c, &[l[j].0, l[j + 1].0, r[j + 1].0, r[j].0], &[l[j].1, l[j + 1].1, r[j + 1].1, r[j].1], 0.);
                halt.extend([(l[0].0, sl), (l[0].0, sl), (r[0].0, sr), (r[0].0, sr)]);
            }
            if w.los.zw(0., 1.) < 0.2 {
                zapfen(&mut w, &mut halt, (l[5].0 + r[5].0) * 0.5, (l[0].0 + r[0].0) * 0.5, sl, eis);
            }
        }
    }
    for k in alle.iter().filter(|k| rund(k, &alle).is_none()) {
        let &Kante { a, b, normal } = k;
        let blick = normal.2.atan2(normal.0) / std::f32::consts::TAU + 0.5;
        let d = b - a;
        let aus = d.eins().kreuz(normal);
        let anzahl = (d.lang() / 0.45).ceil() as i32;
        // Along the slope and out of it: a cushion with a soft crown that hangs over the edge.
        const KISSEN: [(f32, f32); 6] = [(-0.33, -0.02), (-0.19, 0.07), (-0.05, 0.105), (0.07, 0.075), (0.115, 0.005), (0.06, -0.05)];
        // Up the verge less of it lies on the fat roll of tiles or straw, and nothing of it on the roof inside.
        let traufe = aus.1 < TRAUFE;
        let (voll, lang, hub) = if traufe { (1., 1., 0.) } else { (0.62, 0.6, 0.12) };
        let profil = |i: i32| {
            let p = a + d * (i as f32 / anzahl as f32);
            let welle = |k: V, o: f32| (p.punkt(k) + o).sin();
            let dick = voll * (1. + 0.2 * welle(V(3.47, 2.7, 4.82), 0.) + 0.13 * welle(V(8.1, 6.3, 7.4), 1.));
            // Up the slope it ends in bays and tongues.
            let zunge = lang * (1. + 0.3 * welle(V(3.1, 2.4, 3.7), 2.) + 0.15 * welle(V(6.1, 4.3, 5.3), 0.));
            let ort = |j: usize| {
                let (x, y) = KISSEN[j];
                p + aus * (if j < 2 { x * zunge } else { x * voll }) + normal * (if j == 0 { y } else { y * dick + hub })
            };
            // It looks out of the slope, bent as the cushion is.
            std::array::from_fn::<_, 6, _>(|j| {
                let (a, b) = (KISSEN[j.saturating_sub(1)], KISSEN[(j + 1).min(5)]);
                (ort(j), (normal * (b.0 - a.0) - aus * (b.1 - a.1)).eins())
            })
        };
        for i in 0..anzahl {
            let (l, r) = (profil(i), profil(i + 1));
            for j in 0..5 {
                let c = if j >= 3 { weiss * 0.84 } else { weiss };
                w.gebogen(1., Putz, c, &[l[j].0, l[j + 1].0, r[j + 1].0, r[j].0], &[l[j].1, l[j + 1].1, r[j + 1].1, r[j].1], 0.);
                halt.extend([l[0].0, l[0].0, r[0].0, r[0].0].map(|p| (p, blick)));
            }
            if traufe && w.los.zw(0., 1.) < 0.4 {
                zapfen(&mut w, &mut halt, (l[4].0 + r[4].0) * 0.5, (l[0].0 + r[0].0) * 0.5, blick, eis);
            }
        }
    }
    let mut n = w.netze.pop()?;
    assert_eq!(n.ort.len(), halt.len());
    for (i, (p, blick)) in halt.into_iter().enumerate() {
        (n.uv[i], n.folge[i], n.farbe[i][3]) = ([p.0, p.2], p.1, blick);
    }
    Some(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Eaves and verges are told apart by their fall alone, so no roof may come near the bound.
    #[test]
    fn traufe_und_ortgang_sind_klar_getrennt() {
        for art in Art::ALLE {
            for saat in 0..8 {
                for k in kanten(&baue(art, saat * 7919 + art as u64).fern) {
                    let fall = (k.b - k.a).eins().kreuz(k.normal).1;
                    assert!((fall - TRAUFE).abs() > 0.03, "{art:?} {saat}: {fall}");
                }
            }
        }
    }
    /// The roll lies outside the near tiles all the way round, on every round roof, and closes without a gap.
    #[test]
    fn um_runde_daecher_liegt_ein_ring() {
        for (r, h) in [(0.66, 1.35), (1.1, 2.7), (1.92, 2.), (2.78, 3.), (3.12, 3.2)] {
            let baue = |nah| {
                let mut w = Werk { netze: vec![], nah, los: Los(7), ursprung: X * 0., achse: X, blaetter: vec![], loecher: vec![], steht: vec![] };
                turm::kegel(&mut w, Y * 4., r, h, Ziegel, X);
                w.netze
            };
            let (nah, fern) = (baue(true), baue(false));
            let kanten = kanten(&fern);
            assert!(kanten.len() >= 8 && kanten.iter().all(|k| rund(k, &kanten).is_some_and(|(m, x)| m.0.hypot(m.2) < 0.01 && (x - r).abs() < 0.02)), "{r}");
            let ring = saum(&fern).unwrap();
            // How far each reaches out below the eaves and just above them, by direction.
            let reicht = |n: &Netz, eis: bool| {
                let mut weit = [0f32; 8];
                for (p, _) in n.ort.iter().zip(&n.farbe).filter(|(p, c)| p[1] < 4.05 && (eis || c[0] > 1.5)) {
                    let k = (p[2].atan2(p[0]) / std::f32::consts::TAU * 8. + 8.) as usize % 8;
                    weit[k] = weit[k].max(p[0].hypot(p[2]));
                }
                weit
            };
            let ziegel = nah.iter().find(|n| n.stoff == Ziegel).unwrap();
            let (z, s) = (reicht(ziegel, true), reicht(&ring, false));
            assert!(z.iter().zip(&s).all(|(z, s)| s > z), "{r}: Ziegel {z:?} Schnee {s:?}");
        }
    }
    #[test]
    fn stufen_und_diagonalen_bleiben_frei() {
        let mut w = Werk { netze: vec![], nah: false, los: Los(0), ursprung: X * 0., achse: X, blaetter: vec![], loecher: vec![], steht: vec![] };
        let e = X - Y * 0.65;
        for i in 0..2 {
            let p = Y * (4. + 0.04 * i as f32) + e * i as f32;
            w.flaeche(0.8, Schindel, X, &[p, p + e, p + e - Z * 3., p - Z * 3.]);
        }
        assert_eq!(kanten(&w.netze).len(), 5);
        let saum = saum(&w.netze).unwrap();
        assert!(saum.normale.iter().flatten().all(|n| n.is_finite()));
        assert!(saum.ort.iter().any(|p| p[0] > 2.));
    }
}
