//! cargo run --release --example wege -- [seeds] [days] [first seed]
//! OHNE=1 disables stories. EINZELN=1 prints each village. Both gap measures include nights and both ends.
#[path = "../tests/hilfe/wahl.rs"]
mod wahl;
#[path = "../tests/hilfe/wege.rs"]
mod wege;
use regeln::{
    welt::{Tod, Was},
    *,
};
use std::collections::{BTreeMap, BTreeSet};
use wege::{Rat, Weg};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Anlass {
    Vorfall,
    Bitte,
    Markt,
    Klatsch,
    Dieb,
    Schuerfen,
    Burg,
    Weg,
    Land,
    Gewerk,
    Fund,
    Angriff,
    Betrieb,
    Zuzug,
}
const ANZAHL: usize = Anlass::Zuzug as usize + 1;

/// Count fresh choices, never an unchanged option on every poll.
#[derive(Default)]
struct Uhr {
    start: f64,
    letzte: f64,
    pause: f64,
    anfang: f64,
    seit: f64,
    warum: [usize; 6],
    grund: [usize; 6],
    zahl: [u32; ANZAHL],
    gesehen: BTreeSet<(Anlass, u32)>,
}
impl Uhr {
    fn bis(&mut self, jetzt: f64) {
        let zwei = self.start + 7200.;
        if self.letzte < zwei {
            self.anfang = self.anfang.max(jetzt.min(zwei) - self.letzte);
        }
        if jetzt - self.letzte > self.pause {
            self.pause = jetzt - self.letzte;
            self.seit = self.letzte;
            self.grund = self.warum;
        }
        self.warum = [0; 6];
        self.letzte = jetzt;
    }
    fn neu(&mut self, w: &Welt, art: Anlass, id: u32) {
        if self.gesehen.insert((art, id)) {
            self.zahl[art as usize] += 1;
            self.bis(w.zeit);
        }
    }
    fn schau(&mut self, w: &Welt) {
        if let Some(g) = w.getuschel() {
            self.neu(w, Anlass::Klatsch, g.tag);
        }
        for b in w.banden.iter().filter(|b| b.dieb && !b.flieht) {
            self.neu(w, Anlass::Dieb, b.id);
        }
    }
    fn rat(&mut self, w: &Welt) {
        for (i, a) in w.adern.iter().enumerate() {
            if w.erlaubt(Art::Berghuette) && !a.auftrag && a.wissen != gebiet::Wissen::Sicher && w.land.gebiete[w.land.gebiet(a.ort)].eigen {
                self.neu(w, Anlass::Schuerfen, i as u32);
            }
        }
        if let Some(art) = w.burg_naechstes().filter(|a| a.plan().preis.iter().all(|&(x, n)| w.bestand(x) >= n as u32)) {
            self.neu(w, Anlass::Burg, art as u32);
        }
        for (i, g) in w.land.gebiete.iter().enumerate() {
            if !g.eigen && g.lager.is_none() && g.preis > 0 && w.taler >= g.preis {
                self.neu(w, Anlass::Land, i as u32);
            }
        }
        // A busy approach that could actually be paved, once per door.
        if w.erlaubt(Art::Weg) && w.bestand(Ware::Stein) > 0 {
            for b in w.bauten.iter().filter(|b| b.fertig() && !b.art.offen()) {
                if self.gesehen.contains(&(Anlass::Weg, b.id)) {
                    continue;
                }
                let p = b.welt([0., b.art.plan().mass[1] / 2. + 2.]);
                if Land::feld(p).is_some_and(|f| w.land.pfad[f] > 0.5 && w.land.belag[f] == 0) && w.pruefe(Art::Weg, p, b.dreh).is_ok() {
                    self.neu(w, Anlass::Weg, b.id);
                }
            }
        }
        let baut = w.bauten.iter().any(|b| !b.fertig());
        let mangel = w.bauten.iter().any(|b| !b.fertig() && w.baustoff_fehlt(b));
        let grund = if mangel {
            0
        } else if baut && !w.dorf().any(|m| m.tauglich() && m.arbeit.is_none()) {
            1
        } else if baut {
            2
        } else if w.offen + 1 < w.rang.reicht() {
            3
        } else if w.offen + 1 < wunsch::REIHE.len() {
            4
        } else {
            5
        };
        self.warum[grund] += 1;
    }
}

