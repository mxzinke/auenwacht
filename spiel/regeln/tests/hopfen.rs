//! One harvest, two recipes, one beer.
#[path = "hilfe/altstadt.rs"]
mod altstadt;
use regeln::{
    Art::*,
    Ware::*,
    abbruch::BEDENKZEIT,
    kalender::{self, am},
    markt::{Gast, Preisgrund},
    *,
};

fn dorf(saat: u64) -> Welt {
    let mut w = Welt::neu(saat);
    w.ohne_vorfaelle = true;
    w.steuer.von_hand = true;
    w.kerben = [None; WAREN];
    w.offen = wunsch::REIHE.len() - 1;
    w
}

fn dazu(w: &mut Welt, id: u32, ware: Ware, n: u16) {
    w.bau_mut(id).unwrap().einlagern(ware, n);
    w.buch.rein[ware as usize] += n as i64;
}

fn brauer(w: &mut Welt) -> u32 {
    let id = w.stelle_hin(Braukeller, [25., 26.], 0.);
    let m = &mut w.leute[1];
    (m.arbeit, m.fest, m.ort, m.drin) = (Some(id), true, [25., 29.7], None);
    m.plan_abbrechen();
    w.nach_dem_laden();
    id
}

#[test]
fn im_september_von_der_stange_ins_lager() {
    for saat in 1..=3 {
        let mut w = dorf(saat);
        let id = brauer(&mut w);
        let g = w.stelle_hin(Hopfengarten, [18., 26.], 0.);
        w.bau_mut(g).unwrap().an = Some(id);
        assert_eq!(w.bau(g).unwrap().stellen(), 0);
        let tag = |im| kalender::im_jahre(0, im) as f64 * TAG as f64;
        for im in am(4, 16)..=am(9, 8) {
            w.zeit = tag(im) - 0.01;
            w.schritt();
            let b = w.bau(g).unwrap();
            if im < am(9, 8) {
                assert_eq!(b.reif, 0);
            }
            if im == am(4, 16) {
                assert!(b.wuchs > 0. && b.wuchs < 0.5);
            }
            if im == am(7, 25) {
                assert!(b.wuchs > 0.6);
            }
        }
        let reif = w.bau(g).unwrap().reif;
        assert!(reif > 0);
        let mut gepflueckt = false;
        let mut getragen = false;
        while w.zeit < tag(am(10, 10)) && w.bau(g).unwrap().reif > 0 {
            w.schritt();
            gepflueckt |= w.leute.iter().any(|m| m.arbeit == Some(id) && m.haltung == Haltung::Schirren);
            getragen |= w.leute.iter().any(|m| matches!(m.traegt(), Some((Hopfen, _))));
        }
        for _ in 0..500 {
            w.schritt();
        }
        assert!(gepflueckt && getragen, "Tal {saat}");
        assert_eq!(w.bauten.iter().filter(|b| b.art.lager()).map(|b| b.lager()[Hopfen]).sum::<u16>(), reif, "Tal {saat}");
        w.zeit = tag(am(1, 6)) - 0.01;
        w.schritt();
        let b = w.bau(g).unwrap();
        assert_eq!((b.reif, b.wuchs), (0, 0.));
        w.bilanz().unwrap();
    }
}

#[test]
fn der_brauer_holt_hopfen_und_braut_auch_ohne_ihn() {
    let mut w = dorf(1);
    let id = brauer(&mut w);
    let lager = w.bauten[1].id;
    dazu(&mut w, lager, Hopfen, 1);
    dazu(&mut w, id, Korn, 2);
    dazu(&mut w, id, Brennholz, 2);
    for (bier, mit) in [(3, true), (5, false)] {
        let bis = w.tag() + 2;
        while w.tag() < bis && w.buch.rein[Bier as usize] < bier {
            w.schritt();
        }
        assert_eq!(w.buch.rein[Bier as usize], bier);
        assert_eq!(w.gehopft, mit);
        assert_eq!(w.buch.raus[Hopfen as usize], 1);
        assert_eq!(w.buch.raus[Korn as usize], if mit { 1 } else { 2 });
        assert_eq!(w.marktpreis(Bier), Bier.wert() + mit as i32);
        w.bilanz().unwrap();
        w = Welt::laden(&w.speichern()).unwrap();
        assert_eq!(w.gehopft, mit);
    }
}

