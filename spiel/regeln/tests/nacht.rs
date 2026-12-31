//! The night has something to look at and something to decide.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{leute::Haltung, nachtleben::Schwung, vorfall::*, *};

fn abend(saat: u64, tage: f64, h: f64) -> Welt {
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    while w.zeit < (tage + h / 24.) * TAG as f64 {
        w.schritt();
        if w.takt % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
    }
    (w.vorfall, w.schwung) = (None, None);
    w
}
fn bis(w: &mut Welt, sek: f32, mut f: impl FnMut(&Welt) -> bool) -> bool {
    for _ in 0..(sek / SCHRITT) as u32 {
        w.schritt();
        if f(w) {
            return true;
        }
    }
    false
}
#[test]
fn am_feuer_sitzen_leute_und_schlafen_dann_aus() {
    let mut w = abend(1, 1., 19.8);
    // The evening is about the fire: whether a log is left over today is a matter of the day.
    w.bauten[0].einlagern(Ware::Brennholz, 4);
    w.buch.rein[Ware::Brennholz as usize] += 4;
    let holz = w.buch.raus[Ware::Brennholz as usize];
    // A story to sit and listen to. At a singalong the guests may all dance.
    assert!(w.beginne_als(Sache::Lagerfeuer, 0));
    // The wood is carried there before anything burns.
    assert!(w.feuer.is_none());
    // How far it is to the wood depends on how the village grew.
    let frist = (w.vorfall.as_ref().unwrap().bis - w.zeit) as f32;
    assert!(bis(&mut w, frist, |w| w.feuer.is_some()), "{:?}", w.vorfall);
    assert_eq!(w.buch.raus[Ware::Brennholz as usize], holz + 1);
    let ort = w.feuer.as_ref().unwrap().ort;
    let am = |w: &Welt| w.dorf().filter(|m| m.drin.is_none() && abstand(m.ort, ort) < 4.5).count();
    assert!(bis(&mut w, 60., |w| am(w) >= 5), "nur {} am Feuer", am(&w));
    let da = |w: &Welt| w.dorf().filter(|m| m.drin.is_none() && abstand(m.ort, ort) < 4.5).map(|m| (m.haltung, abstand(m.ort, ort), m.plan().front().cloned())).collect::<Vec<_>>();
    assert!(
        // In sixteen valleys the first one sat after ten seconds to two minutes.
        bis(&mut w, 100., |w| w.dorf().any(|m| m.haltung == Haltung::Sitzen && abstand(m.ort, ort) < 2.6)),
        "{:?} {:?} {:?}",
        w.vorfall.as_ref().map(|v| (v.fassung, v.stand)),
        w.stunde(),
        da(&w)
    );
    // They light it because they feel like it: nobody has to be asked.
    assert!(w.vorfall_offen().is_none());
    assert!(bis(&mut w, 200., |w| w.stunde() > 22.9));
    assert!(am(&w) >= 4 && w.feuer.is_some(), "{} um {}", am(&w), w.stunde());
    assert!(bis(&mut w, 200., |w| w.feuer.is_none()));
    w.bilanz().unwrap();
}
/// The bell for supper at eight does not call the one who carries the wood: the family sends somebody else for the stew.
#[test]
fn das_scheitholz_kommt_auch_zur_abendbrotzeit_an() {
    for h in [19.7, 19.8, 19.9, 20.] {
        let mut w = abend(1, 1., h);
        w.bauten[0].einlagern(Ware::Brennholz, 4);
        w.buch.rein[Ware::Brennholz as usize] += 4;
        assert!(w.beginne(Sache::Lagerfeuer));
        let frist = (w.vorfall.as_ref().unwrap().bis - w.zeit) as f32;
        assert!(bis(&mut w, frist, |w| w.feuer.is_some()), "kein Feuer, begonnen um {h}");
    }
}
#[test]
fn der_plan_fuer_morgen_holt_leute_frueher_aus_dem_bett() {
    let wach = |plan: Option<u8>| {
        let mut w = abend(1, 2., 20.);
        assert!(w.beginne(Sache::Morgenplan));
        assert!(bis(&mut w, 120., |w| w.vorfall_offen().is_some()));
        match plan {
            Some(k) => w.befehl(Befehl::Entscheide(k)).unwrap(),
            _ => w.vorfall = None,
        }
        w.ohne_vorfaelle = true;
        bis(&mut w, TAG, |w| w.tag() == 3 && w.stunde() >= 5.);
        assert_eq!(w.schwung.map(|s| s.0), plan.map(|k| Schwung::ALLE[k as usize]));
        w.bilanz().unwrap();
        w.dorf().filter(|m| m.tauglich() && m.drin.is_none()).count()
    };
    let ohne = wach(None);
    assert!(wach(Some(2)) > ohne + 2, "{} statt {ohne}", wach(Some(2)));
}
/// The afternoon before the pedlar comes somebody asks what he shall load, and the answer is on his wagon.
#[test]
fn der_zettel_bestellt_beim_kraemer() {
    // Not the first days: nobody owns a list yet.
    let tag = (1..9).find(|&t| Welt::neu(1).haendlertag(t + 1)).unwrap();
    let mut basis = abend(1, tag as f64, 14.);
    basis.steuer.von_hand = true;
    for k in 0..3 {
        let mut w = basis.clone();
        w.bestellt = [0; WAREN];
        w.taler = 60;
        let auf = w.zettel();
        assert_eq!(auf.len(), 2);
        assert!(w.beginne(Sache::Einkauf));
        assert!(bis(&mut w, 200., |w| w.vorfall_offen().is_some()), "{:?}", w.vorfall);
        w.befehl(Befehl::Entscheide(k)).unwrap();
        w.ohne_vorfaelle = true;
        for (i, (x, n)) in auf.into_iter().enumerate() {
            assert_eq!(w.bestellt[x as usize], if i == k as usize { n } else { 0 });
        }
        let bestellt = w.bestellt.iter().sum::<u16>();
        assert!(bis(&mut w, TAG, |w| w.haendler.iter().any(|h| h.da)));
        bis(&mut w, 60., |_| false);
        assert_eq!(w.bestellt, [0; WAREN]);
        assert_eq!(w.meldungen.iter().filter_map(|m| if let welt::Was::Geliefert(_, n, _) = m.was { Some(n) } else { None }).sum::<u16>(), bestellt);
        w.bilanz().unwrap();
    }
}
#[test]
fn der_marder_frisst_nur_wenn_keiner_nachsieht() {
    for (k, frisst) in [(0, false), (1, true)] {
        let mut w = abend(1, 1., 23.);
        assert!(w.beginne(Sache::Raschelt));
        w.vorfall.as_mut().unwrap().zahl = 0;
        assert!(bis(&mut w, 120., |w| w.vorfall_offen().is_some()));
        let essen = |w: &Welt| Ware::ESSEN.iter().map(|&x| w.buch.raus[x as usize]).sum::<i64>();
        let vorher = essen(&w);
        w.befehl(Befehl::Entscheide(k)).unwrap();
        assert!(k == 1 || bis(&mut w, 240., |w| w.vorfall.is_none()));
        // At midnight a loaf goes bad all by itself, so what is gone has to be gone by the marten.
        let weg = w.meldungen.iter().rev().find_map(|m| if let welt::Was::Ausgang(Sache::Raschelt, _, x) = m.was { Some(x) } else { None });
        assert_eq!(weg.unwrap() < 0, frisst, "Antwort {k}: {weg:?}");
        assert!(!frisst || essen(&w) >= vorher - weg.unwrap() as i64, "Antwort {k}: {weg:?}");
        w.bilanz().unwrap();
    }
}
#[test]
fn der_saenger_geht_heim_und_der_fruehe_arbeitet() {
    let mut w = abend(1, 2., 22.5);
    for k in [0, 1, 2] {
        assert!(w.beginne(Sache::Zecher));
        assert!(bis(&mut w, 200., |w| w.vorfall_offen().is_some()));
        w.befehl(Befehl::Entscheide(k)).unwrap();
        assert!(bis(&mut w, 200., |w| w.vorfall.is_none()));
        assert!(w.meldungen.iter().rev().take(3).any(|m| matches!(m.was, welt::Was::Ausgang(Sache::Zecher, _, x) if x == k as i32)));
    }
    let mut w = abend(1, 2., 26.8);
    w.ohne_vorfaelle = true;
    assert!(w.beginne(Sache::Fruehauf));
    assert!(bis(&mut w, 120., |w| w.vorfall_offen().is_some()));
    let wer = w.vorfall.as_ref().unwrap().mensch;
    w.befehl(Befehl::Entscheide(0)).unwrap();
    let arbeit = |h| {
        matches!(
            h,
            Haltung::Faellen
                | Haltung::Brechen
                | Haltung::Hacken
                | Haltung::Angeln
                | Haltung::Saegen
                | Haltung::Graben
                | Haltung::Kneten
                | Haltung::Schmieden
                | Haltung::Heben
                | Haltung::Fegen
        )
    };
    assert!(
        bis(&mut w, 100., |w| arbeit(w.wer(wer).unwrap().haltung)),
        "{:?} {:?} {:?}",
        w.wer(wer).unwrap().plan(),
        w.vorfall,
        w.wer(wer).unwrap().arbeit.and_then(|a| w.bau(a)).map(|b| (b.art, w.lage(b.id)))
    );
    assert!(w.stunde() < 6.5);
    w.bilanz().unwrap();
}
/// From the second evening on no night passes without something to decide every few minutes.
#[test]
fn keine_nacht_ohne_anlass() {
    for saat in 0..3 {
        let mut w = Welt::neu(saat);
        let mut s = spieler::Suche::default();
        let (mut zuletzt, mut laengste, mut wann) = (w.zeit, 0f64, String::new());
        let mut arten = std::collections::BTreeSet::new();
        while w.zeit < 9. * TAG as f64 {
            let vorher = w.gemeldet;
            w.schritt();
            for m in w.meldungen.iter().rev().take((w.gemeldet - vorher) as usize) {
                if let welt::Was::Vorfall(s, _) = m.was {
                    arten.insert(format!("{s:?}"));
                }
            }
            let nacht = !(5. ..20.).contains(&w.stunde());
            if !nacht || w.vorfall_offen().is_some() || w.bitten.iter().any(|b| b.stand == wunsch::Stand::Offen) || w.getuschel().is_some() || !w.banden.is_empty() {
                zuletzt = w.zeit;
            }
            if w.tag() >= 1 && w.her(zuletzt) > laengste {
                laengste = w.her(zuletzt);
                wann = format!("Tag {} {:.1} h {}", w.tag() + 1, w.stunde(), w.vorfall_wartet());
            }
            if w.takt % 100 == 0 {
                spieler::regiere(&mut w, &mut s);
            }
        }
        println!("Saat {saat}: längste stille Zeit einer Nacht {:.1} min bis {wann}, {arten:?}", laengste / 60.);
        // Over twelve valleys the longest silence is 2 to 5.4 minutes, three minutes in the middle one. Which valley has it is chance.
        assert!(laengste < 330., "Saat {saat}: {laengste}");
        w.bilanz().unwrap();
    }
}