#[derive(Default)]
struct Ergebnis {
    leute: usize,
    froh: f32,
    taler: i32,
    tote: [u32; 4],
    frei: f32,
    pause: f64,
    rang: usize,
    uhr: Uhr,
    haushalte: u32,
    schlecht: BTreeMap<String, f32>,
    tage: u32,
    mittel: f32,
    angriffe: u32,
    unbewaffnet: u32,
    korn: u32,
    hunger: usize,
    fisch: i64,
    spaet: u32,
    geld: [i32; 3],
    erz: u32,
    markt: Option<u32>,
    dorf: Option<u32>,
    wahl: wahl::Wahl,
}

fn spiele(saat: u64, weg: Weg, tage: u32, ohne: bool) -> Ergebnis {
    let mut rat = Rat::neu(weg);
    let mut w = Welt::neu(saat);
    w.ohne_vorfaelle = ohne;
    let mut e = Ergebnis::default();
    e.wahl = wahl::Wahl::neu(&w);
    e.uhr.start = w.zeit;
    e.uhr.letzte = w.zeit;
    let mut zuletzt = w.zeit;
    let (mut frei, mut alle) = (0u64, 0u64);
    let mut wartet = BTreeMap::new();
    let mut gekauft = 0;
    while w.tag() < tage && !w.haushalte.is_empty() {
        let vorher = w.gemeldet;
        w.schritt();
        for (i, m) in w.meldungen.iter().rev().take((w.gemeldet - vorher) as usize).enumerate() {
            let nr = w.gemeldet as u32 - i as u32;
            match m.was {
                Was::Bitte(_) => e.uhr.neu(&w, Anlass::Bitte, nr),
                Was::Haendler(_) => e.uhr.neu(&w, Anlass::Markt, nr),
                Was::Rang(wunsch::Rang::Dorf) => e.dorf = Some(w.tag()),
                Was::Rang(wunsch::Rang::Marktflecken) => e.markt = Some(w.tag()),
                Was::Fertig(a) if a.plan().haende > 0 => e.uhr.neu(&w, Anlass::Betrieb, nr),
                Was::Zuzug(..) => e.uhr.neu(&w, Anlass::Zuzug, nr),
                Was::Neu(a) => e.uhr.neu(&w, Anlass::Gewerk, a as u32),
                Was::Vorfall(..) => {
                    e.spaet += (w.tag() >= 8) as u32;
                    e.uhr.neu(&w, Anlass::Vorfall, nr);
                }
                Was::Ausgang(vorfall::Sache::Fund, _, t) => e.geld[0] += t,
                Was::Ausgang(vorfall::Sache::Wette, _, t) => e.geld[1] += t,
                Was::Gegengabe(t) => e.geld[2] += t,
                Was::Schuerfer(..) => e.uhr.neu(&w, Anlass::Fund, nr),
                Was::Raeuber(_) => {
                    e.uhr.neu(&w, Anlass::Angriff, nr);
                    e.angriffe += 1;
                    if w.bauten.iter().any(|b| b.art == Art::Wachturm && w.haende(b.id) > b.lager[Ware::Waffen] as usize) {
                        e.unbewaffnet += 1;
                    }
                }
                _ => {}
            }
            if let Was::Tot(_, grund) = m.was {
                e.tote[match grund {
                    Tod::Hunger => 0,
                    Tod::Kaelte => 1,
                    Tod::Kampf => 2,
                    Tod::Alter => 3,
                }] += 1;
            }
        }
        let takt = (w.zeit * 10.).round() as u64;
        if takt % 50 != 0 {
            continue;
        }
        e.uhr.schau(&w);
        e.wahl.schau(&w);
        // Sample each household once a day in the second half of the run.
        if takt % 10800 == 0 && w.tag() > tage / 2 {
            e.tage += 1;
            e.fisch += w.alles()[Ware::Fisch as usize];
            e.hunger += w.haushalte.iter().filter(|h| h.hunger > 0.).count();
            e.mittel += 100. * w.frohe();
            for h in &w.haushalte {
                e.haushalte += 1;
                for (g, x) in h.gruende.iter().filter(|(_, x)| *x < 0.) {
                    *e.schlecht.entry(format!("{g:?}")).or_default() += x;
                }
            }
        }
        if w.arbeitszeit() {
            for m in w.dorf().filter(|m| m.tauglich()) {
                alle += 1;
                frei += matches!(m.haltung, Haltung::Stehen | Haltung::Reden | Haltung::Sitzen) as u64;
            }
        }
        if takt % 200 != 0 {
            continue;
        }
        w.bilanz().unwrap();
        e.uhr.rat(&w);
        // Track the same load, an unmoving walker, or a site without progress.
        let mut pruefe = |id, wert, grenze, was: String| {
            let (alt, seit, da) = wartet.entry(id).or_insert((wert, w.zeit, takt));
            if *alt != wert {
                *alt = wert;
                *seit = w.zeit;
            }
            *da = takt;
            if (w.zeit - *seit) >= grenze && (w.zeit - *seit) < grenze + 20. {
                eprintln!("{weg:?} {saat}, Tag {}: {was} {id} seit {:.0}s", w.tag(), w.zeit - *seit);
            }
        };
        for m in w.dorf().filter(|m| m.tot.is_none()) {
            if let Some((x, n)) = m.traegt {
                pruefe(m.id, (x as u32, n as u32), TAG as f64, "Träger".into());
            } else if matches!(m.haltung, Haltung::Gehen | Haltung::Rennen) {
                pruefe(m.id, (m.ort[0].to_bits(), m.ort[1].to_bits()), 120., "Fußgänger".into());
            }
        }
        for d in &w.dinge {
            pruefe(d.id, (d.menge as u32, 0), 4. * TAG as f64, d.ware.name().into());
        }
        for b in w.bauten.iter().filter(|b| !b.fertig()) {
            let baum = w.land.baeume.iter().any(|t| t.gefaellt.is_none() && b.drin(t.ort, 1.2));
            let frei = w.dorf().filter(|m| m.tauglich() && m.arbeit.is_none()).count();
            let fehlt: Vec<_> = b.art.plan().preis.iter().map(|&(x, _)| (x, b.fehlt(x), w.bestand(x))).filter(|x| x.1 > 0).collect();
            let was = format!("{} {:.2} {:?}, fehlt {fehlt:?}, Baum {baum}, {frei} frei, Baustelle", b.art.name(), b.fortschritt, w.lage(b.id));
            pruefe(b.id, (b.fortschritt.to_bits(), b.lager.summe() as u32), 2. * TAG as f64, was);
        }
        wartet.retain(|_, v| v.2 == takt);
        if let Some(b) = rat.entscheide(&w) {
            let kauf = matches!(b, Befehl::Kaufe { .. });
            // Some payments happen immediately, others arrive in a later step.
            let vorher = w.taler;
            let geschichte = w.vorfall_offen().map(|v| v.was);
            if w.befehl(b).is_ok() {
                e.pause = e.pause.max(w.zeit - zuletzt);
                e.uhr.bis(w.zeit);
                zuletzt = w.zeit;
                gekauft += kauf as u32;
                match geschichte {
                    Some(vorfall::Sache::Fund) => e.geld[0] += w.taler - vorher,
                    Some(vorfall::Sache::Wette) => e.geld[1] += w.taler - vorher,
                    _ => {}
                }
            }
        }
    }
    w.bilanz().unwrap();
    assert_eq!(e.tote.iter().sum::<u32>(), w.geschichte.tote);
    e.pause = e.pause.max(w.zeit - zuletzt);
    e.leute = w.dorf().filter(|m| m.tot.is_none()).count();
    e.rang = w.rang as usize;
    e.froh = 100. * w.frohe();
    e.frei = 100. * frei as f32 / alle.max(1) as f32;
    e.uhr.bis(w.zeit);
    e.mittel /= e.tage.max(1) as f32;
    e.korn = w.geschichte.gemacht[Ware::Korn as usize];
    e.erz = w.geschichte.gemacht[Ware::Eisen as usize] + w.geschichte.gemacht[Ware::Kohle as usize];
    e.taler = w.taler;
    if std::env::var_os("EINZELN").is_some() {
        eprintln!(
            "{weg:?} {saat}, Dorf {:?}, ohne Wahl über {tage} Tage {}, erste 2 h {}, ohne Schürfen {}",
            e.dorf,
            e.wahl.ganz.ort(),
            e.wahl.anfang.ort(),
            e.wahl.ohne_erkunden.ort()
        );
        eprintln!(
            "{weg:?} {saat}, Hunger {}/{}, Fisch Ø {:.1}, Fang {}, ab Tag 8 {} Geschichten, Taler Fund/Wette/Nachbar {:?}",
            e.hunger,
            e.haushalte,
            e.fisch as f32 / e.tage.max(1) as f32,
            w.geschichte.gemacht[Ware::Fisch as usize],
            e.spaet,
            e.geld
        );
        for l in &e.wahl.luecken {
            eprintln!("Lücke {weg:?} {saat} {}", l.ort());
        }
        for x in e.schlecht.values_mut() {
            *x = (*x * 1000. / e.haushalte.max(1) as f32).round() / 1000.;
        }
        eprintln!(
            "{weg:?} {saat}, Marktflecken {:?}, froh Ø {:.0}%, Abzüge {:?}, Überfälle {} (davon {} mit Waffenmangel), Befehle {:.1} min, ohne Anlass {:.1} min ab Tag {:.2}, erste 2 h {:.1} min, Material/Leute/Bau/Meister/Rang/Plan {:?}, Anlässe {:?}",
            e.markt,
            e.mittel,
            e.schlecht,
            e.angriffe,
            e.unbewaffnet,
            e.pause / 60.,
            e.uhr.pause / 60.,
            e.uhr.seit / TAG as f64,
            e.uhr.anfang / 60.,
            e.uhr.grund,
            e.uhr.zahl
        );
        eprintln!(
            "{weg:?} {saat}: {} {:?} {:.0}% {} Taler {:?} Tote, Burg {}, {} Käufe, erzeugt {:?}, Bauten {:?}",
            e.leute,
            w.rang,
            e.froh,
            e.taler,
            e.tote,
            w.bauten[0].stufe,
            gekauft,
            w.geschichte.gemacht,
            w.bauten.iter().filter(|b| b.art != Art::Wohnhaus).map(|b| b.art).collect::<Vec<_>>()
        );
    }
    e
}
fn main() {
    let mut a = std::env::args().skip(1);
    let n = a.next().map(|x| x.parse::<u64>().unwrap()).unwrap_or(18);
    let tage = a.next().map(|x| x.parse().unwrap()).unwrap_or(96);
    let erste = a.next().map(|x| x.parse().unwrap()).unwrap_or(1);
    assert!(n > 0);
    println!("Tag {tage}, Saaten {erste}–{}. Mittelwerte, Ränge und Tote als Anzahlen, längste Pausen in Minuten.", erste + n - 1);
    println!("Ø spät zeigt die Stimmung in der zweiten Hälfte. Die Pausen gelten für Befehle, alle neuen Anlässe und diese in den ersten zwei Stunden.");
    println!("Tal         Weg      lebt   Leute W/H/D/M/S    froh  Ø spät  Taler  Hunger/Kälte/Kampf  müßig  Befehl Anlass erste 2h   Korn Erz+Kohle");
    let mut anlaesse = Vec::new();
    let mut entscheidungen = Vec::new();
    let ohne = std::env::var_os("OHNE").is_some();
    let laeufe = [Weg::Bauern, Weg::Bergbau, Weg::Handel]
        .map(|weg| {
            std::thread::spawn(move || {
                let mut taeler: [Vec<Ergebnis>; 3] = Default::default();
                for saat in erste..erste + n {
                    taeler[(saat % 3) as usize].push(spiele(saat, weg, tage, ohne));
                }
                (weg, taeler)
            })
        })
        .map(|l| l.join().unwrap());
    for (i, tal) in land::TAELER.iter().enumerate() {
        for (weg, d) in &laeufe {
            let d = &d[i];
            let n = d.len();
            if n == 0 {
                continue;
            }
            let zahl = |f: fn(&Ergebnis) -> f32| d.iter().map(f).sum::<f32>() / n as f32;
            let max = |f: fn(&Ergebnis) -> f64| d.iter().map(f).fold(0., f64::max) / 60.;
            let lebt = d.iter().filter(|e| e.leute > 0).count();
            let rang = (0..5).map(|i| d.iter().filter(|e| e.rang == i).count().to_string()).collect::<Vec<_>>().join("/");
            let tote = [0, 1, 2, 3].map(|i| d.iter().map(|e| e.tote[i]).sum::<u32>().to_string()).join("/");
            let weg = format!("{weg:?}");
            let schnitt = |f: fn(&Ergebnis) -> Option<u32>| {
                let t: Vec<_> = d.iter().filter_map(f).collect();
                if t.is_empty() {
                    return "-".to_owned();
                }
                format!("{:3.0} ({}/{})", t.iter().map(|&tag| tag as f32 * 18. + (17. - 7.4) * 0.75).sum::<f32>() / t.len() as f32, t.len(), n)
            };
            entscheidungen.push(format!(
                "{:11} {weg:8} {:>12} {:>12} {:9.1} {:9.1} {:9.1}",
                tal.name,
                schnitt(|e| e.dorf),
                schnitt(|e| e.markt),
                max(|e| e.wahl.ganz.dauer),
                max(|e| e.wahl.anfang.dauer),
                max(|e| e.wahl.ohne_erkunden.dauer)
            ));
            let zahlen = (0..ANZAHL).map(|i| format!("{:8.1}", d.iter().map(|e| e.uhr.zahl[i]).sum::<u32>() as f32 / n as f32)).collect::<String>();
            anlaesse.push(format!("{:11} {weg:8}{zahlen}", tal.name));
            println!(
                "{:11} {:8} {lebt:2}/{n}  {:5.1} {rang:11} {:4.0}% {:4.0}% {:6.1}  {tote:^18} {:4.1}% {:6.1} {:6.1} {:6.1}   {:5.0} {:6.0}",
                tal.name,
                weg,
                zahl(|e| e.leute as f32),
                zahl(|e| e.froh),
                zahl(|e| e.mittel),
                zahl(|e| e.taler as f32),
                zahl(|e| e.frei),
                max(|e| e.pause),
                max(|e| e.uhr.pause),
                max(|e| e.uhr.anfang),
                zahl(|e| e.korn as f32),
                zahl(|e| e.erz as f32)
            );
        }
    }
    println!("\nRang nach Ø Minuten (erreicht), längste Zeit ohne offene Wahl in Minuten (Stichprobe alle 5 s).");
    println!("Tal         Weg             Dorf  Marktflecken    gesamt  erste 2h  2h ohne Schürfen");
    for zeile in entscheidungen {
        println!("{zeile}");
    }
    println!("\nNeue Anlässe je Dorf im Mittel");
    let spalten = ["Vorfall", "Bitte", "Markt", "Klatsch", "Dieb", "Schürf.", "Burg", "Weg", "Land", "Gewerk", "Fund", "Angriff", "Betrieb", "Zuzug"];
    println!("Tal         Weg     {}", spalten.map(|s| format!("{s:>8}")).join(""));
    for zeile in anlaesse {
        println!("{zeile}");
    }
}

