//! There is a market every day, and people really buy.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{Art::Marktplatz, *};

#[test]
fn auf_dem_markt_wird_gekauft_geschaut_und_geredet() {
    // The valleys know nothing of each other, so each has a thread of its own. From one to the next it is 15 to 42 purchases
    // for a hundred families. Over 31 valleys it is one in three, and seven of them may by chance come out at 24.
    let taeler = 1..=std::env::var("GENAU").ok().and_then(|x| x.parse().ok()).unwrap_or(7);
    let faeden: Vec<_> = taeler.map(|saat| std::thread::spawn(move || sechzig_tage(saat))).collect();
    let (mut kaeufe, mut tage, mut haushalte, mut voll, mut redet, mut gepackt, mut weg, mut eigen) = (vec![], 0, 0, vec![], 0, 0, 0, vec![]);
    for f in faeden {
        let (k, t, h, v, r, g, x, e) = f.join().unwrap();
        eigen.extend(e);
        kaeufe.extend(k);
        voll.extend(v);
        (tage, haushalte, redet, gepackt) = (tage + t, haushalte + h, redet + r, gepackt + g);
        weg += x;
    }
    let summe = kaeufe.iter().sum::<u32>() as usize;
    println!("{tage} Markttage, {summe} Käufe, {haushalte} Haushaltstage, geredet an {redet}, Platz {voll:?}");
    assert!(summe * 5 > haushalte, "one family in five takes something home");
    // The market is on every day now, and on some a hamlet has other things to do.
    assert!(redet * 3 > tage * 2);
    assert!(gepackt > 20, "nur {gepackt} Stände abgebaut");
    // Now and then a seller dies or is called away. In a single valley that is chance.
    assert!(weg * 30 <= gepackt, "{gepackt} Stände abgebaut, {weg} von selbst weg");
    // The fisher's family sells the fish. A single valley has too few such stalls to tell.
    let n = eigen.iter().filter(|x| **x).count();
    println!("{n} von {} Ständen verkauft, wer die Ware auch macht", eigen.len());
    assert!(eigen.len() > 3 && n * 3 >= eigen.len() * 2, "{n} von {}", eigen.len());
}
/// Purchases, market days, households, how full the square was, days with talk, stalls taken down, stalls gone by themselves, whether each was
/// sold from by those who make the goods.
fn sechzig_tage(saat: u64) -> (Vec<u32>, usize, usize, Vec<usize>, usize, usize, usize, Vec<bool>) {
    let (mut kaeufe, mut tage, mut haushalte, mut voll, mut redet) = (vec![], 0, 0, vec![], 0);
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    let (mut vorher, mut meiste, mut worte) = (0, 0, 0);
    let (mut stehen, mut gepackt, mut weg): (Vec<(Ort, Option<u32>)>, _, _) = (vec![], 0, 0);
    let mut eigen: Vec<bool> = vec![];
    while w.zeit < 60. * TAG as f64 {
        let zuvor = w.stunde();
        w.schritt();
        let nun = w.stunde();
        let schlaegt = |h: f32| zuvor < h && nun >= h;
        // A stall goes with the one who sold there, never by itself.
        let jetzt: Vec<_> = w.staende.iter().filter(|s| s.da).map(|s| (s.platz, s.wer)).collect();
        for (platz, wer) in stehen.iter().filter(|x| !jetzt.iter().any(|y| y.0 == x.0)) {
            let da = wer.and_then(|i| w.wer(i)).is_some_and(|m| m.drin.is_none() && abstand(m.ort, *platz) < 1.5);
            *(if da { &mut gepackt } else { &mut weg }) += 1;
        }
        stehen = jetzt;
        if w.takt % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
        let Some(m) = w.bauten.iter().find(|b| b.art == Marktplatz && b.fertig()).map(|b| b.ort) else { continue };
        if w.takt % 20 == 0 && (9. ..16.).contains(&w.stunde()) {
            let da: Vec<_> = w.dorf().filter(|x| abstand(x.ort, m) < 11. && x.drin.is_none()).collect();
            meiste = meiste.max(da.len());
            worte += da.iter().filter(|x| matches!(x.haltung, Haltung::Reden | Haltung::Lachen | Haltung::Zeigen)).count();
        }
        if schlaegt(11.) {
            for s in w.staende.iter() {
                let Some(m) = s.wer.and_then(|i| w.wer(i)) else { continue };
                let macht = |h| w.leute.iter().any(|x| x.haushalt == h && x.arbeit.and_then(|a| w.bau(a)).is_some_and(|b| b.macht(s.ware)));
                // Only where such a family has somebody at home to send.
                if w.dorf().any(|x| x.arbeit.is_none() && x.wer != leute::Wer::Kind && x.tauglich() && macht(x.haushalt)) {
                    eigen.push(macht(m.haushalt));
                }
            }
        }
        if std::env::var_os("GENAU").is_some() && w.takt % 900 == 0 && (8. ..17.).contains(&w.stunde()) {
            let markt = w.bau(w.marktort()).unwrap();
            let voll: Vec<u16> = w.haushalte.iter().filter_map(|h| h.haus).filter_map(|h| w.bau(h)).map(|b| b.lager().essen()).collect();
            let da: Vec<_> = w.staende.iter().map(|s| (s.ware, s.da, s.wer.is_some(), markt.lager()[s.ware], w.bestand(s.ware))).collect();
            println!("  {:.1} h {da:?}, daheim {voll:?}, ohne Arbeit {}", w.stunde(), w.dorf().filter(|m| m.tauglich() && m.arbeit.is_none()).count());
        }
        if schlaegt(17.) {
            let n = w.geschichte.marktkauf;
            println!(
                "Saat {saat} Tag {} {:?}: {} Käufe, {} Haushalte, Stände {:?}, höchstens {meiste} auf dem Platz",
                w.tag() + 1,
                w.rang,
                n - vorher,
                w.haushalte.len(),
                w.staende.iter().map(|s| s.ware).collect::<Vec<_>>()
            );
            kaeufe.push(n - vorher);
            voll.push(meiste);
            haushalte += w.haushalte.len();
            redet += (worte > 5) as usize;
            tage += 1;
            (vorher, meiste, worte) = (n, 0, 0);
        }
    }
    println!("Saat {saat}: {gepackt} Stände abgebaut, {weg} von selbst weg");
    w.bilanz().unwrap();
    (kaeufe, tage, haushalte, voll, redet, gepackt, weg, eigen)
}

