use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Dachdecker {
    pub leiter_fuss: [f32; 3],
    pub leiter_kopf: [f32; 3],
    pub plaetze: Vec<Dachplatz>,
    pub von: f32,
    pub bis: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dachplatz {
    pub ort: [f32; 3],
    /// Azimuth towards the ridge and pitch above horizontal, both in radians.
    pub blick: f32,
    pub neigung: f32,
}

const HOLM: f32 = 0.038;
const VERSATZ: f32 = 0.262;
const SPROSSE: f32 = 0.30;

/// Local +Y points up the ladder. Its foot is the origin.
pub fn leiter(laenge: f32) -> Bau {
    let l = if laenge.is_finite() { laenge.clamp(0.3, 100.) } else { 0.3 };
    modell([0.60, 2. * HOLM], Los(0), |w, _| {
        for r in [-1., 1.] {
            w.brett(1., HOLZ, X * (VERSATZ * r), X * (VERSATZ * r) + Y * l, 2. * HOLM);
        }
        let n = ((l - 0.09) / SPROSSE).floor() as i32;
        for i in 1..=n {
            let m = Y * (i as f32 * SPROSSE);
            if w.nah {
                w.rund(1., Balken, EICHE, m - X * 0.297, m + X * 0.297, 0.026);
            } else {
                for r in [-1., 1.] {
                    w.tafel(1., Balken, EICHE, m, X * 0.238, Y * (0.029 * r));
                }
            }
        }
    })
}

// Only the principal roof has been built here. Each top quad has a shared diagonal.
pub fn plane(w: &Werk, bau: &mut Bau, aussen: V, first: f32, dach: &dach::Dach) {
    if !w.nah {
        return;
    }
    // The gable towards the street lies at +z then.
    bau.form = Some(schmuck::Form::neu(dach, if aussen.2 == 0. { X } else { -Z }, w.netze.iter().any(|n| n.stoff == Stroh)));
    // Use the braced end bay opposite any annex or dormer.
    let quer = if aussen.2 < 0. { X } else { Y.kreuz(aussen) };
    let achse = first * 0.5 - 0.85;
    let blick = (-aussen.0).atan2(-aussen.2);
    // Keep the first course clear for the ladder rails.
    let bis = dach::ENDE;
    let von = w.netze.iter().filter(|n| matches!(n.stoff, Ziegel | Schindel | Stroh)).flat_map(|n| &n.folge).copied().filter(|&f| f > dach::BEGINN).fold(bis, f32::min);
    let winkel = 72_f32.to_radians();
    let normal = aussen * winkel.sin() + Y * winkel.cos();
    let mut anschlag = 0_f32;
    let mut traufe = 0.;
    let mut ziele = [(f32::INFINITY, X); 4];
    for n in w.netze.iter().filter(|n| matches!(n.stoff, Ziegel | Schindel | Stroh)) {
        for d in n.index.as_chunks::<3>().0 {
            let i = d[0] as usize;
            let f = n.folge[i];
            let v = |[x, y, z]: [f32; 3]| V(x, y, z);
            let richtung = v(n.normale[i]);
            if !(dach::BEGINN..bis).contains(&f) || richtung.1 < 0.4 || richtung.punkt(aussen) < 0.03 {
                continue;
            }
            let p = v(n.ort[i]);
            // Check the eave across the full width of the ladder.
            let ecken = d.map(|i| v(n.ort[i as usize]));
            let seite = ecken.map(|q| q.punkt(quer) - achse);
            if seite.iter().any(|x| *x > -VERSATZ - HOLM) && seite.iter().any(|x| *x < VERSATZ + HOLM) {
                for q in ecken {
                    let rand = if n.stoff == Stroh { q + aussen * 0.027 } else { q };
                    if rand.punkt(normal) > anschlag {
                        anschlag = rand.punkt(normal);
                        traufe = q.1;
                    }
                }
            }
            let q = v(n.ort[d[2] as usize]);
            // Neither the raked lips of the tiles nor the wide boards behind them are a place to kneel.
            let lippe = (q - p).punkt(quer).abs() > 0.9 || (richtung.1 - dach.neigung(p.punkt(aussen)).cos()).abs() > 0.2;
            // Of a strand of thatch only its long back, not the cut below it.
            let zipfel = n.stoff == Stroh && (d[2] != d[0] + 2 || (q - p).punkt(aussen) < 0.1);
            if lippe || zipfel || q.1 > p.1 - 0.035 {
                continue;
            }
            // The upper half of a strand of thatch lies under the course above it.
            let m = p + (q - p) * if n.stoff == Stroh { 0.92 } else { 0.5 };
            if f < von {
                continue;
            }
            // Each station must already be tiled at the start of its quarter.
            let zeit = (f - von) / (bis - von);
            let j = (zeit * 4. - 0.0001).ceil() as usize;
            if let Some((bestes, platz)) = ziele.get_mut(j) {
                let t = j as f32 * 0.25;
                // Stay clear of the dormers near the middle.
                let soll = achse * (1. - 0.55 * t);
                let abstand = (m.punkt(quer) - soll).abs() + (t - zeit) * first;
                if abstand < *bestes {
                    *bestes = abstand;
                    *platz = m;
                }
            }
        }
    }
    if anschlag == 0. || ziele.iter().any(|(abstand, _)| !abstand.is_finite()) {
        return;
    }
    let fuss = quer * achse + aussen * ((anschlag + HOLM + 0.04) / winkel.sin());
    let kopf = fuss + (Y - aussen * (winkel.cos() / winkel.sin())) * (traufe + 0.6);
    let plaetze = ziele.map(|(_, m)| Dachplatz { ort: m.ort(), blick, neigung: dach.neigung(m.punkt(aussen)) }).into();
    bau.dachdecker = Some(Dachdecker { leiter_fuss: fuss.ort(), leiter_kopf: kopf.ort(), plaetze, von, bis });
}

#[cfg(test)]
mod tests {
    use super::*;
    fn punkt([x, y, z]: [f32; 3]) -> V {
        V(x, y, z)
    }

    // Vertical ray over the finished mesh, including dormers and chimneys.
    fn oberflaeche(netz: &[Netz], p: V) -> (f32, Stoff, f32) {
        let mut oben = (f32::NEG_INFINITY, Erde, 0.);
        for n in netz {
            for e in n.index.as_chunks::<3>().0 {
                let [a, b, c] = e.map(|i| punkt(n.ort[i as usize]));
                let norm = (b - a).kreuz(c - a);
                if norm.1 < 1e-7 {
                    continue;
                }
                let u = (p - a).kreuz(c - a).1 / norm.1;
                let v = (b - a).kreuz(p - a).1 / norm.1;
                if u >= -0.0001 && v >= -0.0001 && u + v <= 1.0001 {
                    let h = a.1 + u * (b.1 - a.1) + v * (c.1 - a.1);
                    if h > oben.0 {
                        oben = (h, n.stoff, n.folge[e[0] as usize]);
                    }
                }
            }
        }
        oben
    }

    #[test]
    fn jedes_dach_hat_seinen_decker() {
        for saat in 0..160 {
            assert!(baue(Wohnhaus, saat).dachdecker.is_some(), "{saat}");
        }
    }
    #[test]
    fn leiter_und_knieplaetze() {
        for art in Art::ALLE {
            for saat in 0..24 {
                let bau = baue(art, saat);
                assert_eq!(
                    bau.dachdecker.is_some(),
                    matches!(art, Wohnhaus | Gaestehaus | Gaestekammer | Forsthuette | Uferhaus | Taverne | Handwerkerhaus | Bauernhof | Berghuette),
                    "{art:?} {saat}"
                );
                let Some(d) = bau.dachdecker else { continue };
                let fuss = punkt(d.leiter_fuss);
                let kopf = punkt(d.leiter_kopf);
                let hoch = (kopf - fuss).eins();
                let quer = Y.kreuz(hoch).eins();
                let aussen = hoch.kreuz(quer);
                assert!(fuss.1.abs() < 0.0001 && (hoch.1.asin().to_degrees() - 72.).abs() < 0.01);
                assert!((3..=4).contains(&d.plaetze.len()) && (punkt(d.plaetze[0].ort) - kopf).lang() < 1.0, "{art:?} {saat} {:?} {kopf:?}", d.plaetze[0].ort);
                assert!(d.von >= 0.72 && d.von < d.bis && d.bis < 0.918);
                for (lod, fehler) in [(&bau.nah, 0.02), (&bau.fern, 0.07)] {
                    // The entire ladder fits in this oriented box.
                    for n in lod {
                        for e in n.index.as_chunks::<3>().0 {
                            let p = e.map(|i| punkt(n.ort[i as usize]) - fuss);
                            if n.stoff == Glas && p.iter().any(|q| (*q + fuss).punkt(aussen - Y * aussen.1) > 0.) {
                                assert!(p.iter().all(|q| q.punkt(quer) > 0.30) || p.iter().all(|q| q.punkt(quer) < -0.30), "{art:?} {saat} Fenster");
                            }
                            assert!(
                                p.iter().all(|q| q.punkt(aussen) < -HOLM)
                                    || p.iter().all(|q| q.punkt(quer) > 0.30)
                                    || p.iter().all(|q| q.punkt(quer) < -0.30)
                                    || p.iter().all(|q| q.punkt(hoch) > (kopf - fuss).lang()),
                                "{art:?} {saat} {:?} {:?} {fuss:?} {kopf:?}",
                                n.stoff,
                                p.map(|q| q + fuss)
                            );
                        }
                    }
                    let mut y = 0.;
                    for (i, platz) in d.plaetze.iter().enumerate() {
                        let p = punkt(platz.ort);
                        let (h, s, f) = oberflaeche(lod, p);
                        let zeit = d.von + (d.bis - d.von) * i as f32 / d.plaetze.len() as f32;
                        assert!(
                            (p.1 - h).abs() < fehler && matches!(s, Ziegel | Schindel | Stroh | Pflanze | Tuch) && f <= zeit + 0.0001,
                            "{art:?} {saat} {i} {p:?} {h} {s:?} {f} {zeit}"
                        );
                        assert!(p.1 > y && (0.2..1.).contains(&platz.neigung) && kreis(platz.blick).punkt(hoch) > 0.30);
                        y = p.1;
                    }
                }
            }
        }
    }

    #[test]
    fn sprossenabstand() {
        for l in [3.71, 4.28, 7.36] {
            let b = leiter(l);
            assert!((b.hoehe - l).abs() < 1e-5);
            for lod in [b.nah, b.fern] {
                let mut mitte: Vec<f32> = lod[0].ort.iter().filter_map(|&[x, y, _]| ((0.23..0.299).contains(&x.abs())).then_some(y)).collect();
                mitte.sort_by(f32::total_cmp);
                let reihen = mitte.chunk_by(|a, b| b - a < 0.1).map(|p| (p[0] + p[p.len() - 1]) * 0.5);
                let mut vorher = 0.;
                for y in reihen {
                    assert!((y - vorher - 0.30).abs() < 1e-5);
                    vorher = y;
                }
                assert!(l - vorher < 0.4);
            }
        }
    }
}
