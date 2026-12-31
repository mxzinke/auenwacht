//! ZEIGE=Zaun prints every case of that kind, DREHT=1 the last steps of whoever turned on the spot.
//! What an eye close by would stumble over in one day, counted: beobachte SAVE.json ...
#[path = "../pruefer.rs"]
mod pruefer;
use regeln::*;

/// KARTE="X Z R" draws the fields around a place: . free, # closed, z fence, H house, and lists what stands there.
fn karte(w: &Welt, k: &[f32]) {
    let zaeune = w.zaeune();
    for j in 0..=(2. * k[2]) as i32 {
        let zeile: String = (0..=(2. * k[2]) as i32)
            .map(|i| {
                let p = [(k[0] - k[2] + i as f32).floor() + 0.5, (k[1] - k[2] + j as f32).floor() + 0.5];
                let zaun = zaeune.iter().any(|z| weg::kreuzt([p[0] - 0.35, p[1]], [p[0] + 0.35, p[1]], z) || weg::kreuzt([p[0], p[1] - 0.35], [p[0], p[1] + 0.35], z));
                match (w.karte_frei(p), zaun) {
                    (_, true) => 'z',
                    (true, _) => '.',
                    _ if w.bauten.iter().any(|b| !b.art.offen() && b.drin(p, 0.)) => 'H',
                    _ => '#',
                }
            })
            .collect();
        println!("{:6.1} {zeile}", (k[1] - k[2] + j as f32).floor() + 0.5);
    }
    for b in w.bauten.iter().filter(|b| abstand(b.ort, [k[0], k[1]]) < k[2] * 1.4) {
        println!("{} {:?} {:.1?} dreh {:.2} tür {:.1?}", b.id, b.art, b.ort, b.dreh, b.tuer());
    }
}

fn main() {
    for datei in std::env::args().skip(1) {
        let Ok(mut w) = Welt::laden(&std::fs::read_to_string(&datei).unwrap()) else { continue };
        while !(6. ..6.1).contains(&w.stunde()) {
            w.schritt();
        }
        if let Ok(k) = std::env::var("KARTE") {
            karte(&w, &k.split_whitespace().map(|x| x.parse().unwrap()).collect::<Vec<f32>>());
            continue;
        }
        let folge = std::env::var("FOLGE").ok().and_then(|f| f.split_once(' ').map(|(a, b)| (a.parse::<u32>().unwrap(), b.parse::<f32>().unwrap())));
        let mut p = pruefer::Pruefer::default();
        p.zeige = std::env::var("ZEIGE").unwrap_or_default();
        p.dreht = std::env::var("DREHT").is_ok();
        while w.stunde() < 23. && w.stunde() >= 5.9 {
            w.schritt();
            p.schritt(&w);
            // FOLGE="ID HOUR": every tick of one person for eight seconds.
            if let Some((id, h)) = &folge
                && (*h..h + 0.267).contains(&w.stunde())
                && let Some(m) = w.leute.iter().find(|m| m.id == *id)
            {
                println!(
                    "{:.3}h {:.2?} blick {:.2} v {:.2} stau {} weicht {:.2} {:?} plan {:?} pfad {:.1?}",
                    w.stunde(),
                    m.ort,
                    m.blick,
                    m.tempo,
                    m.stau(),
                    m.weicht(),
                    m.haltung,
                    m.plan().iter().take(2).collect::<Vec<_>>(),
                    m.pfad()
                );
            }
        }
        println!("## {} – {} Leute, {} Personensekunden draußen\n{}", datei.rsplit('/').next().unwrap(), w.dorf().count(), p.sekunden, p.bericht());
    }
}
