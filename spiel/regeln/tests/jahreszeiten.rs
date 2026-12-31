//! Two years are lived through, and every second or so somebody looks at the calendar: feasts, decorations, field work,
//! animals, ice, goods and stories each have their weeks.
#[path = "hilfe/spieler.rs"]
mod spieler;
use regeln::fest::Festding;
use regeln::festzeit::{Festzeit, festzeit};
use regeln::leute::{Tun, Wirkung};
use regeln::natur::Natur;
use regeln::*;
use std::collections::{BTreeMap, BTreeSet};

/// What was seen in the wrong week, and all that was seen at all, so that nobody praises an empty stage.
#[derive(Default)]
struct Kalender {
    falsch: BTreeMap<String, u32>,
    gesehen: BTreeSet<String>,
}
impl Kalender {
    fn sieh(&mut self, w: &Welt, was: String, passt: bool) {
        if !passt {
            *self.falsch.entry(format!("{} um {:.0} Uhr: {was}", w.datum().kurz(), w.stunde())).or_default() += 1;
        }
        self.gesehen.insert(was);
    }
    fn blick(&mut self, w: &Welt) {
        let (tag, monat) = (w.im_jahr(), w.datum().monat);
        if let Some(f) = w.feier.as_ref().filter(|f| !f.altes) {
            // What stands there belongs to the day it was begun on.
            let zeit = festzeit((f.ab / TAG as f64) as u32);
            for d in &f.dinge {
                let soll = match d.was {
                    Festding::Maibaum => Festzeit::Mai,
                    Festding::Grossfeuer | Festding::Kranzpfahl => Festzeit::Johanni,
                    Festding::Krone | Festding::Gaben => Festzeit::Ernte,
                    Festding::Tanne | Festding::Bude => Festzeit::Weihnacht,
                    _ => zeit,
                };
                self.sieh(w, format!("{:?}", d.was), soll == zeit);
            }
        }
        for m in w.dorf().filter(|m| m.drin.is_none()) {
            let feld = match m.plan().front() {
                Some(Tun::Tu(_, _, Wirkung::Feld(id))) => w.bau(*id).map(|b| b.art),
                _ => None,
            };
            match (m.haltung, feld) {
                // The last hours of a day may run over into the next one.
                (Haltung::Scheren, _) => self.sieh(w, "Schafschur".into(), (5..=6).contains(&monat)),
                (Haltung::Saeen, Some(Art::Acker)) => self.sieh(w, "Aussaat".into(), !(kalender::SAATSCHLUSS + 2..kalender::ERNTE).contains(&tag) && tag <= kalender::WINTER),
                // Rye is ripe from the second half of July.
                (Haltung::Sicheln, _) => self.sieh(w, "Kornernte".into(), (7..=11).contains(&monat)),
                (Haltung::Dreschen, _) => self.sieh(w, "Dreschen".into(), tag >= kalender::ERNTE),
                (Haltung::Jaeten, Some(Art::Acker)) => self.sieh(w, "Feldarbeit".into(), tag <= kalender::WINTER),
                (Haltung::Schlittern | Haltung::Eishacken, _) => self.sieh(w, "Eisvergnügen".into(), w.eis.dick > 0. && !(4..=11).contains(&monat)),
                _ => {}
            }
        }
        for r in &w.requisiten {
            if let Some(n) = r.was.natur() {
                // Began when it was about: later it may have clouded over, but the season is still the same. The hedgehog walks slowly home to the wood.
                // A snowman stands for half a day and more, so he outlives the last snow around him.
                let seit = if n == Natur::Schnee { 0.7 } else { 0.4 };
                self.sieh(w, format!("{:?}", r.was), n.zeit_im_jahr(w.zeit) || n.zeit_im_jahr(w.zeit - seit * TAG as f64));
            }
        }
        if w.bauten.iter().any(|b| b.art == Art::Weide && b.fertig() && w.heu_liegt(b)) {
            self.sieh(w, "Heu auf der Weide".into(), !Natur::Weidegras.zeit_im_jahr(w.zeit));
        }
        if w.jahrmarkt() {
            self.sieh(w, "Jahrmarkt".into(), tag == kalender::JAHRMARKT || tag == kalender::MAIMARKT);
        }
    }
}
#[test]
fn ein_dorf_lebt_nach_dem_kalender() {
    let alle = std::sync::Mutex::new(Kalender::default());
    std::thread::scope(|s| {
        for saat in 1..=4 {
            let alle = &alle;
            s.spawn(move || {
                let (mut w, mut spieler, mut k) = (Welt::neu(saat), spieler::Suche::default(), Kalender::default());
                spieler.tuechtig = true;
                let mut gefeiert = 0;
                while w.tag() < 2 * kalender::JAHR {
                    w.schritt();
                    let takt = w.takt;
                    if takt % 100 == 0 {
                        spieler::regiere(&mut w, &mut spieler);
                    }
                    // One feast in every half season, whatever the reason.
                    if w.tag() / 2 != gefeiert && w.stunde() >= 14. && w.feier.is_none() {
                        gefeiert = w.tag() / 2;
                        w.feste(fest::Anlass::Rang);
                    }
                    if takt % 10 == 0 {
                        k.blick(&w);
                    }
                }
                w.bilanz().unwrap();
                let mut alle = alle.lock().unwrap();
                for (was, n) in k.falsch {
                    *alle.falsch.entry(was).or_default() += n;
                }
                alle.gesehen.extend(k.gesehen);
            });
        }
    });
    let k = alle.into_inner().unwrap();
    println!("gesehen: {:?}", k.gesehen);
    assert!(k.falsch.is_empty(), "zur falschen Zeit: {:#?}", k.falsch);
    for was in ["Maibaum", "Grossfeuer", "Krone", "Tanne", "Bude", "Aussaat", "Kornernte", "Dreschen", "Feldarbeit", "Jahrmarkt"] {
        assert!(k.gesehen.contains(was), "nie gesehen: {was}, nur {:?}", k.gesehen);
    }
}
/// A feast at Saint Martin's, and the next morning the traders are there: the tables are carried off, and then a fir goes up.
#[test]
fn die_tische_gehen_ehe_die_tanne_kommt() {
    std::thread::scope(|s| {
        for (saat, markt) in [(1, true), (2, true), (3, false)] {
            s.spawn(move || {
                let mut w = Welt::neu(saat);
                w.ohne_vorfaelle = true;
                if markt {
                    w.stelle_hin(Art::Marktplatz, [-34., 26.], 0.);
                }
                w.zeit = (kalender::im_jahre(0, kalender::JAHRMARKT) as f64 - 1. + 14. / 24.) * TAG as f64;
                w.feste(fest::Anlass::Rang);
                let da = |w: &Welt, was| w.feier.iter().flat_map(|f| &f.dinge).any(|d| d.was == was && d.stand > 0.);
                let (mut tisch, mut tanne, mut beide) = (false, None, false);
                while w.tag() < kalender::im_jahre(0, kalender::JAHRMARKT) + 1 {
                    w.schritt();
                    tisch |= da(&w, Festding::Tisch);
                    beide |= da(&w, Festding::Tisch) && da(&w, Festding::Tanne);
                    // The moment the first piece is taken down somebody plans the next feast.
                    if w.feier.as_ref().is_some_and(|f| f.raeumt) && w.feier.as_ref().unwrap().dinge.iter().any(|d| d.geholt > 0) && w.stunde() < 10. {
                        w.feste(fest::Anlass::Markt);
                    }
                    if tanne.is_none() && da(&w, Festding::Tanne) {
                        tanne = Some(w.stunde());
                    }
                }
                println!("Saat {saat}: Tisch {tisch}, Tanne ab {tanne:?}");
                assert!(tisch && !beide && tanne.is_some_and(|h| h < 18.), "Saat {saat}: Tisch {tisch}, Tanne {tanne:?}, beide {beide}");
                assert!(
                    !da(&w, Festding::Tisch) && w.geschichte.letztes_fest == kalender::im_jahre(0, kalender::JAHRMARKT),
                    "Saat {saat}: letztes Fest an Tag {}",
                    w.geschichte.letztes_fest
                );
                w.bilanz().unwrap();
            });
        }
    });
}
