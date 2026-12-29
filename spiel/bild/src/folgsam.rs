//! A player who does nothing but what Wendelin points at: shows where his advice leads into a dead end.
use crate::platzsuche::{self, Frage};
use crate::rat::{self, Rat};
use crate::setze_hin;
use crate::tafel::{Blatt, Modus, Wahl, Wunsch};
use regeln::{Art, Befehl, Ort, SCHRITT, TAG, Ware, Welt, abstand};

/// Where a player would put it: on one of the lit places, else the first that fits around the castle.
/// The stubborn one takes the first spot he sees, whatever is lit.
fn platz(welt: &Welt, a: Art, stur: bool) -> Option<(Ort, f32)> {
    if stur && !a.anbau() {
        return irgendwo(welt, a);
    }
    let erste = |f: Frage| platzsuche::orte(welt, f).and_then(|l| l.first().copied());
    if a.anbau() && a != Art::Acker {
        return erste(Frage::An(a));
    }
    platzsuche::leuchtet(welt, a).and_then(|l| l.0.first().copied()).or_else(|| irgendwo(welt, a))
}
fn irgendwo(welt: &Welt, a: Art) -> Option<(Ort, f32)> {
    let burg = welt.bauten[0].tuer();
    let wald = |o: Ort| welt.land.baeume.iter().filter(|b| b.reif() && abstand(b.ort, o) < 14.).count();
    let orte = (0..3000).map(|k| (k as f32 * 2.399, (k as f32).sqrt() * 1.4)).map(|(w, l)| [burg[0] + l * w.sin(), burg[1] + l * w.cos()]);
    orte.filter(|&o| a != Art::Forsthuette || wald(o) > 8)
        .map(|o| setze_hin(welt, a, o, &[]))
        .find(|h| h.2)
        .map(|h| (h.0, h.1))
        .or_else(|| platzsuche::orte(welt, Frage::Haus(a)).and_then(|l| l.first().copied()))
}
/// Does what the button would do, and says what came of it. Nothing where there was nothing to press.
pub(crate) fn gehorche(welt: &mut Welt, r: &Rat, stur: bool) -> Option<Result<String, String>> {
    let tat = |was: String, e: Result<(), regeln::bauen::Nein>| Some(e.map(|_| was.clone()).map_err(|n| format!("{was}: {n:?}")));
    match &r.tu {
        Wunsch::Modus(Modus::Bau(Art::Burg)) => tat("baut Burg".into(), welt.befehl(Befehl::Burg)),
        Wunsch::Modus(Modus::Bau(a)) => match platz(welt, *a, stur) {
            Some((ort, dreh)) => tat(format!("baut {}", a.name()), welt.befehl(Befehl::Bau { art: *a, ort, dreh })),
            None => Some(Err(format!("kein Platz für {}", a.name()))),
        },
        Wunsch::Modus(Modus::Reihe(a)) => {
            let p = welt.bauten.iter().rev().find(|b| b.fertig()).map_or([0.; 2], |b| b.tuer());
            let q = welt.bauten[0].tuer();
            tat(format!("zieht {}", a.name()), welt.befehl(Befehl::Reihe { art: *a, punkte: vec![p, q] }))
        }
        Wunsch::Hauptstrasse => {
            let (zuege, decke) = (welt.hauptstrasse().to_vec(), welt.beste_decke());
            tat(format!("Hauptstraße {decke:?}"), welt.befehl(Befehl::Strasse { zuege, decke }))
        }
        Wunsch::Modus(Modus::Zug) if welt.ring_fehlt() => {
            let punkte = welt.ring_vorschlag()?;
            tat("zieht den Ring".into(), welt.befehl(Befehl::Zug { punkte, zu: true }))
        }
        Wunsch::Tu(b) => tat(format!("{b:?}"), welt.befehl(b.clone())),
        Wunsch::Blatt(Some(Blatt::Karte)) if r.was.1 == "karte" => {
            let g = (0..welt.land.gebiete.len()).filter(|&g| !welt.land.gebiete[g].eigen && welt.land.gebiete[g].lager.is_none()).min_by_key(|&g| welt.land.gebiete[g].preis)?;
            tat(format!("kauft {}", welt.land.gebiete[g].name), welt.befehl(Befehl::Gebiet(g)))
        }
        Wunsch::Wahl(Wahl::Ader(i)) => {
            let ader = welt.adern[*i].ort;
            let art = if rat::huette_bei(welt, ader) { Art::Stollen } else { Art::Berghuette };
            if welt.bauten.iter().any(|b| b.art == art && !b.fertig()) {
                return None;
            }
            let (ort, dreh, _) = (0..900)
                .map(|k| (k as f32 * 2.399, (k as f32).sqrt() * 0.9))
                .map(|(w, l)| setze_hin(welt, art, [ader[0] + l * w.sin(), ader[1] + l * w.cos()], &[]))
                .find(|h| h.2)?;
            tat(format!("neue Ader, baut {}", art.name()), welt.befehl(Befehl::Bau { art, ort, dreh }))
        }
        // What the village itself is about in the first hour: the one who asks gets an answer.
        Wunsch::Wahl(Wahl::Mensch(_)) | Wunsch::Hin(_) if welt.lehre().is_some() => {
            use regeln::einleitung::Lehre;
            use regeln::wunsch::{Anliegen, Stand};
            let b = match welt.lehre()? {
                Lehre::Vergabe => Befehl::Vergib(welt.hausfrage()?.paar[stur as usize]),
                Lehre::Dach => Befehl::Versprich(welt.bitten.iter().find(|b| b.stand == Stand::Offen && b.was == Anliegen::Dach)?.id),
                Lehre::Tausch | Lehre::Bote => match welt.gelegenheiten().iter().find(|g| matches!(g.was, regeln::stunde::KRAEMER | regeln::stunde::GRUSS)) {
                    Some(g) => Befehl::Urteil { frage: g.id, weg: (0..3).find(|&k| welt.weg_moeglich(g, k))? },
                    None => Befehl::Entscheide((0..3).find(|&k| welt.wahl_moeglich(k))?),
                },
                Lehre::Turm => Befehl::Lehre { alle: false },
                _ => return None,
            };
            tat(format!("{b:?}"), welt.befehl(b))
        }
        // Somebody at the gate: yes to what is there or will be, no to the rest.
        _ if r.was.1 == "wunsch" => {
            use regeln::wunsch::{Anliegen as A, Stand};
            let b = welt.bitten.iter().find(|b| b.stand == Stand::Offen)?;
            let genug = |w: Ware| welt.bestand(w) as usize > welt.haushalte.len();
            let ja = match b.was {
                A::Dach => true,
                A::Holz => genug(Ware::Brennholz),
                A::Essen => Ware::ESSEN.into_iter().any(genug),
                A::Speise(w) => genug(w),
                A::Wache => welt.bauten.iter().any(|b| b.art == Art::Wachturm),
                _ => false,
            };
            let (id, was) = (b.id, format!("{} {:?}", if ja { "verspricht" } else { "verneint" }, b.was));
            tat(was, welt.befehl(if ja { Befehl::Versprich(id) } else { Befehl::Ablehnen(id) }))
        }
        Wunsch::Wahl(Wahl::Bau(id)) if r.was.1 == "keinehand" => {
            let m = welt.dorf().find(|m| m.arbeit.is_none() && m.tauglich()).map(|m| m.id)?;
            tat("stellt ein".into(), welt.befehl(Befehl::Umsetzen { mensch: m, bau: Some(*id) }))
        }
        _ => None,
    }
}
/// Seconds between two looks at the advice.
const BLICK: f64 = 45.;
/// Plays until that day, one look at the advice every 45 seconds. Gives the longest time a good
/// was missing on a site while nobody brought any, in days, with its name.
pub fn folge(welt: &mut Welt, bis: u32, stur: bool, sag: &mut dyn FnMut(String)) -> (f64, String) {
    platzsuche::sofort(true);
    let e = tage(welt, bis, stur, BLICK, sag, &mut |_| ());
    platzsuche::sofort(false);
    e
}
/// The same with every step to look at, or to act in.
pub(crate) fn tage(welt: &mut Welt, bis: u32, stur: bool, blick: f64, sag: &mut dyn FnMut(String), seh: &mut dyn FnMut(&mut Welt)) -> (f64, String) {
    let (mut zuletzt, mut rang) = (String::new(), welt.rang);
    let (mut seit, mut schlimm) = ([None::<f64>; regeln::WAREN], (0., String::new()));
    while welt.tag() < bis {
        let r = rat::rat(welt);
        let tag = welt.zeit / TAG as f64;
        let tat = gehorche(welt, &r, stur).map_or(String::new(), |t| t.unwrap_or_else(|e| format!("GEHT NICHT: {e}")));
        if r.text != zuletzt || !tat.is_empty() {
            sag(format!("{tag:.2} {} > {} | {tat} | {}", r.warum.1, r.was.1, r.text.chars().take(90).collect::<String>()));
            zuletzt = r.text;
        }
        for w in Ware::ALLE {
            let fehlt = welt.bestand(w) == 0 && welt.am_bau_fehlt(w) > 0;
            let ab = seit[w as usize].take().unwrap_or(tag);
            if fehlt {
                seit[w as usize] = Some(ab);
                if tag - ab > schlimm.0 {
                    schlimm = (tag - ab, format!("{} ab Tag {ab:.1}", w.name()));
                }
            }
        }
        for _ in 0..(blick / SCHRITT as f64) as usize {
            welt.schritt();
            seh(welt);
        }
        if welt.rang != rang {
            rang = welt.rang;
            sag(format!("===== {}", rang.name()));
        }
    }
    let wachen = welt.dorf().filter(|m| welt.ist_wache(m)).count();
    sag(format!(
        "Ende: {} Leute, {} Taler, {wachen} Wachen, {} Stein, am längsten fehlte {} ({:.1} Tage)",
        welt.einwohner(),
        welt.taler,
        welt.bestand(Ware::Stein),
        schlimm.1,
        schlimm.0
    ));
    schlimm
}
#[cfg(test)]
#[path = "../../regeln/tests/hilfe/meilen.rs"]
mod meilen;
#[cfg(test)]
mod probe {
    use super::*;
    /// When the first of everything comes to somebody who only listens to Wendelin. ZAHL, VON, TAGE, BLICK (seconds between two looks), GENAU.
    #[test]
    #[ignore = "a measurement, not a test"]
    fn messreihe() {
        let zahl = |n: &str, d: u64| std::env::var(n).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        let (n, von, tage_, blick) = (zahl("ZAHL", 96), zahl("VON", 0), zahl("TAGE", 18) as u32, zahl("BLICK", 45) as f64);
        let laut = std::env::var_os("LAUT").is_some();
        let alle = meilen::viele(von, n, |saat| {
            platzsuche::sofort(true);
            let mut w = Welt::neu(saat);
            let mut m = meilen::Meilen::neu(&w);
            let mut buch = vec![];
            tage(&mut w, tage_, false, blick, &mut |z| buch.push(z), &mut |w| m.schau(w));
            if laut {
                println!("{}", buch.iter().map(|z| format!("{saat}: {z}")).collect::<Vec<_>>().join("\n"));
            }
            m
        });
        print!("{}", meilen::bericht(&alle, von));
    }
    /// Who does what Wendelin says, one thing after the other and without any hurry, has cut his corn and eats his own bread before the first winter.
    /// In every valley: here twelve of them, VON for others.
    #[test]
    fn wer_dem_vogt_folgt_hat_vor_dem_winter_brot() {
        let von = std::env::var("VON").map_or(0, |v| v.parse().unwrap());
        let alle = meilen::viele(von, 12, |saat| {
            platzsuche::sofort(true);
            let mut w = Welt::neu(saat);
            let mut m = meilen::Meilen::neu(&w);
            tage(&mut w, regeln::kalender::im_jahre(0, regeln::kalender::WINTER), false, BLICK, &mut |_| (), &mut |w| m.schau(w));
            m
        });
        let mut mager = 0;
        for (saat, m) in (von..).zip(&alle) {
            let (was, wann) = m.schritte().into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
            // Twenty minutes to spare: a day before the first snow.
            assert!(wann < 190., "Saat {saat}: {was} nach {wann:.0} min, {}", m.zeile());
            // One valley in sixty reaps less than twelve, whatever else is changed.
            mager += m.ernte.is_none_or(|e| e.1 < 12) as u32;
            assert!(mager < 2 && m.ernte.is_some_and(|e| e.1 >= 8), "Saat {saat}: Ernte {:?}", m.ernte);
            assert_eq!(m.tote.iter().sum::<u32>() + m.weg, 0, "Saat {saat}: Tote {:?}, weggezogen {}", m.tote, m.weg);
        }
    }
    /// Whoever follows him breaks his own stone within the first hour.
    #[test]
    fn in_der_ersten_stunde_gibt_es_stein() {
        platzsuche::sofort(true);
        let mut w = Welt::gegruendet(0, &regeln::gruendung::Aufbruch::vorschlag(0));
        w.kenner = true;
        let (start, mut stein) = (w.zeit, None::<f64>);
        tage(&mut w, 4, false, 15., &mut |_| (), &mut |w| {
            if w.geschichte.gemacht[Ware::Stein as usize] > 0 {
                stein.get_or_insert(w.her(start) / 60.);
            }
        });
        println!("erster Stein nach {stein:.0?} min");
        assert!(stein.is_some_and(|m| m < 60.), "erster Stein nach {stein:?} min");
    }
    /// The same from the camp on: whoever only listens has a roof for everybody and a castle, and nobody dies of it.
    #[test]
    fn wer_dem_vogt_folgt_baut_aus_dem_lager_eine_burg() {
        let von = std::env::var("VON").map_or(0, |v| v.parse().unwrap());
        let laut = std::env::var_os("LAUT").is_some();
        let lauf = |saat: u64| {
            platzsuche::sofort(true);
            let mut w = Welt::gegruendet(saat, &regeln::gruendung::Aufbruch::vorschlag(saat));
            w.kenner = true;
            let (start, mut buch, mut wann) = (w.zeit, vec![], [None::<f64>; 4]);
            // The whole first year.
            tage(&mut w, regeln::kalender::im_jahre(1, 0), false, 15., &mut |z| buch.push(z), &mut |w| {
                let min = w.her(start) / 60.;
                let da = [w.haushalte.iter().any(|h| h.haus.is_some()), w.rang >= regeln::wunsch::Rang::Hofdorf, w.burgbaustelle().is_some(), !w.lagerplatz()];
                wann.iter_mut().zip(da).filter(|x| x.1).for_each(|(t, _)| *t = t.or(Some(min)));
            });
            (buch, wann, w.einwohner(), w.geschichte.tote, w.wird_gelehrt())
        };
        let alle: Vec<_> = std::thread::scope(|s| {
            let faeden: Vec<_> = (von..von + 6).map(|saat| s.spawn(move || lauf(saat))).collect();
            faeden.into_iter().map(|f| f.join().unwrap()).collect()
        });
        for (saat, (buch, wann, leute, tote, gelernt)) in (von..).zip(&alle) {
            println!("{saat}: Einzug, Hofdorf, Baustelle, Burg nach {wann:.0?} min, {leute} Leute, {tote} Tote");
            buch.iter().filter(|z| laut || z.contains("GEHT NICHT")).for_each(|z| println!("{saat}: {z}"));
            assert_eq!((*tote, *gelernt), (0, false), "Saat {saat}");
            assert!(wann.iter().all(|t| t.is_some()), "Saat {saat}: {wann:?}");
        }
    }
    /// VON, TAGE and LAUT for a closer look, STAND to go on from a saved village.
    #[test]
    fn wer_auf_den_vogt_hoert_sitzt_nicht_fest() {
        let zahl = |n: &str, d: u64| std::env::var(n).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        let (von, tage) = (zahl("VON", 0), zahl("TAGE", 30) as u32);
        let laut = std::env::var_os("LAUT").is_some();
        let faeden: Vec<_> = (von..von + 6)
            .map(|saat| {
                std::thread::spawn(move || {
                    let mut buch = vec![];
                    let mut w = std::env::var("STAND").map_or_else(|_| Welt::neu(saat), |p| Welt::laden(&std::fs::read_to_string(p).unwrap()).unwrap());
                    let (bis, stur) = (w.tag() + tage, saat % 2 == 1);
                    let s = folge(&mut w, bis, stur, &mut |z| buch.push(z));
                    (saat, buch, s, w.einwohner())
                })
            })
            .collect();
        for f in faeden {
            let (saat, buch, (dauer, was), leute) = f.join().unwrap();
            let ende = buch.len() - 1;
            buch.iter().enumerate().filter(|(i, z)| laut || *i == ende || z.contains("GEHT NICHT")).for_each(|(_, z)| println!("{saat}: {z}"));
            assert!(dauer < 5. && leute > 20, "Saat {saat}: {was}, {dauer:.1} Tage, {leute} Leute");
        }
    }
}
