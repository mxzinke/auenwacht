//! The stories carry the game: no word twice in the first four hours, each has an end, and each answer is seen.
#[path = "../../bild/src/geschichten.rs"]
#[allow(dead_code)]
mod geschichten;
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{
    klein::{KLEIN, Mit, S, STUMM},
    leute::Haltung,
    requisit::{Auftritt, Zutat, besetzung, szenenbild},
    szene::{AUFRUF, BILDER},
    vorfall::{Fremd, Sache, Stand},
    welt::Was,
    *,
};
use std::collections::{BTreeMap, BTreeSet};

/// What one player gets to read in a stretch of time, and when.
struct Gelesen {
    worte: Vec<(f64, String)>,
    arten: Vec<(f64, Sache)>,
    plaene: Vec<u32>,
    stille: (f64, String),
}
fn spiele(saat: u64, stunden: f64, stumm: bool) -> Gelesen {
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    let (start, mut n) = (w.zeit, w.gemeldet);
    let mut g = Gelesen { worte: vec![], arten: vec![], plaene: vec![], stille: (0., String::new()) };
    let mut zuletzt = w.zeit;
    while w.zeit < start + stunden * 3600. {
        w.schritt();
        if w.takt % 100 == 0 && !stumm {
            spieler::regiere(&mut w, &mut s);
        }
        let neu = (w.gemeldet - n) as usize;
        n = w.gemeldet;
        for m in w.meldungen.iter().rev().take(neu) {
            match &m.was {
                Was::Vorfall(Sache::Herold, _) | Was::Ausgang(Sache::Herold, ..) => {}
                Was::Vorfall(s, namen) => {
                    // Without the names: the same joke about somebody else is the same joke.
                    let _ = namen;
                    g.worte.push((m.zeit, geschichten::zettel(*s, m.nr, "{n}|{a}")));
                    g.worte.push((m.zeit, geschichten::sagt(*s, m.nr, "{n}|{a}", false)));
                    g.worte.extend((0..3).map(|k| geschichten::antwort(*s, m.nr, "{n}|{a}", k)).filter(|t| !t.is_empty()).map(|t| (m.zeit, t)));
                    g.arten.push((m.zeit / TAG as f64, *s));
                    if *s == Sache::Morgenplan {
                        g.plaene.push(w.tag());
                    }
                }
                Was::Ausgang(s, namen, k) => {
                    g.worte.extend(geschichten::ausgang(*s, m.nr, if namen.is_empty() { "" } else { "{n}|{a}" }, *k).map(|t| (m.zeit, t)));
                }
                Was::Szene(nr, _) => g.worte.push((m.zeit, geschichten::szene(*nr, m.nr, "{n}|{a}"))),
                _ => {}
            }
        }
        let nacht = !(5.5..20.).contains(&w.stunde());
        if !nacht || w.szene.is_some() || w.vorfall_offen().is_some() || w.feiert().is_some() || !w.banden.is_empty() || w.getuschel().is_some() || w.feuer.is_some() {
            zuletzt = w.zeit;
        }
        if w.tag() >= 1 && w.her(zuletzt) > g.stille.0 {
            g.stille = (w.her(zuletzt), format!("Tag {} {:.1} h, {}", w.tag() + 1, w.stunde(), w.vorfall_wartet()));
        }
    }
    g
}
#[test]
fn vier_stunden_ohne_ein_wort_doppelt() {
    // One who answers and one who never does.
    let laeufe: Vec<_> = std::thread::scope(|s| {
        let h: Vec<_> = [(0, false), (1, false), (2, false), (3, true)].map(|(saat, stumm)| s.spawn(move || (saat, spiele(saat, 4., stumm)))).into_iter().collect();
        h.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let (mut fehler, mut still) = (vec![], 0);
    for (saat, g) in &laeufe {
        let mut mal = BTreeMap::<&str, Vec<f64>>::new();
        for (t, w) in &g.worte {
            mal.entry(w).or_default().push(*t);
        }
        for (w, t) in mal.iter().filter(|(_, t)| t.len() > 1) {
            fehler.push(format!("Saat {saat}: {}-mal „{w}“ nach {:?} min", t.len(), t.iter().map(|t| (t / 60.) as u32).collect::<Vec<_>>()));
        }
        // The same kind of story rests for some days, the cock for good. In a night with nothing at all
        // one may come a night earlier, in other words: four times in twelve nights at most, and once or never in most of 32 valleys.
        let mut frueher = 0;
        for (i, (tag, s)) in g.arten.iter().enumerate() {
            let pause = match s {
                Sache::Morgenplan => 1.5,
                s if s.nachts() => 2.5,
                _ => 3.2,
            };
            if let Some((vorher, _)) = g.arten[..i].iter().rev().find(|x| x.1 == *s).filter(|x| tag - x.0 < pause) {
                if s.nachts() && *s != Sache::Morgenplan && tag - vorher > 1.8 && frueher < 4 {
                    frueher += 1;
                    continue;
                }
                fehler.push(format!("Saat {saat}: {s:?} an Tag {vorher:.1} und {tag:.1}"));
            }
        }
        let abende: BTreeSet<_> = g.plaene.iter().collect();
        if abende.len() != g.plaene.len() {
            fehler.push(format!("Saat {saat}: zweimal am Abend geplant, {:?}", g.plaene));
        }
        println!("Saat {saat}: {} Geschichten, {} Worte, Pläne an {:?}, längste stille Nachtzeit {:.0} s bis {}", g.arten.len(), g.worte.len(), g.plaene, g.stille.0, g.stille.1);
        // One night in a hundred valleys is longer: whoever plays the story comes from the far end.
        still += (g.stille.0 > 180.) as u32;
        if g.stille.0 > if still > 1 { 180. } else { 300. } {
            fehler.push(format!("Saat {saat}: {:.0} s nichts zu sehen bis {}", g.stille.0, g.stille.1));
        }
        if g.arten.len() < 40 {
            fehler.push(format!("Saat {saat}: nur {} Geschichten", g.arten.len()));
        }
    }
    assert!(fehler.is_empty(), "\n{}", fehler.join("\n"));
}
fn alte_sachen() -> impl Iterator<Item = Sache> {
    [
        Sache::Verlaufen,
        Sache::Fund,
        Sache::Wette,
        Sache::Nachbar,
        Sache::Hochzeit,
        Sache::Nickerchen,
        Sache::Schlafwandler,
        Sache::Nachtsuche,
        Sache::Lagerfeuer,
        Sache::Morgenplan,
        Sache::Nachtwache,
        Sache::Zecher,
        Sache::Raschelt,
        Sache::Fruehauf,
        Sache::Hahn,
        Sache::Einkauf,
    ]
    .into_iter()
    .chain([Fremd::Spielmann, Fremd::Bader, Fremd::Soldat, Fremd::Pilger, Fremd::Gauner].map(Sache::Fremder))
}
/// Beasts and things as the stories call them, and what of the cast that may be.
const WORTE: &[(&str, &[Zutat])] = &[
    ("fuchs", &[Zutat::Fuchs]),
    ("schnecke schnecken", &[Zutat::Rennbrett]),
    ("schwein schweine", &[Zutat::Schwein]),
    ("schaf schafe", &[Zutat::Schaf]),
    ("hund hunde", &[Zutat::Hund]),
    ("katze katzen", &[Zutat::Katze]),
    ("hahn", &[Zutat::Hahn]),
    ("huhn hühner hühnern henne", &[Zutat::Huhn]),
    ("krähe krähen", &[Zutat::Kraehe]),
    ("igel", &[Zutat::Igel]),
    ("maus", &[Zutat::Maus]),
    ("frosch", &[Zutat::Frosch]),
    ("bienen", &[Zutat::Bienen]),
    ("glühwürmchen", &[Zutat::Gluehwurm]),
    ("ei eier", &[Zutat::Ei]),
    ("schuh schuhe", &[Zutat::Schuh]),
    ("mütze", &[Zutat::Muetze]),
    ("hut", &[Zutat::Hut, Zutat::Topfhut]),
    ("leiter", &[Zutat::Leiter]),
    ("brot laib", &[Zutat::Laib]),
    ("käse", &[Zutat::Kaese]),
    ("kohl", &[Zutat::Kohl, Zutat::Riesenkohl]),
    ("eimer", &[Zutat::Eimer]),
    ("apfel äpfel", &[Zutat::Apfel]),
    ("schemel", &[Zutat::Schemel]),
    ("pfütze", &[Zutat::Pfuetze]),
    ("schneemann", &[Zutat::Schneemann]),
    ("schneeball", &[Zutat::Schneeball]),
    ("topf", &[Zutat::Topf, Zutat::Topfhut, Zutat::Muenztopf]),
    ("deckel", &[Zutat::Deckel]),
    ("brief", &[Zutat::Brief]),
    ("band siegerband", &[Zutat::Band]),
    ("fisch fische", &[Zutat::Fisch]),
    ("brett", &[Zutat::Brett]),
    ("löffel", &[Zutat::Loeffel, Zutat::Riesenloeffel]),
    ("knochen", &[Zutat::Knochen]),
    ("hemd", &[Zutat::Hemd]),
    ("glas", &[Zutat::Glas]),
    ("socken", &[Zutat::Socke]),
    ("kissen", &[Zutat::Kissen]),
    ("zaun", &[Zutat::Zaun]),
    ("axt", &[Zutat::Axt]),
    ("hammer", &[Zutat::Hammer]),
    ("faden", &[Zutat::Faden]),
    ("mond", &[Zutat::Mond]),
];
/// Spoken of, but nobody says that it is here: story, word, why.
const NUR_WORTE: &[(&str, &str, &str)] = &[
    ("1", "hahn topf", "is soup"),
    ("30", "brot", "in the pocket"),
    ("2", "käse", "in the ears until somebody gets it out"),
    ("4", "leiter", "still with the neighbour"),
    ("8", "maus", "in the bread, that is the point"),
    ("13", "ei huhn", "eaten at Easter"),
    ("15", "mond", "in the sky"),
    ("19", "topf", "advice"),
    ("23", "schemel", "under water"),
    ("25", "schneeball", "melted in the soup"),
    ("27", "topf", "at the castle"),
    ("28", "topf", "there is no second one"),
    ("30", "kohl", "grows in the bed"),
    ("32", "schuh", "on his foot"),
    ("36", "löffel", "made of the plank"),
    ("42", "kohl", "in the store"),
    ("43", "hund", "under the bed until somebody looks"),
    ("45", "fisch", "indoors until he gets it"),
    ("47", "hühner", "on the page"),
    ("49", "huhn hahn", "drawn"),
    ("50", "hemd eimer", "on him, and beside the bed"),
    ("55", "socken", "gone, and in the boots of the other one"),
    ("56", "ei", "yesterday"),
    ("61", "fisch", "not to her liking"),
    ("Nickerchen/0", "eimer", "a helper carries it"),
    ("Nickerchen/2", "schafe schaf", "dreamt"),
    ("Schlafwandler/0", "huhn hemd", "dreamt, and worn"),
    ("Schlafwandler/1", "schwein kissen", "dreamt"),
    ("Schlafwandler/2", "mond", "in the sky"),
    ("Nachtsuche/1", "hühnern hühner", "at home"),
    ("Nachtsuche/2", "schaf", "gone, until it stands behind him"),
    ("Morgenplan/1", "axt hammer", "tomorrow"),
    ("Morgenplan/2", "fisch", "tomorrow"),
    ("Morgenplan/3", "axt topf", "tomorrow"),
    ("Morgenplan/4", "fisch schuh", "drawn"),
    ("Nachtwache/1", "kohl", "grows in the bed"),
    ("Zecher/1", "mond", "in the sky"),
    ("Zecher/2", "schuh eimer", "behind the window; a helper carries it"),
    ("Fruehauf/1", "mond", "in the sky"),
    ("Hahn/0", "topf", "indoors"),
    ("Fremder(Spielmann)/0", "hunde", "a manner of speaking"),
    ("Fremder(Spielmann)/2", "schafe", "on the pasture"),
    ("Fremder(Soldat)/0", "kohl topf", "hoped for"),
    ("Fremder(Pilger)/0", "schuh", "on his foot"),
    ("Fremder(Pilger)/1", "schuhe", "ahead of him"),
    ("Szene 0/1", "schuhe", "on the feet"),
    ("Szene 3/0", "maus", "that is him"),
    ("Szene 4/1", "schuh", "a measure"),
    ("Szene 5/0", "kohl", "grows in the bed"),
    ("Szene 5/1", "kohl", "grows in the bed"),
    ("Szene 6/0", "huhn", "a step of the dance"),
    ("Szene 8/0", "mond", "in the sky"),
    ("Szene 9/1", "schnecken", "in the grass"),
    ("Szene 10/0", "hund", "gone home"),
    ("Szene 12/0", "hemd", "worn"),
    ("Szene 14/0", "eimer", "missing"),
    ("Szene 14/1", "eimer", "still to be fetched"),
    ("Szene 15/1", "hammer", "the other one has none"),
    ("Szene 16/0", "schweine", "tomorrow"),
    ("Szene 17/1", "krähen", "what he does himself"),
    ("46", "hemd", "worn"),
    ("58", "eimer", "emptied by then"),
    ("75", "fische", "under the ice"),
    ("Nickerchen/2", "faden zaun", "lost, and dreamt"),
    ("Zecher/3", "eimer", "emptied by then"),
];
/// Whatever a text names, one sees: at the question what is there already, with the answers what comes then.
#[test]
fn was_genannt_wird_ist_zu_sehen() {
    let mut alle: Vec<(String, Vec<&str>, Vec<&str>, &[Auftritt])> = vec![];
    for (k, w) in geschichten::KLEINE.iter().enumerate() {
        alle.push((format!("{k}"), vec![w.0, w.1, w.2], vec![w.3, w.4], KLEIN[k].dinge));
    }
    for s in alte_sachen() {
        for w in geschichten::ALTE.iter().filter(|w| w.0 == s.nummer()) {
            alle.push((format!("{s:?}/{}", w.1), vec![w.2, w.3, w.4], vec![w.5, w.6], besetzung(s, w.1)));
        }
    }
    for (nr, x) in geschichten::SZENEN.iter().enumerate() {
        for (f, w) in x.iter().enumerate() {
            alle.push((format!("Szene {nr}/{f}"), vec![], vec![w.0, w.1, w.2], szenenbild(nr as u8, f as u8)));
        }
    }
    let mut benutzt = BTreeSet::new();
    let mut fehler = vec![];
    for (wo, jetzt, dann, dinge) in &alle {
        for (texte, spaeter) in [(jetzt, false), (dann, true)] {
            for t in texte {
                for wort in t.split(|c: char| !c.is_alphabetic()).map(str::to_lowercase) {
                    let Some((_, was)) = WORTE.iter().find(|w| w.0.split(' ').any(|x| x == wort)) else { continue };
                    if dinge.iter().any(|d| was.contains(&d.was) && (spaeter || !d.spaeter)) {
                        continue;
                    }
                    match NUR_WORTE.iter().find(|x| x.0 == wo && x.1.split(' ').any(|x| x == wort)) {
                        Some(x) => drop(benutzt.insert((x.0, wort.clone()))),
                        None => fehler.push(format!("(\"{wo}\", \"{wort}\", \"\"), // {}{t}", if spaeter { "dann: " } else { "" })),
                    }
                }
            }
        }
    }
    fehler.extend(
        NUR_WORTE.iter().flat_map(|x| x.1.split(' ').map(move |w| (x.0, w.to_string()))).filter(|x| !benutzt.contains(x)).map(|x| format!("{x:?} kommt gar nicht mehr vor")),
    );
    assert!(fehler.is_empty(), "\n{}", fehler.join("\n"));
}
#[test]
fn jede_geschichte_hat_ihre_worte() {
    assert_eq!(geschichten::KLEINE.len(), KLEIN.len());
    let teile = |t: &str| t.split('|').count();
    for (k, (x, w)) in KLEIN.iter().zip(geschichten::KLEINE).enumerate() {
        let enden: usize = x.antworten.iter().map(|a| a.aus.len()).sum();
        assert_eq!((teile(w.3), teile(w.4)), (x.antworten.len(), enden), "{k}: {}", w.0);
        assert!(!w.5.is_empty(), "{k}: kein Ende ohne Antwort");
        if x.mit == Mit::Keiner {
            assert!(![w.0, w.1, w.3, w.4, w.5].iter().any(|t| t.contains("{a}")), "{k}: spricht von einem, den es nicht gibt");
        } else {
            assert!(!w.2.is_empty(), "{k}: der zweite schweigt");
        }
        // Whatever the answer: somebody does something before it is over.
        for (i, a) in x.antworten.iter().enumerate() {
            let tut = a.a.iter().chain(a.b).filter(|s| !matches!(s, klein::S::Aus | klein::S::Schau(_))).count();
            assert!(tut >= 2, "{k}/{i}: man sieht nichts");
        }
    }
    for w in geschichten::ALTE.iter().map(|w| w.0).collect::<BTreeSet<_>>() {
        let n = geschichten::ALTE.iter().filter(|x| x.0 == w).count();
        assert!((0..n as u8).all(|f| geschichten::ALTE.iter().any(|x| (x.0, x.1) == (w, f))), "{w}");
    }
    for s in alte_sachen() {
        assert_eq!(geschichten::ALTE.iter().filter(|x| x.0 == s.nummer()).count(), s.fassungen() as usize, "{s:?}");
    }
    // No text stands in two places, and nobody speaks in dashes.
    let mut da = BTreeMap::new();
    for (wo, t) in geschichten::alle() {
        assert!(!t.contains('—') && !t.contains('–'), "{wo}: {t}");
        assert!(!t.contains("  ") && t.trim() == t, "{wo}: {t}");
        if let Some(vorher) = da.insert(t, wo.clone()) {
            panic!("„{t}“ steht bei {vorher} und {wo}");
        }
    }
}
/// Told again it says so, on the slip, at the beginning and at the end, and it still says what it said.
#[test]
fn noch_einmal_klingt_nach_noch_einmal() {
    let n = "Trudel|Hans";
    for s in alte_sachen().chain((0..KLEIN.len() as u8).map(Sache::Klein)) {
        for f in 0..s.fassungen() {
            let (neu, alt) = (geschichten::zettel(s, f, n), geschichten::zettel(s, f + schritte::MAL, n));
            assert!(alt.ends_with(&neu) && (alt.len() > neu.len() + 8 || neu.contains("wieder")), "{alt}");
            let (neu, alt) = (geschichten::sagt(s, f, n, false), geschichten::sagt(s, f + 2 * schritte::MAL, n, false));
            assert!(neu.is_empty() || alt.ends_with(&neu) && alt.len() > neu.len() + 8, "{alt}");
            assert_eq!(geschichten::antwort(s, f, n, 0), geschichten::antwort(s, f + schritte::MAL, n, 0));
            for wie in [0, 1, STUMM as i32] {
                let Some(neu) = geschichten::ausgang(s, f, n, wie) else { continue };
                let alt = geschichten::ausgang(s, f + 9 * schritte::MAL, n, wie).unwrap();
                assert!(alt.starts_with(&neu) && alt.ends_with("mehr mit."), "{alt}");
                assert!(geschichten::ausgang(s, f + schritte::MAL, n, wie).unwrap().ends_with("Das war Nummer zwei."));
            }
        }
    }
}
/// SAAT=n looks at another village.
fn saat() -> u64 {
    std::env::var("SAAT").ok().and_then(|x| x.parse().ok()).unwrap_or(4)
}
fn dorf(saat: u64, tage: f64) -> Welt {
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    while w.zeit < tage * TAG as f64 {
        w.schritt();
        if w.takt % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
    }
    w
}
/// Every one of the small ones, with every answer and with none.
#[test]
fn jede_kleine_geschichte_laesst_sich_ansehen() {
    let basis = dorf(saat(), 6.);
    let nr: Vec<u8> = (0..KLEIN.len() as u8).collect();
    let fehler: Vec<String> = std::thread::scope(|s| {
        let h: Vec<_> = nr
            .chunks(nr.len().div_ceil(4))
            .map(|teil| (teil.to_vec(), basis.clone()))
            .map(|(teil, b)| s.spawn(move || teil.into_iter().flat_map(|k| probiere(&b, k)).collect::<Vec<_>>()))
            .collect();
        h.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    // What has nobody or no place for it in this village, or is too far from him to be told in time, gets its chance in the next two.
    let spaeter = |f: &String| f.contains("kommt nicht") || f.contains("wird nie gefragt: None");
    let (mut fehlt, mut fehler): (Vec<_>, Vec<_>) = fehler.into_iter().partition(spaeter);
    for naechstes in 1..=2 {
        if fehlt.is_empty() {
            break;
        }
        let w = dorf(saat() + naechstes, 6.);
        let nochmal: Vec<String> = nr.iter().filter(|&&k| fehlt.iter().any(|f| f.starts_with(&format!("{k} ")))).flat_map(|&k| probiere(&w, k)).collect();
        let (nicht, falsch): (Vec<_>, Vec<_>) = nochmal.into_iter().partition(spaeter);
        fehlt = nicht;
        fehler.extend(falsch);
    }
    fehler.extend(fehlt);
    let ohne = fehler.iter().filter(|f| f.contains("kommt nicht")).count();
    println!("{}", fehler.join("\n"));
    // A trade this village does not have yet.
    assert!(ohne <= 2 && ohne == fehler.len(), "\n{}", fehler.join("\n"));
}
fn probiere(basis: &Welt, k: u8) -> Vec<String> {
    let x = &KLEIN[k as usize];
    let mut w = basis.clone();
    w.vorfall = None;
    w.szene = None;
    w.regie = Default::default();
    w.ohne_vorfaelle = true;
    // To the hour it belongs to.
    let ziel = x.zeit.0 + 0.7;
    while !(ziel..ziel + 0.2).contains(&w.stunde()) {
        w.schritt();
    }
    w.taler = 50;
    let mut fehler = vec![];
    let geht = (0..40).any(|_| {
        (0..20).for_each(|_| w.schritt());
        // For what follows on something else two of a family have to be at leisure.
        w.vorgeschichte(k);
        w.vorfall.is_none() && w.beginne(Sache::Klein(k)) || w.vorfall.is_some()
    });
    if !geht {
        return vec![format!("{k} kommt nicht zustande: {}", geschichten::KLEINE[k as usize].0)];
    }
    let id = w.vorfall.as_ref().unwrap().id;
    let offen = |w: &Welt| w.vorfall.as_ref().is_some_and(|v| v.id == id && v.stand == Stand::Offen);
    for _ in 0..1500 {
        if !offen(&w) {
            w.schritt();
        }
    }
    if !offen(&w) {
        return vec![format!("{k} wird nie gefragt: {:?}, {:?}", w.vorfall, w.requisiten)];
    }
    fehler.extend(zu_sehen(&w).map(|f| format!("{k}: {f}")));
    for a in 0..=x.antworten.len() as u8 {
        let mut w = w.clone();
        let n = w.gemeldet;
        let stumm = a == x.antworten.len() as u8;
        if !stumm && w.befehl(Befehl::Entscheide(a)).is_err() {
            continue;
        }
        let v = w.vorfall.clone().unwrap();
        let ab = w.zeit;
        let (mut tut, mut ende) = (BTreeSet::new(), None);
        while ende.is_none() && w.her(ab) < 260. {
            let da = |w: &Welt| w.bauten.iter().filter(|b| b.art == Art::Lager).map(|b| b.lager().clone()).collect::<Vec<_>>();
            let traegt = |w: &Welt, g: Ware| w.leute.iter().filter_map(|m| m.traegt()).filter(|t| t.0 == g).map(|t| t.1 as i64).sum::<i64>();
            let (rein, lager, haende) = (w.buch.rein, da(&w), Ware::ALLE.map(|g| traegt(&w, g)));
            w.schritt();
            // What a story gives lies there and is carried in, it does not turn up on the shelf.
            // Somebody may lay down a fish in the very step in which another is caught.
            for (g, _) in Ware::ALLE.into_iter().zip(haende).filter(|&(g, vorher)| w.buch.rein[g as usize] > rein[g as usize] && traegt(&w, g) >= vorher) {
                if da(&w).iter().zip(&lager).any(|(n, a)| (n[g] as i64 - a[g] as i64) == w.buch.rein[g as usize] - rein[g as usize]) {
                    fehler.push(format!("{k}/{a}: {} aus dem Nichts im Lager", g.name()));
                }
            }
            for id in [Some(v.mensch), v.zweiter].into_iter().flatten() {
                tut.extend(w.wer(id).filter(|m| m.drin.is_none()).map(|m| format!("{:?}", m.haltung)));
            }
            let neu = (w.gemeldet - n) as usize;
            ende = w.meldungen.iter().rev().take(neu).find_map(|m| if let Was::Ausgang(Sache::Klein(x), _, wie) = m.was { (x == k).then_some((w.her(ab), wie)) } else { None });
        }
        match ende {
            None => fehler.push(format!("{k}/{a} endet nicht: {:?}", w.vorfall)),
            // Without an answer the light ones go on by themselves, one way or the other.
            Some((_, wie)) if stumm != (wie == STUMM as i32) && !(stumm && Sache::Klein(k).von_allein()) => fehler.push(format!("{k}/{a}: Ende {wie}")),
            // Nobody waits for those that go on by themselves.
            Some((t, _)) if !stumm && t > if Sache::Klein(k).von_allein() { 240. } else { 120. } => fehler.push(format!("{k}/{a}: erst nach {t:.0} s, {tut:?}")),
            _ if !stumm && tut.iter().filter(|h| *h != "Stehen").count() == 0 => fehler.push(format!("{k}/{a}: keiner tut etwas")),
            _ => {}
        }
        if let Err(e) = w.bilanz() {
            fehler.push(format!("{k}/{a}: {e}"));
        }
        fehler.extend(liegt_herum(&mut w).into_iter().map(|f| format!("{k}/{a}: {f}")));
    }
    fehler
}
/// The old ones that have something to show, in the words that speak of it.
#[test]
fn die_alten_zeigen_auch_etwas() {
    let basis = dorf(saat(), 6.);
    let zeiten = |s: Sache| match s {
        Sache::Verlaufen | Sache::Hochzeit => 13.6,
        Sache::Fund => 9.,
        Sache::Nachtsuche | Sache::Raschelt | Sache::Zecher => 22.7,
        Sache::Morgenplan => 20.,
        _ => 4.6,
    };
    let alle: Vec<(Sache, u8)> = [Sache::Verlaufen, Sache::Fund, Sache::Hochzeit, Sache::Nachtsuche, Sache::Zecher, Sache::Morgenplan, Sache::Raschelt, Sache::Hahn]
        .into_iter()
        .flat_map(|s| (0..s.fassungen()).map(move |f| (s, f)))
        .filter(|x| !besetzung(x.0, x.1).is_empty())
        .collect();
    let fehler: Vec<String> = std::thread::scope(|x| {
        let h: Vec<_> = alle.iter().map(|a| (*a, basis.clone())).map(|((s, f), b)| x.spawn(move || zeige_alte(b, s, f, zeiten(s)))).collect();
        h.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    assert!(fehler.is_empty(), "\n{}", fehler.join("\n"));
}
fn zeige_alte(mut w: Welt, s: Sache, f: u8, zeit: f32) -> Vec<String> {
    let mut fehler = vec![];
    (w.vorfall, w.szene, w.ohne_vorfaelle) = (None, None, true);
    while !(zeit..zeit + 0.2).contains(&w.stunde()) {
        w.schritt();
    }
    // Somebody may be called away before he gets there: then once more.
    for _ in 0..3 {
        let geht = (0..200).any(|_| {
            (0..20).for_each(|_| w.schritt());
            w.beginne_als(s, f)
        });
        if !geht {
            println!("{s:?} {f}: niemand dafür da");
            return fehler;
        }
        for _ in 0..4000 {
            if w.vorfall_offen().is_none() && w.vorfall.is_some() {
                w.schritt();
            }
        }
        if w.vorfall_offen().is_some() {
            break;
        }
    }
    if w.vorfall_offen().is_none() {
        fehler.push(format!("{s:?} {f} wird nie gefragt: {:?}, {:?}", w.vorfall, w.requisiten));
        return fehler;
    }
    fehler.extend(zu_sehen(&w).map(|x| format!("{s:?} {f}: {x}")));
    for k in 0..3 {
        let mut w = w.clone();
        let nr = w.vorfall.as_ref().unwrap().id;
        if w.befehl(Befehl::Entscheide(k)).is_err() {
            continue;
        }
        let (ab, mut da) = (w.zeit, BTreeSet::new());
        while w.zeit < ab + 60. || w.vorfall.is_some() && w.zeit < ab + 420. {
            w.schritt();
            da.extend(w.requisiten_von(nr).map(|r| format!("{:?}", r.was)));
        }
        println!("{s:?} {f}/{k}: {da:?}");
        fehler.extend(liegt_herum(&mut w).into_iter().map(|x| format!("{s:?} {f}/{k}: {x}")));
    }
    fehler
}
/// Within seven minutes all that has legs or belongs in a house is gone again.
fn liegt_herum(w: &mut Welt) -> Vec<String> {
    use requisit::Zutat::*;
    let bleibt = [Schneemann, Schneekopf, Loch, Zaun, Pfuetze, Steinkopf, Brief, Plan, Planbaum, Planfisch, Planhaus];
    let da = |w: &Welt| w.requisiten.iter().filter(|r| !bleibt.contains(&r.was)).map(|r| format!("noch da: {r:?}")).collect::<Vec<_>>();
    let ab = w.zeit;
    while w.zeit < ab + 420. && !da(w).is_empty() {
        (0..50).for_each(|_| w.schritt());
    }
    da(w)
}
/// What the words speak of stands there, and near enough to be seen in one look.
fn zu_sehen(w: &Welt) -> impl Iterator<Item = String> {
    let v = w.vorfall.as_ref().unwrap();
    besetzung(v.was, v.fassung).iter().enumerate().filter(|(_, a)| !a.spaeter).filter_map(|(i, a)| {
        let da = w.wer(v.mensch).map_or(v.ort, |m| m.ort);
        match w.requisiten_von(v.id).find(|r| r.i == i as u8 && r.was == a.was) {
            None => Some(format!("{:?} fehlt", a.was)),
            Some(r) if abstand(r.ort, da) > 14. => Some(format!("{:?} ist {:.0} m weg", a.was, abstand(r.ort, da))),
            Some(r) if r.gross < 0.5 => Some(format!("{:?} ist noch klein", a.was)),
            _ => None,
        }
    })
}
/// Whoever is read to does not walk away in the middle of the sentence.
#[test]
fn beim_lesen_laeuft_keine_frist() {
    let mut w = dorf(2, 1.4);
    w.vorfall = None;
    let k = (0..KLEIN.len() as u8)
        .find(|&k| {
            !Sache::Klein(k).von_allein() && KLEIN[k as usize].nach.is_none() && KLEIN[k as usize].zeit.0 < 10. && KLEIN[k as usize].zeit.1 > 16. && w.beginne(Sache::Klein(k))
        })
        .unwrap();
    while w.vorfall_offen().is_none() {
        w.schritt();
    }
    w.ohne_vorfaelle = true;
    let mensch = w.vorfall.as_ref().unwrap().mensch;
    w.liest = Some(mensch);
    (0..4000).for_each(|_| w.schritt());
    assert!(w.vorfall_offen().is_some(), "die Frage ist beim Lesen verfallen");
    // The card is closed: the time that was left is still left, and then it ends in words.
    w.liest = None;
    (0..200).for_each(|_| w.schritt());
    assert!(w.vorfall_offen().is_some());
    let n = w.gemeldet;
    (0..3500).for_each(|_| w.schritt());
    assert!(w.vorfall.is_none());
    let neu = (w.gemeldet - n) as usize;
    assert!(
        w.meldungen
            .iter()
            .rev()
            .take(neu)
            .any(|m| m.was == Was::Ausgang(Sache::Klein(k), if let Was::Ausgang(_, n, _) = &m.was { n.clone() } else { String::new() }, STUMM as i32))
    );
}
/// Somebody goes for the bucket, pours it, and the sleeper is on his feet.
#[test]
fn der_eimer_trifft() {
    for saat in 0..3 {
        let mut w = dorf(saat, 2.4);
        w.vorfall = None;
        w.ohne_vorfaelle = true;
        while !(0..10).any(|_| w.beginne(Sache::Nickerchen)) {
            w.schritt();
        }
        while w.vorfall_offen().is_none() && w.vorfall.is_some() {
            w.schritt();
        }
        let v = w.vorfall.clone().unwrap();
        w.befehl(Befehl::Entscheide(2)).unwrap();
        let (mut eimer, mut guss, mut wach) = (false, false, false);
        for _ in 0..1200 {
            w.schritt();
            eimer |= w.leute.iter().any(|m| m.eimer() && m.guss() && m.drin.is_none());
            guss |= w.leute.iter().any(|m| m.haltung == Haltung::Giessen && abstand(m.ort, v.ort) < 2.5);
            wach |= guss && w.wer(v.mensch).unwrap().haltung == Haltung::Aufschrecken;
        }
        assert!(eimer && guss && wach, "Saat {saat}: Eimer {eimer}, Guss {guss}, wach {wach}");
    }
}
/// Every scene of the night is played to its end by both of them.
#[test]
fn jede_nachtszene_wird_gespielt() {
    // One of the two may be held up on the way and come late for the laugh. Then another village has to show it.
    let fehler = |saat: u64, welche: Vec<usize>| -> Vec<(usize, String)> {
        let basis = dorf(saat, 6.);
        std::thread::scope(|s| {
            let h: Vec<_> = (0..4)
                .map(|t| (basis.clone(), welche.iter().copied().skip(t).step_by(4).collect::<Vec<_>>()))
                .map(|(b, v)| s.spawn(move || v.into_iter().flat_map(|k| spiele_szene(&b, k).into_iter().map(move |f| (k, f))).collect::<Vec<_>>()))
                .collect();
            h.into_iter().flat_map(|h| h.join().unwrap()).collect()
        })
    };
    let (niemand, haengt): (Vec<_>, Vec<_>) = fehler(saat(), (0..AUFRUF as usize).collect()).into_iter().partition(|f| f.1.contains("niemand"));
    println!("{niemand:?}\n{haengt:?}");
    let mut noch: Vec<usize> = haengt.iter().map(|f| f.0).collect();
    noch.dedup();
    assert!(niemand.len() <= 2 && noch.len() <= 1, "{niemand:?}\n{haengt:?}");
    if !noch.is_empty() {
        let f = fehler(saat() + 1, noch);
        assert!(f.is_empty(), "{f:?}");
    }
}
fn spiele_szene(basis: &Welt, k: usize) -> Vec<String> {
    let b = &BILDER[k];
    let mut w = basis.clone();
    (w.vorfall, w.szene, w.ohne_vorfaelle) = (None, None, true);
    while w.feier.is_some() || !(b.zeit.0 + 0.3..b.zeit.0 + 0.5).contains(&w.stunde()) {
        w.schritt();
    }
    let geht = (0..90).any(|_| {
        (0..20).for_each(|_| w.schritt());
        w.szene_beginnt(k as u8, 0, None)
    });
    if !geht {
        return vec![format!("{k}: niemand dafür da")];
    }
    let s = w.szene.clone().unwrap();
    let ab = w.zeit;
    let mut tut = [BTreeSet::new(), BTreeSet::new()];
    while w.szene.is_some() {
        w.schritt();
        if std::env::var("BILD").is_ok_and(|b| b == k.to_string()) && w.takt % 40 == 0 {
            for id in [Some(s.mensch), s.zweiter].into_iter().flatten() {
                let m = w.wer(id).unwrap();
                println!("{:.0} {id} {:?} {:?} drin {:?} stau {} {:?}", w.zeit - ab, m.ort, m.haltung, m.drin, m.stau(), m.plan().iter().take(3).collect::<Vec<_>>());
            }
        }
        for (t, id) in tut.iter_mut().zip([Some(s.mensch), s.zweiter]) {
            // Out of bed one stretches behind the window.
            t.extend(id.and_then(|id| w.wer(id)).filter(|m| m.drin.is_none() || m.haltung == Haltung::Strecken).map(|m| format!("{:?}", m.haltung)));
        }
    }
    let soll = |p: &[S]| {
        p.iter()
            .filter_map(|s| match s {
                S::Tu(h, _) => Some(format!("{h:?}")),
                S::Guss => Some("Giessen".into()),
                S::Umarme => Some("Umarmen".into()),
                _ => None,
            })
            .collect::<BTreeSet<_>>()
    };
    let mut fehler = vec![];
    for (wer, (t, p)) in ["erste", "zweite"].iter().zip(tut.iter().zip([b.a, b.b])) {
        let fehlt: Vec<_> = soll(p).difference(t).cloned().collect();
        if !fehlt.is_empty() {
            fehler.push(format!("{k}: der {wer} tut nie {fehlt:?}, nur {t:?}, Ende nach {:.0} s", w.zeit - ab));
        }
    }
    fehler
}
/// Whoever is on the way for a ladder brings the ladder, dance or no dance.
#[test]
fn ein_fest_nimmt_keinem_seine_geschichte() {
    use regeln::leute::{Tun, Wirkung};
    let mut w = dorf(saat(), 6.);
    (w.vorfall, w.feier) = (None, None);
    while !(9. ..12.).contains(&w.stunde()) || !w.beginne(Sache::Klein(4)) {
        w.schritt();
    }
    while w.vorfall_offen().is_none() {
        w.schritt();
    }
    let wer = w.vorfall.as_ref().unwrap().mensch;
    // This answer costs a thaler, and the village may just have spent its last.
    w.taler += 5;
    w.befehl(Befehl::Entscheide(1)).unwrap();
    w.feier = None;
    w.feste(fest::Anlass::Rang);
    w.feier.as_mut().unwrap().ab = w.zeit;
    while w.fest <= 0. {
        w.schritt();
    }
    let plan = w.wer(wer).unwrap().plan();
    assert!(plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Requisit(..)))), "{plan:?}");
}
/// Once through three years, hour by hour: what can be told just then speaks of nothing that is not about,
/// and nothing has become so particular that its hour never comes.
#[test]
fn jede_geschichte_passt_in_ihre_jahreszeit() {
    use regeln::natur::passt;
    let mut w = Welt::neu(7);
    let (mut klein, mut szenen, mut gross) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    let mut falsch = BTreeSet::new();
    for h in 0..3 * kalender::JAHR * 24 {
        w.zeit = (h as f64 + 0.6) / 24. * TAG as f64;
        w.eis = w.eis_um(w.zeit);
        w.nass = w.himmel().nass(w.zeit);
        let mut lies = |wo: String, t: String| {
            if !passt(&t, w.himmel(), w.zeit) {
                falsch.insert(format!("{} {wo}: {t}", w.datum().kurz()));
            }
        };
        for (s, f) in w.jetzt_erzaehlbar() {
            match s {
                Sache::Klein(k) => klein.insert(k as u32),
                _ => gross.insert((s.nummer(), f)),
            };
            let n = "Ute|Kunz";
            let worte = [geschichten::zettel(s, f, n), geschichten::sagt(s, f, n, false), geschichten::sagt(s, f, n, true)];
            let worte = worte
                .into_iter()
                .chain((0..4).map(|k| geschichten::antwort(s, f, n, k)))
                .chain([0, 1, 2, 3, STUMM as i32].into_iter().filter_map(|k| geschichten::ausgang(s, f, n, k)));
            worte.for_each(|t| lies(format!("{s:?}/{f}"), t));
        }
        for (nr, f) in w.szenen_jetzt() {
            szenen.insert((nr, f));
            for t in [geschichten::szene(nr, f, "Ute|Kunz"), geschichten::szene_denkt(nr, f, "Ute|Kunz", false), geschichten::szene_denkt(nr, f, "Ute|Kunz", true)] {
                lies(format!("Szene {nr}/{f}"), t);
            }
        }
    }
    assert!(falsch.is_empty(), "{falsch:#?}");
    let fehlt: Vec<_> = (0..KLEIN.len() as u32).filter(|k| !klein.contains(k)).collect();
    assert!(fehlt.is_empty(), "Kommt nie: {fehlt:?}");
    assert_eq!(szenen.len(), (AUFRUF as usize) * 2, "{szenen:?}");
    assert!(gross.len() > 50, "{}", gross.len());
}
