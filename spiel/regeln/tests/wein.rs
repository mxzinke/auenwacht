//! From the slope to a feast, through actual work plans and the turn of the year.
#[path = "hilfe/altstadt.rs"]
mod altstadt;
use regeln::{
    Art::*,
    Ware::*,
    bauen::Nein,
    kalender::{self, am},
    markt::Gast,
    wein::LESE,
    *,
};

fn dorf(saat: u64) -> Welt {
    let mut w = Welt::neu(saat);
    w.ohne_vorfaelle = true;
    w.steuer.von_hand = true;
    w.kerben = [None; WAREN];
    w.offen = wunsch::REIHE.len() - 1;
    let burg = w.bauten[0].id;
    while w.einwohner() < 40 {
        w.familie_hin(4, burg);
    }
    w
}
fn hang(w: &Welt, ertrag: u16) -> Ort {
    (0..6400)
        .map(|k| (k as f32 * 2.399, (k as f32).sqrt() * 1.25))
        .map(|(a, r)| [r * a.sin(), r * a.cos()])
        .find(|&p| w.land.weinlage(p).ertrag() == Ok(ertrag) && w.pruefe(Weinberg, p, 0.).is_ok())
        .unwrap()
}
fn morgen(w: &mut Welt, jahr: u32, im: u32) {
    w.zeit = kalender::im_jahre(jahr, im) as f64 * TAG as f64 - 0.01;
    w.schritt();
}
#[test]
fn weinberg_braucht_sonne_hang_und_vierzig_leute() {
    let mut w = Welt::gegruendet(5000, &gruendung::Aufbruch::vorschlag(5000));
    while w.einwohner() < 39 {
        w.familie_kommt((39 - w.einwohner()).min(4));
    }
    assert!(!w.erlaubt(Weinberg) && !w.erlaubt(Kelter));
    w.familie_kommt(1);
    assert!(w.erlaubt(Weinberg) && w.erlaubt(Kelter));
    for saat in 5000..5006 {
        let tal = dorf(saat);
        for n in [Nein::Schatten, Nein::ZuFlach] {
            let p = (-45..=45)
                .flat_map(|x| (-45..=45).map(move |z| [hof::PLATZ[0] + 2. * x as f32, hof::PLATZ[1] + 2. * z as f32]))
                .find(|&p| {
                    abstand(p, hof::PLATZ) <= 90.
                        && tal.land.weinlage(p).ertrag() == Err(n)
                        && tal.karte_frei(p)
                        && tal.land.gebiete[tal.land.gebiet(p)].eigen
                        && (n != Nein::Schatten || tal.land.weinlage(p).dreh.abs() > 2.75)
                })
                .unwrap_or_else(|| panic!("Tal {saat}, {n:?}"));
            assert_eq!(tal.pruefe(Weinberg, p, 1.), Err(n));
            assert_eq!(tal.hindernis_bei(Weinberg, p, 1.).unwrap().nein, n);
        }
    }
    // A village may have room for vines only on the shoulders of the hill.
    let plaetze = w.weinberge();
    assert_eq!(plaetze.len(), 3);
    let ertrag = |p| w.land.weinlage(p).ertrag().unwrap();
    assert!(plaetze.windows(2).all(|paar| ertrag(paar[0].0) >= ertrag(paar[1].0)));
    let (p, _) = plaetze[0];
    w.befehl(Befehl::Bau { art: Weinberg, ort: p, dreh: 2. }).unwrap();
    let b = w.bauten.iter().find(|b| b.art == Weinberg).unwrap();
    assert_eq!(b.dreh, w.land.weinlage(p).dreh);
    assert!(!b.am_hang);
}
#[test]
fn im_oktober_lesen_im_maerz_eigenes_weinfest() {
    for saat in 5000..5003 {
        let mut w = dorf(saat);
        let o = hang(&w, 9);
        let g = w.stelle_hin(Weinberg, o, 0.);
        let (p, d) = w.anbauplaetze(Kelter)[0];
        let k = w.stelle_hin(Kelter, p, d);
        w.nach_dem_laden();
        assert_eq!(w.bau(k).unwrap().an, Some(g));
        morgen(&mut w, 0, LESE);
        assert_eq!(w.bau(g).unwrap().reif, 0);
        morgen(&mut w, 1, LESE);
        let klein = w.bau(g).unwrap().reif;
        assert!(klein > 0);
        morgen(&mut w, 1, am(11, 11));
        assert_eq!(w.bau(g).unwrap().reif, 0);
        morgen(&mut w, 2, 0);
        while w.im_jahr() == 0 && w.bau(g).unwrap().wein.schnitt != 7 {
            w.schritt();
        }
        assert_eq!(w.bau(g).unwrap().wein.schnitt, 7, "{saat}");
        morgen(&mut w, 2, am(9, 29));
        assert_eq!(w.bau(g).unwrap().reif, 0);
        let mut ungepflegt = w.clone();
        ungepflegt.bau_mut(g).unwrap().wein.schnitt = 0;
        morgen(&mut ungepflegt, 2, LESE);
        morgen(&mut w, 2, LESE);
        let voll = w.bau(g).unwrap().reif;
        assert!(voll > klein && voll > ungepflegt.bau(g).unwrap().reif);
        let mut helfer = std::collections::BTreeSet::new();
        while w.im_jahr() < am(11, 1) && w.bau(k).unwrap().wein.most < voll {
            w.schritt();
            for m in &w.leute {
                if m.traubenkorb() == Some(k) {
                    helfer.insert(m.id);
                }
            }
        }
        assert!(helfer.len() >= 2, "{saat}");
        assert_eq!(w.bau(k).unwrap().wein.most, voll, "{saat}");
        w = Welt::laden(&w.speichern()).unwrap();
        morgen(&mut w, 2, am(2, 17));
        assert_eq!(w.bestand(Wein), 0);
        assert!(w.befehl(Befehl::Fest).is_err());
        morgen(&mut w, 3, 0);
        assert_eq!(w.bestand(Wein), voll as u32);
        assert_eq!(w.bau(k).unwrap().wein.most, 0);
        w.befehl(Befehl::Fest).unwrap();
        assert!(matches!(w.feier.as_ref().map(|f| f.anlass), Some(fest::Anlass::Wein)));
        assert_eq!(w.bestand(Wein), voll as u32 - 1);
        w.bilanz().unwrap();
    }
}
#[test]
fn der_salzfuhrmann_kauft_wein_und_laesst_den_festbedarf_da() {
    let mut w = Welt::neu(2);
    w.ohne_vorfaelle = true;
    w.steuer.von_hand = true;
    w.stelle_hin(Marktplatz, [-34., 26.], 0.);
    w.bauten[1].einlagern(Wein, 3);
    w.buch.rein[Wein as usize] += 3;
    w.kerben = [None; WAREN];
    let tag = (1..=24).find(|&t| w.gaeste(t).contains(&Gast::Salzfuhrmann)).unwrap();
    w.zeit = (tag as f64 + 0.08) * TAG as f64;
    assert_eq!(w.weinbedarf(), 1);
    w.kerben[Wein as usize] = Some(w.weinbedarf());
    while w.tag() == tag && !w.haendler.iter().any(|h| h.gehandelt[Wein as usize] >= 2) {
        w.schritt();
    }
    let h = w.haendler.iter().find(|h| h.gehandelt[Wein as usize] > 0).unwrap();
    assert!(w.erloes(h, Wein) > w.erloes(h, Bier));
    assert_eq!(w.bestand(Wein), 1);
    w.bilanz().unwrap();
    w.zeit = kalender::im_jahre(1, 0) as f64 * TAG as f64;
    w.geschichte.weinfeste = vec![2, 6, 9];
    w.haushalten();
    assert_eq!(w.kerbe_gilt(Wein), Some(3));
}
#[test]
fn alter_spielstand_ohne_weinbau() {
    let w = Welt::laden(&altstadt::geschrieben().to_string()).unwrap();
    assert!(w.bauten.iter().all(|b| b.wein.herbste == 0 && b.wein.most == 0));
    assert!(w.geschichte.weinfeste.is_empty());
    w.bilanz().unwrap();
}