#[test]
fn haendler_zahlt_fuer_hopfen_und_mehr_fuers_bier() {
    let mut w = dorf(2);
    w.stelle_hin(Marktplatz, [-34., 26.], 0.);
    let lager = w.bauten[1].id;
    dazu(&mut w, lager, Hopfen, 7);
    w.befehl(Befehl::Sperre(Hopfen, true)).unwrap();
    assert_eq!(w.kerbe_gilt(Hopfen), None);
    w.befehl(Befehl::Sperre(Hopfen, false)).unwrap();
    w.kerben[Hopfen as usize] = Some(4);
    assert_eq!(Hopfen.kaeufer().count(), 2);
    let tag = (1..=24).find(|&t| w.gaeste(t).contains(&Gast::Salzfuhrmann)).unwrap();
    w.zeit = (tag as f64 + 0.08) * TAG as f64;
    while w.tag() == tag && !w.haendler.iter().any(|h| h.gehandelt[Hopfen as usize] > 0) {
        w.schritt();
    }
    let h = w.haendler.iter().find(|h| h.gehandelt[Hopfen as usize] > 0).unwrap();
    assert_eq!(h.gehandelt[Hopfen as usize], 3);
    assert_eq!(w.bestand(Hopfen), 4);
    let preis = w.erloes(h, Bier);
    w.gehopft = true;
    assert_eq!(w.erloes(h, Bier), preis + 1);
    assert!(w.preisgruende(h, Bier, false).contains(&(Preisgrund::Gehopft, 1)));
    assert!(!w.preisgruende(h, Hopfen, false).contains(&(Preisgrund::Gehopft, 1)));
    w.bilanz().unwrap();
}

#[test]
fn am_brauhaus_bauen_und_mit_der_taverne_abreissen() {
    let mut w = Welt::gegruendet(1, &gruendung::Aufbruch::vorschlag(1));
    while w.einwohner() < 29 {
        w.familie_kommt((29 - w.einwohner()).min(4));
    }
    assert!(!w.erlaubt(Hopfengarten) && !w.erlaubt(Braukeller));
    w.familie_kommt(1);
    assert!(w.erlaubt(Hopfengarten) && w.erlaubt(Braukeller));
    let haus = w.stelle_hin(Taverne, [25., 26.], 0.);
    let (o, d) = w.anbauplaetze(Braukeller)[0];
    let brau = w.stelle_hin(Braukeller, o, d);
    let (o, d) = w.anbauplaetze(Hopfengarten)[0];
    assert_eq!(w.pruefe(Hopfengarten, o, d), Ok(Some(brau)));
    let g = w.stelle_hin(Hopfengarten, o, d);
    w.haushalten();
    assert_eq!(w.kerbe_gilt(Hopfen), Some(0));
    assert_eq!(w.abriss_folgen(haus).anbauten, 2);
    w.befehl(Befehl::Abriss(haus)).unwrap();
    w.zeit += BEDENKZEIT;
    w.schritt();
    assert!(w.bau(g).unwrap().abriss());
    w.befehl(Befehl::Abriss(g)).unwrap();
    assert!([g, brau, haus].into_iter().all(|id| w.bau(id).unwrap().fertig()));
    w.bilanz().unwrap();
}

#[test]
fn alte_stadt_kennt_noch_keinen_hopfen() {
    let w = Welt::laden(&altstadt::geschrieben().to_string()).unwrap();
    assert_eq!(w.bestand(Hopfen), 0);
    assert!(!w.gehopft);
    w.bilanz().unwrap();
}

#[test]
fn boden_pflege_und_letzter_pfluecktag() {
    let mut w = dorf(1);
    let mut orte: Vec<_> = (-10..=10).flat_map(|x| (-10..=10).map(move |z| [x as f32 * 8., z as f32 * 8.])).filter(|&p| w.boden(p) > 0.4).collect();
    orte.sort_by_key(|&p| w.dolden(p, true));
    let [arm, gut] = [orte[0], *orte.last().unwrap()];
    let gaerten = [arm, gut].map(|p| w.stelle_hin(Hopfengarten, p, 0.));
    let tag = |im| kalender::im_jahre(0, im) as f64 * TAG as f64;
    for id in gaerten {
        w.bau_mut(id).unwrap().wuchs = 1.;
    }
    w.zeit = tag(am(9, 8)) - 0.01;
    w.schritt();
    let ohne = gaerten.map(|id| w.bau(id).unwrap().reif);
    assert!(ohne[0] >= 25 && ohne[0] < ohne[1]);
    w.zeit = tag(am(10, 10)) - 0.01;
    w.schritt();
    for id in gaerten {
        let b = w.bau_mut(id).unwrap();
        assert_eq!((b.reif, b.garben, b.wuchs), (0, 0, 0.));
        b.ranken_gepflegt = true;
        b.wuchs = 1.;
    }
    w.zeit = tag(am(9, 8) + kalender::JAHR) - 0.01;
    w.schritt();
    let mit = gaerten.map(|id| w.bau(id).unwrap().reif);
    assert!(mit[0] < mit[1] && mit[1] <= 65);
    for i in 0..2 {
        assert!(mit[i] > ohne[i] + 8);
        assert_eq!(mit[i], w.dolden(w.bau(gaerten[i]).unwrap().ort, true));
    }
}

