//! What makes sense next, and why: one picture for the reason, one for the deed, one click to do it.
use crate::platzsuche::{Frage, orte};
use crate::tafel::{Blatt, Modus, Wahl, Wunsch, schluessel};
use crate::texte;
use regeln::bauen::{Bau, Betrieb, Lage, Weise};
use regeln::wunsch::{Anliegen, REIHE, Stand};
use regeln::{Art, Befehl, Ware, Welt};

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
/// Whether a house needs this good at its bench, and whether it makes it.
pub fn kette(b: &regeln::bauen::Bau, w: Ware) -> (bool, bool) {
    use Ware::*;
    if let Some((_, ein, aus)) = b.rezept() {
        let da = |l: &[(Ware, u16)]| l.iter().any(|x| x.0 == w);
        return (da(ein), da(aus));
    }
    match b.art.weise() {
        Weise::Ausschank => (w == Bier, false),
        Weise::Wache => (w == Waffen, false),
        _ => (false, b.macht(w)),
    }
}
/// Not the same joke every day.
fn heute(welt: &Welt, worte: &[&str]) -> String {
    texte::fassung(welt.tag() as u64, &regeln::natur::passende(worte, welt.zeit)).to_string()
}
/// Somebody waits at the gate, and he has seen it all before.
fn bittsteller(b: &regeln::wunsch::Bitte) -> String {
    use regeln::wunsch::Anliegen::*;
    let was = match b.was {
        Dach => "das Haus",
        Holz => "das Brennholz",
        Essen | Speise(_) => "das Essen",
        Bier => "das Bier",
        Tuch => "der Rock",
        Werkzeug => "das Werkzeug",
        Wache => "die Wache",
        Weg => "der Weg vor der Tür",
        Fest => "das Tanzen",
    };
    let worte: &[&str] = if b.mal > 0 {
        &[
            "{n} schon wieder, Herrschaft. Es ist {was}. Ich hab die alte Bitte bloß neu gefaltet.",
            "{n} ist wieder da. Die Stelle am Tor ist schon ganz blank gestanden.",
            "Ratet, wer am Tor steht. Und worum es geht. Richtig. Beides.",
            "{n} ist da. Ich wette, es ist {was}.",
            "{n} hat sich am Tor eingerichtet. Diesmal ist es {was}. Letztes Mal auch.",
        ]
    } else {
        &[
            "{n} steht am Tor und tritt von einem Bein aufs andere. Entweder eine Bitte oder die Blase.",
            "{n} wartet am Tor und hat sich extra gekämmt. Das wird teuer.",
            "{n} will was. Ich sag, Ihr seid beschäftigt. Jetzt will {n} auch noch einen Stuhl.",
            "{n} übt am Tor einen Satz. Er fängt mit „Nur eine Kleinigkeit“ an.",
            "Am Tor steht {n} und lächelt. So lächelt nur, wer was braucht.",
            "{n} wollte zu mir. Ich bin nicht zuständig. Das ist mein Amt.",
            "{n} hat eine Bitte. Nur eine! Ich hab vorsichtshalber Papier für vier geholt.",
            "{n} klopft kaum. {n} räuspert sich. Seit einer Stunde. Erlöst uns.",
            "Da wartet {n}. Sagt Ja oder Nein, aber rasch. Meine Suppe wird kalt.",
            "{n} fragt, ob Ihr da seid. Ich sag Nein. Ihr winkt aus dem Fenster.",
            "Vor der Burg steht {n} und macht große Augen. Die kosten immer was.",
            "{n} steht am Tor und zählt die Steine. Bei jedem zehnten seufzt es bis hier.",
        ]
    };
    texte::fassung(b.id as u64, worte).replace("{n}", &b.name).replace("{was}", was)
}
/// Reason and remedy in one bubble. Two punch lines are one too many: a long one loses the weaker.
fn dazu(grund: &str, r: &Rat) -> String {
    let grund = grund.trim();
    // Only a stop before a space ends a sentence: "Bau noch einen!" stays whole, a dot in a name does not split.
    let satz = |t: &str| t.char_indices().find(|&(i, c)| matches!(c, '.' | '!' | '?') && t[i + 1..].starts_with(' ')).map_or(t.len(), |(i, _)| i + 1);
    let ganz = format!("{grund} {}", r.text);
    if ganz.chars().count() <= 125 {
        return ganz;
    }
    if matches!(r.tu, Wunsch::Tu(Befehl::Bestelle(..)) | Wunsch::Blatt(Some(Blatt::Markt))) {
        return format!("{} {}", &grund[..satz(grund)], &r.text[..satz(&r.text)]);
    }
    format!("{} {}", &grund[..satz(grund)], r.text)
}
/// Who makes a good, if we could build it.
fn macher(w: Ware) -> Option<Art> {
    use Ware::*;
    Some(match w {
        Stamm | Brennholz => Art::Holzfaeller,
        Bretter => Art::Saege,
        Stein => Art::Steinbruch,
        Korn => Art::Acker,
        Mehl => Art::Muehle,
        Brot => Art::Backstube,
        Fisch => Art::Fischer,
        Salzfisch => Art::Salzerei,
        Bier => Art::Braukeller,
        Wolle => Art::Weide,
        Eisen | Kohle => Art::Stollen,
        Werkzeug | Waffen => Art::Schmiede,
        Kohl | Salz | Tuch | Wein | Glas => return None,
    })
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
/// The main street, once there is a market to lead to and stone to spare: gravel first, paving when we can afford it.
fn hauptstrasse(welt: &Welt, sowieso: bool) -> Option<Rat> {
    let da = |x: Art| welt.bauten.iter().any(|b| b.art == x && b.fertig());
    if !welt.eingefuehrt(Art::Weg) || !da(Art::Marktplatz) || welt.bauten.iter().any(|b| b.art == Art::Weg) {
        return None;
    }
    let fest = welt.hauptstrasse_fest();
    let v = welt.vorschlag(welt.hauptstrasse(), welt.beste_decke());
    let stein = welt.bestand(Ware::Stein) as u16;
    let (reicht, text) = if fest < 0.9 {
        (
            stein >= v.kosten[Ware::Stein].min(12),
            heute(
                welt,
                &[
                    "Der Wagen hat ein Rad im Loch gelassen. Baut uns eine Straße, Herrschaft!",
                    "Vom Burgtor über den Markt bis zum Lager brauchen wir eine Straße, Herrschaft. Ich will ein Pferd.",
                    "Ich bin vom Tor zum Markt gelaufen. Mein linker Schuh kommt morgen nach. Baut uns eine Hauptstraße!",
                ],
            ),
        )
    } else {
        (stein >= v.kosten[Ware::Stein] + 12, "Der Kies knirscht so gewöhnlich. Graf Kuno hat Pflaster, aber krummes. Wir könnten gerades!".to_string())
    };
    (v.laenge > 12. && (reicht || sowieso)).then(|| Rat {
        text,
        warum: ("grund", "matsch".into()),
        was: ("bau", "hauptstrasse".into()),
        art: None,
        tu: Wunsch::Hauptstrasse,
        eilt: false,
    })
}
/// What keeps us from the next rank: the first thing on the list, unless one that wants doing lags further behind. People come by themselves, roads do not.
fn hindernis(welt: &Welt) -> Option<regeln::wunsch::Bedingung> {
    let mut v: Vec<_> = welt.bedingungen().into_iter().filter(|b| b.ist < b.soll).collect();
    let teil = |b: &regeln::wunsch::Bedingung| b.ist / b.soll;
    let erste = v.first().map(teil)?;
    let i = v.iter().position(|b| matches!(b.was, "strasse" | "ring" | "vorhaben") && teil(b) < erste).unwrap_or(0);
    Some(v.swap_remove(i))
}
/// The road to the next rank wants stone, and there is none: that comes before everything one could buy instead.
fn haelt_auf(welt: &Welt) -> Option<Rat> {
    let rang = welt.naechster_rang()?;
    hindernis(welt).filter(|b| b.was == "strasse")?;
    let mut r = hauptstrasse(welt, true)?;
    r.warum = ("rang", schluessel(rang.name()));
    let v = welt.vorschlag(welt.hauptstrasse(), welt.beste_decke());
    let fehlt = v.kosten[Ware::Stein].min(12).saturating_sub(welt.bestand(Ware::Stein) as u16);
    if fehlt == 0 {
        return Some(r);
    }
    let grund = format!("Bis „{}“ fehlt nur die Straße, und der Straße fehlt Stein.", rang.name());
    let nah = welt.bringt_wann(Ware::Stein).is_some_and(|(t, _)| t <= welt.tag() + regeln::nachbarfuhre::TAGE);
    let her = abhilfe(welt, Ware::Stein, fehlt, 2);
    let kauft = her.as_ref().is_some_and(|r| matches!(r.tu, Wunsch::Tu(Befehl::Bestelle(..))));
    if her.is_none() || kauft && !nah {
        if let Some(f) = fuhre(welt, Ware::Stein) {
            return Some(Rat { text: dazu(&grund, &f), warum: r.warum, ..f });
        }
    }
    her.map(|h| Rat { text: dazu(&grund, &h), warum: r.warum, ..h })
}
/// A whole wagon from the neighbours, when the chest can bear it.
fn fuhre(welt: &Welt, w: Ware) -> Option<Rat> {
    let preis = welt.fuhrpreis(w).filter(|p| welt.fuhre_geht() && uebrig(welt) >= p + p / 2)?;
    let text = heute(
        welt,
        &["Der Nachbar hat einen ganzen Wagen {w} übrig. Für {n} Taler ist er übermorgen da.", "Für {n} Taler schickt der Nachbar einen Wagen {w}. Er lacht. Lasst ihn lachen."],
    )
    .replace("{w}", w.name())
    .replace("{n}", &preis.to_string());
    Some(Rat { text, warum: warenbild(w), was: ("knopf", "karre".into()), art: None, tu: Wunsch::Tu(Befehl::Fuhre(w)), eilt: false })
}
/// Takes a house into the hand.
pub fn baue(a: Art) -> Wunsch {
    Wunsch::Modus(crate::tafel::werkzeug(a))
}
pub fn neubau(a: Art, eilt: bool) -> Rat {
    Rat { text: texte::vogt(a).into(), warum: wofuer(a), was: hausbild(a), art: Some(a), tu: baue(a), eilt }
}
pub fn huette_bei(welt: &Welt, ader: regeln::Ort) -> bool {
    welt.bauten.iter().any(|b| b.art == Art::Berghuette && b.fertig() && regeln::abstand(b.ort, ader) < 40.)
}
/// The mine is worked out: on to the next vein we know of on our land.
fn neue_ader(welt: &Welt, w: Ware) -> Option<Rat> {
    let stollen = || welt.bauten.iter().filter(|b| b.art == Art::Stollen && !b.abriss);
    let leer = stollen().find(|b| welt.lage(b.id) == Lage::Leer)?;
    if stollen().any(|b| !b.fertig() || b.schatz == Some(w) && welt.lage(b.id) != Lage::Leer) || leer.schatz.is_some_and(|s| s != w) && stollen().any(|b| b.schatz == Some(w)) {
        return None;
    }
    let (i, a) = welt
        .adern
        .iter()
        .enumerate()
        .filter(|(_, a)| a.menge > 0 && a.was == w && welt.land.gebiete[welt.land.gebiet(a.ort)].eigen)
        .min_by(|a, b| regeln::abstand(a.1.ort, leer.ort).total_cmp(&regeln::abstand(b.1.ort, leer.ort)))?;
    let text = heute(
        welt,
        &[
            "Der Stollen ist leer. Ich hab hineingerufen, das Echo klang enttäuscht. Da drüben liegt noch eine Ader!",
            "Unten im Stollen ist nur noch Loch. Davon haben wir genug. Ich zeig Euch die nächste Ader!",
        ],
    );
    // A hut has to stand near it first.
    let art = if huette_bei(welt, a.ort) { Art::Stollen } else { Art::Berghuette };
    Some(Rat { text, warum: warenbild(w), was: hausbild(art), art: None, tu: Wunsch::Wahl(Wahl::Ader(i)), eilt: false })
}
/// The first step out of a shortage: hands, a halted bench, a missing workshop, or the dealer.
/// Nothing if help is on its way already.
pub fn abhilfe(welt: &Welt, w: Ware, menge: u16, tief: u8) -> Option<Rat> {
    let da = |l: Lage| welt.bauten.iter().find(|b| b.fertig() && kette(b, w).1 && std::mem::discriminant(&welt.lage(b.id)) == std::mem::discriminant(&l));
    let rat = |text: String, was: Zeichen, tu: Wunsch| Some(Rat { text, warum: warenbild(w), was, art: None, tu, eilt: false });
    if let Some(b) = da(Lage::KeineHand) {
        let t = texte::haus(
            &heute(
                welt,
                &[
                    "{n}? Da fehlt uns jemand, Herrschaft. Klickt auf den leeren Platz.",
                    "{Bei} sitzt ein Huhn auf der Werkbank. Setzt lieber einen Menschen hin.",
                    "{Bei} brennt Licht, keiner ist da. Zu teuer! Schickt jemanden hinein.",
                ],
            ),
            b.art,
        );
        return rat(t, ("lage", "keinehand".into()), Wunsch::Wahl(Wahl::Bau(b.id)));
    }
    if let Some(b) = da(Lage::Steht) {
        let t = texte::haus(
            &heute(
                welt,
                &[
                    "{Der} steht still. Ich sag ja nichts, aber das wart Ihr.",
                    "{Der} macht auf Euren Befehl Pause. Geht es bald weiter?",
                    "{Bei} drehen sie Däumchen. Hin und her. Lasst sie arbeiten.",
                ],
            ),
            b.art,
        );
        return rat(t, ("lage", "arbeitet".into()), Wunsch::Tu(Befehl::Betrieb(b.id, Betrieb::Bedarf)));
    }
    if let Some(r) = neue_ader(welt, w) {
        return Some(r);
    }
    let schafft = da(Lage::Arbeitet).or(da(Lage::Feierabend)).is_some();
    if welt.bestellt[w as usize] > 0 || schafft {
        return None;
    }
    // A bench that waits: look for what it waits for.
    let wartet = welt.bauten.iter().filter(|b| b.fertig() && kette(b, w).1).find_map(|b| if let Lage::Fehlt(x) = welt.lage(b.id) { Some(x) } else { None });
    if let Some(r) = wartet.filter(|&x| tief > 0 && x != w && w != Ware::Waffen).and_then(|x| abhilfe(welt, x, 4, tief - 1)) {
        return Some(r);
    }
    // Goods for the guard cannot wait until a smithy stands.
    if let Some(r) = macher(w).filter(|_| w != Ware::Waffen).and_then(|a| schritt(welt, a)) {
        return Some(Rat { warum: warenbild(w), ..r });
    }
    // Nobody orders what lies on the stall over there.
    if let Some(h) = welt.am_stand(w) {
        return rat(texte::am_stand(w, h.gast, welt.tag()), ("gesicht", texte::gastbild(h.gast).into()), Wunsch::Blatt(Some(Blatt::Markt)));
    }
    let (tag, gast) = welt.bringt_wann(w).filter(|_| menge > 0)?;
    Some(Rat {
        text: texte::bestelle(w, gast, tag - welt.tag().min(tag)),
        warum: warenbild(w),
        was: ("gesicht", texte::gastbild(gast).into()),
        art: None,
        tu: Wunsch::Tu(Befehl::Bestelle(w, menge)),
        eilt: false,
    })
}
/// Spears missing in all towers together, and the empty places and the sites counted in:
/// the dealer only comes every few days.
pub fn spiesse(welt: &Welt) -> u16 {
    let tuerme = welt.bauten.iter().filter(|b| b.art == Art::Wachturm && !b.abriss);
    let soll: u16 = tuerme.map(|b| (b.art.plan().haende as u16).saturating_sub(b.lager[Ware::Waffen])).sum();
    soll.saturating_sub(welt.bauten.iter().filter(|b| b.art != Art::Wachturm).map(|b| b.lager[Ware::Waffen]).sum())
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
        heute(
            welt,
            &[
                "Da wird schon Platz gemacht für die Kirche. Lotrecht misst jedes Loch nach.",
                "{Der} kommt weg, dann passt die Kirche hin. Ich hab beim Tragen geholfen, mit den Augen.",
            ],
        )
    } else {
        heute(
            welt,
            &[
                "Die Kirche passt nur hin, wenn {der} wegkommt. Ich hab mich schon verabschiedet.",
                "Lotrecht hat gemessen: {Der} steht genau da, wo die Kirche hinsoll. Er sagt, die Kirche rückt nicht.",
            ],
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
/// Coins come from the dealers: what one of the next guests takes and we can spare or make.
/// Nothing if something is for sale already.
fn geld(welt: &Welt) -> Option<Rat> {
    let macht = |w: Ware| welt.bauten.iter().any(|b| b.fertig() && kette(b, w).1);
    // The first notch may stand on what the benches will bring, the next ones need something to spare.
    let erste = welt.kerben.iter().all(|k| k.is_none());
    let knapp = Ware::ESSEN.iter().map(|&w| welt.bestand(w)).sum::<u32>() < 5 * welt.haushalte.len() as u32;
    let rest = |w: Ware| welt.bestand(w) as i32 - 10;
    // Enough lies ready for them already.
    if Ware::ALLE.iter().map(|&w| welt.kerben[w as usize].filter(|_| welt.uebersaettigt(w) == 0).map_or(0, |k| (welt.bestand(w) as i32 - k as i32).max(0) * w.wert())).sum::<i32>()
        > 40
    {
        return None;
    }
    let zahlt = |w: Ware| {
        welt.kerben[w as usize].is_none()
            && welt.uebersaettigt(w) == 0
            && !matches!(w, Ware::Brennholz | Ware::Korn | Ware::Brot)
            && (rest(w) > 0 || erste && macht(w))
            && !(knapp && Ware::ESSEN.contains(&w))
    };
    let w = (welt.tag()..welt.tag() + 9)
        .filter(|&t| welt.ist_markttag(t))
        .find_map(|t| welt.gaeste(t).into_iter().flat_map(|g| g.will()).copied().filter(|&w| zahlt(w)).max_by_key(|&w| rest(w).max(1) * w.wert()))?;
    Some(Rat {
        text: heute(
            welt,
            &[
                "Der Beutel klimpert nicht mehr, er seufzt. Verkaufen wir {w}! Zehn behalten wir.",
                "Ich hab die Taler gezählt. Es ging schnell. {w} könnten wir verkaufen, bis auf zehn.",
                "Im Geldbeutel wohnt jetzt eine Motte. {w} will der nächste Händler haben.",
            ],
        )
        .replace("{w}", w.name()),
        warum: ("ware", "taler".into()),
        was: warenbild(w),
        art: None,
        tu: Wunsch::Tu(Befehl::Kerbe(w, Some(10))),
        eilt: false,
    })
}
/// More has gone out this week than has come in, and in the store lies something nobody has ever put up for sale.
fn rotes_buch(welt: &Welt) -> Option<Rat> {
    if !welt.zahlt_sold() || welt.kassentage() < regeln::JAHRESZEIT as i32 || welt.woche().iter().sum::<i32>() >= 0 {
        return None;
    }
    let essen = Ware::ESSEN.iter().map(|&w| welt.bestand(w)).sum::<u32>();
    let familien = welt.haushalte.len() as u32;
    // Of food everybody keeps his share, and a good deal has to be there altogether.
    let bleibt = |w: Ware| if Ware::ESSEN.contains(&w) { 10 + 2 * familien } else { 10 };
    let uebrig = |w: Ware| welt.bestand(w).saturating_sub(bleibt(w));
    let zahlt = |w: Ware| {
        welt.kerben[w as usize].is_none()
            && welt.uebersaettigt(w) == 0
            && !matches!(w, Ware::Brennholz | Ware::Korn | Ware::Brot)
            && uebrig(w) >= 15
            && (essen >= 5 * familien || !Ware::ESSEN.contains(&w))
    };
    let kommt = (welt.tag()..welt.tag() + 9).filter(|&t| welt.ist_markttag(t)).flat_map(|t| welt.gaeste(t));
    let w = kommt.flat_map(|g| g.will()).copied().filter(|&w| zahlt(w)).max_by_key(|&w| uebrig(w) as i32 * w.wert())?;
    let k = bleibt(w);
    Some(Rat {
        text: heute(
            welt,
            &[
                "Die Woche hat mehr gekostet als gebracht. Dabei stapelt sich {w} bis unters Dach. Verkaufen wir! {k} bleiben hier.",
                "Ich hab den Beutel gewogen: leichter. Und das Lager: {n} mal {w}. Ich sehe da einen Zusammenhang. {k} behalten wir.",
                "Für so viel {w} müssten wir ein zweites Dorf einladen. Verkaufen ist billiger. {k} bleiben hier.",
            ],
        )
        .replace("{w}", w.name())
        .replace("{k}", &k.to_string())
        .replace("{n}", &welt.bestand(w).to_string()),
        warum: ("ware", "taler".into()),
        was: warenbild(w),
        art: None,
        tu: Wunsch::Tu(Befehl::Kerbe(w, Some(k as u16))),
        eilt: false,
    })
}
/// Pay day comes, and the purse is not up to it. Said two days before, not on the day itself.
fn sold(welt: &Welt) -> Option<Rat> {
    let fehlt = welt.sold_fehlt();
    let in_ = welt.zahltag_in();
    if fehlt <= 0 || in_ > 2 {
        return None;
    }
    let warum = ("grund", "keinsold".to_string());
    let text = heute(
        welt,
        &[
            "{w} ist Zahltag, und es fehlen {n}. Die Wache kann zählen, ich hab es ihr leider beigebracht. ",
            "Für den Sold fehlen {n} Taler. Ich hab in den Beutel gerufen, es hallte. ",
            "{w} will die Wache Geld sehen. {n} mehr, als wir haben. ",
        ],
    );
    let wann = texte::in_tagen(in_);
    let gross = wann[..1].to_uppercase() + &wann[1..];
    let text = text.replace("{w}", &gross).replace("{n}", &fehlt.to_string());
    if let Some(r) = geld(welt) {
        return Some(Rat { text: dazu(&text, &r), warum, eilt: in_ == 0, ..r });
    }
    // Nothing to sell: he says so in the morning, and then there is other work. To repeat it all day brings no thaler.
    (welt.stunde() < 10.).then(|| Rat { text: text.trim().into(), warum, was: ("ware", "taler".into()), art: None, tu: Wunsch::Blatt(Some(Blatt::Beutel)), eilt: false })
}
/// A letter hangs before the castle. He says what he would do, and the choice is somebody else's.
fn fehde(welt: &Welt) -> Option<Rat> {
    use regeln::fehde::{Antwort as A, Stand};
    let f = welt.fehde().filter(|f| f.pfahl && f.stand == Stand::Brief && f.antwort.is_none())?;
    let warum = ("grund", crate::tafel::WAPPEN[f.herr as usize].to_string());
    let rat = |text: String, was: Zeichen, a: A| {
        Some(Rat { text: text.replace("{h}", f.herr.name()), warum: warum.clone(), was, art: None, tu: Wunsch::Tu(Befehl::Fehde(a)), eilt: welt.tag() + 1 >= f.bis })
    };
    if let Some(h) = welt.fehdefreund().filter(|_| welt.fehde_geht(A::Hilfe)) {
        let text = heute(
            welt,
            &[
                "{h} will Streit. {f} schuldet uns einen Gefallen. Lassen wir die zwei miteinander reden!",
                "Allein gegen {h}? Bitten wir {f} um fünf Leute. Ich zeig ihnen, wo vorn ist.",
                "Schreiben wir {f}! Ich habe schon angefangen. Bis „Hilfe“ bin ich gekommen.",
            ],
        );
        return rat(text.replace("{f}", h.name()), ("grund", crate::tafel::WAPPEN[h as usize].into()), A::Hilfe);
    }
    let wachen = welt.dorf().filter(|m| welt.ist_wache(m)).count();
    let n = welt.suehne();
    if welt.fehde_geht(A::Suehne) && (wachen < 4 || welt.taler > 3 * n) {
        let text = heute(
            welt,
            &[
                "{n} Taler, und {h} ist wieder nett. Für das Geld bekommt man keine zwei neuen Zähne. Zahlen wir!",
                "Zahlen wir, Herrschaft. Ich hab eben den Helm probiert. Er geht nicht mehr ab.",
                "Zahlen wir die {n}. Danach gibt es ein Fest, und {h} bringt nie etwas mit.",
            ],
        );
        return rat(text.replace("{n}", &n.to_string()), ("ware", "taler".into()), A::Suehne);
    }
    rat(
        heute(
            welt,
            &[
                "{h} kommt mit Leuten, wir haben eine Mauer und mich. Das muss reichen. Standhalten!",
                "Standhalten, Herrschaft! Ich bleib bei Euch. Könntet Ihr ein Stück zurücktreten?",
                "Soll {h} doch kommen. Ich hab das Tor geölt. Nein, wartet, das war verkehrt.",
            ],
        ),
        ("knopf", "wache".into()),
        A::Standhalten,
    )
}
/// The wall, one step at a time: the ring, a hole in it, stone, a roof on top.
fn mauer(welt: &Welt) -> Option<Rat> {
    let angst = ("grund", "angst".to_string());
    let rat = |text: String, was: Zeichen, tu: Wunsch| Some(Rat { text, warum: angst.clone(), was, art: None, tu, eilt: false });
    let (steht, alle) = welt.wehrfortschritt();
    if let Some(b) = welt.bauten.iter().find(|b| b.wehr.as_ref().is_some_and(|w| w.bruch)) {
        let stoff = if b.stufe == 0 { Ware::Stamm } else { Ware::Stein };
        if welt.bestand(stoff) == 0 {
            return abhilfe(welt, stoff, 4, 1).map(|r| Rat {
                text: dazu(&format!("In der Mauer ist ein Loch, und zum Flicken fehlt {}.", stoff.name()), &r),
                warum: angst.clone(),
                eilt: true,
                ..r
            });
        }
        return None;
    }
    if welt.ring_fehlt() {
        // Roofs come before points.
        let kann = welt.eingefuehrt(Art::Mauer) && alle == 0 && welt.bestand(Ware::Stamm) >= 16 && welt.einwohner() >= 24;
        return kann.then(|| Rat { was: ("knopf", "ring".into()), ..neubau(Art::Mauer, false) });
    }
    if steht < alle {
        return None;
    }
    if !welt.ring.zu {
        return rat(
            heute(
                welt,
                &["Die Gans ist viermal durchs Loch in der Mauer. Macht es zu, Herrschaft!", "Vorn ein Tor mit drei Riegeln, hinten steht alles offen. Zieht den Ring zu!"],
            ),
            ("bau", "palisade".into()),
            Wunsch::Luecke,
        );
    }
    let (stufe, _, _) = welt.ausbau()?;
    let (was, soll, text) = if stufe == 1 {
        (
            Ware::Stein,
            20,
            heute(
                welt,
                &["Der Pfahl wackelt. Ich halt ihn. Baut Ihr so lang die Mauer aus Stein?", "Der Specht sitzt in unserer Mauer und klopft. Mit Stein passiert das nur einmal."],
            ),
        )
    } else {
        (
            Ware::Bretter,
            40,
            heute(
                welt,
                &[
                    "Ein Dach über den Wehrgang, bitte! Sonst läuft mir beim nächsten Regen der Helm voll.",
                    "Oben auf der Mauer zieht es. Die Wache trägt schon drei Hüte. Bretter drüber!",
                ],
            ),
        )
    };
    if welt.bestand(was) < soll {
        return None;
    }
    rat(text, ("knopf", "ausbau".into()), Wunsch::Tu(Befehl::Ausbau))
}
/// Food for more mouths: whoever makes it already gets company as long as there is room.
/// With empty pots nobody waits for a hut: first what the dealer lends or brings.
fn essen_her(welt: &Welt) -> Option<Rat> {
    let menge = 12.max(2 * welt.haushalte.len() as u16);
    if let Some(h) = welt.haendler.iter().find(|h| welt.leiht(h)) {
        let (n, dann) = welt.leihe(h);
        return Some(Rat {
            text: format!("{} leiht uns {n} Kohl. Am Jahrmarkt will er {dann}. Schnell, ehe er sich besinnt!", h.gast.name()),
            warum: warenbild(Ware::Kohl),
            was: ("gesicht", texte::gastbild(h.gast).into()),
            art: None,
            tu: Wunsch::Tu(Befehl::Leihen(h.id)),
            eilt: true,
        });
    }
    let leer = Ware::ESSEN.iter().map(|&w| welt.bestand(w)).sum::<u32>() * 4 < welt.einwohner() as u32;
    let zahl = |a: Art| welt.bauten.iter().filter(|b| b.art == a).count();
    let ganz = welt.haushalte.len();
    let selbst = |auch_bau: bool| {
        let taugt = |r: &Rat| if r.art.is_some() { auch_bau } else { !matches!(r.tu, Wunsch::Tu(Befehl::Bestelle(..))) };
        [Ware::Fisch, Ware::Brot].into_iter().find_map(|w| abhilfe(welt, w, 12, 2).filter(taugt))
    };
    let kohl = || abhilfe(welt, Ware::Kohl, menge, 0);
    selbst(!leer)
        .or_else(|| kohl().filter(|_| leer))
        .or_else(|| selbst(true))
        .or_else(|| {
            let a = [(Art::Fischer, 5), (Art::Acker, 6)]
                .into_iter()
                .find(|&(a, je)| welt.eingefuehrt(a) && zahl(a) > 0 && zahl(a) * je < ganz && hat_platz(welt, a) && welt.bauten.iter().all(|b| b.art != a || b.fertig()))?
                .0;
            let wer = if a == Art::Fischer { "Der Fischer angelt schon mit beiden Händen." } else { "Der Acker gibt, was er kann, und die Spatzen nehmen es." };
            Some(Rat { text: format!("{wer} Das reicht kaum für {ganz} Familien. Baut noch einen!"), ..neubau(a, false) })
        })
        .or_else(kohl)
}
/// The axes are busy and still the sites wait, while others stand about: one more woodcutter.
fn mehr_holz(welt: &Welt) -> Option<Rat> {
    // A saw without a trunk is the same want: a roof waits for its boards, and the boards for the axe.
    let fehlt = welt.am_bau_fehlt(Ware::Stamm) + welt.am_bau_fehlt(Ware::Bretter).saturating_sub(welt.bestand(Ware::Bretter) as u16).div_ceil(3);
    let frei = welt.dorf().filter(|m| m.tauglich() && m.arbeit.is_none()).count();
    let huetten = welt.bauten.iter().filter(|b| b.art == Art::Holzfaeller).count();
    let besetzt = welt.bauten.iter().filter(|b| b.art == Art::Holzfaeller).all(|b| b.fertig() && !matches!(welt.lage(b.id), Lage::KeineHand | Lage::Steht | Lage::KeinBaum));
    // One hut on the way is enough of an answer.
    let kommt = welt.bauten.iter().any(|b| b.art == Art::Forsthuette && !b.fertig());
    if kommt || fehlt < 2 || welt.bestand(Ware::Stamm) > 2 || frei < 5 || huetten == 0 || !besetzt || huetten > welt.einwohner() as usize / 16 {
        return None;
    }
    let text = heute(
        welt,
        &[
            "{f} Leute warten auf {k} Stämme. Noch ein Holzfäller, Herrschaft! Sie mustern schon mein Bett.",
            "Am Bau fehlen {k} Stämme. Der Holzfäller hat nur zwei Arme, einer schläft schon ein. Baut ihm Gesellschaft!",
        ],
    )
    .replace("{f}", &frei.to_string())
    .replace("{k}", &fehlt.to_string());
    let art = if hat_platz(welt, Art::Holzfaeller) { Art::Holzfaeller } else { Art::Forsthuette };
    Some(Rat { text, warum: warenbild(Ware::Stamm), ..neubau(art, false) })
}
/// So near a store with room helps, sooner or later somebody carries it over.
const NEBENAN: f32 = 32.;
fn zum_lager(welt: &Welt, b: &Bau) -> f32 {
    welt.bauten.iter().filter(|l| l.art.lager() && l.fertig() && l.frei() >= 8).map(|l| regeln::abstand(l.ort, b.ort)).fold(f32::MAX, f32::min)
}
/// The bench that has stood still longest because nobody carries its goods away, and has no store with room beside it.
pub fn ueberlauf(welt: &Welt) -> Option<&Bau> {
    use Art::*;
    let voll = |b: &&Bau| b.ruhe > 300. && b.fertig() && !b.abriss && !matches!(b.art, Lager | Burg | Wachturm | Karrenschuppen | Ochsenstall) && welt.lage(b.id) == Lage::Voll;
    welt.bauten.iter().filter(voll).filter(|b| zum_lager(welt, b) > NEBENAN).max_by(|a, b| a.ruhe.total_cmp(&b.ruhe))
}
/// A bench drowns in its own goods because nobody carries them away: a cart, whoever pulls it, or a store beside it.
fn stau(welt: &Welt) -> Option<Rat> {
    use Art::*;
    let b = ueberlauf(welt)?;
    let m = zum_lager(welt, b).min(200.);
    let rat =
        |worte: &[&str], r: Rat| Some(Rat { text: texte::haus(&heute(welt, worte), b.art).replace("{m}", &format!("{:.0}", (m / 5.).round() * 5.)), warum: hausbild(b.art), ..r });
    let schuppen: Vec<_> = welt.bauten.iter().filter(|b| b.art == Karrenschuppen).collect();
    if m > 40. {
        if let Some(r) = schritt(welt, Karrenschuppen) {
            return rat(
                &[
                    "{Der} ist voll. Bis zum Lager sind es {m} Meter. Baut einen Karrenschuppen, Herrschaft. Zurück bin ich geritten.",
                    "{n}: Da liegt alles, was wir brauchen. Leider liegt es dort. Ein Karren nimmt vier Stück auf einmal!",
                ],
                r,
            );
        }
        if let Some(k) = schuppen.iter().find(|k| k.fertig() && welt.lage(k.id) == Lage::KeineHand) {
            return rat(
                &["{Der} quillt über, der Karren steht im Schuppen. Allein fährt er nur bergab. Setzt jemanden davor!"],
                Rat { was: ("lage", "keinehand".into()), art: None, tu: Wunsch::Wahl(Wahl::Bau(k.id)), ..neubau(Karrenschuppen, false) },
            );
        }
    }
    // One on the way is enough of an answer.
    if schuppen.iter().any(|b| !b.fertig()) || welt.bauten.iter().any(|b| b.art == Lager && !b.fertig()) || !welt.eingefuehrt(Lager) || !hat_platz(welt, Lager) {
        return None;
    }
    rat(
        &[
            "{Der} ist voll. Die arbeiten nicht mehr, die stapeln nur noch. Ein Lager gleich daneben, und es geht weiter!",
            "{Bei} versperrt die Ware von gestern die Werkbank. Baut ein Lager in der Nähe!",
        ],
        neubau(Lager, false),
    )
}
/// Wood for the winter, while there is still time to split it.
fn winterholz(welt: &Welt) -> Option<Rat> {
    use regeln::not::Vorsorge::*;
    let rat = |text: &str, was: Zeichen, tu: Wunsch| Some(Rat { text: text.into(), warum: warenbild(Ware::Brennholz), was, art: None, tu, eilt: false });
    match welt.vorsorge()? {
        Hand(b) => rat("Beim Holzfäller ist eine Axt frei. Schickt jemanden hin!", ("lage", "keinehand".into()), Wunsch::Wahl(Wahl::Bau(b))),
        Weiter(b) => rat("Der Holzfäller hat auf Euren Befehl frei. Darf er wieder?", ("lage", "arbeitet".into()), Wunsch::Tu(Befehl::Betrieb(b, Betrieb::Bedarf))),
        Wald(b) => rat(
            "Beim Holzfäller steht kein Baum mehr. Er droht dem Gartenzaun. Zeigt ihm anderen Wald!",
            ("lage", "keinbaum".into()),
            Wunsch::Tu(Befehl::Revier(b, welt.anderer_wald(b)?)),
        ),
        Behalten => rat("Und die Händler fahren unser Brennholz spazieren. Behalten wir es!", warenbild(Ware::Brennholz), Wunsch::Tu(Befehl::Kerbe(Ware::Brennholz, None))),
        Zuerst(b) => rat("Die neue Hütte besteht noch aus vier Pflöcken. Die bauen wir zuerst!", hausbild(welt.bau(b)?.art), Wunsch::Tu(Befehl::Zuerst(b))),
        Huette if !hat_platz(welt, Art::Holzfaeller) => {
            Some(Rat { text: texte::kein_anbau(Art::Holzfaeller, Art::Forsthuette), warum: warenbild(Ware::Brennholz), ..neubau(Art::Forsthuette, false) })
        }
        Huette => Some(Rat { text: "Baut noch einen Holzfäller, ehe er friert!".into(), ..neubau(Art::Holzfaeller, false) }),
    }
}
/// Children alone, the dead, the sick and ovens gone cold beside a full store go before everything else.
/// He jokes about the cold. Never about the dead.
fn not_zuerst(welt: &Welt) -> Option<Rat> {
    let rat = |text: String, warum: &'static str, was: Zeichen, tu: Wunsch| Some(Rat { text, warum: ("grund", warum.into()), was, art: None, tu, eilt: true });
    let suche = || ("knopf", "suche".to_string());
    if welt.nur_kinder_da() {
        let (text, ort) = match welt.muhme.as_ref().and_then(|a| welt.wer(a.mensch)) {
            Some(m) if welt.muhme.as_ref().is_some_and(|a| a.gehen) => (format!("Sie gehen jetzt. {} hält eine kleine Hand ganz fest. Winken wir ihnen.", m.name), m.ort),
            Some(m) => (format!("{} ist auf dem Weg zu den Kindern. Sie hat Mützen dabei, für jedes eine. Mir hat sie auch eine gegeben.", m.name), m.ort),
            None => (
                "Es sind nur noch die Kinder da. Ich hab ihrer Muhme geschrieben, morgen früh kommt sie. Heut Nacht bleib ich bei ihnen sitzen.".into(),
                welt.dorf().find(|m| m.tot.is_none())?.ort,
            ),
        };
        return rat(text, "wort", suche(), Wunsch::Hin(ort));
    }
    // Fed, warm and on their way all the same: they do not know whether anybody is at home.
    if let Some(h) = welt.haushalte.iter().find(|h| h.koffer).filter(|h| welt.verlassen() && h.hunger.max(h.kalt) < 1.) {
        let text = heute(
            welt,
            &[
                "Familie {f} packt. Satt und warm, aber von Euch seit {t} Tagen kein Wort. Sagt was! Mir glauben sie nicht.",
                "{f} packt die Koffer. Sie sagen, hier wohnt kein Herr mehr. Seit {t} Tagen kein Befehl. Ich hab gewunken, das zählt nicht.",
            ],
        )
        .replace("{f}", &h.name)
        .replace("{t}", &welt.allein().to_string());
        return rat(text, "groll", ("knopf", "wunsch".into()), Wunsch::Wahl(Wahl::Bau(welt.bauten[0].id)));
    }
    // Only who has been lying for a while, and nobody is on the way.
    let mut liegt = welt.dorf().filter(|m| m.tot.is_some_and(|t| t > 60.) && !m.fort && !welt.tragen.iter().any(|t| t.wen == Some(m.id)));
    let toter = liegt.next().filter(|_| !welt.alarm());
    let traeger = welt.dorf().filter(|m| m.tauglich()).count();
    if let Some(m) = toter {
        let n = 1 + liegt.count();
        if welt.zeit >= welt.begraben && traeger >= 2 {
            let text = if n == 1 && m.drin.is_some() {
                format!("{} liegt noch daheim. Ich hab das Fenster geöffnet. Wollen wir heute Abschied nehmen?", m.name)
            } else if n == 1 {
                format!("{} liegt noch draußen. Ich hab meinen Mantel drübergelegt. Heute noch begraben?", m.name)
            } else {
                format!("{n} sind noch nicht unter der Erde. Ich hab die Namen notiert. Lasst die Arbeit ruhen, dann begraben wir sie.")
            };
            return rat(text, "trauer", ("knopf", "ja".into()), Wunsch::Tu(Befehl::Begraben));
        }
    }
    // Nobody can get up any more: telling them to work helps nobody.
    let gross = || welt.dorf().filter(|m| m.tot.is_none() && m.wer != regeln::Wer::Kind);
    if gross().next().is_some() && gross().all(|m| m.krank || m.wund > 0) {
        let koepfe = welt.einwohner() as u32;
        let essen: u32 = Ware::ESSEN.iter().map(|&w| welt.bestand(w)).sum();
        let scheite = welt.bestand(Ware::Brennholz) + welt.bestand(Ware::Kohle);
        for (w, fehlt) in [(Ware::Kohl, essen < koepfe), (Ware::Brennholz, welt.heizbedarf() > 0.5 && (scheite as usize) < welt.haushalte.len())] {
            if let Some((tag, gast)) = welt.bringt_wann(w).filter(|_| fehlt && welt.bestellt[w as usize] == 0) {
                let text = format!("Es liegen alle im Bett. Ich hab die Betten gezählt, dann meins dazu. {}", texte::bestelle(w, gast, tag - welt.tag().min(tag)));
                return rat(text, "krank", ("gesicht", texte::gastbild(gast).into()), Wunsch::Tu(Befehl::Bestelle(w, 24.max(2 * welt.haushalte.len() as u16))));
            }
        }
    }
    let Some(h) = welt.zu_helfen().and_then(|h| welt.haushalt(h)) else {
        // Nothing the player could do about it, but nobody lies there unseen.
        let m = toter.filter(|_| traeger < 2)?;
        let text = if welt.beistand.is_empty() {
            "Es hat keiner mehr die Kraft zu tragen. Ich hab ins Kloster geschickt. Am Morgen kommen zwei Brüder und helfen."
        } else {
            "Die Brüder sind da. Sie machen das gut. Ich bring ihnen etwas Warmes hinaus."
        };
        return rat(text.into(), "trauer", suche(), Wunsch::Hin(m.ort));
    };
    let text = if welt.liegt_danieder(h.id) {
        heute(
            welt,
            &[
                "Bei {n} liegen alle im Bett. Der Hund öffnet. Schickt jemanden mit Holz und Suppe hin!",
                "Bei {n} niest das ganze Haus. Keiner kann zum Lager. Es ist gleich da. Schickt jemanden!",
            ],
        )
    } else if h.kalt >= h.hunger {
        heute(
            welt,
            &[
                "Bei {n} ist der Ofen kalt. Holz haben wir doch! Schickt jemanden mit einem Bündel hin.",
                "Wir haben Holz, und bei {n} bleibt die Suppe kalt. Wer trägt ein Bündel hin?",
            ],
        )
    } else {
        heute(welt, &["Bei {n} ist der Topf leer, im Lager stapelt es sich. Schickt jemanden hinüber!"])
    };
    rat(text.replace("{n}", &h.name), if h.kalt >= h.hunger { "eiszapfen" } else { "hunger" }, ("knopf", "ja".into()), Wunsch::Tu(Befehl::Hilf(h.id)))
}
/// Robbers and fire: he talks of nothing else, and shows where one can still do something.
fn gefahr(welt: &Welt) -> Option<Rat> {
    let raeuber = || ("gesicht", "raeuber".to_string());
    let rat = |text: String, warum: Zeichen, was: Zeichen, tu: Wunsch| Some(Rat { text, warum, was, art: None, tu, eilt: true });
    let suche = || ("knopf", "suche".to_string());
    if welt.alarm() {
        let ort = welt.brennpunkt()?;
        let text = if !welt.dorf().any(|m| welt.ist_wache(m)) {
            heute(
                welt,
                &[
                    "Ich zähle null Spieße. Mich hab ich gar nicht erst mitgezählt.",
                    "Wir haben keine Wache. Ich hab laut gebellt. Sie haben zurückgebellt.",
                    "Keiner da, der sie aufhält. Ich hab die Tür zugemacht. Von innen.",
                ],
            )
        } else if welt.dorf().any(|m| m.gegner.is_some()) {
            heute(
                welt,
                &[
                    "Sie prügeln sich! Ich halte die Mäntel.",
                    "Ich seh nichts, ich steh hinter dem Fass. Wie steht es?",
                    "Der eine hat einen Topf auf dem Kopf. Zielt daneben, der Topf ist unserer!",
                ],
            )
        } else {
            heute(welt, &["Räuber! Die Wachen laufen schon. Ich laufe auch, nur anders herum.", "Da sind sie! Ich hab ins Horn geblasen. Es war die Gießkanne."])
        };
        return rat(text, raeuber(), suche(), Wunsch::Hin(ort));
    }
    if let Some(b) = welt.bauten.iter().filter(|b| b.brand > 0.).max_by(|a, b| a.brand.total_cmp(&b.brand)) {
        let text = texte::haus(
            &heute(
                welt,
                &["{Der} brennt! Alle mit Eimern unterwegs. Ich halte die Leiter. Wo ist die Leiter?", "{n} brennt! Ich hab meinen Tee draufgeschüttet. Es war zu wenig Tee."],
            ),
            b.art,
        );
        return rat(text, ("grund", "angst".into()), suche(), Wunsch::Hin(b.ort));
    }
    if welt.vorsorge_moeglich() {
        let g = welt.gehoertes().or(welt.getuschel())?.mensch;
        let text = if welt.vorhaben.as_ref().is_some_and(|v| welt.feige(v.koepfe)) {
            heute(
                welt,
                &[
                    "Räuber am Waldfeuer, Herrschaft. Vier Mistgabeln dürften reichen. Ich zähl von hier aus.",
                    "Da draußen brät einer Wurst, und keiner von uns. Vier Mistgabeln an die Gasse, dann überlegen sie es sich!",
                ],
            )
        } else {
            heute(
                welt,
                &[
                    "Feuer im Wald, und es singt. Heute Nacht kommen sie. Mistgabeln, Topfdeckel oder alles in die Burg?",
                    "Die Räuber packen schon die leeren Säcke ein. Herrschaft, Eure Befehle?",
                ],
            )
        };
        return rat(text, raeuber(), ("knopf", "leute".into()), Wunsch::Wahl(Wahl::Mensch(g)));
    }
    if let Some(b) = welt.banden.iter().find(|b| b.rast && b.gemeldet && !b.verfolgt && !b.verjagt && !b.entlassen)
        && welt.nachsetzen_moeglich()
        && let Some(m) = welt.leute.iter().find(|m| m.tot.is_none() && m.rolle == regeln::leute::Rolle::Raeuber(b.id))
    {
        let text = heute(
            welt,
            &[
                "Rauch im Wald! Sie schlafen auf unseren Säcken. Bis zum Abend sitzen sie da, dann sind sie weg.",
                "Der Rauch da drüben riecht nach unserem Speck. Holen wir ihn zurück? Bis zum Abend geht es noch.",
            ],
        );
        return rat(text, raeuber(), ("knopf", "wache".into()), Wunsch::Wahl(Wahl::Mensch(m.id)));
    }
    let g = &welt.geschichte;
    let turm = welt.bauten.iter().any(|b| b.art == Art::Wachturm);
    if g.ueberfaelle > 0 && welt.tag() < g.letzter_ueberfall + 3 && !turm && welt.eingefuehrt(Art::Wachturm) && welt.haushalte.iter().all(|h| h.hunger <= 0.) {
        let text = heute(welt, &["Die kommen wieder. Sie kennen den Weg. Baut einen Wachturm!", "Ich hab von drinnen Wache gehalten. Baut uns einen Wachturm, Herrschaft!"]);
        return Some(Rat { text, eilt: false, ..neubau(Art::Wachturm, false) });
    }
    None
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
    let r = gefahr(welt).unwrap_or_else(|| abwechselnd(welt));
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
                let text = heute(welt, &["Für {den} brauchen wir das Land nebenan, und das kostet {p} Taler.", "{Der} passt nur noch nebenan hin, und nebenan will {p} Taler."]);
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
                    "{n}: Ich bin mit dem Zollstock dreimal ums Dorf. Es geht sich nicht aus. Wir brauchen mehr Land!",
                    "Für {den} ist kein Fleck frei. Einer stünde auf meinem Fuß. Schaut auf die Karte, nebenan liegt Land.",
                    "{Der} passt nirgends mehr hin. Ich hab es mit Schuhlöffel versucht. Wir brauchen mehr Land!",
                ],
            )
        } else {
            heute(
                welt,
                &[
                    "{Der} passt nirgends mehr hin, und mehr Land gibt es nicht. Eins von den alten Häusern muss weg.",
                    "Das ganze Tal ist voll. Für {den} reißen wir was ab, oder wir stapeln.",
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
        let text = heute(
            welt,
            &[
                "Sie ruhen, aber zeigen könnt Ihr es ihnen schon.",
                "Sucht den Platz aus. Wenn sie aufstehen, war es unsere Idee.",
                "Stellt es hin, dann wachen sie auf und haben Arbeit.",
            ],
        );
        // He has introduced himself in the morning.
        let r = Rat { text: r.text.replace("Guten Morgen, Herrschaft! Ich bin Wendelin, der Vogt. ", ""), ..r };
        return Rat { text: dazu(&text, &r), ..r };
    }
    if !matches!(r.tu, Wunsch::Wahl(_) | Wunsch::Rat) {
        return r;
    }
    let text = heute(
        welt,
        &[
            "Alles schläft, nur wir zwei nicht. Soll ich die Uhr ein bisschen schubsen? Bis zum Hahn, dann lass ich los.",
            "Ich kenn einen, der die Turmuhr vordreht. Ich bin es. Soll ich?",
            "Bis sie aufstehen, dreh ich die Uhr schneller. Wenn wer fragt, sie ging schon so.",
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
fn naechster(welt: &Welt) -> Rat {
    let ganz = welt.haushalte.len() as u32;
    let essen: u32 = Ware::ESSEN.iter().map(|&w| welt.bestand(w)).sum();
    let hungrig = welt.haushalte.iter().filter(|h| h.hunger > 0.).count();
    if hungrig > 0 && essen < 2 * ganz {
        if let Some(r) = essen_her(welt) {
            let text = if hungrig == 1 {
                heute(welt, &["In einem Haus knurrt es, und es ist kein Hund. ", "Eine Familie isst heute Suppe aus heißem Wasser. Ohne was drin. "])
            } else {
                heute(
                    welt,
                    &[
                        "In {h} Häusern knurrt es, und wir haben nur zwei Hunde. ",
                        "{h} Familien kauen auf dem Löffel. Es ist nichts drauf. ",
                        "In {h} Häusern sind die Teller sauber. Seit gestern. ",
                    ],
                )
                .replace("{h}", &hungrig.to_string())
            };
            {
                let r = Rat { text: dazu(&text, &r), warum: ("grund", "hunger".into()), eilt: true, ..r };
                if !satt(&r) {
                    return r;
                }
            }
        }
    }
    // The last supper but one is the time to speak up, not the first without.
    if hungrig == 0 && essen * 2 < welt.einwohner() as u32 {
        if let Some(r) = essen_her(welt) {
            let text = heute(
                welt,
                &[
                    "Das Essen wird knapp, Herrschaft. Ich ess nachher. ",
                    "Ich war im Vorratskeller. Die Maus hat mir was angeboten. ",
                    "Ich hab das Essen gezählt. Es ging schnell. ",
                ],
            );
            {
                let r = Rat { text: dazu(&text, &r), warum: ("grund", "hunger".into()), eilt: essen * 4 < welt.einwohner() as u32, ..r };
                if !satt(&r) {
                    return r;
                }
            }
        }
    }
    if welt.haushalte.iter().any(|h| h.kalt > 0.3) && welt.bestand(Ware::Brennholz) < ganz {
        if let Some(r) = abhilfe(welt, Ware::Brennholz, 2 * ganz as u16, 0).or_else(|| winterholz(welt)) {
            {
                let r = Rat {
                    text: dazu(&heute(welt, &["Der Ofen ist kalt. ", "Ich trag jetzt die Mütze im Bett. ", "Die Leute hauchen ihre Suppe an, damit sie warm bleibt. "]), &r),
                    warum: ("grund", "kalt".into()),
                    eilt: true,
                    ..r
                };
                if !satt(&r) {
                    return r;
                }
            }
        }
    }
    // The winter announces itself, unlike the robbers.
    if let Some(r) = winterholz(welt) {
        // The other knee knows nothing about wood.
        let hart: &[&str] = &[
            "Harter Winter, sagt mein Knie. Das linke. Das rechte lügt. ",
            "Die Gänse sind schon weg. Die wissen was. ",
            "Die Zwiebel hat dieses Jahr sieben Häute. Ich hab eine, und die friert. ",
        ];
        let text = if welt.strenger_winter() { heute(welt, hart) } else { String::new() };
        let text = if !text.is_empty() {
            text
        } else {
            heute(
                welt,
                &[
                    "Ich hab die Scheite gezählt und dann die Wintertage. Es gibt mehr Wintertage. ",
                    "Herrschaft, das Holz wird knapp. Lasst mir den Stuhl. ",
                    "Das Holz reicht nicht. Ich sitz schon auf dem letzten Rest. ",
                ],
            )
        };
        {
            let r = Rat { text: dazu(&text, &r), warum: ("grund", "kalt".into()), eilt: welt.jahreszeit() >= 2, ..r };
            if !satt(&r) {
                return r;
            }
        }
    }
    if let Some(r) = fehde(welt).or_else(|| sold(welt).filter(|r| !satt(r))) {
        return r;
    }
    // Before the first robber comes, not after the eleventh.
    let n = spiesse(welt);
    let teuer: i32 = Ware::ALLE.iter().map(|&w| welt.bestellt[w as usize] as i32 * (w.wert() + 1)).sum();
    let leer = welt.bauten.iter().any(|b| b.art == Art::Wachturm && welt.unbewaffnet(b) > 0);
    if n > 0 && (leer || welt.bauten.iter().any(|b| b.art == Art::Wachturm && !b.fertig())) {
        if let Some(r) = geld(welt).filter(|_| teuer > welt.taler) {
            {
                let r = Rat { text: dazu("Die Spieße sind bestellt, bezahlt sind sie nicht.", &r), eilt: leer, ..r };
                if !satt(&r) {
                    return r;
                }
            }
        }
        if let Some(r) = abhilfe(welt, Ware::Waffen, n, 1) {
            let wer = if leer { "Auf dem Turm üben sie mit dem Besen." } else { "Ein Turm ohne Spieße ist nur ein hoher Stuhl." };
            {
                let r = Rat { text: dazu(wer, &r), eilt: leer, ..r };
                if !satt(&r) {
                    return r;
                }
            }
        }
    }
    let markt = welt.bauten.iter().any(|b| b.art == Art::Marktplatz && b.fertig());
    if let Some(r) = geld(welt).filter(|_| markt && welt.taler < 30.max(teuer)) {
        {
            let r = r;
            if !satt(&r) {
                return r;
            }
        }
    }
    // For a minute or two the lake is the news of the day.
    let see = |worte: &[&str]| Rat { text: heute(welt, worte), warum: ("zeit", "winter".into()), was: ("lage", "genug".into()), art: None, tu: Wunsch::Rat, eilt: false };
    if (regeln::eis::TRAEGT..regeln::eis::TRAEGT + 0.7).contains(&welt.eis.dick) && welt.eis.tau <= 0. {
        {
            let r = see(&["Der See trägt. Ich war drauf. Zurück kam ich auf dem Bauch.", "Der See trägt. Auch mich, beim zweiten Versuch."]);
            if !satt(&r) {
                return r;
            }
        }
    }
    if (0.12..0.18).contains(&welt.eis.tau) {
        {
            let r = see(&["Der See knackt. Alle runter! Mein Hut ist noch draußen.", "Das Eis wird weich. Mein rechter Stiefel weiß es schon."]);
            if !satt(&r) {
                return r;
            }
        }
    }
    // What was skipped comes before what is new: without an axe the wood runs out first.
    let grund = [Art::Forsthuette, Art::Holzfaeller, Art::Saege, Art::Uferhaus, Art::Fischer];
    if let Some(r) = grund.into_iter().find_map(|a| schritt(welt, a)) {
        {
            let r = r;
            if !satt(&r) {
                return r;
            }
        }
    }
    // A site that waits for something nobody brings.
    for b in welt.bauten.iter().filter(|b| !b.fertig() && !b.abriss && !b.art.reihe() && b.kirche.is_none()) {
        if let Lage::WartetBau(w) = welt.lage(b.id)
            && welt.baustoff_fehlt(b)
            && let Some(r) = abhilfe(welt, w, b.fehlt(w), 2)
        {
            {
                let r = Rat { text: dazu(&format!("{}: {} ist aus.", b.art.name(), w.name()), &r), ..r };
                if !satt(&r) {
                    return r;
                }
            }
        }
    }
    if let Some(r) = mehr_holz(welt) {
        {
            let r = r;
            if !satt(&r) {
                return r;
            }
        }
    }
    if let Some(r) = stau(welt) {
        {
            let r = r;
            if !satt(&r) {
                return r;
            }
        }
    }
    // Then what the bread still lacks: whoever has passed over the oven for a smithy has corn and nothing to eat in the first winter.
    if let Some(r) = [Art::Bauernhof, Art::Acker, Art::Muehle, Art::Backstube].into_iter().find_map(|a| schritt(welt, a)).filter(|r| !satt(r)) {
        return r;
    }
    // What the rank is waiting for comes before whatever else one could want.
    if let Some(r) = haelt_auf(welt).filter(|r| !satt(r)) {
        return r;
    }
    let neu = REIHE[welt.offen.min(REIHE.len() - 1)];
    if let Some(r) = schritt(welt, neu) {
        {
            let r = r;
            if !satt(&r) {
                return r;
            }
        }
    }
    if let Some(r) = mauer(welt).or_else(|| hauptstrasse(welt, false)) {
        {
            let r = r;
            if !satt(&r) {
                return r;
            }
        }
    }
    if let Some(t) = texte::baustelle(welt, None) {
        let b = welt.bauten.iter().find(|b| !b.fertig() && !b.abriss && !b.art.reihe() && b.kirche.is_none());
        let was = b.map_or(("knopf", "bauen".into()), |b| hausbild(b.art));
        let warum = match b.map(|b| welt.lage(b.id)) {
            Some(Lage::WartetBau(w)) => warenbild(w),
            _ => ("lage", "bau".into()),
        };
        {
            let r = Rat { text: t, warum, was, art: None, tu: b.map_or(Wunsch::Rat, |b| Wunsch::Wahl(Wahl::Bau(b.id))), eilt: false };
            if !satt(&r) {
                return r;
            }
        }
    }
    if welt.werkzeugnot() > 0 && welt.geschichte.gemacht[Ware::Werkzeug as usize] > 0 {
        if let Some(r) = abhilfe(welt, Ware::Werkzeug, welt.werkzeugnot().min(6) as u16, 2) {
            {
                let r = Rat { text: dazu("Die Säge hat noch drei Zähne. Ich auch bald.", &r), ..r };
                if !satt(&r) {
                    return r;
                }
            }
        }
    }
    if let Some(r) = rotes_buch(welt) {
        return r;
    }
    // The mine is empty long before the last bar is used up.
    if let Some(r) = [Ware::Eisen, Ware::Kohle].into_iter().find_map(|w| neue_ader(welt, w)) {
        {
            let r = r;
            if !satt(&r) {
                return r;
            }
        }
    }
    // A bench that has stood for half a day for want of something only a cart brings.
    let sitzt = |b: &regeln::Bau| b.fertig() && b.rezept().is_some() && b.ruhe > 0.5 * regeln::TAG as f32;
    let entbehrt = |b: &regeln::Bau| if let Lage::Fehlt(w) = welt.lage(b.id) { Some((b.art, w)) } else { None };
    for (art, w) in welt.bauten.iter().filter(|b| sitzt(b)).filter_map(entbehrt).filter(|x| macher(x.1).is_none() || matches!(x.1, Ware::Eisen | Ware::Kohle)) {
        if let Some(r) = abhilfe(welt, w, 12, 0) {
            let text = texte::haus(
                &heute(
                    welt,
                    &[
                        "{Bei} sitzen sie seit gestern auf den Händen: Uns fehlt {w}.",
                        "{Der} steht, und keiner hat geschrien. Kein bisschen {w} mehr da.",
                        "{Bei} polieren sie schon die Türklinke. Ohne {w} geht da nichts.",
                    ],
                ),
                art,
            )
            .replace("{w}", w.name());
            {
                let r = Rat { text: dazu(&text, &r), ..r };
                if !satt(&r) {
                    return r;
                }
            }
        }
    }
    use Art::*;
    let wichtig = [
        Holzfaeller,
        Saege,
        Uferhaus,
        Fischer,
        Berghuette,
        Steinbruch,
        Bauernhof,
        Acker,
        Muehle,
        Backstube,
        Handwerkerhaus,
        Schmiede,
        Marktplatz,
        Taverne,
        Wachturm,
        Karrenschuppen,
        Braukeller,
        Stollen,
        Salzerei,
        Keller,
        Weide,
        Ochsenstall,
        Gaestekammer,
    ];
    if let Some(r) = wichtig.into_iter().find_map(|a| schritt(welt, a)) {
        {
            let r = r;
            if !satt(&r) {
                return r;
            }
        }
    }
    // A roof before the talk at the gate: most who stand there want just that.
    if welt.haushalte.iter().any(|h| h.haus.is_none()) && welt.eingefuehrt(Wohnhaus) {
        {
            let r = Rat {
                text: heute(
                    welt,
                    &[
                        "In der Halle schlafen noch welche. Einer redet dabei. Baut ein Haus!",
                        "Ich bin nachts in der Halle über drei Leute gestiegen. Über einen zweimal. Baut ihnen ein Haus!",
                        "Die Familie in der Halle hängt schon Wäsche an die Rüstung. Die brauchen ein Haus.",
                    ],
                ),
                ..neubau(Wohnhaus, false)
            };
            if !satt(&r) {
                return r;
            }
        }
    }
    if let Some(b) = welt.bitten.iter().find(|b| b.stand == Stand::Offen) {
        let r = Rat {
            text: bittsteller(b),
            warum: crate::tafel::anliegen(b.was),
            was: ("knopf", "wunsch".into()),
            art: None,
            tu: Wunsch::Wahl(Wahl::Bau(welt.bauten[0].id)),
            eilt: false,
        };
        if !satt(&r) {
            return r;
        }
    }
    if let Some(r) = auftrag(welt) {
        {
            let r = r;
            if !satt(&r) {
                return r;
            }
        }
    }
    if let Some(b) = leere_stelle(welt) {
        let r = Rat {
            text: texte::haus(
                &heute(
                    welt,
                    &[
                        "{n}: Da arbeitet keiner. Ich hab gerufen, es kam nur mein Echo.",
                        "{Der} sucht jemanden mit zwei Händen. Eine ginge auch.",
                        "{Bei} wohnt nur noch der Staub. Der arbeitet nicht.",
                    ],
                ),
                b.art,
            ),
            warum: hausbild(b.art),
            was: ("lage", "keinehand".into()),
            art: None,
            tu: Wunsch::Wahl(Wahl::Bau(b.id)),
            eilt: false,
        };
        if !satt(&r) {
            return r;
        }
    }
    if let Some(r) = vorhaben(welt).filter(|r| !satt(r)) {
        return r;
    }
    if let Some(r) = kirche(welt) {
        {
            let r = r;
            if !satt(&r) {
                return r;
            }
        }
    }
    let fehlt = hindernis(welt);
    let rang = |r: regeln::wunsch::Rang| ("rang", schluessel(r.name()));
    let leute = Wunsch::Blatt(Some(Blatt::Leute));
    // Another empty house brings nobody, as long as something keeps them away.
    let leer = welt.leere_haeuser();
    let leeres = welt.bauten.iter().find(|b| b.art == Wohnhaus && b.fertig() && !welt.haushalte.iter().any(|h| h.haus == Some(b.id))).map(|b| b.id);
    let trueb = || welt.haushalte.iter().filter(|h| h.haus.is_some()).min_by(|a, b| a.laune.total_cmp(&b.laune));
    if (leer > 1 || leer > 0 && welt.zuzug_scheut().is_some()) && fehlt.as_ref().is_some_and(|b| b.was == "leute") {
        let frei = if leer == 1 { "Ein Haus steht leer".to_string() } else { format!("{leer} Häuser stehen leer") };
        let warum = ("rang", schluessel(welt.naechster_rang().unwrap_or(welt.rang).name()));
        let rat = |text: String, was: Zeichen, tu: Wunsch| Rat { text, warum: warum.clone(), was, art: None, tu, eilt: false };
        use regeln::zuzug::Haelt;
        let r = match welt.zuzug_haelt() {
            // The larder is full, only not theirs: he points at the door.
            Some(Haelt::Hunger(v)) => {
                let h = v.first().and_then(|&id| welt.haushalt(id));
                let tu = h.and_then(|h| h.haus).map_or(Wunsch::Blatt(Some(Blatt::Leute)), |b| Wunsch::Wahl(Wahl::Bau(b)));
                let name = h.map_or("", |h| h.name.as_str());
                rat(format!("{frei}. Bei {name} knurrt der Magen so laut, da ist die neue Familie samt Ziege wieder umgekehrt."), ("grund", "hunger".into()), tu)
            }
            Some(Haelt::Vorrat) => {
                let r = essen_her(welt);
                let text = format!("{frei}, die Speisekammer leider auch. So was spricht sich herum. ");
                match r {
                    Some(r) => Rat { text: dazu(&text, &r), warum: ("grund", "hunger".into()), ..r },
                    None => rat(text + "Warten wir auf den Fischer.", ("grund", "hunger".into()), Wunsch::Blatt(Some(Blatt::Regal))),
                }
            }
            Some(Haelt::Allein) => rat(
                format!("{frei}. Am Tor fragen sie, ob noch einer regiert. Ich hab genickt. Sagt irgendwem irgendwas, dann stimmt es."),
                ("bau", "burg".into()),
                Wunsch::Blatt(Some(Blatt::Leute)),
            ),
            Some(_) => {
                let tu = trueb().and_then(|h| h.haus).map_or(Wunsch::Blatt(Some(Blatt::Leute)), |b| Wunsch::Wahl(Wahl::Bau(b)));
                rat(format!("{frei}. Wer hier vorbeikommt, sieht unsere Gesichter und geht weiter."), ("grund", "groll".into()), tu)
            }
            None => rat(
                format!("{frei}. Neue Leute sind unterwegs. Sie müssen erst noch ihre Ziege einfangen."),
                ("lage", "wartet".into()),
                Wunsch::Wahl(Wahl::Bau(leeres.unwrap_or(0))),
            ),
        };
        if !satt(&r) {
            return r;
        }
    }
    let wann = if welt.naechster_zuzug().0 == 0 { "Heute noch" } else { "Morgen früh" };
    // Free before anything else: that is no rank, only a letter with a seal.
    let ziel = welt.naechster_rang().filter(|r| *r != regeln::wunsch::Rang::Reichsstadt || welt.geschichte.frei > 0);
    let (text, warum, was, art, tu) = match (ziel, fehlt) {
        (r, Some(b)) if b.was == "leute" && leer == 1 => (
            heute(
                welt,
                &[
                    "{w} kommt eine Familie. Ihr Haus ist gefegt. Baut gleich das nächste, sie hat bestimmt Verwandte.",
                    "{w} zieht jemand ein. Ich hab den Schlüssel. Ich hab ihn eben noch gehabt. Baut schon mal das nächste!",
                    "{w} ist das leere Haus voll. Wir sind {i}, wir brauchen {s}. Also: noch eins!",
                ],
            )
            .replace("{w}", wann)
            .replace("{s}", &b.soll.to_string())
            .replace("{i}", &b.ist.to_string()),
            ("rang", schluessel(r.unwrap_or(welt.rang).name())),
            hausbild(Wohnhaus),
            Some(Wohnhaus),
            baue(Wohnhaus),
        ),
        (Some(r), Some(b)) => match b.was {
            "leute" => (
                heute(
                    welt,
                    &[
                        "Für „{r}“ brauchen wir {s} Leute. Wir sind {i}. Ich hab die Hühner mal nicht mitgezählt.",
                        "{i} Leute haben wir, {s} braucht „{r}“. Der Rest passt nirgends hin. Baut Häuser!",
                        "Der Schreiber sagt, „{r}“ heißt erst, wer {s} Leute hat. Wir haben {i}. Er zählt mich nur einmal, hab ich gefragt.",
                    ],
                )
                .replace("{r}", r.name())
                .replace("{s}", &b.soll.to_string())
                .replace("{i}", &b.ist.to_string()),
                rang(r),
                hausbild(Wohnhaus),
                Some(Wohnhaus),
                baue(Wohnhaus),
            ),
            "strasse" => match hauptstrasse(welt, true) {
                Some(x) => (x.text, rang(r), x.was, None, x.tu),
                None => ("Die Pflasterer sind dran. Zwei knien, einer zeigt. Der Zeiger bin ich.".into(), rang(r), ("bau", "hauptstrasse".into()), None, Wunsch::Rat),
            },
            "ring" if !welt.ring_fehlt() => {
                let (steht, alle) = welt.wehrfortschritt();
                let text = heute(
                    welt,
                    &[
                        "Die Mauer wächst: {i} von {s}. Ich hab mich schon zweimal auf der falschen Seite wiedergefunden.",
                        "{i} von {s} Stücken stehen. Ich bewach die Lücke. Von hier.",
                    ],
                );
                let wo = welt.bauten.iter().find(|b| b.wehr.is_some() && !b.fertig());
                (
                    text.replace("{i}", &steht.to_string()).replace("{s}", &alle.to_string()),
                    rang(r),
                    ("knopf", "ring".into()),
                    None,
                    wo.map_or(Wunsch::Rat, |b| Wunsch::Wahl(Wahl::Bau(b.id))),
                )
            }
            "ring" => (
                heute(
                    welt,
                    &[
                        "Herrschaft, zieht eine Mauer ums Dorf. Mit Tor, bitte. Ich bin noch draußen.",
                        "Für „{r}“ will der Schreiber eine Mauer rundum. Mit Tor. Er hat gefragt, ob wir Räuber mögen.",
                    ],
                )
                .replace("{r}", r.name()),
                rang(r),
                ("knopf", "ring".into()),
                Some(Art::Mauer),
                baue(Art::Mauer),
            ),
            "vorhaben" => {
                let baut = welt.bauten.iter().find(|x| x.art.vorhaben() && !x.fertig() && x.kirche.is_none());
                match (baut, grosses(welt)) {
                    (Some(x), _) => (
                        texte::haus(
                            &heute(
                                welt,
                                &[
                                    "Für „{r}“ fehlt nur noch {der}. Ich schau jede Stunde nach. Schneller wird es davon nicht.",
                                    "{Der} wächst. Der Schreiber hat das Pergament für „{r}“ schon glatt gestrichen.",
                                ],
                            ),
                            x.art,
                        )
                        .replace("{r}", r.name()),
                        rang(r),
                        hausbild(x.art),
                        None,
                        Wunsch::Wahl(Wahl::Bau(x.id)),
                    ),
                    (None, Some(a)) => {
                        let text = heute(
                            welt,
                            &[
                                "Für „{r}“ will der Schreiber was Großes sehen: {den}. Kostet {n} Taler. Verkauft den Händlern was!",
                                "Eine Stadt braucht was zum Zeigen, sagt der Schreiber. {Den} für {n} Taler. Ich wollte mich hinstellen, das zählt nicht.",
                            ],
                        );
                        (
                            texte::haus(&text, a).replace("{r}", r.name()).replace("{n}", &a.taler().to_string()),
                            rang(r),
                            hausbild(a),
                            Some(a),
                            if welt.taler >= a.taler() { baue(a) } else { Wunsch::Blatt(Some(Blatt::Markt)) },
                        )
                    }
                    _ => (
                        heute(welt, &["Fast geschafft. Ich hab schon mal gefegt.", "Es fehlt nicht mehr viel. Ich üb schon die Rede."]),
                        rang(r),
                        ("lage", "wartet".into()),
                        None,
                        leute,
                    ),
                }
            }
            "kirche" => match welt.kirche() {
                None => (
                    "Reichsstadt darf nur heißen, wer eine große Kirche hat, sagt der Kaiser. Eine kleine, die man groß nennt, gilt nicht. Ich hab gefragt.".into(),
                    rang(r),
                    hausbild(Art::Stadtkirche),
                    Some(Art::Stadtkirche),
                    baue(Art::Stadtkirche),
                ),
                Some(k) => (
                    heute(
                        welt,
                        &[
                            "Die Kirche wächst. Ich geh jeden Tag hin und zeig, wo oben ist.",
                            "An der Kirche klopfen sie von früh bis spät. Ich klopf zu Hause mit, dann merk ich es nicht so.",
                            "Lotrecht sagt, die Kirche wird fertig, wenn sie fertig ist. Dafür nimmt er Geld.",
                        ],
                    ),
                    rang(r),
                    hausbild(Art::Stadtkirche),
                    None,
                    Wunsch::Wahl(Wahl::Bau(k.id)),
                ),
            },
            "winter" => (
                "Wenn alle den Winter satt und warm überstehen, reden wir weiter. Legt Holz und Fisch zurück.".into(),
                rang(r),
                ("zeit", "winter".into()),
                None,
                Wunsch::Blatt(Some(Blatt::Regal)),
            ),
            "froh" => {
                // Straight to the family that sulks most.
                let h = trueb();
                let tu = h.and_then(|h| h.haus).map_or(leute, |b| Wunsch::Wahl(Wahl::Bau(b)));
                (
                    h.map_or("Die Leute maulen.".to_string(), |h| {
                        heute(
                            welt,
                            &[
                                "Bei {f} hängt der Haussegen schief. Er hing noch nie gerade, aber jetzt fällt er.",
                                "Familie {f} grüßt nicht mehr. Schön ruhig, aber schlecht für uns. Schaut nach.",
                                "Bei {f} knallt die Tür. Und noch mal auf, damit es jeder hört. Schaut nach.",
                            ],
                        )
                        .replace("{f}", &h.name)
                    }),
                    rang(r),
                    ("grund", "groll".into()),
                    None,
                    tu,
                )
            }
            "dach" => (
                heute(
                    welt,
                    &[
                        "In der Halle schlafen sie wie die Löffel. Erst brauchen wir Holz, dann kriegt jeder ein eigenes Dach.",
                        "Alle unter einem Dach, und das Dach ist die Burg. Ich lieg neben der Tür. Es zieht.",
                    ],
                ),
                rang(r),
                hausbild(Wohnhaus),
                None,
                leute,
            ),
            "satt" => (
                heute(
                    welt,
                    &[
                        "Da knurrt ein Magen. Meiner auch, aber der andere war lauter. Es muss was auf den Tisch.",
                        "Einer hat heut noch nichts gegessen. Er schaut mein Brot an. Wir brauchen mehr zu essen.",
                    ],
                ),
                rang(r),
                ("grund", "hunger".into()),
                None,
                Wunsch::Blatt(Some(Blatt::Regal)),
            ),
            "warm" => (
                heute(
                    welt,
                    &[
                        "In einer Stube friert jemand, Herrschaft. Holen wir Brennholz. Ich geb den Stuhl her.",
                        "Da friert einer im eigenen Haus. Der Wald steht daneben und schaut zu. Holt Brennholz!",
                    ],
                ),
                rang(r),
                warenbild(Ware::Brennholz),
                None,
                Wunsch::Blatt(Some(Blatt::Regal)),
            ),
            _ => (heute(welt, &["Fast geschafft. Ich hab schon mal gefegt.", "Es fehlt nicht mehr viel. Ich üb schon die Rede."]), rang(r), ("lage", "wartet".into()), None, leute),
        },
        (Some(r), None) => (
            heute(welt, &["Bald sind wir „{r}“. Ich hab schon mein gutes Hemd an.", "Bald heißt es „{r}“. Der Schreiber spitzt schon die Feder. Und den Mund, wegen dem Bier."])
                .replace("{r}", r.name()),
            rang(r),
            ("grund", "fest".into()),
            None,
            Wunsch::Rat,
        ),
        // A town looks further: up, out, and over the fence to the neighbours.
        (None, Some(b)) => {
            let stadt = ("rang", schluessel(welt.rang.name()));
            let zur_burg = Wunsch::Wahl(Wahl::Bau(welt.bauten[0].id));
            match b.was {
                "leute" => (
                    heute(
                        welt,
                        &[
                            "Der Kaiser schreibt, ab {s} Leuten sind wir frei. Wir sind {i}. Baut Häuser, ich üb schon das Freisein.",
                            "{i} Leute! Bei {s} muss mich keiner mehr nach dem Zehnten fragen. Es fehlen nur noch Häuser.",
                        ],
                    )
                    .replace("{s}", &b.soll.to_string())
                    .replace("{i}", &b.ist.to_string()),
                    stadt,
                    hausbild(Wohnhaus),
                    Some(Wohnhaus),
                    baue(Wohnhaus),
                ),
                "burg" => (
                    heute(
                        welt,
                        &["Die Burg ist nicht fertig. Graf Kuno nennt sie einen Stall mit Meinung. Baut weiter!", "An der Burg fehlt noch was. Oben, unten und in der Mitte."],
                    ),
                    stadt,
                    hausbild(Art::Burg),
                    None,
                    zur_burg,
                ),
                "vorhaben" => (
                    heute(welt, &["Uns fehlen große Vorhaben, Herrschaft. In der Burg liegt die Liste.", "{i} von {s} großen Sachen haben wir. Die Nachbarn zählen mit, laut."])
                        .replace("{s}", &b.soll.to_string())
                        .replace("{i}", &b.ist.to_string()),
                    stadt,
                    ("bau", "glockenturm".into()),
                    None,
                    zur_burg,
                ),
                "land" => (
                    heute(
                        welt,
                        &[
                            "{i} von {s} Gebieten gehören uns. Der Rest liegt einfach so herum. Oder es liegt ein Räuber drauf.",
                            "Noch gehört uns nicht das ganze Tal. Ich zeig beim Spazieren trotzdem schon auf alles.",
                        ],
                    )
                    .replace("{s}", &b.soll.to_string())
                    .replace("{i}", &b.ist.to_string()),
                    stadt,
                    ("knopf", "karte".into()),
                    None,
                    Wunsch::Blatt(Some(Blatt::Karte)),
                ),
                _ => (
                    heute(
                        welt,
                        &[
                            "Drei Nachbarn, keiner schreibt zum Geburtstag. Haltet Euer Wort, wenn ihre Boten kommen.",
                            "Helfen wir den Nachbarn, Herrschaft. Sie schicken meine Briefe ungeöffnet zurück.",
                        ],
                    ),
                    stadt,
                    ("grund", "wort".into()),
                    None,
                    zur_burg,
                ),
            }
        }
        _ if welt.rang == regeln::wunsch::Rang::Reichsstadt => (
            heute(
                welt,
                &[
                    "Reichsstadt! Über uns ist jetzt nur noch der Kaiser. Und die Tauben vom Kirchturm.",
                    "Alles läuft. Ich hab einen Mann eingestellt, der nickt, wenn ich was sage.",
                    "Auf unserem Wappen ist jetzt ein Adler. Mein Vorschlag war eine Ente. Die gibt es hier wenigstens.",
                ],
            ),
            ("rang", schluessel(welt.rang.name())),
            ("lage", "genug".into()),
            None,
            Wunsch::Rat,
        ),
        _ => (
            heute(
                welt,
                &[
                    "Freie Stadt! Ich hab dem Kaiser geschrieben, dass er jetzt auch uns fragen muss.",
                    "Alles läuft. Das macht mich nervös.",
                    "Uns gehört das ganze Tal. Ich hab heut jedem Baum einzeln Guten Morgen gesagt.",
                ],
            ),
            ("rang", schluessel(welt.rang.name())),
            ("lage", "genug".into()),
            None,
            Wunsch::Rat,
        ),
    };
    Rat { text, warum, was, art, tu, eilt: false }
}
/// A bench without hands that somebody could be sent to. Where the master has died it stays cold today.
fn leere_stelle(welt: &Welt) -> Option<&regeln::Bau> {
    welt.dorf().find(|m| m.arbeit.is_none() && m.tauglich())?;
    welt.bauten.iter().find(|b| welt.tag() >= b.kalt_bis && matches!(welt.lage(b.id), Lage::KeineHand))
}
/// The next of the big things somebody has in mind, the church aside.
fn grosses(welt: &Welt) -> Option<Art> {
    welt.vorhaben().into_iter().find_map(|v| if let regeln::vorhaben::Vorhaben::Bau(a) = v { Some(a).filter(|a| *a != Art::Stadtkirche) } else { None })
}
/// What pay day takes comes first.
fn uebrig(welt: &Welt) -> i32 {
    welt.taler - welt.eiserne_taler()
}
/// What the cheapest piece of land costs that somebody would sell us.
fn landpreis(welt: &Welt) -> Option<i32> {
    welt.land.gebiete.iter().filter(|g| !g.eigen && g.kauf.is_none() && g.lager.is_none() && g.preis > 0).map(|g| g.preis).min()
}
/// Thalers in the chest warm nobody: as soon as they are there, he knows what for. One big site at a time, two with a full chest.
fn vorhaben(welt: &Welt) -> Option<Rat> {
    let Some(a) = grosses(welt) else { return kirchweih(welt) };
    let baut = welt.bauten.iter().filter(|b| b.art.vorhaben() && !b.fertig() && b.kirche.is_none()).count();
    let platz = 1 + (welt.taler >= regeln::vorhaben::VOLLE_TRUHE) as usize;
    // Where no house fits any more the next piece of land comes first.
    let land = if hat_platz(welt, Art::Wohnhaus) { 0 } else { landpreis(welt).unwrap_or(0) };
    (baut < platz && uebrig(welt) - land >= a.taler()).then(|| neubau(a, false))
}
/// Nothing left to build with it, and the church has had its share: then they shall dance for it.
fn kirchweih(welt: &Welt) -> Option<Rat> {
    use regeln::vorhaben::Vorhaben::Kirchweih;
    let preis = welt.vorhaben_preis(Kirchweih);
    let kirche = welt.kirchenangebot().iter().map(|a| a.1).min().unwrap_or(0);
    if !welt.vorhaben().contains(&Kirchweih) || uebrig(welt) - kirche < 2 * preis {
        return None;
    }
    let text = heute(
        welt,
        &[
            "Die Truhe geht nicht mehr zu. Ich hab mich draufgesetzt. Feiern wir Kirchweih, für {n} Taler, dann passt der Deckel wieder.",
            "Von Talern in der Truhe tanzt keiner. Von Kirchweih schon, und die kostet nur {n}. Ich kann einen Tanz!",
        ],
    )
    .replace("{n}", &preis.to_string());
    Some(Rat { text, warum: ("ware", "taler".into()), was: ("grund", "fest".into()), art: None, tu: Wunsch::Tu(Befehl::Kirchweih), eilt: false })
}
/// The church: an answer for the master when we can pay it, and what his lodge waits for.
fn kirche(welt: &Welt) -> Option<Rat> {
    // The first stone costs little, and only when it lies there do people begin to put something aside. Pay day comes first.
    if welt.kirche().is_none() {
        let geht = welt.vorhaben().contains(&regeln::vorhaben::Vorhaben::Bau(Art::Stadtkirche)) && uebrig(welt) >= Art::Stadtkirche.taler();
        let text = heute(
            welt,
            &[
                "Eine Stadt ohne Kirche ist wie ich ohne Hut. Der Grundstein kostet {n} Taler. Danach sammeln die Leute mit.",
                "Lotrecht steht am Tor und zeichnet Kirchen in den Sand. Für {n} Taler legt er den ersten Stein. Den Rest sparen wir uns zusammen.",
            ],
        )
        .replace("{n}", &Art::Stadtkirche.taler().to_string());
        return geht.then(|| Rat { text, ..neubau(Art::Stadtkirche, false) });
    }
    let b = welt.kirche().filter(|b| !b.fertig() && !b.abriss)?;
    let tu = Wunsch::Wahl(Wahl::Bau(b.id));
    if let Some(preis) = welt.kirchenangebot().iter().map(|a| a.1).min() {
        let reich = welt.taler >= preis;
        let text = if reich {
            heute(
                welt,
                &[
                    "Lotrecht wartet vor der Burg, Herrschaft. Ihr müsst was entscheiden. Ich darf bloß den Plan halten.",
                    "Lotrecht wartet auf eine Antwort. Er hat schon meine Türschwelle nachgemessen. Sie ist schief.",
                ],
            )
            .to_string()
        } else {
            heute(
                welt,
                &[
                    "Lotrecht will {n} Taler, dann baut er weiter. Ich hab ihm Suppe gegeben. Die hat er auch genommen.",
                    "Für die Kirche fehlen Taler. {n} braucht Lotrecht. Verkauft den Händlern was, am besten viel.",
                ],
            )
            .replace("{n}", &preis.to_string())
        };
        return Some(Rat {
            text,
            warum: hausbild(Art::Stadtkirche),
            was: if reich { ("knopf", "frage".into()) } else { ("ware", "taler".into()) },
            art: None,
            tu: if reich { tu } else { Wunsch::Blatt(Some(Blatt::Markt)) },
            eilt: false,
        });
    }
    let Lage::WartetBau(w) = welt.lage(b.id) else { return None };
    let r = abhilfe(welt, w, b.fehlt(w), 2).filter(|_| welt.baustoff_fehlt(b))?;
    Some(Rat { text: dazu(&format!("Die Bauhütte wartet auf {}.", w.name()), &r), ..r })
}
/// The word given to a lord, and what still stands between us and it.
fn auftrag(welt: &Welt) -> Option<Rat> {
    use regeln::herren::Ziel;
    let a = welt.herren.auftrag.as_ref()?;
    let (h, rest) = (a.herr.name(), a.bis.saturating_sub(welt.tag()));
    let wann = if rest == 0 { "heute Abend".to_string() } else { texte::in_tagen(rest) };
    let r = |text: String, was: Zeichen, tu: Wunsch| Some(Rat { text, warum: ("grund", "wort".into()), was, art: None, tu, eilt: false });
    match a.ziel {
        Ziel::Waren(w, n) if a.gebracht < n && welt.bestand(w) == 0 => {
            let hilft = abhilfe(welt, w, n - a.gebracht, 2)?;
            Some(Rat { text: dazu(&format!("{h} wartet auf {}.", w.name()), &hilft), warum: ("grund", "wort".into()), ..hilft })
        }
        Ziel::Waren(..) => None,
        Ziel::Fest if welt.fest <= 0. && !welt.fest_steht_an() => {
            if welt.bestand(Ware::Wein) > 0 {
                return r(format!("{h} kommt {wann} und will ein Fest. Das Fass steht bereit. Ich hab es nur kurz probiert."), ("knopf", "fest".into()), Wunsch::Tu(Befehl::Fest));
            }
            abhilfe(welt, Ware::Wein, 1, 0).map(|x| Rat { text: dazu(&format!("{h} will ein Fest, und wir haben keinen Wein."), &x), warum: ("grund", "wort".into()), ..x })
        }
        Ziel::Fest => None,
        Ziel::Lager(_) => r(
            format!("{h} will das Räuberlager leer sehen. Bis {wann}. Schickt die Wache, ich pass auf die Suppe auf."),
            ("knopf", "wache".into()),
            Wunsch::Blatt(Some(Blatt::Karte)),
        ),
        Ziel::Burg(_) if !welt.bauten.iter().any(|b| b.art.burgteil()) => {
            r(format!("{h} hat auf unsere Burg gewettet. Bis {wann} muss sie größer sein."), hausbild(Art::Burg), Wunsch::Wahl(Wahl::Bau(welt.bauten[0].id)))
        }
        Ziel::Burg(_) => None,
    }
}
/// The wish at the gate and the first step towards it.
pub fn fuer_anliegen(welt: &Welt, a: Anliegen, haushalt: u32) -> Option<Rat> {
    let da = |x: Art| welt.bauten.iter().any(|b| b.art == x);
    match a {
        Anliegen::Dach => welt.eingefuehrt(Art::Wohnhaus).then(|| neubau(Art::Wohnhaus, false)),
        Anliegen::Holz => abhilfe(welt, Ware::Brennholz, 0, 0),
        Anliegen::Essen => [Ware::Fisch, Ware::Brot, Ware::Kohl].into_iter().find_map(|w| abhilfe(welt, w, 12, 1)),
        Anliegen::Speise(w) => abhilfe(welt, w, 4, 2),
        Anliegen::Bier => (welt.eingefuehrt(Art::Taverne) && !da(Art::Taverne)).then(|| neubau(Art::Taverne, false)).or_else(|| abhilfe(welt, Ware::Bier, 0, 2)),
        Anliegen::Tuch => abhilfe(welt, Ware::Tuch, 2, 0),
        Anliegen::Werkzeug => abhilfe(welt, Ware::Werkzeug, 2, 2),
        Anliegen::Wache => (welt.eingefuehrt(Art::Wachturm) && !da(Art::Wachturm)).then(|| neubau(Art::Wachturm, false)),
        // The path before that very door lights up.
        Anliegen::Weg => {
            let b = welt.haushalt(haushalt).and_then(|h| h.haus).and_then(|id| welt.bau(id))?;
            welt.eingefuehrt(Art::Weg).then(|| Rat { was: ("bau", "kiesweg".into()), tu: Wunsch::BauHier(Art::Weg, b.tuer()), ..neubau(Art::Weg, false) })
        }
        Anliegen::Fest if welt.bestand(Ware::Wein) > 0 => {
            Some(Rat { text: String::new(), warum: warenbild(Ware::Wein), was: ("knopf", "fest".into()), art: None, tu: Wunsch::Tu(Befehl::Fest), eilt: false })
        }
        Anliegen::Fest => abhilfe(welt, Ware::Wein, 1, 0),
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
        assert!(abend.text.contains("aber zeigen") || abend.text.contains("Idee") || abend.text.contains("wachen sie auf"), "{}", abend.text);
        assert!(!abend.text.contains("Guten Morgen"), "{}", abend.text);
        let a = tag.art.unwrap();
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
        assert!(t.contains(&(k - 1).to_string()) && !t.contains("Vorrat ist da") && !t.contains("Es liegt im Lager"), "{t}");
        w.bauten[0].lager[x] = k;
        let t = texte::baustelle(&w, Some(Art::Wohnhaus)).unwrap();
        assert!(!t.contains("nur"), "{t}");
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
    /// An oven that finds no wall at the mill leans on the house of the craftsmen. Nobody builds a second mill for it.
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
        while let Some(&(ort, dreh)) = w.anbauplaetze(Backstube).first() {
            w.stelle_hin(Schmiede, ort, dreh);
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
