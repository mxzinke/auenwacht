//! The large plans: rank, land, road, church, and what somebody asks for.
use super::*;

/// Somebody waits at the gate, and he has seen it all before.
pub(super) fn bittsteller(b: &regeln::wunsch::Bitte) -> String {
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
/// The main street, once there is a market to lead to and stone to spare: gravel first, paving when we can afford it.
pub(super) fn hauptstrasse(welt: &Welt, sowieso: bool) -> Option<Rat> {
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
pub(super) fn hindernis(welt: &Welt) -> Option<regeln::wunsch::Bedingung> {
    let mut v: Vec<_> = welt.bedingungen().into_iter().filter(|b| b.ist < b.soll).collect();
    let teil = |b: &regeln::wunsch::Bedingung| b.ist / b.soll;
    let erste = v.first().map(teil)?;
    let i = v.iter().position(|b| matches!(b.was, "strasse" | "ring" | "vorhaben") && teil(b) < erste).unwrap_or(0);
    Some(v.swap_remove(i))
}
/// The road to the next rank wants stone, and there is none: that comes before everything one could buy instead.
pub(super) fn haelt_auf(welt: &Welt) -> Option<Rat> {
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
/// The next of the big things somebody has in mind, the church aside.
pub(super) fn grosses(welt: &Welt) -> Option<Art> {
    welt.vorhaben().into_iter().find_map(|v| if let regeln::vorhaben::Vorhaben::Bau(a) = v { Some(a).filter(|a| *a != Art::Stadtkirche) } else { None })
}
/// What pay day takes comes first.
pub(super) fn uebrig(welt: &Welt) -> i32 {
    welt.taler - welt.eiserne_taler()
}
/// What the cheapest piece of land costs that somebody would sell us.
pub(super) fn landpreis(welt: &Welt) -> Option<i32> {
    welt.land.gebiete.iter().filter(|g| !g.eigen && g.kauf.is_none() && g.lager.is_none() && g.preis > 0).map(|g| g.preis).min()
}
/// Thalers in the chest warm nobody: as soon as they are there, he knows what for. One big site at a time, two with a full chest.
pub(super) fn vorhaben(welt: &Welt) -> Option<Rat> {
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
pub(super) fn kirche(welt: &Welt) -> Option<Rat> {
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
pub(super) fn auftrag(welt: &Welt) -> Option<Rat> {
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
