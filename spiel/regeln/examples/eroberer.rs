//! A good player who wants his neighbour's village: how early, how many people, how it ends, and what comes of it.
//! cargo run --profile proben -p regeln --example eroberer [day] [lands] [first seed]
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::herrschaft::eroberung::Siegwahl;
use regeln::herrschaft::rotte::{Klick, Rottenbefehl, Truppenart};
use regeln::herrschaft::{Kunde, Seite};
use regeln::welt::Was;
use regeln::*;

fn lauf(saat: u64, tag: u32) -> (String, [f32; 5]) {
    let mut w = Welt::gross(saat);
    w.sitze_beziehen(false);
    let mut s = spieler::Suche::default();
    s.tuechtig = true;
    let mut n = 0u64;
    let mut schritt = |w: &mut Welt, s: &mut spieler::Suche| {
        w.schritt();
        n += 1;
        if n.is_multiple_of(10) {
            spieler::regiere(w, s);
        }
    };
    while w.tag() < tag || w.stunde() < 7. || w.alarm() {
        schritt(&mut w, &mut s);
        if w.tag() > tag + 3 {
            break;
        }
    }
    let mut aus = format!("Saat {saat}, Tag {}: {} Leute, {} Taler, {} Waffen frei", w.tag(), w.einwohner(), w.taler, w.freie_waffen());
    // Whatever is missing he buys: nobody goes to war with forks.
    let kopf = w.aufgebot().len().min(20);
    let kauf = (kopf as u16).saturating_sub(w.freie_waffen());
    let kostet = kauf as i32 * Ware::Waffen.wert();
    let kauf = if kostet <= w.taler { kauf } else { (w.taler / Ware::Waffen.wert()) as u16 };
    w.taler -= kauf as i32 * Ware::Waffen.wert();
    let burg = w.bauten[0].id;
    w.bau_mut(burg).unwrap().einlagern(Ware::Waffen, kauf);
    w.buch.rein[Ware::Waffen as usize] += kauf as i64;
    let da = (kopf as u16).min(w.freie_waffen()) as usize;
    let mut rotten = vec![];
    for k in 0..da / 4 {
        let zahl = (da - 10 * k).min(10);
        if zahl >= 4 && 10 * k < da && w.befehl(Befehl::Rotte(Rottenbefehl::Aufstellen { art: Truppenart::Spiess, zahl: zahl as u8, zwang: u8::MAX })).is_ok() {
            rotten.push(w.unsere_rotten().last().unwrap().id);
        }
    }
    let ziel = w.herrschaften.liste.iter().max_by(|a, b| w.aussicht_gegen(&rotten, a.nr).total_cmp(&w.aussicht_gegen(&rotten, b.nr))).unwrap().nr;
    let h = w.herrschaft(ziel).unwrap();
    let aussicht = w.aussicht_gegen(&rotten, ziel);
    aus += &format!("; {da} Spieße gegen {} ({} im Heer, Mauer {}), Aussicht {aussicht:.2}", h.name, h.buch.heer(), h.buch.mauer);
    let mut erg = [1., aussicht, 0., 0., 0.];
    if rotten.is_empty() {
        return (aus + ": zu wenig Leute", erg);
    }
    for _ in 0..3000 {
        schritt(&mut w, &mut s);
    }
    let tor = w.herrschaft(ziel).unwrap().dorf.bauten[0].id;
    for r in &rotten {
        if let Err(e) = w.befehl(Befehl::Rotte(Rottenbefehl::Ziel(*r, Klick::Bau(tor)))) {
            aus += &format!(" {e:?}");
        }
    }
    let (t, tot) = (w.zeit, w.leute.iter().filter(|m| m.tot().is_some() && m.rolle == leute::Rolle::Dorf).count());
    let mut kontakt = None;
    let ende = (0..12000).find(|_| {
        schritt(&mut w, &mut s);
        if w.feindlich(ziel) {
            kontakt.get_or_insert(w.zeit);
        }
        w.herrschaft(ziel).unwrap().besiegt || w.unsere_rotten().filter(|r| rotten.contains(&r.id)).all(|r| !r.im_dienst())
    });
    let sieg = w.herrschaft(ziel).unwrap().besiegt;
    let tote = w.leute.iter().filter(|m| m.tot().is_some() && m.rolle == leute::Rolle::Dorf).count().saturating_sub(tot);
    aus += &format!(
        "; Kontakt nach {:.0} s, {} nach {:.0} s, {tote} Tote bei uns, Heer dort {}",
        kontakt.map_or(0., |k| k - t),
        if sieg { "Sieg" } else { "kein Sieg" },
        ende.unwrap_or(12000) as f32 * SCHRITT,
        w.herrschaft(ziel).unwrap().buch.heer()
    );
    if ende.is_none() {
        let h = w.herrschaft(ziel).unwrap();
        aus += &format!("; bedrängt {:.0}, vor Ort {:?}, ihr Platz {:?}", h.bedraengt, w.besatzung(ziel), h.platz.mitte());
        for r in w.unsere_rotten().filter(|r| rotten.contains(&r.id)) {
            aus += &format!(", {:?} {:?} bei {:?} nach {:?}", r.stand, r.auftrag, w.rottenmitte(r), r.platz);
        }
        let ihre: Vec<_> = w.herrschaften.rotten.iter().filter(|r| r.seite == Seite::Herr(ziel)).map(|r| (r.art, r.stand, w.rottenleute(r).count())).collect();
        aus += &format!(", ihre {ihre:?}");
    }
    (erg[2], erg[3]) = (sieg as u8 as f32, tote as f32);
    if sieg {
        w.befehl(Befehl::Siegwort(ziel, Siegwahl::Einnehmen)).unwrap();
        let bis = w.tag() + 9;
        while w.tag() < bis {
            schritt(&mut w, &mut s);
        }
        let v = w.herrschaft(ziel).unwrap().vogtei.clone();
        erg[4] = v.is_some() as u8 as f32;
        let karren = w.meldungen.iter().filter(|m| matches!(m.was, Was::Herrschaft(n, _, Kunde::Abgabe(_)) if n == ziel)).count();
        let gunst: Vec<String> = w.herrschaften.liste.iter().map(|h| format!("{:+.1}", w.gunst_von(h.nr, Seite::Wir))).collect();
        aus += &format!(
            "; 9 Tage später {} (Gärung {:.2}), Besatzung {:?}, {karren} Karren, {} Leute, Gunst {}",
            if v.is_some() { "gehalten" } else { "verloren" },
            v.map_or(1., |v| v.gaerung),
            w.besatzung(ziel),
            w.einwohner(),
            gunst.join(" ")
        );
    }
    w.bilanz().unwrap();
    (aus, erg)
}
fn main() {
    let arg = |k: usize, sonst: u64| std::env::args().nth(k).and_then(|n| n.parse().ok()).unwrap_or(sonst);
    let (tag, n, ab) = (arg(1, 13) as u32, arg(2, 8), arg(3, 9001));
    let mut summe = [0f32; 5];
    std::thread::scope(|s| {
        let faeden: Vec<_> = (ab..ab + n).map(|i| s.spawn(move || lauf(i, tag))).collect();
        for f in faeden {
            let (text, z) = f.join().unwrap();
            println!("{text}");
            (0..5).for_each(|k| summe[k] += z[k]);
        }
    });
    println!(
        "\nTag {tag}, {n} Länder: Aussicht {:.2}, gesiegt {:.0} %, {:.1} Tote je Zug, gehalten {:.0}",
        summe[1] / n as f32,
        100. * summe[2] / n as f32,
        summe[3] / n as f32,
        summe[4]
    );
}
