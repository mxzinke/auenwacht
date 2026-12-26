//! Raids the rules send by themselves, and what the player hears of them.
//! cargo run --release -p regeln --example ueberfaelle -- STAND.json DAYS [SEEDS] [OUT]
//! OUT: saves the village at a quarter to six on the evening of the first one, as OUT-SEED.json.
use regeln::leute::Rolle;
use regeln::welt::Was;
use regeln::*;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let text = std::fs::read_to_string(&a[0]).unwrap();
    let tage: u32 = a[1].parse().unwrap();
    let saaten: u64 = a.get(2).map_or(1, |x| x.parse().unwrap());
    let faden: Vec<_> = (0..saaten).map(|s| (s, text.clone(), a.get(3).cloned())).map(|(s, t, aus)| std::thread::spawn(move || lauf(s, &t, tage, aus))).collect();
    for f in faden {
        println!("{}", f.join().unwrap());
    }
}
fn lauf(saat: u64, text: &str, tage: u32, aus: Option<String>) -> String {
    let mut w = Welt::laden(text).unwrap();
    w.zufall = Zufall(0x9e37_79b9_7f4a_7c15u64.wrapping_mul(saat + 1) | 1);
    (0..8).for_each(|_| _ = w.zufall.zahl());
    let bis = w.tag() + tage;
    let mut gelesen = w.gemeldet;
    let mut abend = String::new();
    let mut o = format!("== Saat {saat}\n");
    let mut bekannt: Vec<u32> = w.banden.iter().map(|b| b.id).collect();
    let mut gespeichert = false;
    while w.tag() < bis {
        w.schritt();
        if aus.is_some() && !gespeichert && (17.74..17.76).contains(&w.stunde()) {
            abend = w.speichern();
        }
        for b in w.banden.iter().filter(|b| b.lager.is_none() && !b.dieb && !bekannt.contains(&b.id)) {
            let wachen = w.dorf().filter(|m| w.ist_wache(m)).count();
            let hin = w.dorf().map(|m| abstand(m.ort, b.start)).fold(f32::MAX, f32::min);
            o += &format!(
                "Tag {} {:.2} BANDE {} mit {} Köpfen, Wachen {wachen}, Ring zu {}, nächster Mensch {hin:.0} m, ruht {}\n",
                w.tag(),
                w.stunde(),
                b.id,
                b.koepfe,
                w.ring.zu,
                b.ruht()
            );
            if let (Some(p), false) = (&aus, gespeichert) {
                std::fs::write(format!("{p}-{saat}.json"), &abend).unwrap();
                gespeichert = true;
            }
        }
        for b in &w.banden {
            if !bekannt.contains(&b.id) {
                bekannt.push(b.id);
            }
        }
        let neu = (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize;
        gelesen = w.gemeldet;
        for m in w.meldungen.iter().skip(w.meldungen.len() - neu) {
            if matches!(
                m.was,
                Was::Raeuber(_)
                    | Was::Leiter(_)
                    | Was::Ueberstanden(..)
                    | Was::Sieg(_)
                    | Was::Verwundet(_)
                    | Was::Truhe(_)
                    | Was::Geraubt(..)
                    | Was::Abgeblasen
                    | Was::Zurueck(..)
                    | Was::Verloren(..)
                    | Was::Abgezogen(_)
                    | Was::Feuerschein(_)
                    | Was::Bruch(_)
                    | Was::Brand(_)
                    | Was::Tot(..)
            ) {
                let da = w.leute.iter().filter(|x| matches!(x.rolle, Rolle::Raeuber(b) if w.banden.iter().any(|y| y.id == b && y.lager.is_none())) && x.tot.is_none()).count();
                o += &format!("  Tag {} {:.2} {:?}  ({da} Räuber da)\n", w.tag(), w.stunde(), m.was);
            }
        }
    }
    o
}
