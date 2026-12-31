//! What an answer promises must still be true when the lord gives it and when he loads the village again.
use crate::faelle::*;
use crate::gelegenheit::Fall;
use crate::wunsch::{Anliegen, Bitte, Stand};
use crate::{Art::*, Ware::*, Welt};

fn paar(w: &Welt) -> [u32; 2] {
    [0, 1].map(|i| w.dorf().find(|m| m.haushalt == w.haushalte[i].id && m.tauglich()).unwrap().id)
}

fn zeige(w: &mut Welt, k: u8) -> u32 {
    let [a, b] = paar(w);
    let g = w.fall_mit(k, a, Some(b)).unwrap();
    w.regie_zeigt(g);
    w.gelegenheiten()[0].id
}

fn bitte(w: &mut Welt, was: Anliegen) {
    let m = w.wer(paar(w)[0]).unwrap();
    w.bitten.push(Bitte {
        id: 1,
        mensch: m.id,
        haushalt: m.haushalt,
        name: m.name.clone(),
        was,
        stand: Stand::Offen,
        bis: w.zeit,
        lohn: was.lohn(),
        dank: false,
        trotz: 0.,
        mal: 0,
        besorgt: false,
        seit: w.zeit,
        still: false,
    });
}

use crate::dank::Zug;
use crate::gelegenheit::Folge;
use crate::{TAG, Ware};

fn dorf() -> Welt {
    let mut w = Welt::neu(2);
    w.ohne_vorfaelle = true;
    w.taler = 80;
    w.geld_zaehlen();
    for ware in Ware::ALLE {
        w.bauten[0].einlagern(ware, 5);
        w.mache(ware, 5);
    }
    w
}

fn pruefe_wege(w: &Welt) -> usize {
    let w = &Welt::laden(&w.speichern()).unwrap();
    let g = &w.gelegenheiten()[0];
    assert!(g.wege.len() >= 2 && !g.namen.is_empty());
    for id in [Some(g.mensch), g.zweiter].into_iter().flatten() {
        let m = w.wer(id).unwrap();
        assert!(m.tauglich() && g.namen.split('|').any(|s| s == m.name));
    }
    for (k, weg) in g.wege.iter().enumerate() {
        let k = k as u8;
        let mut nach = w.clone();
        let mut waren = w.alles();
        let mut taler = w.taler;
        for zug in weg.zuege() {
            match zug {
                Zug::Ware(x, n) => waren[x as usize] += n as i64,
                Zug::Taler(n) => taler += n,
                Zug::Kopf(_) => unreachable!(),
            }
        }
        assert!(nach.richte(g.id, k), "{:?}/{k} gesperrt", g.was);
        if let Fall::Dorf(nr @ STEUERHILFE..=ERBAXT) = g.was {
            spaetes_urteil(w, &nach, nr, k);
        }
        while let Some(v) = nach.regie.vollzug.pop() {
            nach.vollbracht(&v);
        }
        let mut nach = Welt::laden(&nach.speichern()).unwrap();
        assert_eq!(nach.taler, taler, "{:?}/{k}", g.was);
        assert_eq!(nach.alles(), waren, "{:?}/{k}", g.was);
        nach.bilanz().unwrap();
        nach.geldbilanz().unwrap();
        assert_eq!(nach.urteil(g.was).unwrap().weg, Some(k));
        assert!(!nach.richte(g.id, k));
        for f in &weg.folgen {
            if let Folge::Spaeter(was, tage) = *f {
                let neu = nach.regie.wartet.iter().find(|f| f.was == was).unwrap();
                let nach = (neu.ab - w.spielzeit()) as f32 / (tage * TAG);
                assert!((0.79..1.71).contains(&nach), "{was:?} nach {nach}");
                if was == Fall::Dorf(DOPPELBODEN) && k == 1 {
                    assert_eq!((Some(neu.mensch), neu.zweiter), (g.zweiter, Some(g.mensch)));
                } else {
                    let allein = matches!(was, Fall::Dorf(k) if FAELLE[k as usize].mit == Mit::Keiner);
                    assert_eq!((neu.mensch, neu.zweiter), (g.mensch, g.zweiter.filter(|_| !allein)), "{was:?}");
                }
            }
        }
    }
    g.wege.len()
}

/// The late cases: the right people really receive the money and remember the choice.
/// Save again while they are on the way, and let them finish by themselves.
fn spaetes_urteil(vor: &Welt, nach: &Welt, nr: u8, k: u8) {
    let g = &vor.gelegenheiten()[0];
    let mut neu = Welt::laden(&nach.speichern()).unwrap();
    let beutel = match (nr, k) {
        (STEUERHILFE, 0) => [2, 0],
        (NACHTSOLD, 0) => [3, 0],
        (RUNDE, 1) => [5, 0],
        (LESESTEINE, 0) => [0, 5],
        (ERBAXT, 0) => [6, 0],
        _ => [0, 0],
    };
    let froh = match (nr, k) {
        (STEUERHILFE | NACHTSOLD | 146 | 147 | MEHR_STEUER, 0) | (ESSE, 1) | (RUNDE | ERBAXT, 2) | (LESESTEINE, 1) | (149, 0) => [true, false],
        (ESSE, 2) => [false, false],
        (RUNDE | 149, 1) | (LESESTEINE | ERBAXT, 0) => [true, true],
        _ => [false, true],
    };
    for (i, id) in [g.mensch, g.zweiter.unwrap()].into_iter().enumerate() {
        let haus = vor.wer(id).unwrap().haushalt;
        let h = neu.haushalt(haus).unwrap();
        assert_eq!(h.beutel() - vor.haushalt(haus).unwrap().beutel(), beutel[i] * crate::steuer::PFENNIG, "{nr}/{k}");
        let dank = h.dank() - vor.haushalt(haus).unwrap().dank();
        let ansage = vor.weg_nachhall(g, k as usize).into_iter().find(|r| r.wer == crate::wirkt::Wen::Mensch(id)).unwrap();
        assert_eq!(ansage.wie, [dank; 2], "{nr}/{k}");
        assert_eq!(dank > 0., froh[i], "{nr}/{k}");
        assert!(neu.regungen().any(|r| r.mensch == id && r.froh == froh[i]), "{nr}/{k}");
        assert_eq!(neu.nachspiel(haus).unwrap().froh, froh[i], "{nr}/{k}");
    }
    assert_eq!(neu.steuer.satz, if (nr, k) == (MEHR_STEUER, 0) { 15 } else { vor.steuer.satz });
    assert_eq!(neu.im_gang(), nach.im_gang());
    let ware = match (nr, k) {
        (ESSE, 0) => Some((Waffen, 1)),
        (ESSE, 1) => Some((Werkzeug, 2)),
        (146, 0) => Some((Brennholz, 8)),
        (149, 0) => Some((Mehl, 4)),
        (149, 1) => Some((Mehl, 2)),
        (LESESTEINE, 0 | 1) => Some((Stein, 3)),
        (ERBAXT, 0 | 1) => Some((Werkzeug, 1)),
        _ => None,
    };
    if let Some((x, _)) = ware {
        assert_eq!(neu.alles()[x as usize], vor.alles()[x as usize], "{nr}/{k} schon vor der Arbeit da");
    }
    neu.ohne_vorfaelle = true;
    let ab = neu.spielzeit();
    let mut arbeit = neu.im_gang().is_empty();
    while let Some(v) = neu.im_gang().first() {
        arbeit |= v.getan >= 8.;
        neu.schritt();
        assert!(neu.spielzeit() - ab < 300., "{nr}/{k} kommt nicht ans Ziel");
    }
    assert!(arbeit, "{nr}/{k} ohne Arbeit abgeschlossen");
    assert!(neu.sprueche().any(|s| s.was == g.was && s.weg == Some(k) && s.sagt == crate::vollzug::Sagt::Ausgang), "{nr}/{k}");
    if let Some((x, n)) = ware {
        let neu = Welt::laden(&neu.speichern()).unwrap();
        assert!(neu.dinge.iter().any(|d| d.ware == x && d.menge >= n && crate::abstand(d.ort, g.ort) < 5.), "{nr}/{k} fehlt {x:?}");
    }
}

