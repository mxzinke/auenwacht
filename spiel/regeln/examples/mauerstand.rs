//! cargo run --profile schnell -p regeln --example mauerstand -- IN.json OUT.json STAGE [leidet]
//! Lifts every wall, gate and tower of a save to one stage (0 palisade, 1 wall, 2 covered) and lists the places worth a look:
//! steep pieces, sharp bends, ends at rock and water, brooks, posterns. IN may be the seed of a valley, then the proposed ring stands.
//! `leidet`: eight pieces are scratched, battered, broken through, half mended, half built and half clad in the next stage.
use regeln::ring::{Wehr, hoechste};
use regeln::*;
/// Damage, broken through, how far it is built, whether the older stage still stands.
const LEID: [(f32, bool, f32, bool); 8] = [
    (0.3, false, 1., false),
    (0.7, false, 1., false),
    (1., true, 1., false),
    (0.45, false, 1., false),
    (0., false, 0.3, false),
    (0., false, 0.65, false),
    (0., false, 0.5, true),
    (0., false, 0.9, true),
];
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut w = a[0].parse().map_or_else(|_| Welt::laden(&std::fs::read_to_string(&a[0]).unwrap()).unwrap(), Welt::neu);
    let stufe: u8 = a[2].parse().unwrap();
    if !w.bauten.iter().any(|b| b.wehr.is_some()) {
        w.wehr_frei = true;
        w.schritt();
        let p = w.ring_vorschlag().expect("kein Ring");
        w.zug_hin(&p, true, stufe);
    }
    for b in w.bauten.iter_mut().filter(|b| b.wehr.is_some()) {
        b.stufe = stufe.min(hoechste(b.art));
        b.stelle_bau(1., None);
        let v = b.wehr.as_mut().unwrap();
        (v.schaden, v.bruch, v.steht) = (0., false, None);
    }
    w.wehrziel = stufe;
    if a.len() > 3 {
        for (b, (schaden, bruch, fertig, alt)) in w.bauten.iter_mut().filter(|b| b.art == Art::Mauer).zip(LEID) {
            let v = b.wehr.as_mut().unwrap();
            (v.schaden, v.bruch, v.steht) = (schaden, bruch, (alt && stufe > 0).then(|| stufe - 1));
            b.stelle_bau(fertig, None);
            println!("leidet: {} schaden {schaden} bruch {bruch} fertig {fertig} alt {alt}", b.id);
        }
    }
    w.schritt();
    let stuecke: Vec<(&bauen::Bau, &Wehr)> = w.bauten.iter().filter(|b| b.art != Art::Eckturm).filter_map(|b| Some((b, b.wehr.as_ref()?))).collect();
    let mut orte: Vec<(&str, f32, String)> = vec![];
    for &(b, v) in &stuecke {
        let mut merke = |was, wert: f32| orte.push((was, wert, format!("{:?} {} bei {:.0} {:.0}, {wert:.2}", b.art, b.id, b.ort[0], b.ort[1])));
        let l = abstand(v.a, v.b).max(0.1);
        merke("steil", (w.land.y(v.a) - w.land.y(v.b)).abs() / l);
        merke("quer am Hang", (w.land.y(b.welt([0., 2.5])) - w.land.y(b.welt([0., -2.5]))).abs() / 5.);
        if v.pforte {
            merke("Pforte", 1.);
        }
        if (-5..6).any(|k| w.land.bachspiegel(b.welt([k as f32 * l / 10., 0.])).is_some()) {
            merke("Bach", 1.);
        }
        for p in [v.a, v.b] {
            let knick = |c: f32| ((c - b.dreh + 9.424778).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI).abs();
            if let Some((x, _)) = stuecke.iter().find(|(x, u)| x.id != b.id && (abstand(u.a, p) < 0.25 || abstand(u.b, p) < 0.25)) {
                merke("Knick", knick(x.dreh));
                continue;
            }
            let wo = |q: Ort| match w.land.feld(q) {
                None => "endet am Rand",
                Some(_) if w.land.nass(q) => "endet im Wasser",
                Some(f) if w.land.fels[f] => "endet am Fels",
                _ => "",
            };
            let rund = (0..16).map(|k| (k as f32 * 0.3927).sin_cos()).map(|(s, c)| wo([p[0] + 1.8 * s, p[1] + 1.8 * c]));
            merke(rund.into_iter().find(|x| !x.is_empty()).unwrap_or("endet frei"), 1.);
        }
    }
    orte.sort_by(|a, b| a.0.cmp(b.0).then(b.1.total_cmp(&a.1)));
    for g in orte.chunk_by(|a, b| a.0 == b.0) {
        g.iter().take(6).for_each(|o| println!("{}: {}", o.0, o.2));
    }
    for b in w.bauten.iter().filter(|b| b.art == Art::Eckturm).take(8) {
        println!("Turm {} bei {:.0} {:.0}, saat%4 {}", b.id, b.ort[0], b.ort[1], b.saat % 4);
    }
    std::fs::write(&a[1], w.speichern()).unwrap();
}
