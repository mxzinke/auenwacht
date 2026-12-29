//! The pages about houses and ranks.
use super::*;

fn bauzeit(muehe: f32) -> Vec<Stueck> {
    let mit = |sek: f32, wer: &str| Bild(z("zeit", "sonnenuhr"), format!("{} {wer}", uhr(sek)), "So lange dauert es, gemessen an der Sonnenuhr");
    vec![mit(muehe, "allein"), mit(muehe / 4., "zu viert")]
}
pub(super) fn bau(a: Art) -> Eintrag {
    use Art::*;
    let p = a.plan();
    let mut reihen = vec![];
    let mut arbeit = vec![];
    for r in a.arbeiten() {
        if !arbeit.is_empty() {
            arbeit.push(Zeile);
        }
        if a == Acker {
            // From the poorest to the best soil.
            let [arm, gut] = [KARG, SATT].map(|x| (GARBEN * x).round());
            arbeit.extend([Bild(z("zeit", "herbst"), String::new(), "Einmal im Jahr, im Herbst"), Pfeil, w(Ware::Korn, format!("{arm} bis {gut}"))]);
            continue;
        }
        if a == Weide {
            arbeit.push(Bild(z("zeit", "fruehling"), String::new(), "Einmal im Jahr, im Mai"));
        }
        if a == Kelter {
            arbeit.extend([b(Weinberg), Pfeil, Bild(z("zeit", "fruehling"), String::new(), "Im März"), Pfeil, w(Ware::Wein, "")]);
            continue;
        }
        if a == Hopfengarten {
            let [arm, gut] = regeln::not::DOLDEN;
            arbeit.extend([Bild(z("zeit", "herbst"), String::new(), "Einmal im Jahr, im September"), Pfeil, w(Ware::Hopfen, format!("{arm} bis {gut}"))]);
            continue;
        }
        if a == Wohnhaus {
            arbeit.push(Bild(z("zeit", "herbst"), String::new(), "Einmal im Jahr, im Herbst"));
        }
        if a == Holzfaeller && r.1.is_empty() {
            arbeit.push(t(T::Wald));
        }
        if a == Stollen {
            arbeit.push(t(T::Adern));
        }
        arbeit.extend(rezeptreihe(r));
    }
    if !arbeit.is_empty() {
        reihen.push(reihe(if a == Wohnhaus { "Garten" } else { "Arbeit" }, arbeit));
    }
    if a == Wohnhaus {
        reihen.push(reihe("Darin", vec![leute("3 bis 5")]));
    }
    if matches!(p.weise, Weise::Fuhre) {
        let ochse = a == Ochsenstall;
        reihen.push(reihe("Trägt", [Ware::Stamm, Ware::Bretter, Ware::Brot].map(|x| w(x, fuhrlast(x, ochse))).into()));
    }
    match a {
        Weg => {
            for d in [Decke::Kies, Decke::Pflaster] {
                let i = d as usize;
                reihen.push(reihe(
                    ["Kies", "Pflaster"][i],
                    vec![Bild(z("bau", ["kiesweg", "pflaster"][i]), String::new(), ["Kies", "Pflaster"][i]), w(Ware::Stein, 1), wort(format!("je {:.0} m", JE_STEIN[i]))],
                ));
            }
            reihen.push(reihe("Schneller", vec![t(T::Strassen)]));
        }
        Mauer | Tor | Eckturm => {
            for s in 0..=regeln::ring::hoechste(a) {
                let Some((preis, muehe)) = regeln::ring::kosten(a, s) else { continue };
                let mut v = preisreihe(preis, 0);
                v.push(bauzeit(muehe).remove(0));
                reihen.push(reihe(["Aus Holz", "Aus Stein", "Wehrgang"][s as usize], v));
            }
        }
        Stadtkirche => reihen.extend(kirche()),
        Burg => reihen.push(reihe("Ausbau", Art::BURG.map(b).into())),
        _ => {
            let mut v = preisreihe(p.preis, a.taler());
            v.extend(bauzeit(p.muehe));
            reihen.push(reihe("Bau", v));
        }
    }
    if a.anbau() {
        reihen.push(reihe("Steht an", p.an.iter().map(|&x| b(x)).collect()));
    }
    let an: Vec<_> = Art::ALLE.into_iter().filter(|x| x.plan().an.contains(&a)).map(b).collect();
    if !an.is_empty() {
        reihen.push(reihe("Anbauten", an));
    }
    if a.lager() || matches!(a, Taverne | Wohnhaus) {
        reihen.push(reihe("Platz für", vec![Bild(z("lage", "voll"), format!("{} Ladungen", a.platz()), "So viel passt hinein")]));
    }
    if a == Weide {
        reihen.push(reihe("Mehr Wolle", vec![t(T::Bulle), Pfeil, w(Ware::Wolle, bulle::WOLLE)]));
    }
    if a == Gaestehaus {
        let [pilger, bote, haendler] = gasthaus::BETT;
        reihen.push(reihe(
            "Zahlen",
            vec![
                Bild(z("gesicht", "fremd_pilger"), String::new(), "Pilger"),
                Klebt,
                taler(pilger),
                Bild(z("gesicht", "fremd_bote"), String::new(), "Boten und Reisende"),
                Klebt,
                taler(bote),
                Bild(z("gesicht", texte::gastbild(Gast::Kraemer)), String::new(), "Händler"),
                Klebt,
                taler(haendler),
                Zeile,
                Bild(z("grund", "satt"), String::new(), "Abendbrot"),
                Klebt,
                taler(format!("+{}", gasthaus::ZEHRUNG)),
                wort("mit Abendbrot"),
            ],
        ));
        reihen.push(reihe("Mehr Gäste", vec![t(T::Strassen), b(Glockenturm), b(Stadtkirche), t(T::Meister)]));
    }
    // Several goods at their work go the same ways: a click leads to whatever helps or hinders.
    let mut schneller: Vec<Stueck> = match a {
        Backstube | Braukeller => vec![b(Brunnenhaus), w(Ware::Werkzeug, "")],
        // The smith never waits for a tool: he makes his own as he goes.
        Schmiede => vec![t(T::Laune)],
        _ if a.abnutzung().is_some() => vec![w(Ware::Werkzeug, ""), t(T::Laune)],
        Karrenschuppen | Ochsenstall => vec![t(T::Laune)],
        Brunnenhaus => vec![b(Backstube), b(Braukeller), t(T::Not)],
        Glockenturm | Marktkreuz => vec![t(T::Preise), t(T::Markttag)],
        Wachturm => vec![w(Ware::Waffen, ""), t(T::Wachen)],
        Taverne => vec![w(Ware::Bier, ""), t(T::Laune)],
        Gaestehaus => vec![t(T::Markttag)],
        Marktplatz | Gaestekammer => vec![t(T::Markttag), t(T::Zuzug)],
        Vorposten => vec![t(T::Gebiete)],
        Mauer | Tor | Eckturm => vec![t(T::Ring), t(T::Raeuber), t(T::Diebe)],
        Bergfried | Palas | Rundtuerme | Stadtburg => vec![t(T::Raeuber), b(Burg)],
        Burg => vec![t(T::Bitten), t(T::Vorhaben)],
        Lager | Keller => vec![t(T::Lagern), t(T::Diebe)],
        Wohnhaus => vec![t(T::Zuzug), t(T::Essen), t(T::Waerme)],
        _ => vec![],
    };
    // Who works there and what makes them quicker is one line, right below the work itself.
    let mit = p.haende > 0 && !matches!(a, Wachturm | Taverne | Gaestehaus);
    if !schneller.is_empty() && !mit {
        reihen.push(reihe("Siehe auch", std::mem::take(&mut schneller)));
    }
    if p.haende > 0 {
        let mut v = vec![leute(p.haende)];
        if mit {
            v.push(wort("schneller mit"));
            v.append(&mut schneller);
        }
        let da = reihen.iter().position(|r| r.was == "Arbeit").map_or(0, |i| i + 1);
        reihen.insert(da, reihe("Stellen", v));
    }
    let viertel = |x: f32| prozent(1. - x);
    let text = match a {
        Burg => format!("Wähle die Burg in der Leiste und setze sie auf freien, trockenen Boden. Die Zelte am Feuer bleiben, bis die Burg steht. Mit Holz steht bald ihr erster Turm, für die Mauern brauchst du Stein. Familien ohne Haus schlafen dann in der Burghalle. Klick auf die Burg für Bitten, Vorhaben und Ausbau. Jede Stufe bringt {BURGKELLER} Lagerplätze. Bis zum Baubeginn kannst du den Ausbau absagen."),
        Lager => "Hierhin kommt, was übrig ist, und hier holt jeder, was er braucht. Kurze Wege zählen: Bau das Lager neben die Werkstätten. Ist es übervoll, lockt das Diebe.".into(),
        Wohnhaus => "Jedes Haus nimmt eine Familie auf. Ein leeres Haus ist die Einladung für die nächste. Im Garten wächst Kohl, geerntet wird im Herbst.".into(),
        Forsthuette => format!("Allein tut sie nichts. Sie trägt bis zu {ANBAUTEN} Anbauten, und die machen die Arbeit. Bau sie an den Waldrand."),
        Uferhaus => format!("Allein tut es nichts. Es muss nah am Wasser stehen und trägt bis zu {ANBAUTEN} Anbauten."),
        Bauernhof => format!("Acker und Weide dürfen überall auf deinem Land liegen. Nah am Hof müssen deine Leute aber weniger laufen. Zusammen mit Stall und Hopfengarten gehören bis zu {ANBAUTEN} davon zu einem Hof."),
        Berghuette => format!("Allein tut sie nichts. Sie muss nah an Fels oder an einer Ader stehen und trägt bis zu {ANBAUTEN} Anbauten."),
        Handwerkerhaus => format!("Allein tut es nichts. Bis zu {ANBAUTEN} Werkstätten lehnen sich daran."),
        Holzfaeller => format!("Fällt Bäume im Umkreis von {REVIER:.0} m und hackt Brennholz, je nachdem, was gerade fehlt. Den Kreis ziehst du mit der Maus in einen anderen Wald. Liegen {STAPEL} Stämme im Hof, wartet er, bis jemand abholt."),
        Saege => "Sie braucht Stämme vom Holzfäller. Steht sie auf „bei Bedarf“, hört sie auf, sobald genug Bretter da sind, und lässt dir das Holz.".into(),
        Foerster => format!("Setzt junge Bäume, zuerst wo gefällt wurde. Nach etwa {:.0} Tagen sind sie groß genug für die Axt.", ((regeln::land::REIF - regeln::land::SETZLING) / regeln::land::ZUWACHS).round()),
        Fischer => format!("Zwei Leute angeln vom Steg, ein Korb fasst drei Fische. Auf dem Eis hacken sie sich ein Loch. Dort dauert es {}-mal so lange.", komma(WINTERGEDULD)),
        Salzerei => "Macht aus Fisch etwas, das nie verdirbt. Salz gibt es nur vom Händler. Wir sagen ihm Bescheid, wenn es knapp wird.".into(),
        Acker => format!("Gesät wird im Frühling bis {} und dann wieder im Herbst. Auf einem neuen Acker geht es noch bis {}. Herbstsaat ist schon {} reif, alles andere {}. Was im Winter noch steht, ist verloren. Wie viel wächst, hängt vom Boden ab.", am(SAATSCHLUSS), am(SAATSCHLUSS + 1), am(ROGGEN), am(ERNTE)),
        Weide => format!("Im Mai scheren wir die Schafe. Das gibt {SCHUR} Wolle. Dann wächst sie wieder nach."),
        Ochsenstall => "Ein Ochse mit Wagen schleppt vor allem Schweres: Stämme, Stein und Korn. Auf fester Straße geht es noch einmal deutlich schneller.".into(),
        Steinbruch => format!("Muss am Fels stehen. Der Fels geht nie aus. Liegen {STAPEL} Steine im Hof, wartet er, bis jemand abholt."),
        Stollen => "Muss auf einer Ader stehen. Die Ader bestimmt, ob Eisen oder Kohle herauskommt. Ist sie leer, ist Schluss: Dann reiß ihn ab und nimm das Holz mit.".into(),
        Muehle => "Ein Müller mahlt Korn, eines nach dem anderen. Eine Backstube darf direkt an die Mühle gebaut werden. Das spart den Weg.".into(),
        Backstube => format!("Der Bäcker fängt schon um {BACKZEIT:.0} Uhr an und hört früher auf, wenn genug Brot da ist. Mit einem Brunnenhaus im Dorf ist er {} schneller.", viertel(AM_BRUNNEN)),
        Schmiede => "Werkzeug oder Waffen stellst du am Haus ein. Fehlt der Wache etwas und liegen mindestens zwei Werkzeuge bereit, macht der Schmied von selbst Waffen.".into(),
        Weinberg => "Je grüner der Hang, desto mehr trägt er. Am besten ist der Südhang. Im Osten und Westen reicht es nur für wenige Fässer. Im Frühjahr schneiden die Leute die Reben. Der erste Herbst bringt noch nichts, der zweite wenig. Sonne hilft, Frost und viel Regen schaden.".into(),
        Kelter => format!("Bau die Kelter höchstens {:.0} m vom Weinberg entfernt. Im Oktober helfen alle, die Zeit haben, bei der Lese. Sie tragen die Trauben zur Kelter und treten sie dort. Im März ist der Wein fertig.", Kelter.plan().weit),
        Hopfengarten => "Auf gutem Boden wächst mehr Hopfen. Der Brauer oder die Leute von Acker und Weide pflegen die Ranken im Frühjahr und pflücken im September. Ohne Pflege fällt die Ernte kleiner aus. Was im Oktober noch hängt, ist verloren.".into(),
        Braukeller => format!("Der Brauer nimmt Hopfen, sobald welcher da ist. Dann füllt er drei Fässer statt zwei. Mit einem Brunnenhaus geht es {} schneller.", viertel(AM_BRUNNEN)),
        Taverne => "Der Wirt schenkt ab 17 Uhr aus, solange Bier da ist. Abends wird hier getuschelt: über Räuber, Diebe und Adern, die noch keiner kennt.".into(),
        Gaestekammer => "Händler schlafen hier und handeln am nächsten Tag noch bis Mittag. Sind Händler da, findet eine Familie mehr zu uns.".into(),
        Gaestehaus => "Reisende kommen am Nachmittag und zahlen am Morgen. Fürs Abendbrot holt der Wirt Brot, Fisch oder Bier, aber nur, wenn das Dorf genug davon hat. Auch der Baumeister auf Zeit schläft hier, und zwar umsonst.".into(),
        Marktplatz => format!("Ohne ihn kommt nur Pfiffig vorbei. Mit ihm kommen in vier Tagen etwa {} Händler, ab dem Marktflecken {}. Und erst mit ihm darfst du pflastern.", kommen(Rang::Dorf), kommen(Rang::Marktflecken)),
        Karrenschuppen => format!("Zwei Leute mit Karren. Jeder schafft {}-mal so viel wie einer zu Fuß, auf Pflaster dazu viel schneller.", fuhrlast(Ware::Bretter, false) / Ware::Bretter.last()),
        Keller => "Fisch und Brot verderben hier nie. Er steht am Lager oder an der Taverne.".into(),
        Vorposten => "Du setzt ihn in ein Gebiet neben deinem. Ist er fertig, gehört das Gebiet dir, ohne Taler. Wo Räuber lagern, geht das nicht.".into(),
        Wachturm => "Vier Wachen. Jede braucht eine Waffe, jede zweite nimmt einen Bogen. Auf Wunsch gibt es eine zweite Waffe als Rüstung.".into(),
        Mauer => "Klick Ecke für Ecke, bis der Ring zu ist. Erst geschlossen hilft er. Später machst du ihn am Stück zu Stein und setzt einen Wehrgang darauf. Beides kannst du abblasen, solange niemand daran gebaut hat. Alle Zahlen gelten für ein Stück von etwa 5 m.".into(),
        Tor => "Ohne Tor kommt niemand mehr hinaus. Es setzt sich selbst dorthin, wo die Leute laufen. Räuber gehen meistens aufs Tor los, eines zwischen Steinmauern hält länger.".into(),
        Eckturm => "Setzt sich von selbst an die Ecken der Mauer und wird mit ihr zu Stein.".into(),
        Weg => "Klick auf einen Trampelpfad, dann leuchtet das Stück und zeigt, was es kostet. Oder zieh selbst eine Linie. Über einen Bach gehört die Brücke gleich dazu.".into(),
        Garten => "Mittags ruhen die Leute im Garten. Du wirst gütiger und beliebter, die Arbeit geht gemütlicher voran.".into(),
        Pranger => "Der Pranger macht dich strenger. Es wird mehr gearbeitet und weniger gestohlen, doch die Beliebtheit sinkt.".into(),
        Kapelle => "Den Platz für die Kapelle suchst du selbst aus. Wer trauert, geht tagsüber einmal dorthin. Die Trauer der Familie klingt schneller ab.".into(),
        Festplatz => "Nach der Arbeit wird hier getanzt. Du wirst gütiger und Freiwillige halten im Kampf länger durch.".into(),
        Brunnenhaus => format!("Backstube und Brauhaus arbeiten {} schneller. Wer Not leidet, wird nur halb so oft krank. Außerdem sind alle ein wenig stolz.", viertel(AM_BRUNNEN)),
        Glockenturm => "Die Glocke läutet zum Markt, und man hört sie bis ins nächste Tal. So kommen mehr Käufer, und jeder Händler nimmt zwei Ladungen mehr ab, bevor der Preis fällt.".into(),
        Marktkreuz => "Damit gibt es auch im Frühling einen Jahrmarkt und nicht nur im Herbst. Außerdem sind alle ein wenig stolz.".into(),
        Stadtkirche => "Gebaut wird Stück für Stück, und jedes Stück bezahlst du einzeln. Die Leute sammeln mit. Wer sonst keine Arbeit hat, hilft in der Bauhütte. Fertig macht sie das ganze Dorf froher.".into(),
        Bergfried | Palas | Rundtuerme | Stadtburg => {
            let i = Art::BURG.iter().position(|&x| x == a).unwrap_or(0) + 1;
            format!("Ausbaustufe {i} von {}. {}Sie bringt {BURGKELLER} Plätze mehr im Burgkeller, und Räuber trauen sich seltener her. Den Auftrag gibst du an der Burg.", Art::BURG.len(), if i > 1 { "Kommt nach der Stufe davor. " } else { "" })
        }
    };
    let wendelin = match a {
        Burg => "Ich wohn unter der Treppe und kenn schon jeden im Haus am Schritt.",
        Bergfried => "Wie’s da oben zieht, weiß ich seit dem Abend, an dem ich mich ausgesperrt hab.",
        Palas => "Endlich tanzen wir im Saal! Im Stall war’s mir immer peinlich, dass die Kuh besser tanzt als ich.",
        Rundtuerme => "Zwei Türme, damit sich keiner einsam fühlt.",
        Stadtburg => "Wenn sie noch größer wird, brauch ich ein Pferd bis zum Abort.",
        Forsthuette => "Die Tür klemmt. Der Specht klopft trotzdem jedes Mal an.",
        Holzfaeller => "So flink ich bei „Baum fällt!“ auch zur Seite spring, ich steh immer dem nächsten im Weg.",
        Saege => "Vom Sägen träum ich schon so lebhaft, dass ich morgens in lauter Scheiben aufwach.",
        Foerster => "Er gibt jedem Baum einen Namen. Im Herbst muss er viele Leute grüßen.",
        Uferhaus => "Ich war ein einziges Mal dort zum Essen und bin bis heut nicht wieder richtig trocken geworden.",
        Fischer => "Gleich beim ersten Wurf hab ich mein eigenes Hosenbein an die Angel bekommen.",
        Salzerei => "Ob ich in der Salzerei war, riecht Ihr schon, eh ich zur Tür hereinkomme.",
        Wohnhaus => "Innen riecht es nach Kohl. Außen auch, aber da ist mehr Platz.",
        Lager => "Im Lager fehlt mir bloß noch ein Plätzchen, wo ich keinem im Weg steh.",
        Keller => "Ich hab dreimal nachgezählt und komm hinunter auf siebzehn Stufen und hinauf auf achtzehn.",
        Karrenschuppen => "Einmal bin ich im Karren den Hang hinuntergefahren. Fragt mich lieber nicht, wie ich ausgestiegen bin.",
        Bauernhof => "Ich hab den Hahn gebeten, mich nicht schon um vier zu wecken. Seither kräht er um drei.",
        Acker => "Als ich der Vogelscheuche einen guten Morgen wünschte, hat sie freundlicher gelächelt als mancher im Dorf.",
        Weide => "Ich wollt vorm Einschlafen die Schafe zählen, da mussten sie mich schon fürs zweite wecken.",
        Ochsenstall => "Er hört auf Gustav. Eigentlich hört er auf niemanden, aber er heißt so.",
        Muehle => "Geht mir nicht zu nah an die Mühle, mein Hut ist schon zweimal mit den Flügeln hinaufgefahren!",
        Berghuette => "Schöne Aussicht. Man sieht von hier aus genau, wie weit es nach Hause ist.",
        Steinbruch => "Als Bub hab ich auch große Steine kleingeklopft. Warum galt das bei mir nie als Arbeit?",
        Stollen => "Meine Base würd da gleich einziehen, die hat’s gern dunkel, eng und still.",
        Handwerkerhaus => "Drei Werkstätten an einem Haus. Dem in der Mitte ist immer warm.",
        Backstube => "Wenn der Bäcker morgens den schiefen Laib wegwirft, steh ich zufällig gerade da und fang ihn auf.",
        Schmiede => "Fass das nicht an, hat er gesagt. Danach hat er „siehst du“ gesagt.",
        Weinberg => "Gestern hab ich die erste Traube probiert. Heut zieht’s mir noch den Mund zusammen.",
        Kelter => "Bei der Lese erkennt man am Abend an den Füßen, wer in der Kelter war.",
        Hopfengarten => "Als ich die Stangen aufgestellt hab, war ich noch einen Kopf größer als der Hopfen.",
        Braukeller => "Weiß ich bei einem Fass nicht mehr, ob ich’s schon gekostet hab, kost ich’s lieber zweimal.",
        Marktplatz => "Ich wollt bloß einen Eimer kaufen und kam mit zweien heim, dafür barfuß.",
        Taverne => "Hier hört man alles zuerst. Am nächsten Morgen weiß man es nur nicht mehr.",
        Gaestekammer => "Ein Händler hat sich über das Bett beschwert. Es war der Schrank.",
        Gaestehaus => "Ich hab’s doch gut gemeint, als ich den Gästen die Stiefel vor den Türen nach Größe geordnet hab.",
        Vorposten => "Er schreibt, dort sei es sehr ruhig. Der Brief war vier Seiten lang.",
        Wachturm => "Die da oben sehen ja alles! Sagt ihnen bitte, ich hätt nur ein Weilchen am Brunnen gesessen.",
        Mauer => "Ich fühl mich viel sicherer, seit ich weiß, auf welcher Seite ich bin.",
        Tor => "Wenn die Wache nachts „Wer da?“ ruft, sag ich brav meinen Namen und muss trotzdem draußen warten.",
        Eckturm => "Oben ist Platz für einen. Zu zweit muss man sich mögen.",
        Weg => "Früher blieb hier ein Schuh stecken. Heute nur noch Leute, wenn sie reden.",
        Brunnenhaus => "Seit es ein Dach hat, falle ich nur noch von vorne hinein.",
        Glockenturm => "Beim ersten Schlag fällt mir ein, was ich vergessen hab, und beim zweiten ist’s schon wieder fort.",
        Marktkreuz => "Sind die Leute vom Jahrmarkt wieder fort, zähl ich erst mal meine Hühner und Löffel.",
        Garten => "Auf der Bank ist noch ein Platz frei, wenn Ihr Euch ein wenig ausruhen wollt.",
        Pranger => "Wenn Ihr mich fragt, wär mir eine Geldbuße lieber.",
        Kapelle => "Manchmal tut es gut, eine Weile still vor der Kapelle zu stehen.",
        Festplatz => "Auf dem neuen Boden kann ich tanzen, ohne dass mir die Schuhe im Schlamm stecken bleiben.",
        Stadtkirche => "Der Baumeister sagt, sie wird höher als mein längster Satz.",
    };
    let ab = Some(a.ab()).filter(|r| *r > Rang::Weiler);
    Eintrag { titel: a.name().into(), kurz: texte::wozu(a).into(), ab, reihen, text, wendelin: wendelin.into() }
}
fn kirche() -> Vec<Reihe> {
    use regeln::kirche::{Abschnitt as A, GRUNDSTEIN, raten};
    let p = Art::Stadtkirche.plan();
    let mut v = vec![reihe("Grundstein", preisreihe(p.preis, GRUNDSTEIN))];
    let mut rest = vec![];
    for (teil, stufe) in [(A::Chor, 1), (A::Langhaus, 2), (A::Dach, 4), (A::Turm, 4), (A::Glocken, 5)] {
        let r = raten(Some(teil), stufe);
        let [klein, viel] = [r.iter().map(|x| x.1).min(), r.iter().map(|x| x.1).max()].map(Option::unwrap_or_default);
        rest.push(Bild(z("bau", crate::tafel::kirchenbild(teil)), String::new(), texte::kirchenteil(teil).0));
        rest.push(Klebt);
        rest.push(taler(if klein == viel { klein.to_string() } else { format!("{klein} bis {viel}") }));
    }
    v.push(reihe("Danach", rest));
    v
}
/// How a condition of a rank looks: its sign, and where one reads more.
fn bedingung(was: &str) -> (Stueck, &'static str) {
    match was {
        "leute" => (t(T::Zuzug), "Leute"),
        "satt" => (t(T::Essen), "alle satt"),
        "warm" => (t(T::Waerme), "alle warm"),
        "dach" => (b(Art::Wohnhaus), "alle unter eigenem Dach"),
        "gewerke" => (t(T::Arbeit), "verschiedene Gewerke an der Arbeit"),
        "winter" => (Bild(z("zeit", "winter"), String::new(), "Winter"), "ein Winter ohne Not"),
        "strasse" => (t(T::Strassen), "der Hauptstraße fest"),
        "ring" => (t(T::Ring), "ein geschlossener Mauerring"),
        "vorhaben" => (t(T::Vorhaben), "große Vorhaben fertig"),
        "herrensitz" => (b(Art::Burg), "eine Burg"),
        "burg" => (b(Art::Burg), "Stufen an der Burg"),
        "land" => (t(T::Gebiete), "Gebiete, also das ganze Tal"),
        "ansehen" => (t(T::Nachbarn), "Ansehen bei den Nachbarn zusammen"),
        "kirche" => (b(Art::Stadtkirche), "Teile der Stadtkirche"),
        _ => (t(T::Laune), "der Familien froh"),
    }
}
pub(super) fn rang(r: Rang, welt: &Welt) -> Eintrag {
    let mut reihen = vec![];
    for frei in [false, true] {
        if frei && r != Rang::Reichsstadt {
            continue;
        }
        let mut v = vec![];
        for x in welt.bedingungen_fuer(r, frei) {
            let (bild, text) = bedingung(x.was);
            let ganz = matches!(x.was, "satt" | "warm" | "dach" | "winter" | "ring" | "herrensitz");
            let teil = matches!(x.was, "froh" | "strasse");
            if !v.is_empty() {
                v.push(Zeile);
            }
            v.push(bild);
            v.push(wort(if ganz {
                gross(text)
            } else if teil {
                format!("{} {text}", prozent(x.soll))
            } else if x.was == "vorhaben" && x.soll == 1. {
                "1 großes Vorhaben fertig".into()
            } else {
                format!("{} {text}", x.soll)
            }));
            // How far we are, as long as it still matters.
            if welt.naechster_rang() == Some(r) && frei == (r == Rang::Reichsstadt && welt.geschichte.frei > 0) {
                if x.ist >= x.soll {
                    v.push(Bild(z("knopf", "ja"), String::new(), "Geschafft"));
                } else if !ganz {
                    v.push(wort(format!("(jetzt {})", if teil { prozent(x.ist) } else { x.ist.to_string() })));
                }
            }
        }
        if !v.is_empty() {
            reihen.push(reihe(
                if r != Rang::Reichsstadt {
                    "Dafür nötig"
                } else if frei {
                    "Schritt 2"
                } else {
                    "Schritt 1"
                },
                v,
            ));
        }
    }
    let neu: Vec<_> = Art::ALLE.into_iter().filter(|a| *a != Art::Burg && a.ab() == r).map(b).collect();
    // Where people count, a rank opens nothing.
    let koepfe = welt.baustufe().is_some();
    if !koepfe && !neu.is_empty() {
        reihen.push(reihe("Bringt", neu));
    }
    let (text, wendelin) = match r {
        Rang::Weiler => (
            "So fängt es an. Neue Meister kommen einer nach dem anderen ans Tor, nie alle auf einmal. Bau, was der letzte wollte, dann kommt bald der nächste.",
            "Ein paar Dächer und ein Huhn. Das Huhn hat das Sagen.",
        ),
        Rang::Hofdorf => (
            "Für die ersten Taler gibt es jetzt das Brunnenhaus. Geprüft wird jeden Tag um 17 Uhr, frühestens am dritten. Es müssen alle Punkte zugleich stimmen. Nur eine kalte Stube, und es wird morgen.",
            "Ich hätt vor lauter Freude fast „Dorf“ aufs Schild gemalt, wo doch vorn noch „Hof“ hingehört.",
        ),
        Rang::Dorf => (
            "Jetzt kommen Markt, Taverne, Wachturm und der Glockenturm. Es kommen aber auch Räuberbanden.",
            "Vierzig Leute, und jeder weiß alles besser. Endlich ein richtiges Dorf.",
        ),
        Rang::Marktflecken => (
            "Ein Winter ohne Not heißt: Niemand erfriert oder verhungert, und keine Familie zieht deswegen fort. Jetzt darfst du Mauern bauen, die Nachbarn melden sich, und zu jedem Markt kommt ein Händler mehr.",
            "Den Fleck zum Marktflecken hätt ich schon auf dem Hemd.",
        ),
        Rang::Stadt => (
            "Jetzt darf die Stadtkirche beginnen. Die Mauer muss ringsum geschlossen sein, ein Tor gehört dazu.",
            "Stadtluft soll ja frei machen, von unserer muss ich vor allem husten.",
        ),
        Rang::Reichsstadt => (
            "Das geht in zwei Schritten: Erst wird die Stadt frei, dann kommt die Kirche dazu. Mehr kann ein Ort hier nicht werden.",
            "Stellt Euch vor, der Kaiser hat sich nach uns erkundigt! Er wollt wissen, wo wir eigentlich liegen.",
        ),
    };
    let text = match r {
        _ if !koepfe => text,
        Rang::Weiler => "So fängt es an. Was du bauen kannst, hängt nur davon ab, wie viele Leute hier wohnen. Der Rang zeigt, was aus dem Ort geworden ist.",
        Rang::Hofdorf => "Geprüft wird jeden Tag um 17 Uhr, frühestens am dritten. Es müssen alle Punkte zugleich stimmen. Nur eine kalte Stube, und es wird morgen.",
        Rang::Dorf => "Ab jetzt wollen die Leute auch einmal ein Bier. Leider hören auch Räuberbanden von uns.",
        Rang::Marktflecken => {
            "Ein Winter ohne Not heißt: Niemand erfriert oder verhungert, und keine Familie zieht deswegen fort. Zu jedem Markt kommt jetzt ein Händler mehr, dafür wollen die Wachen Sold."
        }
        Rang::Stadt => "Die Mauer muss ringsum geschlossen sein, ein Tor gehört dazu.",
        Rang::Reichsstadt => text,
    };
    Eintrag { titel: r.name().into(), kurz: format!("Rang {} von {}.", r as usize + 1, Rang::ALLE.len()), ab: None, reihen, text: text.into(), wendelin: wendelin.into() }
}