#[test]
fn eine_neue_steuerentscheidung_ueberholt_die_frage() {
    let mut w = dorf();
    w.zeit = 10.5 * TAG as f64;
    assert!(!w.fall_passt(&FAELLE[MEHR_STEUER as usize]));
    while w.einwohner() < 35 {
        w.familie(4, None, None);
    }
    assert!(w.fall_passt(&FAELLE[MEHR_STEUER as usize]));
    assert!(w.fall_besetzt(MEHR_STEUER).is_none());
    w.steuer.ruecklage = w.taler + 1;
    let id = zeige(&mut w, MEHR_STEUER);
    assert!(w.weg_moeglich(w.gelegenheit(id).unwrap(), 0));
    w.steuersatz(7);
    assert!(!w.richte(id, 0));
    assert_eq!(w.steuer.satz, 7);
    w.regie_sekunde();
    assert!(w.gelegenheit(id).is_none());

    for h in &mut w.haushalte {
        h.stelle_beutel(h.beutel(), 1500, h.schuldet(), h.besteuert());
    }
    let g = w.fall_besetzt(STEUERHILFE).unwrap();
    let haus = w.wer(g.mensch).unwrap().haushalt;
    w.regie_zeigt(g);
    let id = w.gelegenheiten()[0].id;
    assert!(w.weg_moeglich(w.gelegenheit(id).unwrap(), 0));
    let h = w.haushalte.iter_mut().find(|h| h.id == haus).unwrap();
    h.stelle_beutel(h.beutel(), 0, h.schuldet(), h.besteuert());
    assert!(!w.richte(id, 0));
}

#[test]
fn die_frage_bleibt_nach_dem_laden_beim_selben_menschen() {
    let mut w = dorf();
    let id = zeige(&mut w, 18);
    let mut weiter = Welt::laden(&w.speichern()).unwrap();
    assert_eq!(weiter.gelegenheit(id), w.gelegenheit(id));
    assert!(weiter.richte(id, 2));
    assert!(weiter.gelegenheit(id).is_none());
}

#[test]
fn alle_dorffragen_mit_jeder_antwort() {
    let basis = dorf();
    let mut n = 0;
    let mut fragen = 0;
    for (k, f) in FAELLE.iter().enumerate() {
        let k = k as u8;
        if UNTER_SICH.contains(&k) {
            continue;
        }
        let mut w = basis.clone();
        wald_ins_revier(&mut w, k);
        // The tellers of a new dispute need a reason, the follow-up keeps the original faces.
        for grund in f.woran {
            match *grund {
                Woran::Knapp(x, n) => {
                    let mut rest = (n - 1) as u16;
                    for b in &mut w.bauten {
                        let weg = b.lager()[x].saturating_sub(rest);
                        b.entnehmen(x, weg);
                        w.buch.raus[x as usize] += weg as i64;
                        rest -= b.lager()[x];
                    }
                }
                Woran::Abgabe => w.haushalte.iter_mut().for_each(|h| h.stelle_beutel(h.beutel(), 1500, h.schuldet(), h.besteuert())),
                Woran::Ruecklage => w.steuer.ruecklage = w.taler + 1,
                Woran::Zwist => w.haushalte.iter_mut().for_each(|h| h.streiten(0.4)),
                Woran::Voll => {
                    let h = w.haushalte[0].id;
                    for name in ["Ida", "Hugo"] {
                        w.mensch(name, crate::leute::Wer::Kind, h, crate::leute::Rolle::Dorf, w.bauten[2].tuer(), 1);
                    }
                }
                Woran::Genug => {
                    w.bauten[1].einlagern(Kohl, 300);
                    w.mache(Kohl, 300);
                }
                Woran::Hunger => {
                    for b in &mut w.bauten {
                        for x in Ware::ESSEN {
                            let weg = b.lager()[x].saturating_sub(2);
                            b.entnehmen(x, weg);
                            w.buch.raus[x as usize] += weg as i64;
                        }
                    }
                }
                Woran::Haende => {
                    w.stelle_hin(Saege, [-30., 20.], 0.);
                }
                _ => {}
            }
        }
        let mut paar_folge = paar(&w);
        for bedingung in f.wenn {
            match *bedingung {
                Wenn::Einwohner(n) => {
                    while w.einwohner() < n {
                        w.familie(4, None, None);
                    }
                }
                Wenn::Da(x, n) if w.lieferbar(x) < n => {
                    let fehlt = (n - w.lieferbar(x)) as u16;
                    w.bauten[0].einlagern(x, fehlt);
                    w.mache(x, fehlt);
                }
                Wenn::Ledig => {
                    for (i, wer) in [crate::leute::Wer::Frau, crate::leute::Wer::Mann].into_iter().enumerate() {
                        let id = w.mensch(["Rosa", "Kurt"][i], wer, w.haushalte[i].id, crate::leute::Rolle::Dorf, w.bauten[i + 2].tuer(), 1);
                        w.leute.iter_mut().find(|m| m.id == id).unwrap().gross = 1;
                        paar_folge[i] = id;
                    }
                }
                Wenn::Tochter2 => {
                    let h = w.haushalte[1].id;
                    w.leute.iter_mut().find(|m| m.haushalt == h && m.wer == crate::leute::Wer::Kind).unwrap().name = "Agnes".into();
                }
                Wenn::Alt => {
                    let a = paar(&w)[0];
                    w.leute.iter_mut().find(|m| m.id == a).unwrap().gesicht = 7;
                }
                Wenn::Ernte => {
                    let id = w.stelle_hin(Wohnhaus, [42., -20.], 0.);
                    w.bau_mut(id).unwrap().stelle_bau(0.45, None);
                    w.bauten.iter_mut().find(|b| b.art == Acker).unwrap().reif = 8;
                }
                Wenn::AmBach if w.land.laeufe.is_empty() => {
                    // The tiny test valley can lack a brook. Supply a short one beside the spring.
                    w.land.laeufe.push(vec![[31., 40., 1., 1.], [31., 44., 1., 1.]]);
                }
                Wenn::ImLager => w.bauten[0].zeltlager = true,
                Wenn::Ruf(r) => {
                    w.regie.leumund.zieh(r);
                    w.regie.leumund.zieh(r);
                }
                Wenn::Feinde | Wenn::Freunde => {
                    for a in &w.haushalte {
                        for b in w.haushalte.iter().filter(|b| b.id > a.id) {
                            w.regie.bande.push((a.id, b.id, if *bedingung == Wenn::Feinde { -0.5 } else { 0.5 }));
                        }
                    }
                }
                Wenn::Hat(art) if !w.hat(art) => {
                    w.stelle_hin(art, [36., 20.], 0.);
                }
                _ => {}
            }
        }
        for (i, art) in [if let Wer::In(a) = f.wer { Some(a) } else { None }, if let Mit::In(a) = f.mit { Some(a) } else { None }].into_iter().enumerate() {
            if let Some(art) = art {
                let id = w.bauten.iter().find(|b| b.art == art).map(|b| b.id).unwrap_or_else(|| w.stelle_hin(art, [36., 20.], 0.));
                let wer = paar(&w)[i];
                w.leute.iter_mut().find(|m| m.id == wer).unwrap().arbeit = Some(id);
            }
        }
        assert!(
            (58..24 * 27).any(|h| {
                w.zeit = h as f64 * TAG as f64 / 24.;
                w.fall_passt(f)
            }),
            "Keine Zeit für Fall {k}"
        );
        let g = if f.woran.is_empty() { w.fall_mit(k, paar_folge[0], Some(paar_folge[1])) } else { (0..50).find_map(|_| w.fall_besetzt(k)) }
            .unwrap_or_else(|| panic!("Niemand für Fall {k}"));
        w.regie_zeigt(g);
        n += pruefe_wege(&w);
        fragen += 1;
    }
    println!("{fragen} Dorffragen, {n} Antworten");
}

fn winterfall(w: &Welt, lage: crate::winterlage::Lage) -> crate::winterlage::Offen {
    serde_json::from_value(serde_json::json!({"id":2000,"lage":lage,"ort":w.bauten[2].tuer(),"haus":w.bauten[2].id,"mensch":null,"bis":w.zeit+300.})).unwrap()
}

