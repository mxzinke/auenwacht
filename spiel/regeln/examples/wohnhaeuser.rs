//! cargo run --profile schnell -p regeln --example wohnhaeuser -- IN.json OUT.json
//! Every face of a home once, finished and lived in, with free sight on all four sides. Prints which face stands where.
//! BAU=0.6 before it: the same eight that far built, 1 is finished.
use regeln::{Art::*, *};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let stand: Option<f32> = std::env::var("BAU").ok().and_then(|b| b.parse().ok()).filter(|b| *b < 1.);
    let mut w = Welt::laden(&std::fs::read_to_string(&a[0]).unwrap()).unwrap();
    w.ohne_vorfaelle = true;
    w.land.gebiete.iter_mut().for_each(|g| g.eigen = true);
    // The flattest free spots, the nearest first.
    let mut orte: Vec<(f32, Ort)> = vec![];
    for k in 0..57 * 57 {
        let o = [(k % 57) as f32 * 4. - 112., (k / 57) as f32 * 4. - 112.];
        let hoehen = (0..25).map(|n| w.land.y([o[0] + (n % 5) as f32 * 3.5 - 7., o[1] + (n / 5) as f32 * 3.5 - 7.]));
        let (tief, hoch) = hoehen.fold((f32::MAX, f32::MIN), |(a, b), y| (a.min(y), b.max(y)));
        let nah = w.bauten.iter().map(|b| abstand(b.ort, o) - b.art.plan().mass[1] / 2.).fold(f32::MAX, f32::min);
        if tief > 0.4 && nah > 15. {
            orte.push(((hoch - tief) * 30. + abstand(o, [0., 0.]) * 0.3, o));
        }
    }
    orte.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut neu: Vec<Ort> = vec![];
    for (typ, dreh) in (0..8).map(|t| (t, 0.35)) {
        let Some(ort) = orte.iter().map(|x| x.1).find(|&o| {
            neu.iter().all(|&p| abstand(p, o) > 24.)
                && w.land.bachspiegel(o).is_none()
                && !matches!(w.pruefe(Wohnhaus, o, dreh), Err(bauen::Nein::Wasser | bauen::Nein::Hang | bauen::Nein::Belegt | bauen::Nein::KeinWeg))
        }) else {
            println!("kein Platz für Gesicht {typ}");
            continue;
        };
        neu.push(ort);
        w.land.baeume.retain(|b| abstand(b.ort, ort) > 16.);
        w.land.buesche.retain(|b| abstand(b.0, ort) > 12.);
        let id = w.stelle_hin(Wohnhaus, ort, dreh);
        let saat = (0..8).find(|s| (s * 7919 + Wohnhaus as u64) % 8 == typ).unwrap();
        let b = w.bau_mut(id).unwrap();
        // The next such seed that also gives it a bench.
        b.saat = (0..).map(|k| saat + 8 * k).find(|s| (s / 11 + id as u64) % 3 != 2).unwrap();
        b.dach = None;
        if let Some(f) = stand {
            b.stelle_bau(f, None);
        } else {
            w.familie_hin(3, id);
        }
        println!("Gesicht {typ}: Haus {id} bei {:.0} {:.0}", ort[0], ort[1]);
    }
    std::fs::write(&a[1], w.speichern()).unwrap();
}
