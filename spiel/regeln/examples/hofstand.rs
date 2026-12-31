//! cargo run --profile schnell -p regeln --example hofstand -- IN.json OUT.json [steil]
//! IN: a small village, b1-tag6. One farm with its field, pasture and ox shed, lived in and worked, with free sight on all sides. With `steil` on the steepest slope that still takes it. Prints what stands where.
use regeln::{Art::*, *};
/// Of the whole farm, seen from the house.
const MITTE: Ort = [2., 5.];
fn weg(b: &Bau) -> bool {
    !matches!(b.art, Wohnhaus | Burg | Lager | Marktplatz | Gaestehaus | Taverne)
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let steil = a.get(2).is_some_and(|x| x == "steil");
    let mut w = Welt::laden(&std::fs::read_to_string(&a[0]).unwrap()).unwrap();
    w.ohne_vorfaelle = true;
    w.land.gebiete.iter_mut().for_each(|g| g.eigen = true);
    let dreh = 0.35f32;
    let (s, c) = dreh.sin_cos();
    let von = |m: Ort, p: Ort| [m[0] + p[0] * c + p[1] * s, m[1] - p[0] * s + p[1] * c];
    let teile = [(Bauernhof, [0., 0.]), (Acker, [-15., 0.]), (Weide, [16.5, 0.]), (Ochsenstall, [10., 17.])];
    // The flattest place for all of it (or the steepest), away from the houses.
    let mut orte: Vec<(f32, Ort)> = vec![];
    for k in 0..35 * 35 {
        // The camera does not get further out than that.
        let o = [(k % 35) as f32 * 4. - 68., (k / 35) as f32 * 4. - 68.];
        let hoehen = (0..81).map(|n| w.land.y(von(o, [(n % 9) as f32 * 6. - 24., (n / 9) as f32 * 4. - 12.])));
        let (tief, hoch) = hoehen.fold((f32::MAX, f32::MIN), |(a, b), y| (a.min(y), b.max(y)));
        // Homes and the castle stay, whatever else is in the way goes.
        let nah = w.bauten.iter().filter(|b| !weg(b)).map(|b| abstand(b.ort, von(o, MITTE)) - b.art.plan().mass[1] / 2.).fold(f32::MAX, f32::min);
        if tief > 0.4 && nah > 23. {
            orte.push(if steil { (tief - hoch, o) } else { ((hoch - tief) * 30. + abstand(o, [0., 0.]) * 0.3, o) });
        }
    }
    orte.sort_by(|x, y| x.0.total_cmp(&y.0));
    let platz = |w: &Welt, o: Ort| {
        let mut w = w.clone();
        w.bauten.retain(|b| !weg(b) || abstand(b.ort, von(o, MITTE)) > 32.);
        w
    };
    let geht = |w: &Welt, o: Ort| {
        teile.iter().all(|&(art, p)| {
            !matches!(w.pruefe(art, von(o, p), dreh), Err(bauen::Nein::Wasser | bauen::Nein::Hang | bauen::Nein::Belegt | bauen::Nein::KeinWeg))
                && w.land.bachspiegel(von(o, p)).is_none()
        })
    };
    let o = orte.iter().map(|x| x.1).find(|&o| geht(&platz(&w, o), o)).expect("kein Platz für einen Hof");
    let mut w = platz(&w, o);
    let mitte = von(o, MITTE);
    w.land.baeume.retain(|b| abstand(b.ort, mitte) > 42.);
    w.land.buesche.retain(|b| abstand(b.0, mitte) > 34.);
    let mut neu = vec![];
    for (art, p) in teile {
        let id = w.stelle_hin(art, von(o, p), dreh);
        if art == Bauernhof {
            w.familie_hin(4, id);
            w.tenne_suchen(id);
            // As if the boards had been laid long ago.
            w.bau_mut(id).unwrap().hof_steht = bauen::ALLES;
        }
        // Even where the village may not build it yet.
        w.bau_mut(id).unwrap().an = neu.first().copied();
        println!("{art:?} {id} bei {:.1} {:.1}", von(o, p)[0], von(o, p)[1]);
        neu.push(id);
    }
    // The old hands of the other fields and pastures move here.
    let alt: Vec<u32> = w.bauten.iter().filter(|b| matches!(b.art, Acker | Weide | Ochsenstall) && !neu.contains(&b.id)).map(|b| b.id).collect();
    let mut frei = neu[1..].iter().cycle();
    for m in w.leute.iter_mut().filter(|m| m.arbeit.is_some_and(|a| alt.contains(&a))) {
        (m.arbeit, m.fest) = (frei.next().copied(), true);
        m.plan_abbrechen();
        m.pfad_verwerfen();
    }
    for s in w.hof(w.bau(neu[0]).unwrap()) {
        println!("  {:?} {:.1?}", s.was, s.ort);
    }
    std::fs::write(&a[1], w.speichern()).unwrap();
}