#[test]
fn jedes_winterwort() {
    use crate::winterlage::{ANLAESSE, Folge::*, Lage::*};
    let mut basis = dorf();
    basis.zeit = 18.5 * TAG as f64;
    for a in ANLAESSE {
        let mut d = basis.clone();
        let mut o = winterfall(&d, a.lage);
        match a.lage {
            Krank | Alte => {
                let wer = paar(&d)[0];
                let m = d.leute.iter_mut().find(|m| m.id == wer).unwrap();
                if a.lage == Krank {
                    m.erkranken();
                } else {
                    m.genesen();
                }
                m.gesicht = 7;
                o.mensch = Some(wer);
            }
            Schneelast => {}
            Brunnen => {
                d.eis.dick = 10.;
                o.haus = None;
                o.ort = crate::hof::PLATZ;
            }
            Stube => d.haushalte[1].unter = o.haus,
            Kalt => {
                d.haushalte[0].feuer_loeschen();
                let h = &mut d.haushalte[0];
                h.stelle_not(h.hunger(), 1.);
            }
            Maeuse | Frostkohl => {
                o.haus = Some(d.bauten[1].id);
                d.bauten[1].einlagern(Korn, 15);
                d.mache(Korn, 15);
            }
            Vieh | Winterarbeit | Eisfang | Duenneis => {
                let art = match a.lage {
                    Vieh => Weide,
                    Winterarbeit => {
                        d.stelle_hin(Acker, [50., 20.], 0.);
                        d.zeit = (16..22).map(|t| (t as f64 + 0.5) * TAG as f64).find(|&t| d.himmel().schneetief(t) > 0.1).unwrap();
                        Bauernhof
                    }
                    _ => Fischer,
                };
                o.haus = Some(d.stelle_hin(art, [40., 20.], 0.));
            }
            _ => o.haus = None,
        }
        if let Some(b) = o.haus {
            o.ort = d.bau(b).unwrap().tuer();
        }
        d.winter.lagen.push(o.clone());
        for (k, weg) in a.wege.iter().enumerate() {
            let mut w = d.clone();
            let mut taler = w.taler - weg.taler;
            let mut waren = w.alles();
            if let Some((x, n)) = weg.ware {
                waren[x as usize] -= n as i64;
            }
            assert!(w.winter_entscheide(o.id, k as u8), "{:?}/{k}", o.lage);
            assert!(!w.winter_entscheide(o.id, k as u8));
            // Finish the errand, skipping only the walking.
            if weg.haende > 0 {
                w.wintertat(o.id);
            }
            w.zeit += TAG as f64 / 4.;
            w.winter_sekunde();
            assert!(w.winterlagen().is_empty());
            for f in weg.folgen {
                match *f {
                    Gibt(x, n) => waren[x as usize] += n as i64,
                    Taler(n) => taler += n,
                    Borgt => assert_eq!(w.schuld, crate::winterlage::GELIEHEN.1),
                    Trennt => assert_eq!(w.haushalte[1].unter, None),
                    Rueckt => assert!(w.haushalte[0].unter.is_some()),
                    Gestuetzt => assert!(w.winter.gestuetzt.contains(&o.haus.unwrap())),
                    Genesen(1.) => assert!(!w.wer(o.mensch.unwrap()).unwrap().krank()),
                    _ => {}
                }
            }
            assert_eq!(w.taler, taler, "{:?}/{k}", o.lage);
            assert_eq!(w.alles(), waren, "{:?}/{k}", o.lage);
            w.bilanz().unwrap();
        }
    }
}

#[test]
fn jeder_erlass_gilt_zur_angekuendigten_zeit_und_laesst_sich_widerrufen() {
    use crate::erlass::Erlass;
    let basis = dorf();
    for e in Erlass::ALLE {
        let mut w = basis.clone();
        w.verkuende(e).unwrap();
        assert!(w.erlasse.an(e) && !w.erlass_gilt(e));
        let stunden = if e == Erlass::KleineRationen { 8 } else { 1 };
        assert_eq!(w.wartezeit(e), stunden);
        let mut w = Welt::laden(&w.speichern()).unwrap();
        w.zeit += stunden as f64 * TAG as f64 / 24.;
        assert!(w.erlass_gilt(e));
        w.verkuende(e).unwrap();
        assert!(!w.erlass_gilt(e) && !w.erlasse.an(e));
    }
}

use crate::herrschaft::{Seite, gedaechtnis::Tat, hochzeit::Mitgift, platz::Platz, vertrag::Angebot};

fn nachbar() -> Welt {
    let mut w = Welt::probeland(43, None);
    w.herrschaften_gruenden(&[Platz { ort: [90., -100.], gebiete: vec![2], ..Default::default() }], true);
    let g = (1..w.land.gebiete.len()).find(|&g| w.land.besitzer(g) == crate::orte::NIEMAND && g != w.land.gebiet(w.herrschaft(0).unwrap().platz.mitte())).unwrap();
    w.land.uebergeben(g, crate::orte::SPIELER + 1);
    let tag = w.tag();
    let h = &mut w.herrschaften.liste[0];
    h.gebiete.insert(0, g);
    h.gedaechtnis.merke(Seite::Wir, Tat::Hilfe, 2., tag, h.wesen.gedaechtnis);
    h.buch.taler = 95.;
    w.taler = 90;
    w.geld_zaehlen();
    w.familie(4, None, None);
    w
}

fn brief(w: &mut Welt, was: Angebot) -> u32 {
    use crate::herrschaft::boten::{Bote, Botenstand};
    let id = 91;
    w.herrschaften.boten.push(Bote {
        id,
        von: Seite::Herr(0),
        an: Seite::Wir,
        was,
        stand: Botenstand::Wartet,
        seit: w.zeit,
        antwort: None,
        mensch: None,
        strecke: vec![],
        gelaufen: 0.,
        wo: w.bauten[0].tuer(),
    });
    id
}

#[test]
fn alle_mitgiften_und_briefe() {
    let basis = nachbar();
    for was in [Mitgift::Taler, Mitgift::Truppen, Mitgift::Land] {
        let mut w = basis.clone();
        let g = w.hochzeitsland(0).unwrap();
        w.hochzeit(0, was).unwrap();
        let mut w = Welt::laden(&w.speichern()).unwrap();
        assert_eq!(w.hochzeiten_frei() + 1, basis.hochzeiten_frei());
        assert_eq!(w.feier.as_ref().unwrap().anlass, crate::fest::Anlass::Hochzeit);
        assert!(w.herrschaften.verbuendet(Seite::Wir, Seite::Herr(0)));
        assert!(w.hochzeit(0, was).is_err());
        assert_eq!(w.taler - basis.taler, if was == Mitgift::Taler { 30 } else { 0 });
        assert_eq!(w.einwohner() - basis.einwohner(), if was == Mitgift::Truppen { 4 } else { 0 });
        assert_eq!(w.land.gebiete[g].eigen, was == Mitgift::Land);
    }
    use Angebot::*;
    for (was, preis) in [(Geschenk(12), 12), (Handel(Tuch, 8, 40), -40), (Frieden(0), 0), (Frieden(12), 12), (Bund, 0), (Tribut(9), -9), (Heirat(30), 30)] {
        let mut d = basis.clone();
        let id = brief(&mut d, was);
        for ja in [false, true] {
            let mut w = d.clone();
            w.boten_antwort(id, ja).unwrap();
            assert!(w.boten_antwort(id, ja).is_err());
            assert_eq!(w.taler - basis.taler, if ja { preis } else { 0 }, "{was:?}");
            assert_eq!(w.herrschaften.boten.last().unwrap().antwort, Some(ja));
            assert_eq!(w.herrschaften.verbuendet(Seite::Wir, Seite::Herr(0)), ja && matches!(was, Bund | Heirat(_)));
        }
    }
}

#[test]
fn alle_nachbarfragen() {
    let mut w = nachbar();
    for ware in Ware::ALLE {
        w.bauten[0].einlagern(ware, 5);
        w.mache(ware, 5);
    }
    for k in 0..crate::nachbarfragen::SACHEN.len() {
        let mut d = w.clone();
        // Let this be the only matter not raised in the last few days.
        d.zeit = 2.5 * TAG as f64;
        d.herrschaften.liste[0].gedaechtnis.0.clear();
        for j in 0..crate::nachbarfragen::SACHEN.len() {
            let zeit = d.spielzeit();
            if k != j {
                d.regie.urteile.push(crate::gelegenheit::Urteil { was: Fall::Herrschaft(j as u8), weg: None, zeit });
            }
        }
        d.nachbarn_fragen();
        let g = d.regie.wartet.pop().unwrap_or_else(|| panic!("Frage {k}"));
        assert_eq!(g.was, Fall::Herrschaft(k as u8));
        d.regie_zeigt(g);
        pruefe_wege(&d);
    }
}

#[test]
fn bitten_ja_und_nein() {
    use Anliegen::*;
    let basis = dorf();
    for was in [Dach, Holz, Essen, Bier, Tuch, Werkzeug, Wache, Weg, Fest].into_iter().chain(Ware::ESSEN.into_iter().filter(|&w| w != Kohl).map(Speise)) {
        for ja in [false, true] {
            let mut w = basis.clone();
            bitte(&mut w, was);
            let seit = w.zeit;
            w.versprich(1, ja);
            let b = &w.bitten[0];
            assert_eq!(b.stand, if ja { Stand::Versprochen } else { Stand::Vorbei });
            if ja {
                assert_eq!(b.bis, seit + was.frist(false) * TAG as f64);
            } else {
                assert_eq!(w.haushalte[0].abgewiesen(), 1.);
            }
        }
    }
}

