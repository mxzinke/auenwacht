//! The pages about goods: where they come from, where they go, what they are worth.
use super::*;

/// One piece of work: what goes in, how long it takes one pair of hands, what comes out.
pub(super) fn rezeptreihe((d, ein, aus): Rezept) -> Vec<Stueck> {
    let mut v = vec![];
    for (k, &(x, n)) in ein.iter().enumerate() {
        if k > 0 {
            v.push(Plus);
        }
        v.push(w(x, n));
    }
    if d > 0. {
        v.push(dauer(d));
    }
    v.push(Pfeil);
    v.extend(aus.iter().map(|&(x, n)| w(x, if n > 0 { n.to_string() } else { String::new() })));
    v
}
/// The way of a good up to here: from field, forest or rock through every workshop.
pub fn herkunft(x: Ware) -> Vec<Stueck> {
    let Some(a) = x.woher().next() else {
        return x.haendler().map(|g| t(T::Haendler(g))).chain([Pfeil, w(x, "")]).collect();
    };
    let r = a.arbeiten().into_iter().find(|r| r.2.iter().any(|y| y.0 == x)).unwrap_or((0., &[], &[]));
    let mut v = r.1.first().map_or(vec![], |&(y, _)| {
        let mut v = herkunft(y);
        v.push(Pfeil);
        v
    });
    // Other ways are the same good from somebody else.
    v.extend([b(a), Pfeil, w(x, "")]);
    v
}
/// And on from here, one way for each use, until it is used up.
pub fn verbleib(x: Ware) -> Vec<Vec<Stueck>> {
    let mut wege = vec![];
    for a in x.wohin() {
        // With and without hops, grain and firewood lead to the same beer.
        let mut gesehen = vec![];
        for r in a.arbeiten().into_iter().filter(|r| r.1.iter().any(|y| y.0 == x)) {
            for &(aus, _) in r.2 {
                if gesehen.contains(&aus) {
                    continue;
                }
                gesehen.push(aus);
                let mut weiter = verbleib(aus);
                // Where the ways part, its own page goes on.
                if weiter.len() > 1 {
                    weiter.clear();
                }
                let kopf = || vec![Pfeil, b(a), Pfeil, w(aus, "")];
                if weiter.is_empty() {
                    wege.push(kopf());
                }
                for rest in weiter {
                    wege.push(kopf().into_iter().chain(rest).collect());
                }
            }
        }
    }
    let ziel = match x {
        _ if x.essbar() => vec![T::Essen],
        Ware::Brennholz | Ware::Kohle => vec![T::Waerme],
        Ware::Tuch => vec![T::Waerme, T::Laune],
        Ware::Bier => vec![T::Laune],
        Ware::Wein => vec![T::Feste],
        Ware::Waffen => vec![T::Wachen],
        Ware::Werkzeug => vec![T::Betrieb],
        _ => vec![],
    };
    if !ziel.is_empty() {
        let durch = (x == Ware::Bier).then_some([Pfeil, b(Art::Taverne)]);
        wege.push(durch.into_iter().flatten().chain([Pfeil]).chain(ziel.into_iter().map(t)).collect());
    }
    wege
}
pub(super) fn ware(x: Ware) -> Eintrag {
    let mut reihen = vec![];
    if x.woher().next().is_some() {
        reihen.push(reihe("Woher", herkunft(x)));
    } else {
        reihen.push(reihe("Woher", x.haendler().map(|g| t(T::Haendler(g))).chain([Pfeil, w(x, "")]).collect()));
    }
    let wege = verbleib(x);
    if !wege.is_empty() {
        let mut v = vec![];
        for (k, weg) in wege.into_iter().enumerate() {
            if k > 0 {
                v.push(Zeile);
            }
            v.push(w(x, ""));
            v.extend(weg);
        }
        reihen.push(reihe("Wohin", v));
    }
    let bauten: Vec<_> = x.verbaut_in().map(|a| zu(Seite::Bau(a), a.plan().preis.iter().find(|p| p.0 == x).map_or(0, |p| p.1))).collect();
    if x == Ware::Glas {
        reihen.push(reihe("Steckt in", vec![b(Art::Stadtkirche)]));
    } else if !bauten.is_empty() {
        reihen.push(reihe("Steckt in", bauten));
    }
    let mut preis = vec![];
    if x.haendler().next().is_some() {
        preis.extend([taler(x.wert() + 1), wort("kaufen bei")].into_iter().chain(x.haendler().map(|g| t(T::Haendler(g)))));
    }
    if x.kaeufer().next().is_some() {
        if !preis.is_empty() {
            preis.push(Zeile);
        }
        preis.extend([taler(x.wert()), wort("verkaufen an")].into_iter().chain(x.kaeufer().map(|g| t(T::Haendler(g)))));
    }
    reihen.push(reihe("Preis", preis));
    reihen.push(reihe(
        "Auf einmal",
        vec![
            Bild(z("knopf", "schuh"), x.last().to_string(), "So viel trägt einer"),
            zu(Seite::Bau(Art::Karrenschuppen), fuhrlast(x, false)),
            zu(Seite::Bau(Art::Ochsenstall), fuhrlast(x, true)),
        ],
    ));
    if x == Ware::Werkzeug {
        let mut arten: Vec<_> = Art::ALLE.into_iter().filter_map(|a| a.abnutzung().map(|n| (a, (1. / n).round() as u32))).collect();
        arten.sort_by_key(|x| x.1);
        let mut v: Vec<_> = arten.into_iter().map(|(a, n)| zu(Seite::Bau(a), n)).collect();
        v.push(wort("mal arbeiten"));
        reihen.push(reihe("Reicht für", v));
    }
    if let Some(n) = x.haltbar() {
        reihen.push(reihe(
            "Hält",
            vec![Bild(z("lage", "wartet"), format!("ab der {n}. Nacht verdirbt 1 von {VERDIRBT}"), "In jeder weiteren Nacht wieder"), Zeile, b(Art::Keller), wort("hier nie")],
        ));
    }
    let text = match x {
        Ware::Stamm => format!(
            "Kommt nur vom Holzfäller. Einer trägt einen einzigen Stamm. Karren und Ochsen lohnen sich also zuerst im Wald. Bei {STAPEL} Stämmen im Hof fällt der Holzfäller nichts mehr, bis jemand abholt."
        ),
        Ware::Brennholz => format!(
            "Aus einem Stamm werden {}. Jede Familie heizt damit, auch Schmiede und Brauhaus brauchen es. Im Winter verbrennt ein Haus rund {}-mal so viel wie im Sommer.",
            SPALTEN.1,
            (HEIZT[3] / HEIZT[1]).round()
        ),
        Ware::Bretter => {
            "Fast jedes Haus braucht Bretter, und jedes angekokelte auch. Verkaufen lassen sie sich an drei von vier Händlern. Die Baustellen holen sich zuerst, was sie brauchen."
                .into()
        }
        Ware::Stein => format!("Für Mühle, Werkstätten, Straßen und Mauern. Einer trägt nur einen Stein. Bei {STAPEL} Steinen im Hof macht der Steinbruch Pause."),
        Ware::Korn => "Geerntet wird einmal im Jahr. Das muss für Mühle und Brauhaus bis zur nächsten Ernte reichen. Bier und Brot nehmen sich gegenseitig das Korn weg.".into(),
        Ware::Mehl => "Nur ein Zwischenschritt: Essen kann man es nicht. Im Freien verdirbt es nach einem Tag, im Lager nie.".into(),
        Ware::Brot => format!("Eine Ladung macht {JE_LAST:.0} Leute satt. Bei mehr als einem Tag Vorrat lohnt sich ein Keller."),
        Ware::Kohl => format!("Wächst in den Gärten der Wohnhäuser, bis {BEET} im Jahr und Haus. Er verdirbt nie und ist damit der einfachste Wintervorrat."),
        Ware::Fisch => "Gibt es das ganze Jahr, im Winter weniger. Was ihr nicht gleich esst, gehört in den Keller oder ins Salz.".into(),
        Ware::Salzfisch => "Verdirbt nie. Auf den Tisch kommt er zuletzt, denn gegessen wird zuerst, was schnell schlecht wird. Räuber mögen ihn auch.".into(),
        Ware::Hopfen => {
            "Ein Korb Hopfen bringt ein Fass Bier mehr. War der letzte Sud mit Hopfen, zahlen Händler einen Taler mehr pro Fass. Das Dorf legt nach den letzten Suden Hopfen bis zur Septemberernte zurück. Den Rest kaufen die Händler.".into()
        }
        Ware::Bier => "Bier gibt es nur in der Taverne. Es hebt die Laune für ein paar Tage. Ab dem Rang „Dorf“ drückt fehlendes Bier die Stimmung.".into(),
        Ware::Wolle => "Braucht im Dorf niemand. Sie ist zum Verkaufen da, am besten an die Tuchhändlerin.".into(),
        Ware::Eisen => "Aus dem Stollen, wenn darunter eine Eisenader liegt, sonst vom Händler. Der Schmied macht daraus Werkzeug oder Waffen.".into(),
        Ware::Werkzeug => format!(
            "Beim Arbeiten wird das Werkzeug langsam stumpf, dann holen sich die Leute ein neues. Hat das Dorf schon einmal Werkzeug gemacht und fehlt es nun, dauert dort alles {}-mal so lange. Zum Fahren und Wachen braucht niemand welches.",
            komma(STUMPF)
        ),
        Ware::Waffen => "Jede Wache braucht eine Waffe. Am Turm bestellst du eine zweite als Rüstung. Ohne Spieß bleiben die Fäuste.".into(),
        Ware::Salz => "Macht hier niemand. Der Händler bringt es mit, sobald es knapp wird.".into(),
        Ware::Tuch => {
            format!("Macht hier niemand. Eine Familie in neuem Tuch heizt nur halb so viel und freut sich {} Tage lang darüber. Ab 60 Leuten murren die ohne.", regeln::JAHRESZEIT)
        }
        Ware::Wein => "Ein Fass reicht fürs Weinfest unter Dorfleben. Die Händler zahlen mehr als für Bier. Einem Nachbarn kannst du mit dem Boten ein Fass schenken.".into(),
        Ware::Kohle => "Brennt dreimal so lange wie Brennholz. Kommt nur aus einer Kohlenader.".into(),
        Ware::Glas => "Nur für die Fenster der Stadtkirche. Der Händler bringt es mit, wenn die Baustelle es braucht.".into(),
    };
    let wendelin = match x {
        Ware::Stamm => "Zu zweit trägt man ihn leichter. Man muss sich nur einig sein, wohin.",
        Ware::Brennholz => "Seit ich im Dunkeln meinen Hocker verheizt hab, mach ich vorm Nachlegen Licht.",
        Ware::Bretter => "Ein Brett war mal so schön gerade, das hätt ich am liebsten behalten.",
        Ware::Stein => "Weil die Steine beim Schleppen nie klagen, jammer ich für sie gleich mit.",
        Ware::Korn => "Über die Frage, ob wir Brot oder Bier aus dem Korn machen, hab ich schon Ehen scheitern sehen.",
        Ware::Mehl => "Einmal geniest, und zwei Tage lang hat man mich für meinen Großvater gehalten.",
        Ware::Brot => "Die Kruste ist das Beste. Das Innere ist nur da, damit sie nicht umfällt.",
        Ware::Fisch => "Ich mach beim Essen die Augen zu, weil mich der Fisch bis zum letzten Bissen anschaut.",
        Ware::Salzfisch => "Den Salzfisch von meinem Vorgänger hab ich schon so lang, dass wir einander morgens grüßen.",
        Ware::Kohl => "Zum Kohl sag ich nichts mehr, der meldet sich nach dem Essen schon von selber.",
        Ware::Hopfen => "Wenn ich abends vom Pflücken heimkomme, riechen mir noch beim Essen die Hände nach Hopfen.",
        Ware::Bier => "Aus demselben Korn wie Brot, nur mit besserer Laune.",
        Ware::Wolle => "Kratzt. Das Schaf sagt nie, ob es das vorher wusste.",
        Ware::Eisen => "Beim Draufbeißen hab ich gemerkt, dass das Eisen echt ist. Habt Ihr meinen Zahn gesehen?",
        Ware::Werkzeug => "Wem hab ich den Hammer geliehen? Der Schmied sucht ihn.",
        Ware::Waffen => "Bitte mit dem spitzen Ende zu den anderen. Man muss es dazusagen.",
        Ware::Salz => "Ein Sack Salz, und plötzlich ist jeder in der Familie Koch.",
        Ware::Tuch => "Ich bin schon der dritte Herr in diesem Rock, und manchmal glaub ich, der zweite steckt noch mit drin.",
        Ware::Wein => "Wenn ich am Becher schnuppere und „Südhang“ sage, fragt zum Glück keiner weiter.",
        Ware::Kohle => "Man fasst sie einmal an, und die ganze Woche weiß jeder, wo man sich gekratzt hat.",
        Ware::Glas => "Das ist Glas? Ich bin schon dreimal dagegengelaufen und hab mich jedes Mal entschuldigt.",
    };
    Eintrag { titel: x.name().into(), kurz: String::new(), ab: None, reihen, text, wendelin: wendelin.into() }
}
pub(super) fn preisreihe(preis: &[(Ware, u16)], tal: i32) -> Vec<Stueck> {
    let mut v: Vec<_> = preis.iter().map(|&(x, n)| w(x, n)).collect();
    if tal > 0 {
        v.push(taler(tal));
    }
    v
}
