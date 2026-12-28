//! Fresh valleys: `taeler hash 0 30` prints what each is made of as a number, to see whether anything has moved.
//! `taeler mass 5000 40` measures forty of each kind and says how often one had to be thrown again and why, `taeler alt` the three made by hand.
//! `taeler bild 5000 OUT.ppm` draws a map.
use regeln::*;
use std::hash::{DefaultHasher, Hash, Hasher};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let zahl = |i: usize, sonst: u64| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(sonst);
    let (von, bis) = (zahl(1, 0), zahl(2, 30));
    if a.first().is_some_and(|s| s == "hash") {
        for saat in von..bis {
            let t = std::time::Instant::now();
            let w = Welt::neu(saat);
            let ms = t.elapsed().as_millis();
            let mut h = DefaultHasher::new();
            w.land.hoehe.iter().for_each(|x| x.to_bits().hash(&mut h));
            (&w.land.fels, &w.land.bach).hash(&mut h);
            w.land.eis.iter().chain(&w.land.pfad).for_each(|x| x.to_bits().hash(&mut h));
            w.land.baeume.iter().for_each(|b| (b.ort.map(f32::to_bits), b.form, b.wuchs.to_bits()).hash(&mut h));
            w.land.gebiete.iter().for_each(|g| (&g.name, g.preis, g.lager.map(|l| l.map(f32::to_bits))).hash(&mut h));
            w.adern.iter().for_each(|x| (x.ort.map(f32::to_bits), x.menge).hash(&mut h));
            w.bauten.iter().for_each(|b| (b.ort.map(f32::to_bits), b.dreh.to_bits()).hash(&mut h));
            w.leute.len().hash(&mut h);
            (0..4000).map(|k| w.boden([(k % 64) as f32 * 4. - 128., (k / 64) as f32 * 4. - 128.]).to_bits()).for_each(|x| x.hash(&mut h));
            println!("{saat} {:016x}", h.finish());
            eprintln!("{ms} ms");
        }
    }
    let was = a.first().map_or("", |s| s.as_str());
    if was == "alt" || was == "mass" {
        let saaten: Vec<u64> = if was == "alt" { (0..30).collect() } else { (von..von + zahl(2, 40) * tal::ARTEN).collect() };
        let kerne = std::thread::available_parallelism().map_or(4, |n| n.get());
        let t = std::time::Instant::now();
        let mut alle: Vec<(u64, tal::Talart, usize, std::collections::BTreeMap<&str, usize>, tauglich::Befund, [f32; 4])> = std::thread::scope(|s| {
            let h: Vec<_> = (0..kerne)
                .map(|k| {
                    let meine: Vec<u64> = saaten.iter().copied().skip(k).step_by(kerne).collect();
                    s.spawn(move || {
                        meine
                            .into_iter()
                            .map(|saat| {
                                let (w, v) = Welt::gewuerfelt(saat);
                                (
                                    saat,
                                    w.land.talart(),
                                    v.len(),
                                    v.into_iter().fold(Default::default(), |mut m: std::collections::BTreeMap<&str, usize>, x| {
                                        *m.entry(x).or_default() += 1;
                                        m
                                    }),
                                    w.befund(),
                                    w.gaben().map(|g| g.1),
                                )
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            h.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        alle.sort_by_key(|x| x.0);
        for art in tal::Talart::ALLE {
            let hier: Vec<_> = alle.iter().filter(|x| x.1 == art).collect();
            if hier.is_empty() {
                continue;
            }
            println!("== {art:?}: {} Täler, {} Fehlwürfe, höchstens {}", hier.len(), hier.iter().map(|x| x.2).sum::<usize>(), hier.iter().map(|x| x.2).max().unwrap());
            let mut warum: std::collections::BTreeMap<&str, usize> = Default::default();
            hier.iter().for_each(|x| x.3.iter().for_each(|(k, n)| *warum.entry(k).or_default() += n));
            println!("   {warum:?}");
            let zeile = |name: &str, f: &dyn Fn(&tauglich::Befund) -> f32| {
                let mut v: Vec<f32> = hier.iter().map(|x| f(&x.4)).collect();
                v.sort_by(f32::total_cmp);
                println!("   {name:9} {:6.0} {:6.0} {:6.0}", v[0], v[v.len() / 2], v[v.len() - 1]);
            };
            zeile("Häuser", &|b| b.haeuser as f32);
            zeile("Äcker", &|b| b.aecker as f32);
            zeile("Stege", &|b| b.stege as f32);
            zeile("Brüche", &|b| b.brueche as f32);
            zeile("Stollen", &|b| b.stollen as f32);
            zeile("Holz nah", &|b| b.holz[0] as f32);
            zeile("Holz uns", &|b| b.holz[1] as f32);
            zeile("Holz alle", &|b| b.holz[2] as f32);
            zeile("Erz uns", &|b| b.erz[0] as f32);
            zeile("Erz sonst", &|b| b.erz[1] as f32);
            zeile("Korn uns", &|b| b.korn[0]);
            zeile("Korn dort", &|b| b.korn[1]);
            zeile("Ufer", &|b| b.ufer as f32);
            for (i, n) in ["Korn", "Holz", "Erz", "Fisch"].iter().enumerate() {
                let mut v: Vec<f32> = hier.iter().map(|x| x.5[i]).collect();
                v.sort_by(f32::total_cmp);
                println!("   Balken {n:6} {:.2} {:.2} {:.2}", v[0], v[v.len() / 2], v[v.len() - 1]);
            }
        }
        println!("{:.1} s", t.elapsed().as_secs_f32());
    }
    if was == "bild" {
        // Several valleys side by side, two points to a field.
        let saaten: Vec<u64> = a[2..].iter().filter_map(|s| s.parse().ok()).collect();
        let (n, je) = (N, saaten.len().min(5));
        let hoch = saaten.len().div_ceil(je);
        let mut d = vec![[0u8; 3]; n * je * n * hoch];
        for (k, &saat) in saaten.iter().enumerate() {
            let w = Welt::neu(saat);
            let (l, q) = (&w.land, (k % je * n, k / je * n));
            println!("{saat} {:?} {:?}", l.talart(), l.gebiete.iter().map(|g| format!("{} ({}, {})", g.name, g.schatz, g.preis)).collect::<Vec<_>>());
            let mut setze = |x: usize, y: usize, c: [f32; 3]| {
                if x < n && y < n {
                    d[(q.1 + y) * n * je + q.0 + x] = c.map(|v| v.clamp(0., 255.) as u8)
                }
            };
            for f in 0..n * n {
                let o = w.land.ort(f);
                let y = l.y(o);
                let licht = (1. + (y - l.y([o[0] + 1.5, o[1] + 1.5])) * 0.28).clamp(0.6, 1.4);
                let g = l.gebiet(o);
                let rand = l.gebiet([o[0] + 1., o[1]]) != g || l.gebiet([o[0], o[1] + 1.]) != g;
                let c = if l.im_bach(o) {
                    [70., 130., 220.]
                } else if y < 0. {
                    [60., 100. + 30. * y, 150. + 20. * y]
                } else if y < 0.15 {
                    [190., 180., 130.]
                } else if l.fels[f] {
                    [150., 146., 140.]
                } else if l.pfad[f] > 0.4 {
                    [205., 172., 120.]
                } else if !w.karte_frei(o) {
                    [150., 90., 80.]
                } else {
                    [130. + 3. * y, 160. + 1.5 * y, 90.]
                };
                setze(f % n, f / n, c.map(|v: f32| v * licht * if rand { 0.55 } else { 1. }));
            }
            for b in &l.baeume {
                let [x, y] = b.ort.map(|v| (v + 128.) as usize);
                let c = [[60., 105., 40.], [70., 110., 40.], [130., 160., 90.], [25., 70., 50.], [30., 75., 60.]][b.form as usize];
                for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    setze(x + i, y + j, c)
                }
            }
            let mut klotz = |o: Ort, r: i32, c: [f32; 3]| {
                for i in -r..=r {
                    for j in -r..=r {
                        setze((o[0] + 128.) as usize + (i + r) as usize - r as usize, ((o[1] + 128.) as i32 + j).max(0) as usize, c)
                    }
                }
            };
            w.bauten.iter().for_each(|b| klotz(b.ort, if b.art == Art::Burg { 7 } else { 3 }, [190., 60., 40.]));
            w.adern.iter().for_each(|a| klotz(a.ort, 2, if a.was == Ware::Eisen { [220., 110., 40.] } else { [20., 20., 25.] }));
            l.gebiete.iter().filter_map(|g| g.lager).for_each(|o| klotz(o, 3, [200., 30., 200.]));
            l.wesen.einfahrt.iter().for_each(|&o| klotz(o, 2, [250., 230., 60.]));
        }
        let mut aus = format!("P6 {} {} 255\n", n * je, n * hoch).into_bytes();
        d.iter().for_each(|p| aus.extend(p));
        use std::io::Write;
        std::fs::File::create(&a[1]).unwrap().write_all(&aus).unwrap();
    }
}