#[test]
fn vorfaelle_mit_jeder_antwort() {
    use crate::{
        klein::{Frage, KLEIN},
        vorfall::Sache::*,
    };
    let mut basis = dorf();
    basis.rang = crate::wunsch::Rang::Stadt;
    basis.zeit = 2.4 * TAG as f64;
    let [a, b] = paar(&basis);
    for (ware, n) in [(Brennholz, 100), (Bretter, 60)] {
        basis.bauten[1].einlagern(ware, n);
        basis.mache(ware, n);
    }
    let arten = [Fund, Wette, Nachbar, Hochzeit, Herold, Tausch].into_iter().chain((0..KLEIN.len() as u8).map(Klein));
    for was in arten.filter(|s| !s.von_allein() && Welt::winterfrage(*s) != Some(Frage::Steuer)) {
        let mut d = basis.clone();
        let anzahl = match was {
            Fund => {
                d.leute.iter_mut().find(|m| m.id == a).unwrap().haltung = crate::Haltung::Graben;
                3
            }
            Wette => {
                let id = d.stelle_hin(Holzfaeller, [30., -30.], 0.);
                d.bau_mut(id).unwrap().betrieb = crate::bauen::Betrieb::Immer;
                for m in d.leute.iter_mut().filter(|m| [a, b].contains(&m.id)) {
                    m.arbeit = Some(id);
                }
                3
            }
            Hochzeit => {
                for (i, wer) in [crate::leute::Wer::Frau, crate::leute::Wer::Mann].into_iter().enumerate() {
                    let id = d.mensch(["Rosa", "Kurt"][i], wer, d.haushalte[i].id, crate::leute::Rolle::Dorf, d.bauten[i + 2].tuer(), 1);
                    d.leute.iter_mut().find(|m| m.id == id).unwrap().gross = 1;
                }
                2
            }
            Nachbar => 2,
            Tausch | Herold => 3,
            Klein(k) => {
                d.vorgeschichte(k);
                let x = &KLEIN[k as usize];
                d.zeit = if x.frage.is_some() { 18.4 } else { 2.4 } * TAG as f64;
                if x.frage == Some(Frage::Holz) {
                    // Enough for the rest of the winter including the warmer parlours.
                    let [(Zug::Ware(Brennholz, mehr), _)] = d.fragezuege(Frage::Holz, 0)[..] else { unreachable!() };
                    // holz_fehlt truncates towards zero. Leave a whole load to cover the fraction.
                    let n = (d.holz_fehlt() - mehr + 1).max(0) as u16;
                    d.bauten[1].einlagern(Brennholz, n);
                    d.mache(Brennholz, n);
                    assert!(d.frage_geht(Frage::Holz, 0), "Fehlende Scheite {}, Mehrbedarf {}", d.holz_fehlt(), -mehr);
                }
                if let crate::klein::Wer::In(art) = x.wer {
                    let ort = d.land.ort((0..d.land.felder()).find(|&f| d.land.nass(d.land.ort(f)) && crate::abstand(d.land.ort(f), [0., 0.]) < 65.).unwrap());
                    let id = d.stelle_hin(art, ort, 0.);
                    d.leute.iter_mut().find(|m| m.id == a).unwrap().arbeit = Some(id);
                }
                x.antworten.len()
            }
            _ => unreachable!(),
        };
        let beginnt = if was == Herold { (0..20).any(|_| d.herold()) } else { (0..20).any(|_| d.beginne(was)) };
        assert!(beginnt, "{was:?}");
        d.oeffentlich();
        let v = d.vorfall_fragt().unwrap();
        for k in 0..anzahl as u8 {
            let mut w = d.clone();
            assert!(w.entscheide(k), "{was:?}/{k}");
            assert!(w.vorfall_fragt().is_none());
            if let Klein(_) = was {
                match Welt::winterfrage(was) {
                    Some(Frage::Holz) => assert_eq!(w.stuben(), crate::winterfrage::STUBEN[k as usize]),
                    Some(Frage::Quartier) => assert_eq!(w.nachtgast.is_some(), k == 1),
                    Some(Frage::Eis) => {
                        assert_eq!(w.rutschtag(), k == 1);
                        assert_eq!(w.eisfeuer().len(), usize::from(k == 0));
                    }
                    _ => {}
                }
                w.klein_aus(None, v.id);
                assert!(w.vorfall.is_none());
            }
            match was {
                Fund | Klein(_) => {
                    for (zug, sicher) in d.zuege(v, k) {
                        if !sicher {
                            continue;
                        }
                        match zug {
                            Zug::Taler(n) => assert_eq!(w.taler - d.taler, n),
                            Zug::Ware(x, n) => assert_eq!(w.alles()[x as usize] - d.alles()[x as usize], n as i64),
                            Zug::Kopf(n) => assert_eq!(w.einwohner() as i32 - d.einwohner() as i32, n),
                        }
                    }
                }
                Hochzeit if k == 1 => assert_eq!(w.wer(v.mensch).unwrap().haushalt, w.wer(v.zweiter.unwrap()).unwrap().haushalt),
                Hochzeit => {
                    let f = w.feier.as_ref().unwrap();
                    assert_eq!(f.paar, Some((v.mensch, v.zweiter.unwrap())));
                    assert_eq!(f.ware, v.ware);
                }
                Wette if k != 2 => assert_eq!(w.taler, d.taler - crate::vorfall::EINSATZ),
                Herold => {
                    assert!(w.herren.angebot.is_none());
                    let preis = d.herren.angebot.as_ref().unwrap().taler;
                    let auftrag = w.herren.auftrag.as_ref().map(|a| a.taler);
                    match k {
                        0 => assert_eq!(auftrag, Some(preis)),
                        1 => assert_eq!(auftrag, None),
                        _ => assert!(auftrag.is_none_or(|t| t == preis * 3 / 2)),
                    }
                }
                Nachbar | Tausch if (k as usize) + 1 < anzahl => {
                    // Finish the delivery without the walk, then wait for the return gift.
                    assert_eq!(w.vorfall.as_ref().unwrap().wahl, Some(k));
                    let (x, mut fehlt) = v.ware.unwrap();
                    let mut traeger = w.wer(a).unwrap().clone();
                    for i in 0..w.bauten.len() {
                        let n = w.bauten[i].lager()[x].min(fehlt);
                        if n > 0 {
                            w.bauten[i].entnehmen(x, n);
                            traeger.aufnehmen(x, n);
                            w.uebergabe(&mut traeger, v.id);
                            fehlt -= n;
                        }
                    }
                    assert_eq!(fehlt, 0);
                    w.vorfall_sekunde();
                    assert!(w.vorfall.is_none());
                    if was == Nachbar {
                        assert_eq!(w.taler, d.taler);
                        let mut weiter = Welt::laden(&w.speichern()).unwrap();
                        weiter.zeit = (d.tag() as f64 + 3.5) * TAG as f64;
                        weiter.vorfall_sekunde();
                        w = weiter;
                    }
                    let mut waren = d.alles();
                    let mut taler = d.taler;
                    for (zug, _) in d.zuege(v, k) {
                        match zug {
                            Zug::Taler(n) => taler += n,
                            Zug::Ware(x, n) => waren[x as usize] += n as i64,
                            Zug::Kopf(_) => unreachable!(),
                        }
                    }
                    assert_eq!((w.alles(), w.taler), (waren, taler));
                }
                _ => {}
            }
            w.bilanz().unwrap();
        }
        println!("{was:?}: {anzahl}");
    }
}

#[test]
fn eine_antwort_kann_nicht_mit_mehl_aus_der_backstube_bezahlt_werden() {
    let mut w = Welt::neu(1);
    let haus = w.stelle_hin(Backstube, [35., 20.], 0.);
    let [_, b] = paar(&w);
    w.leute.iter_mut().find(|m| m.id == b).unwrap().arbeit = Some(haus);
    w.bau_mut(haus).unwrap().stelle_lager(Mehl, 2);
    w.mache(Mehl, 2);
    let id = zeige(&mut w, 41);
    // Both weighing the loaves and giving flour cost two sacks.
    for k in [0, 2] {
        assert!(!w.richte(id, k), "Weg {k} trotz leerem Lager, noch {} Mehl", w.bestand(Mehl));
    }
    w.bauten[0].stelle_lager(Mehl, 2);
    w.mache(Mehl, 2);
    assert!(w.richte(id, 2));
    assert_eq!(w.bestand(Mehl), 2);
    w.bilanz().unwrap();
}

fn vor_dem_regen(w: &mut Welt) {
    for h in 240..24 * 100 {
        w.zeit = h as f64 * TAG as f64 / 24.;
        if w.jahreszeit() == 2 && !w.himmel().schuettet(w.uhr()) && w.himmel().schuettet(w.uhr() + TAG as f64 / 24.) {
            return;
        }
    }
    panic!("Kein Herbstregen");
}

