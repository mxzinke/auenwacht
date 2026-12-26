//! cargo run --release --example bruecke -- IN.json OUT.json [days]
//! Lays a gravel way over the nearest stretch of brook, gives what it takes and lets the village build the bridge.
use regeln::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut w = Welt::laden(&std::fs::read_to_string(&a[0]).unwrap()).unwrap();
    let burg = w.bauten[0].ort;
    let mut stellen: Vec<(Ort, Ort)> = w
        .land
        .laeufe
        .iter()
        .flat_map(|l| l.windows(3))
        .map(|q| ([q[1][0], q[1][1]], [q[2][0] - q[0][0], q[2][1] - q[0][1]]))
        .filter(|(p, _)| w.land.gebiete[w.land.gebiet(*p)].eigen)
        .collect();
    stellen.sort_by(|a, b| abstand(a.0, burg).total_cmp(&abstand(b.0, burg)));
    let lager = w.bauten.iter().find(|b| b.art == Art::Lager && b.fertig()).unwrap_or(&w.bauten[0]).id;
    for (x, n) in [(Ware::Bretter, 30), (Ware::Stein, 60)] {
        w.bau_mut(lager).unwrap().lager[x] += n;
        w.buch.rein[x as usize] += n as i64;
    }
    let da = stellen.iter().find(|(p, r)| {
        let l = r[0].hypot(r[1]).max(1e-3);
        let quer = [-r[1] / l, r[0] / l];
        let zug = vec![[p[0] - quer[0] * 8., p[1] - quer[1] * 8.], [p[0] + quer[0] * 8., p[1] + quer[1] * 8.]];
        matches!(w.befehl(Befehl::Strasse { zuege: vec![zug], decke: Decke::Kies }), Ok(()) | Err(regeln::bauen::Nein::Luecke))
    });
    println!("{} Stellen am Bach auf eigenem Land, Brücke bei {:?}", stellen.len(), da.map(|x| x.0));
    let ende = w.zeit + a.get(2).and_then(|x| x.parse::<f32>().ok()).unwrap_or(2.) as f64 * TAG as f64;
    while w.zeit < ende {
        w.schritt();
    }
    println!("fertige Brücken {}, im Bau {}", w.bruecken().len(), w.bruecken_im_bau().len());
    std::fs::write(&a[1], w.speichern()).unwrap();
}
