//! cargo run --release --example bruecke -- IN.json OUT.json [DAYS] [N] [pflaster] [bei X Z]
//! Lays a gravel way (or a paved one) over the N-th nearest stretch of brook, near the castle or near X Z, gives what it takes and lets the village build the bridge.
//! A number instead of IN.json is a new valley from that seed; in one with a river the shallows count as brook, too.
//! Without OUT.json it only lists what crosses water there, `bruecke -- IN.json wer HOURS` says who goes over it in that time, and whether anybody walked through a parapet.
//! With `Ochse OUT.json 7` behind it (or Karre, Hand) it stops and saves as soon as one of these is 7 m before a bridge, with `Furt` before the metres before a ford.
use regeln::*;
fn verkehr(w: &mut Welt, stunden: f64, halt: &[String]) {
    let mut war = std::collections::HashSet::new();
    let (mut hindurch, mut drueber) = (0, 0);
    let ende = w.zeit + stunden / 24. * TAG as f64;
    while w.zeit < ende {
        let vorher: Vec<_> = w.leute.iter().map(|l| (l.id, l.ort)).collect();
        w.schritt();
        for (i, b) in w.bruecken().iter().enumerate() {
            let m = [(b.von[0] + b.nach[0]) / 2., (b.von[1] + b.nach[1]) / 2.];
            for l in w.leute.iter().filter(|l| l.drin.is_none() && l.id != 0) {
                let weit = abstand(l.ort, m);
                if weit < b.lang() && b.decke.is_some() {
                    let vor = vorher.iter().find(|(id, _)| *id == l.id).map_or(l.ort, |v| v.1);
                    // The middle line of the parapet itself.
                    let duenn = |(o, dreh, mass): (Ort, f32, Ort)| (o, dreh, [mass[0] - 0.3, 0.02]);
                    if abstand(vor, l.ort) > 0. && b.gelaender().any(|g| weg::kreuzt(vor, l.ort, &duenn(g))) {
                        hindurch += 1;
                        println!("{:.2} Uhr, {:?} {} {:?} {:?} durch das Geländer bei {:.1?}, Ziel {:?}", w.stunde(), l.wer, l.id, l.fuhre, l.haltung, l.ort, l.plan().front());
                    }
                }
                if let [was, aus, rest @ ..] = halt {
                    let vor = rest.last().and_then(|x| x.parse().ok()).unwrap_or(7.);
                    let naeher = vorher.iter().any(|(id, o)| *id == l.id && abstand(*o, m) > weit);
                    if format!("{:?}", l.fuhre) == *was && weit < vor && weit > vor - 0.5 && naeher && b.decke.is_none() == (rest[0] == "Furt") {
                        println!("{:.2} Uhr, {} {:?} vor {:.1} {:.1}", w.stunde(), l.id, l.fuhre, m[0], m[1]);
                        std::fs::write(aus, w.speichern()).unwrap();
                        return;
                    }
                }
                if weit < 0.8 && war.insert((l.id, i)) {
                    drueber += b.decke.is_some() as u32;
                    println!(
                        "{:.2} Uhr, {:?} {} {:?} {:?}, {:?} bei {:.1} {:.1}, Boden {:.2}",
                        w.stunde(),
                        l.wer,
                        l.id,
                        l.fuhre,
                        l.haltung,
                        b.decke,
                        m[0],
                        m[1],
                        w.boden_hoehe(l.ort)
                    );
                } else if weit > 6. {
                    war.remove(&(l.id, i));
                }
            }
        }
    }
    println!("{drueber} über eine Brücke, {hindurch} durch ihr Geländer");
}
fn liste(w: &Welt) {
    for (b, bis) in w.bruecken().iter().map(|b| (*b, 1.)).chain(w.bruecken_im_bau()) {
        let m = [(b.von[0] + b.nach[0]) / 2., (b.von[1] + b.nach[1]) / 2.];
        let dreh = (b.nach[0] - b.von[0]).atan2(b.nach[1] - b.von[1]).to_degrees();
        let tief = (0..=20).map(|i| w.land.y([0, 1].map(|k| b.von[k] + (b.nach[k] - b.von[k]) * i as f32 / 20.))).fold(f32::MAX, f32::min);
        println!(
            "{} bei {:.1} {:.1}, längs {dreh:.0} Grad, {:.1} m lang, Ufer {:.2} {:.2}, Grund {tief:.2}, Wasser {:.2?}, fertig {bis:.2}",
            b.decke.map_or("Furt".into(), |d| format!("{d:?}")),
            m[0],
            m[1],
            b.lang(),
            b.hoch[0],
            b.hoch[1],
            w.land.bachspiegel(m)
        );
    }
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut w = match a[0].parse() {
        Ok(saat) => {
            let mut w = Welt::neu(saat);
            w.offen = wunsch::REIHE.len() - 1;
            w
        }
        _ => Welt::laden(&std::fs::read_to_string(&a[0]).unwrap()).unwrap(),
    };
    if a.len() < 2 {
        return liste(&w);
    }
    if a[1] == "wer" {
        return verkehr(&mut w, a[2].parse().unwrap(), &a[3..]);
    }
    let bei = a.iter().position(|x| x == "bei").map(|i| [1, 2].map(|k| a[i + k].parse().unwrap()));
    let burg = bei.unwrap_or(w.bauten[0].ort);
    let decke = if a.iter().any(|x| x == "pflaster") { Decke::Pflaster } else { Decke::Kies };
    // The shallows of a river: from bank to bank.
    let furten = w.land.wesen.furten.iter().map(|f| ([(f[0] + f[2]) / 2., (f[1] + f[3]) / 2.], [f[1] - f[3], f[2] - f[0]]));
    let mut stellen: Vec<(Ort, Ort)> = w
        .land
        .laeufe
        .iter()
        .flat_map(|l| l.windows(3))
        .map(|q| ([q[1][0], q[1][1]], [q[2][0] - q[0][0], q[2][1] - q[0][1]]))
        .chain(furten)
        .filter(|(p, _)| w.land.gebiete[w.land.gebiet(*p)].eigen)
        .collect();
    stellen.sort_by(|a, b| abstand(a.0, burg).total_cmp(&abstand(b.0, burg)));
    let lager = w.bauten.iter().find(|b| b.art == Art::Lager && b.fertig()).unwrap_or(&w.bauten[0]).id;
    for (x, n) in [(Ware::Bretter, 30), (Ware::Stein, 60)] {
        w.bau_mut(lager).unwrap().einlagern(x, n);
        w.buch.rein[x as usize] += n as i64;
    }
    let zahlen: Vec<f32> = a[2..].iter().take_while(|x| *x != "bei").filter_map(|x| x.parse().ok()).collect();
    let da = stellen.iter().skip(zahlen.get(1).map_or(0, |n| *n as usize)).find(|(p, r)| {
        let l = r[0].hypot(r[1]).max(1e-3);
        let quer = [-r[1] / l, r[0] / l];
        // Out to dry ground on both sides.
        let weit = (8..16).map(|m| m as f32).find(|m| [-m, *m].iter().all(|m| !w.land.nass([p[0] + quer[0] * m, p[1] + quer[1] * m]))).unwrap_or(8.);
        let zug = vec![[p[0] - quer[0] * weit, p[1] - quer[1] * weit], [p[0] + quer[0] * weit, p[1] + quer[1] * weit]];
        matches!(w.befehl(Befehl::Strasse { zuege: vec![zug], decke }), Ok(()) | Err(regeln::bauen::Nein::Luecke))
    });
    println!("{} Stellen am Bach auf eigenem Land, Brücke bei {:?}", stellen.len(), da.map(|x| x.0));
    let ende = w.zeit + zahlen.first().copied().unwrap_or(2.) as f64 * TAG as f64;
    while w.zeit < ende {
        w.schritt();
    }
    liste(&w);
    std::fs::write(&a[1], w.speichern()).unwrap();
}
