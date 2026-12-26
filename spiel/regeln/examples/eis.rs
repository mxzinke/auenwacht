//! The lake through one winter: eis SAVE.json … | eis SEED … : where the slide lies, who is out there, how thick the ice is by the hour.
use regeln::*;
fn main() {
    for a in std::env::args().skip(1) {
        let mut w = match a.parse() {
            Ok(saat) => Welt::neu(saat),
            _ => Welt::laden(&std::fs::read_to_string(&a).unwrap()).unwrap(),
        };
        if std::env::var_os("UFER").is_some() {
            let nah = |p: &Ort| abstand(*p, hof::PLATZ);
            let mut v: Vec<Ort> = (0..N * N).map(Land::ort).filter(|p| w.land.y(*p) < 0. && nah(p) < 95.).collect();
            v.sort_by(|a, b| nah(a).total_cmp(&nah(b)));
            for p in v.iter().step_by(40).take(12) {
                println!(
                    "{p:?} y {:.2} Verzug {:.1} Ufer {:?}",
                    w.land.y(*p),
                    w.land.eisverzug(*p),
                    (0..16).map(|k| [p[0] + 2. * (k as f32 * 0.39).sin(), p[1] + 2. * (k as f32 * 0.39).cos()]).find(|q| w.karte_frei(*q)).map(|q| w.land.y(q))
                );
            }
        }
        let jahr = TAG as f64 * JAHRESZEIT as f64 * 4.;
        w.zeit = ((w.zeit / jahr).floor() + 1.) * jahr + 11.9 * TAG as f64;
        let (mut h, mut kinder, mut gross, mut hackt, mut seh) = (99, 0, 0, 0, 0);
        while w.jahresgang() > 0.5 || w.jahresgang() < 0.08 {
            w.schritt();
            if (w.zeit * 10.).round() as u64 % 10 == 0 {
                if std::env::var_os("WARUM").is_some()
                    && (w.zeit as u64).is_multiple_of(90)
                    && let Some(b) = &w.bahn
                {
                    let kinder = w.leute.iter().filter(|m| m.wer == Wer::Kind);
                    println!(
                        "Banden {} hält {:?} Kinder {} draußen {}",
                        w.banden.len(),
                        [b.an, b.aus, b.punkt(9., 1.5)].map(|p| (w.eisdicke(p), w.eis_haelt(p, 200.))),
                        kinder.clone().count(),
                        kinder.filter(|m| m.drin.is_none()).count()
                    );
                }
                for m in w.leute.iter().filter(|m| m.drin.is_none()) {
                    let auf = w.auf_dem_eis(m);
                    kinder += (auf && m.wer == Wer::Kind) as u32;
                    gross += (auf && m.wer != Wer::Kind) as u32;
                    hackt += (m.haltung == Haltung::Eishacken) as u32;
                    seh += w.bahn.as_ref().is_some_and(|b| !auf && m.wer != Wer::Kind && abstand(m.ort, b.punkt(5., 0.)) < 11.) as u32;
                }
            }
            if w.stunde() as u32 / 3 != h {
                h = w.stunde() as u32 / 3;
                println!(
                    "Tag {} {:>4.1} h  Eis {:.1} cm Tau {:.2}  Sekunden: Kinder {kinder} Große {gross} hacken {hackt} schauen {seh}  {:?}",
                    w.tag() % 16,
                    w.stunde(),
                    w.eis.dick,
                    w.eis.tau,
                    w.bahn.as_ref().map(|b| (b.ufer, b.an, b.aus, b.glatt))
                );
                (kinder, gross, hackt, seh) = (0, 0, 0, 0);
            }
        }
    }
}
