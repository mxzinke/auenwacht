//! What is worth nothing alone calls its other half by itself, and never against the lord.
use regeln::bauen::Art::*;
use regeln::*;

/// A valley with a finished hut, no incidents, and somebody who only watches.
fn mit(haus: Art, saat: u64) -> Welt {
    let mut w = Welt::neu(saat);
    (w.ohne_vorfaelle, w.offen) = (true, wunsch::REIHE.len() - 1);
    let (ort, dreh) = platz(&w, haus);
    w.stelle_hin(haus, ort, dreh);
    w
}
fn platz(w: &Welt, art: Art) -> (Ort, f32) {
    (0..6000)
        .map(|k| (k as f32 * 2.399, (k as f32).sqrt() * 1.4))
        .map(|(a, r)| ([r * a.sin(), r * a.cos() - 10.], 0.))
        .find(|&(o, d)| {
            w.pruefe(art, o, d).is_ok()
                && match art {
                    Forsthuette => w.traegt_alle(art, o, d, &[Holzfaeller, Saege]),
                    Uferhaus => w.traegt_alle(art, o, d, &[Fischer]),
                    Berghuette => w.taugt(art, o, d, Steinbruch),
                    _ => true,
                }
        })
        .unwrap()
}
fn sekunden(w: &mut Welt, s: u32) {
    (0..s * 10).for_each(|_| w.schritt());
}
fn stehen(w: &Welt, art: Art) -> Vec<&bauen::Bau> {
    w.bauten.iter().filter(|b| b.art == art).collect()
}

