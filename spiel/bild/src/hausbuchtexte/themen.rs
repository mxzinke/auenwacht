//! The pages about everything that is neither a house nor a ware.
use super::*;

pub(super) fn gross(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |a| a.to_uppercase().chain(c).collect())
}
fn jahreszeiten(f: impl Fn(usize) -> String) -> Vec<Stueck> {
    (0..4).map(|i| Bild(z("zeit", ["fruehling", "sommer", "herbst", "winter"][i]), f(i), texte::JAHRESZEIT[i])).collect()
}
/// Reasons for a mood, each with its weight.
fn gruende(v: &[(Grund, f32)]) -> Vec<Stueck> {
    v.iter().map(|&(g, n)| Stueck::Wiegt(("grund", crate::tafel::grund(g)), texte::grund(g), g.wiegt(n))).collect()
}
fn zeichenliste(v: &[(&'static str, &'static str, &'static str)]) -> Vec<Stueck> {
    v.iter().map(|&(o, n, was)| Stueck::Zelle(z(o, n), was)).collect()
}
fn lohn(v: &[Anliegen]) -> Vec<Stueck> {
    v.iter()
        .flat_map(|&a| {
            let (o, n) = crate::tafel::anliegen(a);
            [Bild((o, n), String::new(), texte::bitte(a)), Klebt, taler(a.lohn())]
        })
        .collect()
}
/// How much faster than on a dry trail, or on a wet one.
fn flott(karre: bool, decke: Decke, nass: f32) -> String {
    let i = decke as u8 + 1;
    format!("+{:.0} %", (schwung(1., i, karre, nass) / schwung(1., 0, karre, nass) - 1.) * 100.)
}
pub(super) fn thema(x: Thema) -> Eintrag {
    let (kurz, reihen, text, wendelin): (&str, Vec<Reihe>, String, &str) = match x {
        T::Bauen => (
            "Vom Bauplatz zum Haus.",
            vec![reihe(
                "Der Reihe nach",
                vec![
                    Bild(z("zeiger", "axt_64"), String::new(), "Bäume auf dem Bauplatz fallen zuerst"),
                    Pfeil,
                    Bild(z("lage", "wartet"), String::new(), "Freie Leute tragen das Material hin"),
                    Pfeil,
                    Bild(z("lage", "bau"), String::new(), "Dann wird gebaut"),
                    leute("bis zu 4"),
                ],
            )],
            "Zuerst fallen die Bäume auf dem Platz, dann kommt das Material, dann wird gebaut. Tragen und bauen tun die Leute ohne feste Arbeit. Mit dem Knopf „zuerst“ kommt eine Baustelle vor allen anderen dran. Neue Häuser kommen eins nach dem anderen dazu.".into(),
            "Dort, wo Ihr den kleinen Hügel seht, hab ich mal ein Haus gebaut.",
        ),
        T::Betrieb => (
            "Drei Einstellungen für jeden Betrieb.",
            vec![
                reihe("Einstellung", vec![Bild(z("lage", "genug"), String::new(), "Bei Bedarf"), wort("bei Bedarf"), Bild(z("lage", "arbeitet"), String::new(), "Immer"), wort("immer"), Bild(z("lage", "steht"), String::new(), "Steht still"), wort("steht still")]),
                reihe(
                    "Dauert länger",
                    vec![w(Ware::Werkzeug, ""), wort(format!("fehlt: ×{}", komma(STUMPF))), Zeile, t(T::Not), wort(format!("Hunger oder Kälte: ×{}", komma(ELEND))), Zeile, t(T::Laune), wort(format!("Laune: bis {:.0} % mehr oder weniger", LUST * 100.))],
                ),
            ],
            "„Bei Bedarf“ hört auf, sobald genug davon im Dorf liegt, und fängt von selbst wieder an. „Immer“ macht weiter, bis der Platz voll ist. Bei „steht still“ gehen die Leute und suchen sich etwas anderes.".into(),
            "Es gibt noch eine vierte Einstellung. Die heißt Mittagspause.",
        ),
        T::Lagern => (
            "Wohin mit dem Zeug?",
            vec![
                reihe("Platz für", [Art::Lager, Art::Burg, Art::Keller, Art::Marktplatz].map(|a| zu(Seite::Bau(a), a.platz())).into()),
                reihe("Verdirbt", vec![w(Ware::Fisch, ""), w(Ware::Brot, ""), Bild(z("lage", "wartet"), format!("1 von {VERDIRBT} jede Nacht"), "So viel verdirbt"), Zeile, wort("nie im"), b(Art::Keller)]),
            ],
            format!("Fisch und Brot halten die erste Nacht. Was dann noch liegt, schrumpft jede weitere Nacht: Von {VERDIRBT} Ladungen verdirbt eine. Nur im Keller hält es ewig."),
            "Als mich der Fisch von vorgestern aus dem Fass gegrüßt hat, hab ich höflich zurückgegrüßt.",
        ),
        T::Tragen => (
            "Alles wird getragen. Alles.",
            vec![
                reihe("Einer trägt", [Ware::Stamm, Ware::Bretter, Ware::Brot].map(|x| w(x, x.last())).into()),
                reihe("Ein Karren", vec![b(Art::Karrenschuppen), w(Ware::Stamm, fuhrlast(Ware::Stamm, false)), w(Ware::Bretter, fuhrlast(Ware::Bretter, false)), w(Ware::Brot, fuhrlast(Ware::Brot, false))]),
                reihe("Ein Ochse", vec![b(Art::Ochsenstall), w(Ware::Stamm, fuhrlast(Ware::Stamm, true)), w(Ware::Bretter, fuhrlast(Ware::Bretter, true)), w(Ware::Brot, fuhrlast(Ware::Brot, true))]),
                reihe("Schneller", vec![t(T::Strassen), b(Art::Weg)]),
            ],
            "Weite Wege sind der häufigste Grund, warum etwas stockt. Bau Lager nah an die Werkstätten. Für Schweres lohnen sich Karren und Ochsen, für beide lohnt sich eine feste Straße.".into(),
            "Zum Glück wiegt die ganze Verantwortung nichts, die ich hier tragen muss.",
        ),
        T::Abreissen => (
            "Weg damit, aber ordentlich.",
            vec![reihe("Kommt zurück", vec![Bild(z("knopf", "abriss"), String::new(), "Abreißen"), Pfeil, wort("rund zwei Drittel vom Material"), Zeile, Bild(z("lage", "voll"), String::new(), "Was im Haus lag"), Pfeil, wort("alles, was darin lag")])],
            "Nach dem Klick hast du einen Moment Zeit, es dir anders zu überlegen. Dann wird das Haus Stück für Stück abgetragen. Die Burg lässt sich nicht abreißen, die Kirche nur, solange der Chor nicht steht.".into(),
            "Dass ich beim Abreißen so geschickt bin, merk ich meist erst, wenn schon alles daliegt.",
        ),
        T::Essen => (
            "Einmal am Tag, am Abend.",
            vec![
                reihe("Am Tag", vec![Bild(z("knopf", "leute"), format!("{JE_LAST:.0}"), "Köpfe"), wort("teilen sich eine Ladung")]),
                reihe("Zuerst", Ware::ESSEN.iter().enumerate().flat_map(|(k, &x)| if k > 0 { vec![Pfeil, w(x, "")] } else { vec![w(x, "")] }).collect()),
                reihe("Wann", vec![Bild(z("zeit", "sonnenuhr"), "20 bis 23 Uhr".into(), "Abendessen")]),
            ],
            "Auf den Tisch kommt zuerst, was schnell verdirbt. Hat die Familie nichts im Haus, holt jemand etwas aus dem nächsten Lager. Zwei oder mehr verschiedene Speisen in vier Mahlzeiten machen gute Laune.".into(),
            "Vorgestern gab es Kohl und gestern gab es Kohl. Für heute war uns eine Überraschung versprochen, und es war Kohl.",
        ),
        T::Waerme => (
            "Was ein Haus am Tag verheizt.",
            vec![
                reihe("Brennholz", jahreszeiten(|i| komma((HEIZT[i] * 10.).round() / 10.))),
                reihe("Hilft", vec![w(Ware::Kohle, "3×"), wort("so lange"), w(Ware::Tuch, "½"), wort("so viel Holz")]),
                reihe("Ohne Feuer", jahreszeiten(|i| if BISS[i] > 0. { format!("+{} Tag", komma(BISS[i])) } else { "–".into() })),
            ],
            "Gemessen in Ladungen je Familie und Tag. Geht das Feuer aus, sammelt sich Kälte an, im Winter mehr als ein Tag je Tag. Am warmen Ofen geht sie wieder weg, im Winter langsamer als sonst. Ein strenger Winter braucht noch mehr. Leg das Holz im Herbst zurück, denn im Winter bringen die Wagen kaum etwas davon. Ist es alle, hacken die Familien am Haus ein paar Stämme klein. Warm genug wird es davon nicht.".into(),
            "Wie gern würd ich im Winter den Ofen umarmen, wenn ich mir dabei nicht den Bauch versengte!",
        ),
        T::Not => (
            "Was Hunger und Kälte anrichten.",
            vec![reihe("Nach", {
                let folge = |n: &str, i: usize, was: &'static str| [Bild(z(if i == 2 { "knopf" } else { "grund" }, n), String::new(), was), wort(format!("{} Tagen: {was}", komma(FOLGEN[i])))];
                let mut v = vec![];
                for (n, i, was) in [("krank", 0, "jemand kann krank werden"), ("koffer", 1, "die Familie packt"), ("trauer", 3, "Kranke können sterben"), ("weg", 2, "sie zieht fort")] {
                    if !v.is_empty() {
                        v.push(Zeile);
                    }
                    v.extend(folge(n, i, was));
                }
                v
            })],
            format!("Jeder Abend ohne Essen zählt einen Tag Hunger, ein sattes Abendessen nimmt {ERHOLT:.0} wieder weg. Kranke arbeiten nicht. Sterben kann nur, wer krank ist und für wen es im ganzen Dorf weder Feuer noch Essen gibt. Alte und Kinder trifft es zuerst. Sind Hunger und Kälte unter einem Tag, werden alle gesund. Wer nur deshalb fortwollte, packt wieder aus."),
            "Als ich neulich zwei Tage krank im Bett lag, ging im Dorf alles ein wenig besser als sonst.",
        ),
        T::Laune => {
            use Grund::*;
            (
                "Was gute und was schlechte Laune macht.",
                vec![
                    reihe("Hebt", gruende(&[(Fest, 1.), (Stolz, 1.), (Wort, 1.), (Satt, 1.), (Abwechslung, 2.), (Bier, 1.), (Tuch, 1.), (Dach, 1.), (Sicher, 1.), (Warm, 1.), (Strasse, 1.), (Schoen, 1.)])),
                    reihe("Drückt", gruende(&[(Hunger, 1.), (Kalt, 1.), (Trauer, 1.), (Wortbruch, -1.), (Groll, -1.), (KeinDach, 2.), (Angst, 1.), (Zank, 1.), (Abgewiesen, 1.), (Allein, 2.), (Matsch, 1.), (KeinSold, 1.), (KeinBier, 1.), (KeinTuch, 1.), (Eintoenig, 1.)])),
                    reihe("Schönes Dorf", vec![t(T::Vorhaben), b(Art::Stadtkirche), t(T::Meister)]),
                ],
                format!("Jede Familie zählt zusammen, was sie freut und ärgert. Bei mehr als {:.0} von 100 Punkten gilt sie als froh. Frohe Leute arbeiten schneller, locken neue Familien an und zählen für den nächsten Rang. Wer dich mag, zahlt ehrlich Steuern und meldet sich freiwillig zum Dienst.", regeln::beliebt::punkte(FROH)),
                "Ich bin eigentlich immer guter Dinge, auch wenn man mir’s seit Jahren nicht mehr ansieht.",
            )
        }
        T::Zuzug => (
            "Wann neue Familien kommen.",
            vec![
                reihe("Nötig", vec![b(Art::Wohnhaus), wort("ein leeres Haus"), Zeile, Bild(z("grund", "dach"), String::new(), "Alle haben ein Dach"), wort("niemand schläft in der Halle"), Zeile, t(T::Essen), wort("niemand hungert zwei Abende"), Zeile, t(T::Laune), wort("die Laune ist im Schnitt nicht schlecht")]),
                reihe("Essen im Lager", vec![Bild(z("zeit", "sommer"), komma(speisekammer(false)), "Frühling und Sommer"), Bild(z("zeit", "winter"), komma(speisekammer(true)), "Herbst und Winter"), wort("Ladungen je Familie")]),
                reihe("Uhrzeit", vec![Bild(z("zeit", "sonnenuhr"), format!("{} Uhr", ANKUNFT[0]), "Jeden Morgen"), Bild(z("rang", "hofdorf"), format!("auch {} Uhr", ANKUNFT[1]), "Bis zum Hofdorf")]),
                reihe("Noch mehr", vec![t(T::Markttag), t(T::Laune), b(Art::Gaestekammer), t(T::Nachbarn)]),
            ],
            "Alle Punkte müssen stimmen. Ein verpasstes Abendessen verzeihen Fremde, zwei hintereinander nicht. Wer oder was gerade aufhält, siehst du am leeren Haus und oben auf dem Blatt „Leute“. Sonst kommt eine Familie auf einmal. Ist ein Händler da, kommen mehr. Warum welche fortziehen, steht unter „Not und Krankheit“.".into(),
            "Hoffentlich ist unter den neuen Leuten einer, der meine Witze noch nicht kennt!",
        ),
        T::Arbeit => (
            "So finden Leute und Arbeit zusammen.",
            vec![
                reihe("Von selbst", vec![Bild(z("lage", "keinehand"), String::new(), "Freie Stelle"), Pfeil, Bild(z("knopf", "leute"), String::new(), "Freie Leute"), wort("wer am nächsten wohnt")]),
                reihe("Von Hand", vec![Bild(z("knopf", "leute"), String::new(), "Jemanden anklicken"), Pfeil, Bild(z("knopf", "rechts"), String::new(), "Rechtsklick aufs Haus"), wort("Rechtsklick aufs Haus")]),
                reihe("Bleiben frei", vec![wort("bei 6 Familien"), leute(bleibt_frei(6)), wort("bei 18"), leute(bleibt_frei(18))]),
            ],
            "Jeder Betrieb bekommt erst eine Hand, dann die zweite. Ein paar Leute bleiben mit Absicht ohne Stelle, denn jemand muss tragen und bauen. Wen du selbst hinschickst, der bleibt dort.".into(),
            "Wo ich meine beiden freien Hände versteckt hab, verrat ich Euch lieber nicht.",
        ),
        T::Bitten => (
            "Wer am Burgtor oder am Lagerfeuer wartet, will etwas.",
            vec![
                reihe("Dank", lohn(&[Anliegen::Dach, Anliegen::Wache, Anliegen::Fest, Anliegen::Tuch, Anliegen::Werkzeug, Anliegen::Weg, Anliegen::Holz, Anliegen::Essen, Anliegen::Bier])),
                reihe("Zeit", vec![
                    Bild(z("knopf", "frage"), "1 Tag".into(), "So lange wartet jemand auf Ja oder Nein"),
                    Bild(z("grund", "wort"), format!("{} bis {}", crate::tafel::antwort::dauerwort(Anliegen::Holz.frist(true) as f32 * 24.), crate::tafel::antwort::dauerwort(Anliegen::Fest.frist(true) as f32 * 24.)), "So lange gilt dein Wort"),
                ]),
            ],
            "Sag nur ja, wenn du es schaffst. Gehaltenes Wort bringt Taler und viel gute Laune. Gebrochenes Wort ärgert mehr als ein Nein. Gar keine Antwort zählt als Nein.".into(),
            "Gestern wollt einer meine Mütze haben, da hab ich erst mal um Bedenkzeit gebeten.",
        ),
        T::Tag => {
            let hell = |g: f32| {
                let (auf, ab) = regeln::welt::sonne_am(g);
                format!("{} bis {}", stunde(auf), stunde(ab))
            };
            (
                "Ein Tag dauert 18 Minuten, die Nacht darin nur zwei.",
                vec![
                    reihe("Hell", vec![Bild(z("zeit", "sommer"), hell(0.375), "Mitten im Sommer"), Bild(z("zeit", "winter"), hell(0.875), "Mitten im Winter")]),
                    reihe(
                        "Uhrzeiten",
                        vec![
                            t(T::Zuzug),
                            wort(format!("{} Uhr: neue Familien", ANKUNFT[0])),
                            Zeile,
                            geh(Seite::Rang(Rang::Hofdorf)),
                            wort("17 Uhr: Prüfung für den nächsten Rang"),
                            Zeile,
                            b(Art::Taverne),
                            wort("ab 17 Uhr: Ausschank"),
                            Zeile,
                            t(T::Essen),
                            wort("ab 20 Uhr: Abendessen"),
                            Zeile,
                            t(T::Diebe),
                            wort("ab 23 Uhr: Diebe"),
                        ],
                    ),
                ],
                format!("Gearbeitet wird bis zum Abend, im Winter eine Stunde kürzer. Nachts schlafen alle nur kurz. Fischer stehen eine Stunde früher auf, Bäcker schon um {BACKZEIT:.0} Uhr. An der Sonnenuhr stellst du die Zeit schneller oder hältst sie an."),
                "In aller Früh muss ich erst den Hahn wecken, damit er mich weckt.",
            )
        }
        T::Jahr => (
            "Zwei Tage aus jedem Monat.",
            vec![
                reihe("Frühling", vec![Bild(z("zeit", "fruehling"), String::new(), "Frühling"), b(Art::Acker), wort("säen"), w(Ware::Wolle, ""), wort("scheren")]),
                reihe("Sommer", vec![Bild(z("zeit", "sommer"), String::new(), "Sommer"), b(Art::Acker), wort(format!("säen bis {}", am(SAATSCHLUSS))), w(Ware::Brennholz, ""), wort("zurücklegen")]),
                reihe("Herbst", vec![Bild(z("zeit", "herbst"), String::new(), "Herbst"), w(Ware::Korn, ""), w(Ware::Kohl, ""), wort("ernten"), t(T::Markttag), wort(format!("Jahrmarkt {}", am(JAHRMARKT)))]),
                reihe("Winter", vec![Bild(z("zeit", "winter"), String::new(), "Winter"), t(T::Waerme), wort("viel heizen"), w(Ware::Fisch, ""), wort("weniger Fisch")]),
            ],
            format!("Aus jedem Monat erleben wir zwei Tage, das ganze Jahr hat also {JAHR}. Der Winter beginnt immer {} und dauert bis Ende Hornung (Februar). Was bis dahin nicht im Lager liegt, musst du kaufen oder borgen. Ab dem Herbstmond (September) steht oben unter dem Jahresband, wie lange Essen und Brennholz reichen. Klick darauf, dann siehst du, was du im Winter bestimmen kannst.", am(WINTER)),
            "Der Winter ist gar nicht so schlimm. Man muss nur bis zum Frühling schlafen.",
        ),
        T::Gebiete => (
            "Drei Wege zu mehr Land.",
            vec![
                reihe("Kaufen", vec![taler(""), Pfeil, Bild(z("knopf", "karte"), String::new(), "Auf der Karte der Ländereien"), wort("Preis steht auf der Karte")]),
                reihe("Besiedeln", vec![b(Art::Vorposten), Pfeil, wort("gehört dir, sobald er steht")]),
                reihe("Erobern", vec![t(T::Wachen), Pfeil, t(T::Raeuber), wort("wo Räuber lagern")]),
            ],
            "Bauen kannst du nur auf eigenem Land. Jedes Gebiet hat etwas anderes: Wald, Fels, Wasser, guten Boden. Vertreibst du Räuber, kommen am nächsten Tag ihre Freunde, dafür bleibt ihre Beute liegen.".into(),
            "Land kann man nie genug haben. Man muss es ja nicht fegen.",
        ),
        T::Adern => {
            let [wenig, viel] = regeln::tal::ADERMENGE;
            (
                "Eisen und Kohle unter der Erde.",
                vec![
                    reihe("Finden", vec![Bild(z("knopf", "boden"), String::new(), "Bodenschau, neben der Karte"), Pfeil, Bild(z("knopf", "schuerfer"), String::new(), "Schürfer schicken"), Pfeil, b(Art::Stollen)]),
                    reihe("Darin", vec![w(Ware::Eisen, ""), wort("oder"), w(Ware::Kohle, ""), wort(format!("{wenig} bis {viel} Ladungen"))]),
                ],
                "Die Bodenschau zeigt mögliche Adern. Schick einen Schürfer hin, um sicherzugehen. Abgebaute Adern füllen sich nie wieder.".into(),
                "Beim Graben bin ich auf einen Maulwurf gestoßen, dem war mein Besuch wohl nicht recht.",
            )
        }
        T::Wald => {
            let tage = |von: f32| ((regeln::land::REIF - von) / regeln::land::ZUWACHS).round();
            (
                "Bäume wachsen nach, nur langsam.",
                vec![
                    reihe("Ein Baum", vec![wort("gibt"), w(Ware::Stamm, "1 bis 2")]),
                    reihe("Wächst", vec![b(Art::Foerster), wort(format!("rund {:.0} Tage bis zur Axt", tage(regeln::land::SETZLING)))]),
                    reihe("Umkreis", vec![b(Art::Holzfaeller), wort(format!("{REVIER:.0} m"))]),
                ],
                "Der Holzfäller nimmt nur Bäume, die groß genug sind. Ist sein Umkreis leer, ziehst du ihn in einen anderen Wald. Mit einem Förster daneben reicht derselbe Wald viel länger.".into(),
                "Zwei Stunden lang hat mir die alte Eiche geduldig zugehört, dann ist sie umgefallen.",
            )
        }
        T::Boden => {
            let [arm, gut] = [KARG, SATT].map(|x| (GARBEN * x).round());
            (
                "Guter Boden, mehr Korn und Hopfen.",
                vec![reihe("Je Acker", vec![Bild(z("knopf", "boden"), String::new(), "Bodenschau, neben der Karte"), wort("blass"), w(Ware::Korn, arm), Pfeil, wort("sattgrün"), w(Ware::Korn, gut)])],
                "Beim Setzen von Acker und Hopfengarten siehst du, wie viel der Boden bei guter Pflege trägt. Hältst du einen Acker in der Hand, leuchten die drei besten Plätze am Hof.".into(),
                "Ich hab die Erde eigens für Euch gekostet, doch außer Erde schmeck ich da nichts heraus.",
            )
        }
        T::Steuer => (
            "Was die Leute an dich zahlen.",
            vec![
                reihe("Steuer", vec![Bild(z("grund", "steuer"), format!("0 bis {HOECHSTSATZ} %"), "Du stellst sie auf dem Markt ein"), wort("vom Verdienst und von jedem Handel")]),
                reihe("Die Leute", vec![Bild(z("grund", "dank"), format!("unter {ZEHNT} %"), "Niedrige Steuer"), wort("sind froh"), Zeile, Bild(z("grund", "groll"), format!("über {ZEHNT} %"), "Hohe Steuer"), wort("murren, jeden Tag ein bisschen mehr")]),
                reihe("Zu Fuß", vec![Bild(z("knopf", "schuh"), String::new(), "Jemand geht von Tür zu Tür"), wort(format!("jedes Haus alle {STEUERTAGE} Tage")), Pfeil, b(Art::Burg)]),
                reihe("Rücklage", vec![b(Art::Burg), taler(RUECKLAGE), wort("bleiben am Anfang immer liegen")]),
            ],
            "Jede Familie verdient ihr eigenes Geld mit Arbeit und mit dem, was wir verkaufen, und gibt es auf dem Markt wieder aus. Dein Anteil zählt erst, wenn er in der Burg ankommt, und das wissen leider auch die Räuber. Für die Stimmung zählt morgens der höchste Satz seit dem letzten Morgen. Unzufriedene Familien verstecken Geld und Waren. Fehlt jemandem das Geld für Essen oder Holz, hilft deine Truhe aus.".into(),
            "Darf ich beim Zählen helfen? Ich pass auch auf, dass kein Taler unter den Tisch rollt, und wenn doch, such ich ihn gern.",
        ),
        T::Markttag => (
            "Jeden Tag, und ganz von allein.",
            vec![
                reihe("Es kommen", vec![Bild(z("rang", "dorf"), kommen(Rang::Dorf).to_string(), "Bis zum Dorf"), Bild(z("rang", "marktflecken"), kommen(Rang::Marktflecken).to_string(), "Ab dem Marktflecken"), wort(format!("Händler in {} Tagen, mal keiner, mal zwei", regeln::markt::SPANNE))]),
                reihe("Ohne Markt", vec![t(T::Haendler(Gast::Kraemer)), wort("nur er")]),
                reihe("Jeden Tag", vec![b(Art::Marktplatz), wort("unsere eigenen Stände, wenn etwas übrig ist")]),
                reihe("Standgeld", vec![Bild(z("rang", "dorf"), (STANDGELD * Rang::Dorf as i32).to_string(), "Im Dorf"), Bild(z("rang", "marktflecken"), (STANDGELD * Rang::Marktflecken as i32).to_string(), "Im Marktflecken"), Bild(z("rang", "stadt"), (STANDGELD * Rang::Stadt as i32).to_string(), "In der Stadt"), wort("Taler von jedem Händler")]),
                reihe("Länger", vec![b(Art::Gaestekammer), wort("bis zum nächsten Mittag"), Zeile, b(Art::Gaestehaus), wort("bis zum nächsten Abend")]),
                reihe("Jahrmarkt", vec![Bild(z("zeit", "herbst"), String::new(), "Am letzten Herbsttag"), wort(format!("{}, und mit", am(JAHRMARKT))), b(Art::Marktkreuz), wort(format!("auch {}", am(MAIMARKT)))]),
            ],
            format!("Händler bleiben bis zum Abend, gebracht wird aber nur bis gegen {} Uhr. Auf dem Jahrmarkt nehmen und bringen sie mehr, ehe sich der Preis bewegt.", stunde((SCHLUSS * 2.).round() / 2.)),
            "Kommst du nachher mit rüber auf den Markt? Allein kauf ich immer nur Honigkuchen und bring wieder kein Brot mit.",
        ),
        T::Preise => (
            "Was den Preis bewegt.",
            vec![
                reihe("Am Anfang", vec![taler("Wert + 1"), wort("beim Kaufen"), taler("Wert"), wort("beim Verkaufen")]),
                reihe("Bewegt sich", vec![wort("um 1 Taler nach"), w(Ware::Stamm, regeln::markt::je_taler(Ware::Stamm, false)), w(Ware::Bretter, regeln::markt::je_taler(Ware::Bretter, false)), w(Ware::Bier, regeln::markt::je_taler(Ware::Bier, false)), wort("Ladungen"), Zeile, wort("Jahrmarkt: doppelt so viele")]),
                reihe("Länger stabil", vec![b(Art::Glockenturm), wort(format!("+{}", regeln::markt::MEHR)), Bild(z("grund", "wort"), format!("bis +{}", 3 * regeln::markt::MEHR), "Guter Kunde: Wer viel mit einem Händler handelt, bekommt festere Preise")]),
                reihe("Sinkt", vec![Bild(z("lage", "voll"), String::new(), "Die Täler sind satt"), wort("um 1 je"), Bild(z("rang", "marktflecken"), format!("{SATT_AB:.0}"), "Im Marktflecken"), Bild(z("rang", "stadt"), format!("{:.0}", SATT_AB + RUF), "In der Stadt"), wort("Ladungen einer Ware"), Zeile, b(Art::Glockenturm), wort(format!("+{GELAEUT:.0}"))]),
                reihe("Billiger", vec![t(T::Strassen), wort("feste Hauptstraße: Waren von weit her −1")]),
            ],
            "Nach der Ernte ist Korn billig, im Winter sind Korn, Kohl, Fisch und Brennholz teurer. Ab dem Marktflecken wird jede Ware billiger, die wir dauernd in Massen verkaufen, und erholt sich, wenn wir sie behalten. Haben zwei Nachbarn Streit, zahlt man für manche Ware ein paar Tage lang mehr.".into(),
            "Bis zwölf komm ich beim Rechnen gut zurecht, dann muss ich mir die Schuhe ausziehen.",
        ),
        T::Verkaufen => (
            "Verkauft wird, was übrig ist.",
            vec![
                reihe("Behalten", vec![Bild(z("knopf", "markt"), String::new(), "Marktknopf unter der Ware"), Pfeil, wort("ein Klick, und davon wird nichts verkauft")]),
                reihe("Bleibt immer", vec![Bild(z("knopf", "bauen"), String::new(), "Was Baustellen noch brauchen"), wort("für Baustellen"), Zeile, Bild(z("grund", "hunger"), String::new(), "Essen, solange jemand hungert"), wort("Essen, wenn jemand hungert"), Zeile, Bild(z("grund", "kalt"), String::new(), "Brennholz, solange jemand friert"), wort("Brennholz, wenn jemand friert")]),
            ],
            "Zuerst kommt, was das Dorf in der nächsten Zeit selbst braucht: Essen und Holz für den Winter, Korn für die Saat, Holz und Stein für die Baustellen. Den Rest bringen die Leute zum Händler. Nur wenn sich etwas in Bergen stapelt, geht es auch unter Wert weg.".into(),
            "Als es hieß, wir verkaufen alles, was keiner braucht, hab ich mich vorsichtshalber versteckt.",
        ),
        T::Bestellen => (
            "Was hier niemand macht.",
            vec![
                reihe("Das Dorf zahlt", vec![w(Ware::Kohl, ""), w(Ware::Brennholz, ""), w(Ware::Salz, ""), w(Ware::Tuch, ""), wort("aus eigenem Geld")]),
                reihe("Du zahlst", vec![w(Ware::Waffen, ""), w(Ware::Stein, ""), w(Ware::Glas, ""), wort("für Wachen und Baustellen, aus der Truhe")]),
                reihe("Eigene Fahrt", vec![wort(format!("ab {LOHNT_DEN_WEG} Ladungen, die uns fehlen"))]),
                reihe("Fuhre vom Nachbarn", vec![geh(Seite::Rang(Rang::Dorf)), w(Ware::Stein, regeln::nachbarfuhre::LADUNG[0].1), Pfeil, taler(200), wort(format!("nach {} Tagen", regeln::nachbarfuhre::TAGE))]),
            ],
            format!("Was fehlt, sagen wir den Händlern, bevor sie losfahren. Dann haben sie es dabei, zu einem festen Preis. Fehlen uns {LOHNT_DEN_WEG} Ladungen oder mehr, kommt einer am nächsten Tag extra dafür. Im Herbst kaufen die Leute schon für den Winter ein. Die Fuhre vom Nachbarn bezahlst du sofort. Sie kommt vor die Burg. Jede weitere kostet in derselben Jahreszeit mehr."),
            "Ich hab doch deutlich „Beeren“ geschrieben! Wer hat denn den Bären hereingelassen?",
        ),
        T::Winterkohl => (
            "Wenn der Winter zu lang wird.",
            vec![reihe("Er leiht", vec![t(T::Haendler(Gast::Kornhaendler)), w(Ware::Kohl, LEIHE.0), wort(format!("je Familie, mindestens {}", LEIHE.1))]), reihe("Er will", vec![Bild(z("zeit", "herbst"), String::new(), "Am nächsten Jahrmarkt"), wort("ein Fünftel mehr zurück")])],
            "Das geht nur einmal im Winter, und nur, wenn weniger als vier Mahlzeiten je Familie da sind. Zurück kommt der Kohl beim nächsten Jahrmarkt, bei dem der Kornhändler da ist.".into(),
            "Kohl auf Borg. Er schmeckt auch geborgt.",
        ),
        T::Sold => (
            "Was Burg und Wache kosten.",
            vec![
                reihe("Ab", vec![geh(Seite::Rang(Rang::Marktflecken)), wort(format!("alle {RUNDE} Tage"))]),
                reihe("Je Wache", vec![Bild(z("gesicht", "wache"), String::new(), "Wache"), taler(SOLD / 2), wort("im ersten Jahr, dann"), taler(SOLD)]),
                reihe("Maurer", vec![b(Art::Burg), taler(UNTERHALT[0]), Plus, taler(UNTERHALT[1]), wort("je Ausbau"), Zeile, b(Art::Mauer), taler(1), wort(format!("je {} Stück aus Holz, Stein zählt doppelt", UNTERHALT[2])), Zeile, wort("im ersten Jahr die Hälfte")]),
            ],
            "Klick oben auf die Taler, dann siehst du, was am Tag kommt und geht. Reicht das Geld nicht, murrt die Wache, und Ziegel fallen. Bleibt der Sold zweimal aus, geht am Tag darauf eine Wache.".into(),
            "Dass ich für meine Arbeit keinen Taler bekomme, sieht man ihr hoffentlich nicht gleich an.",
        ),
        T::Leben => (
            "Kinder kommen, Alte gehen.",
            vec![
                reihe("Ab", vec![geh(Seite::Rang(Rang::Marktflecken))]),
                reihe("Wiege", vec![b(Art::Wohnhaus), wort("ein Bett frei, alle satt und warm"), t(T::Laune)]),
                reihe("Dann", vec![Bild(z("grund", "wiege"), String::new(), "Säugling"), wort("1 Jahr"), Pfeil, wort("Kind, 2 Jahre"), Pfeil, Bild(z("grund", "lehrling"), String::new(), "Lehrling")]),
                reihe("Alter", vec![Bild(z("grund", "trauer"), String::new(), "Abschied"), wort("höchstens einer im Jahr")]),
            ],
            format!("In ein Haus passen {BETTEN} Leute. Groß wird man am ersten Frühlingstag und sucht sich dann eine Lehre. Wer alt ist, sagt zwei Tage vorher Bescheid. Größer wird das Dorf vor allem durch neue Familien."),
            "Auch ich war einmal ein Kind, nur kann’s Euch keiner mehr bezeugen.",
        ),
        T::Winterfragen => (
            "Alle zwei Tage höchstens eine Frage.",
            vec![
                reihe("Öfen", vec![w(Ware::Brennholz, format!("×{}", komma(STUBEN[0]))), wort("alle froh"), w(Ware::Brennholz, format!("×{}", komma(STUBEN[1]))), wort("alle brummen")]),
                reihe("Wanderer", vec![Bild(z("grund", "koffer"), String::new(), "Will ein Bett"), wort("bleibt und packt mit an, oder nur eine Nacht")]),
                reihe("Eis", vec![w(Ware::Brennholz, EISFEUER), Pfeil, w(Ware::Fisch, ""), wort("beißt schneller, oder alle rutschen")]),
            ],
            format!("Bei Öfen und Eis gilt die Wahl {FRAGETAGE} Tage. Mehr heizen geht nur, wenn das Holz bis zum Frühling reicht. Den Wanderer nimmst du auf oder beherbergst ihn über Nacht. Ohne Antwort bleibt alles beim Alten."),
            "Beim ersten Schnee frag ich mich jedes Jahr, wo ich meine Handschuhe gelassen hab.",
        ),
        T::Streng => (
            "Etwa jeder dritte Winter.",
            vec![
                reihe("Ab", vec![geh(Seite::Rang(Rang::Marktflecken)), wort("nie zwei hintereinander")]),
                reihe("Vorzeichen", vec![Bild(z("zeit", "herbst"), String::new(), "Im Herbstmond (September)"), wort("Gänse ziehen früh"), Bild(z("zeit", "zapfen"), String::new(), "Eiszapfen"), wort("an der Sonnenuhr")]),
                reihe("Heizen", vec![t(T::Waerme), w(Ware::Brennholz, format!("×{}", komma(OFEN)))]),
            ],
            format!("Der Herbst verrät ihn. Dann hast du bis {} Zeit, um mehr Holz zu stapeln. Nachts heult es im Wald, aber die Wölfe kommen nicht ins Dorf.", am(WINTER - 1)),
            "Mein linkes Knie weiß schon im Herbst, wie streng der Winter wird, nur glaubt ihm das rechte nie.",
        ),
        T::Fehde => (
            "Ein Herr schickt einen bösen Brief.",
            vec![
                reihe("Ab", vec![geh(Seite::Rang(Rang::Stadt)), wort("höchstens einmal im Jahr")]),
                reihe("Von", vec![Bild(z("grund", "wappen0"), String::new(), "Graf Kuno"), Bild(z("grund", "wappen1"), String::new(), "Frau Walburga"), Bild(z("grund", "wappen2"), String::new(), "Abt Ambros"), wort("wer uns nicht mag oder neidisch ist")]),
                reihe(
                    "Antwort",
                    vec![taler(""), wort("zahlen: Dann ist Ruhe"), Zeile, t(T::Nachbarn), wort(format!("Freund bitten: {HELFER} Leute, kostet 1 Ansehen")), Zeile, t(T::Wachen), wort("standhalten")],
                ),
            ],
            format!("Du hast {FRIST} Tage Zeit. Dann lagern seine Leute vor dem Dorf und greifen um {STURM} Uhr an. Bis dahin kannst du noch zahlen, aber anderthalbmal so viel. Helfer wollen essen, sonst gehen sie wieder."),
            "Auch beim dritten Lesen hab ich in dem Brief kein freundliches Wort gefunden.",
        ),
        T::Haendler(g) => {
            let bringt = g.bringt().iter().map(|&(x, n)| if n > 0 { w(x, format!("bis {n}")) } else { w(x, "wenn wir es brauchen") }).collect();
            let mut reihen = vec![reihe("Bringt", bringt), reihe("Kauft", g.will().iter().map(|&x| w(x, "")).collect())];
            reihen.push(reihe("Wann", if g == Gast::Kraemer { vec![b(Art::Burg), wort("solange es keinen Marktplatz gibt")] } else { vec![b(Art::Marktplatz), t(T::Markttag)] }));
            let text = match g {
                Gast::Kraemer => "Er ist der Erste, der kommt. Er hat von allem etwas, aber wenig. Seine Preise schwanken nicht mit der Jahreszeit.".into(),
                Gast::Salzfuhrmann => "Ohne ihn gibt es kein Salz und keinen Salzfisch. Er nimmt gern Kohle und Bier.".into(),
                Gast::Tuchhaendlerin => "Sie bringt, was warm und froh macht, und kauft Wolle und Salzfisch.".into(),
                Gast::Kornhaendler => "Im Winter kommt er zu jedem Markt. Werden die Vorräte knapp, leiht er Kohl.".into(),
            };
            let (kurz, wendelin) = match g {
                Gast::Kraemer => ("Der Erste am Tor.", "Er sagt, er sei ehrlich. Er sagt es sehr oft."),
                Gast::Salzfuhrmann => ("Bringt, was schwer ist.", "Der Fuhrmann schwieg, und ich hab für zwei geredet, bis wir uns in den Haaren lagen."),
                Gast::Tuchhaendlerin => ("Bringt, was schön ist.", "Als sie mich fragte, ob ich den Rock mit Absicht so trage, hab ich rasch genickt."),
                Gast::Kornhaendler => ("Bringt, was satt macht.", "Er weint bei jedem Preis. Bei seinem auch, aber leiser."),
            };
            (kurz, reihen, text, wendelin)
        }
        T::Strassen => (
            "Wie viel schneller als auf dem Trampelpfad.",
            vec![
                reihe("Kies", vec![Bild(z("bau", "kiesweg"), String::new(), "Kies"), Bild(z("knopf", "schuh"), flott(false, Decke::Kies, 0.), "Zu Fuß"), Bild(z("knopf", "karre"), flott(true, Decke::Kies, 0.), "Mit Rädern")]),
                reihe("Pflaster", vec![Bild(z("bau", "pflaster"), String::new(), "Pflaster"), Bild(z("knopf", "schuh"), flott(false, Decke::Pflaster, 0.), "Zu Fuß"), Bild(z("knopf", "karre"), flott(true, Decke::Pflaster, 0.), "Mit Rädern")]),
                reihe("Bei Regen", vec![Bild(z("bau", "pflaster"), String::new(), "Pflaster"), Bild(z("knopf", "schuh"), flott(false, Decke::Pflaster, 1.), "Zu Fuß"), Bild(z("knopf", "karre"), flott(true, Decke::Pflaster, 1.), "Mit Rädern")]),
                reihe("Hauptstraße", vec![Bild(z("bau", "hauptstrasse"), String::new(), "Vom Burgtor über den Markt"), b(Art::Marktplatz), b(Art::Lager)]),
            ],
            "Bei Regen wird aus dem Pfad Matsch, fester Boden bleibt gleich schnell. Die Hauptstraße geht vom Burgtor über den Markt zu Lager und Hafen. Ist sie zu vier Fünfteln fest, kommen Waren von weit her billiger.".into(),
            "Früher war hier alles Matsch. Jetzt ist es Matsch mit Rand.",
        ),
        T::Ring => {
            let s = regeln::streife::SCHRECKT;
            let zeile = |k: usize| (0..3).map(|i| Bild(z("bau", ["palisade", "mauer", "mauer"][i]), prozent(s[k][i]), ["Aus Holz", "Aus Stein", "Mit Wehrgang"][i])).collect();
            (
                "So viele kommen noch, wenn er zu ist.",
                vec![reihe("Räuber", zeile(0)), reihe("Diebe", zeile(1)), reihe("Kosten", vec![b(Art::Mauer), b(Art::Tor), b(Art::Eckturm)])],
                "Holz, Stein, Stein mit Wehrgang: Jede Stufe hält mehr ab. Das zählt nur, wenn der Ring ganz geschlossen ist. Eine Lücke, und er hilft gar nicht. Beschädigte Stücke flicken die Leute selbst.".into(),
                "Die Mauer ist dicht. Wer hat die Gans reingelassen?",
            )
        }
        T::Raeuber => (
            "Banden, die nachts kommen.",
            vec![
                reihe("Lockt an", vec![taler(""), w(Ware::Waffen, ""), w(Ware::Wein, ""), w(Ware::Tuch, ""), w(Ware::Werkzeug, ""), w(Ware::Bier, "")]),
                reihe("Schreckt ab", vec![t(T::Wachen), t(T::Ring), b(Art::Bergfried), t(T::Nachbarn)]),
                reihe("Wie viele", vec![Bild(z("gesicht", "raeuber"), "2 bis 10".into(), "Räuber auf einmal")]),
            ],
            format!("Sie kommen erst ab dem Dorf und frühestens zum ersten oder zweiten Winter. Nach einem Überfall ist mindestens {ATEMPAUSE} Tage Ruhe, außer du vertreibst Räuber aus ihrem Lager: Dann kommen ihre Freunde. Beute kannst du am nächsten Tag zurückholen. Wer bei Tag ohne Beute entdeckt wird, kehrt um. Im Kampf stehen sie einander bei."),
            "Glaubt bloß nicht, ich hätt Angst vor den Räubern! Ich steh auch sonst gern unterm Tisch.",
        ),
        T::Diebe => (
            "Einer, leise, ab 23 Uhr.",
            vec![
                reihe("Lockt an", vec![Bild(z("grund", "vollesregal"), String::new(), "Volle Regale"), Bild(z("grund", "dunkel"), String::new(), "Dunkle Ecken"), Bild(z("grund", "unbewacht"), String::new(), "Keine Wache in der Nähe")]),
                reihe("Hilft", vec![b(Art::Wachturm), wort(format!("Laterne: {:.0} m", regeln::nacht::LATERNE)), t(T::Ring), b(Art::Lager)]),
            ],
            "Der Dieb sucht die teuerste Ware in dunklen, unbewachten Lagern und Werkstätten. Burg und Wohnhäuser meidet er. Klick ihn an. Ein Ruf rettet die Beute. Zwei Wachen können ihn leise fassen.".into(),
            "Meine Socken hat mir der Dieb schon am nächsten Morgen wieder vor die Tür gelegt.",
        ),
        T::Wachen => (
            "Wer auf uns aufpasst.",
            vec![
                reihe("Woher", vec![b(Art::Wachturm), Pfeil, Bild(z("gesicht", "wache"), Art::Wachturm.plan().haende.to_string(), "Wachen je Turm")]),
                reihe("Braucht", vec![w(Ware::Waffen, 1), wort("je Wache, als Rüstung eine zweite")]),
                reihe("Befehl", vec![Bild(z("gesicht", "wache"), String::new(), "Wache anklicken"), Pfeil, Bild(z("knopf", "rechts"), String::new(), "Rechtsklick"), wort("dorthin gehen")]),
                reihe("Rotten", vec![wort("Klick auf den Pfeil und dann aufs Ziel, auch auf Tor, Turm oder Mauer. Für eine Linie ziehst du mit links.")]),
            ],
            format!("Mit einer Waffe üben sie nachmittags und treffen dann besser. Ohne Waffe sind sie nicht einmal halb so stark. Wer verwundet wird, liegt {} Stunden im Bett. Deine Rotten bleiben stehen, verteidigen den Platz oder verfolgen Feinde. Stell sie gegen einen Sturm dicht, gegen Pfeile locker. Für eine Patrouille klickst du die Runde ab und zuletzt auf den ersten Punkt. Mit Rückzug holst du sie heim.", regeln::truppe::BETT),
            "Die Wache schläft nie. Sie ruht nur im Stehen. Mit Geräusch.",
        ),
        T::Feuer => (
            "Räuber zünden gern an.",
            vec![
                reihe("Löschen", vec![Bild(z("knopf", "leute"), format!("bis zu {}", regeln::raub::LOESCHER), "Wer Hände frei hat, holt Wasser"), wort("mit Eimern")]),
                reihe("Flicken", vec![w(Ware::Bretter, format!("bis {:.0}", regeln::raub::VERBRANNT / regeln::raub::JE_BRETT)), Pfeil, Bild(z("lage", "bau"), String::new(), "Wird repariert")]),
            ],
            "Gelöscht wird von selbst, je näher ein Brunnen, desto schneller. Ohne Brunnen holen sie das Wasser aus dem Bach. Im Regen geht das Feuer von selbst aus. Danach braucht das Haus Bretter, vorher arbeitet dort niemand. Eine Wache in der Nähe verhindert, dass überhaupt einer zündelt.".into(),
            "Was meint Ihr, wie der Wirt geschimpft hat, als ich mit seinem Bier gelöscht hab!",
        ),
        T::Nachbarn => (
            "Drei Nachbarn, drei Wappen.",
            vec![
                reihe("Ansehen", vec![Bild(z("grund", "zank"), "−3".into(), "Schlechter geht es nicht"), Pfeil, Bild(z("grund", "wort"), "+5".into(), "Besser geht es nicht")]),
                reihe("Ab", vec![Bild(z("grund", "wort"), regeln::herren::SCHICKT.to_string(), "Ansehen"), Pfeil, t(T::Zuzug), wort("schickt Familien"), Zeile, Bild(z("grund", "wort"), regeln::herren::SCHUETZT.to_string(), "Ansehen"), Pfeil, t(T::Raeuber), wort("hält Räuber zurück")]),
                reihe("Reichsstadt", vec![Bild(z("grund", "wort"), regeln::herren::GUNST_FREI.to_string(), "Zusammen bei allen dreien"), wort("bei allen dreien zusammen")]),
            ],
            "Ab dem Marktflecken schicken sie Boten mit Wünschen: Waren, ein Fest, ein geräumtes Räuberlager. Erfüllst du sie rechtzeitig, gibt es Taler und Ansehen. Wer ein Jahr nichts von dir hört, vergisst dich langsam.".into(),
            "Graf Kuno, Frau Walburga und Abt Ambros. Einer davon ist nett. Es wechselt.",
        ),
        T::Vorhaben => {
            let mut v = vec![];
            for a in Art::VORHABEN.into_iter().chain([Art::Stadtkirche]) {
                v.extend([b(a), Klebt, taler(a.taler())]);
            }
            (
                "Wofür Taler gut sind.",
                vec![reihe("Meisterlohn", v), reihe("Auch", vec![t(T::Feste), t(T::Meister), Klebt, taler(meister::HANDGELD), t(T::Bulle), Klebt, taler(bulle::PREIS)])],
                format!("In der Burg wählst du ein großes Vorhaben. Du zahlst den Meister, das Dorf liefert Steine und Bretter. Ab {} Talern in der Truhe stehen zwei Ideen zugleich zur Wahl. Jedes fertige Vorhaben hebt die Laune dauerhaft.", regeln::vorhaben::VOLLE_TRUHE),
                "Als ich ein Standbild von mir vorschlug, kam die Rede ganz schnell auf etwas anderes.",
            )
        }
        T::Feste => (
            "Ein Abend, von dem alle reden.",
            vec![
                reihe("Anlässe", vec![w(Ware::Wein, 1), wort("ein Fass aufmachen"), Zeile, t(T::Markttag), wort("Jahrmarkt"), Zeile, geh(Seite::Rang(Rang::Dorf)), wort("ein neuer Rang"), Zeile, Bild(z("knopf", "fest"), String::new(), "Kirchweih"), wort("Kirchweih, sobald ein Brunnenhaus begonnen ist")]),
                reihe(
                    "Im Jahr",
                    vec![
                        Bild(z("zeit", "fruehling"), String::new(), "Frühling"),
                        wort("Maitanz im Mai"),
                        Zeile,
                        Bild(z("zeit", "sommer"), String::new(), "Sommer"),
                        wort("Johannisfeuer im Brachmond und im Heumond"),
                        Zeile,
                        Bild(z("zeit", "herbst"), String::new(), "Herbst"),
                        wort("Erntedank vom Erntemond bis zum Weinmond"),
                        Zeile,
                        Bild(z("zeit", "winter"), String::new(), "Winter"),
                        wort(format!("Weihnachtsmarkt von {} bis Heiligabend", am(JAHRMARKT))),
                    ],
                ),
                reihe("Bringt", vec![Stueck::Wiegt(z("grund", "fest"), "gute Laune", Grund::Fest.wiegt(1.)), wort("drei Tage lang")]),
            ],
            format!("Ab 20 Uhr feiern wir erst am nächsten Abend, sonst noch heute. Kirchweih kostet {KIRCHWEIH} Taler und einen je Einwohner. Sie geht nur alle {RUHE} Tage und nie im Winter."),
            "Seit ich verraten hab, dass ich nur tanze, wenn keiner hinschaut, schauen sie alle zu mir herüber.",
        ),
        T::Meister => (
            "Treibt eine große Baustelle an.",
            vec![
                reihe("Nötig", vec![geh(Seite::Rang(Rang::Marktflecken)), b(Art::Gaestehaus), wort("ein freies Bett")]),
                reihe("Kostet", vec![taler(meister::HANDGELD), wort("sofort, dann"), taler(meister::TAGELOHN), wort("jeden Morgen")]),
                reihe("Bringt", vec![t(T::Bauen), wort(format!("×{}, wo er danebensteht", komma(meister::TRIEB)))]),
                reihe(
                    "Zum Abschied",
                    [0, 1, 2]
                        .map(|i| Bild(("bau", format!("zierde{i}")), String::new(), texte::schmuckname(i)))
                        .into_iter()
                        .chain([Pfeil, Bild(z("grund", "schoen"), format!("+{:.0}", meister::ZIERDE * 100.), "Laune für alle"), wort(format!("je Dach, höchstens {} zählen", meister::ZIERDEN))])
                        .collect(),
                ),
            ],
            format!("Du rufst ihn an der Burg oder an der Baustelle. Zu Mauern, zur Stadtkirche und im Winter kommt er nicht, und nach jedem Besuch ist {} Tage Pause. Fehlt am Morgen sein Lohn, geht er, und das Dach bleibt kahl.", meister::RUHE),
            "Als er mein Haus sah, nahm er den Hut ab, ganz wie man’s auf dem Friedhof tut.",
        ),
        T::Bulle => {
            let tage = bulle::GEDULD / bulle::LANGWEILIG.len() as f32;
            (
                "Macht Kälber, Mist und Ausflüge.",
                vec![
                    reihe("Nötig", vec![geh(Seite::Rang(Rang::Marktflecken)), b(Art::Marktkreuz), b(Art::Weide), wort("mit Hirte"), taler(bulle::PREIS)]),
                    reihe("Kälber", vec![b(Art::Bauernhof), Pfeil, Bild(z("gesicht", "kalb"), "1".into(), "Kalb"), wort(format!("alle {} Tage je Hof, höchstens {} zugleich", bulle::REIF, bulle::KAELBER))]),
                    reihe("Verkauf", vec![Bild(z("gesicht", "kalb"), String::new(), "Kalb"), wort(format!("nach {} Tagen", bulle::REIF)), Pfeil, t(T::Markttag), Pfeil, taler(bulle::KALB)]),
                    reihe("Wolle", vec![b(Art::Weide), Pfeil, w(Ware::Wolle, bulle::WOLLE), wort(format!("statt {SCHUR}"))]),
                    reihe("Reißt aus", vec![wort(format!("mit Hirte alle {tage:.0} Tage, ohne {}-mal so oft", komma(bulle::ALLEIN)))]),
                ],
                "Wird ihm langweilig, geht er durchs Dorf und tritt Korn nieder. Zwei Leute fangen ihn wieder ein, sonst kommt er am Abend selbst heim. Im Winter bleibt er auf der Weide.".into(),
                "Lange hab ich dem Bullen fest in die Augen geschaut, ehe ich ihm mein Brot überlassen hab.",
            )
        }
        T::Waehlen => (
            "Links wählt, rechts schließt.",
            vec![
                reihe("Links", vec![Bild(z("zeiger", "hand_64"), String::new(), "Linke Taste"), wort("wählen, öffnen, bestätigen")]),
                reihe("Rechts", vec![Bild(z("knopf", "rechts"), String::new(), "Rechte Taste"), wort("abbrechen, schließen")]),
                reihe("Zwei Finger", vec![wort("tippen gilt wie die rechte Taste")]),
                reihe("Mit jemandem", vec![Bild(z("knopf", "leute"), String::new(), "Jemand ist gewählt"), Pfeil, Bild(z("knopf", "rechts"), String::new(), "Rechtsklick auf ein Haus"), wort("arbeitet jetzt dort")]),
                reihe("Darüberfahren", vec![Bild(z("zeiger", "hand_64"), String::new(), "Kurz stillhalten"), wort("sagt, was es ist")]),
            ],
            "Das Spiel braucht nur die Maus. Auf fast allem kannst du stehen bleiben und erfährst, was es bedeutet. Ein Klick auf eine Ware im Vorrat zeigt, wo sie liegt. Der kleine Pfeil daneben vergleicht mit gestern: rauf heißt mehr, runter heißt weniger.".into(),
            "Stupst mich ruhig an, mir fällt eigentlich immer was zum Kohl ein.",
        ),
        T::Kamera => (
            "So schaust du dich um.",
            vec![
                reihe("Verschieben", vec![Bild(z("zeiger", "greifen_64"), String::new(), "Links ziehen"), wort("links ziehen, oder an den Bildrand")]),
                reihe("Drehen", vec![Bild(z("knopf", "rechts"), String::new(), "Rechts ziehen"), wort("rechts ziehen")]),
                reihe("Näher", vec![Bild(z("knopf", "suche"), String::new(), "Mausrad"), wort("Mausrad")]),
                reihe("Zwei Finger", vec![wort("ziehen verschiebt, spreizen holt heran, drücken und ziehen dreht")]),
                reihe("Mitgehen", vec![Bild(z("knopf", "leute"), String::new(), "Jemanden anklicken"), wort("jemanden anklicken, Verschieben löst dich wieder")]),
                reihe("Zurück", vec![Bild(z("bau", "burg"), String::new(), "Zurück ins Dorf"), wort("„Zu den Zelten“, später „Zur Burg“ neben der Karte")]),
            ],
            "Du holst die Stelle unter dem Mauszeiger näher heran. Klick auf die kleine Karte, um dorthin zu springen.".into(),
            "Ihr erkennt mich auch von oben an meiner Mütze, sonst sehen wir ja alle gleich aus.",
        ),
        T::Werkzeughand => (
            "Was die Maus gerade trägt.",
            vec![
                reihe("Bauen", vec![Bild(z("knopf", "bauen"), String::new(), "Haus wählen"), Pfeil, Bild(z("zeiger", "bauen_64"), String::new(), "Platz suchen"), Pfeil, wort("klicken")]),
                reihe("Geht nicht", vec![Bild(z("zeiger", "nein_64"), String::new(), "Hier nicht"), wort("roter Boden, der Grund steht daneben")]),
                reihe("Bleibt in der Hand", vec![Bild(z("bau", "wohnhaus"), String::new(), "Wohnhaus"), Bild(z("bau", "acker"), String::new(), "Acker")]),
                reihe("Weglegen", vec![Bild(z("knopf", "rechts"), String::new(), "Rechtsklick"), wort("Rechtsklick")]),
            ],
            "Ein Klick auf freien Boden schlägt gleich ein Haus vor. Anbauten leuchten dort auf, wo sie passen. Mauern setzt du Ecke für Ecke, Straßen ziehst du oder klickst auf einen Trampelpfad.".into(),
            "Seit ich ein Haus allein tragen wollte, rät mir mein Kreuz davon ab.",
        ),
        T::Zeichen => (
            "Was die kleinen Bilder bedeuten.",
            vec![
                reihe("Am Haus", zeichenliste(LAGE)),
                reihe("Knöpfe", zeichenliste(KNOEPFE)),
                reihe("Bei den Leuten", zeichenliste(GRUENDE)),
                reihe("Zeit", zeichenliste(ZEIT)),
            ],
            "Halte die Maus kurz über ein Zeichen, um seine Bedeutung zu lesen.".into(),
            "Für „Wendelin hat recht“ hätt ich auch gern ein Zeichen, selbst wenn wir’s nie brauchen.",
        ),
    };
    Eintrag { titel: x.name().into(), kurz: kurz.into(), ab: None, reihen, text, wendelin: wendelin.into() }
}
/// Folder, name, meaning.
type Liste = &'static [(&'static str, &'static str, &'static str)];
pub(super) const LAGE: Liste = &[
    ("lage", "arbeitet", "Arbeitet"),
    ("lage", "bau", "Im Bau oder wird repariert"),
    ("lage", "wartet", "Wartet auf Ware"),
    ("lage", "keinehand", "Niemand arbeitet hier"),
    ("lage", "voll", "Alles voll"),
    ("lage", "genug", "Genug davon da"),
    ("lage", "keinbaum", "Kein Baum in der Nähe"),
    ("lage", "feierabend", "Feierabend"),
    ("lage", "steht", "Steht still"),
];
pub(super) const KNOEPFE: Liste = &[
    ("knopf", "bauen", "Bauen"),
    ("knopf", "abriss", "Abreißen"),
    ("knopf", "mauer_weg", "Mauer abreißen"),
    ("knopf", "strasse_weg", "Straße aufreißen"),
    ("knopf", "zuerst", "Diese Baustelle zuerst"),
    ("knopf", "anbau", "Hier kann etwas angebaut werden"),
    ("knopf", "setzling", "Pflanzt Bäume nach"),
    ("knopf", "ausbau", "Ausbauen"),
    ("knopf", "buch", "Dieses Buch"),
    ("knopf", "karte", "Ländereien"),
    ("knopf", "boden", "Bodenschau"),
    ("knopf", "markt", "Markt"),
    ("knopf", "truhe", "Steuern und Truhe"),
    ("knopf", "leute", "Leute"),
    ("knopf", "nachlese", "Was war los?"),
    ("knopf", "anliegen", "Eilt. Da braucht dich jemand"),
    ("knopf", "frage", "Jemand fragt dich etwas"),
    ("knopf", "plausch", "Nur eine Geschichte"),
    ("knopf", "wunsch", "Eine Bitte"),
    ("knopf", "klatsch", "Getuschel, hör zu"),
    ("knopf", "schuerfer", "Schürfer schicken"),
    ("knopf", "karre", "Schwer, oder mit Rädern"),
    ("knopf", "schuh", "Zu Fuß, oder unterwegs"),
    ("knopf", "weg", "Weg"),
    ("knopf", "wache", "Wachen"),
    ("knopf", "helm", "Zweite Waffe als Rüstung"),
    ("knopf", "mauer", "Halten, Schild an Schild"),
    ("knopf", "dieb", "Ein Dieb schleicht herum"),
    ("knopf", "ring", "Mauerring"),
    ("knopf", "fest", "Fest"),
    ("knopf", "suche", "Hier gibt es etwas zu sehen"),
    ("knopf", "rechts", "Rechte Maustaste"),
    ("knopf", "ja", "Ja, geschafft"),
    ("knopf", "nein", "Nein"),
    ("knopf", "zurueck", "Zurück, rückgängig"),
    ("knopf", "schliessen", "Zu"),
    ("knopf", "pause", "Pause"),
    ("knopf", "tempo1", "Normal schnell"),
    ("knopf", "tempo15", "Doppelt so schnell"),
    ("knopf", "tempo2", "Viermal so schnell"),
    ("knopf", "speichern", "Speichern"),
    ("knopf", "laden", "Laden"),
    ("knopf", "einstellungen", "Menü und Einstellungen"),
    ("knopf", "ton", "Geräusche, oder laut rufen"),
    ("knopf", "musik", "Musik"),
    ("knopf", "wuerfel", "Würfeln"),
];
pub(super) const GRUENDE: Liste = &[
    ("grund", "steuer", "Steuer"),
    ("grund", "milde", "Nachsicht bei der Steuer"),
    ("grund", "dank", "Gut gelaunt, dankbar"),
    ("grund", "groll", "Schlecht gelaunt, nimmt etwas übel"),
    ("grund", "satt", "Satt"),
    ("grund", "hunger", "Hunger"),
    ("grund", "abwechslung", "Abwechslung im Topf"),
    ("grund", "eintoenig", "Schon wieder dasselbe"),
    ("grund", "warm", "Warme Stube"),
    ("grund", "kalt", "Friert"),
    ("grund", "eiszapfen", "Ofen ist aus"),
    ("grund", "dach", "Eigenes Dach"),
    ("grund", "keindach", "Kein eigenes Dach"),
    ("grund", "bier", "Bier"),
    ("grund", "keinbier", "Kein Bier"),
    ("grund", "tuch", "Neues Gewand"),
    ("grund", "keintuch", "Löcher im Rock"),
    ("grund", "wort", "Wort gehalten, Ansehen"),
    ("grund", "wortbruch", "Wort gebrochen, weggeschickt"),
    ("grund", "fest", "Es wurde gefeiert"),
    ("grund", "trauer", "Trauert"),
    ("grund", "angst", "Angst vor Räubern"),
    ("grund", "keinsold", "Der Sold fehlt"),
    ("grund", "wiege", "Ein Säugling im Haus"),
    ("grund", "wappen0", "Graf Kuno"),
    ("grund", "wappen1", "Frau Walburga"),
    ("grund", "wappen2", "Abt Ambros"),
    ("grund", "schoen", "Schönes in der Nähe"),
    ("grund", "stolz", "Stolz"),
    ("grund", "sicher", "Fühlt sich sicher"),
    ("grund", "zank", "Streit mit den Nachbarn"),
    ("grund", "matsch", "Matsch vor der Tür"),
    ("grund", "strasse", "Trockene Füße"),
    ("grund", "gesund", "Gesundheit im Dorf"),
    ("grund", "krank", "Krank"),
    ("grund", "koffer", "Koffer sind gepackt"),
    ("grund", "lehrling", "Lernt noch"),
    ("grund", "fehlt", "Davon fehlt etwas"),
    ("grund", "steigt", "Wird mehr als gestern"),
    ("grund", "faellt", "Wird weniger. Stillhalten zeigt, wie lang es reicht"),
    ("grund", "vollesregal", "Volles Regal lockt Diebe"),
    ("grund", "dunkel", "Nachts zu dunkel"),
    ("grund", "unbewacht", "Keine Wache in der Nähe"),
];
pub(super) const ZEIT: Liste = &[
    ("zeit", "zapfen", "Strenger Winter kommt"),
    ("zeit", "sonnenuhr", "Uhrzeit oder Dauer"),
    ("zeit", "fruehling", "Frühling"),
    ("zeit", "sommer", "Sommer"),
    ("zeit", "herbst", "Herbst"),
    ("zeit", "winter", "Winter"),
];