#[test]
fn ein_sturm_kostet_genau_das_angezeigte_korn() {
    let mut w = Welt::neu(1);
    vor_dem_regen(&mut w);
    let id = zeige(&mut w, 31);
    assert!(!w.richte(id, 0));
    w.bauten[0].stelle_lager(Korn, 2);
    w.mache(Korn, 2);
    assert!(w.richte(id, 0));
    assert_eq!(w.bestand(Korn), 0);
    w.bilanz().unwrap();
}

#[test]
fn das_essen_fuer_den_wintergast_muss_im_lager_sein() {
    use crate::klein::Frage;
    let mut w = Welt::neu(1);
    for b in &mut w.bauten {
        for x in Ware::ESSEN {
            b.stelle_lager(x, 0);
        }
    }
    let id = w.stelle_hin(Fischer, [33., 20.], 0.);
    w.bau_mut(id).unwrap().stelle_lager(Fisch, 2);
    assert!(!w.frage_geht(Frage::Quartier, 1));
}

#[test]
fn beim_fest_bittet_niemand_mehr_um_ein_fest() {
    let mut w = Welt::neu(1);
    bitte(&mut w, Anliegen::Fest);
    w.fest = 1.;
    let mut spaet = w.clone();
    w.bitten_pruefen();
    assert_eq!(w.bitten[0].stand, Stand::Vorbei);
    spaet.versprich(1, false);
    assert_eq!(spaet.haushalte[0].abgewiesen(), 0.);
}

#[test]
fn wer_die_truhe_bekam_freut_sich_ueber_die_taler() {
    for k in 0..2 {
        let mut w = Welt::neu(1);
        zeige(&mut w, 18);
        let mut w = nach_urteil(&w, k);
        let g = w.regie.wartet.pop().unwrap();
        assert_eq!(g.was, Fall::Dorf(DOPPELBODEN));
        let id = g.id;
        w.regie_zeigt(g);
        let mut w = Welt::laden(&w.speichern()).unwrap();
        let vorher = w.haushalte[k as usize].dank();
        assert!(w.richte(id, 0));
        assert!(w.haushalte[k as usize].dank() > vorher, "Truhe an Seite {k}");
    }
}

#[test]
fn der_bund_einer_hochzeit_wird_nicht_vom_boten_verkuerzt() {
    let mut w = nachbar();
    let id = brief(&mut w, Angebot::Bund);
    w.hochzeit(0, Mitgift::Taler).unwrap();
    let bis = w.herrschaften.vertraege.last().unwrap().bis;
    let _ = w.boten_antwort(id, true);
    assert_eq!(w.herrschaften.vertraege.last().unwrap().bis, bis);
}

#[test]
fn kein_zweiter_kohlkarren_statt_der_eigenen_bestellung() {
    let mut w = dorf();
    let mut o = winterfall(&w, crate::winterlage::Lage::Nachbar);
    o.haus = None;
    w.winter.lagen.push(o.clone());
    w.rang = crate::wunsch::Rang::Dorf;
    w.taler = 500;
    let mut vorher = w.clone();
    w.fuhre_bestellen(Korn).unwrap();
    assert!(!w.winter_entscheide(o.id, 0));
    assert!(vorher.winter_entscheide(o.id, 0));
    assert!(vorher.fuhre_bestellen(Korn).is_err());
}

#[test]
fn ein_abgerissenes_haus_kann_keinen_frostschaden_mehr_haben() {
    let mut w = dorf();
    let mut o = winterfall(&w, crate::winterlage::Lage::Frostkohl);
    o.haus = Some(w.bauten[1].id);
    w.winter.lagen.push(o.clone());
    w.bauten[1].abriss_beginnen();
    w.winter_sekunde();
    assert!(w.winterlagen().is_empty());
    assert!(!w.winterweg_geht(&o, 1));
}

#[test]
fn ohne_schnee_und_acker_keine_winterarbeit_auf_dem_hof() {
    let mut w = Welt::neu(1);
    w.stelle_hin(Bauernhof, [40., 20.], 0.);
    w.zeit = 16.5 * TAG as f64;
    w.rang = crate::wunsch::Rang::Hofdorf;
    w.winter.zuletzt = crate::winterlage::ANLAESSE.iter().filter(|a| a.lage != crate::winterlage::Lage::Winterarbeit).map(|a| (a.lage, w.tag() + 2)).collect();
    w.winterlage_stunde(12);
    assert!(!w.winterlagen().iter().any(|o| o.lage == crate::winterlage::Lage::Winterarbeit));
}

#[test]
fn wer_schon_kinder_hat_heiratet_nicht_statt_des_nachwuchses() {
    use crate::leute::{Rolle, Wer as Person};
    let mut w = dorf();

    for (i, wer) in [Person::Frau, Person::Mann].into_iter().enumerate() {
        let id = w.mensch(["Rosa", "Kurt"][i], wer, w.haushalte[i].id, Rolle::Dorf, w.bauten[i + 2].tuer(), 1);
        w.leute.iter_mut().find(|m| m.id == id).unwrap().gross = 1;
    }
    assert!(w.beginne(crate::vorfall::Sache::Hochzeit));
    let v = w.vorfall.as_ref().unwrap();
    for id in [v.mensch, v.zweiter.unwrap()] {
        let m = w.wer(id).unwrap();
        let erste = w.dorf().find(|p| p.haushalt == m.haushalt && p.wer == m.wer).unwrap();
        assert_ne!(id, erste.id, "{} ist bereits Vater oder Mutter", m.name);
    }
}

#[test]
fn zwei_elternpaare_warten_nicht_auf_die_erlaubnis_ihrer_eltern() {
    let mut w = Welt::neu(1);
    w.zeit = TAG as f64 * 2.5;
    let eltern: [u32; 2] = paar(&w);
    w.leute.retain(|m| eltern.iter().any(|id| m.id == *id || m.id == id + 1));
    assert!(w.fall_besetzt(11).is_none());
}

#[test]
fn das_zugesagte_haus_geht_an_die_richtige_familie() {
    for k in 0..2 {
        let mut w = Welt::neu(2);
        for h in w.haushalte.iter_mut().take(2) {
            h.haus = None;
        }
        let id = zeige(&mut w, 77);
        let erstes = w.bauten[2].id;
        w.bauten[3].abriss_beginnen();
        assert!(w.richte(id, k));
        let mut w = Welt::laden(&w.speichern()).unwrap();
        w.einziehen();
        assert_eq!(w.haushalte[k as usize].haus, Some(erstes), "Antwort {k}");
    }
}

#[test]
fn wer_schon_wohnt_bewirbt_sich_nicht_um_das_naechste_haus() {
    let mut w = Welt::neu(1);
    w.haushalte[4].haus = Some(w.stelle_hin(Wohnhaus, [42., 28.], 0.));
    assert!((0..10).all(|_| w.fall_besetzt(77).is_none()));
}

#[test]
fn der_feldwechsel_versetzt_keine_vogelscheuche() {
    let mut w = Welt::neu(1);
    let a = w.stelle_hin(Acker, [40., 20.], 0.);
    let b = w.stelle_hin(Acker, [40., -20.], 0.);
    let [wer, _] = paar(&w);
    w.leute.iter_mut().find(|m| m.id == wer).unwrap().arbeit = Some(a);
    let id = zeige(&mut w, KRAEHEN);
    let mut w = Welt::laden(&w.speichern()).unwrap();
    w.leute.iter_mut().find(|m| m.id == wer).unwrap().arbeit = Some(b);
    let mut mit = w.clone();
    mit.bau_mut(b).unwrap().scheuche = true;
    assert!(mit.richte(id, 2));
    assert!(mit.bau(a).unwrap().scheuche);
    assert!(w.richte(id, 2));
    assert!(w.bau(a).unwrap().scheuche && !w.bau(b).unwrap().scheuche);
}

#[test]
fn das_geld_fuer_das_wunderoel_wechselt_wirklich_den_beutel() {
    let mut w = dorf();
    w.zeit = TAG as f64 * 2.5;
    let id = zeige(&mut w, 54);
    let geld = |w: &Welt| [0, 1].map(|i| w.haushalte[i].beutel());
    let [a, b] = geld(&w);
    assert!(w.richte(id, 0));
    assert_eq!(geld(&w), [a + 200, b - 200]);
}