#[test]
fn die_andere_haelfte_kommt_von_allein() {
    for (haus, folgen) in [(Forsthuette, &[Holzfaeller, Saege][..]), (Uferhaus, &[Fischer]), (Berghuette, &[Steinbruch])] {
        let mut w = mit(haus, 1);
        assert!(folgen.iter().all(|&a| w.kommt_von_allein(a)));
        sekunden(&mut w, 11);
        for &a in folgen {
            let b = stehen(&w, a);
            assert_eq!(b.len(), 1, "{a:?} neben {haus:?}");
            assert!(b[0].selbst && w.bau(b[0].an.unwrap()).unwrap().art == haus);
        }
        w.bilanz().unwrap();
    }
}
/// It is wood like any other: carried there, built in, and in the end somebody works there.
#[test]
fn ohne_einen_klick_gibt_es_bretter() {
    let mut w = Welt::neu(2);
    w.ohne_vorfaelle = true;
    let (ort, dreh) = platz(&w, Forsthuette);
    w.befehl(Befehl::Bau { art: Forsthuette, ort, dreh }).unwrap();
    for _ in 0..4 * 24 {
        sekunden(&mut w, 45);
        if w.buch.rein[Ware::Bretter as usize] > 12 {
            break;
        }
    }
    assert!(w.buch.rein[Ware::Bretter as usize] > 12, "nach {:.1} Tagen kein neues Brett", w.zeit / TAG as f64);
    w.bilanz().unwrap();
}
#[test]
fn wer_selbst_setzt_geht_vor() {
    let mut w = mit(Forsthuette, 1);
    sekunden(&mut w, 6);
    let alt = stehen(&w, Saege)[0].clone();
    // The same place, and any other, is free for the lord's own hand.
    let (ort, dreh) = w.anbauplaetze(Saege).into_iter().find(|p| abstand(p.0, alt.ort) > 3.).unwrap();
    assert!(w.pruefe(Saege, alt.ort, alt.dreh).is_ok());
    w.befehl(Befehl::Bau { art: Saege, ort, dreh }).unwrap();
    let neu = stehen(&w, Saege);
    assert!(neu.len() == 1 && !neu[0].selbst && neu[0].ort == ort);
    w.bilanz().unwrap();
    // Something else on its ground: it looks for another place.
    let mut w = mit(Forsthuette, 1);
    sekunden(&mut w, 6);
    let axt = stehen(&w, Holzfaeller)[0].clone();
    let (ort, dreh) = (axt.ort, axt.dreh);
    w.befehl(Befehl::Bau { art: Foerster, ort, dreh }).unwrap();
    assert!(stehen(&w, Holzfaeller).is_empty() && w.kommt_von_allein(Holzfaeller));
    sekunden(&mut w, 6);
    if let Some(b) = stehen(&w, Holzfaeller).first() {
        assert!(abstand(b.ort, ort) > 3.);
    }
}
/// Turned down is turned down.
#[test]
fn abgesagt_kommt_nicht_wieder() {
    let mut w = mit(Uferhaus, 1);
    sekunden(&mut w, 6);
    let id = stehen(&w, Fischer)[0].id;
    w.befehl(Befehl::Abriss(id)).unwrap();
    sekunden(&mut w, 30);
    assert!(stehen(&w, Fischer).is_empty() && w.erlaubt(Fischer));
}
/// As long as an order of the lord lacks wood, nobody takes any for himself.
#[test]
fn nichts_von_allein_wenn_dem_herrn_holz_fehlt() {
    let mut w = Welt::neu(1);
    (w.ohne_vorfaelle, w.offen) = (true, wunsch::REIHE.len() - 1);
    let haus = platz(&w, Wohnhaus);
    w.befehl(Befehl::Bau { art: Wohnhaus, ort: haus.0, dreh: haus.1 }).unwrap();
    for b in &mut w.bauten {
        w.buch.rein[Ware::Stamm as usize] -= b.lager()[Ware::Stamm] as i64;
        b.stelle_lager(Ware::Stamm, 0);
    }
    let (ort, dreh) = platz(&w, Forsthuette);
    w.stelle_hin(Forsthuette, ort, dreh);
    assert!(w.holz_vergeben(Holzfaeller) && w.kommt_von_allein(Holzfaeller));
    sekunden(&mut w, 11);
    assert!(stehen(&w, Holzfaeller).is_empty() && stehen(&w, Saege).is_empty());
    let lager = w.bauten[1].id;
    w.bau_mut(lager).unwrap().stelle_lager(Ware::Stamm, 20);
    w.buch.rein[Ware::Stamm as usize] += 20;
    sekunden(&mut w, 11);
    assert_eq!((stehen(&w, Holzfaeller).len(), stehen(&w, Saege).len()), (1, 1));
}
/// Whoever does nothing at all hears of one thing after the other all the same.
#[test]
fn die_ersten_schritte_gehen_nach_der_uhr() {
    let mut w = Welt::neu(1);
    assert!(w.erlaubt(Wohnhaus) && w.fehlt_zum_haus().is_none());
    sekunden(&mut w, 1200);
    assert!(w.eingefuehrt(Uferhaus), "nach zwanzig Minuten erst {:?}", wunsch::REIHE[w.offen]);
}
/// Firewood is for sale, and it would not last: none of it leaves, and the notch stays for the spring.
#[test]
fn im_herbst_bleibt_das_brennholz() {
    let mut w = Welt::neu(1);
    (w.steuer.von_hand, w.kerben[Ware::Brennholz as usize]) = (true, Some(0));
    assert_eq!(w.kerbe_gilt(Ware::Brennholz), Some(0));
    w.zeit = 8.3 * TAG as f64;
    sekunden(&mut w, 60);
    assert!(w.holz_fehlt() > 0 && w.kerbe_gilt(Ware::Brennholz).unwrap() > 1000);
    assert_eq!(w.kerben[Ware::Brennholz as usize], Some(0));
}

#[test]
fn zwei_foerster_belegen_mit_axt_und_saege_keinen_vierten_platz() {
    let mut w = mit(Forsthuette, 1);
    sekunden(&mut w, 6);
    let haus = stehen(&w, Forsthuette)[0].id;
    assert_eq!(w.bauten.iter().filter(|b| b.an == Some(haus) && b.weicht()).count(), 2);
    let mut frei = (0..2000)
        .map(|k| [(k % 45) as f32 * 2. - 44., (k / 45) as f32 * 2. - 44.])
        .filter(|&o| w.bauten.iter().all(|b| abstand(o, b.ort) > 10.) && w.pruefe(Foerster, o, 0.) == Ok(Some(haus)));
    let eins = frei.next().unwrap();
    let zwei = frei.find(|&o| abstand(o, eins) > 10.).unwrap();
    let auftrag = |ort| Befehl::Bau { art: Foerster, ort, dreh: 0. };
    w.befehl(auftrag(eins)).unwrap();
    assert_eq!(w.befehl(auftrag(zwei)), Err(bauen::Nein::Voll));
    assert_eq!(w.haupthaus_fehlt(Foerster), Some(bauen::Nein::Voll));
    assert!(w.nimmt_auf(Saege));
    let alt = stehen(&w, Saege)[0];
    w.befehl(Befehl::Bau { art: Saege, ort: alt.ort, dreh: alt.dreh }).unwrap();
    assert_eq!(w.bauten.iter().filter(|b| b.an == Some(haus)).count(), bauen::ANBAUTEN);
    w.bilanz().unwrap();
}

