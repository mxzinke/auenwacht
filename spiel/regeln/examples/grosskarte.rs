//! Whole lands from above, side by side on one sheet: `grosskarte [FROM] [COUNT] [FILE.ppm]`. Says what each one cost and holds.
use regeln::orte::{Engenart, Landstrich};
use regeln::*;
use std::time::Instant;

fn bild(w: &Welt, k: usize) -> Vec<[u8; 3]> {
    let l = &w.land;
    let farbe = |s: Landstrich| match s {
        Landstrich::Auwald => [92, 128, 84],
        Landstrich::Heide => [176, 134, 150],
        Landstrich::Moor => [122, 112, 78],
        Landstrich::Nadelwald => [62, 96, 78],
        Landstrich::Wacholder => [164, 166, 104],
        Landstrich::Flussaue => [148, 184, 104],
        Landstrich::Hochalm => [186, 204, 150],
        Landstrich::Eichenhain => [104, 138, 66],
        Landstrich::Karst => [196, 192, 180],
        Landstrich::Rodung => [206, 190, 118],
    };
    let (n, m) = (l.n(), l.n() / k);
    let mut aus = vec![[0u8; 3]; m * m];
    let e = l.raster.ecke();
    let ort = |i: usize, j: usize| [e[0] + (i * k) as f32 + k as f32 / 2., e[1] + (j * k) as f32 + k as f32 / 2.];
    for j in 0..m {
        for i in 0..m {
            let p = ort(i, j);
            let g = l.gebiet(p);
            let rand = i + 1 < m && l.gebiet(ort(i + 1, j)) != g || j + 1 < m && l.gebiet(ort(i, j + 1)) != g;
            // Light from the north-west.
            let licht = (1. + 0.55 * (l.y([p[0] + 2., p[1] + 2.]) - l.y([p[0] - 2., p[1] - 2.])) / 2.).clamp(0.45, 1.5);
            let c = if l.nass(p) {
                if l.furt(p) { [170., 196., 190.] } else { [74., 116., 150.] }
            } else {
                let c = if l.im_bach(p) {
                    [96., 146., 178.]
                } else if l.ist_fels(p) {
                    [132., 126., 120.]
                } else {
                    farbe(l.landstrich(p)).map(|c: i32| c as f32)
                };
                c.map(|c| c * licht)
            };
            aus[j * m + i] = c.map(|c| (if rand { c * 0.55 } else { c }).clamp(0., 255.) as u8);
        }
    }
    let mut punkt = |p: Ort, r: isize, c: [u8; 3]| {
        let (i, j) = (((p[0] - e[0]) / k as f32) as isize, ((p[1] - e[1]) / k as f32) as isize);
        for (a, b) in (-r..=r).flat_map(|a| (-r..=r).map(move |b| (a, b))).filter(|(a, b)| a * a + b * b <= r * r + 1) {
            if (0..(n / k) as isize).contains(&(i + a)) && (0..(n / k) as isize).contains(&(j + b)) {
                aus[((j + b) * m as isize + i + a) as usize] = c;
            }
        }
    };
    for b in l.baeume.iter().step_by(3) {
        punkt(b.ort, 0, [48, 74, 44]);
    }
    for s in &l.orte.strassen {
        s.punkte.iter().for_each(|p| punkt(*p, s.heerweg as isize, [232, 214, 170]));
    }
    for e in &l.orte.engen {
        let c = match e.art {
            Engenart::Pass => [240, 240, 240],
            Engenart::Furt => [90, 220, 230],
            Engenart::Bruecke => [120, 60, 30],
        };
        punkt(e.ort, 4, [20, 20, 20]);
        punkt(e.ort, 3, c);
    }
    for f in &l.orte.fundorte {
        punkt(f.ort, 3, [20, 20, 20]);
        punkt(f.ort, 2, [250, 220, 40]);
    }
    for v in &l.orte.weiler {
        v.hoefe.iter().for_each(|h| punkt(h.ort, 1, [120, 40, 30]));
    }
    for g in &l.gebiete {
        g.lager.iter().for_each(|o| punkt(*o, 4, [10, 10, 10]));
    }
    for s in &l.orte.sitze {
        let c = [[40, 90, 220], [200, 30, 30], [150, 40, 170], [230, 120, 20], [20, 130, 60]][(s.besitzer as usize - 1) % 5];
        for (p, r) in [(s.dorf.ort, 6), (s.burg.ort, 5)] {
            punkt(p, r + 1, [255, 255, 255]);
            punkt(p, r, c);
        }
    }
    aus
}
fn main() {
    let zahl = |k: usize, sonst: u64| std::env::args().nth(k).and_then(|a| a.parse().ok()).unwrap_or(sonst);
    let (von, viele) = (zahl(1, 1000), zahl(2, 6) as usize);
    let faeden: Vec<_> = (0..viele as u64)
        .map(|i| {
            std::thread::spawn(move || {
                let t = Instant::now();
                let (w, warum) = Welt::gross_gewuerfelt(von + i);
                let dauer = t.elapsed().as_secs_f32();
                let l = &w.land;
                let mut striche = vec![0; 10];
                (0..l.zellen().pow(2)).for_each(|z| striche[l.landstrich(l.zellort(z)) as usize] += 1);
                let anteile: Vec<String> = Landstrich::ALLE.iter().zip(&striche).filter(|s| *s.1 > 1300).map(|(s, n)| format!("{} {}%", s.name(), n * 100 / 65536)).collect();
                println!(
                    "{} {:?}: {dauer:.1} s nach {} Würfen {:?}, {} Gebiete, {} Weiler, {} Funde, {} Bäume, {} Läufe, Stand {:.1} MB\n  {}\n  {}\n  {}",
                    von + i,
                    l.talart(),
                    warum.len(),
                    warum,
                    l.gebiete.len(),
                    l.orte.weiler.len(),
                    l.orte.fundorte.len(),
                    l.baeume.len(),
                    l.laeufe.len(),
                    w.speichern().len() as f32 / 1e6,
                    anteile.join(", "),
                    l.orte
                        .sitze
                        .iter()
                        .map(|s| format!("{} ({}, hat {}, braucht {})", s.name, s.boden.name(), s.ueberfluss.name(), s.mangel.name()))
                        .collect::<Vec<_>>()
                        .join("; "),
                    l.orte.engen.iter().map(|e| format!("{:?} {} {:.0} m", e.art, e.name, e.breite)).collect::<Vec<_>>().join("; "),
                );
                bild(&w, 2)
            })
        })
        .collect();
    let karten: Vec<_> = faeden.into_iter().map(|f| f.join().unwrap()).collect();
    let (m, breit) = (512 + 8, (viele as f32).sqrt().ceil() as usize);
    let hoch = viele.div_ceil(breit);
    let mut blatt = vec![[255u8; 3]; m * breit * m * hoch];
    for (k, karte) in karten.iter().enumerate() {
        let (x, y) = (k % breit * m + 4, k / breit * m + 4);
        for j in 0..512 {
            blatt[(y + j) * m * breit + x..][..512].copy_from_slice(&karte[j * 512..][..512]);
        }
    }
    let datei = std::env::args().nth(3).unwrap_or("karten.ppm".into());
    let mut aus = format!("P6 {} {} 255\n", m * breit, m * hoch).into_bytes();
    aus.extend(blatt.iter().flatten());
    std::fs::write(datei, aus).unwrap();
}
