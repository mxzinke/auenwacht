//! The purses, the tax and the market that runs by itself: no penny is lost, and every lever does something.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use kasse::Posten;
use markt::Gast;
use regeln::{
    leute::Rolle,
    steuer::*,
    welt::{Grund, Was},
    *,
};

fn schritt(w: &mut Welt, s: &mut spieler::Suche) {
    w.schritt();
    if w.takt % 100 == 0 {
        spieler::regiere(w, s);
    }
}
/// A village of so many days, ruled by the plain player.
fn dorf(saat: u64, tag: u32, stunde: f32) -> Welt {
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    while w.tag() < tag || w.stunde() < stunde {
        schritt(&mut w, &mut s);
    }
    w
}
fn bis(w: &mut Welt, tage: f32, mut f: impl FnMut(&Welt) -> bool) -> bool {
    let ende = w.zeit + (tage * TAG) as f64;
    while w.zeit < ende {
        w.schritt();
        if f(w) {
            return true;
        }
    }
    false
}
fn hinein(w: &mut Welt, x: Ware, n: u16) {
    w.bauten[0].einlagern(x, n);
    w.buch.rein[x as usize] += n as i64;
}
fn leeren(w: &mut Welt, ist: impl Fn(Ware) -> bool) {
    for i in 0..w.bauten.len() {
        for x in Ware::ALLE.into_iter().filter(|x| ist(*x)) {
            let n = w.bauten[i].nimm_hoechstens(x, u16::MAX);
            w.buch.raus[x as usize] += n as i64;
        }
    }
}
/// Whatever the player asks for, whoever comes or goes: every penny is somewhere, every house is visited in its turn,
/// and what is written in the book is in the chest.
#[test]
fn kein_pfennig_geht_verloren() {
    std::thread::scope(|t| {
        for (saat, satz) in [(1, 10), (2, 40)] {
            t.spawn(move || {
                let mut w = Welt::neu(saat);
                let mut s = spieler::Suche::default();
                s.satz = Some(satz);
                let (mut stunde, start) = (99, w.taler);
                while w.tag() < 12 {
                    schritt(&mut w, &mut s);
                    if w.stunde() as u32 == stunde {
                        continue;
                    }
                    stunde = w.stunde() as u32;
                    w.geldbilanz().unwrap_or_else(|e| panic!("Saat {saat}, Tag {} um {stunde}: {e}", w.tag()));
                    w.bilanz().unwrap();
                    assert!(w.haushalte.iter().all(|h| h.beutel() >= 0) && w.steuer.kasten >= 0 && w.taler >= 0);
                    if stunde == 23 {
                        assert!(w.tag() >= kalender::RUNDE || w.taler == start + w.woche().iter().sum::<i32>(), "im Buch steht etwas anderes");
                        let spaet = w.haushalte.iter().filter(|h| w.tag() + 1 > h.besteuert() + STEUERTAGE + 2 && h.verdient() > 0).count();
                        assert!(spaet * 4 <= w.haushalte.len(), "Saat {saat}, Tag {}: bei {spaet} Häusern war lange keiner", w.tag());
                    }
                }
                let v = Welt::laden(&w.speichern()).unwrap();
                v.geldbilanz().unwrap();
                assert_eq!(v.volksvermoegen(), w.volksvermoegen());
            });
        }
    });
}
/// Somebody walks from door to door. What he has in his purse is not in the chest before he is there.
#[test]
fn das_geld_zaehlt_erst_in_der_burg() {
    let mut w = dorf(1, 6, 6.);
    (w.ohne_vorfaelle, w.steuer.von_hand, w.kerben) = (true, true, [None; WAREN]);
    // The next pedlar can still deliver yesterday's order during the round.
    w.haendler.clear();
    w.bestellt = [0; WAREN];
    w.bitten.clear();
    (w.regie, w.vorfall) = Default::default();
    w.haushalte.iter_mut().for_each(|h| h.stelle_beutel(1500, 900, h.schuldet(), 0));
    w.geld_zaehlen();
    let taler = w.taler;
    assert!(bis(&mut w, 0.5, |w| w.steuer.sammler.iter().any(|s| s.geld > 0)), "niemand geht los");
    assert_eq!(w.taler, taler, "unterwegs zählt es nicht");
    let s = w.steuer.sammler[0].clone();
    assert!(w.ist_sammler(s.mensch));
    // Saved on the way it goes on from there.
    let mut v = Welt::laden(&w.speichern()).unwrap();
    for w in [&mut w, &mut v] {
        assert!(bis(w, 0.5, |w| w.steuer.sammler.is_empty()), "sie kommen nicht zurück");
        assert!(w.taler > taler && w.meldungen.iter().any(|m| matches!(m.was, Was::Abgabe(n) if n > 0)));
        assert!(w.woche()[Posten::Zehnt as usize] > 0);
        w.geldbilanz().unwrap();
    }
    assert_eq!(w.speichern(), v.speichern());
    let da = w.haushalte.iter().filter(|h| h.besteuert() == w.tag() + 1).count();
    assert!(da * 3 >= w.haushalte.len() * 2, "nur an {da} von {} Türen", w.haushalte.len());
}
/// The lever is felt over days, not at once, it has a name, and up to the tithe nobody minds.
#[test]
fn die_laune_folgt_ueber_tage() {
    let nach = |satz: u8, tage: f32| {
        let mut w = Welt::neu(3);
        w.ohne_vorfaelle = true;
        w.befehl(Befehl::Steuersatz(satz)).unwrap();
        bis(&mut w, tage, |_| false);
        let g = w.haushalte[0].gruende().iter().find(|g| matches!(g.0, Grund::Steuer | Grund::Milde)).copied();
        (w.steuer.gefuehlt, g)
    };
    assert_eq!(nach(ZEHNT, 1.).1, None);
    let (bald, spaeter) = (nach(40, 1.), nach(40, 5.));
    assert!(bald.0 < 22. && spaeter.0 > 33., "{bald:?} {spaeter:?}");
    let schwere = |g: Option<(Grund, f32)>| g.filter(|g| g.0 == Grund::Steuer).map(|g| g.1).unwrap();
    assert!(schwere(spaeter.1) < 1.5 * schwere(bald.1));
    assert!(matches!(nach(0, 3.).1, Some((Grund::Milde, n)) if n > 0.05));
    let laune: Vec<f32> = (0..=HOECHSTSATZ).map(|s| steuerlaune(s as f32)).collect();
    assert!(laune.windows(2).all(|p| p[1] <= p[0]) && laune[10] == 0.);
}
/// What the slider promises: nothing for nothing, more for more, and above a third less again.
/// Nobody is at war here: then the dealers pay more than anybody could have foreseen.
#[test]
fn die_vorschau_hat_einen_gipfel() {
    let (mut w, mut s) = (Welt::neu(1), spieler::Suche::default());
    while w.tag() < 8 || w.stunde() < 12. {
        schritt(&mut w, &mut s);
        w.handel.teuerung = None;
    }
    let taler: Vec<f32> = (0..=HOECHSTSATZ).map(|s| w.steuer_vorschau(s).taler).collect();
    let gipfel = (0..taler.len()).max_by(|a, b| taler[*a].total_cmp(&taler[*b])).unwrap();
    assert_eq!(taler[0], 0.);
    assert!((22..=38).contains(&gipfel) && taler[25] > 1.5 * taler[10] && taler[50] < taler[gipfel], "Gipfel bei {gipfel}: {taler:?}");
    // And it is about right: what really comes in over the next days.
    let da = |w: &Welt| w.taler * PFENNIG + w.steuer.krume + w.steuer.stand + w.steuer.sammler.iter().map(|s| s.geld).sum::<i32>();
    let (vorher, erwartet) = (da(&w), taler[10] * 4.);
    w.ohne_vorfaelle = true;
    let ende = w.zeit + (4. * TAG) as f64;
    while w.zeit < ende {
        w.schritt();
        w.handel.teuerung = None;
    }
    let kam = (da(&w) - vorher) as f32 / 100. - (w.woche()[Posten::Hilfe as usize] + w.woche()[Posten::Einkauf as usize]) as f32;
    assert!(kam > 0.4 * erwartet && kam < 2.2 * erwartet, "{kam:.1} statt {erwartet:.1}: {:?}", w.woche());
    w.befehl(Befehl::Steuersatz(255)).unwrap();
    assert_eq!(w.steuer.satz, HOECHSTSATZ);
}
/// Ten per cent keeps everybody. With half of everything gone one family after the other packs, fed and warm as they are.
#[test]
fn zu_hohe_steuern_leeren_das_dorf() {
    let start = dorf(1, 6, 5.);
    let nach = |satz: u8| {
        let mut w = start.clone();
        w.ohne_vorfaelle = true;
        w.befehl(Befehl::Steuersatz(satz)).unwrap();
        let mut gepackt = 0;
        for _ in 0..9 {
            hinein(&mut w, Ware::Brot, 20);
            hinein(&mut w, Ware::Brennholz, 20);
            bis(&mut w, 1., |_| false);
            gepackt = gepackt.max(w.haushalte.iter().filter(|h| h.koffer()).count());
        }
        w.geldbilanz().unwrap();
        (w.einwohner(), gepackt)
    };
    let (gut, schlecht) = (nach(10), nach(50));
    assert_eq!(gut.1, 0);
    assert!(schlecht.1 > 0 && schlecht.0 + 6 < gut.0, "{schlecht:?} statt {gut:?}");
}
/// Nobody can say when one comes, but iron and salt are never far. It is the same whoever asks, and in the first year about as much as when they came by the calendar.
#[test]
fn haendler_kommen_wie_es_ihnen_passt() {
    let tage = 12 * markt::SPANNE;
    let (mut zahl, mut am, mut leer, mut zwei) = (0, [0u32; markt::SPANNE as usize], 0, 0);
    for saat in 0..40 {
        let mut w = Welt::neu(saat);
        assert!(w.gaeste(0).is_empty());
        assert!((1..markt::SPANNE).flat_map(|t| w.gaeste(t)).eq([Gast::Kraemer]), "vor dem Tor hält nur der Krämer");
        w.stelle_hin(Art::Marktplatz, [22., 24.], 0.);
        let v: Vec<Vec<Gast>> = (0..tage).map(|t| w.gaeste(t)).collect();
        let nochmal = Welt::laden(&w.speichern()).unwrap();
        assert!((0..tage).all(|t| nochmal.gaeste(t) == v[t as usize]), "nach dem Laden kommen andere");
        for x in [Ware::Eisen, Ware::Salz] {
            let bringt = |t: u32| v[t as usize].iter().any(|g| g.bringt().iter().any(|b| b.0 == x));
            let mut zuletzt = 0;
            for t in (0..tage).filter(|t| bringt(*t)) {
                assert!(t - zuletzt < 2 * markt::SPANNE + if x == Ware::Salz { markt::SPANNE } else { 0 }, "Saat {saat}: {} von Tag {zuletzt} bis {t} nicht", x.name());
                zuletzt = t;
            }
        }
        for (t, g) in v.iter().enumerate().filter(|(t, _)| kalender::im_jahr(*t as u32) != kalender::JAHRMARKT && *t as u32 >= markt::SPANNE) {
            assert!(g.len() <= 2 && (g.len() < 2 || g[0] != g[1]));
            zahl += g.len();
            am[t % markt::SPANNE as usize] += g.len() as u32;
            leer += g.is_empty() as u32;
            zwei += (g.len() == 2) as u32;
        }
    }
    let je = zahl as f32 / (40 * (tage - markt::SPANNE)) as f32;
    println!("{je:.2} am Tag, nach Tag der Spanne {am:?}, {leer} Tage ohne, {zwei} mit zweien");
    assert!((0.38..0.6).contains(&je) && zwei > 40);
    let mitte = am.iter().sum::<u32>() / am.len() as u32;
    assert!(am.iter().all(|n| *n > mitte / 2 && *n < 2 * mitte), "immer am selben Tag: {am:?}");
}
/// He who never touches a lever sells what is left over, and never what was blocked.
#[test]
fn der_markt_laeuft_von_allein() {
    let laeuft = |saat: u64, sperre: bool| {
        let mut w = Welt::neu(saat);
        let mut s = spieler::Suche::default();
        // Give both villages a surplus before the first wagon. The day of the first shearing depends on the workers' mood.
        hinein(&mut w, Ware::Wolle, 12);
        if sperre {
            Ware::ALLE.into_iter().for_each(|x| w.befehl(Befehl::Sperre(x, true)).unwrap());
        }
        let (mut verkauft, mut gelesen) = (0, 0);
        while w.tag() < 9 {
            schritt(&mut w, &mut s);
            for m in w.meldungen.iter().rev().take((w.gemeldet - gelesen) as usize) {
                if let Was::Verkauf(_, _, t) = m.was {
                    verkauft += t;
                }
            }
            gelesen = w.gemeldet;
        }
        verkauft
    };
    // Three valleys: in a single one the first wagon may come late.
    let von_allein: Vec<i32> = std::thread::scope(|s| {
        let dran: Vec<_> = (1..=3).map(|saat| s.spawn(move || laeuft(saat, false))).collect();
        dran.into_iter().map(|x| x.join().unwrap()).collect()
    });
    assert!(von_allein.iter().sum::<i32>() > 45, "nur für {von_allein:?} Taler verkauft");
    assert_eq!(laeuft(2, true), 0);
}
/// The chest pays for spears down to the reserve and no further. For bread it goes to the bottom when people are hungry and have nothing.
#[test]
fn die_ruecklage_bleibt_liegen_ausser_bei_hunger() {
    let basis = || {
        let mut w = Welt::neu(1);
        w.ohne_vorfaelle = true;
        w.taler = 40;
        w.haushalte.iter_mut().for_each(|h| h.beutel_leeren());
        w.steuer.kasten = 0;
        w
    };
    let ende = (2 * markt::SPANNE) as f32;
    let mut w = basis();
    let turm = w.stelle_hin(Art::Wachturm, [22., 12.], 0.);
    let wer: Vec<u32> = w.dorf().filter(|m| m.tauglich()).take(3).map(|m| m.id).collect();
    wer.into_iter().for_each(|mensch| w.befehl(Befehl::Umsetzen { mensch, bau: Some(turm) }).unwrap());
    hinein(&mut w, Ware::Kohl, 120);
    w.befehl(Befehl::Ruecklage(25)).unwrap();
    w.geld_zaehlen();
    assert!(bis(&mut w, ende, |w| w.haendler.iter().any(|h| h.da)));
    bis(&mut w, 0.2, |w| {
        assert!(w.taler >= 25);
        false
    });
    assert!(w.taler < 40 && w.bestellt[Ware::Waffen as usize] > 0, "ein Spieß geht, der Rest wartet: {}", w.taler);
    // The same with empty pots.
    let mut w = basis();
    w.befehl(Befehl::Ruecklage(35)).unwrap();
    w.geld_zaehlen();
    let hungert = bis(&mut w, ende, |w| w.haendler.iter().any(|h| h.da));
    assert!(hungert);
    leeren(&mut w, |x| x.essbar());
    w.haushalte.iter_mut().for_each(|h| {
        h.stelle_not(1., h.kalt());
        h.beutel_leeren()
    });
    w.steuer.kasten = 0;
    w.geld_zaehlen();
    w.haushalten();
    let mut tief = w.taler;
    bis(&mut w, 0.15, |w| {
        tief = tief.min(w.taler);
        false
    });
    assert!(tief < 35 && w.woche()[Posten::Hilfe as usize] < 0, "bei Hunger wird gekauft: {tief}");
    w.geldbilanz().unwrap();
}
/// It is not there twice in a row, so one of them stands before the castle. Every answer is seen later.
#[test]
fn wer_nicht_zahlen_kann_steht_vor_der_burg() {
    let mut w = dorf(1, 6, 6.);
    let h = w.haushalte[2].id;
    let mut fall = None;
    for _ in 0..3 * STEUERTAGE {
        // They earn, but every evening it is gone.
        let x = w.haushalte.iter_mut().find(|x| x.id == h).unwrap();
        x.stelle_beutel(0, 2500, x.schuldet(), x.besteuert());
        w.geld_zaehlen();
        w.vorfall = None;
        if bis(&mut w, 1., |w| w.steuer.fall.is_some()) {
            fall = w.steuer.fall;
            break;
        }
    }
    assert_eq!(fall, Some(h), "niemand merkt es");
    assert!(w.steuerschuld(h) > 0);
    // During the day, with nothing else going on: at night nobody stands before the castle.
    (w.vorfall, w.ohne_vorfaelle) = (None, true);
    assert!(bis(&mut w, 1.5, |w| (9. ..10.).contains(&w.stunde())) && w.steuer.fall.is_some());
    // They finish carrying their loads before anyone can speak for the family.
    // Try once a second, keeping other stories out until this one starts.
    let k = klein::KLEIN.iter().position(|k| k.frage == Some(klein::Frage::Steuer)).unwrap();
    let sache = vorfall::Sache::Klein(k as u8);
    for _ in 0..40 {
        if w.beginne(sache) {
            break;
        }
        for _ in 0..10 {
            w.schritt();
        }
    }
    w.ohne_vorfaelle = false;
    // A wish granted earlier may still be paid for just now, out of the same purse.
    w.bitten.clear();
    let v = w.vorfall.as_ref().expect("die Geschichte beginnt nicht");
    assert_eq!(v.was, sache);
    assert_eq!(w.wer(v.mensch).unwrap().haushalt, h);
    let basis = w;
    let nach = |k: u8| {
        let mut w = basis.clone();
        let x = w.haushalte.iter_mut().find(|x| x.id == h).unwrap();
        x.stelle_beutel(300, x.verdient(), x.schuldet(), x.besteuert());
        w.geld_zaehlen();
        // Called away on the road they come once more. Other stories wait for so long.
        w.ohne_vorfaelle = true;
        for _ in 0..40 {
            if bis(&mut w, 0.3, |w| w.vorfall_offen().is_some() || w.vorfall.is_none()) && w.vorfall.is_some() {
                break;
            }
            w.beginne(sache);
        }
        assert_eq!(w.vorfall_offen().map(|v| v.was), Some(sache), "sie kommen nicht an");
        w.ohne_vorfaelle = false;
        w.befehl(Befehl::Entscheide(k)).unwrap();
        bis(&mut w, 0.05, |_| false);
        w.geldbilanz().unwrap();
        assert_eq!(w.steuer.fall, None);
        let x = w.haushalt(h).unwrap().clone();
        (x.schuldet(), x.gestundet() > 0, x.beutel())
    };
    let (erlassen, stunden, eintreiben) = (nach(0), nach(1), nach(2));
    assert!(erlassen.0 == 0 && !erlassen.1 && erlassen.2 == 300, "{erlassen:?}");
    assert!(stunden.0 > 0 && stunden.1 && stunden.2 == 300, "{stunden:?}");
    assert!(eintreiben.0 == 0 && eintreiben.2 < 300, "{eintreiben:?}");
}
/// Whoever carries the purse is worth a robber's while, and with the band it lies in the bag from which one gets it back.
#[test]
fn raeuber_nehmen_den_beutel() {
    let mut w = dorf(1, 6, 6.);
    w.ohne_vorfaelle = true;
    w.haushalte.iter_mut().for_each(|h| h.stelle_beutel(2500, 2000, h.schuldet(), 0));
    w.geld_zaehlen();
    assert!(bis(&mut w, 0.5, |w| w.steuer.sammler.iter().any(|s| s.geld >= 3 * PFENNIG)));
    let start = w.versteck();
    w.ueberfall(start, 3);
    let bande = w.banden.last().unwrap().id;
    let s = w.steuer.sammler.iter().find(|s| s.geld >= 3 * PFENNIG).unwrap().clone();
    let ort = w.wer(s.mensch).unwrap().ort;
    w.leute.iter_mut().filter(|m| m.rolle == Rolle::Raeuber(bande)).for_each(|m| m.ort = [ort[0] + 1., ort[1]]);
    assert!(bis(&mut w, 0.02, |w| w.meldungen.iter().any(|m| matches!(m.was, Was::Beutelraub(..)))), "sie lassen ihn laufen");
    assert_eq!(w.banden.iter().find(|b| b.id == bande).unwrap().truhe, s.geld / PFENNIG);
    w.geldbilanz().unwrap();
}
/// A save from before anybody had a purse: everybody gets one, and the tithe is asked for.
#[test]
fn ein_alter_stand_bekommt_beutel() {
    let mut v: serde_json::Value = serde_json::from_str(&dorf(1, 3, 12.).speichern()).unwrap();
    v.as_object_mut().unwrap().remove("steuer");
    for h in v["haushalte"].as_array_mut().unwrap() {
        for f in ["beutel", "verdient", "schuldet", "saeumig", "besteuert", "gestundet"] {
            assert!(h.as_object_mut().unwrap().remove(f).is_some(), "{f}");
        }
    }
    let mut w = Welt::laden(&v.to_string()).unwrap();
    assert!(w.steuer.satz == ZEHNT && w.haushalte.iter().all(|h| h.beutel() >= MITGIFT));
    w.geldbilanz().unwrap();
    bis(&mut w, 1., |_| false);
    w.geldbilanz().unwrap();
}

