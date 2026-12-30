//! What comes of a verdict takes its time: some of it at once, some when it is done, and at most one thing days later.
use regeln::{gelegenheit::*, vollzug::Art as Weise, welt::Was, *};

fn ruhig() -> (Welt, [u32; 2]) {
    let mut w = Welt::neu(3);
    w.ohne_vorfaelle = true;
    while w.tag() < 1 || w.stunde() < 8. {
        w.schritt();
    }
    let mut v: Vec<(u32, u32)> = vec![];
    for m in w.dorf().filter(|m| m.tauglich() && m.id != 0) {
        if !v.iter().any(|x| x.1 == m.haushalt) {
            v.push((m.id, m.haushalt));
        }
    }
    (w, [v[0].0, v[1].0])
}
/// Asks this one and answers it.
fn urteil(w: &mut Welt, wer: [u32; 2], was: u8, weg: u8) -> u32 {
    let wege = || Weg::neu(&[Folge::Dank(Seite::Er, 0.3), Folge::Dank(Seite::Sie, -0.2), Folge::Ware(Ware::Kohl, 5)]);
    let g = Gelegenheit::neu(Fall::Dorf(was), wer[0]).mit(wer[1]).bei(w.wer(wer[0]).unwrap().ort).drang(Drang::Jetzt).weg(wege()).weg(wege()).weg(wege());
    w.ohne_vorfaelle = false;
    assert!(w.anmelden(g));
    let id = loop {
        w.schritt();
        if let Some(g) = w.gelegenheiten().iter().find(|g| g.was == Fall::Dorf(was)) {
            break g.id;
        }
        // Whatever else comes up meanwhile is settled and out of the way.
        if let Some(g) = w.gelegenheiten().first() {
            let weg = (0..g.wege.len() as u8).find(|&k| w.weg_moeglich(g, k)).unwrap();
            w.befehl(Befehl::Urteil { frage: g.id, weg }).unwrap();
        }
    };
    w.ohne_vorfaelle = true;
    w.befehl(Befehl::Urteil { frage: id, weg }).unwrap();
    id
}
fn gesagt(w: &Welt, was: u8) -> usize {
    w.meldungen.iter().filter(|m| matches!(m.was, Was::Beschluss(Fall::Dorf(k), _, Some(_)) if k == was)).count()
}
/// Who draws water first is settled with a word.
#[test]
fn ein_wort_gilt_sofort() {
    let (mut w, wer) = ruhig();
    let kohl = w.vorrat(pegel::Fach::Ware(Ware::Kohl));
    urteil(&mut w, wer, 107, 0);
    assert_eq!((gesagt(&w, 107), w.im_gang().len()), (1, 0));
    assert!(w.regungen().any(|r| r.froh) && w.sprueche().count() == 1);
    assert!(w.vorrat(pegel::Fach::Ware(Ware::Kohl)) >= kohl);
}
/// A path of boards is there when it has been hammered, not before, and saving in between loses nothing.
#[test]
fn gebaut_ist_es_erst_wenn_sie_fertig_sind() {
    let (mut w, wer) = ruhig();
    urteil(&mut w, wer, 16, 1);
    // At once: how they take it, what they say, and that they set off.
    assert!(w.regungen().any(|r| r.froh) && w.regungen().any(|r| !r.froh) && w.sprueche().count() == 1);
    assert_eq!((gesagt(&w, 16), w.im_gang().len(), w.im_gang()[0].art), (0, 1, Weise::Bauen));
    for _ in 0..80 {
        w.schritt();
    }
    let mut x = Welt::laden(&w.speichern()).unwrap();
    assert_eq!(x.im_gang(), w.im_gang());
    x.ohne_vorfaelle = true;
    for w in [&mut w, &mut x] {
        let (ort, wer) = (w.im_gang()[0].ort, w.im_gang()[0].wer[0]);
        let (mut haemmert, ab) = (0, w.spielzeit());
        while gesagt(w, 16) == 0 {
            w.schritt();
            let m = w.wer(wer).unwrap();
            haemmert += (m.haltung == leute::Haltung::Haemmern && abstand(m.ort, ort) < 3.) as u32;
            assert!(w.spielzeit() < ab + 600., "wird nie fertig");
        }
        assert!(haemmert > 60, "nur {haemmert} Schritte gehämmert");
        assert!(w.im_gang().is_empty() && w.sprueche().any(|s| s.sagt == vollzug::Sagt::Ausgang));
        for _ in 0..1000 {
            w.schritt();
        }
        assert_eq!(gesagt(w, 16), 1, "zweimal erzählt");
    }
}
/// It waits for a fire to be put out. And if nobody of them is left, nobody speaks of it.
#[test]
fn es_wartet_und_es_entfaellt() {
    let (mut w, wer) = ruhig();
    urteil(&mut w, wer, 16, 1);
    for _ in 0..1500 {
        let b = &mut w.bauten[0];
        b.stelle_brand(0.3, b.schaden());
        w.schritt();
    }
    assert_eq!((gesagt(&w, 16), w.im_gang().len()), (0, 1));
    let (mut w, wer) = ruhig();
    urteil(&mut w, wer, 16, 1);
    let haeuser = wer.map(|i| w.wer(i).unwrap().haushalt);
    w.leute.iter_mut().filter(|m| haeuser.contains(&m.haushalt)).for_each(|m| m.fort = true);
    for _ in 0..100 {
        w.schritt();
    }
    assert_eq!((gesagt(&w, 16), w.im_gang().len()), (0, 0));
}
/// Days later at most one thing comes of it, not every time, and nobody can tell the day.
#[test]
fn spaeter_kommt_hoechstens_eins() {
    let (w, wer) = ruhig();
    let (mut laut, mut tage) = (0, vec![]);
    for k in 0..40u64 {
        let mut w = Welt::laden(&w.speichern()).unwrap();
        w.zufall = Zufall((k + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        urteil(&mut w, wer, 107, 0);
        let n: Vec<_> = w.regie.nachspiele.iter().filter(|n| !n.stumm).cloned().collect();
        assert!(n.len() <= 1 && w.regie.nachspiele.len() == 2);
        laut += n.len();
        tage.extend(n.iter().map(|n| n.ab - n.tag));
        assert_eq!(Welt::laden(&w.speichern()).unwrap().regie.nachspiele, w.regie.nachspiele);
    }
    println!("{laut} von 40, nach Tagen {tage:?}");
    assert!((14..=34).contains(&laut));
    assert!((2..=4).all(|t| tage.contains(&t)));
}
