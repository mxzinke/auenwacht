//! What of a finished house anyone can see from outside: rafters under the tiles and the backs of beams in the wall are only work for the graphics chip.
use super::*;
use std::f32::consts::TAU;

/// How many points each triangle covers, summed over the views from all around, when a point is `punkt` metres wide.
/// Cloth and plants move and glass is looked through: they hide nothing and always count as seen.
pub fn gesehen(netze: &[Netz], punkt: f32) -> Vec<Vec<u32>> {
    let mut aus: Vec<Vec<u32>> = netze.iter().map(|n| vec![0; n.index.len() / 3]).collect();
    let fest = |n: &Netz| !matches!(n.stoff, Glas | Tuch | Pflanze);
    netze.iter().zip(&mut aus).filter(|(n, _)| !fest(n)).for_each(|(_, a)| a.fill(u32::MAX));
    let ecken = || netze.iter().filter(|n| fest(n)).flat_map(|n| &n.ort);
    let (mut von, mut bis) = ([f32::MAX; 3], [f32::MIN; 3]);
    for p in ecken() {
        for k in 0..3 {
            (von[k], bis[k]) = (von[k].min(p[k]), bis[k].max(p[k]));
        }
    }
    if von[0] > bis[0] {
        return aus;
    }
    let mitte = V((von[0] + bis[0]) / 2., (von[1] + bis[1]) / 2., (von[2] + bis[2]) / 2.);
    let radius = (V(bis[0], bis[1], bis[2]) - mitte).lang();
    let breit = (2. * radius / punkt).ceil() as usize + 3;
    let mut bild = vec![(f32::MIN, u32::MAX); breit * breit];
    // Low, as one looks along a street, up to nearly straight down.
    for (hoch, n) in [(0.12f32, 10), (0.42, 12), (0.72, 12), (1.05, 8), (1.45, 3)] {
        for j in 0..n {
            let (s, c) = ((j as f32 + hoch) * TAU / n as f32).sin_cos();
            let vor = V(s * hoch.cos(), hoch.sin(), c * hoch.cos());
            let quer = V(c, 0., -s);
            let auf = vor.kreuz(quer);
            bild.fill((f32::MIN, u32::MAX));
            let mut nr = 0;
            for n in netze.iter() {
                if !fest(n) {
                    nr += n.index.len() as u32 / 3;
                    continue;
                }
                for d in n.index.as_chunks::<3>().0 {
                    let p = d.map(|i| {
                        let q = V(n.ort[i as usize][0], n.ort[i as usize][1], n.ort[i as usize][2]) - mitte;
                        [(q.punkt(quer) + radius) / punkt + s.abs(), (q.punkt(auf) + radius) / punkt + c.abs(), q.punkt(vor)]
                    });
                    let diese = nr;
                    nr += 1;
                    let flaeche = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[1][1] - p[0][1]) * (p[2][0] - p[0][0]);
                    // Seen from behind it is not drawn.
                    if flaeche <= 1e-6 {
                        continue;
                    }
                    let (oben, unten) = (p[0][1].min(p[1][1]).min(p[2][1]).ceil() as usize, p[0][1].max(p[1][1]).max(p[2][1]) as usize);
                    // The depth lies in a plane over the picture.
                    let kante = |i: usize| [p[i][0] - p[0][0], p[i][1] - p[0][1], p[i][2] - p[0][2]];
                    let (e, f) = (kante(1), kante(2));
                    let (tx, ty) = ((e[2] * f[1] - f[2] * e[1]) / flaeche, (f[2] * e[0] - e[2] * f[0]) / flaeche);
                    for y in oben..=unten {
                        let q = y as f32;
                        let (mut links, mut rechts) = (f32::MAX, f32::MIN);
                        for (a, b) in [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])] {
                            if (a[1] <= q) != (b[1] <= q) {
                                let x = a[0] + (b[0] - a[0]) * (q - a[1]) / (b[1] - a[1]);
                                (links, rechts) = (links.min(x), rechts.max(x));
                            }
                        }
                        if links > rechts {
                            continue;
                        }
                        let (von, bis) = (links.ceil() as usize, (rechts + 1.) as usize);
                        let mut tief = p[0][2] + (von as f32 - p[0][0]) * tx + (q - p[0][1]) * ty;
                        for b in bild[y * breit..][..breit].get_mut(von..bis).unwrap_or_default() {
                            if tief > b.0 {
                                *b = (tief, diese);
                            }
                            tief += tx;
                        }
                    }
                }
            }
            let mut zahl = vec![0u32; nr as usize];
            bild.iter().filter(|b| b.1 != u32::MAX).for_each(|b| zahl[b.1 as usize] += 1);
            let mut ab = 0;
            for a in &mut aus {
                a.iter_mut().zip(&zahl[ab..]).for_each(|(a, z)| *a = a.saturating_add(*z));
                ab += a.len();
            }
        }
    }
    aus
}
