//! Where the time goes: takt SAVE.json [seconds] [runs]. Every run does the same work, so of each step the fastest counts: that holds on a busy machine too.
use regeln::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let stand = std::fs::read_to_string(&a[0]).unwrap();
    let mut w = Welt::laden(&stand).unwrap();
    let n = a.get(1).and_then(|x| x.parse::<f32>().ok()).unwrap_or(1080.) as usize * 10;
    // BAU=1: what one more house costs.
    if std::env::var_os("BAU").is_some() {
        for _ in 0..600 {
            w.schritt();
        }
        for _ in 0..4 {
            let o = (0..9000)
                .map(|k| (k as f32 * 2.399, 6. + (k as f32).sqrt() * 0.7))
                .map(|(a, l)| [l * a.sin(), 6. + l * a.cos()])
                .find(|&o| w.pruefe(Art::Wohnhaus, o, 0.3).is_ok())
                .unwrap();
            w.stelle_hin(Art::Wohnhaus, o, 0.3);
            for _ in 0..6 {
                let u = std::time::Instant::now();
                w.schritt();
                println!("Schritt nach dem Haus {:.2} ms", u.elapsed().as_secs_f32() * 1000.);
            }
        }
        return;
    }
    // MESSEN=1: the way the game goes when it measures itself, ten seconds a line.
    if std::env::var_os("MESSEN").is_some() {
        let uhr = |w: &mut Welt, j: f64, h: f64, t: f64| {
            let jahr = TAG as f64 * JAHRESZEIT as f64 * 4.;
            w.zeit = (w.zeit / jahr).floor() * jahr + jahr + TAG as f64 * (j * JAHRESZEIT as f64 + t + h / 24.);
            w.eis = w.eis_um(w.zeit);
        };
        let lauf = |w: &mut Welt, was: &str, sek: usize| {
            for k in 0..sek / 2 {
                let mut v: Vec<f32> = (0..20)
                    .map(|_| {
                        let u = std::time::Instant::now();
                        w.schritt();
                        u.elapsed().as_secs_f32() * 1000.
                    })
                    .collect();
                v.sort_by(f32::total_cmp);
                println!("{was} {:>3} s: Mitte {:.2}, längster {:.2}, Leute {}", k * 2, v[10], v[19], w.leute.len());
            }
        };
        uhr(&mut w, 1., 11., 1.);
        lauf(&mut w, "Mittag", 20);
        // As the word "raub" in a trace: thirty men stand ready where thirty robbers come.
        let frei = |p: &Ort| w.karte_frei(*p) && w.bauten.iter().all(|b| abstand(b.ort, *p) > 8.5) && w.land.baeume.iter().all(|b| abstand(b.ort, *p) > 4.);
        let o = (0..900).map(|k| (k as f32 * 2.399, (k as f32).sqrt())).map(|(a, l)| [l * a.sin(), 24. + l * a.cos()]).find(frei).unwrap();
        let turm = w.bauten.iter().find(|b| b.art == Art::Wachturm && b.fertig()).map(|b| b.id);
        w.ueberfall([o[0], o[1] - 30.], 30);
        let fern = w.eingang();
        w.banden.last_mut().unwrap().start = fern;
        for (k, m) in w.leute.iter_mut().filter(|m| m.wer == Wer::Mann && m.rolle == leute::Rolle::Dorf).take(30).enumerate() {
            let f = k as f32;
            (m.arbeit, m.drin, m.posten) = (turm, None, Some(o));
            m.ort = [o[0] + (1. + f * 0.35) * (f * 2.4).sin() + 0.2, o[1] + (1. + f * 0.35) * (f * 2.4).cos() + 1.5];
            m.plan.clear();
            m.pfad.clear();
        }
        lauf(&mut w, "Überfall", 26);
        uhr(&mut w, 2., 23.88, 3.);
        lauf(&mut w, "Winter", 12);
        uhr(&mut w, 1., 11., 1.);
        lauf(&mut w, "Sommer", 12);
        return;
    }
    let mut wann = vec![];
    for _ in 0..n {
        let u = std::time::Instant::now();
        w.schritt();
        let t = u.elapsed().as_secs_f32() * 1000.;
        wann.push((t, w.stunde()));
    }
    for _ in 1..a.get(2).and_then(|x| x.parse::<usize>().ok()).unwrap_or(1) {
        w = Welt::laden(&stand).unwrap();
        for i in 0..n {
            let u = std::time::Instant::now();
            w.schritt();
            wann[i].0 = wann[i].0.min(u.elapsed().as_secs_f32() * 1000.);
        }
    }
    let mut schlimm: Vec<f32> = wann.iter().map(|x| x.0).collect();
    let summe: f32 = schlimm.iter().sum();
    wann.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("{:.2?}", &wann[..24]);
    for g in [0.02, 0.05, 0.1, 0.3, 1., 3., 100.] {
        println!("bis {g} ms: {:.0} ms in {}", wann.iter().filter(|x| x.0 <= g).map(|x| x.0).sum::<f32>(), wann.iter().filter(|x| x.0 <= g).count());
    }
    schlimm.sort_by(|a, b| b.total_cmp(a));
    println!(
        "{} Leute, {:.3} ms im Mittel, 1 % {:.2} ms, schlimmster {:.2} ms, ein Tag {:.2} s",
        w.dorf().count(),
        summe / n as f32,
        schlimm[n / 100],
        schlimm[0],
        summe / n as f32 * 10.8
    );
}
