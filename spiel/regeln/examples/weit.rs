//! The far quarry of FAHRPLAN 140, trip by trip: weit HAND|KARRE [SEED]
use regeln::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut w = Welt::neu(a.get(2).map_or(2, |s| s.parse().unwrap()));
    w.ohne_vorfaelle = true;
    let fern = [120.972664, 85.50754];
    let id = w.stelle_hin(Art::Steinbruch, fern, 0.);
    w.befehl(Befehl::Betrieb(id, bauen::Betrieb::Immer)).unwrap();
    if a[1] == "KARRE" {
        w.stelle_hin(Art::Karrenschuppen, [16., -15.], 0.);
    }
    let mut alt = std::collections::HashMap::new();
    let mut voll = 0;
    while w.tag() < 4 {
        w.schritt();
        if (w.zeit * 10.).round() as u64 % 10 == 0 {
            voll += (w.lage(id) == Lage::Voll) as u32;
        }
        for m in w.dorf() {
            if let Some((Ware::Stein, n)) = m.traegt {
                let e = alt.entry(m.id).or_insert((w.zeit, m.ort, 0f32, 0u32));
                e.2 += m.tempo * SCHRITT;
                e.3 += (m.tempo < 0.2) as u32;
                let _ = n;
            } else if let Some((z, o, s, st)) = alt.remove(&m.id) {
                println!(
                    "Tag {} {:.1}h {} {:?}: {:.0} s, {s:.0} m, steht {:.0} s, Luftlinie {:.0}",
                    w.tag(),
                    w.stunde(),
                    m.name,
                    m.fuhre,
                    w.zeit - z,
                    st as f32 * 0.1,
                    abstand(o, m.ort)
                );
            }
        }
    }
    let da: u32 = w.bauten.iter().filter(|b| b.art.lager()).map(|b| b.lager[Ware::Stein] as u32).sum();
    println!("voll {voll} s, im Bruch {:?}, im Lager {da}", w.bau(id).unwrap().lager[Ware::Stein]);
}
