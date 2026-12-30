//! The great fire of midsummer: lit by a hand, kept clear of, burnt down by itself, and carried away as ash.
use regeln::fest::{Anlass, Aufbau, Festding};
use regeln::festbau::Festlast;
use regeln::johanni::{GLIMMT, traegt_feuer};
use regeln::leute::{Haltung, Rolle};
use regeln::*;

fn holz(w: &Welt) -> Option<Aufbau> {
    w.feier.iter().flat_map(|f| &f.dinge).find(|a| a.was == Festding::Grossfeuer).copied()
}
fn nacht(w: &mut Welt, wo: &str) {
    w.zeit += (5. * TAG) as f64;
    while !(9. ..9.1).contains(&w.stunde()) {
        w.schritt();
    }
    w.feste(Anlass::Wein);
    let (mut fackel, mut an, mut heiss, mut holz_heim, mut asche, mut weg) = (None, None, 0, 0, 0, None);
    let ende = w.zeit + 28. / 24. * TAG as f64;
    while w.zeit < ende {
        w.schritt();
        let (h, brennt) = (w.stunde(), w.feier.as_ref().and_then(|f| f.abgebrannt(w.zeit)));
        if let Some(m) = w.leute.iter().find(|m| traegt_feuer(m)) {
            fackel.get_or_insert((h, m.id));
        }
        let Some(a) = holz(w).filter(|a| an.is_none() || a.geholt > 0) else {
            if an.is_some() && weg.is_none() {
                weg = Some(h);
            }
            continue;
        };
        let nah = |m: &&Mensch| m.drin.is_none() && m.rolle == Rolle::Dorf && abstand(m.ort, a.ort) < 2.2;
        if let Some(s) = brennt {
            if an.is_none() {
                an = Some(h);
                let wer = w.leute.iter().filter(nah).any(|m| fackel.is_some_and(|f| f.1 == m.id));
                assert!(wer, "{wo}: um {h:.1} brennt es ohne Fackel");
            }
            assert!(a.stand > 0.99 || s > GLIMMT, "{wo}: um {h:.1} reißt jemand das Feuer ein");
            heiss += w.leute.iter().filter(nah).filter(|m| s < 0. && m.haltung == Haltung::Tanzen).count();
        }
        for m in w.leute.iter().filter(|m| m.haltung == Haltung::Gehen && abstand(m.ort, a.ort) < 4. && an.is_some()) {
            holz_heim += (m.festlast() == Some(Festlast::Holz)) as u32;
            asche += (m.festlast() == Some(Festlast::Korb)) as u32;
        }
    }
    println!("{wo}: Fackel {fackel:?}, brennt {an:?}, {heiss} Takte zu nah getanzt, Asche {asche}, abgeräumt {weg:?}");
    assert!(an.is_some_and(|h| (19.5..21.8).contains(&h)), "{wo}: {an:?}");
    assert!(heiss == 0 && holz_heim == 0 && asche > 0, "{wo}: {heiss} im Feuer, {holz_heim} mit Holz, {asche} mit Asche");
    assert!(weg.is_some_and(|h| (6.5..14.).contains(&h)), "{wo}: {weg:?}");
}
#[test]
fn das_johannisfeuer_brennt_erst_wenn_es_jemand_anzuendet() {
    std::thread::scope(|s| {
        for saat in 1..=2 {
            for markt in [false, true] {
                s.spawn(move || {
                    let mut w = Welt::neu(saat);
                    w.ohne_vorfaelle = true;
                    if markt {
                        w.stelle_hin(Art::Marktplatz, [-34., 26.], 0.);
                    }
                    nacht(&mut w, &format!("{} {saat}", if markt { "Markt" } else { "Wiese" }));
                });
            }
        }
    });
}