#[test]
fn die_strafe_kommt_aus_dem_beutel_des_nachbarn() {
    for (fall, n) in [(4, 3), (13, 2), (46, 2), (47, 2), (48, 3)] {
        let mut w = dorf();
        let f = &FAELLE[fall as usize];
        if f.wenn.contains(&NACHTS) {
            w.zeit = TAG as f64 * 2.99;
        }
        if fall == 47 {
            wald_ins_revier(&mut w, fall);
            w.zeit = 6.5 * TAG as f64;
        }
        if fall == 13 {
            let h = w.haushalte[1].id;
            w.leute.iter_mut().find(|m| m.wer == crate::leute::Wer::Kind && m.haushalt == h).unwrap().name = "Agnes".into();
        }
        let [a, b] = paar(&w);
        for (wer, art) in [(a, if let Wer::In(art) = f.wer { Some(art) } else { None }), (b, if let Mit::In(art) = f.mit { Some(art) } else { None })] {
            if let Some(art) = art {
                let id = w.stelle_hin(art, [40., 20.], 0.);
                w.leute.iter_mut().find(|m| m.id == wer).unwrap().arbeit = Some(id);
            }
        }
        let id = zeige(&mut w, fall);
        let b = w.haushalte[1].beutel();
        let k = w.taler;
        w.geld_zaehlen();
        assert!(w.richte(id, 0));
        assert_eq!(w.taler, k + n);
        assert_eq!(w.haushalte[1].beutel(), b - 100 * n);
    }
}

#[test]
fn schulden_beim_klick_zeigen_den_wirklich_pfaendbaren_betrag() {
    let mut w = dorf();
    let h = &mut w.haushalte[0];
    h.stelle_beutel(300, h.verdient(), 500, h.besteuert());
    w.steuer.fall = Some(h.id);
    w.steuer.fall_seit = w.zeit;
    w.geld_zaehlen();
    w.handel_fragt();
    let g = w.regie.wartet.pop().unwrap();
    let id = g.id;
    w.regie_zeigt(g);
    let h = &mut w.haushalte[0];
    h.stelle_beutel(100, h.verdient(), h.schuldet(), h.besteuert());
    w.geld_zaehlen();
    w.regie_sekunde();
    let vorher = w.taler;
    let preis = w.gelegenheit(id).unwrap().wege[2].zuege();
    assert!(w.richte(id, 2));
    assert_eq!(preis, [Zug::Taler(w.taler - vorher)]);
}

#[test]
fn ohne_kinder_fragt_niemand_fuer_sein_kind() {
    let mut w = Welt::neu(2);
    w.leute.retain(|m| m.wer != crate::leute::Wer::Kind);
    for k in [9, 13, 38, 46, 70, 77, 84] {
        assert!(w.fall_besetzt(k).is_none(), "Fall {k}");
    }
}

#[test]
fn wer_von_seiner_kleinen_erzaehlt_hat_eine_tochter() {
    let mut w = dorf();
    for m in w.leute.iter_mut().filter(|m| m.wer == crate::leute::Wer::Kind) {
        m.name = "Konrad".into();
    }
    assert!(w.fall_besetzt(13).is_none());
}

#[test]
fn ohne_bach_kein_streit_ums_bachwasser() {
    let mut w = Welt::neu(1);
    w.zeit = 6.5 * TAG as f64;
    assert_eq!(w.jahreszeit(), 1);
    w.land.laeufe.clear();
    assert!(!w.fall_passt(&FAELLE[33]));
}

#[test]
fn vor_der_dunkelheit_ist_nicht_mitternacht() {
    let mut w = dorf();
    w.zeit = 2. * TAG as f64;
    assert!(!w.fall_passt(&FAELLE[24]));
}

#[test]
fn ohne_tor_klopft_niemand_ans_tor() {
    let mut w = Welt::neu(1);
    w.zeit = TAG as f64 * 23. / 24.;
    assert!(!w.hat(Tor));
    assert!(!w.fall_passt(&FAELLE[134]));
}

#[test]
fn zwei_haeuser_sprechen_ueber_die_funken() {
    let mut w = dorf();
    let b = w.stelle_hin(Schmiede, [40., 20.], 0.);
    let [_, id] = paar(&w);
    w.leute.iter_mut().find(|m| m.id == id).unwrap().arbeit = Some(b);
    for h in &mut w.haushalte {
        h.haus = None;
    }
    assert!(w.fall_besetzt(42).is_none());
}

#[test]
fn nur_ein_alter_holzfaeller_muss_die_axt_abgeben() {
    let mut w = dorf();
    assert!(w.fall_besetzt(50).is_none());
    let b = w.stelle_hin(Holzfaeller, [40., 20.], 0.);
    let [id, _] = paar(&w);
    let m = w.leute.iter_mut().find(|m| m.id == id).unwrap();
    m.gesicht = 0;
    m.arbeit = Some(b);
    assert!(w.fall_besetzt(50).is_none());
}

#[test]
fn ohne_ernte_und_baustelle_kein_wettlauf_um_das_korn() {
    let mut w = dorf();
    let a = w.stelle_hin(Acker, [40., 20.], 0.);
    vor_dem_regen(&mut w);
    let [id, _] = paar(&w);
    w.leute.iter_mut().find(|m| m.id == id).unwrap().arbeit = Some(a);
    assert!(!(w.fall_passt(&FAELLE[56]) && w.fall_besetzt(56).is_some()));
}

#[test]
fn bei_tageslicht_klopft_niemand_mehr_um_mitternacht() {
    let mut w = Welt::neu(1);
    w.zeit = TAG as f64 * 23. / 24.;
    let id = zeige(&mut w, 134);
    w.zeit = TAG as f64 * 1.5;
    let mut spaet = w.clone();
    w.regie_sekunde();
    assert!(w.gelegenheit(id).is_none());
    assert!(!spaet.richte(id, 0));
}

#[test]
fn wenn_der_mueller_geht_gibt_es_nichts_mehr_zu_entscheiden() {
    let mut w = dorf();
    let m = w.stelle_hin(Muehle, [40., 20.], 0.);
    let [_, id] = paar(&w);
    w.leute.iter_mut().find(|m| m.id == id).unwrap().arbeit = Some(m);
    let g = w.fall_besetzt(40).unwrap();
    w.regie_zeigt(g);
    w.leute.iter_mut().find(|m| m.id == id).unwrap().arbeit = None;
    w.regie_sekunde();
    assert!(w.gelegenheiten().is_empty());
}

#[test]
fn das_geerntete_korn_steht_nicht_noch_einmal_auf_dem_feld() {
    let mut w = dorf();
    let a = w.stelle_hin(Acker, [40., 20.], 0.);
    let b = w.stelle_hin(Wohnhaus, [40., -20.], 0.);
    w.bau_mut(b).unwrap().stelle_bau(0.6, None);
    w.bau_mut(a).unwrap().reif = 5;
    vor_dem_regen(&mut w);
    let [id, _] = paar(&w);
    w.leute.iter_mut().find(|m| m.id == id).unwrap().arbeit = Some(a);
    let g = zeige(&mut w, 56);
    for (k, rest) in [(0, 1), (2, 3)] {
        let mut d = w.clone();
        assert!(d.richte(g, k));
        assert_eq!(d.bau(a).unwrap().reif, 5);
        let d = nach_urteil(&w, k);
        assert_eq!(d.bau(a).unwrap().reif, rest);
        d.bilanz().unwrap();
    }
}

#[test]
fn das_feuer_gegen_die_woelfe_brennt_am_waldrand_weiter() {
    let mut w = dorf();
    w.zeit = TAG as f64 * 2.99;
    let id = zeige(&mut w, 95);
    let ort = w.gelegenheit(id).unwrap().ort;
    let mut w = nach_urteil(&w, 0);
    w.zeit += TAG as f64 / 12.;
    assert_eq!(w.waldfeuer(), Some(ort));
    w.zeit += TAG as f64 / 3.;
    assert_eq!(w.waldfeuer(), None);
}

#[test]
fn frisch_aufgehacktes_eis_braucht_keinen_zweiten_helfer() {
    use crate::winterlage::Lage;
    let mut w = dorf();
    w.zeit = TAG as f64 * 18.5;
    w.eis.dick = 10.;
    let mut o = winterfall(&w, Lage::Brunnen);
    o.ort = crate::hof::PLATZ;
    o.haus = None;
    w.winter.lagen.push(o.clone());
    assert!(w.winter_entscheide(o.id, 1));
    w.wintertat(o.id);
    w.zeit += TAG as f64 / 4.;
    w.winter_sekunde();
    assert!(w.winterlagen().is_empty());
    assert!(!w.winterweg_geht(&o, 1));
}