/// On a day without a stall the square is not empty: whoever has time comes by, sits, talks or draws water, and children run there.
#[test]
fn ohne_markt_ist_der_platz_nicht_leer() {
    let (mut proben, mut da, mut kinder, mut still) = (0, 0, 0, 0);
    for saat in 1..=4 {
        let mut w = Welt::neu(saat);
        w.ohne_vorfaelle = true;
        let id = w.stelle_hin(Marktplatz, [22., 24.], 0.);
        let mitte = w.bau(id).unwrap().ort;
        let mut k = 0;
        while w.zeit < 3. * TAG as f64 {
            w.schritt();
            k += 1;
            if k % 100 == 0 && w.tag() >= 1 && (8. ..19.).contains(&w.stunde()) {
                let dort: Vec<_> = w.dorf().filter(|m| m.drin.is_none() && abstand(m.ort, mitte) < 9.).collect();
                proben += 1;
                da += dort.len();
                kinder += dort.iter().filter(|m| m.wer == Wer::Kind).count();
                still += dort.iter().filter(|m| m.tempo == 0.).count();
            }
        }
    }
    println!("{proben} looks: {da} people, {kinder} of them children, {still} standing or sitting");
    assert!(da * 2 >= proben && kinder * 10 >= proben && still * 4 >= proben, "{proben} looks at the square: {da} people, {kinder} children, {still} at rest");
}