#[test]
fn neues_brauhaus_bis_zum_naechsten_september() {
    let mut w = dorf(2);
    let id = brauer(&mut w);
    let klein = w.hopfen_am_tag();
    w.stelle_hin(Taverne, [18., 26.], 0.);
    assert!(w.hopfen_am_tag() > klein);
    let vorher = w.hopfen_am_tag();
    w.familie_kommt(4);
    assert!(w.hopfen_am_tag() > vorher);
    let ernte = kalender::im_jahre(0, am(9, 8));
    w.zeit = (ernte - 1) as f64 * TAG as f64;
    w.haushalten();
    let rest = w.kerbe_gilt(Hopfen).unwrap();
    assert_eq!(w.bis_hopfenernte(), 1);
    w.zeit += TAG as f64;
    w.haushalten();
    assert_eq!(w.bis_hopfenernte(), kalender::JAHR);
    assert!(w.kerbe_gilt(Hopfen).unwrap() > 10 * rest);
    w.bau_mut(id).unwrap().betrieb = bauen::Betrieb::Steht;
    w.haushalten();
    assert_eq!(w.kerbe_gilt(Hopfen), Some(0));
}

// Keep supplies and sales steady. The hands fetch their ingredients and brew
// at their own pace. Measure the next full year independently of the forecast.
#[test]
fn vorrat_in_zwoelf_taelern() {
    // How often somebody brews is up to chance, so twelve valleys count together.
    const TAELER: u64 = 12;
    let faeden: Vec<_> = (0..4).map(|f| std::thread::spawn(move || (1..=TAELER).filter(|s| s % 4 == f).map(vorrat_im_tal).collect::<Vec<_>>())).collect();
    let mut abweichung = 0;
    let mut bedarf = [0; 2];
    for (durst, vorrat, gebraucht) in faeden.into_iter().flat_map(|f| f.join().unwrap()) {
        bedarf[durst] += vorrat;
        abweichung += vorrat.abs_diff(gebraucht);
    }
    assert!(bedarf[1] > bedarf[0]);
    assert!(abweichung <= 5 * TAELER as u32, "{abweichung}");
}
/// How thirsty the valley is, the hops kept back at the harvest, and what the year then took.
fn vorrat_im_tal(saat: u64) -> (usize, u32, u32) {
    let mut w = dorf(saat);
    let id = brauer(&mut w);
    let lager = w.stelle_hin(Lager, [14., 26.], 0.);
    w.steuer.von_hand = false;
    w.haushalten();
    let durst = (saat % 2) as usize;
    let ernte = kalender::im_jahre(0, am(9, 8));
    let mut vorrat = 0;
    let mut vorher = 0;
    for tag in 0..ernte + kalender::JAHR {
        if tag == ernte {
            eprintln!("Einwohner {}, bisher {} Sude", w.einwohner(), w.buch.raus[Hopfen as usize]);
            w.haushalten();
            vorrat = w.kerbe_gilt(Hopfen).unwrap();
            vorher = w.buch.raus[Hopfen as usize];
        }
        for (ware, soll) in [(Korn, 10), (Brennholz, 20), (Brot, 30), (Hopfen, 12)] {
            let da = w.bau(lager).unwrap().lager()[ware];
            if da < soll {
                dazu(&mut w, lager, ware, soll - da);
            }
        }
        let mut weg = [3, 6][durst];
        for b in w.bauten.iter_mut().filter(|b| b.art.lager()) {
            let n = weg.min(b.lager()[Bier]);
            b.entnehmen(Bier, n);
            w.buch.raus[Bier as usize] += n as i64;
            weg -= n;
        }
        while w.tag() <= tag {
            w.schritt();
        }
    }
    let gebraucht = (w.buch.raus[Hopfen as usize] - vorher) as u32;
    eprintln!("Tal {saat}, Vorrat {vorrat}, gebraucht {gebraucht}, Hände {}", w.haende(id));
    assert!(gebraucht > 0);
    w.bilanz().unwrap();
    (durst, vorrat, gebraucht)
}

#[test]
fn braupause_und_wiederladen() {
    let mut w = dorf(1);
    let id = brauer(&mut w);
    let anfang = w.hopfen_am_tag();
    w.bau_mut(id).unwrap().sude = 3;
    w = Welt::laden(&w.speichern()).unwrap();
    let mut gestern = anfang;
    for tag in 1..=JAHRESZEIT + 1 {
        w.zeit = tag as f64 * TAG as f64 - 0.01;
        w.schritt();
        let heute = w.hopfen_am_tag();
        if tag == 1 {
            assert!(anfang < heute && heute < 3.);
            w = Welt::laden(&w.speichern()).unwrap();
            assert_eq!(w.hopfen_am_tag(), heute);
        } else {
            assert!(heute < gestern);
        }
        gestern = heute;
    }
    assert_eq!(gestern, 0.);
}