#[test]
fn alle_geschaefte_bis_zum_schuldspruch() {
    use crate::{
        anlass::{Anlass, Geschaeft::*},
        leute::{Rolle, Wer},
        markt::{Gast, Haendler},
    };
    let mut basis = dorf();
    let ort = basis.bauten[0].tuer();
    let id = 677;
    basis.mensch("Knut", Wer::Mann, 0, Rolle::Haendler(id), ort, 1);
    basis.haendler.push(Haendler {
        id,
        gast: Gast::Kornhaendler,
        wagen: crate::Vorrat::von(&[(Korn, 8)]),
        taler: 50,
        gehandelt: [0; crate::WAREN],
        platz: ort,
        blick: ort,
        da: true,
        geschlafen: false,
        ausgeruht: false,
        umsatz: 0,
        auftrag: [0; crate::WAREN],
        gesehen: true,
        gefragt: true,
    });
    let schuld = basis.haushalte[0].id;
    let fragen = [Posten { haendler: id, ware: Korn, menge: 8, preis: 8 }, Nachfrage { partner: 0, feind: 1, ware: Korn, mehr: 2 }, Schuld { haushalt: schuld, taler: 5 }];
    for was in fragen {
        let mut d = basis.clone();
        if let Schuld { haushalt, .. } = was {
            d.steuer.fall = Some(haushalt);
            d.steuer.fall_seit = d.zeit;
            let h = &mut d.haushalte[0];
            h.stelle_beutel(h.beutel(), h.verdient(), 500, h.besteuert());
        } else {
            let a = Anlass { id, was: was.clone(), ort, seit: d.zeit, bis: d.zeit + 300. };
            d.handel = serde_json::from_value(serde_json::json!({"offen":[a]})).unwrap();
        }
        d.geld_zaehlen();
        d.handel_fragt();
        let g = d.regie.wartet.pop().unwrap();
        let id = g.id;
        d.regie_zeigt(g);
        for k in 0..3 {
            let mut w = d.clone();
            let preis = w.gelegenheit(id).unwrap().wege[k as usize].zuege();
            let vorher = (w.taler, w.alles());
            assert!(w.richte(id, k), "{was:?}/{k}");
            assert!(w.gelegenheit(id).is_none());
            assert!(!w.richte(id, k));
            for z in preis {
                match z {
                    Zug::Taler(n) => assert_eq!(w.taler - vorher.0, n),
                    Zug::Ware(x, n) => assert_eq!(w.alles()[x as usize] - vorher.1[x as usize], n as i64),
                    _ => unreachable!(),
                }
            }
            w.bilanz().unwrap();
            w.geldbilanz().unwrap();
        }
    }
}

#[test]
fn wer_den_vorschuss_erhaelt_und_wer_ihn_zurueckzahlt() {
    let mut w = dorf();
    w.zeit = 2.5 * TAG as f64;
    let vorher = w.clone();
    let id = zeige(&mut w, 15);
    let mut sofort = w.clone();
    assert!(sofort.richte(id, 0));
    assert_eq!(sofort.haushalte[0].beutel(), vorher.haushalte[0].beutel() + 3 * crate::steuer::PFENNIG);
    assert_eq!(sofort.haushalte[1].beutel(), vorher.haushalte[1].beutel() - 3 * crate::steuer::PFENNIG);
    sofort.geldbilanz().unwrap();
    assert!(w.richte(id, 2));
    assert_eq!(w.haushalte[0].beutel(), vorher.haushalte[0].beutel() + 3 * crate::steuer::PFENNIG);
    let mut w = Welt::laden(&w.speichern()).unwrap();
    let g = w.regie.wartet.pop().unwrap();
    assert_eq!(g.was, Fall::Dorf(RUECKZAHLUNG));
    let rueck = g.id;
    w.regie.offen.push(g);
    let mut arm = w.clone();
    arm.haushalte[1].beutel_leeren();
    assert!(!arm.richte(rueck, 0));
    assert_eq!(arm.taler, vorher.taler - 3);
    assert!(w.richte(rueck, 0));
    assert_eq!(w.taler, vorher.taler + 1);
    assert_eq!(w.haushalte[1].beutel(), vorher.haushalte[1].beutel() - 4 * crate::steuer::PFENNIG);
    w.geldbilanz().unwrap();
}

#[test]
fn der_alte_soldat_steht_an_einem_tor() {
    let mut w = dorf();
    w.zeit = 12.5 * TAG as f64;
    assert!(!w.hat(Tor));
    assert!(!w.fall_passt(&FAELLE[69]));
    w.stelle_hin(Tor, [39., 14.], 0.);
    assert!(w.fall_passt(&FAELLE[69]));
}

#[test]
fn kein_sturm_und_keine_nassen_bretter_bei_trockenem_wetter() {
    let mut w = dorf();
    w.stelle_hin(Acker, [40., 20.], 0.);
    let b = w.stelle_hin(Wohnhaus, [40., -20.], 0.);
    w.bau_mut(b).unwrap().stelle_bau(0.6, None);
    w.zeit = (10 * 24..15 * 24).map(|h| h as f64 * TAG as f64 / 24.).find(|&t| (0..=12).all(|i| !w.himmel().faellt(t + i as f64 * TAG as f64 / 48.))).unwrap();
    assert_eq!(w.jahreszeit(), 2);
    assert!(!w.fall_passt(&FAELLE[31]));
    assert!(!w.fall_passt(&FAELLE[56]));
    vor_dem_regen(&mut w);
    assert!(w.fall_passt(&FAELLE[31]));
    assert!(w.fall_passt(&FAELLE[56]));
}

fn nach_urteil(w: &Welt, k: u8) -> Welt {
    let mut neu = Welt::laden(&w.speichern()).unwrap();
    let id = w.gelegenheiten()[0].id;
    assert!(neu.richte(id, k), "{:?}/{k}", w.gelegenheiten()[0].was);
    let mut neu = Welt::laden(&neu.speichern()).unwrap();
    while let Some(v) = neu.regie.vollzug.pop() {
        neu.vollbracht(&v);
    }
    neu.bilanz().unwrap();
    neu.geldbilanz().unwrap();
    Welt::laden(&neu.speichern()).unwrap()
}

#[test]
fn kleine_portionen_sparen_bis_zum_fruehling_und_zaubern_keinen_kohl() {
    let mut w = dorf();
    w.zeit = 18.5 * TAG as f64;
    zeige(&mut w, 68);
    for k in 0..2 {
        let mut neu = nach_urteil(&w, k);
        assert_eq!(neu.alles(), w.alles());
        assert_eq!(neu.kelle(0, 8), if k == 0 { 6 } else { 8 });
        // With the first morning of spring the bowls are full again.
        let erster = (neu.tag() + 1..).find(|&t| crate::kalender::im_jahr(t) == 0).unwrap();
        neu.zeit = (erster as f64 + 6. / 24.) * TAG as f64;
        neu.winterlage_stunde(6);
        assert_eq!(neu.ration(), crate::winterlage::Ration::Voll);
    }
}

fn heiratswillige(w: &mut Welt) -> [u32; 2] {
    use crate::leute::{Rolle, Wer};
    let mut kinder = [0; 2];
    for (i, wer) in [Wer::Frau, Wer::Mann].into_iter().enumerate() {
        let id = w.mensch(["Rosa", "Kurt"][i], wer, w.haushalte[i].id, Rolle::Dorf, w.bauten[i + 2].tuer(), 1);
        w.leute.iter_mut().find(|m| m.id == id).unwrap().gross = 1;
        kinder[i] = id;
    }
    kinder
}

#[test]
fn die_mitgift_fuehrt_in_einen_eigenen_haushalt() {
    let mut w = dorf();
    let kinder = heiratswillige(&mut w);
    w.zeit = 2.5 * TAG as f64;
    let g = w.fall_mit(11, kinder[0], Some(kinder[1])).unwrap();
    w.regie_zeigt(g);
    let mut w = nach_urteil(&w, 0);
    let g = w.regie.wartet.pop().unwrap();
    assert_eq!(g.was, Fall::Dorf(MITGIFT));
    w.regie_zeigt(g);
    for k in 0..3 {
        let neu = nach_urteil(&w, k);
        let [a, b] = kinder.map(|id| neu.wer(id).unwrap().haushalt);
        assert_eq!(a == b, k != 2);
        assert_eq!(neu.haushalte.len(), w.haushalte.len() + usize::from(k != 2));
    }
}

#[test]
fn der_alte_uebergibt_die_axt() {
    let mut w = dorf();
    let id = w.stelle_hin(Holzfaeller, [38., -20.], 0.);
    let [a, _] = paar(&w);
    let m = w.leute.iter_mut().find(|m| m.id == a).unwrap();
    m.gesicht = 7;
    m.arbeit = Some(id);
    w.zeit = 2.5 * TAG as f64;
    zeige(&mut w, 50);
    for k in 0..3 {
        let neu = nach_urteil(&w, k);
        assert_eq!(neu.wer(a).unwrap().arbeit == Some(id), k == 2);
        assert_eq!(neu.haende(id), 1);
    }
}

