//! cargo run --profile schnell -p regeln --example gaerten -- IN.json OUT.json [DAY 0..23] [HOUR] [CUT 0..1]
//! Five homes with bee hives, all rows in another order, and a farm with its orchard, with free sight. The day of the year
//! comes with what has grown until then in the beds; CUT says how much of the harvest is in. Prints what stands where.
use regeln::{Art::*, *};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let zahl = |i: usize, sonst: f64| a.get(i).map_or(sonst, |x| x.parse().unwrap());
    let (tag, stunde, ernte) = (zahl(2, 8.) as u32, zahl(3, 11.), zahl(4, 0.));
    let mut w = Welt::laden(&std::fs::read_to_string(&a[0]).unwrap()).unwrap();
    w.ohne_vorfaelle = true;
    w.land.gebiete.iter_mut().for_each(|g| g.eigen = true);
    w.zeit = (kalender::im_jahre(w.jahr() + 1, tag as u32) as f64 + stunde / 24.) * TAG as f64;
    let mut orte: Vec<(f32, Ort)> = vec![];
    for k in 0..57 * 57 {
        let o = [(k % 57) as f32 * 4. - 112., (k / 57) as f32 * 4. - 112.];
        let hoehen = (0..25).map(|n| w.land.y([o[0] + (n % 5) as f32 * 4. - 8., o[1] + (n / 5) as f32 * 4. - 8.]));
        let (tief, hoch) = hoehen.fold((f32::MAX, f32::MIN), |(a, b), y| (a.min(y), b.max(y)));
        let nah = w.bauten.iter().map(|b| abstand(b.ort, o) - b.art.plan().mass[1] / 2.).fold(f32::MAX, f32::min);
        if tief > 1.2 && nah > 15. {
            orte.push(((hoch - tief) * 30. + abstand(o, [0., 0.]) * 0.3, o));
        }
    }
    orte.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut neu: Vec<Ort> = vec![];
    for (nr, art) in [Bauernhof, Wohnhaus, Wohnhaus, Wohnhaus, Wohnhaus, Wohnhaus].into_iter().enumerate() {
        let dreh = 0.35;
        let Some(ort) = orte.iter().map(|x| x.1).find(|&o| {
            neu.iter().all(|&p| abstand(p, o) > 26.)
                && w.land.bachspiegel(o).is_none()
                && !matches!(w.pruefe(art, o, dreh), Err(bauen::Nein::Wasser | bauen::Nein::Hang | bauen::Nein::Belegt | bauen::Nein::KeinWeg))
        }) else {
            println!("kein Platz für {art:?}");
            continue;
        };
        neu.push(ort);
        w.land.baeume.retain(|b| abstand(b.ort, ort) > 19.);
        w.land.buesche.retain(|b| abstand(b.0, ort) > 14.);
        let id = w.stelle_hin(art, ort, dreh);
        let b = w.bau_mut(id).unwrap();
        // With a hive, the garden to the right, and every order of the rows once.
        b.saat = (0..).map(|k| 2 * k).find(|s| s / 7 % 4 == 3 && *s as usize % 5 == nr % 5 && s / 7 % 2 == 1).unwrap();
        b.dach = None;
        if art == Wohnhaus {
            w.familie_hin(3, id);
        }
        println!("{art:?}: Haus {id} bei {:.0} {:.0}", ort[0], ort[1]);
    }
    for b in w.bauten.iter_mut().filter(|b| b.art == Wohnhaus) {
        b.wuchs = if tag < kalender::WINTER { (0.13 * (tag.min(kalender::KOHL - 1) + 1) as f32).min(1.) } else { 0. };
        b.reif = if (kalender::KOHL..kalender::WINTER).contains(&tag) { (10. * (1. - ernte)).round() as u16 } else { 0 };
    }
    std::fs::write(&a[1], w.speichern()).unwrap();
}