/// Build on real ground at the edge of a rock face, then crowd it with legal houses.
/// Count independently of the preview, including valleys in which several sites survive.
#[test]
fn fels_nie_unbemerkt_zugebaut() {
    use regeln::bauen::anbauten::Abstecken;
    let zahl = |n: &str, d: u64| std::env::var(n).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let von = zahl("VON", 0);
    let n = zahl("ZAHL", 4);
    let (mut eng, mut haus, mut still) = (0, 0, vec![]);
    for saat in von..von + n {
        let mut w = Welt::neu(saat);
        w.offen = wunsch::REIHE.len() - 1;
        let mut probe = Abstecken::neu(&w);
        let mut frei = None;
        let mut zu = None;
        for k in (0..6000).step_by(7) {
            let (a, r) = (k as f32 * 2.399, (k as f32).sqrt() * 1.4);
            let ort = [r * a.sin(), r * a.cos() - 10.];
            if w.pruefe(Berghuette, ort, 0.).is_err() {
                continue;
            }
            if w.taugt(Berghuette, ort, 0., Steinbruch) {
                frei.get_or_insert(ort);
            } else {
                zu = Some(ort);
            }
            if frei.is_some() && zu.is_some() {
                break;
            }
        }
        if let Some(ort) = zu {
            let mut tal = w.clone();
            let warnung = probe.vorschau(Some((Berghuette, ort, 0.))).1;
            tal.befehl(Befehl::Bau { art: Berghuette, ort, dreh: 0. }).unwrap();
            let b = tal.bauten.last_mut().unwrap();
            b.stelle_bau(1., None);
            let id = b.id;
            assert!(tal.anbauplaetze(Steinbruch).is_empty());
            eng += 1;
            if !warnung || !tal.fels_verbaut(id) || !tal.mahne_fels() {
                still.push(saat)
            }
            assert!(!tal.mahne_fels());
            if eng == 1 {
                let mut neu = Welt::laden(&tal.speichern()).unwrap();
                assert!(neu.fels_verbaut(id) && !neu.mahne_fels());
            }
        }
        let ort = frei.unwrap_or_else(|| platz(&w, Berghuette).0);
        let id = w.stelle_hin(Berghuette, ort, 0.);
        if w.anbauplaetze(Steinbruch).is_empty() {
            continue;
        }
        assert!(!w.mahne_fels());
        for _ in 0..8 {
            let plaetze = w.anbauplaetze(Steinbruch);
            let Some(ort) = plaetze.iter().find_map(|&(p, _)| {
                (0..120).find_map(|k| {
                    let (a, r) = (k as f32 * 2.399, (k as f32).sqrt() * 0.72);
                    let o = [p[0] + r * a.sin(), p[1] + r * a.cos()];
                    w.pruefe(Wohnhaus, o, 0.).is_ok().then_some(o)
                })
            }) else {
                break;
            };
            let warnung = Abstecken::neu(&w).vorschau(Some((Wohnhaus, ort, 0.))).1;
            w.befehl(Befehl::Bau { art: Wohnhaus, ort, dreh: 0. }).unwrap();
            if w.anbauplaetze(Steinbruch).is_empty() {
                haus += 1;
                if !warnung || !w.fels_verbaut(id) || !w.mahne_fels() {
                    still.push(saat)
                }
                assert!(!w.mahne_fels());
                break;
            }
            assert!(!warnung, "{saat}: Es ist noch Platz");
        }
    }
    println!("{n} Täler, {eng} Hütten ohne Platz, {haus} durch Häuser zugebaut, ohne Hinweis: {still:?}");
    assert!(still.is_empty());
    if n >= 64 {
        assert!(eng > 0 && haus > 0)
    }
}
