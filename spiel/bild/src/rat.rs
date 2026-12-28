//! What makes sense next, and why: one picture for the reason, one for the deed, one click to do it.
use crate::platzsuche::{Frage, orte};
use crate::tafel::{Blatt, Modus, Wahl, Wunsch, schluessel};
use crate::texte;
use regeln::bauen::{Bau, Betrieb, Lage, Weise};
use regeln::wunsch::{Anliegen, REIHE, Stand};
use regeln::{Art, Befehl, Ware, Welt};

mod lehre;
mod reihe;
mod vorhaben;
mod waren;
mod wehr;
pub use self::wehr::auf_dem_weg;
use self::{reihe::*, wehr::*};
pub use self::{vorhaben::*, waren::*};

pub type Zeichen = (&'static str, String);
#[derive(Clone)]
pub struct Rat {
    /// What Wendelin says to it.
    pub text: String,
    pub warum: Zeichen,
    pub was: Zeichen,
    /// The house it is about, as long as nobody has begun it.
    pub art: Option<Art>,
    pub tu: Wunsch,
    /// Cannot wait: he speaks up by himself.
    pub eilt: bool,
}
pub fn warenbild(w: Ware) -> Zeichen {
    ("ware", schluessel(w.name()))
}
pub fn hausbild(a: Art) -> Zeichen {
    ("bau", if a.burgteil() { "burg".into() } else { schluessel(a.name()) })
}
/// Not the same joke every day.
fn heute(welt: &Welt, worte: &[&str]) -> String {
    texte::fassung(welt.tag() as u64, &regeln::natur::passende(worte, welt.uhr())).to_string()
}
/// The first sentence of the remedy carries the action, even in a short bubble.
fn dazu(grund: &str, r: &Rat) -> String {
    let grund = grund.trim();
    // Only a stop before a space ends a sentence: "Bau noch einen!" stays whole, a dot in a name does not split.
    let satz = |t: &str| t.char_indices().find(|&(i, c)| matches!(c, '.' | '!' | '?') && t[i + 1..].starts_with(' ')).map_or(t.len(), |(i, _)| i + 1);
    // The full first greeting ends with the actual building instruction.
    let rat =
        if r.art == Some(Art::Forsthuette) && r.text == texte::vogt(Art::Forsthuette) { r.text.rsplit_once(". ").map_or(r.text.as_str(), |(_, auftrag)| auftrag) } else { &r.text };
    format!("{} {}", &grund[..satz(grund)], &rat[..satz(rat)])
}
/// The good a new house is wanted for.
pub fn wofuer(a: Art) -> Zeichen {
    use Art::*;
    match a {
        Forsthuette => warenbild(Ware::Stamm),
        Holzfaeller => ("grund", "warm".into()),
        Saege => warenbild(Ware::Bretter),
        Uferhaus | Fischer => warenbild(Ware::Fisch),
        Wohnhaus => ("grund", "keindach".into()),
        Berghuette | Steinbruch => warenbild(Ware::Stein),
        Lager => ("lage", "voll".into()),
        Weg => ("grund", "matsch".into()),
        Bauernhof | Acker => warenbild(Ware::Korn),
        Muehle => warenbild(Ware::Mehl),
        Backstube => warenbild(Ware::Brot),
        Handwerkerhaus | Schmiede => warenbild(Ware::Werkzeug),
        Foerster => ("lage", "keinbaum".into()),
        Marktplatz | Gaestekammer | Gaestehaus => ("ware", "taler".into()),
        Karrenschuppen | Ochsenstall => ("lage", "wartet".into()),
        Taverne | Braukeller => ("grund", "keinbier".into()),
        Vorposten => ("knopf", "karte".into()),
        Wachturm => ("grund", "unbewacht".into()),
        Mauer | Tor | Eckturm => ("grund", "angst".into()),
        Salzerei => warenbild(Ware::Salzfisch),
        Keller => ("grund", "hunger".into()),
        Weide => warenbild(Ware::Wolle),
        Stollen => warenbild(Ware::Eisen),
        a if a.vorhaben() => ("ware", "taler".into()),
        _ => ("knopf", "bauen".into()),
    }
}
/// Takes a house into the hand.
pub fn baue(a: Art) -> Wunsch {
    Wunsch::Modus(crate::tafel::werkzeug(a))
}
pub fn neubau(a: Art, eilt: bool) -> Rat {
    Rat { text: texte::vogt(a).into(), warum: wofuer(a), was: hausbild(a), art: Some(a), tu: baue(a), eilt }
}
/// Until the search is through, there is room.
fn hat_platz(welt: &Welt, a: Art) -> bool {
    orte(welt, if a.anbau() { Frage::An(a) } else { Frage::Haus(a) }).is_none_or(|l| !l.is_empty())
}
/// The valley is full: what the church would have to push aside, one thing after the other.
fn im_weg(welt: &Welt) -> Option<Rat> {
    let l = orte(welt, Frage::ImWeg)?;
    let da: Vec<_> = l.iter().filter_map(|o| welt.bauten.iter().find(|b| b.ort == o.0)).collect();
    let geht = |b: &regeln::Bau| b.abriss || welt.wird_abgerissen(b.id);
    let b = da.iter().find(|b| !geht(b)).or(da.first())?;
    let text = if geht(b) {
        heute(welt, &["Da machen die Leute schon Platz für die Kirche.", "{Der} wird abgerissen, damit die Kirche hier Platz hat."])
    } else {
        heute(
            welt,
            &["Wenn Ihr hier die Kirche bauen wollt, müsst Ihr erst {den} abreißen.", "{Der} steht der Kirche im Weg. Schaut Euch bitte an, was wir dafür abreißen müssten."],
        )
    };
    let was = if geht(b) { hausbild(Art::Stadtkirche) } else { ("knopf", "abriss".into()) };
    Some(Rat { text: texte::haus(&text, b.art), warum: hausbild(Art::Stadtkirche), was, art: None, tu: Wunsch::Wahl(Wahl::Bau(b.id)), eilt: false })
}
/// Whether the hut a quarry leans on finds a new place with rock beside it, anywhere on our land.
fn hat_fels(welt: &Welt) -> bool {
    orte(welt, Frage::Gut(Art::Berghuette)).is_none_or(|l| !l.is_empty())
}
/// The way to a house nobody has begun. An annexe waits until the house it leans on stands
/// (then the site is the news), and needs a second one where the first has no room beside it.
fn schritt(welt: &Welt, a: Art) -> Option<Rat> {
    let da = |x: Art| welt.bauten.iter().any(|b| b.art == x);
    if !welt.eingefuehrt(a) || da(a) || a.reihe() {
        return None;
    }
    // It follows its house as soon as there is wood for it.
    if welt.kommt_von_allein(a) && hat_platz(welt, a) {
        return None;
    }
    let an = a.plan().an;
    if !an.iter().any(|&x| da(x)) || hat_platz(welt, a) {
        return Some(neubau(texte::grundlage(welt, a), false));
    }
    if welt.bauten.iter().any(|b| an.contains(&b.art) && !b.fertig()) {
        return None;
    }
    // No rock left to lean on: then stone comes on a wagon.
    // The same for a gallery: advice nobody can follow is no advice.
    if matches!(a, Art::Steinbruch | Art::Stollen) && !hat_fels(welt) {
        return None;
    }
    // Nobody builds a second mill for want of a wall to lean the oven on: the house of the craftsmen has one too, and its master comes next.
    let haus = an.iter().copied().find(|&x| x != Art::Muehle && welt.eingefuehrt(x))?;
    Some(Rat { text: texte::kein_anbau(a, haus), warum: wofuer(a), ..neubau(haus, false) })
}
pub fn rat(welt: &Welt) -> Rat {
    // With robbers in the street nobody talks about soup.
    if welt.alarm()
        && let Some(r) = gefahr(welt)
    {
        return r;
    }
    if let Some(r) = not_zuerst(welt) {
        return r;
    }
    let r = gefahr(welt).or_else(|| lehre::lehre(welt)).unwrap_or_else(|| abwechselnd(welt));
    // A house for which there is no room on all our land: then land comes first.
    if let Wunsch::Modus(Modus::Bau(a)) = r.tu
        && !a.anbau()
        && !hat_platz(welt, a)
    {
        let frei = welt.land.gebiete.iter().any(|g| !g.eigen);
        if a == Art::Stadtkirche
            && !frei
            && let Some(x) = im_weg(welt)
        {
            return x;
        }
        // Land one cannot pay for is no advice either: then it is about the thalers for it, or about something else.
        if let Some(preis) = landpreis(welt).filter(|p| *p > welt.taler)
            && !r.eilt
        {
            if let Some(g) = geld(welt) {
                let text =
                    heute(welt, &["Für {den} brauchen wir mehr Land, das kostet mindestens {p} Taler.", "{Der} braucht mehr Platz, neues Land kostet uns mindestens {p} Taler."]);
                let text = texte::haus(&text, a).replace("{p}", &preis.to_string());
                return Rat { text: dazu(&text, &g), warum: ("knopf", "karte".into()), ..g };
            }
            let vorher = SATT.replace(Some(kern(&r)));
            let x = naechster(welt);
            SATT.set(vorher);
            if !matches!(x.tu, Wunsch::Modus(Modus::Bau(b)) if !b.anbau() && !hat_platz(welt, b)) {
                return x;
            }
        }
        let text = if frei {
            heute(
                welt,
                &[
                    "{n}: Zum Bauen brauchen wir mehr Platz. Schaut doch auf der Karte nach, was Land kostet.",
                    "Für {den} haben wir keinen Platz mehr. Schaut doch mal auf der Karte, was neues Land kosten würde.",
                    "{Der} passt hier nirgends mehr hin. Schaut auf der Karte nach, wo wir noch Land bekommen könnten.",
                ],
            )
        } else {
            heute(
                welt,
                &[
                    "{Der} passt nirgends mehr hin, und mehr Land gibt es nicht. Eins von den alten Häusern muss weg.",
                    "Für {den} ist im ganzen Tal kein Platz mehr. Was könnten wir dafür abreißen?",
                ],
            )
        };
        let (was, tu) = if frei { (("knopf", "karte".into()), Wunsch::Blatt(Some(Blatt::Karte))) } else { (("knopf", "abriss".into()), Wunsch::Modus(Modus::Abriss)) };
        return Rat { text: texte::haus(&text, a), warum: hausbild(a), was, art: None, tu, eilt: r.eilt };
    }
    if nachts(welt) && !r.eilt { am_abend(welt, r) } else { r }
}
/// The first nights are new to everybody. Later one knows what a night is.
const NAECHTE: u32 = 5;
pub fn nachts(welt: &Welt) -> bool {
    welt.tag() < NAECHTE && !welt.arbeitszeit() && !(6. ..18.).contains(&welt.stunde())
}
/// Nobody builds in the dark, but one can choose a place, and else let the night run.
fn am_abend(welt: &Welt, r: Rat) -> Rat {
    if r.art.is_some() {
        let text = heute(welt, &["Ihr könnt den Bauplatz schon nachts wählen.", "Auch nachts könnt Ihr den Bauplatz festlegen.", "Den Bauplatz könnt Ihr auch nachts aussuchen."]);
        return Rat { text: dazu(&text, &r), ..r };
    }
    if !matches!(r.tu, Wunsch::Wahl(_) | Wunsch::Rat) {
        return r;
    }
    let text = heute(
        welt,
        &[
            "Es ist Nacht. Soll ich die Zeit bis zum Morgen schneller laufen lassen?",
            "Die Leute haben Feierabend. Wollt Ihr die Nacht schneller vergehen lassen?",
            "Bis zum Morgen kann die Zeit doppelt so schnell laufen. Soll ich das einstellen?",
        ],
    );
    Rat { text, warum: ("lage", "feierabend".into()), was: ("knopf", "tempo2".into()), art: None, tu: Wunsch::Nachttempo, eilt: false }
}
thread_local! {
    /// What he has been saying, and since which day.
    static LEIER: std::cell::RefCell<Option<(String, u32)>> = const { std::cell::RefCell::new(None) };
    /// What he has said for two days, so that the next best gets its turn.
    static SATT: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}
/// What an advice is about, whatever words he finds for it that day.
fn kern(r: &Rat) -> String {
    format!("{} {} {} {} {:?}", r.warum.0, r.warum.1, r.was.0, r.was.1, r.art)
}
fn satt(r: &Rat) -> bool {
    !r.eilt && SATT.with_borrow(|s| s.as_deref() == Some(kern(r).as_str()))
}
/// The same advice two days running, then the next best for two days: nobody listens to a barrel organ.
/// What cannot wait he repeats as long as it takes.
fn abwechselnd(welt: &Welt) -> Rat {
    SATT.set(None);
    let r = naechster(welt);
    if r.eilt {
        return r;
    }
    let (k, heute) = (kern(&r), welt.tag() as u32);
    let seit = LEIER.with_borrow(|l| l.as_ref().filter(|l| l.0 == k && l.1 <= heute).map(|l| l.1));
    match seit {
        Some(s) if heute - s < 2 => r,
        Some(s) if heute - s < 4 => {
            SATT.set(Some(k));
            let r = naechster(welt);
            SATT.set(None);
            r
        }
        _ => {
            LEIER.set(Some((k, heute)));
            r
        }
    }
}

#[cfg(test)]
mod proben {
    use super::*;
    /// A full valley: he names what the church needs gone, and once it is on its way out he says that instead.
    #[test]
    fn im_vollen_tal_nennt_er_was_weg_muss() {
        crate::platzsuche::sofort(true);
        let mut w = Welt::neu(7);
        w.rang = regeln::wunsch::Rang::Stadt;
        w.stelle_hin(Art::Marktplatz, [22., 24.], 0.);
        while let Some(&(ort, dreh)) = w.kirchenplaetze().first() {
            w.stelle_hin(Art::Acker, ort, dreh);
        }
        let im_weg_ist = |w: &Welt| match im_weg(w) {
            Some(Rat { tu: Wunsch::Wahl(Wahl::Bau(b)), text, was, .. }) => (b, text, was.1),
            _ => panic!("er weiß nichts"),
        };
        let mut gesagt = vec![];
        for _ in 0..5 {
            let (b, text, was) = im_weg_ist(&w);
            println!("{text}");
            assert!(!text.contains('{'), "{text}");
            if was != "abriss" {
                assert!(gesagt.contains(&b));
                return;
            }
            assert!(!gesagt.contains(&b), "zweimal dasselbe");
            gesagt.push(b);
            w.befehl(Befehl::Abriss(b)).unwrap();
        }
        panic!("es nimmt kein Ende: {gesagt:?}");
    }
    fn mit(saat: u64, bis: Art, haeuser: &[Art]) -> Welt {
        crate::platzsuche::sofort(true);
        let mut w = Welt::neu(saat);
        w.offen = REIHE.iter().position(|&a| a == bis).unwrap();
        w.rang = regeln::wunsch::Rang::Hofdorf;
        for (k, &a) in haeuser.iter().enumerate() {
            w.stelle_hin(a, [-60. + 15. * (k % 9) as f32, -70. + 15. * (k / 9) as f32], 0.);
        }
        w
    }
    /// Families sleep in the hall, and one of them stands at the gate about it: he says build, not that somebody is waiting.
    #[test]
    fn erst_das_dach_dann_das_tor() {
        use Art::*;
        let mut w = mit(1, Fischer, &[Forsthuette, Holzfaeller, Saege, Uferhaus, Fischer]);
        let h = w.haushalte.iter().find(|h| h.haus.is_none()).expect("alle haben ein Dach").id;
        let m = w.dorf().find(|m| m.haushalt == h).unwrap();
        let (mensch, name) = (m.id, m.name.clone());
        w.bitten.push(regeln::wunsch::Bitte {
            id: 9999,
            mensch,
            haushalt: h,
            name,
            was: Anliegen::Dach,
            stand: Stand::Offen,
            bis: w.zeit,
            lohn: 0,
            dank: false,
            trotz: 0.,
            mal: 0,
            besorgt: false,
            seit: 0.,
        });
        let r = rat(&w);
        assert_eq!(r.art, Some(Wohnhaus), "{}", r.text);
    }
    /// No room for a house: with the thalers for it he points at the map, without them he does not repeat it for weeks.
    #[test]
    fn ohne_taler_kein_land() {
        let mut w = mit(1, Art::Fischer, &[Art::Forsthuette, Art::Holzfaeller, Art::Saege, Art::Uferhaus, Art::Fischer]);
        let mut n = 0;
        while let Some((ort, dreh)) = orte(&w, Frage::Haus(Art::Wohnhaus)).and_then(|l| l.first().copied()) {
            w.stelle_hin(if n % 2 == 0 { Art::Acker } else { Art::Wohnhaus }, ort, dreh);
            n += 1;
        }
        assert!(!hat_platz(&w, Art::Wohnhaus) && naechster(&w).art == Some(Art::Wohnhaus), "nach {n} Bauten: {}", naechster(&w).text);
        let preis = landpreis(&w).unwrap();
        let karte = |w: &Welt| matches!(rat(w).tu, Wunsch::Blatt(Some(Blatt::Karte)));
        w.taler = preis;
        assert!(karte(&w), "{}", rat(&w).text);
        w.taler = preis - 1;
        assert!(!karte(&w), "{}", rat(&w).text);
        // With something to sell he says what for.
        w.bauten.iter_mut().find(|b| b.art == Art::Lager).unwrap().lager[Ware::Stamm] += 40;
        let r = rat(&w);
        println!("{}", r.text);
        assert!(matches!(r.tu, Wunsch::Tu(Befehl::Kerbe(..))) && r.text.contains(&preis.to_string()) && !r.text.contains('{'), "{}", r.text);
    }
    /// The pay is short and there is nothing to sell: a word in the morning, no lament until the evening.
    #[test]
    fn den_sold_mahnt_er_nur_morgens() {
        use Art::*;
        let mut w = mit(1, Fischer, &[Forsthuette, Holzfaeller, Saege, Uferhaus, Fischer, Wachturm]);
        let turm = w.bauten.iter().find(|b| b.art == Wachturm).unwrap().id;
        w.leute.iter_mut().filter(|m| m.tauglich()).take(2).for_each(|m| m.arbeit = Some(turm));
        w.rang = regeln::wunsch::Rang::Marktflecken;
        w.taler = 0;
        w.zeit = 17. * regeln::TAG as f64;
        while w.tag() < 40 && !(w.zahlt_sold() && w.zahltag_in() == 2 && (8. ..9.).contains(&w.stunde())) {
            w.schritt();
            w.taler = 0;
        }
        // Everything is up for sale already: he can propose nothing more.
        w.kerben.iter_mut().for_each(|k| *k = Some(10));
        assert!(w.sold_fehlt() > 0 && geld(&w).is_none());
        let mahnt = |w: &Welt| sold(w).is_some();
        assert!(mahnt(&w));
        // Only the clock moves: whoever really waits until noon has earned something by then.
        w.zeit += regeln::TAG as f64 / 6.;
        assert!(w.stunde() > 11. && w.sold_fehlt() > 0);
        assert!(!mahnt(&w));
    }
    /// A winter morning, cabbage for six days, not a log anywhere, and twelve thalers.
    fn kalter_morgen() -> Welt {
        crate::platzsuche::sofort(true);
        let mut w = Welt::neu(1);
        w.ohne_vorfaelle = true;
        w.zeit = (12. + 9. / 24.) * regeln::TAG as f64;
        w.taler = 12;
        w.leute.iter_mut().for_each(|m| (m.plan, m.traegt) = (Default::default(), None));
        for x in Ware::ESSEN.into_iter().chain([Ware::Brennholz, Ware::Kohle]) {
            w.bauten.iter_mut().for_each(|b| b.lager[x] = 0);
            w.dinge.retain(|d| d.ware != x);
        }
        while w.essen_reicht() < 6. {
            w.bauten[0].lager[Ware::Kohl] += 1;
        }
        w
    }
    /// Cold and fed: the purse goes for wood, as much as it bears, and not for more cabbage.
    #[test]
    fn am_kalten_ofen_kauft_er_keinen_kohl() {
        let mut w = kalter_morgen();
        w.haushalte.iter_mut().for_each(|h| (h.kalt, h.glut) = (1., 0.));
        for krank in [false, true] {
            w.leute.iter_mut().for_each(|m| m.krank = krank);
            let r = rat(&w);
            let Wunsch::Tu(Befehl::Bestelle(x, n)) = r.tu else { panic!("{}", r.text) };
            println!("{} ({n})", r.text);
            assert_eq!(x, Ware::Brennholz, "{}", r.text);
            assert!(n > 0 && n as i32 * w.bestellpreis(x) <= w.taler, "{n} für {}", w.taler);
        }
    }
    /// Everybody lies in bed and the dealer comes after the funeral: he does not sell that as help, he has sent to the monastery.
    #[test]
    fn was_zu_spaet_kommt_raet_er_nicht() {
        let mut w = kalter_morgen();
        while w.bringt_wann(Ware::Brennholz).unwrap().0 < w.tag() + 2 {
            w.zeit += regeln::TAG as f64;
        }
        w.haushalte.iter_mut().for_each(|h| (h.kalt, h.glut) = (4.5, 0.));
        w.leute.iter_mut().for_each(|m| m.krank = true);
        let r = rat(&w);
        println!("{}", r.text);
        assert!(w.brueder_kommen().is_some() && r.text.contains("Kloster") && !matches!(r.tu, Wunsch::Tu(Befehl::Bestelle(..))), "{}", r.text);
    }
    /// Spears for the whole tower are on order: he does not ask for the same ones again, not even while somebody carries them to the tower.
    #[test]
    fn bestellte_spiesse_bestellt_er_nicht_noch_einmal() {
        use Art::*;
        let mut w = mit(1, Fischer, &[Forsthuette, Holzfaeller, Saege, Uferhaus, Fischer, Wachturm]);
        w.taler = 300;
        let turm = w.bauten.iter().find(|b| b.art == Wachturm).unwrap().id;
        w.leute.iter_mut().filter(|m| m.tauglich()).take(3).for_each(|m| m.arbeit = Some(turm));
        let spiess = |w: &Welt| abhilfe(w, Ware::Waffen, w.spiesse_fehlen(), 1).is_some();
        assert!(w.spiesse_fehlen() >= 3 && spiess(&w));
        let n = w.spiesse_fehlen();
        w.befehl(Befehl::Bestelle(Ware::Waffen, n)).unwrap();
        assert!(w.spiesse_fehlen() == 0 && !spiess(&w));
        w.bestellt[Ware::Waffen as usize] = 0;
        w.leute[0].traegt = Some((Ware::Waffen, n));
        assert!(w.spiesse_fehlen() == 0 && !spiess(&w));
    }
    /// Where the master has died today nobody can be sent, and nobody is asked for.
    #[test]
    fn am_kalten_herd_sucht_er_keinen() {
        use Art::*;
        let mut w = mit(1, Fischer, &[Forsthuette, Holzfaeller, Saege, Uferhaus, Fischer]);
        let haus = w.bauten.iter().find(|b| b.art == Holzfaeller).unwrap().id;
        w.leute.iter_mut().for_each(|m| m.arbeit = None);
        w.leute.iter_mut().filter(|m| m.tauglich()).zip(w.bauten.iter().filter(|b| b.id != haus && b.art.plan().haende > 0)).for_each(|(m, b)| m.arbeit = Some(b.id));
        assert_eq!(leere_stelle(&w).map(|b| b.id), Some(haus));
        w.bau_mut(haus).unwrap().kalt_bis = w.tag() + 1;
        assert!(leere_stelle(&w).is_none());
        w.bau_mut(haus).unwrap().kalt_bis = 0;
        let burg = w.bauten[0].id;
        w.leute.iter_mut().filter(|m| m.arbeit.is_none()).for_each(|m| m.arbeit = Some(burg));
        assert!(leere_stelle(&w).is_none(), "keiner mehr frei");
    }
    /// A full chest, no stone, and the main street is what the rank waits for: he speaks of the stone, not of a well house.
    #[test]
    fn erst_was_den_rang_aufhaelt() {
        use Art::*;
        crate::platzsuche::sofort(true);
        let mut w = Welt::neu(3);
        w.zeit = 34.4 * regeln::TAG as f64;
        (w.rang, w.offen, w.taler) = (regeln::wunsch::Rang::Dorf, regeln::wunsch::Rang::Dorf.reicht() - 1, 800);
        for (k, a) in REIHE.into_iter().filter(|a| !a.reihe() && !a.wehr() && *a != Burg && *a != Steinbruch && *a != Acker).enumerate() {
            w.stelle_hin(a, [-60. + 15. * (k % 9) as f32, -90. + 15. * (k / 9) as f32], 0.);
        }
        for b in &mut w.bauten {
            for x in [Ware::Kohl, Ware::Brennholz, Ware::Stamm, Ware::Bretter] {
                b.lager[x] = if b.art == Lager || b.art == Burg { 60 } else { 0 };
            }
            b.lager[Ware::Stein] = 0;
        }
        let b = hindernis(&w).unwrap();
        assert_eq!(b.was, "strasse", "{:?}", w.bedingungen().iter().map(|b| (b.was, b.ist, b.soll)).collect::<Vec<_>>());
        let r = haelt_auf(&w).expect("er weiß nicht, woher der Stein kommt");
        println!("{} {:?}", r.text, r.was);
        assert_eq!(r.warum.0, "rang");
        assert!(r.text.contains("Stein"), "{}", r.text);
        // With stone in the store he speaks of the road itself.
        w.bauten[0].lager[Ware::Stein] = 60;
        assert!(matches!(haelt_auf(&w).unwrap().tu, Wunsch::Hauptstrasse));
        // Nobody brings any in time, nothing breaks any: then the neighbours send a wagon, if the chest can bear it.
        w.bauten[0].lager[Ware::Stein] = 0;
        let r = fuhre(&w, Ware::Stein).unwrap();
        assert!(matches!(r.tu, Wunsch::Tu(Befehl::Fuhre(Ware::Stein))));
        w.taler = w.fuhrpreis(Ware::Stein).unwrap();
        assert!(fuhre(&w, Ware::Stein).is_none(), "nicht mit dem letzten Taler");
    }
    /// With a full chest he does not wait for the first of the big things before he speaks of the next.
    #[test]
    fn volle_truhe_zweites_vorhaben() {
        let mut w = mit(3, Art::Fischer, &[Art::Marktplatz]);
        w.rang = regeln::wunsch::Rang::Dorf;
        w.taler = 800;
        let (ort, dreh) = w.vorhabenplaetze(Art::Brunnenhaus)[0];
        w.befehl(Befehl::Bau { art: Art::Brunnenhaus, ort, dreh }).unwrap();
        assert_eq!(vorhaben(&w).and_then(|r| r.art), Some(Art::Glockenturm));
        w.taler = regeln::vorhaben::VOLLE_TRUHE - 1;
        assert!(vorhaben(&w).is_none());
    }
    /// Thalers for one of the big things lie in the chest: then he says so, and not a thaler earlier.
    #[test]
    fn fuer_die_taler_weiss_er_was() {
        let mut w = Welt::neu(3);
        w.rang = regeln::wunsch::Rang::Dorf;
        w.taler = Art::Brunnenhaus.taler() - 1;
        assert!(vorhaben(&w).is_none());
        w.taler += 1;
        assert_eq!(vorhaben(&w).and_then(|r| r.art), Some(Art::Brunnenhaus));
        let (ort, dreh) = w.vorhabenplaetze(Art::Brunnenhaus)[0];
        w.befehl(Befehl::Bau { art: Art::Brunnenhaus, ort, dreh }).unwrap();
        w.taler = regeln::vorhaben::VOLLE_TRUHE - 1;
        assert!(vorhaben(&w).is_none(), "eins nach dem anderen");
    }
    /// The first nights: a place can be chosen, or the clock pushed. What cannot wait still comes first, and by day nobody speaks of it.
    #[test]
    fn die_erste_nacht_hat_etwas_zu_tun() {
        crate::platzsuche::sofort(true);
        let mut w = Welt::neu(3);
        let tag = rat(&w);
        assert!(tag.art.is_some() && !nachts(&w));
        w.zeit = 21. / 24. * regeln::TAG as f64;
        let abend = rat(&w);
        assert_eq!(abend.art, tag.art, "das Nächste bleibt das Nächste");
        assert_ne!(abend.text, tag.text);
        // One sentence, or the half that matters is cut off.
        assert!(abend.text.contains("Bauplatz") && abend.text.contains("nachts"), "{}", abend.text);
        assert!(!abend.text.contains("Guten Morgen"), "{}", abend.text);
        let a = tag.art.unwrap();
        if a == Art::Forsthuette {
            assert!(tag.text.contains("Wendelin"), "{}", tag.text);
            assert!(abend.text.contains(a.name()), "{}", abend.text);
        }
        let (ort, dreh) = crate::platzsuche::leuchtet(&w, a).unwrap().0[0];
        w.befehl(Befehl::Bau { art: a, ort, dreh }).expect("nachts lässt sich nichts hinstellen");
        assert!(matches!(rat(&w).tu, Wunsch::Nachttempo), "{}", rat(&w).text);
    }
    /// The first money decision is the player's: never more than the purse holds, whatever the steward would like.
    #[test]
    fn der_vorschlag_bleibt_im_beutel() {
        let mut w = Welt::neu(3);
        for taler in [0, 1, 20, 500] {
            w.taler = taler;
            let n = crate::tafel::bogen::reicht(&w, Ware::Kohl, 12);
            assert!(n <= 12 && n as i32 * w.bestellpreis(Ware::Kohl) <= taler, "{n} für {taler}");
        }
        assert_eq!(crate::tafel::bogen::reicht(&w, Ware::Kohl, 12), 12);
    }
    /// The row opens with what he asks for in the hand, and with nothing asked for it is what was built last.
    #[test]
    fn die_hand_nimmt_was_der_vogt_raet() {
        crate::platzsuche::sofort(true);
        let mut w = Welt::neu(3);
        w.zeit = 10. / 24. * regeln::TAG as f64;
        let a = rat(&w).art.unwrap();
        let hat = |w: &Welt, a: Art| {
            (0..crate::tafel::GRUPPEN.len())
                .filter(|&g| crate::tafel::GRUPPEN[g].contains(&a))
                .any(|g| matches!(crate::tafel::vorwahl(w, g), Some(Modus::Bau(x) | Modus::Reihe(x)) if x == a))
        };
        assert!(hat(&w, a), "{}", a.name());
        w.offen = regeln::wunsch::REIHE.len() - 1;
        let gelassen = |w: &Welt| rat(w).art.is_none_or(|r| r != Art::Lager && r != Art::Wohnhaus);
        let (ort, dreh) = crate::platzsuche::leuchtet(&w, Art::Lager).unwrap().0[0];
        w.befehl(Befehl::Bau { art: Art::Lager, ort, dreh }).unwrap();
        assert!(!gelassen(&w) || hat(&w, Art::Lager));
    }
    /// What he asks for in the first days stands under the same name on the button.
    #[test]
    fn was_der_vogt_will_heisst_wie_der_knopf() {
        for a in [Art::Forsthuette, Art::Holzfaeller, Art::Saege, Art::Uferhaus, Art::Fischer, Art::Berghuette, Art::Steinbruch, Art::Acker, Art::Muehle] {
            assert!(texte::vogt(a).contains(a.name()), "{}: {}", a.name(), texte::vogt(a));
        }
    }
    /// Two logs in the store are not three, whatever he would like to say.
    #[test]
    fn zu_wenig_im_lager_heisst_nicht_vorrat() {
        let mut w = Welt::neu(3);
        w.zeit = 10. / 24. * regeln::TAG as f64;
        w.offen = regeln::wunsch::REIHE.len() - 1;
        crate::platzsuche::sofort(true);
        let (ort, dreh) = crate::platzsuche::leuchtet(&w, Art::Wohnhaus).unwrap().0[0];
        w.befehl(Befehl::Bau { art: Art::Wohnhaus, ort, dreh }).unwrap();
        let b = w.bauten.last().unwrap();
        let (x, k) = b.posten().iter().map(|&(x, _)| (x, b.fehlt(x))).find(|x| x.1 > 1).unwrap();
        for b in &mut w.bauten {
            b.lager[x] = 0;
        }
        w.bauten[0].lager[x] = k - 1;
        let t = texte::baustelle(&w, Some(Art::Wohnhaus)).unwrap();
        assert!(t.contains(&(k - 1).to_string()) && t.contains("nur") && !t.contains("reicht dafür"), "{t}");
        w.bauten[0].lager[x] = k;
        let t = texte::baustelle(&w, Some(Art::Wohnhaus)).unwrap();
        assert!(!t.contains("nur") && t.contains("noch"), "{t}");
        assert_eq!(w.kommt(w.bauten.last().unwrap().id, x), 0);
        assert!(t.contains(&texte::stueck(k as u32, x)) && !t.contains("unterwegs"), "{t}");
        w.bauten.last_mut().unwrap().lager[x] = k - 1;
        let t = texte::baustelle(&w, Some(Art::Wohnhaus)).unwrap();
        assert!(t.contains(&texte::stueck(1, x)) && !t.contains("fehlen 1"), "{t}");
    }
    /// In this valley wood grows right up to the rock. A place for the hut is shown all the same, and a quarry fits beside it.
    #[test]
    fn auch_im_dichten_wald_kommt_man_an_den_fels() {
        let mut w = Welt::neu(61);
        w.offen = regeln::wunsch::REIHE.iter().position(|a| *a == Art::Steinbruch).unwrap();
        // Young trees all over the valley, one every five metres.
        let baum = w.land.baeume[0].clone();
        w.land.baeume.extend((0..1600).map(|k| regeln::Baum { ort: [5. * (k % 40) as f32 - 100., 5. * (k / 40) as f32 - 100.], ..baum.clone() }));
        let gut = crate::empfohlen(&w, Art::Berghuette);
        let &(ort, dreh) = gut.first().expect("kein Platz am Fels");
        w.stelle_hin(Art::Berghuette, ort, dreh);
        assert!(!w.anbauplaetze(Art::Steinbruch).is_empty());
    }
    /// A village without a square has built all it can: before the thalers grow mouldy there is a fair.
    #[test]
    fn wer_alles_hat_der_feiert() {
        let mut w = Welt::neu(3);
        w.rang = regeln::wunsch::Rang::Dorf;
        w.stelle_hin(Art::Brunnenhaus, [22., 24.], 0.);
        w.stelle_hin(Art::Glockenturm, [-22., 24.], 0.);
        w.taler = 2 * w.vorhaben_preis(regeln::vorhaben::Vorhaben::Kirchweih) - 1;
        assert!(vorhaben(&w).is_none(), "ein Notgroschen bleibt");
        w.taler += 1;
        let r = vorhaben(&w).expect("wohin mit dem Geld?");
        assert!(matches!(r.tu, Wunsch::Tu(Befehl::Kirchweih)));
        w.befehl(Befehl::Kirchweih).unwrap();
        w.taler = 900;
        assert!(vorhaben(&w).is_none(), "nicht jede Woche");
    }
    /// An oven that finds no wall at the mill stands further off, and when the mill has its three it belongs to the house of the craftsmen. Nobody builds a second mill for it.
    #[test]
    fn fuer_den_ofen_keine_zweite_muehle() {
        use Art::*;
        let mut w = mit(2, Muehle, &[]);
        let gut = orte(&w, Frage::Gut(Muehle)).unwrap();
        assert!(!gut.is_empty(), "kein Platz für eine Mühle");
        for &(ort, dreh) in gut.iter() {
            assert!(w.traegt_alle(Muehle, ort, dreh, &[Backstube]), "an der Mühle bei {ort:?} ist kein Platz für den Ofen");
        }
        w.stelle_hin(Muehle, gut[0].0, gut[0].1);
        w.offen += 1;
        let muehle = w.bauten.last().unwrap().id;
        while let Some(&(ort, dreh)) = w.anbauplaetze(Backstube).first() {
            w.stelle_hin(Schmiede, ort, dreh);
        }
        // Beside it there is no wall left: then the oven stands a bit further off.
        assert_eq!(schritt(&w, Backstube).unwrap().art, Some(Backstube));
        assert!(orte(&w, Frage::An(Backstube)).unwrap().iter().all(|h| w.pruefe(Backstube, h.0, h.1) == Ok(Some(muehle))));
        // With three of them the mill has enough.
        for _ in 0..3 {
            let (ort, dreh) = orte(&w, Frage::An(Backstube)).unwrap()[0];
            let id = w.stelle_hin(Schmiede, ort, dreh);
            w.bauten.iter_mut().find(|b| b.id == id).unwrap().an = Some(muehle);
        }
        assert!(schritt(&w, Backstube).is_none(), "{}", schritt(&w, Backstube).unwrap().text);
        w.offen += 1;
        assert_eq!(schritt(&w, Backstube).unwrap().art, Some(Handwerkerhaus));
        let gut = orte(&w, Frage::Gut(Handwerkerhaus)).unwrap();
        assert!(!gut.is_empty() && gut.iter().all(|&(ort, dreh)| w.traegt_alle(Handwerkerhaus, ort, dreh, &[Backstube])), "dort passt der Ofen wieder nicht: {gut:?}");
    }
    /// Where the first farm is shown two fields find room, one after the other, in every kind of valley.
    #[test]
    fn am_ersten_hof_ist_platz_fuer_zwei_aecker() {
        use Art::*;
        for saat in (1..=3).chain(1000..1005) {
            let w = mit(saat, Bauernhof, &[]);
            let ab = std::time::Instant::now();
            let gut = orte(&w, Frage::Gut(Bauernhof)).unwrap();
            println!("Saat {saat}: {gut:?} in {:?}", ab.elapsed());
            assert!(!gut.is_empty(), "Saat {saat}: kein Platz für den ersten Hof");
            for &(ort, dreh) in gut.iter() {
                let mut w = w.clone();
                w.offen += 1;
                w.stelle_hin(Bauernhof, ort, dreh);
                for n in 1..=2 {
                    let f = crate::felder(&w).first().copied().unwrap_or_else(|| panic!("Saat {saat}: am Hof bei {ort:?} passt der {n}. Acker nicht"));
                    w.stelle_hin(Acker, f.0, f.1);
                }
            }
        }
    }
    /// Two days the same advice, then two days the next best, then the first again.
    #[test]
    fn nach_zwei_tagen_sagt_er_was_anderes() {
        crate::platzsuche::sofort(true);
        for saat in 1..=4 {
            let mut w = Welt::neu(saat);
            let erst = rat(&w);
            assert!(!erst.eilt, "Saat {saat}: {}", erst.text);
            let mut kerne = vec![];
            for _ in 0..5 {
                kerne.push(kern(&rat(&w)));
                w.zeit += regeln::TAG as f64;
            }
            println!("Saat {saat}: {kerne:?}");
            assert_eq!(kerne[0], kerne[1], "Saat {saat}");
            assert!(kerne[2] != kerne[0] && kerne[3] != kerne[0], "Saat {saat}: {kerne:?}");
            assert_eq!(kerne[4], kerne[0], "Saat {saat}");
        }
    }
}
