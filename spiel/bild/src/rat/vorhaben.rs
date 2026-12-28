//! The large plans: rank, land, road, church, and what somebody asks for.
use super::*;

/// Somebody waits at the gate, or at the fire while there is none, and he has seen it all before.
pub(super) fn bittsteller(welt: &Welt, b: &regeln::wunsch::Bitte) -> String {
    use regeln::wunsch::Anliegen::*;
    let was = match b.was {
        Dach => "ein Wohnhaus",
        Holz => "das Brennholz",
        Essen | Speise(_) => "das Essen",
        Bier => "das Bier",
        Tuch => "ein neues Gewand",
        Werkzeug => "das Werkzeug",
        Wache => "die Wache",
        Weg => "einen Weg vor dem Haus",
        Fest => "ein Fest",
    };
    let worte: &[&str] = if b.mal > 0 {
        &[
            "{n} bittet noch einmal um {was}. Was darf ich denn diesmal ausrichten?",
            "{n} wartet schon eine ganze Weile {wo} und möchte Euch noch einmal um {was} bitten.",
            "{n} ist wieder {wo}, weil es noch immer um {was} geht. Habt Ihr kurz Zeit?",
            "{n} fragt noch mal nach, ob Ihr {was} zusagt. Was soll ich ausrichten?",
            "{n} bittet wieder um {was}. Könnt Ihr Euch die Bitte noch einmal anhören?",
        ]
    } else {
        &[
            "{n} wartet {wo} und möchte Euch um {was} bitten. Habt Ihr einen Augenblick Zeit?",
            "{n} hat sich extra fein gemacht, um Euch um {was} zu bitten.",
            "{n} wartet {wo} und bittet um {was}. Soll ich Euch hinführen?",
            "Hättet Ihr kurz Zeit für {n}? Es geht um {was}.",
            "{Wo} hofft {n} auf ein gutes Wort von Euch, es geht um {was}.",
            "{n} möchte lieber selbst mit Euch über {was} sprechen. Darf ich Euch die Bitte zeigen?",
            "Ich hab {n} versprochen, Euch gleich zu fragen, ob Ihr die Bitte um {was} erfüllen könnt.",
            "Hört Euch doch mal an, warum {n} so viel an der Bitte um {was} liegt.",
            "{n} bittet um {was} und würde gern wissen, wie Ihr Euch entscheidet.",
            "{n} wartet {wo} und bittet um {was}. Was soll ich denn ausrichten?",
            "Ehe ich’s wieder vergesse, {n} wollte Euch um {was} bitten.",
            "{n} wartet {wo} auf Eure Antwort, ob Ihr die Bitte um {was} erfüllen könnt.",
        ]
    };
    let wo = if welt.lagerplatz() { "am Feuer" } else { "am Tor" };
    texte::fassung(b.id as u64, worte).replace("{wo}", wo).replace("{Wo}", if welt.lagerplatz() { "Am Feuer" } else { "Am Tor" }).replace("{n}", &b.name).replace("{was}", was)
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
                    "Legt die Hauptstraße vom Burgtor über den Markt bis zum Lager an.",
                    "Ich würd die Hauptstraße vom Tor über den Markt bis zum Lager führen.",
                    "Könnt Ihr den Weg vom Tor über den Markt bis zum Lager zur Hauptstraße machen?",
                ],
            ),
        )
    } else {
        (stein >= v.kosten[Ware::Stein] + 12, "Wie wär’s, wenn wir die Hauptstraße endlich pflastern ließen?".to_string())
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
    let grund = format!("Für „{}“ brauchen wir noch Stein für die Hauptstraße.", rang.name());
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
            "Wollen wir für {n} Taler Kirchweih feiern? Ich freu mich schon seit der Grundsteinlegung darauf.",
            "Die Kirchweih kostet uns {n} Taler. Darf ich mich schon auf den ersten Tanz freuen?",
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
                "Sucht der Stadtkirche einen schönen Platz aus, den Grundstein gibt’s für {n} Taler.",
                "Lotrecht würde für {n} Taler den Grundstein zur Stadtkirche legen. Wo soll sie denn stehen?",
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
                    "Lotrecht möchte wissen, wie er weiterbauen soll. Entscheidet das bitte an der Stadtkirche.",
                    "Könnt Ihr Lotrecht an der Stadtkirche sagen, wie er weiterbauen soll?",
                ],
            )
            .to_string()
        } else {
            heute(
                welt,
                &[
                    "Lotrecht braucht {n} Taler zum Weiterbauen. Was können wir denn auf dem Markt verkaufen?",
                    "Zum Weiterbauen an der Kirche brauchen wir {n} Taler. Verkauft den Händlern was.",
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
    Some(Rat { text: dazu(&format!("Auf der Kirchenbaustelle fehlt uns {}.", w.name()), &r), ..r })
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
                return r(format!("{h} erwartet {wann} ein Fest. Der Wein ist schon da, wollen wir gleich eins ansetzen?"), ("knopf", "fest".into()), Wunsch::Tu(Befehl::Fest));
            }
            abhilfe(welt, Ware::Wein, 1, 0).map(|x| Rat { text: dazu(&format!("{h} will ein Fest, und wir haben keinen Wein."), &x), warum: ("grund", "wort".into()), ..x })
        }
        Ziel::Fest => None,
        Ziel::Lager(_) => {
            r(format!("Für {h} soll das Räuberlager {wann} geräumt sein. Schickt die Wache über die Karte hin."), ("knopf", "wache".into()), Wunsch::Blatt(Some(Blatt::Karte)))
        }
        Ziel::Burg(_) if !welt.bauten.iter().any(|b| b.art.burgteil()) => {
            r(format!("{h} will {wann} eine größere Burg sehen. Lasst die Steinmetze ran."), hausbild(Art::Burg), Wunsch::Wahl(Wahl::Bau(welt.bauten[0].id)))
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
