//! The church in a grown town, played on by the careful stand-in: cargo run --release --example kirche -- STAND|SEED [days] [folder]
//! What it costs, how long each part takes, who works there. With a folder it keeps the town in the choir, with the scaffold at the tower, and done.
//! TALER=n puts so many into the chest first. ZEILE=1 one line a day.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::kirche::Abschnitt as A;
use regeln::*;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    // A number is a seed: the whole story from the first day on.
    let mut w = a[0].parse().map_or_else(|_| Welt::laden(&std::fs::read_to_string(&a[0]).unwrap()).unwrap(), Welt::neu);
    let tage = a.get(1).and_then(|x| x.parse().ok()).unwrap_or(48);
    let zahl = |n: &str| std::env::var(n).ok().and_then(|x| x.parse::<i32>().ok());
    w.taler += zahl("TALER").unwrap_or(0);
    let mut s = spieler::Suche::default();
    s.tuechtig = true;
    println!("Tag {}, {:?}, {} Leute, {} Taler, Vorhaben {:?}, Plätze {:?}", w.tag(), w.rang, w.dorf().count(), w.taler, w.vorhaben(), w.kirchenplaetze());
    if zahl("PLATZ").is_some() {
        w.rang = wunsch::Rang::Stadt;
        let m = w.bauten.iter().find(|b| b.art == Art::Marktplatz).unwrap_or(&w.bauten[0]).ort;
        for r in (16..150).step_by(12) {
            let mut n: std::collections::BTreeMap<String, u32> = Default::default();
            for k in 0..240 {
                let (v, r) = (k as f32 * 2.399, r as f32 + (k % 12) as f32);
                let o = [m[0] + r * v.sin(), m[1] + r * v.cos()];
                let d = (m[0] - o[0]).atan2(m[1] - o[1]);
                *n.entry(format!("{:?}", w.pruefe(Art::Stadtkirche, o, d).err())).or_default() += 1;
            }
            println!("  ab {r} m: {n:?}");
        }
        let uhr = std::time::Instant::now();
        println!(
            "Plätze {:?} in {:.0?}, Markt {m:?}, Ring {}",
            w.kirchenplaetze().iter().map(|p| (p.0, w.drinnen(p.0), abstand(p.0, m))).collect::<Vec<_>>(),
            uhr.elapsed(),
            w.ring.zu
        );
    }
    let (von, zeile) = (w.tag(), std::env::var("ZEILE").is_ok_and(|z| !z.is_empty()));
    let (mut stufe, mut bezahlt, mut seit, mut mus, mut alle, mut fort) = (0, 1, w.zeit, 0., 0., [false; 3]);
    let mut warum: std::collections::BTreeMap<String, u32> = Default::default();
    let mut anfang = None;
    while w.tag() < von + tage {
        let rang = w.rang;
        w.schritt();
        if w.rang != rang {
            println!("Tag {:>3}: {:?}, {} Leute, {} Taler", w.tag(), w.rang, w.dorf().count(), w.taler);
        }
        let takt = (w.zeit * 10.).round() as u64;
        if takt % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
        let Some(b) = w.kirche() else { continue };
        let k = b.kirche.as_ref().unwrap();
        let ab = *anfang.get_or_insert(w.zeit);
        if takt % 50 == 0 && b.kirche_baut() && w.arbeitszeit() {
            for m in w.leute.iter().filter(|m| m.arbeit == Some(b.id)) {
                alle += 1.;
                mus += matches!(m.haltung, Haltung::Stehen | Haltung::Reden | Haltung::Sitzen) as u8 as f32;
            }
            *warum.entry(format!("{:?}{}", w.lage(b.id), if b.kran_ruft() { " Kran" } else { "" })).or_default() += 1;
        }
        let tag = |t: f64| t / TAG as f64;
        if k.bezahlt != bezahlt {
            println!(
                "  bezahlt nach {:.1} Tagen Warten, bisher {} Taler, {:?} (krumm {}, hoch {}, Gesicht {})",
                tag(w.zeit - seit),
                k.gekostet,
                b.abschnitt(),
                k.krumm,
                k.hoch,
                k.gesicht
            );
            (bezahlt, seit) = (k.bezahlt, w.zeit);
        }
        if b.stufe != stufe {
            println!(
                "Tag {:>3} {:05.2}: {:?} steht, {:.1} Tage gebaut, {:.1} seit dem Anfang, müßig {:.0} %, {warum:?}",
                w.tag(),
                w.stunde(),
                k.folge()[stufe as usize],
                tag(w.zeit - seit),
                tag(w.zeit - ab),
                mus * 100. / f32::max(alle, 1.)
            );
            (stufe, seit, mus, alle) = (b.stufe, w.zeit, 0., 0.);
            warum.clear();
        }
        if zeile && takt % 10800 == 0 {
            println!(
                "   {:>3} {:?} {:.2} oben {:.2} da {:.2} {:?} Leute {}/{} von {} frei {} Taler {} Glas {} Eisen {} Stein {} froh {:.2}",
                w.tag(),
                b.abschnitt(),
                b.fortschritt,
                k.oben,
                b.deckel(),
                w.lage(b.id),
                w.haende(b.id),
                b.stellen(),
                w.dorf().count(),
                w.dorf().filter(|m| m.tauglich() && m.arbeit.is_none()).count(),
                w.taler,
                w.bestand(Ware::Glas),
                w.bestand(Ware::Eisen),
                w.bestand(Ware::Stein),
                w.frohe()
            );
        }
        if takt % 10800 == 0 {
            w.bilanz().unwrap();
        }
        let hell = (9. ..15.).contains(&w.stunde());
        for (i, (name, da)) in [
            ("chor", b.abschnitt() == Some(A::Chor) && b.fortschritt > 0.3),
            ("turm", b.abschnitt() == Some(A::Turm) && b.fortschritt > 0.4),
            ("fertig", b.fertig() && k.geruest <= 0.),
        ]
        .into_iter()
        .enumerate()
        {
            if da && hell && !fort[i] && a.len() > 2 {
                fort[i] = true;
                std::fs::write(format!("{}/kirche-{name}.json", a[2]), w.speichern()).unwrap();
            }
        }
    }
    let k = w.kirche().and_then(|b| b.kirche.clone());
    println!("Tag {}, {:?}, {} Leute, {} Taler, {k:?}", w.tag(), w.rang, w.dorf().count(), w.taler);
}
