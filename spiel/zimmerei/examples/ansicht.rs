//! Paints shapes without Godot, to judge their outline: cargo run --example ansicht -- fremd [SEED …]. Writes ansicht.png, or one picture for every plan.
//! `ring` instead of `fremd` shows the same castles with wall and gate from the pieces of the game.
//! Flat light, one colour for each cloth and stone. What counts is what stands where.
mod png;
use zimmerei::*;

const SEITE: usize = 420;
/// How bright each material is on average.
fn grund(s: Stoff) -> f32 {
    match s {
        Stoff::Glas => 0.1,
        Stoff::Ziegel | Stoff::Schindel => 0.5,
        Stoff::Stroh => 0.4,
        _ => 0.34,
    }
}
/// `dreh` round the house, `neig` down onto it, `weit` metres across the picture.
fn ansicht(b: &Bau, fern: bool, dreh: f32, neig: f32, weit: f32, hoch: f32) -> Vec<u8> {
    let n = SEITE;
    let mut bild = vec![[0.42f32, 0.5, 0.3]; n * n];
    let mut tiefe = vec![f32::MIN; n * n];
    let ((s, c), (u, o)) = (dreh.sin_cos(), neig.sin_cos());
    let dreht = |p: [f32; 3]| {
        let (x, z) = (p[0] * c - p[2] * s, p[0] * s + p[2] * c);
        [x, p[1] * o - z * u, p[1] * u + z * o]
    };
    let licht = {
        let l = [-0.55f32, 0.75, 0.45];
        let k = l.iter().map(|x| x * x).sum::<f32>().sqrt();
        l.map(|x| x / k)
    };
    let dreht_mit = b.dreht.iter().flat_map(|d| d.netz.iter().map(move |n| (n, d.ort)));
    for (netz, ort) in if fern { &b.fern } else { &b.nah }.iter().map(|n| (n, [0.; 3])).chain(dreht_mit) {
        for d in netz.index.as_chunks::<3>().0 {
            let welt = d.map(|i| [0, 1, 2].map(|k| netz.ort[i as usize][k] + ort[k]));
            let p = welt.map(|p| {
                let q = dreht(p);
                [(q[0] / weit + 0.5) * n as f32, (0.62 - (q[1] - hoch) / weit) * n as f32, q[2]]
            });
            let f = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[2][0] - p[0][0]) * (p[1][1] - p[0][1]);
            // Seen from behind, as Godot leaves it out too.
            if f > -1e-6 {
                continue;
            }
            let g = |k: usize, m: fn(f32, f32) -> f32| p.iter().map(|q| q[k]).reduce(m).unwrap();
            let (x0, x1) = (g(0, f32::min).max(0.) as usize, (g(0, f32::max) + 1.).clamp(0., n as f32) as usize);
            let (y0, y1) = (g(1, f32::min).max(0.) as usize, (g(1, f32::max) + 1.).clamp(0., n as f32) as usize);
            let nn = netz.normale[d[0] as usize];
            let hell = 0.42 + 0.16 * nn[1] + 0.75 * [0, 1, 2].map(|k| nn[k] * licht[k]).iter().sum::<f32>().max(0.);
            let farbe = netz.farbe[d[0] as usize];
            for y in y0..y1 {
                for x in x0..x1 {
                    let q = [x as f32 + 0.5, y as f32 + 0.5];
                    let k = |a: [f32; 3], b: [f32; 3]| ((b[0] - a[0]) * (q[1] - a[1]) - (q[0] - a[0]) * (b[1] - a[1])) / f;
                    let (r, s, t) = (k(p[1], p[2]), k(p[2], p[0]), k(p[0], p[1]));
                    if r < 0. || s < 0. || t < 0. {
                        continue;
                    }
                    let z = r * p[0][2] + s * p[1][2] + t * p[2][2];
                    if z > tiefe[y * n + x] {
                        tiefe[y * n + x] = z;
                        bild[y * n + x] = [0, 1, 2].map(|k| farbe[k] * grund(netz.stoff) * hell);
                    }
                }
            }
        }
    }
    // A dark line where the depth jumps.
    let mut aus = Vec::with_capacity(n * n * 4);
    for y in 0..n {
        for x in 0..n {
            let t = tiefe[y * n + x];
            let sprung = x + 1 < n && y + 1 < n && [tiefe[y * n + x + 1], tiefe[(y + 1) * n + x]].iter().any(|s| (s - t).abs() > 0.5);
            aus.extend(bild[y * n + x].map(|c| (c.clamp(0., 1.).powf(1. / 2.2) * if sprung { 165. } else { 255. }) as u8));
            aus.push(255);
        }
    }
    aus
}
/// Every shape in a column of its own: from the front, from behind and above, and as it looks from afar.
fn bogen(name: &str, bauten: &[Bau], weit: f32) -> std::io::Result<()> {
    let (b, h) = (bauten.len() * SEITE, 3 * SEITE);
    let mut alles = vec![0u8; b * h * 4];
    let blicke = [(false, 0.5, 0.45), (false, 2.6, 0.7), (true, 0.5, 0.45)];
    let bilder: Vec<Vec<u8>> = std::thread::scope(|s| {
        let v: Vec<_> = bauten.iter().flat_map(|b| blicke.map(|(fern, dreh, neig)| s.spawn(move || ansicht(b, fern, dreh, neig, weit, 0.)))).collect();
        v.into_iter().map(|f| f.join().unwrap()).collect()
    });
    for (k, bild) in bilder.iter().enumerate() {
        for y in 0..SEITE {
            let ab = ((k % 3 * SEITE + y) * b + k / 3 * SEITE) * 4;
            alles[ab..ab + SEITE * 4].copy_from_slice(&bild[y * SEITE * 4..(y + 1) * SEITE * 4]);
        }
    }
    for (i, bau) in bauten.iter().enumerate() {
        let ecken = |v: &[Netz]| v.iter().map(|n| n.index.len() / 3).sum::<usize>();
        println!(
            "{name} {i}: nah {} fern {} Dreiecke, {} und {} Netze, {:.1} m hoch, Lichter {}",
            ecken(&bau.nah),
            ecken(&bau.fern),
            bau.nah.len(),
            bau.fern.len(),
            bau.hoehe,
            bau.lichter.len()
        );
    }
    std::fs::write(name, png::png(b, h, &alles))
}
/// The castle with its wall and its gate around it, as the game puts them there.
fn im_ring(b: &Fremdburg) -> Bau {
    let mut bau = b.baue();
    let u = b.plan.umriss();
    let winkel = |i: usize| {
        let (a, b) = (u[i % u.len()], u[(i + 1) % u.len()]);
        (b[0] - a[0]).atan2(b[1] - a[1]) - std::f32::consts::FRAC_PI_2
    };
    for i in (0..u.len()).filter(|i| !b.plan.fels().contains(i)) {
        let (p, q, tor) = (u[i], u[(i + 1) % u.len()], i + 1 == u.len());
        let knick = |j: usize, tor: bool| {
            let d = (winkel(j) - winkel(i) + 3. * std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            (d * if tor { 1. } else { 0.5 }).clamp(-0.95, 0.95).tan()
        };
        let stueck = Wehrbau {
            laenge: (q[0] - p[0]).hypot(q[1] - p[1]),
            gehrung: [knick((i + u.len() - 1) % u.len(), i == 0), knick(i + 1, i + 2 == u.len())],
            fremd: Some(Fremdwehr { gang: b.stufe > 2 && b.plan != Burgplan::Rundling, tuch: b.tuch }),
            ..Wehrbau::neu(if tor { Art::Tor } else { Art::Mauer }, (b.stufe - 1).min(1), b.saat + 3 * i as u64)
        };
        let teil = stueck.baue_dort(Some(b.strich));
        let (s, c) = winkel(i).sin_cos();
        let dreh = |p: [f32; 3]| [p[0] * c + p[2] * s, p[1], p[2] * c - p[0] * s];
        for (ziel, netze) in [(&mut bau.nah, teil.nah), (&mut bau.fern, teil.fern)] {
            for mut n in netze {
                n.normale.iter_mut().for_each(|v| *v = dreh(*v));
                n.ort.iter_mut().for_each(|v| {
                    let d = dreh(*v);
                    *v = [d[0] + (p[0] + q[0]) * 0.5, d[1], d[2] + (p[1] + q[1]) * 0.5];
                });
                ziel.push(n);
            }
        }
    }
    bau
}
fn main() -> std::io::Result<()> {
    let art = std::env::args().nth(1).unwrap_or_default();
    let zahlen: Vec<u64> = std::env::args().skip(2).filter_map(|a| a.parse().ok()).collect();
    match art.as_str() {
        "burg" => bogen("ansicht.png", &(0..5).map(|s| burg_stufe(s, 0)).collect::<Vec<_>>(), 38.),
        "brunnen" => bogen("ansicht.png", &[Zier::Wasserloch, Zier::Brunnen].map(|z| ziere(z, 1)), 6.),
        "haus" => bogen("ansicht.png", &(0..8).map(|s| baue(Art::Wohnhaus, s)).collect::<Vec<_>>(), 17.),
        // Every plan in all its stages, one picture each. The number is the seed.
        "fremd" | "ring" => {
            let ring = art == "ring";
            let saat = zahlen.first().copied().unwrap_or(0);
            let gemuet = [Gemuet::Ruhig, Gemuet::Wehrhaft, Gemuet::Prunk];
            std::thread::scope(|s| {
                let v: Vec<_> = (0u64..)
                    .zip(Burgplan::ALLE)
                    .map(|(i, (name, plan))| {
                        s.spawn(move || {
                            let saat = saat + i;
                            let burg = |stufe| {
                                let b = Fremdburg {
                                    plan,
                                    stufe,
                                    saat,
                                    strich: (saat % 10) as u8,
                                    gemuet: gemuet[saat as usize % 3],
                                    tuch: (saat % 6) as u8,
                                    fahne: 0,
                                    behang: 1,
                                    ohne_ring: ring && stufe > 0,
                                };
                                if b.ohne_ring { im_ring(&b) } else { b.baue() }
                            };
                            bogen(&format!("ansicht-{name}.png"), &[0, 1, 2, 3].map(burg), 38.)
                        })
                    })
                    .collect();
                v.into_iter().try_for_each(|f| f.join().unwrap())
            })
        }
        // Two houses in each of the ten landscapes.
        "dorf" => {
            let reihe = |ab: u8| (ab..ab + 5).flat_map(|s| [baue_dort(Art::Wohnhaus, s as u64, s), baue_dort(Art::Wohnhaus, s as u64 + 3, s)]).collect::<Vec<_>>();
            std::thread::scope(|s| {
                let v = [(0, "ansicht-dorf0.png"), (5, "ansicht-dorf1.png")].map(|(ab, name)| s.spawn(move || bogen(name, &reihe(ab), 17.)));
                v.into_iter().try_for_each(|f| f.join().unwrap())
            })
        }
        _ => bogen("ansicht.png", &zahlen.iter().map(|&s| baue(Art::Wohnhaus, s)).collect::<Vec<_>>(), 17.),
    }
}
