//! Words about houses: what they are for, why one cannot stand here, what happens when they go.
use super::*;

/// When there will be something to eat from it, as long as we live on what the cart has brought.
pub fn erstes_essen(welt: &Welt, a: Art) -> Option<String> {
    if !welt.wird_gelehrt() {
        return None;
    }
    let bis_herbst = regeln::kalender::ERNTE.checked_sub(regeln::kalender::im_jahr(welt.tag())).filter(|n| *n > 0);
    match a {
        Art::Uferhaus => Some(if welt.stunde() < 9. && welt.tag() > 0 { "Heute Abend gibt es den ersten Fisch".into() } else { "Morgen gibt es den ersten Fisch".into() }),
        Art::Bauernhof | Art::Acker => {
            bis_herbst.map(|n| if n == 1 { "Morgen beginnt die erste Ernte".into() } else { format!("In {n} Tagen gibt es die erste Ernte, dafür viel auf einmal") })
        }
        _ => None,
    }
}
pub fn wozu(a: Art) -> &'static str {
    use Art::*;
    match a {
        Burg => "Hier wohnst du.",
        Lager => "Im Lager ist Platz für Vorräte.",
        Wohnhaus => "Hier kann eine Familie einziehen.",
        Forsthuette => "Neben der Forsthütte ist Platz für den Holzfäller und die Säge. Auch der Förster arbeitet hier.",
        Uferhaus => "Neben dem Uferhaus kannst du den Fischer und die Salzerei bauen.",
        Bauernhof => "Neben dem Hof kannst du einen Acker oder eine Weide anlegen.",
        Berghuette => "Neben der Berghütte kannst du einen Steinbruch oder einen Stollen bauen.",
        Muehle => "Die Mühle mahlt Korn zu Mehl.",
        Handwerkerhaus => "Hier kannst du eine Backstube oder eine Schmiede anbauen.",
        Marktplatz => "Der Marktplatz lockt Händler an.",
        Taverne => "In der Taverne hebt Bier die Stimmung.",
        Wachturm => "Hier haben vier Wachen Platz.",
        Holzfaeller => "Der Holzfäller fällt Bäume und hackt Brennholz.",
        Saege => "Die Säge macht Bretter aus Stämmen.",
        Foerster => "Der Förster pflanzt neue Bäume.",
        Fischer => "Der Fischer fängt hier Fisch.",
        Salzerei => "In der Salzerei wird Fisch mit Salz haltbar gemacht.",
        Acker => "Hier wächst Korn für Brot und Bier.",
        Weide => "Die Schafe auf der Weide liefern Wolle.",
        Ochsenstall => "Ein Ochse trägt für vier.",
        Steinbruch => "Hier brechen die Arbeiter Steine aus dem Fels.",
        Stollen => "Hier gewinnen die Bergleute Erz.",
        Backstube => "Die Backstube macht aus Mehl Brot.",
        Schmiede => "Die Schmiede stellt Werkzeug oder Waffen her.",
        Braukeller => "Aus Korn und Brennholz werden zwei Fass Bier. Mit Hopfen werden es drei.",
        Weinberg => "Am Südhang tragen die Reben am besten. Die erste kleine Lese ist im zweiten Herbst.",
        Kelter => "Hier treten wir die Trauben. Im März ist der Wein fertig.",
        Hopfengarten => "Brauer oder Bauern pflücken im September den Hopfen fürs Bier.",
        Karrenschuppen => "Mit einem Karren tragen die Leute mehr auf einmal.",
        Keller => "Im kühlen Keller hält sich Essen länger.",
        Gaestekammer => "Händler bleiben über Nacht.",
        Vorposten => "Mit einem Vorposten gewinnst du Land hinzu.",
        Mauer => "Die Mauer schützt dein Dorf. Du kannst sie später von Holz auf Stein ausbauen.",
        Eckturm => "Der Eckturm verstärkt eine Ecke der Mauer.",
        Tor => "Durch das Tor führt der Weg ins Dorf.",
        Weg => "Klicke von Punkt zu Punkt oder zieh den Weg mit der Maus.",
        Bergfried => "Der steinerne Turm schützt die Burg vor Räubern.",
        Palas => "Der Palas erweitert die Burg um einen Saal und eine Kapelle.",
        Rundtuerme => "Die Türme stehen zu beiden Seiten des Tors.",
        Stadtburg => "Die Stadtburg ist die letzte Ausbaustufe der Burg.",
        Garten => "Hier sitzen die Leute mittags auf den Bänken. Der Garten macht dich gütiger.",
        Pranger => "Hier stehen Verurteilte. Der Pranger macht dich strenger.",
        Kapelle => "Hier finden die Familien Trost. Ihre Trauer klingt schneller ab.",
        Festplatz => "Hier tanzen die Leute nach der Arbeit. Der Festplatz macht dich gütiger.",
        Brunnenhaus => "Mit Brunnenwasser werden Brot und Bier schneller fertig. Schwache Leute werden seltener krank.",
        Glockenturm => "Der Glockenturm läutet zum Markt. Dann kommen mehr Käufer, und der Preis fällt erst später.",
        Gaestehaus => "Hier können vier Gäste übernachten. Händler bleiben einen Tag länger.",
        Marktkreuz => "Mit dem Marktkreuz findet zweimal im Jahr ein Jahrmarkt statt.",
        Stadtkirche => "Der Kirchenbau dauert lange. Du bezahlst jeden Bauabschnitt einzeln.",
    }
}
/// What stands above the panel of a house.
pub fn bauname(b: &regeln::bauen::Bau) -> &'static str {
    match (b.art, b.steht_als()) {
        (Art::Burg, _) if b.zeltlager => "Zelte am Feuer",
        (Art::Mauer, 0) => "Palisade",
        (Art::Mauer, 2) => "Wehrgang",
        (a, _) => a.name(),
    }
}
/// What the steward has to say when a new trade is open.
pub fn vogt(a: Art) -> &'static str {
    use Art::*;
    match a {
        Forsthuette => "Gott zum Gruß, Herrschaft! Ich bin Wendelin, Euer Vogt. Zuerst brauchen wir Holz. Klickt unten auf die Forsthütte!",
        Holzfaeller => "Klickt auf die Forsthütte, dann könnt Ihr den Holzfäller gleich daneben bauen.",
        Saege => "Baut Ihr uns eine Säge an die Forsthütte, dann sägen wir unsere Bretter fortan selbst.",
        Uferhaus => "Baut am Wasser ein Uferhaus für den Fischer. Ich hätt so gern wieder einmal Fisch statt nur Kohl auf dem Tisch.",
        Fischer => "Baut den Fischer gleich ans Uferhaus, dann kann er endlich die Netze auswerfen.",
        Wohnhaus => "Wollt Ihr nicht ein Wohnhaus bauen, damit wieder eine Familie ein eigenes Dach über’m Kopf hat?",
        Berghuette => "Setzt die Berghütte möglichst nah an den Fels, damit wir die Steine nicht so weit schleppen müssen.",
        Steinbruch => "Legt den Steinbruch gleich neben der Berghütte an, dort am Fels.",
        Lager => "Baut Ihr uns ein Lager? Ich käm so gern wieder an mein Schreibpult, da liegt der ganze Vorrat drauf.",
        Bergfried | Palas | Rundtuerme | Stadtburg => "Die Steinmetze fragen mich jeden Morgen, wann sie die Burg ausbauen dürfen. Wie wär’s mit heute?",
        Weg => "Wenn Ihr Kies auf einen Trampelpfad bringen wollt, klickt erst auf den Pfad und dann auf die helle Spur.",
        Bauernhof => "Lasst beim Bau des Bauernhofs bitte noch Platz für den Acker.",
        Acker => "Legt beim Hof einen Acker an. Säen können wir bis zum Frühsommer und dann wieder im Herbst.",
        Muehle => "Wie wär’s mit einer Mühle? Dann könnten wir unser Korn gleich hier im Dorf mahlen.",
        Handwerkerhaus => "Unser Schmied fragt schon nach seiner Schmiede. Baut Ihr uns ein Handwerkerhaus?",
        Backstube => "Baut die Backstube an die Mühle oder ans Handwerkerhaus. Ich opfere mich auch, den ersten Laib zu kosten.",
        Schmiede => "Mit einer Schmiede am Handwerkerhaus könnten wir unser Werkzeug selbst machen.",
        Foerster => "Gebt dem Förster einen Platz an der Forsthütte, dann pflanzt er uns junge Bäume nach.",
        Marktplatz => "Legt Ihr einen Marktplatz an, dann kommen mehr Händler. Da seh ich gleich, wer am wenigsten für seine Ware verlangt.",
        Karrenschuppen => "Baut einen Karrenschuppen bei der Burg oder beim Lager, damit die Leute weniger schleppen müssen.",
        Taverne => "Wann bekommen wir denn endlich eine Taverne? Nach getaner Arbeit tränk ich gar zu gern ein Bier mit den andern.",
        Weinberg => "Am sonnigen Hang da oben könnten wir Reben pflanzen.",
        Kelter => "Mit einer Kelter am Weinberg machen wir unseren Wein selbst.",
        Hopfengarten => "Mit Hopfen brauen wir aus demselben Korn ein Fass mehr.",
        Braukeller => "Baut Ihr das Brauhaus an die Taverne oder ans Handwerkerhaus, dann helf ich gern beim Kosten.",
        Vorposten => "Setzt einen Vorposten ins Nachbargebiet, dann gehört das Land uns.",
        Wachturm => "Mir wär wohler mit einem Wachturm. Dann sähen wir die Räuber beizeiten kommen.",
        Mauer => "Zieht eine Mauer ums Dorf, damit die Räuber draußen bleiben. Lasst Platz fürs Tor.",
        Eckturm => "Mit Ecktürmen könnt Ihr die Mauer an den Ecken verstärken.",
        Tor => "Denkt bitte auch an ein Tor in der Mauer, sonst kommen wir ja selber kaum noch hinaus.",
        Salzerei => "Hätten wir eine Salzerei am Uferhaus, so hielte sich der Fisch viel länger.",
        Keller => "Baut einen Keller ans Lager oder an die Taverne, dann hält das Essen länger.",
        Weide => "Wie wär’s mit einer Weide beim Bauernhof? Ich hätt gern ein paar Schafe für die Wolle.",
        Ochsenstall => "Wie wär’s mit einem Ochsenstall beim Hof? Ein Ochse trägt uns so viel wie vier Leute.",
        Gaestekammer => "Baut Ihr eine Gästekammer an die Taverne, dann bleiben die Händler länger bei uns.",
        Stollen => "Legt den Stollen bei der Berghütte so an, dass er die Ader trifft.",
        Garten => "Wollt Ihr uns einen Garten mit Bänken anlegen?",
        Kapelle => "Wollt Ihr uns eine Kapelle bauen? Dort können wir an unsere Toten denken.",
        Festplatz => "Baut Ihr uns einen Tanzboden, dann zeig ich Euch, wie man tanzt!",
        Pranger => "Wollt Ihr einen Pranger aufstellen?",
        Brunnenhaus => "Ich hab gehört, mit einem Brunnenhaus sind Brot und Bier schneller fertig. Wollen wir eins bauen?",
        Glockenturm => "Hätten wir einen Glockenturm, so hörte man bis ins nächste Tal, wann bei uns Markt ist.",
        Gaestehaus => "Wollen wir den Händlern ein Gästehaus bauen? Dann können sie über Nacht bei uns bleiben.",
        Marktkreuz => "Stellt doch ein Marktkreuz auf, dann hätten wir zweimal im Jahr Jahrmarkt!",
        Stadtkirche => "Sucht uns einen schönen Fleck für die Stadtkirche aus. Lotrecht bezahlen wir für jedes Stück, das er fertig hat.",
        Burg => "",
    }
}
/// What the one at the gate says who wants to work there.
pub fn meister(a: Art) -> &'static str {
    use Art::*;
    match a {
        Forsthuette => "Baut Ihr mir eine Forsthütte? Ich hätt für die Axt des Nachts gern einen andern Platz als unterm Bett.",
        Holzfaeller => "Ich würd so gern als Holzfäller arbeiten, den ersten Baum hab ich mir schon ausgesucht.",
        Saege => "Lasst mich an die Säge! Ich mach Euch die Bretter so glatt, da holt Ihr Euch keinen Splitter.",
        Uferhaus => "Baut mir doch ein Uferhaus, von dem aus ich morgens gleich aufs Wasser schauen kann.",
        Fischer => "Beim Fischen könnt ich den ganzen Tag still dasitzen, auch wenn mir das daheim keiner glaubt.",
        Wohnhaus => "Wir schlafen zu fünft in einem Bett. Wir stapeln uns schon. Bekommen wir bald ein eigenes Haus?",
        Berghuette => "Baut Ihr mir eine Berghütte, dann hol ich Euch die schönsten Steine aus dem Berg.",
        Steinbruch => "Darf ich in den Steinbruch? Ich könnt heut den ganzen Berg mit der Spitzhacke klein machen.",
        Lager => "Bauen wir nicht endlich ein Lager? Gestern hab ich eine Ewigkeit den Käse gesucht, auf dem ich saß.",
        Weg => "Legt Ihr uns vor dem Haus einen Weg an? Da steckt noch mein linker Schuh im Schlamm.",
        Bauernhof => "Hätt ich einen eigenen Hof, dann hätt ich endlich guten Grund, Bauernregeln zu lernen.",
        Acker => "Gebt Ihr mir einen Acker? Dann bring ich mein Korn noch beizeiten in die Erde.",
        Muehle => "Baut mir eine Mühle, und ich mahl Euch das Korn so fein, dass der Bäcker staunt.",
        Handwerkerhaus => "Könnt Ihr mir ein Handwerkerhaus bauen? Daheim will keiner mehr mein Gehämmer hören.",
        Backstube => "Wenn ich eine Backstube hätte, würdet Ihr morgens vom Duft nach frischem Brot wach.",
        Schmiede => "In einer eigenen Schmiede könnt ich das Werkzeug genau so machen, wie die Leute es brauchen.",
        Foerster => "Ich würd gern als Förster dafür sorgen, dass meine Enkel hier auch noch einen Wald haben.",
        Marktplatz => "Wollen wir uns nicht einen Marktplatz anlegen? Dann müsst ich zum Feilschen nicht immer so weit laufen.",
        Karrenschuppen => "Könnten wir uns wohl einen Karren leisten? Vom vielen Schleppen hab ich schon ein ganz krummes Kreuz.",
        Taverne => "Lasst mich in der Taverne arbeiten! Ich kann schon acht Krüge auf einmal tragen.",
        Braukeller => "Mit einem eigenen Brauhaus könnt ich endlich das Bier brauen, von dem der Wirt noch immer schwärmt.",
        Vorposten => "Darf ich auf den Vorposten? Ich wollt schon immer wissen, wie’s drüben aussieht.",
        Wachturm => "Von einem Wachturm aus könnt ich endlich sehen, wer sich nachts bei uns herumtreibt.",
        Mauer => "Ich würd nachts besser schlafen, wenn wir eine Mauer gegen die Räuber hätten.",
        Tor => "Darf ich am Tor Wache halten, wenn Ihr eins baut? Ich kann schon so laut „Wer da?“ rufen wie der Vogt.",
        Salzerei => "Können wir den Fisch gleich einsalzen? Ich mag gar nicht dran denken, wie der morgen riecht.",
        Keller => "Wenn wir einen kühlen Keller hätten, würd mir die Milch nicht dauernd sauer.",
        Weide => "Für die Schafe hab ich schon lauter schöne Namen. Legt Ihr uns noch eine Weide an?",
        Ochsenstall => "Baut Ihr meinem Ochsen Gustav einen Stall? Dann könnt er Euch gleich morgen die Fuhren ziehen.",
        Gaestekammer => "Können wir eine Gästekammer anbauen? Ich würd dem nächsten Händler gern ein richtiges Bett anbieten.",
        Stollen => "Ich würd gern im Stollen arbeiten, da unten kenn ich mich besser aus als der Steiger.",
        _ => "Darf ich schon mal den Bauplan sehen? Ich würd gern gleich mit dem Ausmessen anfangen.",
    }
}
/// What this trade needs before it: the first missing piece of its chain.
pub fn grundlage(welt: &Welt, a: Art) -> Art {
    let da = |x: Art| welt.bauten.iter().any(|b| b.art == x);
    let davor = match a {
        Art::Muehle => Some(Art::Acker),
        Art::Backstube => Some(Art::Muehle),
        Art::Braukeller => Some(Art::Acker),
        _ => None,
    };
    let haus = a.plan().an.iter().copied().find(|x| welt.erlaubt(*x));
    match [haus, davor].into_iter().flatten().find(|&x| x != a && !da(x) && !a.plan().an.iter().any(|y| *y != x && da(*y) && Some(x) == haus)) {
        Some(x) if welt.erlaubt(x) => grundlage(welt, x),
        _ => a,
    }
}
/// Houses in a sentence want their article. m, f and n; the round towers are many.
fn geschlecht(a: Art) -> char {
    use Art::*;
    match a {
        Holzfaeller | Foerster | Fischer | Bauernhof | Acker | Marktplatz | Wachturm | Ochsenstall | Steinbruch | Stollen | Karrenschuppen | Keller | Vorposten | Eckturm | Weg
        | Bergfried | Palas | Glockenturm | Garten | Weinberg | Hopfengarten | Pranger | Festplatz => 'm',
        Lager | Wohnhaus | Uferhaus | Handwerkerhaus | Braukeller | Tor | Brunnenhaus | Gaestehaus | Marktkreuz => 'n',
        Rundtuerme => 'p',
        _ => 'f',
    }
}
pub fn der(a: Art) -> String {
    let der = match geschlecht(a) {
        'm' => "der",
        'n' => "das",
        _ => "die",
    };
    format!("{der} {}", a.name())
}
pub fn den(a: Art) -> String {
    if geschlecht(a) == 'm' { format!("den {}", a.name()) } else { der(a) }
}
/// Where somebody works: at the woodcutter's, on the field, in the mill.
pub(super) fn bei(a: Art) -> String {
    use Art::*;
    let wo = match a {
        Holzfaeller | Foerster | Fischer => "beim",
        Acker | Marktplatz | Wachturm | Vorposten => "auf dem",
        Weide => "auf der",
        _ if geschlecht(a) == 'f' => "in der",
        Rundtuerme => "in den",
        _ => "im",
    };
    format!("{wo} {}", a.name())
}
/// Puts a house into a sentence: {n} the bare name, {der} and {den} with the article, {bei} the place. Large letter, large word.
pub fn haus(t: &str, a: Art) -> String {
    let mut t = t.replace("{n}", a.name());
    for (k, w) in [("der", der(a)), ("den", den(a)), ("bei", bei(a))] {
        t = t.replace(&format!("{{{k}}}"), &w).replace(&format!("{{{}}}", vorne_gross(k)), &vorne_gross(&w));
    }
    t
}
/// It came by itself, and he says where.
pub fn kommt_dazu(a: Art) -> &'static str {
    match a {
        Art::Holzfaeller => "Der Holzfäller baut gleich neben der Forsthütte. Wollt Ihr ihn woanders haben, klickt hier.",
        Art::Saege => "Die Säge kommt gleich an die Forsthütte. Dann schneiden wir unsere Bretter selbst.",
        Art::Fischer => "Der Fischer baut gleich einen Steg am Uferhaus. Dann gibt es endlich Fisch.",
        Art::Steinbruch => "Gleich neben der Berghütte legen wir den Steinbruch an. Von dort holen wir die Steine für den Bau.",
        _ => "Da kommt gleich noch etwas dazu.",
    }
}
/// The first one stands where nothing fits beside it.
pub fn kein_anbau(a: Art, an: Art) -> String {
    let (dem, eine) = match geschlecht(an) {
        'f' => ("der", "eine"),
        'm' => ("dem", "einen"),
        _ => ("dem", "ein"),
    };
    let (dem, eine) = (format!("{dem} {}", an.name()), format!("{eine} {}", an.name()));
    format!("Neben {} ist kein Platz mehr für {}. Wollt Ihr nicht anderswo noch {} bauen?", dem, den(a), eine)
}
/// How a site gets on, in the words of the steward: what is really the matter there, and not twice the same.
pub fn baustelle(welt: &Welt, art: Option<Art>) -> Option<String> {
    // The church takes years: about her only when asked. Of two of a kind the newest is meant, the camera goes there too.
    let mut offen = welt.bauten.iter().filter(|b| !b.fertig() && !b.abriss() && !b.art.reihe());
    let b = match art {
        Some(a) => offen.rfind(|b| b.art == a),
        None => offen.find(|b| b.kirche.is_none()),
    }?;
    let n = b.art.name();
    // Each site has its say once a day, and the next one hears the next version.
    let tag = (b.id as u64) << 32 | welt.tag() as u64;
    let fehlt = b.posten().iter().map(|&(w, _)| (w, b.fehlt(w))).find(|x| x.1 > 0);
    let (w, k) = fehlt.unwrap_or((Ware::Stamm, 0));
    let nacht = !welt.arbeitszeit();
    let axt = welt.bauten.iter().any(|b| b.art == Art::Holzfaeller && b.fertig());
    // The last load on somebody's shoulder is in no store any more, but it comes.
    let leer = fehlt.is_some() && welt.gezaehlt(w)[0] == 0 && welt.kommt(b.id, w) == 0;
    let t = if leer && w == Ware::Stamm && !axt {
        reihum(
            7,
            tag,
            &[
                "{n}: Zum Bauen brauchen wir noch {m}. Bis der Holzfäller so weit ist, dauert das Fällen etwas länger.",
                "{n}: Wir brauchen noch {m}. Ohne Holzfäller kommen wir mit der alten Axt nur langsam voran.",
            ],
        )
    } else if leer {
        reihum(
            0,
            tag,
            &[
                "{n}: Für den Bau brauchen wir noch {m}. Unser Vorrat ist aufgebraucht.",
                "{n}: Wir haben nichts mehr auf Vorrat und brauchen noch {m}.",
                "{n}: Wir brauchen noch {m}, doch davon ist nichts mehr da.",
                "{n}: Zum Weiterbauen brauchen wir noch {m}. Davon haben wir nichts mehr übrig.",
            ],
        )
    } else if nacht {
        reihum(
            1,
            tag,
            &[
                "{n}: Die Leute sind für heute fertig. Morgen bauen sie weiter.",
                "{n}: Bis morgen früh ruht die Arbeit auf der Baustelle.",
                "{n}: Morgen früh geht es mit dem Bau weiter.",
            ],
        )
    } else if fehlt.is_some() && welt.kommt(b.id, w) > 0 {
        reihum(
            2,
            tag,
            &[
                "{n}: Wir brauchen noch {m}. Die Träger wissen schon Bescheid.",
                "{n}: Es ist schon jemand unterwegs. Wir brauchen noch {m}.",
                "{n}: Auf {m} warten wir noch. Die Träger sind schon dabei.",
                "{n}: Wir brauchen noch {m}. Fürs Tragen haben wir schon jemanden gefunden.",
                "{n}: Ich hab den Trägern gesagt, dass wir hier noch {m} brauchen.",
                "{n}: Wir warten noch auf {m}. Es hat sich schon jemand auf den Weg gemacht.",
            ],
        )
    } else if fehlt.is_some() && welt.gezaehlt(w)[0] < k as u32 {
        // Some of it is there, but not enough: nobody says the store is full then.
        reihum(
            6,
            tag,
            &[
                "{n}: Wir brauchen noch {m}. Im ganzen Dorf haben wir nur {d}.",
                "{n}: Wir brauchen noch {m}, haben aber nur {d} auf Vorrat.",
                "{n}: Zum Weiterbauen brauchen wir noch {m}. Mehr als {d} haben wir nicht.",
            ],
        )
    } else if fehlt.is_some() && !welt.dorf().any(|m| m.tauglich() && m.arbeit.is_none()) {
        reihum(
            3,
            tag,
            &[
                "{n}: Wir brauchen noch {m}. Genug ist da, nur hat keiner die Hände frei.",
                "{n}: Wir warten auf {m}. Im Augenblick kann uns niemand etwas herbringen.",
                "{n}: Auf {m} warten wir noch. Wir hätten genug, wenn nur einer Zeit zum Tragen hätte.",
            ],
        )
    } else if fehlt.is_some() {
        reihum(
            4,
            tag,
            &[
                "{n}: Wir warten noch auf {m}. Wir haben genug davon, es muss bloß noch jemand holen.",
                "{n}: Wir brauchen noch {m}. Im Dorf ist genug da, bloß hier auf der Baustelle noch nicht.",
                "{n}: Wir brauchen noch {m}. Genug ist da, es muss bloß noch jemand hertragen.",
            ],
        )
    } else {
        reihum(
            5,
            tag,
            &[
                "{n}: Zum Weiterbauen ist alles da.",
                "{n}: Alles, was wir brauchen, liegt bereit. Die Leute müssen nur noch fertigbauen.",
                "{n}: Was wir zum Bauen brauchen, liegt schon an Ort und Stelle.",
                "{n}: Wir haben beisammen, was wir zum Weiterbauen brauchen.",
                "{n}: Am Material fehlt es uns hier nicht mehr.",
            ],
        )
    };
    Some(t.replace("{n}", n).replace("{m}", &stueck(k as u32, w)).replace("{d}", &welt.gezaehlt(w)[0].to_string()))
}
/// Before the axe falls on something that is lived in, worked in or full.
pub fn abriss_frage(welt: &Welt, id: u32) -> String {
    let f = welt.abriss_folgen(id);
    let Some(b) = welt.bau(id) else { return String::new() };
    let nr = id as u64 + welt.tag() as u64;
    if let Some(h) = welt.haushalte.iter().find(|h| h.haus == Some(id)) {
        return fassung(
            nr,
            &[
                "Wollt Ihr Familie {f} wirklich das Haus abreißen? Dann klickt noch einmal.",
                "Familie {f} wohnt noch hier. Wollt Ihr wirklich abreißen, dann klickt noch einmal.",
                "Hier lebt Familie {f}. Klickt noch einmal, wenn Ihr das Haus wirklich abreißen wollt.",
            ],
        )
        .replace("{f}", &h.name);
    }
    if f.anbauten > 0 {
        let k = if f.anbauten == 1 { "der Anbau" } else { "alles, was dranhängt," };
        return haus(
            fassung(nr, &["Wenn Ihr noch einmal klickt, reißt Ihr {den} ab und {k} gleich mit.", "Beim Abriss fällt auch {k} weg. Klickt noch einmal, um {den} abzureißen."]),
            b.art,
        )
        .replace("{k}", k);
    }
    if f.haende > 1 {
        return haus(
            fassung(
                nr,
                &[
                    "{n}: Hier arbeiten {k} Leute. Klickt Ihr noch einmal, lassen wir den Bau abreißen.",
                    "Hier arbeiten noch {k} Leute. Klickt noch einmal, wenn Ihr {den} trotzdem abreißen wollt.",
                ],
            ),
            b.art,
        )
        .replace("{k}", &f.haende.to_string());
    }
    if f.haende > 0 {
        return haus(
            fassung(
                nr,
                &[
                    "{n}: Hier arbeitet noch jemand. Noch ein Klick und der Arbeitsplatz ist weg.",
                    "Reißt Ihr {den} ab, hat hier jemand keine Arbeit mehr. Seid Ihr sicher, dann klickt noch einmal.",
                    "Hier arbeitet noch jemand. Wollt Ihr {den} trotzdem abreißen? Dann klickt noch einmal.",
                ],
            ),
            b.art,
        );
    }
    haus(
        fassung(
            nr,
            &[
                "{Der} ist noch voll. Klickt Ihr noch einmal, müssen wir vor dem Abriss alles hinaustragen.",
                "Hier liegen noch Waren. Klickt noch einmal, wenn Ihr wirklich abreißen wollt.",
            ],
        ),
        b.art,
    )
}
/// The axe has been ordered, or called back.
pub fn abriss(welt: &Welt, id: u32, bleibt: bool) -> String {
    let nr = id as u64 + (welt.zeit / 7.) as u64;
    let w: &[&str] = if bleibt {
        &[
            "Gut, dann lassen wir das mit dem Abriss. {Der} bleibt stehen.",
            "Wie Ihr wünscht, wir reißen nichts ab. {Der} bleibt stehen.",
            "Ich sag den Leuten gleich, dass sie das Gebäude stehen lassen sollen.",
        ]
    } else {
        &[
            "{Der} wird abgerissen, wenn Ihr es Euch nicht gleich noch anders überlegt.",
            "{n}: Ich hab den Leuten gesagt, dass sie hier abreißen sollen.",
            "Ich geb den Leuten Bescheid, dass sie mit dem Abriss anfangen dürfen.",
        ]
    };
    welt.bau(id).map_or(String::new(), |b| haus(fassung(nr, w), b.art))
}
/// At half past four in the morning nobody has knocked off. They sleep.
pub fn lage_um(l: Lage, stunde: f32) -> &'static str {
    if l == Lage::Feierabend && !(5. ..21.).contains(&stunde) { "Schläft" } else { lage(l) }
}
pub fn lage(l: Lage) -> &'static str {
    match l {
        Lage::Bau => "Im Bau",
        Lage::WartetBau(_) => "Wartet auf Material",
        Lage::Arbeitet => "Arbeitet",
        Lage::Feierabend => "Feierabend",
        Lage::Steht => "Steht still",
        Lage::Leer => "Die Ader ist leer",
        Lage::KeineHand => "Niemand arbeitet hier",
        Lage::Fehlt(_) => "Wartet auf Ware",
        Lage::Voll => "Alles voll",
        Lage::Genug => "Genug davon da",
        Lage::KeinBaum => "Kein Baum mehr in der Nähe",
        Lage::Roden => "Erst roden, dann bauen",
        Lage::Waechst => "Wächst von allein",
        Lage::Winterruhe => "Wartet auf die Saatzeit",
        Lage::Kaputt => "Angekokelt",
        Lage::Ruht | Lage::Bewohnt => "",
    }
}
/// A house in flames, a hole in the roof, or four walls and a chimney: the sign beside it, and what is to be done.
pub fn brandlage(b: &regeln::bauen::Bau) -> Option<(&'static str, &'static str)> {
    if b.brand() > 0. {
        Some(("Brennt!", "Es brennt! Wer Hände frei hat, holt Wasser."))
    } else if b.schaden() >= 0.75 {
        Some(("Ausgebrannt", "Das Gebäude ist ausgebrannt. Für die Reparatur brauchen die Leute viele Bretter."))
    } else if b.schaden() > 0. {
        Some(("Angekokelt", "Das Feuer hat das Gebäude beschädigt. Für die Reparatur brauchen die Leute Bretter."))
    } else {
        None
    }
}
/// The same, and what one can do about it.
pub fn lage_warum(l: Lage) -> &'static str {
    match l {
        Lage::KeineHand => "Hier arbeitet niemand. Klick auf einen freien Arbeitsplatz, um jemanden einzuteilen.",
        Lage::Voll => "Das Regal ist voll. Es muss erst jemand etwas wegtragen.",
        Lage::Genug => "Es ist genug davon da. Weiter geht es, wenn etwas fehlt.",
        Lage::KeinBaum => "In der Nähe stehen keine Bäume mehr. Such eine andere Stelle im Wald.",
        Lage::Steht => "Du hast die Arbeit hier angehalten.",
        Lage::Leer => "Die Ader ist erschöpft. Die Bodenschau zeigt dir weitere Vorkommen.",
        Lage::Kaputt => "Für die Reparatur nach dem Brand brauchen die Leute Bretter.",
        Lage::Winterruhe => "Die Leute säen bis zum Frühsommer und im Herbst.",
        l => lage(l),
    }
}
/// How much can still be done with the tools of this house.
pub fn werkzeug_reicht(a: Art, n: u32) -> String {
    use super::handel::stueck;
    use Art::*;
    let arbeit = match a {
        Saege | Holzfaeller => stueck(n, Ware::Stamm),
        Muehle | Braukeller => stueck(n, Ware::Korn),
        Backstube => stueck(n, Ware::Mehl),
        Salzerei => stueck(n, Ware::Salz),
        Fischer => stueck(n, Ware::Fisch),
        Foerster => format!("{n} {}", if n == 1 { "jungen Baum" } else { "junge Bäume" }),
        Acker | Weide => format!("{n} {}", if n == 1 { "Handgriff" } else { "Handgriffe" }),
        _ => format!("{n} Brocken"),
    };
    format!("Das Werkzeug reicht noch für etwa {arbeit}.")
}
