//! What goes on in somebody's head.
use super::*;

/// What goes through somebody's head right now.
pub fn denkt(welt: &Welt, m: &Mensch, regen: bool) -> String {
    // What cannot be at this time of the year does not come to anybody's mind.
    let aus = |x: &[&'static str]| {
        let x = regeln::natur::passende(x, welt.zeit);
        x[(m.id as usize * 7 + welt.tag() as usize) % x.len()].to_string()
    };
    if m.tot.is_some() {
        return "...".into();
    }
    if let Some(s) = welt.szene.as_ref().filter(|s| s.mensch == m.id || s.zweiter == Some(m.id)) {
        let name = |id: u32| welt.wer(id).map_or(String::new(), |m| m.name.clone());
        let t = geschichten::szene_denkt(s.nr, s.fassung, &s.zweiter.map_or(name(s.mensch), |z| format!("{}|{}", name(s.mensch), name(z))), s.zweiter == Some(m.id));
        if !t.is_empty() {
            return t;
        }
    }
    if let Some(b) = welt.vieh.bulle.as_ref().filter(|b| b.faenger.contains(&m.id)) {
        let n = regeln::bulle::NAMEN[b.name as usize % regeln::bulle::NAMEN.len()];
        return if welt.am_strick(m.id) {
            aus(&["Ich führe. Er geht nur zufällig in dieselbe Richtung.", "Nicht umdrehen. Er merkt, wenn man Angst hat.", "Brav. Ganz brav. Das gilt für uns beide."])
        } else {
            aus(&["Ganz ruhig, {}. Ganz ruhig. Ich meine mich.", "Er schaut den Strick an, als hätte ich ihn beleidigt.", "{}! Daheim gibt es Heu! Er weiß es. Es ist ihm egal."])
                .replace("{}", n)
        };
    }
    // Whoever is only passing through has no job here and no plans for tomorrow.
    if m.rolle == regeln::leute::Rolle::Fremder {
        return aus(match m.name.as_str() {
            n if n.contains("Frieder") => {
                &["Mein Publikum ist sehr aufmerksam. Es sind Hühner.", "Die Fiedel ist verstimmt. Ich hab sie gestern beleidigt.", "Lied zwölf handelt von Lied elf."]
            }
            n if n.contains("Bader") => {
                &["Schöne Zähne habt ihr hier. Noch.", "Die Zange kühlt nur. Kein Grund zum Rennen.", "Der eine Kranke drüben ist jetzt gesund. Er hat mich nur gesehen."]
            }
            n if n.contains("Humpel") => &[
                "Links ist das gute Bein. Rechts ist das schlechte. In der Schlacht war es umgekehrt.",
                "Hier riecht es nach Frieden. Und nach Kohl.",
                "Ich hab das Tor gezählt. Eins.",
            ],
            n if n.contains("Blasius") => {
                &["Ich hab Schweigen gelobt. Bis Mittag. Es war ein langer Vormittag.", "Dieser Stein im Schuh ist aus Jerusalem.", "Gesegnet sei die Bank. Wo ist eine?"]
            }
            n if n.ends_with("Schnörkel") => &[
                "Ein Dach ohne Drachen ist nur ein Deckel.",
                "Gerade Balken? Und wo sitzt der Drache?",
                "Schneller, Leute! Der Drache wird nicht jünger.",
                "Die Drachen schauen zur Straße. Dann überlegen es sich die Schwiegermütter.",
            ],
            n if n.ends_with("Herzele") => &[
                "Da oben fehlt ein Herz. Da auch.",
                "Ich hab einmal ein Dach ohne Herz gebaut. Es war traurig.",
                "Wer mault, bekommt zwei Herzen über die Tür.",
                "Hübsch! Nochmal, aber hübscher.",
            ],
            n if n.ends_with("Windschief") => &[
                "Das Lot lügt. Mein Auge nicht.",
                "Es steht. Also ist es gerade.",
                "Meine Türme fallen nie um. Sie lehnen sich nur an die Luft.",
                "Drei Finger nach links. Vom anderen Links.",
            ],
            n if n.ends_with("Zupf") => &[
                "Lammfromm, der Kerl. Das hab ich auch dem Letzten gesagt.",
                "Nicht in die Augen schauen. Und nicht in die Hosentasche, da ist sein Apfel.",
                "Er beißt nicht. Er lehnt sich nur an.",
                "Umtausch? Er kennt den Weg nicht zurück. Ich schon.",
            ],
            "Herold" => &[
                "Vier Tage laufe ich mit diesem Pfahl. Er hat einen Namen. Er heißt Pfahl.",
                "Ich les bloß vor. Steine bitte zum Verfasser.",
                "Gleich rufe ich etwas, und dann gehe ich sehr schnell.",
            ],
            "Fuhrmann" => &["Ich trage nur. Zählen muss ein anderer.", "Leicht ist sie nicht. Schön.", "Mein Herr hat gesagt: nicht hineinschauen. Ich hab hineingeschaut."],
            "Hauptmann Zwickel" => &["Der Hof hatte es nötig. Die Ecken zuerst!", "Ich wollte Bäcker werden.", "Von hier hinten hat man den besten Überblick."],
            "Hauptfrau Hilde" => &["Wer nicht folgt, spült.", "So fegt man das. Seht ihr? So.", "Ich hab fünf Söhne. Das hier ist Urlaub."],
            "Bruder Ingbert" => &["Selig sind die Friedfertigen. Aber der Abt wollte es so.", "Darf ich beim Fegen knien?", "Ich habe drei von euch gesegnet. Aus Versehen."],
            "Graf Kuno" => &["Gerade Straßen. Unerhört. Wie macht ihr das?", "Der Streit war gut. Das Bier ist besser.", "Nächstes Jahr wieder?"],
            "Frau Walburga" => &["Der Kuchen ist gut. Fast wie meiner. Fast.", "Ich trag Pantoffeln. Es ist ja jetzt Friede.", "Wer hat hier gefegt? Das ist ja sauber!"],
            "Abt Ambros" => &["Ich prüfe das Bier. Ich prüfe gründlich.", "Friede sei mit euch. Und mit dem dritten Krug.", "Neidisch? Ich? Auf dieses Fass? Ja."],
            n if n.starts_with("Leute von") => &[
                "Wann gibt es Essen?",
                "Zu Hause hat keiner gesagt, dass die Mauern so hoch sind. Gut so.",
                "Wir helfen gern. Nach dem Essen.",
                "Ich kämpfe besser, wenn ich satt bin. Also noch nie.",
            ],
            n if n.starts_with("Muhme") => {
                &["Mützen auf. Alle. Auch du.", "Der Ofen daheim ist schon an.", "Sie haben die Augen von meiner Schwester.", "Ein Schritt, noch einer. Und nachher gibt es Suppe."]
            }
            n if n.starts_with("Bruder") => {
                &["Ruhe sanft. Der Boden ist hart, aber wir sind zu zweit.", "Wir sagen jeden Namen einmal laut.", "Wir bleiben, bis die Erde wieder glatt ist."]
            }
            n if n.contains("Hans") => &["Ich zähl die Fenster nur aus Freude.", "Hans, ja. Oder Franz. Je nachdem, wer fragt.", "Das Klappern im Sack ist mein Herz."],
            _ => &[
                "Mein Pferd steht auf dem Hügel. Es wollte nicht mit rein.",
                "Drüben ist alles besser. Nur wohnen will da keiner.",
                "Ich bring nur die Nachrichten. Die schlechten sing ich.",
                "Mein Herr sagt, beeil dich. Darum steh ich hier so schnell herum.",
            ],
        });
    }
    if let regeln::leute::Rolle::Raeuber(b) = m.rolle {
        return match welt.banden.iter().any(|x| x.id == b && x.dieb) {
            _ if welt.herr_von(m).is_some() && welt.banden.iter().any(|x| x.id == b && x.wartet) => aus(&[
                "Dein Tor ist schief! Das ruf ich jetzt gleich.",
                "Hoffentlich machen die auf. Laufen kann ich, klettern nicht.",
                "Die Suppe ist dünn. Drinnen riecht es nach Braten.",
                "Wir haben drei Schmählieder. Eins davon reimt sich.",
                "Er zahlt uns nach dem Sieg, sagt er. Wir sind im vierten Jahr.",
            ]),
            true => aus(&["Ich bin gar nicht hier.", "Das ist mein Sack. Der war schon immer so voll.", "Bloß nicht auf den Hund treten."]),
            _ if welt.banden.iter().any(|x| x.id == b && (x.verjagt || x.umgekehrt)) => aus(&[
                "Mistgabeln! Die haben richtige Mistgabeln!",
                "Ich hab gleich gesagt, wir nehmen das andere Dorf.",
                "Lauf nicht so schnell, ich hab nur einen Schuh.",
                "Wir kommen wieder! Nein, tun wir nicht!",
            ]),
            _ if welt.banden.iter().any(|x| x.id == b && x.rast) => aus(&[
                "Leise singen, haben sie gesagt. Ich kann nur laut.",
                "Endlich Feierabend. Wer hat das Bier fallen lassen?",
                "Das Fass wiegt mehr als meine Schwiegermutter. Beide bleiben jetzt hier.",
                "Heute Abend teilen wir. Ich kann bis drei zählen, das reicht.",
                "Uns findet hier keiner. Außer der Rauch ist zu sehen.",
            ]),
            _ => aus(&[
                "Taler her! Bitte. Nein, ohne bitte.",
                "Wer hat gesagt, hier wäre keine Wache?",
                "Mutter wollte, dass ich Müller werde.",
                "Meine Schicht geht noch bis Sonnenaufgang.",
            ]),
        };
    }
    let h = welt.haushalt(m.haushalt);
    // Somewhere the joking stops.
    if m.wer == Wer::Kind && welt.muhme.is_some() {
        return aus(&["Die Muhme riecht nach Brot.", "Darf der Frosch mit?", "Ich hab die Mütze auf. Die von Papa.", "Ist es weit?"]);
    }
    if welt.liegt_im_sterben(m) {
        return aus(&[
            "Der Vogt war auch schon mal jünger.",
            "Ich hab alles gesehen. Zweimal, wegen dem Nebel.",
            "Die Suppe war gut. Sagt ihr das. Heute war sie gut.",
            "Noch einmal zum Brunnen. Der Weg war früher kürzer.",
        ]);
    }
    if m.gross > 0 && welt.tag() < m.gross + 3 && m.arbeit.is_none() {
        return aus(&[
            "Die Ärmel gehören mir. Beide.",
            "Ich bin jetzt groß. Der Frosch bleibt trotzdem.",
            "Bäcker oder Räuber. Der Bäcker hat gesagt, Räuber stehen später auf.",
            "Alle sagen jetzt Sie. Also einer. Der Hund.",
        ]);
    }
    if welt.strenger_winter() && m.wer != Wer::Kind && !m.krank && m.arbeit.is_none() && (m.id + welt.tag()) % 3 == 0 && h.is_some_and(|h| h.hunger <= 0. && h.kalt <= 0.3) {
        return if welt.jahreszeit() == 3 {
            aus(&[
                "Der Wolf hat geheult. Der Hund hat unterm Bett geantwortet.",
                "Das war bestimmt nur der Wind. Mit Zähnen.",
                "Oma sagt, zwölfundzwanzig war es kälter. Da war sie drei.",
            ])
        } else {
            aus(&["Die Zwiebel hat sieben Häute. Meine Hose hat eine.", "Die Gänse sind früh dran. Grüßen hätten sie können.", "Der Vogt hat Knie. Da hackt man besser Holz."])
        };
    }
    if m.krank && h.is_some_and(|h| h.hunger.max(h.kalt) >= 3.) {
        return aus(&["Ist da jemand?", "Nur kurz die Augen zu.", "Mir ist gar nicht mehr kalt. Komisch.", "Klopft es? Ich hab gedacht, es klopft."]);
    }
    if m.krank {
        return aus(&[
            "Lass mich. Ich sterbe. Oder ich nies nur.",
            "Alles dreht sich. Das Dorf auch?",
            "Oma sagt Zwiebel aufs Ohr. Ich hab Bauchweh.",
            "Nicht näher kommen. Außer mit Suppe.",
        ]);
    }
    if h.is_some_and(|h| h.hunger > 0.) {
        return aus(&[
            "Ich hab heute an einem Zaun geleckt. Er war nicht schlecht.",
            "Gib mir mal dein Brot. Nur zum Riechen.",
            "Wir haben heut vom Essen erzählt. Das war das Essen.",
            "Mein Gürtel hat keine Löcher mehr übrig.",
        ]);
    }
    if h.is_some_and(|h| h.kalt > 0.3) {
        return aus(&[
            "Ich spür meine Zehen nicht. Alle neun.",
            "Der Hund wärmt. Leider will er nicht mehr.",
            "Drinnen ist es wie draußen, nur mit Tür.",
            "Wie lang brennt wohl so ein Tisch?",
        ]);
    }
    if matches!(m.haltung, Haltung::Hinfallen | Haltung::Aufrappeln) {
        return aus(&["Wer schubst da?", "Ich wollte mich eh setzen.", "Hat das wer gesehen? Alle? Gut.", "Das war Absicht. Der Teil mit dem Knie nicht."]);
    }
    if welt.auf_dem_eis(m) || m.haltung == Haltung::Schlittern {
        return aus(match m.wer {
            Wer::Kind => {
                &["Einmal noch! Einmal noch! Einmal noch!", "Bremsen? Dafür ist Till da.", "Da unten guckt ein Fisch. Der ist neidisch.", "Mama hat nein gesagt. Aber leise."]
            }
            _ => &["Nur einmal. Zur Prüfung.", "Früher bin ich bis Weiherfeld gerutscht. Rückwärts.", "Es knackt. Das Eis oder ich."],
        });
    }
    if welt.bahn.as_ref().is_some_and(|b| regeln::abstand(m.ort, b.punkt(5., 0.)) < 11.)
        && matches!(m.haltung, Haltung::Rufen | Haltung::Staunen | Haltung::Zeigen | Haltung::Lachen | Haltung::Stehen)
        && m.wer != Wer::Kind
    {
        return aus(&[
            "Runter da! Gleich! Na gut, nach dem hier.",
            "Das hält. Ich hab den Schwager vorgeschickt.",
            "Ich pass nur auf. Ich will gar nicht. Überhaupt nicht.",
            "Der fällt gleich. Der ... ja.",
        ]);
    }
    if m.wer == Wer::Kind {
        return aus(&[
            "Ich hab einen Frosch. Er heißt Vogt.",
            "Wer als Letzter am Brunnen ist, muss baden!",
            "Wenn ich groß bin, werd ich Räuber. Oder Bäcker.",
            "Ich hab nichts gemacht. Und das Huhn war vorher schon grün.",
            "Mir ist ein Zahn raus. Willst du mal fassen?",
            "Ich pass auf den Boden auf. Fuß weg!",
            "Unter der Brücke wohnt einer. Es gibt keine Brücke. Unheimlich, oder?",
        ]);
    }
    // Just called off the field: the sickle is still in the hand, the head is elsewhere.
    let feld = m.arbeit.and_then(|a| welt.bau(a)).is_none_or(|b| b.art == Art::Acker);
    let tut: &[&'static str] = match m.haltung {
        Haltung::Faellen => &[
            "Erst ruf ich, dann fällt er. Meistens.",
            "Der Baum ist älter als ich. Noch.",
            "Er neigt sich nach links. Oder ich.",
            "Noch drei Schläge. Das sag ich seit zwanzig Schlägen.",
        ],
        Haltung::Hacken => &["Heute spalt ich jedes Scheit zweimal. Der Vogt zählt Stücke.", "Den Knorren da lass ich dem Neuen.", "Zack. Fast der Fuß."],
        Haltung::Eishacken => &["Jeden Morgen dasselbe Loch. Es lernt nichts.", "Klopf, klopf. Fisch da?", "Wenn ich singe, geht es schneller. Sagen die Fische nicht."],
        Haltung::Angeln if welt.eis.dick >= regeln::eis::TRAEGT => {
            &["Der Fisch kommt nicht. Ihm ist auch kalt.", "Ich warte. Das Loch auch. Es wird schon kleiner.", "Pst. Er überlegt noch."]
        }
        Haltung::Angeln => {
            &["Pst.", "Der Große war so lang. Ungelogen. Fast.", "Er guckt mich an. Ich guck zurück. So geht das seit Stunden.", "Daheim glauben sie, das hier ist Arbeit."]
        }
        Haltung::Haemmern => &["Hält. Glaub ich.", "Krumm? Das ist Absicht.", "Der Daumen war blau, jetzt ist er lila. Es wird.", "Wer hat hier gemessen? Ach so. Ich."],
        Haltung::Decken => &["Von hier oben sieht man, wer nichts tut.", "Bloß nicht runterschauen. Zu spät.", "Unten hieß es, die Leiter hält."],
        Haltung::Pflastern => &[
            "Der passt. Der auch. Der da passt zu keinem, wie mein Schwager.",
            "Meine Knie kennen jetzt jeden Stein beim Vornamen.",
            "Bleib liegen. Ich hab dich eben erst gesetzt.",
        ],
        Haltung::Saegen => &["Hin. Her. Hin. Irgendwann ist es ein Brett.", "Neun Finger reichen.", "Das Sägemehl krieg ich nie wieder aus den Haaren."],
        Haltung::Graben => &["Tiefer, sagt er. Er steht oben.", "Ich hab einen Stein gefunden. Schon wieder.", "Wer hat mir da oben den Himmel zugestellt?"],
        Haltung::Schmieden => &["Heiß. Heiß. Heiß. Schön heute.", "Riechst du auch Haar?", "Hören? Ja, früher."],
        Haltung::Liegen => &["Chrrr.", "Noch fünf Minuten.", "Nein, Herr Vogt, das ist mein Schwein ... chrrr.", "Wer hat die Decke?"],
        Haltung::Fegen => &["Der Dreck kommt wieder. Ich auch.", "Wer fegt eigentlich beim Vogt?", "Ich feg es zum Nachbarn. Er fegt es zurück."],
        Haltung::Schoepfen | Haltung::Kurbeln => {
            &["Unten schwimmt was. Ich frag nicht.", "Der Eimer hat ein Loch. Seit Ostern.", "Hallo? ... Hallo! Der Brunnen gibt wenigstens Antwort."]
        }
        Haltung::Giessen => &["Ein bisschen Regen von mir.", "Kalt ist es nicht. Eiskalt ist es."],
        Haltung::Trauern => &["Zwei Eier waren noch offen zwischen uns.", "Ich erzähl immer, was es Neues gibt. Viel ist es nicht.", "So still war es hier noch nie."],
        Haltung::Jaeten => &["Das Unkraut wächst besser als der Kohl. Können wir das essen?", "Zwei Knie hab ich. Beide knacken.", "Raus damit. Oder war das der Kohl?"],
        Haltung::Saeen if feld => &["Eins für mich, eins für die Krähe.", "Die Krähe zählt mit.", "Jetzt noch warten. Das kann ich gut."],
        Haltung::Sicheln if feld => &["Mein Rücken zählt mit.", "Das Korn ist reif. Ich bin es schon länger.", "Eine Maus. Und noch eine. Alles eine Familie."],
        Haltung::Kaufen => &["Was kostet das? Nein, was kostet es wirklich?", "Letzte Woche war es billiger. Und größer.", "Ich schau nur. Das hab ich daheim versprochen."],
        Haltung::Verkaufen => &["Frisch! Von heute! Gut, von gestern!", "Anfassen kostet auch.", "Sag daheim, du hast mich übers Ohr gehauen."],
        Haltung::Einschiessen | Haltung::Ausbacken => {
            &["Rein damit. Und Tür zu, es zieht.", "Einer fällt immer hinten runter. Der gehört dann mir.", "Schwarz ist nicht verbrannt. Schwarz ist kräftig."]
        }
        Haltung::Kneten if m.arbeit.and_then(|a| welt.bau(a)).is_some_and(|b| b.art == Art::Backstube) => {
            &["Mehl in der Nase. Jeden Tag Mehl in der Nase.", "Der Teig ruht. Einer muss ja.", "Hau ihn, sagt die Meisterin. Ich denk dabei an meinen Schwager."]
        }
        Haltung::Tanzen => &["Mein Knie weiß noch nichts davon.", "Wer führt hier eigentlich?", "Das war kein Schritt, ich bin gestolpert. Aber schön."],
        Haltung::Musizieren => &["Ich kann zwei Lieder. Das hier ist beide.", "Die Katze ist gegangen. Kein Geschmack.", "Lauter spielen, dann hört man die Fehler nicht."],
        Haltung::Reden => &[
            "Und dann sagt sie zu mir ... nein, das kann ich nicht laut sagen.",
            "Hast du gehört? Der Vogt hat wieder im Stall geschlafen.",
            "Ich will ja nichts sagen. Setz dich, das dauert.",
            "Und der Ochse hat auch noch genickt!",
        ],
        Haltung::Essen => &["Heiß! Heiß! Gut.", "Isst du das noch?", "Da schwimmt was. Ach, das soll so."],
        Haltung::Trinken | Haltung::Anstossen => &["Eins noch. Das sag ich seit dreien.", "Auf den Wirt! Er schreibt es ja an.", "Wer morgen früh aufsteht, ist selber schuld."],
        Haltung::Frieren if welt.jahreszeit() != 3 => &["Klapper ich so laut?", "Wer war das? Wer lacht da?", "Halt mal meine Knie."],
        Haltung::Frieren => &["K-k-kalt.", "Meine Nase knistert.", "Wer hat den Winter bestellt?"],
        _ => &[],
    };
    if !tut.is_empty() {
        return aus(tut);
    }
    if m.traegt.is_some() {
        return aus(&[
            "Schwer? Nein. Ich atme immer so.",
            "Wer hat das so weit weg gestellt?",
            "Mein Kreuz knackt im Takt.",
            "Hinlegen darf ich es nicht. Dann bleib ich auch liegen.",
        ]);
    }
    // Nothing special in hand: the trade, the weather or the hour comes to mind.
    use Art::*;
    let mut kopf: Vec<&'static str> = match m.arbeit.and_then(|a| welt.bau(a)).map(|b| b.art) {
        Some(Holzfaeller) => vec!["Ich red mit den Bäumen. Zum Abschied.", "Splitter Nummer vier. Ich sammle sie."],
        Some(Foerster) => vec!["Der kleine da heißt Udo. Der wird mal ein Balken.", "Ich pflanz, die Holzfäller fällen. Wir reden nicht viel."],
        Some(Saege) => vec!["Ich träum schon in Brettern.", "Ist die Säge aus? Bei mir sägt’s noch."],
        Some(Fischer) => vec!["Riech ich nach Fisch? Ich merk da nichts.", "Alle sitzen immer so weit weg von mir."],
        Some(Steinbruch) => vec!["Der Berg ist härter. Aber ich bin sturer.", "Staub zum Frühstück, Staub zum Abendbrot."],
        Some(Stollen) => vec!["Oben verlauf ich mich immer.", "Unten regnet es nie. Es tropft nur."],
        Some(Bauernhof | Acker) => vec!["Zu nass, zu trocken. Irgendwas ist immer.", "Der Gockel und ich, wir mögen uns nicht."],
        Some(Weide) => vec!["Eins, zwei, drei ... Mist, eingeschlafen.", "Das schwarze Schaf ist gar nicht so übel."],
        Some(Muehle) => vec!["Ich puste bloß, wenn wer guckt.", "Klapp, klapp, klapp. Nachts hör ich es auch."],
        Some(Backstube) => vec!["Um vier aufstehen. Wer hat sich das ausgedacht?", "Die Kruste war so gewollt."],
        Some(Schmiede) => vec!["Alle wollen es gestern. Und billig.", "Heute nur drei Finger verbrannt. Guter Tag."],
        Some(Salzerei) => vec!["Mir schmeckt nichts mehr. Alles zu fad.", "Fisch rein, Salz drauf, Deckel zu. Wie bei Onkel Gerold."],
        Some(Braukeller) => vec!["Probieren ist Teil der Arbeit. Der größte.", "Das Bier wird gut. Hick."],
        Some(Taverne) => vec!["Anschreiben? Bei dir? Nein.", "Der Letzte macht das Licht aus. Der Letzte schläft aber schon."],
        Some(Karrenschuppen) => vec!["Links zieht er. Also lauf ich rechts.", "Bergab geht es von allein. Das ist ja das Schlimme."],
        Some(Ochsenstall) => vec!["Der Ochse heißt Herbert. Er weiß es nur nicht.", "Hü! Hott! Bitte?"],
        Some(Wachturm) => vec!["Halt, wer da? Ach, mein Fuß.", "Alles ruhig. Zu ruhig. Oder ich bin eingenickt.", "Der Spieß juckt. Oder ich."],
        _ => vec!["Heute pack ich an. Sag mir nur nicht, wo.", "Ich halt hier alles zusammen. Die Tür zum Beispiel."],
    };
    let (zeit, stunde) = (welt.jahreszeit(), welt.stunde());
    if regen && zeit != 3 {
        kopf.extend(["Schönes Wetter. Für Enten.", "Meine Schuhe schmatzen.", "Das hört gleich auf. Hat mein Vater auch gesagt, eine Woche lang."]);
    } else {
        kopf.extend(
            [
                ["Die Vögel sind wieder da. Um halb fünf.", "Alles blüht. Meine Nase auch."],
                ["Ich wohn jetzt im Bach. Bis Herbst.", "Im Sommer ruh ich. Auf Vorrat für den Winter."],
                ["Blätter fegen, während sie fallen. Mein Leben.", "Es riecht nach Regen. Oder nach Ottmar."],
                ["Mein Atem war vor mir da.", "Früher lag mehr Schnee. Und wir auch, drunter."],
            ][zeit as usize % 4],
        );
    }
    if !(5.5..20.5).contains(&stunde) {
        kopf.extend(["Pst. Alles schläft. Fast alles.", "Was hat da geraschelt? Hoffentlich ich."]);
    } else if stunde < 8. {
        kopf.push("Ich bin schon wach. Frag bitte nichts.");
    }
    // Everybody has one thing on their mind, whatever the weather. It weighs as much as all the rest.
    let eigen = TICKS[m.id as usize % TICKS.len()];
    if (m.id + welt.tag()) % 2 == 0 { eigen[(m.id + welt.tag()) as usize / 2 % 3].into() } else { aus(&kopf) }
}
/// What somebody comes back to again and again.
const TICKS: [[&str; 3]; 20] = [
    [
        "Ich zähl Schritte. Von daheim bis hier sind es viele.",
        "Heute waren es zwei Schritte mehr. Einer hat das Dorf verschoben.",
        "Beim Zählen bin ich in den Bach gelaufen. Bei vierzig.",
    ],
    ["Mein Huhn heißt Frau Schmidt. Wir siezen uns.", "Frau Schmidt schaut heute streng.", "Frau Schmidt hat ein Ei gelegt. Ich hab gratuliert."],
    ["Mein linkes Knie sagt Regen.", "Das rechte Knie sagt Sonne. Die zwei reden nicht mehr.", "Heut sagt das Knie gar nichts. Das macht mir Angst."],
    ["Ich hab eine Erfindung. Es ist ein Eimer, aber unten offen.", "Die Erfindung ist fertig. Sie macht jetzt auch die Füße nass.", "Räder unter Kühe. Denk mal drüber nach."],
    [
        "Mein Vetter hat einen Turm gesehen. Der war doppelt so hoch wie der höchste.",
        "Mein Vetter kennt den König. Der König weiß es nur nicht.",
        "Mein Vetter hat gesagt, er kommt. Das war vor sechs Jahren.",
    ],
    [
        "Ich sammle Steine. Der hier ist rund. Der andere auch.",
        "Einer hat meinen Stein ausgetauscht. Der hier schaut anders.",
        "Siebenundvierzig Steine. Meine Familie weiß von zwölf.",
    ],
    [
        "Ich glaub, der Mond schaut nur bei uns rein.",
        "Die Sonne ist jeden Tag dieselbe. Ich hab ein Zeichen gemacht.",
        "Wohin geht die Sonne? Hinter den Zaun vom Nachbarn. Typisch.",
    ],
    ["Ich ess alles. Nur nicht nacheinander.", "Es gibt heute Suppe. Ich hab drei Häuser weit gerochen.", "Hunger hab ich nicht. Ich ess nur vor."],
    ["Die Ziege hat mich nachgemacht. Alle haben gelacht. Auch die Ziege.", "Ich übe Ziegenblick. Schau.", "Die Ziege gewinnt beim Anstarren. Noch."],
    ["Psst. Sag keinem, dass ich nichts weiß.", "Ich hab ein Geheimnis. Leider vergessen.", "Du hast nichts gesehen. Was war es denn?"],
    [
        "Ich grüß jeden Baum. Bei zweien bin ich nicht sicher, ob sie mich mögen.",
        "Der krumme Baum hat heute nicht gerauscht. Bestimmt was Persönliches.",
        "Bäume hören gut zu. Und sie erzählen es nur den Spechten.",
    ],
    ["Ich bin in Eile. Ich weiß nur noch nicht, wohin.", "Ich war schon da. Jetzt muss ich zurück und losgehen.", "Schnell, schnell! ... Wie bitte? Nein, nur so."],
    ["Früher war ich größer. Das kommt vom Tragen.", "Mein Vater war so groß, der hat sich im Freien gebückt.", "Ich steh gerade. Das Gelände ist schief."],
    ["Ich hab heute schon dreimal geniest. Einer denkt an mich. Einer mit Pfeffer.", "Hatschi. Das war keine Meinung.", "Gesundheit hat keiner gesagt. Ich merk mir das."],
    [
        "Bei uns daheim spukt es. Es räumt aber nichts auf.",
        "Der Geist hat heut die Tür zugemacht. Endlich einer, der dran denkt.",
        "Ich stell ihm Milch hin. Morgens ist sie weg, und die Katze schaut fromm.",
    ],
    ["Ich dichte. Auf Kohl reimt sich nichts Schönes.", "Mein Gedicht hat jetzt zwei Zeilen. Die zweite ist die erste.", "Ziege. Fliege. Liege. Es wird."],
    ["Mein Hut hat eine Seite für Sonntag. Welche, sag ich nicht.", "Unter dem Hut ist noch ein Hut. Man weiß nie.", "Ohne Hut erkennt mich keiner. Mit Hut grüßen sie den Hut."],
    ["Ich kann rückwärts reden. Aber nur Otto.", "Anna geht auch.", "Heute hab ich rückwärts gedacht. Ich bin wieder bei gestern."],
    [
        "Der Wind und ich haben ausgemacht: Er lässt mir den Zaun, ich lass ihm die Wäsche.",
        "Der Wind hält sich nicht an Abmachungen.",
        "Zaun weg, Wäsche da. Er hat das falsch verstanden.",
    ],
    ["Ich hab vor nichts Angst. Außer vor Gänsen.", "Eine Gans hat mich angesehen. Ich geh heute außen herum.", "Da war sie wieder. Sie hat Freunde mitgebracht."],
];
/// What somebody with a spear says while it is loud.
pub fn im_kampf(id: u32) -> &'static str {
    ["Jetzt nicht!", "Der hat angefangen!", "Ich hab ihn! Oder er mich!", "Mein Fuß! Nein, seiner. Gut."][id as usize % 4]
}
/// What the others call somebody who has come through a few nights like that.
pub fn beiname(siege: u8, id: u32) -> Option<&'static str> {
    let v: &[&str] = match siege {
        0 => return None,
        1 => &["einmal gestolpert, trotzdem gewonnen", "hat die Augen zugehabt", "war der mit dem Eimer", "hat laut geschrien"],
        2 | 3 => &["der Unerschrockene, meistens", "trifft inzwischen auch Räuber", "zwei Narben, drei Geschichten", "fürchtet nur noch die Schwiegermutter"],
        _ => &["die Räuber grüßen schon", "schläft mit dem Spieß im Arm", "hat aufgehört zu zählen, bei vier", "wird im Wald mit Vornamen genannt"],
    };
    Some(v[id as usize % v.len()])
}
