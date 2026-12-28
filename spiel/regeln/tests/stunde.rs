//! The first hour, played by somebody who only looks at what waves and glows in the village: when does each step really come,
//! in real minutes at the plain pace, and does all of it happen as well when nobody teaches anything?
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
    // Later on one more roof for whoever has none.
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
                    .map(|b| format!("{:?} {:.0}% Holz-{} Bretter-{} Stein-{}", b.art, b.fortschritt * 100., b.fehlt(Ware::Stamm), b.fehlt(Ware::Bretter), b.fehlt(Ware::Stein)))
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
            let fragt = w.hausfrage().is_some() || w.vorfall_offen().is_some() || w.bitten.iter().any(|b| b.stand == Stand::Offen);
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
/// Smoke from the first house of one's own at minute eight or so, and everything else in its order.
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
            um("Rauch", a.rauch, 4., 11.);
            um("Burgplatz", a.burg, 14., 24.);
            um("Dieb", a.dieb, 26., 36.);
            um("Händler", a.haendler, 34., 46.);
            um("Bote", a.bote, 52., 64.);
            // Where hands are short it comes a little later, but not in every valley.
            steinlos += a.stein.is_none_or(|t| t > 42.) as usize;
            spaet += a.turm.is_none_or(|t| t > 61.) as usize;
            assert!(a.turm.is_none_or(|t| t >= 35.), "{wie:?} {k}: Turm um {:?}", a.turm);
            // Fish on the table, or a field that is sown: before the second night the village has a way of its own.
            um("Eigener Weg", if wie == Wie::Fisch { a.essen } else { a.feld }, 10., 33.);
            um("Eigenes Essen", a.essen, 10., 60.);
            // For the first steps he takes one by the hand, afterwards he only speaks up when nothing happens.
            assert!(a.geredet.iter().all(|(l, _)| geduld(*l) <= 30.), "{wie:?} {k}: Wer den Zeichen folgt, hört Wendelin nicht: {:?}", a.geredet);
            assert!(a.geschichten <= 6, "{wie:?} {k}: {} Geschichten", a.geschichten);
        }
        assert!(steinlos <= 1, "{wie:?}: in {steinlos} von 8 Tälern kommt der erste Stein spät");
        assert!(spaet <= 3, "{wie:?}: in {spaet} von 8 Tälern kein Turm in der ersten Stunde");
    }
}
/// After the first hour the castle must not stand there half built for want of stone.
#[test]
fn die_burg_kommt_voran() {
    for (k, _, a) in viele(taeler(8), Wie::Fisch, 85.) {
        println!("{k}: Burg {:?} bis {:?}", a.burg, a.fertig);
        assert!(a.fertig.is_some_and(|t| t < 80.), "Saat {k}: Die Burg steht erst um {:?}", a.fertig);
    }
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
        assert!(w.geschichte.tote == 0 && w.haushalte.iter().all(|h| h.abgewiesen == 0.), "Saat {k}: Schweigen nimmt niemand übel");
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
            for _ in 0..200 {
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
            for _ in 0..600 {
                w.schritt();
            }
            if !w.beginne(Sache::Tausch) {
                continue;
            }
            while w.vorfall.as_ref().is_some_and(|v| v.stand == vorfall::Stand::Kommt) {
                w.schritt();
            }
            let v = w.vorfall_offen().cloned().unwrap();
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
            let voll = w.leute.iter().find(|m| w.ist_dieb(m) && m.traegt.is_some()).map(|m| m.id);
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
    assert!(mitten.lehre() == Some(Lehre::Holz) && mitten.wird_gelehrt(), "{:?}", mitten.lehre());
    let aus = frueher(serde_json::json!({ "fertig": u16::MAX, "dran": null }));
    assert!(aus.lehre().is_none() && !aus.wird_gelehrt());
}