#[test]
fn derselbe_anlass_verkuerzt_die_pause_nicht() {
    let mut w = Welt::neu(1);
    let mut u = Uhr { start: w.zeit, letzte: w.zeit, ..Uhr::default() };
    w.zeit += 60.;
    u.neu(&w, Anlass::Weg, 1);
    w.zeit += 3600.;
    u.neu(&w, Anlass::Weg, 1);
    w.zeit += 3600.;
    u.bis(w.zeit);
    assert_eq!(u.zahl[Anlass::Weg as usize], 1);
    assert_eq!(u.pause, 7200.);
    assert_eq!(u.anfang, 7140.);
}

#[test]
fn ein_offener_schuerfauftrag_ist_keine_zweite_wahl() {
    let mut w = Welt::neu(1);
    // Keep only the survey. No materials, no market, no land for sale within reach.
    for b in &mut w.bauten {
        let n = b.lager[Ware::Stamm];
        b.lager[Ware::Stamm] = 0;
        w.buch.raus[Ware::Stamm as usize] += n as i64;
    }
    w.taler = 0;
    let mut wahl = wahl::Wahl::neu(&w);
    wahl.schau(&w);
    w.zeit += 240.;
    wahl.schau(&w);
    assert_eq!(wahl.anfang.dauer, 0.);
    assert_eq!(wahl.ohne_erkunden.dauer, 240.);
    for i in 0..w.adern.len() {
        w.befehl(Befehl::Schuerfen(i as u32)).unwrap();
    }
    wahl.schau(&w);
    w.zeit += 60.;
    wahl.schau(&w);
    assert_eq!(wahl.anfang.dauer, 60.);
    w.bilanz().unwrap();
}

#[test]
fn in_den_ersten_zwei_stunden_bleibt_auch_ohne_schuerfen_eine_wahl() {
    for weg in [Weg::Bauern, Weg::Bergbau, Weg::Handel] {
        for saat in 1..=6 {
            let wahl = spiele(saat, weg, 8, false).wahl;
            assert!(wahl.ohne_erkunden.dauer <= 210.001, "{weg:?} {saat}: {:?}", wahl.luecken);
        }
    }
}
