//! What the winter asks: every occasion has real ways, each way ends, silence is allowed, and there is always something to do.
#[path = "hilfe/altstadt.rs"]
mod altstadt;
use regeln::welt::Was;
use regeln::winterlage::{ANLAESSE, Folge, Lage, Ordnung, Ration, ZUGLEICH, anlass};
use regeln::*;
use std::collections::BTreeMap;

/// The old town on the evening before winter, with full stores.
fn stadt() -> Welt {
    let mut w = Welt::laden(&altstadt::geschrieben().to_string()).unwrap();
    w.zeit = (kalender::im_jahre(w.jahr(), kalender::WINTER) as f64 + 0.25) * TAG as f64;
    for (x, n) in [(Ware::Brot, 60), (Ware::Fisch, 60), (Ware::Kohl, 150), (Ware::Brennholz, 250), (Ware::Korn, 40), (Ware::Stamm, 30)] {
        w.bauten[0].einlagern(x, n);
        w.buch.rein[x as usize] += n as i64;
    }
    w
}
fn stunde(w: &mut Welt) {
    let ab = w.zeit;
    while w.zeit < ab + TAG as f64 / 24. {
        w.schritt();
    }
}

#[test]
fn jeder_anlass_hat_zwei_wege_und_jeder_weg_seinen_preis() {
    for a in &ANLAESSE {
        assert!(a.wege.len() >= 2 && a.frist >= 4., "{:?}", a.lage);
        for w in a.wege {
            let kostet = w.haende > 0 || w.ware.is_some() || w.taler > 0;
            let last = w.folgen.iter().any(|f| match *f {
                Folge::Waldruhe(_) | Folge::Trennt | Folge::Borgt | Folge::Rueckt => true,
                Folge::Dorf(n) | Folge::Haus(n) => n < 0.,
                _ => false,
            });
            assert!(kostet || last, "{:?}: ein Weg umsonst", a.lage);
        }
        assert_eq!(anlass(a.lage).lage, a.lage);
    }
}