/// The load is already at the wagon, but it still belongs to us.
#[test]
fn eine_sperre_gilt_auch_auf_dem_letzten_meter() {
    use regeln::leute::{Tun, Wirkung};
    let mut w = Welt::neu(2);
    w.ohne_vorfaelle = true;
    hinein(&mut w, Ware::Bretter, 50);
    let mut unterwegs = None;
    assert!(bis(&mut w, 5., |w| {
        unterwegs = w.dorf().find_map(|m| match m.plan().front() {
            Some(Tun::Tu(_, _, Wirkung::Verkauf(id, ware, _))) if m.traegt().is_some() => Some((*id, *ware)),
            _ => None,
        });
        unterwegs.is_some()
    }));
    let (id, ware) = unterwegs.unwrap();
    let wagen = |w: &Welt| w.haendler.iter().find(|h| h.id == id).unwrap().wagen[ware];
    let vorher = wagen(&w);
    let mut offen = w.clone();
    w.befehl(Befehl::Sperre(ware, true)).unwrap();
    for _ in 0..40 {
        offen.schritt();
        w.schritt();
    }
    assert!(wagen(&offen) > vorher);
    assert_eq!(wagen(&w), vorher);
    w.bilanz().unwrap();
    w.geldbilanz().unwrap();
}

#[test]
fn eine_sperre_gilt_nur_bis_zur_freigabe() {
    let mut w = Welt::neu(2);
    hinein(&mut w, Ware::Bretter, 50);
    w.haushalten();
    let vorher = w.kerbe_gilt(Ware::Bretter).unwrap();
    assert!(vorher < w.bestand(Ware::Bretter));
    w.befehl(Befehl::Sperre(Ware::Bretter, true)).unwrap();
    assert_eq!(w.kerbe_gilt(Ware::Bretter), None);
    w.befehl(Befehl::Sperre(Ware::Bretter, false)).unwrap();
    assert_eq!(w.kerbe_gilt(Ware::Bretter), Some(vorher));
}
