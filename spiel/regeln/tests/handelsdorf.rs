//! Living by trade pays as well as making everything oneself.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use markt::Gast;
use regeln::{welt::Was, *};

/// A village of so many days with a market square. Nobody but the test writes the list and sets the notches.
fn dorf(tag: u32) -> Welt {
    let mut w = Welt::neu(3);
    let mut s = spieler::Suche::default();
    s.tuechtig = true;
    while w.tag() < tag || w.stunde() < 2. {
        w.schritt();
        if w.takt % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
    }
    (w.ohne_vorfaelle, w.steuer.von_hand, w.kerben) = (true, true, [None; WAREN]);
    if !w.bauten.iter().any(|b| b.art == Art::Marktplatz && b.fertig()) {
        w.stelle_hin(Art::Marktplatz, [-34., 26.], 0.);
    }
    w
}
fn hinein(w: &mut Welt, x: Ware, n: u16) {
    w.bauten[0].lager[x] += n;
    w.buch.rein[x as usize] += n as i64;
}
/// Whoever orders in time pays one price for all of it, whoever buys on the square pays more and more.
#[test]
fn bestelltes_hat_einen_festen_preis() {
    let mut w = dorf(11);
    w.taler = 4000;
    // Nobody but us writes the list.
    w.steuer.von_hand = true;
    w.bestellt = [0; WAREN];
    let tag = (11..40).find(|&t| w.gaeste(t).contains(&Gast::Kornhaendler)).unwrap();
    w.zeit += (tag - 11) as f64 * TAG as f64;
    w.bestellt[Ware::Korn as usize] = 60;
    let ab = w.zeit;
    while !w.haendler.iter().any(|h| h.da && h.gast == Gast::Kornhaendler) {
        w.schritt();
    }
    let h = w.haendler.iter().find(|h| h.gast == Gast::Kornhaendler).unwrap().clone();
    let (fest, frei) = (60 * w.festpreis(&h, Ware::Korn), w.gesamtpreis(&h, Ware::Korn, 60));
    assert!(frei > fest * 4 / 3, "auf dem Platz {frei}, bestellt {fest}");
    while w.bestellt[Ware::Korn as usize] > 0 {
        w.schritt();
        assert!(w.tag() == tag);
    }
    let bezahlt: i32 = w.meldungen.iter().filter(|m| m.zeit > ab).filter_map(|m| if let Was::Geliefert(Ware::Korn, _, t) = m.was { Some(t) } else { None }).sum();
    assert_eq!(bezahlt, fest);
    // Asked for once he stands here, it is haggled over again.
    // Others have been at his flour already: with a regular customer the few sacks left might not move the price.
    let h = w.haendler.iter_mut().find(|h| h.gast == Gast::Kornhaendler).unwrap();
    h.gehandelt[Ware::Mehl as usize] -= 16;
    let h = h.clone();
    let n = h.wagen[Ware::Mehl].min(16);
    let (teuer, mehl) = (w.gesamtpreis(&h, Ware::Mehl, n), w.festpreis(&h, Ware::Mehl) * n as i32);
    assert!(teuer > mehl, "{n} Mehl für {teuer}, bestellt {mehl}");
    let vorher = w.taler;
    w.bestellt[Ware::Mehl as usize] = n;
    while w.bestellt[Ware::Mehl as usize] > 0 {
        w.schritt();
        assert!(w.tag() == tag);
    }
    assert_eq!(vorher - w.taler, teuer);
    w.bilanz().unwrap();
}
/// Goods for the dealers go by cart and before anything that can wait until tomorrow.
#[test]
fn der_karren_faehrt_zum_haendler() {
    use leute::{Fuhre, Tun, Wirkung};
    let mut w = dorf(15);
    if !w.bauten.iter().any(|b| b.art == Art::Karrenschuppen && b.fertig()) {
        // Some villages get theirs a few days later.
        w.offen = w.offen.max(wunsch::REIHE.iter().position(|a| *a == Art::Karrenschuppen).unwrap() + 1);
        let ort =
            (0..400).map(|k| (k as f32 * 2.4, 12. + 0.1 * k as f32)).map(|(a, r)| [r * a.sin(), r * a.cos()]).find(|&p| w.pruefe(Art::Karrenschuppen, p, 0.).is_ok()).unwrap();
        w.stelle_hin(Art::Karrenschuppen, ort, 0.);
    }
    // Off to a far building site at eight, a cart is not back before two: the shed opens with the market.
    let schuppen: Vec<u32> = w.bauten.iter().filter(|b| b.art == Art::Karrenschuppen).map(|b| b.id).collect();
    schuppen.iter().for_each(|&b| w.befehl(Befehl::Betrieb(b, bauen::Betrieb::Steht)).unwrap());
    while !w.haendler.iter().any(|h| h.da) {
        w.schritt();
    }
    schuppen.iter().for_each(|&b| w.befehl(Befehl::Betrieb(b, bauen::Betrieb::Bedarf)).unwrap());
    // Work is given out once a second.
    for _ in 0..20 {
        w.schritt();
    }
    // The shed was shut, so its people are strolling at the far end of the valley. Here they stand at its door.
    let tuer = w.bauten.iter().find(|b| schuppen.contains(&b.id)).unwrap().tuer();
    for (i, m) in w.leute.iter_mut().filter(|m| m.arbeit.is_some_and(|a| schuppen.contains(&a)) && m.traegt.is_none()).enumerate() {
        (m.ort, m.drin, m.seit) = ([tuer[0] + i as f32, tuer[1]], None, 0.);
        m.plan.clear();
        m.pfad.clear();
    }
    // More than bare hands get there in a morning, and dealers who never have enough.
    let waren = [Ware::Bier, Ware::Fisch, Ware::Korn, Ware::Bretter];
    waren.iter().for_each(|&x| w.kerben[x as usize] = Some(4));
    let (mut verkauft, mut karren, mut gelesen) = (0, false, w.gemeldet);
    while w.stunde() < 17. {
        for h in &mut w.haendler {
            (h.taler, h.gehandelt) = (400, Default::default());
        }
        // An errand for the Christmas market may keep the carters until ten: bare hands must not have emptied the store by then.
        for x in waren {
            if w.bestand(x) < 60 {
                hinein(&mut w, x, 60);
            }
        }
        // While the shed was shut they may have taken a stall for the day.
        let fahrer: Vec<u32> = w.leute.iter().filter(|m| m.arbeit.is_some_and(|a| schuppen.contains(&a))).map(|m| m.id).collect();
        w.staende.retain(|s| s.wer.is_none_or(|i| !fahrer.contains(&i)));
        w.schritt();
        for m in w.leute.iter().filter(|m| m.fuhre == Fuhre::Karre) {
            if let Some(Tun::Tu(_, _, Wirkung::Verkauf(_, x, n))) = m.plan.front() {
                karren |= *n > x.last();
            }
        }
        for m in w.meldungen.iter().rev().take((w.gemeldet - gelesen) as usize) {
            if let Was::Verkauf(_, n, _) = m.was {
                verkauft += n;
            }
        }
        gelesen = w.gemeldet;
    }
    w.bilanz().unwrap();
    assert!(karren, "kein Karren mit mehr als einer Traglast beim Händler");
    assert!(verkauft >= 10, "nur {verkauft} Stück verkauft");
}
/// A proper order brings the corn dealer out of turn, a sack or two does not.
#[test]
fn fuer_eine_grosse_bestellung_kommt_er_extra() {
    let mut w = dorf(5);
    w.bestellt = [0; WAREN];
    let bald = |w: &Welt, t: u32| (t..t + markt::SPANNE).any(|t| w.gaeste(t).contains(&Gast::Kornhaendler));
    let ohne = (w.tag() + 1..60).find(|&t| w.gaeste(t).len() < 2 && !bald(&w, t)).unwrap();
    w.zeit = (ohne as f64 - 1. + 0.5) * TAG as f64;
    w.haendler.clear();
    w.bestellt[Ware::Korn as usize] = 4;
    assert!(!w.gaeste(ohne).contains(&Gast::Kornhaendler));
    let (vorher, n) = (w.gaeste(ohne + 1), w.gaeste(ohne).len());
    w.bestellt[Ware::Korn as usize] = 30;
    assert!(w.gaeste(ohne).contains(&Gast::Kornhaendler), "{:?}", w.gaeste(ohne));
    assert_eq!(w.bringt_wann(Ware::Korn), Some((ohne, Gast::Kornhaendler)));
    assert_eq!(w.gaeste(ohne + 1), vorher, "nur der nächste Tag ändert sich");
    w.bestellt[Ware::Korn as usize] = 0;
    assert_eq!(w.gaeste(ohne).len(), n);
}
/// The pedlar at the gate opens in every valley, whatever has been built where he wanted to stand.
#[test]
fn der_kraemer_macht_am_tor_auf() {
    for saat in [1, 6, 13] {
        let mut w = Welt::neu(saat);
        let mut s = spieler::Suche::default();
        let tag = (0..markt::SPANNE).find(|&t| w.haendlertag(t)).expect("einmal in vier Tagen");
        while w.tag() < tag || w.stunde() < 10. {
            w.schritt();
            if w.takt % 100 == 0 {
                spieler::regiere(&mut w, &mut s);
            }
        }
        assert!(w.haendler.iter().any(|h| h.da), "Saat {saat}: der Krämer läuft noch um das Tor");
    }
}
/// Three good markets make a regular customer, and he gets rid of more before the price falls.
#[test]
fn stammkunden_werden_mehr_los() {
    let mut w = Welt::neu(3);
    let g = Gast::Salzfuhrmann;
    let vorher = w.stufe(g, Ware::Bier);
    w.kundschaft[g as usize] = 130.;
    assert_eq!((w.stammkunde(g), w.stufe(g, Ware::Bier)), (2, vorher + 4));
    assert_eq!(w.stammkunde(Gast::Kraemer), 0, "die anderen kennen uns noch nicht");
}
/// Two years by trade: bought bread on the table and nobody hungry. A single valley says little: between every eighth and every
/// third one needs longer or has bad luck, under any rules. So it takes six: four have to do well, and two of those become a town.
/// A few suppers late in two years are bad luck, not famine.
#[test]
fn ein_dorf_lebt_vom_handel() {
    let lebt = |saat| {
        let mut w = Welt::neu(saat);
        let mut s = spieler::Suche::default();
        (s.tuechtig, s.handel) = (true, true);
        let (mut hunger, mut stunde) = (0, 99);
        while w.tag() < 2 * kalender::JAHR {
            w.schritt();
            if w.takt % 100 == 0 {
                spieler::regiere(&mut w, &mut s);
            }
            if w.stunde() as u32 != stunde {
                stunde = w.stunde() as u32;
                hunger += w.haushalte.iter().filter(|h| h.hunger >= 1.).count();
            }
        }
        w.bilanz().unwrap();
        let kunde = w.kundschaft.iter().any(|k| *k >= 60.);
        (
            hunger <= 150 && w.rang >= wunsch::Rang::Marktflecken && kunde,
            w.rang >= wunsch::Rang::Stadt,
            format!("Tal {saat}: {hunger} Hungerstunden, {:?} mit {} Leuten, Kundschaft {:?}", w.rang, w.einwohner(), w.kundschaft),
        )
    };
    let alle: Vec<(bool, bool, String)> = std::thread::scope(|s| [4, 5, 6, 7, 8, 9].map(|i| s.spawn(move || lebt(i))).map(|t| t.join().unwrap()).into());
    assert!(alle.iter().filter(|a| a.0).count() >= 4 && alle.iter().filter(|a| a.0 && a.1).count() >= 2, "{alle:#?}");
}