#[test]
fn im_winter_gibt_es_den_ganzen_tag_etwas_zu_entscheiden() {
    let mut w = stadt();
    let _ = w.befehl(Befehl::Winterordnung(Ordnung { zusammen: true, ..Default::default() }));
    let ende = w.tag() + 5;
    let (mut offen, mut wach, mut leer, mut laengste, mut bekannt) = (0, 0, 0, 0, BTreeMap::<Lage, (u32, u32)>::new());
    let (mut gesehen, mut geklappt, mut gelesen) = (0, 0, w.gemeldet);
    while w.tag() < ende {
        stunde(&mut w);
        w.bilanz().unwrap();
        assert!(w.winterlagen().iter().filter(|o| o.wahl.is_none()).count() <= ZUGLEICH);
        if (8. ..20.).contains(&w.stunde()) {
            wach += 1;
            leer = if w.winterlagen().is_empty() { leer + 1 } else { 0 };
            offen += (leer == 0) as u32;
            laengste = laengste.max(leer);
        }
        // Each time another way, as soon as it has stood for an hour.
        for o in w.winterlagen().to_vec().into_iter().filter(|o| o.wahl.is_none()) {
            let n = anlass(o.lage).wege.len() as u8;
            let z = bekannt.entry(o.lage).or_default();
            if let Some(k) = (0..n).map(|k| (k + z.0 as u8) % n).find(|&k| w.winterweg_geht(&o, k)) {
                w.befehl(Befehl::Winterweg(o.id, k)).unwrap();
                assert!(w.befehl(Befehl::Winterweg(o.id, k)).is_err(), "zweimal entschieden");
                *z = (z.0 + 1, z.1);
                gesehen += 1;
            }
        }
        let neu = (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize;
        gelesen = w.gemeldet;
        geklappt += w.meldungen.iter().rev().take(neu).filter(|m| matches!(m.was, Was::Winter(_, Some(_)))).count();
    }
    println!("offen in {offen} von {wach} Stunden, längste Pause {laengste} h, entschieden {gesehen}, geklappt {geklappt}, {bekannt:?}");
    assert!(bekannt.len() >= 6, "{bekannt:?}");
    assert!(offen * 10 >= wach * 7, "nur in {offen} von {wach} Stunden");
    assert!(geklappt * 10 >= gesehen * 8, "{geklappt} von {gesehen} sind gelungen");
}

#[test]
fn wer_schweigt_verliert_nur_was_die_lage_kostet() {
    let mut w = stadt();
    let (ende, leute) = (w.tag() + 3, w.dorf().count());
    let mut versaeumt = 0;
    let mut gelesen = w.gemeldet;
    while w.tag() < ende {
        stunde(&mut w);
        w.bilanz().unwrap();
        let neu = (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize;
        gelesen = w.gemeldet;
        versaeumt += w.meldungen.iter().rev().take(neu).filter(|m| matches!(m.was, Was::Winter(_, None))).count();
        assert!(w.steht.is_none(), "das Spiel wartet auf eine Antwort");
    }
    println!("versäumt {versaeumt}, Leute {leute} -> {}", w.dorf().count());
    assert!(versaeumt > 0);
    assert!(w.dorf().count() * 20 >= leute * 19, "Schweigen allein kostet niemanden das Leben");
}

#[test]
fn offene_anlaesse_ueberstehen_das_speichern() {
    let mut w = stadt();
    while w.winterlagen().is_empty() {
        stunde(&mut w);
    }
    let _ = w.befehl(Befehl::Winterordnung(Ordnung { ration: Ration::Knapp, halle: true, ..Default::default() }));
    let mut b = Welt::laden(&w.speichern()).unwrap();
    assert_eq!((b.winterordnung(), b.winterlagen().len(), b.speichern()), (w.winterordnung(), w.winterlagen().len(), w.speichern()));
    let o = b.winterlagen()[0].clone();
    if let Some(k) = (0..anlass(o.lage).wege.len() as u8).find(|&k| b.winterweg_geht(&o, k)) {
        b.befehl(Befehl::Winterweg(o.id, k)).unwrap();
        // Also while they are on their way.
        let mut c = Welt::laden(&b.speichern()).unwrap();
        (0..6).for_each(|_| stunde(&mut c));
        assert!(c.winterlagen().iter().all(|x| x.id != o.id), "bleibt ewig offen");
    }
}

#[test]
fn zusammenruecken_spart_holz_und_endet_im_fruehling() {
    let mut w = stadt();
    let allein = w.heizbedarf();
    // The sheet promises something for it beforehand, as long as there is too little.
    let (jetzt, dann) = (w.winteraussicht(), w.winteraussicht_bei(Ordnung { zusammen: true, ..Default::default() }));
    println!("Holz {:.2} d, zusammen {:.2} d von {:.2}", jetzt.holz, dann.holz, jetzt.winter);
    assert!(dann.holz > jetzt.holz || jetzt.holz >= jetzt.winter);
    w.befehl(Befehl::Winterordnung(Ordnung { zusammen: true, ration: Ration::Knapp, ..Default::default() })).unwrap();
    while w.stunde() < 17. {
        stunde(&mut w);
    }
    let zu: Vec<_> = w.haushalte.iter().filter_map(|h| Some((h.id, h.unter?))).collect();
    let (_, zusammen) = (allein, w.winteraussicht());
    println!("{} von {} Familien sind umgezogen, Holz {:.1} d", zu.len(), w.haushalte.len(), zusammen.holz);
    assert!(zu.len() >= 4);
    for (h, b) in &zu {
        assert_eq!(w.heim(*h), *b);
        // Nobody moves in with somebody who has moved himself, and no house is packed to the roof.
        assert!(w.haushalte.iter().any(|x| x.haus == Some(*b) && x.unter.is_none()));
        let koepfe = w.dorf().filter(|m| w.heim(m.haushalt) == *b).count();
        assert!(koepfe <= leben::BETTEN + 2, "{koepfe} in einem Haus");
    }
    let fruehling = kalender::naechster(w.tag(), 0);
    w.zeit = (fruehling as f64 + 0.2) * TAG as f64;
    (0..3).for_each(|_| stunde(&mut w));
    assert!(w.haushalte.iter().all(|h| h.unter.is_none()));
    assert_eq!(w.winterordnung(), Ordnung { ration: Ration::Knapp, ..Default::default() });
}

#[test]
fn halbe_schuesseln_strecken_den_vorrat() {
    // What leaves the stores counts, spoilt fish too: of what nobody eats some goes bad. So it is less than the bowl says.
    let gegessen = |r: Ration| {
        let mut w = stadt();
        w.ohne_vorfaelle = true;
        w.befehl(Befehl::Winterordnung(Ordnung { ration: r, ..Default::default() })).unwrap();
        let weg = |w: &Welt| Ware::ESSEN.iter().map(|&x| w.buch.raus[x as usize]).sum::<i64>();
        let (ab, ende) = (weg(&w), w.tag() + 5);
        while w.tag() < ende {
            stunde(&mut w);
        }
        ((weg(&w) - ab) as f32, w.haushalte.len() as f32)
    };
    let ((voll, familien), (knapp, _), (not, _)) = std::thread::scope(|s| {
        let v = [Ration::Voll, Ration::Knapp, Ration::Not].map(|r| s.spawn(move || gegessen(r)));
        let [a, b, c] = v.map(|x| x.join().unwrap());
        (a, b, c)
    });
    println!("voll {voll}, knapp {knapp}, Not {not}");
    assert!(voll - knapp > 0.6 * familien && voll - not > 1.5 * familien, "{voll} {knapp} {not}, {familien} Familien");
}

#[test]
fn ohne_mueller_zaehlt_nur_das_mehl_ohne_baecker_beides_nicht() {
    use bauen::Betrieb;
    let mut w = Welt::neu(2);
    w.zeit = kalender::naechster(0, kalender::WINTER) as f64 * TAG as f64;
    let m = w.stelle_hin(Art::Muehle, [28., 24.], 0.);
    let b = w.stelle_hin(Art::Backstube, [36., 24.], 0.);
    w.leute[1].arbeit = Some(b);
    let tage = |w: &Welt| [w.winteraussicht().essen, w.essen_mit_korn()];
    let vorher = tage(&w);
    w.bauten[0].einlagern(Ware::Korn, 12);
    w.buch.rein[Ware::Korn as usize] += 12;
    assert_eq!(tage(&w), vorher);
    w.bauten[0].einlagern(Ware::Mehl, 6);
    w.buch.rein[Ware::Mehl as usize] += 6;
    let mehl = tage(&w);
    assert!((0..2).all(|i| mehl[i] > vorher[i]));
    w.leute[2].arbeit = Some(m);
    assert!((0..2).all(|i| tage(&w)[i] > mehl[i]));
    w.befehl(Befehl::Betrieb(m, Betrieb::Steht)).unwrap();
    assert_eq!(tage(&w), mehl);
    w.befehl(Befehl::Betrieb(b, Betrieb::Steht)).unwrap();
    assert_eq!(tage(&w), vorher);
    w.bilanz().unwrap();
}
