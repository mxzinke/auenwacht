//! The first hour, played by somebody who only looks at what waves and glows in the village: when does each step really come,
//! in real minutes at the plain pace, and does all of it happen as well when nobody teaches anything?
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{
    einleitung::{Lehre, geduld},
    gruendung::Aufbruch,
    stunde::{Tat, minuten},
    vorfall::Sache,
    welt::Was,
    wunsch::Stand,
    *,
};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Wie {
    /// Follows the signs, and begins with the jetty or the field.
    Fisch,
    Acker,
    /// The same deeds in the same order, but the lessons are switched off: finds the places himself.
    Ohne,
    /// Lets everything lie and only looks on.
    Still,
}
#[derive(Default, Debug)]
struct Ablauf {
    /// When each step came up and when it was over.
    kam: Vec<(Lehre, f64, Option<f64>)>,
    haus: Option<f64>,
    rauch: Option<f64>,
    burg: Option<f64>,
    turm: Option<f64>,
    fertig: Option<f64>,
    fest: Option<f64>,
    dieb: Option<f64>,
    haendler: Option<f64>,
    bote: Option<f64>,
    essen: Option<f64>,
    bruch: Option<f64>,
    stein: Option<f64>,
    feld: Option<f64>,
    geredet: Vec<(Lehre, f64)>,
    geschichten: usize,
    morgens: Vec<Tat>,
}
fn platz(w: &Welt, art: Art, um: Ort) -> Option<(Ort, f32)> {
    if art.plan().an.iter().any(|_| true) {
        return w.anbauplaetze(art).into_iter().find(|p| w.pruefe(art, p.0, p.1).is_ok());
    }
    let baum = |o: Ort| w.land.baeume.iter().filter(|b| b.reif() && abstand(b.ort, o) < 14.).count();
    (0..2600)
        .map(|k| (k as f32 * 2.399, (k as f32).sqrt() * 1.8))
        .map(|(a, r)| [um[0] + r * a.sin(), um[1] + r * a.cos()])
        .filter(|&o| art != Art::Forsthuette || baum(o) > 8)
        .find_map(|o| (0..4).map(|k| k as f32 * 0.785).find(|&d| w.pruefe(art, o, d).is_ok()).map(|d| (o, d)))
}
fn baue(w: &mut Welt, art: Art, um: Ort) -> bool {
    platz(w, art, um).is_some_and(|(ort, dreh)| w.befehl(Befehl::Bau { art, ort, dreh }).is_ok())
}
/// So many minutes somebody who is new here looks at a sign before he does something about it, and thinks about an answer.
const SCHAUT: f64 = 0.7;
const UEBERLEGT: f64 = 0.5;
/// One look at the village, every quarter of a minute. `sieht`: what glows has been seen, `antwortet`: whoever asks has been heard.
fn blick(w: &mut Welt, wie: Wie, sieht: bool, antwortet: bool) {
    if wie == Wie::Still {
        return;
    }
    let tor = w.bauten[0].welt([0., 22.]);
    let da = |w: &Welt, a: Art| w.bauten.iter().any(|b| b.art == a);
    // Whoever stands there gets an answer from everybody who is awake.
    if let Some(d) = w.leute.iter().find(|m| w.gehoerter_dieb(m)).map(|m| m.id) {
        let _ = w.befehl(Befehl::Haltet(d));
    }
    if let Some(f) = w.hausfrage().filter(|_| antwortet) {
        w.befehl(Befehl::Vergib(f.paar[(w.saat % 2) as usize])).unwrap();
    }
    if let Some(b) = w.bitten.iter().find(|b| b.stand == Stand::Offen && antwortet).map(|b| b.id) {
        w.befehl(Befehl::Versprich(b)).unwrap();
    }
    if w.vorfall_offen().is_some() && antwortet {
        let _ = (0..3).find(|&k| w.wahl_moeglich(k)).map(|k| w.befehl(Befehl::Entscheide(k)));
    }
    if antwortet && let Some(g) = w.gelegenheiten().first() {
        let frage = g.id;
        if let Some(weg) = (0..g.wege.len() as u8).find(|&k| w.weg_moeglich(g, k)) {
            w.befehl(Befehl::Urteil { frage, weg }).unwrap();
        }
    }
    if !sieht {
        return;
    }
    if wie != Wie::Ohne {
        let l = w.lehre();
        let ziele = w.gemeint();
        let art = match l {
            Some(Lehre::Feuer) => {
                let _ = w.befehl(Befehl::Anzuenden);
                return;
            }
            Some(Lehre::Burgplatz) => {
                let _ = w.befehl(Befehl::Burg);
                return;
            }
            Some(Lehre::Turm) => {
                let _ = w.befehl(Befehl::Lehre { alle: false });
                return;
            }
            Some(Lehre::Essen) => Some(if wie == Wie::Acker { Art::Bauernhof } else { Art::Uferhaus }),
            _ => ziele.first().and_then(|z| z.art),
        };
        if let Some(a) = art {
            let um = ziele.iter().find(|z| z.art == Some(a)).map_or(tor, |z| z.ort);
            baue(w, a, um);
        }
    } else {
        let folge = [Art::Forsthuette, Art::Uferhaus, Art::Wohnhaus, Art::Burg, Art::Berghuette, Art::Bauernhof, Art::Acker];
        let _ = w.befehl(Befehl::Anzuenden);
        if let Some(a) = folge.into_iter().find(|&a| if a == Art::Burg { w.lagerplatz() && w.burgbaustelle().is_none() } else { !da(w, a) }) {
            if a == Art::Burg {
                let _ = w.befehl(Befehl::Burg);
            } else {
                baue(w, a, tor);
            }
        }
    }
    // Once the castle is available, keep its last possible plot free until
    // we have staked it out. A smaller village still needs homes to grow.
    if w.burg_naechstes() == Some(Art::Burg) {
        return;
    }
    let frei = w.bauten.iter().any(|b| b.art == Art::Wohnhaus && !b.fertig());
    if w.tag() >= 1 && !frei && w.haushalte.iter().any(|h| h.haus.is_none()) && w.bestand(Ware::Bretter) >= 6 {
        baue(w, Art::Wohnhaus, tor);
    }
}
fn spiele(saat: u64, wie: Wie, min: f64) -> (Welt, Ablauf) {
    let mut w = Welt::gegruendet(saat, &Aufbruch::vorschlag(saat));
    let mut a = Ablauf::default();
    let tagebuch = std::env::var("TAGEBUCH").is_ok();
    let mut tief = w.beliebtheit();
    let mut verluste = 0;
    let (mut gelesen, mut sagte) = (0, None);
    let mut naechster = 15.;
    let (mut gefragt, mut gebaut) = (None::<f64>, 0.);
    if wie == Wie::Ohne {
        w.befehl(Befehl::Lehre { alle: true }).unwrap();
    }
    while minuten(&w) < min {
        w.schritt();
        let jetzt = minuten(&w);
        if tagebuch {
            tief = tief.min(w.beliebtheit());
        }
        let l = w.lehre();
        for k in a.kam.iter_mut().filter(|k| Some(k.0) != l && k.2.is_none()) {
            k.2 = Some(jetzt);
        }
        if let Some(l) = l {
            match a.kam.iter_mut().find(|k| k.0 == l) {
                Some(k) => k.2 = None,
                None => a.kam.push((l, jetzt, None)),
            }
        }
        let sagt = w.wendelin_bemerkt();
        if let Some(l) = sagt.filter(|_| sagt != sagte) {
            a.geredet.push((l, jetzt));
        }
        sagte = sagt;
        for t in w.gestern() {
            if !a.morgens.contains(&t.0) {
                a.morgens.push(t.0);
            }
        }
        let neu = (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize;
        gelesen = w.gemeldet;
        for m in w.meldungen.iter().rev().take(neu) {
            let feld = match &m.was {
                Was::Wegzug(_) | Was::Tot(_, _) => {
                    verluste += 1;
                    continue;
                }
                Was::Fertig(Art::Wohnhaus) => &mut a.haus,
                Was::Fertig(Art::Acker) => &mut a.feld,
                Was::Fertig(Art::Steinbruch | Art::Berghuette) => &mut a.bruch,
                Was::Umzug(_) => &mut a.rauch,
                Was::Turm => &mut a.turm,
                Was::Schleicher => &mut a.dieb,
                Was::Frage(stunde::KRAEMER, _) => &mut a.haendler,
                Was::Frage(stunde::GRUSS, _) => &mut a.bote,
                Was::Vorfall(s, _) => {
                    a.geschichten += 1;
                    match s {
                        Sache::Tausch => &mut a.haendler,
                        Sache::Nachbar => &mut a.bote,
                        _ => continue,
                    }
                }
                _ => continue,
            };
            feld.get_or_insert(jetzt);
        }
        if a.burg.is_some() && w.burgbaustelle().is_none() {
            a.fertig.get_or_insert(jetzt);
        }
        if w.burgbaustelle().is_some() {
            a.burg.get_or_insert(jetzt);
        }
        if w.feier.as_ref().is_some_and(|f| f.laeuft) {
            a.fest.get_or_insert(jetzt);
        }
        if w.geschichte.gemacht[Ware::Fisch as usize] + w.geschichte.gemacht[Ware::Korn as usize] > 0 {
            a.essen.get_or_insert(jetzt);
        }
        if w.geschichte.gemacht[Ware::Stein as usize] > 0 {
            a.stein.get_or_insert(jetzt);
        }
        if jetzt * 60. >= naechster {
            naechster += 15.;
            if tagebuch && (naechster / 15.) as u32 % 12 == 0 {
                let orte: Vec<_> = w
                    .bauten
                    .iter()
                    .filter(|b| !b.fertig())
                    .map(|b| format!("{:?} {:.0}% Holz-{} Bretter-{} Stein-{}", b.art, b.fortschritt() * 100., b.fehlt(Ware::Stamm), b.fehlt(Ware::Bretter), b.fehlt(Ware::Stein)))
                    .collect();
                println!(
                    "T {wie:?} {saat} {jetzt:4.1} | S{} B{} St{} Br{} | {}",
                    w.bestand(Ware::Stamm),
                    w.bestand(Ware::Bretter),
                    w.bestand(Ware::Stein),
                    w.bestand(Ware::Brennholz),
                    orte.join("; ")
                );
            }
            let fragt = !w.gelegenheiten().is_empty() || w.hausfrage().is_some() || w.vorfall_offen().is_some() || w.bitten.iter().any(|b| b.stand == Stand::Offen);
            gefragt = if fragt { gefragt.or(Some(jetzt)) } else { None };
            let seit = l.and_then(|l| a.kam.iter().find(|k| k.0 == l)).map_or(gebaut, |k| k.1.max(gebaut));
            let sieht = l == Some(Lehre::Feuer) || jetzt - seit >= SCHAUT;
            let vorher = w.bauten.len();
            blick(&mut w, wie, sieht, gefragt.is_some_and(|t| jetzt - t >= UEBERLEGT));
            if w.bauten.len() > vorher {
                gebaut = jetzt;
            }
        }
    }
    if tagebuch {
        println!("T {wie:?} {saat} | Tiefste Beliebtheit {tief:.2} | Wegzüge und Todesfälle {verluste}");
    }
    w.bilanz().unwrap();
    (w, a)
}
fn viele(taeler: std::ops::Range<u64>, wie: Wie, min: f64) -> Vec<(u64, Welt, Ablauf)> {
    std::thread::scope(|s| {
        let f: Vec<_> = taeler.map(|k| s.spawn(move || (k, spiele(k, wie, min)))).collect();
        f.into_iter().map(|f| f.join().unwrap()).map(|(k, (w, a))| (k, w, a)).collect()
    })
}
fn zeige(wie: Wie, alle: &[(u64, Welt, Ablauf)]) {
    let z = |x: Option<f64>| x.map_or("   –".into(), |x| format!("{x:4.1}"));
    for (k, w, a) in alle {
        println!(
            "{wie:?} {k}: Haus {} Rauch {} Burgplatz {} Dieb {} Händler {} Turm {} Fest {} Bote {} Essen {} Feld {} Hütte {} Stein {} | {} Leute {} ohne Dach, {} Geschichten, morgens {:?}",
            z(a.haus),
            z(a.rauch),
            z(a.burg),
            z(a.dieb),
            z(a.haendler),
            z(a.turm),
            z(a.fest),
            z(a.bote),
            z(a.essen),
            z(a.feld),
            z(a.bruch),
            z(a.stein),
            w.einwohner(),
            w.haushalte.iter().filter(|h| h.haus.is_none()).count(),
            a.geschichten,
            a.morgens
        );
        println!("    {}", a.kam.iter().map(|(l, von, bis)| format!("{l:?} {von:.1}–{}", bis.map_or("".into(), |b| format!("{b:.1}")))).collect::<Vec<_>>().join(", "));
        if !a.geredet.is_empty() {
            println!("    Wendelin: {:.1?}", a.geredet);
        }
    }
}
/// VON and ZAHL for other valleys.
fn taeler(n: u64) -> std::ops::Range<u64> {
    let zahl = |n: &str, d: u64| std::env::var(n).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let von = zahl("VON", 0);
    von..von + zahl("ZAHL", n)
}
/// Even with forty-five seconds to consider each action, nobody misses a visit.
#[test]
fn die_erste_stunde_kommt_wie_im_drehbuch() {
    for wie in [Wie::Fisch, Wie::Acker] {
        let alle = viele(taeler(8), wie, 64.);
        zeige(wie, &alle);
        let (mut spaet, mut steinlos) = (0, 0);
        for (k, _, a) in &alle {
            let um = |was: &str, x: Option<f64>, von: f64, bis: f64| {
                assert!(x.is_some_and(|x| (von..bis).contains(&x)), "{wie:?} {k}: {was} um {x:?} statt {von} bis {bis}");
            };
            um("Rauch", a.rauch, 1., 6.);
            um("Burgplatz", a.burg, 14., 24.);
            um("Dieb", a.dieb, 26., 36.);
            um("Händler", a.haendler, a.rauch.unwrap(), 8.);
            um("Bote", a.bote, a.haendler.unwrap(), 10.);
            // Where hands are short it comes a little later, but not in every valley.
            steinlos += a.stein.is_none_or(|t| t > 42.) as usize;
            spaet += a.turm.is_none_or(|t| t > 61.) as usize;
            // The first tower may now be up before the first thief. The site still comes first.
            assert!(a.turm.is_none_or(|t| t > a.burg.unwrap()), "{wie:?} {k}: Turm um {:?}", a.turm);
            // Fish on the table, or a field that is sown: before the second night the village has a way of its own.
            um("Eigener Weg", if wie == Wie::Fisch { a.essen } else { a.feld }, a.bote.unwrap(), 37.);
            um("Eigenes Essen", a.essen, a.bote.unwrap(), 60.);
            // For the first steps he takes one by the hand, afterwards he only speaks up when nothing happens.
            assert!(a.geredet.iter().all(|(l, _)| geduld(*l) <= 30.), "{wie:?} {k}: Wer den Zeichen folgt, hört Wendelin nicht: {:?}", a.geredet);
            assert!(a.geschichten <= 6, "{wie:?} {k}: {} Geschichten", a.geschichten);
        }
        assert!(steinlos <= 1, "{wie:?}: in {steinlos} von 8 Tälern kommt der erste Stein spät");
        // Over a hundred valleys it is one in four.
        assert!(spaet <= 4, "{wie:?}: in {spaet} von 8 Tälern kein Turm in der ersten Stunde");
    }
}
/// After the first hour the castle must not stand there half built for want of stone.
#[test]
fn die_burg_kommt_voran() {
    let alle = viele(taeler(8), Wie::Fisch, 85.);
    alle.iter().for_each(|(k, _, a)| println!("{k}: Burg {:?} bis {:?}", a.burg, a.fertig));
    // Half of sixty-four valleys have it after an hour, one in ten waits longer than this.
    assert!(alle.iter().filter(|(_, _, a)| a.fertig.is_none()).count() <= 2);
}
/// The hour is as good with a silent steward and without a single sign: what happens hangs on the village, not on the lessons.
#[test]
fn ohne_einleitung_geschieht_dasselbe() {
    let alle = viele(taeler(6), Wie::Ohne, 62.);
    zeige(Wie::Ohne, &alle);
    for (k, w, a) in &alle {
        assert!(a.kam.is_empty() && a.geredet.is_empty() && w.lehre().is_none(), "Saat {k}: Abgeschaltet ist abgeschaltet");
        // The messenger waits until nobody else has a question.
        assert!([a.rauch, a.burg, a.dieb, a.haendler].iter().all(|x| x.is_some()), "Saat {k}: {a:?}");
    }
}
/// Whoever does nothing at all is told each thing once, after four minutes, loses little and offends nobody.
#[test]
fn wer_nichts_tut_wird_hoechstens_einmal_erinnert() {
    let alle = viele(taeler(4), Wie::Still, 62.);
    zeige(Wie::Still, &alle);
    for (k, w, a) in &alle {
        for (l, t) in &a.geredet {
            let kam = a.kam.iter().find(|x| x.0 == *l).unwrap().1;
            assert_eq!(a.geredet.iter().filter(|x| x.0 == *l).count(), 1, "Saat {k}: {l:?} zweimal gemahnt: {:?}", a.geredet);
            assert!((t - kam) * 60. >= geduld(*l) - 2., "Saat {k}: {l:?} nach {:.0} s", (t - kam) * 60.);
        }
        assert!(w.geschichte.tote == 0 && w.haushalte.iter().all(|h| h.abgewiesen() == 0.), "Saat {k}: Schweigen nimmt niemand übel");
    }
}
#[test]
fn wer_das_haus_bekommt_zieht_ein_und_die_anderen_ziehen_daneben() {
    let mut daneben = 0;
    for saat in 0..10 {
        for wer in 0..2 {
            let mut w = Welt::gegruendet(saat, &Aufbruch::vorschlag(saat));
            let tor = w.bauten[0].welt([0., 22.]);
            for _ in 0..200 {
                w.schritt();
            }
            assert!(w.hausfrage().is_none() && baue(&mut w, Art::Forsthuette, tor) && baue(&mut w, Art::Wohnhaus, tor), "Saat {saat}");
            while w.hausfrage().is_none() && minuten(&w) < 10. {
                w.schritt();
            }
            let f = w.hausfrage().unwrap();
            let (sie, andere) = (f.paar[wer], f.paar[1 - wer]);
            let vorher = w.zelte().iter().find(|z| z.haushalt == andere).unwrap().ort;
            assert!(w.befehl(Befehl::Vergib(999)).is_err());
            w.befehl(Befehl::Vergib(sie)).unwrap();
            assert!(w.hausfrage().is_none() && w.befehl(Befehl::Vergib(andere)).is_err(), "Ein Wort gilt");
            let haus = w.bauten.iter().find(|b| b.id == f.haus).unwrap().ort;
            let zelt = w.zelte().iter().find(|z| z.haushalt == andere).unwrap().ort;
            daneben += (zelt != vorher && abstand(zelt, haus) < 17.) as u32;
            let v = Welt::laden(&w.speichern()).unwrap();
            assert_eq!(v.zelte(), w.zelte());
            while w.haushalte.iter().all(|h| h.haus.is_none()) && w.tag() < 3 {
                w.schritt();
            }
            assert!(w.haushalte.iter().all(|h| (h.haus == Some(f.haus)) == (h.id == sie)), "Saat {saat}/{wer}");
            w.bilanz().unwrap();
        }
    }
    assert!(daneben >= 14, "Nur {daneben} von 20 Zelten stehen neben dem Haus");
}
#[test]
fn der_haendler_am_feuer_gibt_was_er_verspricht() {
    let mut n = 0;
    for saat in 0..6 {
        for k in 0..2 {
            let mut w = Welt::gegruendet(saat, &Aufbruch::vorschlag(saat));
            // The lesson keeps all questions back until the first house. Play without it, with the fire lit.
            w.befehl(Befehl::Lehre { alle: true }).unwrap();
            for _ in 0..600 {
                w.schritt();
            }
            if !w.beginne(Sache::Tausch) {
                continue;
            }
            while w.vorfall.as_ref().is_some_and(|v| v.stand == vorfall::Stand::Kommt) {
                w.schritt();
            }
            let v = w.vorfall_offen().cloned().unwrap_or_else(|| panic!("Saat {saat}: kein Angebot am Feuer, {}", w.regie_wartet()));
            let (gibt, m) = w.tauschware(&v, k).unwrap();
            let vorher = w.alles()[gibt as usize];
            assert!(w.feuerstelle().is_some_and(|f| abstand(f.ort, v.ort) < 9.), "Er hält am Feuer");
            w.befehl(Befehl::Entscheide(k)).unwrap();
            while w.vorfall.is_some() {
                w.schritt();
            }
            w.bilanz().unwrap();
            // Ours are gone, his are there. Somebody may have had supper meanwhile.
            assert!(w.alles()[gibt as usize] + 9 >= vorher + m as i64, "Saat {saat}/{k}: {gibt:?}");
            assert!(w.meldungen.iter().any(|x| matches!(x.was, Was::Ausgang(Sache::Tausch, _, 1))), "Saat {saat}/{k}");
            n += 1;
        }
    }
    assert!(n >= 8, "Nur {n} mal kam ein Händler");
}
#[test]
fn einmal_im_herbst_ein_wort_zum_winter() {
    let (mut w, _) = spiele(1, Wie::Fisch, 60.);
    while w.jahreszeit() < 2 || w.stunde() < 6.2 {
        w.schritt();
    }
    assert_eq!((w.lehre(), w.wendelin_bemerkt()), (Some(Lehre::Winter), Some(Lehre::Winter)));
    for _ in 0..600 {
        w.schritt();
    }
    assert_ne!(w.lehre(), Some(Lehre::Winter));
}
#[test]
fn friedlich_heisst_kein_fehdebrief() {
    let w = Welt::gegruendet(2, &Aufbruch { friedlich: true, ..Aufbruch::vorschlag(2) });
    assert!(w.friedlich && Welt::laden(&w.speichern()).unwrap().friedlich && !Welt::neu(2).friedlich);
    // And whoever has not chosen is asked with the first letter, once.
    let mut w = Welt::neu(2);
    assert!(w.befehl(Befehl::Frieden).is_err());
    w.fehde_sofort(regeln::herren::Herr::Kuno, false);
    for _ in 0..(4. * 45. / SCHRITT) as usize {
        w.schritt();
    }
    assert!(w.frieden_moeglich(), "Der Pfahl steht nicht");
    w.befehl(Befehl::Frieden).unwrap();
    assert!(w.friedlich && w.fehde().is_none() && !w.frieden_moeglich());
}
#[test]
fn der_dieb_kommt_zum_karren_und_laesst_die_beute_fallen() {
    for (saat, ruft) in [(0, true), (1, false), (2, true), (3, false)] {
        let (mut w, _) = spiele(saat, Wie::Still, 27.);
        let essen = |w: &Welt| w.alles().iter().sum::<i64>();
        let vorher = essen(&w);
        let mut gesehen = false;
        while w.tag() < 2 || w.stunde() < 4. {
            w.schritt();
            let voll = w.leute.iter().find(|m| w.ist_dieb(m) && m.traegt().is_some()).map(|m| m.id);
            if let Some(d) = voll {
                gesehen = true;
                if ruft {
                    let _ = w.befehl(Befehl::Haltet(d));
                }
            }
        }
        let weg = w.meldungen.iter().any(|m| matches!(m.was, Was::Diebstahl(..)));
        assert!(gesehen && weg != ruft, "Saat {saat}: gesehen {gesehen}, gestohlen {weg}, vorher {vorher}, nachher {}", essen(&w));
    }
}
/// A camp saved while the steward still taught eight lessons loads, and whoever had switched them off is left alone.
#[test]
fn ein_lager_von_frueher_laedt() {
    let mut w = Welt::gegruendet(2, &Aufbruch::vorschlag(2));
    for _ in 0..600 {
        w.schritt();
    }
    w.befehl(Befehl::Anzuenden).unwrap();
    let frueher = |lehren: serde_json::Value| {
        let mut v: serde_json::Value = serde_json::from_str(&w.speichern()).unwrap();
        let alt = &mut v["gruendung"]["lehren"];
        assert!(alt.is_object());
        *alt = lehren;
        let mut w = Welt::laden(&v.to_string()).unwrap();
        for _ in 0..30 {
            w.schritt();
        }
        w
    };
    let mitten = frueher(serde_json::json!({ "fertig": 1, "dran": ["Forst", w.zeit] }));
    assert!(mitten.lehre() == Some(Lehre::Haus) && mitten.wird_gelehrt(), "{:?}", mitten.lehre());
    let aus = frueher(serde_json::json!({ "fertig": u16::MAX, "dran": null }));
    assert!(aus.lehre().is_none() && !aus.wird_gelehrt());
}

fn foto(w: &Welt, name: &str) {
    if w.saat == 1
        && let Ok(dir) = std::env::var("ANFANG_FOTOS")
    {
        std::fs::write(format!("{dir}/{name}.json"), w.speichern()).unwrap();
        println!(
            "{name}: Feuer {:?} Karren {:?} Haus {:?} Gäste {:?} Familie {:?}",
            w.beim_herrn(),
            w.karren().map(|k| k.ort),
            w.bauten.get(1).map(|b| b.ort),
            w.gelegenheiten().iter().map(|g| (g.mensch, g.ort)).collect::<Vec<_>>(),
            w.dorf().filter(|m| m.buendel).map(|m| m.ort).collect::<Vec<_>>()
        );
    }
}

#[test]
fn sechs_erfolge() {
    use regeln::stunde::{GRUSS, KRAEMER};
    let (mut groesste, mut danach) = (0, 0);
    let mut verpasst = vec![];
    for saat in [1, 0, 2, 3, 4, 5, 6, 7, 5001] {
        let wie = Aufbruch::vorschlag(saat);
        let mut w = if saat == 5001 {
            let mut land = Welt::gross_gegruendet(saat, &wie);
            land.sitze_beziehen(false);
            assert!(land.echte_nachbarn());
            land
        } else {
            Welt::gegruendet(saat, &wie)
        };
        let mut erfolge = vec![];
        let mut seit = 0;
        let mut letzte = 0;
        let mut vergabe = None;
        let mut erreicht = vec![];
        let mut produziert = [0; WAREN];
        let mut suche = spieler::Suche::default();
        let mut fertig = false;
        let mut frei = false;
        // By night the village sleeps, and time goes by faster. Only the seconds of the day count.
        let mut hell = vec![0i64];
        for sek in 1..=900 {
            for _ in 0..10 {
                w.schritt();
            }
            hell.push(hell[sek - 1] + (6. ..21.).contains(&w.stunde()) as i64);
            if sek == 2 {
                foto(&w, "0-leiste");
            }
            if sek == 4 {
                let alt = w.beliebtheit();
                w.befehl(Befehl::Anzuenden).unwrap();
                assert!(w.beliebtheit() > alt);
                erfolge.push(sek);
            }
            if sek == 14 {
                foto(&w, "1-feuer");
            }
            if sek == 20 {
                let ort = w.gemeint().into_iter().find(|g| g.art == Some(Art::Wohnhaus)).unwrap().ort;
                assert!(baue(&mut w, Art::Wohnhaus, ort));
            }
            if std::env::var("ANFANG_FOTOS").is_ok() && !fertig && sek >= 20 && sek % 10 == 0 {
                let b = &w.bauten[1];
                println!(
                    "{saat} nach {sek} s: {:.0}% {}/{} Holz/Bretter, {:?}",
                    b.fortschritt() * 100.,
                    b.fehlt(Ware::Stamm),
                    b.fehlt(Ware::Bretter),
                    w.dorf().filter(|m| m.tauglich()).map(|m| m.haltung).collect::<Vec<_>>()
                );
            }
            if !fertig && w.hat(Art::Wohnhaus) {
                fertig = true;
                vergabe = Some(sek + 9);
                erfolge.push(sek);
            }
            if let Some(f) = w.hausfrage().filter(|_| vergabe == Some(sek)) {
                foto(&w, "2-haus");
                let [a, b] = f.paar.map(|h| w.haushalt(h).unwrap().laune());
                let k = saat as usize % 2;
                w.befehl(Befehl::Vergib(f.paar[k])).unwrap();
                assert!(w.haushalt(f.paar[k]).unwrap().laune() > [a, b][k]);
                assert!(w.haushalt(f.paar[1 - k]).unwrap().laune() < [a, b][1 - k]);
                assert_eq!(w.haushalt(f.paar[k]).unwrap().haus, Some(f.haus));
                for (i, h) in f.paar.into_iter().enumerate() {
                    let person = w.wer(w.sprecher(h).unwrap()).unwrap();
                    assert_eq!(w.einzug_freut(person), Some(i == k));
                }
                erfolge.push(sek);
            }
            if erfolge.get(2) == Some(&(sek - 1)) {
                foto(&w, "3-vergabe");
            }
            if let Some(g) = w.gelegenheiten().first().cloned() {
                if g.id != letzte {
                    letzte = g.id;
                    seit = sek;
                }
                if sek == seit + 6 {
                    let gruss = g.was == GRUSS;
                    if g.was == KRAEMER {
                        foto(&w, "4-handel");
                        let (ware, _) = g.wege[0].ware.unwrap();
                        let da = w.bauten[0].lager()[ware];
                        w.bauten[0].stelle_lager(ware, 0);
                        assert!(!w.weg_moeglich(&g, 0), "kein Verkauf aus einem leeren Lager");
                        w.bauten[0].stelle_lager(ware, da);
                    }
                    if gruss {
                        foto(&w, "5-reiter");
                        if let Some(d) = std::env::var_os("ANFANG_FOTOS").filter(|_| w.echte_nachbarn()) {
                            std::fs::write(std::path::Path::new(&d).join("5-reiter-gross.json"), w.speichern()).unwrap();
                        }
                        assert!(w.reitet(g.mensch));
                        assert_eq!(g.wege.len(), 3);
                    }
                    let (taler, ansehen) = (w.taler, w.ansehen());
                    let weg = if gruss { (saat % 3) as u8 } else { (0..g.wege.len() as u8).find(|&k| w.weg_moeglich(&g, k)).unwrap() };
                    w.befehl(Befehl::Urteil { frage: g.id, weg }).unwrap();
                    if g.was == KRAEMER {
                        assert!(w.taler > taler);
                    }
                    if gruss {
                        assert_eq!(w.ansehen() - ansehen, [2, 1, -1][weg as usize]);
                        // One can read later who it was: in the chronicle, and on the map next to us.
                        assert!(w.dorfchronik.iter().any(|e| e.was == GRUSS && e.weg == weg), "{:?}", w.dorfchronik);
                        if w.echte_nachbarn() {
                            let bekannt =
                                |nr: usize| w.land.orte.sitze.iter().any(|s| s.besitzer as usize == nr + 2 && w.land.gebiete[s.gebiet].kenntnis >= regeln::orte::Kenntnis::Gesehen);
                            let hat = |h: &regeln::herrschaft::Herrschaft| h.gedaechtnis.0.iter().any(|e| e.von == regeln::herrschaft::Seite::Wir);
                            assert!(w.herrschaften.liste.iter().enumerate().any(|(nr, h)| hat(h) && bekannt(nr)));
                        }
                    }
                    if g.was == KRAEMER || gruss || frei {
                        erfolge.push(sek);
                    }
                }
            }
            if !frei && w.einwohner() >= 12 {
                assert_eq!(erfolge.len(), 5, "Saat {saat} {erfolge:?}");
                frei = true;
                erfolge.push(sek);
                foto(&w, "6-familie");
                assert_eq!(w.dorf().filter(|m| m.buendel).count(), 4);
                for m in w.dorf().filter(|m| m.buendel) {
                    assert!(w.leute.iter().filter(|x| w.reitet(x.id)).all(|r| abstand(m.ort, r.ort) > 1.65));
                }
                println!("Saat {saat}: {erfolge:?}");
            }
            if sek == 195 && (!frei || erfolge[5] >= 195) {
                println!(
                    "Verspätet {saat}: {erfolge:?}, {:?}, {:?}, {:?}",
                    w.lehre(),
                    w.vorfall.as_ref().map(|v| v.was),
                    w.leute.iter().filter(|m| m.haushalt == 0).map(|m| (&m.name, m.ort, m.plan().front())).collect::<Vec<_>>()
                );
                verpasst.push(saat);
            }
            // Once the family arrives, use the same player as in the two-hour survey.
            // He has at most two sites open and chooses what he can actually supply.
            if frei && sek % 10 == 0 {
                spieler::regiere(&mut w, &mut suche);
            }
            if frei {
                if let Some(b) = w.bitten.iter().find(|b| b.stand == Stand::Offen).map(|b| b.id) {
                    let _ = w.befehl(Befehl::Versprich(b));
                }
                if w.vorfall_offen().is_some() {
                    let _ = (0..3).find(|&k| w.wahl_moeglich(k)).map(|k| w.befehl(Befehl::Entscheide(k)));
                }
                for b in &w.bauten[2..] {
                    // The house grows before one's eyes; the first dig and every fifth of it are something new to look at.
                    for (i, schwelle) in [0.05, 0.2, 0.4, 0.6, 0.8, 1.].into_iter().enumerate() {
                        if b.fortschritt() >= schwelle && !erreicht.contains(&(b.id, i)) {
                            erreicht.push((b.id, i));
                            erfolge.push(sek);
                        }
                    }
                }
                // Only the first fish, first boards, and so on. Another load
                // of a familiar good should not hide a dull stretch.
                if w.geschichte.gemacht.iter().zip(produziert).any(|(&n, alt)| n > 0 && alt == 0) {
                    produziert = w.geschichte.gemacht;
                    erfolge.push(sek);
                }
            }
        }
        w.bilanz().unwrap();
        erfolge.push(900);
        let pause = |ab| erfolge[ab..].windows(2).map(|p| hell[p[1]] - hell[p[0]]).max().unwrap_or(0);
        groesste = groesste.max(pause(0));
        if frei {
            danach = danach.max(pause(5));
            println!("Saat {saat}, längster Abstand {} s, ab Zuzug {} s", pause(0), pause(5));
        }
    }
    assert!(verpasst.is_empty(), "Zu spät auf {verpasst:?}");
    // At nought per cent there is something to see as well: the trees on the plot are felled and carried off first.
    assert!(groesste <= 165 && danach <= 165, "Längste Pause {groesste} s, nach dem Zuzug {danach} s");
}

#[test]
fn baustufen_ohne_sackgassen() {
    use Art::*;
    for saat in 0..8 {
        let mut w = Welt::gegruendet(saat, &Aufbruch::vorschlag(saat));
        let tor = w.bauten[0].welt([0., 22.]);
        // The camp must provide fuel, food, a roof and a defence without stone, a castle or a new arrival.
        for a in [Wohnhaus, Forsthuette, Uferhaus, Bauernhof] {
            let um = w.gemeint().into_iter().find(|g| g.art == Some(a)).map_or(tor, |g| g.ort);
            assert!(platz(&w, a, um).is_some(), "Saat {saat}, kein Platz für {a:?}");
        }
        for stufe in freischalten::STUFEN {
            while w.einwohner() < stufe {
                let fehlt = stufe - w.einwohner();
                w.familie_kommt(if fehlt == 6 { 3 } else { fehlt.min(5) });
            }
            assert_eq!(w.baustufe(), Some(stufe));
            for a in Art::ALLE.into_iter().filter(|a| !a.burgteil()) {
                assert_eq!(w.bau_frei(a), a.ab_einwohnern() <= stufe, "{stufe}, {a:?}");
                assert_eq!(w.eben_frei(a), stufe > 8 && stufe == a.ab_einwohnern());
                if a != Burg {
                    assert_eq!(w.erlaubt(a), w.bau_frei(a), "{stufe}, {a:?}");
                }
                if !a.plan().an.is_empty() && w.erlaubt(a) {
                    assert!(a.plan().an.iter().any(|&eltern| w.bau_frei(eltern)), "Kein Stammhaus für {a:?}");
                }
            }
            if stufe == 12 {
                assert!(platz(&w, Berghuette, tor).is_some(), "Saat {saat}, Stein fehlt");
            }
        }
        for m in w.leute.iter_mut().skip(8) {
            m.verscheiden();
        }
        assert_eq!(w.einwohner(), 8);
        let mut v = Welt::laden(&w.speichern()).unwrap();
        for _ in 0..125 {
            v.schritt();
        }
        assert_eq!(v.baustufe(), Some(80));
        assert!(v.erlaubt(Stollen) && !v.eben_frei(Stollen));
    }
}

#[test]
fn baustufen_behalten_alte_rechte() {
    let mut w = Welt::gegruendet(1, &Aufbruch::vorschlag(1));
    w.stelle_hin(Art::Stollen, [34., 35.], 0.);
    w.offen = regeln::wunsch::REIHE.iter().position(|&a| a == Art::Muehle).unwrap();
    let mut alt: serde_json::Value = serde_json::from_str(&w.speichern()).unwrap();
    alt["gruendung"].as_object_mut().unwrap().remove("ausbau");
    alt["gruendung"]["stunde"].as_object_mut().unwrap().remove("anfang");
    let v = Welt::laden(&alt.to_string()).unwrap();
    let v = Welt::laden(&v.speichern()).unwrap();
    assert_eq!(v.baustufe(), Some(8));
    for a in [Art::Stollen, Art::Berghuette, Art::Lager, Art::Weg, Art::Muehle] {
        assert!(v.erlaubt(a) && !v.eben_frei(a), "{a:?}");
    }
    assert!(!v.bau_frei(Art::Stadtkirche));
}

#[test]
fn baustufen_keine_zweiten_balken() {
    let mut w = Welt::gegruendet(1, &Aufbruch::vorschlag(1));
    let alt = w.beliebtheit();
    w.befehl(Befehl::Lehre { alle: true }).unwrap();
    assert_eq!(w.beliebtheit(), alt);
    assert!(w.befehl(Befehl::Anzuenden).is_err());
    let um = w.bauten[0].welt([0., 22.]);
    assert!(baue(&mut w, Art::Wohnhaus, um));
    let id = w.bauten[1].id;
    // The one set of prefitted rafters stays with this house.
    assert_eq!(w.bau(id).unwrap().dach.as_ref().unwrap().von, 1.);
    w.befehl(Befehl::Abriss(id)).unwrap();
    for _ in 0..120 {
        w.schritt();
    }
    let mut v = Welt::laden(&w.speichern()).unwrap();
    assert!(baue(&mut v, Art::Wohnhaus, um));
    let neu = v.bauten.last().unwrap().id;
    assert_ne!(neu, id);
    assert!(v.bau(neu).unwrap().dach.as_ref().unwrap().von < 1.);
    v.bilanz().unwrap();
}

#[test]
fn baustufen_geduld_auch_nach_dem_laden() {
    use regeln::stunde::{GRUSS, KRAEMER};
    let mut w = Welt::gegruendet(2, &Aufbruch::vorschlag(2));
    for _ in 0..950 {
        w.schritt();
    }
    assert!(!w.feuerstelle().unwrap().brennt);
    w.befehl(Befehl::Anzuenden).unwrap();
    let um = w.karren().unwrap().ort;
    assert!(baue(&mut w, Art::Wohnhaus, um));
    for _ in 0..2100 {
        w.schritt();
    }
    let f = w.hausfrage().unwrap();
    assert!(w.gelegenheiten().iter().all(|g| g.was != KRAEMER));
    let mut w = Welt::laden(&w.speichern()).unwrap();
    assert_eq!(w.hausfrage(), Some(f));
    w.befehl(Befehl::Vergib(f.paar[0])).unwrap();
    w.baut = true;
    for _ in 0..400 {
        w.schritt();
    }
    assert!(w.gelegenheiten().iter().all(|g| g.was != KRAEMER));
    w.baut = false;
    for fall in [KRAEMER, GRUSS] {
        // After eight minutes reading, the next visitor may need to
        // travel by daylight the following morning.
        for _ in 0..(TAG as usize * 10) {
            w.schritt();
            if w.gelegenheiten().iter().any(|g| g.was == fall) {
                break;
            }
            if let Some(b) = w.bitten.iter().find(|b| b.stand == Stand::Offen).map(|b| b.id) {
                let _ = w.befehl(Befehl::Versprich(b));
            }
            if w.vorfall_offen().is_some() {
                let _ = (0..3).find(|&k| w.wahl_moeglich(k)).map(|k| w.befehl(Befehl::Entscheide(k)));
            }
            if let Some(g) = w.gelegenheiten().first() {
                let id = g.id;
                let _ = (0..3).find(|&weg| w.befehl(Befehl::Urteil { frage: id, weg }).is_ok());
            }
        }
        let g = w.gelegenheiten().iter().find(|g| g.was == fall).unwrap_or_else(|| panic!("{fall:?} fehlt an Tag {} um {} Uhr, {:?}", w.tag(), w.stunde(), w.lehre())).clone();
        for _ in 0..4900 {
            w.schritt();
        }
        w = Welt::laden(&w.speichern()).unwrap();
        assert_eq!(w.gelegenheit_von(g.mensch).unwrap().id, g.id);
        let b = Befehl::Urteil { frage: g.id, weg: 0 };
        w.befehl(b.clone()).unwrap();
        assert!(w.befehl(b).is_err());
    }
    w.bilanz().unwrap();
}

#[test]
fn baustufen_bei_hunger_frost_und_raeubern() {
    for saat in 0..8 {
        let mut w = Welt::gegruendet(saat, &Aufbruch::vorschlag(saat));
        w.ohne_vorfaelle = true;
        // A winter evening after a missed meal, with two ordinary houses
        // and no new craft. Only food and fuel from the cart are used.
        let winter = kalender::im_jahre(0, kalender::WINTER);
        w.zeit = (winter as f64 + 19.99 / 24.) * TAG as f64;
        w.befehl(Befehl::Anzuenden).unwrap();
        let tor = w.bauten[0].welt([0., 22.]);
        for i in 0..2 {
            let (o, d) = platz(&w, Art::Wohnhaus, tor).unwrap();
            let id = w.stelle_hin(Art::Wohnhaus, o, d);
            let tuer = w.bau(id).unwrap().tuer();
            for ware in [Ware::Brennholz, Ware::Salzfisch] {
                w.bauten[0].entnehmen(ware, 2);
                w.bauten.last_mut().unwrap().einlagern(ware, 2);
            }
            let h = &mut w.haushalte[i];
            h.stelle_not(1., 1.);
            h.feuer_loeschen();
            h.haus = Some(id);
            let m = w.leute.iter_mut().find(|m| m.haushalt == h.id).unwrap();
            m.ort = tuer;
        }
        while w.tag() == winter {
            w.schritt();
        }
        assert_eq!(w.baustufe(), Some(8));
        for h in &w.haushalte {
            assert!(h.hunger() < 1. && h.kalt() < 1., "Saat {saat}, Hunger {}, Kälte {}", h.hunger(), h.kalt());
        }
        let start = [44., 60.];
        w.vorhaben = Some(nacht::Vorhaben { start, koepfe: 3, frueh: false });
        w.geruecht = Some(nacht::Geruecht { mensch: w.leute[0].id, name: w.leute[0].name.clone(), was: nacht::Klatsch::Raeuber(start, 3), gehoert: true, tag: w.tag() });
        let wehr = truppe::Vorsorge::Mistgabeln;
        assert!(w.aussicht_heute(wehr).is_some_and(|p| p > 0.));
        w.befehl(Befehl::Vorsorge(wehr)).unwrap();
        assert!(w.dorf().filter(|m| m.miliz == w.tag() + 1).count() >= 2);
        w.bilanz().unwrap();
    }
}

#[test]
fn tempo_zeigt_wendelin_beim_ersten_haus_nur_einmal() {
    for schnell in [0., 1., 2., 4.] {
        let mut w = Welt::gegruendet(1, &Aufbruch::vorschlag(1));
        w.tempo_gewaehlt(schnell);
        w.befehl(Befehl::Anzuenden).unwrap();
        for _ in 0..180 {
            w.schritt();
        }
        assert_eq!(w.lehre(), Some(Lehre::Haus));
        let ort = w.gemeint()[0].ort;
        assert!(baue(&mut w, Art::Wohnhaus, ort));
        for _ in 0..20 {
            w.schritt();
        }
        if schnell <= 1. {
            assert_eq!(w.wendelin_bemerkt(), Some(Lehre::Tempo));
            foto(&w, "8-tempo");
            if schnell == 0. {
                w.befehl(Befehl::Lehre { alle: false }).unwrap();
            } else {
                w.tempo_gewaehlt(2.);
            }
        }
        assert_ne!(w.lehre(), Some(Lehre::Tempo));
        let mut w = Welt::laden(&w.speichern()).unwrap();
        for _ in 0..1200 {
            w.schritt();
            assert_ne!(w.lehre(), Some(Lehre::Tempo));
        }
        assert_eq!(w.lehre(), Some(Lehre::Vergabe));
    }
}

#[test]
fn erledigte_schritte_verschwinden_auch_in_der_pause() {
    let mut w = Welt::gegruendet(1, &Aufbruch::vorschlag(1));
    for _ in 0..50 {
        w.schritt();
    }
    assert_eq!(w.wendelin_bemerkt(), Some(Lehre::Feuer));
    w.befehl(Befehl::Anzuenden).unwrap();
    assert_eq!(w.lehre(), None);
    assert!(w.gemeint().is_empty());
    assert_eq!(w.wendelin_bemerkt(), None);
    for _ in 0..330 {
        w.schritt();
    }
    assert_eq!(w.wendelin_bemerkt(), Some(Lehre::Haus));
    let ort = w.gemeint()[0].ort;
    assert!(baue(&mut w, Art::Wohnhaus, ort));
    assert_ne!(w.lehre(), Some(Lehre::Haus));
    assert!(w.gemeint().is_empty());
    assert_eq!(w.wendelin_bemerkt(), None);
    for _ in 0..1200 {
        w.schritt();
    }
    assert_eq!(w.lehre(), Some(Lehre::Vergabe));
    w.befehl(Befehl::Vergib(w.hausfrage().unwrap().paar[0])).unwrap();
    assert_ne!(w.lehre(), Some(Lehre::Vergabe));
}

#[test]
fn der_bauhinweis_weicht_einer_anderen_baustelle() {
    let mut w = Welt::gegruendet(1, &Aufbruch::vorschlag(1));
    w.befehl(Befehl::Anzuenden).unwrap();
    for _ in 0..20 {
        w.schritt();
    }
    assert_eq!(w.lehre(), Some(Lehre::Haus));
    let ort = w.gemeint()[0].ort;
    let art = Art::Forsthuette;
    let dreh = (0..4).map(|k| k as f32 * std::f32::consts::FRAC_PI_4).find(|&d| w.pruefe(art, ort, d).is_ok()).unwrap();
    w.befehl(Befehl::Bau { art, ort, dreh }).unwrap();
    for _ in 0..20 {
        w.schritt();
    }
    let geht = |o| (0..4).any(|k| w.pruefe(Art::Wohnhaus, o, k as f32 * std::f32::consts::FRAC_PI_4).is_ok());
    assert!(!geht(ort));
    assert_eq!(w.lehre(), Some(Lehre::Haus));
    assert!(geht(w.gemeint()[0].ort));
}

#[test]
fn zwei_fertige_haeuser_freuen_beide_familien() {
    let mut w = Welt::gegruendet(1, &Aufbruch::vorschlag(1));
    w.befehl(Befehl::Anzuenden).unwrap();
    let um = w.beim_herrn();
    for _ in 0..2 {
        assert!(baue(&mut w, Art::Wohnhaus, um));
    }
    for _ in 0..6000 {
        w.schritt();
        if w.bauten.iter().filter(|b| b.art == Art::Wohnhaus && b.fertig()).count() == 2 {
            break;
        }
    }
    assert_eq!(w.bauten.iter().filter(|b| b.art == Art::Wohnhaus && b.fertig()).count(), 2);
    let f = w.hausfrage().unwrap();
    let laune = f.paar.map(|h| w.haushalt(h).unwrap().laune());
    w.befehl(Befehl::Vergib(f.paar[1])).unwrap();
    assert_eq!(w.haushalt(f.paar[1]).unwrap().haus, Some(f.haus));
    assert!(w.zelte().is_empty());
    for (i, h) in f.paar.into_iter().enumerate() {
        let person = w.wer(w.sprecher(h).unwrap()).unwrap();
        assert_eq!(w.einzug_freut(person), Some(true));
        assert!(w.haushalt(h).unwrap().laune() >= laune[i]);
    }
    w.bilanz().unwrap();
}

#[test]
fn der_bauhinweis_bleibt_auch_beim_ausbau_frei() {
    for (saat, bis) in [(2, 680), (3, 440), (9, 165)] {
        let mut w = Welt::gross_gegruendet(saat, &Aufbruch::vorschlag(saat));
        w.sitze_beziehen(false);
        let mut s = spieler::Suche::default();
        for t in 0..bis {
            for _ in 0..10 {
                w.schritt();
            }
            for g in w.gemeint() {
                let Some(a) = g.art.filter(|&a| a != Art::Burg && a != Art::Acker) else { continue };
                assert!((0..4).any(|k| w.pruefe(a, g.ort, k as f32 * std::f32::consts::FRAC_PI_4).is_ok()), "Saat {saat}, Sekunde {t}, {a:?}, {:?}", w.pruefe(a, g.ort, 0.));
            }
            if t % 10 == 0 {
                spieler::regiere(&mut w, &mut s);
            }
        }
    }
}