#[test]
fn das_reisekind_kommt_gesund_zurueck() {
    let mut w = dorf();
    w.zeit = 2.5 * TAG as f64;
    zeige(&mut w, 70);
    let h = w.haushalte[0].id;
    let kinder = |w: &Welt| {
        w.dorf().filter(|m| m.haushalt == h && m.wer == crate::leute::Wer::Kind && m.tot().is_none() && !m.fort).map(|m| m.id).collect::<std::collections::BTreeSet<_>>()
    };
    for (k, tage) in [(0, 5), (1, 0), (2, 3)] {
        let mut neu = nach_urteil(&w, k);
        assert_eq!(kinder(&neu).len() + usize::from(k != 1), kinder(&w).len());
        assert_eq!(neu.einwohner(), w.einwohner());
        if tage > 0 {
            let (m, _) = neu.regie.reise.as_ref().unwrap();
            assert!(neu.wer(m.id).is_none() && m.tot().is_none() && !m.fort);
            neu.zeit += tage as f64 * TAG as f64 - 1.;
            neu.regie_sekunde();
            assert!(neu.regie.reise.is_some());
            neu = Welt::laden(&neu.speichern()).unwrap();
            neu.zeit += 1.;
        }
        neu.regie_sekunde();
        let neu = Welt::laden(&neu.speichern()).unwrap();
        assert_eq!(kinder(&w), kinder(&neu));
        assert!(neu.regie.reise.is_none());
        assert_eq!(neu.einwohner(), w.einwohner());
    }
}

fn wald_ins_revier(w: &mut Welt, nr: u8) {
    match nr {
        7 => {
            let ort = w.im_freien([26., 0.], 1.);
            w.land.baeume.push(crate::Baum::neu(ort, 1, 0., 1.));
        }
        47 => {
            for ort in [[26., 0.], [22., 0.], [26., 4.]] {
                w.land.baeume.push(crate::Baum::setzling_fuer(ort));
            }
        }
        _ => {}
    }
}

#[test]
fn foerster_und_holzfaeller_hinterlassen_spuren() {
    for (nr, art) in [(7, Holzfaeller), (47, Foerster)] {
        let mut w = dorf();
        wald_ins_revier(&mut w, nr);
        let id = w.stelle_hin(art, [38., -20.], 0.);
        let [a, _] = paar(&w);
        w.leute.iter_mut().find(|m| m.id == a).unwrap().arbeit = Some(id);
        w.zeit = 6.5 * TAG as f64;
        let vorher = w.stuempfe.len();
        zeige(&mut w, nr);
        assert_eq!(w.stuempfe.len() - vorher, if nr == 47 { 3 } else { 0 });
        let g = &w.gelegenheiten()[0];
        let zahl = |w: &Welt| w.land.baeume.iter().filter(|b| b.gefaellt.is_none() && if nr == 7 { b.form == 1 } else { b.setzling() }).count() as i32;
        for k in 0..g.wege.len() as u8 {
            let mut neu = nach_urteil(&w, k);
            match (nr, k) {
                (7, 0) => {
                    assert_eq!(zahl(&neu) - zahl(&w), -1);
                    assert_eq!(neu.alles()[Stamm as usize] - w.alles()[Stamm as usize], 2);
                    assert!(neu.land.baeume.iter().any(|b| b.ort == g.ort && b.gefaellt.is_some()));
                }
                (7, 1) => {
                    let i = neu.eiche(g.ort).unwrap();
                    assert_ne!(neu.naechster_baum(g.ort, g.ort), Some(i));
                    assert_eq!(zahl(&neu), zahl(&w));
                }
                (47, 2) => {
                    assert_eq!(zahl(&neu) - zahl(&w), 6);
                    let n = w.land.baeume.len();
                    let gestern = neu.land.baeume[n].wuchs;
                    neu.land.ein_tag(&mut neu.zufall, &neu.bauten);
                    assert!(neu.land.baeume[n..].iter().all(|b| b.wuchs > gestern));
                }
                _ => assert_eq!(zahl(&neu), zahl(&w)),
            }
        }
    }
}

#[test]
fn zur_andacht_bleibt_der_hahn_zu_und_am_freien_nachmittag_offen() {
    for nr in [36, 107] {
        let mut w = dorf();
        if !w.hat(Kapelle) {
            w.stelle_hin(Kapelle, [-38., 20.], 0.);
        }
        let t = w.stelle_hin(Taverne, [38., -20.], 0.);
        w.bau_mut(t).unwrap().einlagern(Bier, 3);
        w.mache(Bier, 3);
        let [a, b] = paar(&w);
        w.leute.iter_mut().find(|m| m.id == b).unwrap().arbeit = Some(t);
        w.zeit = 2.5 * TAG as f64;
        zeige(&mut w, nr);
        for k in 0..3 {
            let mut d = nach_urteil(&w, k);
            for (tag, stunde) in [(2, 17.5), (3, 17.5), (3, 18.5), (4, 18.5), (10, 18.5), (10, 11.)] {
                d.zeit = (tag as f64 + stunde / 24.) * TAG as f64;
                let wirt = d.wer(b).unwrap().clone();
                let ruhetag = nr == 107 && (tag == 3 || tag == 10) && stunde > 13.;
                let zu = stunde < 17. || nr == 36 && k != 1 && stunde < 18.;
                assert_eq!(d.bewirten(&wirt, &mut Default::default()), !zu, "{nr}/{k}, Tag {tag}, Stunde {stunde}");
                if zu {
                    assert!(!d.schankplatz(&wirt, &mut Default::default()));
                }
                assert_eq!(d.hat_frei(a), ruhetag && k != 1);
                assert_eq!(d.hat_frei(b), ruhetag && k == 0);
            }
        }
    }
}

#[test]
fn der_zaun_wandert_am_tatsaechlichen_beet() {
    let mut w = dorf();
    let a = paar(&w)[0];
    let b = w.heim(w.wer(a).unwrap().haushalt);
    let ort = |w: &Welt| {
        let haus = w.bau(b).unwrap();
        let hinten = haus.garten([0., -0.55]);
        w.gartenzaun(haus, move |s| crate::abstand(s.ort, hinten) < 1.6).next().unwrap().ort
    };
    let frueher = ort(&w);
    zeige(&mut w, 3);
    assert!((crate::abstand(frueher, ort(&w)) - 0.8).abs() < 0.01);
    for (k, versatz) in [(0, 0.), (1, 0.8), (2, 0.4)] {
        let neu = nach_urteil(&w, k);
        assert!((crate::abstand(frueher, ort(&neu)) - versatz).abs() < 0.01);
    }
}

#[test]
fn aus_aelteren_staenden_kommen_weder_die_wohnfrage_noch_ein_zweiter_hausstand() {
    let mut w = dorf();
    let paar = heiratswillige(&mut w);
    let g = w.fall_mit(WIEGE, paar[0], Some(paar[1])).unwrap();
    w.regie.wartet.push(g.clone());
    let mut neu = Welt::laden(&w.speichern()).unwrap();
    assert!(neu.regie.wartet.is_empty());
    assert_eq!(neu.wer(paar[0]).unwrap().haushalt, neu.wer(paar[1]).unwrap().haushalt);
    neu.regie.offen.push(g);
    let neu = Welt::laden(&neu.speichern()).unwrap();
    assert_eq!(neu.haushalte.len(), w.haushalte.len() + 1);
    assert!(neu.regie.offen.is_empty());
    neu.geldbilanz().unwrap();
}

#[test]
fn ein_erlass_ueberholt_die_essensfrage_noch_vor_dem_schoepfen() {
    let mut w = dorf();
    w.zeit = 18.5 * TAG as f64;
    let id = zeige(&mut w, 68);
    w.verkuende(crate::erlass::Erlass::KleineRationen).unwrap();
    assert!(!w.richte(id, 1));
    w.regie_sekunde();
    assert!(w.gelegenheit(id).is_none());
}

#[test]
fn ohne_eiche_kein_holz_und_keine_falsche_erfolgsmeldung() {
    let mut w = dorf();
    wald_ins_revier(&mut w, 7);
    let id = w.stelle_hin(Holzfaeller, [38., -20.], 0.);
    let [a, _] = paar(&w);
    w.leute.iter_mut().find(|m| m.id == a).unwrap().arbeit = Some(id);
    let g = zeige(&mut w, 7);
    let i = w.eiche(w.gelegenheit(g).unwrap().ort).unwrap();
    let mut alt = w.clone();
    alt.land.baeume[i].gefaellt = Some(0.);
    assert!(!alt.richte(g, 0));
    let vorher = w.alles();
    assert!(w.richte(g, 0));
    assert_eq!(vorher, w.alles());
    let v = w.regie.vollzug.pop().unwrap();
    w.land.baeume[i].gefaellt = Some(0.);
    let meldungen = w.gemeldet;
    w.vollbracht(&v);
    assert_eq!(w.gemeldet, meldungen);
    assert_eq!(vorher, w.alles());
}
