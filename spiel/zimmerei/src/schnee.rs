// Sweep snow over the open edges of the finished roof, following every sag.
use super::*;

struct Kante {
    a: V,
    b: V,
    normal: V,
}

fn kanten(netze: &[Netz]) -> Vec<Kante> {
    let v = |[x, y, z]: [f32; 3]| V(x, y, z);
    let mut alle = vec![];
    for n in netze.iter().filter(|n| matches!(n.stoff, Ziegel | Schindel | Stroh)) {
        for d in n.index.as_chunks::<3>().0 {
            let i = d[0] as usize;
            let normal = v(n.normale[i]);
            // Finished parts of a building that still grows keep their order in small, see `kirche`.
            let folge = if n.folge[i] <= FERTIG { n.folge[i] / FERTIG } else { n.folge[i] };
            if !(0.28..0.98).contains(&normal.1) || !(0.7199..=0.9101).contains(&folge) || n.ort[i][1] < 1.65 {
                continue;
            }
            let [a, b, c] = d.map(|i| v(n.ort[i as usize]));
            for (a, b) in [(a, b), (b, c), (c, a)] {
                if (b - a).lang() > 0.19 {
                    alle.push(Kante { a, b, normal });
                }
            }
        }
    }
    // Adjacent rows can overlap by a few centimetres. Their edges run in opposite directions.
    let mut offen = vec![];
    for k in &alle {
        let aus = (k.b - k.a).eins().kreuz(k.normal);
        if aus.1 > 0.15 || alle.iter().any(|q| (q.a - k.b).lang() < 0.15 && (q.b - k.a).lang() < 0.15) {
            continue;
        }
        offen.push(Kante { ..*k });
    }
    offen
}

pub fn saum(netze: &[Netz]) -> Option<Netz> {
    let mut w = Werk { netze: vec![], nah: false, los: Los(361), ursprung: X * 0., achse: X, blaetter: vec![], loecher: vec![], steht: vec![] };
    let weiss = V(2.16, 2.30, 2.46);
    let eis = V(1.34, 2.09, 2.73);
    // Where each corner goes when the snow there has melted: under the tiles. And which way that side of the roof looks.
    let mut halt: Vec<(V, f32)> = vec![];
    for Kante { a, b, normal } in kanten(netze) {
        let blick = normal.2.atan2(normal.0) / std::f32::consts::TAU + 0.5;
        let d = b - a;
        let aus = d.eins().kreuz(normal);
        let anzahl = (d.lang() / 0.39).ceil() as i32;
        let profil = |i: i32| {
            let p = a + d * (i as f32 / anzahl as f32);
            let f = (p.0 * 3.47 + p.1 * 2.7 + p.2 * 4.82).sin();
            let lippe = p + aus * (0.105 + f * 0.026);
            [p - aus * 0.31 - normal * 0.016, p - aus * 0.12 + normal * (0.092 + 0.026 * f), lippe + normal * 0.067, lippe + Y * (-0.047 + 0.038 * f)]
        };
        for i in 0..anzahl {
            let (l, r) = (profil(i), profil(i + 1));
            for j in 0..3 {
                w.flaeche(1., Putz, if j == 2 { weiss * 0.72 } else { weiss }, &[l[j], l[j + 1], r[j + 1], r[j]]);
                halt.extend([l[0], l[0], r[0], r[0]].map(|p| (p, blick)));
            }
            if aus.1 < -0.21 && w.los.zw(0., 1.) < 0.36 {
                let p = (l[3] + r[3]) * 0.5;
                let tiefe = w.los.zw(0.13, 0.46);
                let spitze = p - Y * tiefe;
                let radius = tiefe * 0.11 + 0.012;
                for (u, v) in [(X, Z), (Z, -X), (-X, -Z), (-Z, X)] {
                    w.flaeche(1., Putz, eis, &[p + u * radius, p + v * radius, spitze]);
                    halt.extend([((l[0] + r[0]) * 0.5, blick); 3]);
                }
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
