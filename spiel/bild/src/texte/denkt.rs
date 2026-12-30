//! What goes on in somebody's head.
use super::*;

/// What goes through somebody's head right now.
pub fn denkt(welt: &Welt, m: &Mensch, regen: bool) -> String {
    // What cannot be at this time of the year does not come to anybody's mind.
    let aus = |x: &[&'static str]| {
        let x = regeln::natur::passende(x, welt.himmel(), welt.uhr());
        x[(m.id as usize * 7 + welt.tag() as usize) % x.len()].to_string()
    };
    if m.tot().is_some() {
        return "...".into();
    }
    if welt.wankelmuetig() && welt.sicher_am_platz() && m.rolle == regeln::leute::Rolle::Dorf && m.id % 3 == 0 && !m.krank() && m.gegner.is_none() {
        return "Könnt Ihr uns noch einmal sagen, was von gestern noch gilt?".into();
    }
    if let Some(s) = welt.szene.as_ref().filter(|s| s.mensch == m.id || s.zweiter == Some(m.id)) {
        let name = |id: u32| welt.wer(id).map_or(String::new(), |m| m.name.clone());
        let t = geschichten::szene_denkt(s.nr, s.fassung, &s.zweiter.map_or(name(s.mensch), |z| format!("{}|{}", name(s.mensch), name(z))), s.zweiter == Some(m.id));
        if !t.is_empty() {
            return t;
        }
    }
    if welt.schlechtes_gewissen(m.id) {
        return aus(&[
            "Einfach freundlich winken, dann merkt es bestimmt keiner.",
            "Warum schauen mich heut bloß alle so an?",
            "Ich war die ganze Nacht daheim. Ja, das sag ich. Die ganze Nacht daheim.",
            "Wenn mich jemand fragt, dann war es der Fuchs.",
        ]);
    }
    // What the lord has just decided, or what they have just come back to.
    if let Some(r) = welt.regungen().find(|r| r.mensch == m.id) {
        return aus(if r.froh {
            &["Der Herr hat zu uns gehalten, das vergess ich ihm so schnell nicht.", "Heut könnt ich die ganze Welt umarmen, sogar die Nachbarn."]
        } else {
            &["Mit dem Herrn red ich heut kein Wort mehr, und morgen wahrscheinlich auch nicht.", "Soll der Herr seine Balken doch einmal selber schleppen!"]
        });
    }
    if let Some(b) = welt.vieh.bulle.as_ref().filter(|b| b.faenger.contains(&m.id)) {
        let n = regeln::bulle::NAMEN[b.name as usize % regeln::bulle::NAMEN.len()];
        return if welt.am_strick(m.id) {
            aus(&[
                "Solange wir beide in dieselbe Richtung wollen, kann ich mir einbilden, dass ich ihn führe.",
                "Wenn ich mich bloß nicht umdrehe, merkt er vielleicht gar nicht, wie viel Angst ich hab.",
                "Sind wir beide schön brav, kommen wir auch heil heim.",
            ])
        } else {
            aus(&[
                "Komm, {}, wir gehen ganz langsam, bis ich mich wieder beruhigt hab.",
                "Er schaut den Strick an, als hätte ich ihn beleidigt.",
                "Komm mit, {}, daheim wartet das schönste Heu auf dich!",
            ])
            .replace("{}", n)
        };
    }
    // Whoever is only passing through has no job here and no plans for tomorrow.
    if m.rolle == regeln::leute::Rolle::Fremder {
        return aus(match m.name.as_str() {
            "Krämer Knut" => &["Wenn ich wieder durchs Tal komm, schau ich gern bei Euch vorbei."],
            n if n.contains("Frieder") => &[
                "So aufmerksam wie Eure Hühner hat mir auf der ganzen Reise noch keiner zugehört.",
                "Meine Fiedel nimmt’s mir immer noch übel, dass ich gestern so mit ihr geschimpft hab.",
                "Wer bei der elften Strophe noch wach ist, darf die zwölfte mitsingen.",
            ],
            n if n.contains("Bader") => &[
                "Bei den schönen Zähnen hier kann ich meine Zange ja gleich wieder einpacken!",
                "Ihr müsst doch nicht gleich weglaufen, nur weil ich die Zange auspacke!",
                "Seit der Kranke da drüben meine Zange gesehen hat, fühlt er sich schon viel besser.",
            ],
            n if n.contains("Humpel") => &[
                "Ich könnt schwören, dass vor der Schlacht noch das rechte Bein das gute war.",
                "Den Geruch von Kohl hab ich im Feld am meisten vermisst.",
                "Ich hab mir fest vorgenommen, diesmal am richtigen Tor zu warten.",
            ],
            n if n.contains("Blasius") => &[
                "Bis Mittag wollt ich schweigen und hab noch nie so oft nach der Sonne geschaut.",
                "Dieser Stein im Schuh ist aus Jerusalem.",
                "Die nächste Bank, auf die ich mich setzen darf, segne ich gleich mit.",
            ],
            n if n.ends_with("Schnörkel") => &[
                "Mir fehlt was am Dach, wenn kein Drache drauf sitzt.",
                "Und wo soll mein Drache sitzen, wenn ihr mir den Balken gerade sägt?",
                "Macht ein wenig hin, Leute, ich möcht den Drachen noch bei Licht aufs Dach setzen!",
                "Die Drachen sollen zur Straße schauen, damit man mein Dach schon von Weitem erkennt.",
            ],
            n if n.ends_with("Herzele") => &[
                "Unter den Giebel passt doch bestimmt noch ein Herz!",
                "Einmal hab ich ein Dach ohne Herz gebaut und war beim Heimgehen richtig traurig.",
                "Wer mault, bekommt zwei Herzen über die Tür.",
                "Das ist schon hübsch, aber ich weiß, dass ihr das noch hübscher könnt!",
            ],
            n if n.ends_with("Windschief") => &[
                "Auf mein Augenmaß verlass ich mich allemal lieber als auf dieses Lot.",
                "Wenn das Haus wirklich so schief wär, wie ihr sagt, würd’s doch längst nicht mehr stehen.",
                "Von meinen Türmen sieht man die Gasse unten, ohne sich aus dem Fenster zu lehnen.",
                "Ich meinte drei Fingerbreit nach links, von mir aus gesehen!",
            ],
            n if n.ends_with("Zupf") => &[
                "Dass der Kerl lammfromm ist, hat mir schon der letzte Käufer fast geglaubt.",
                "Pass auf deine Hosentasche auf, der weiß genau, wo du den Apfel hast.",
                "Wenn er sich so an dich lehnt, will er bloß gekrault werden.",
                "Überleg dir den Kauf gut, allein findet er nicht mehr zu mir zurück.",
            ],
            "Herold" => &[
                "Seit vier Tagen schlepp ich den Pfahl herum und überleg, wie ich ihn nennen soll.",
                "Gefällt Euch die Botschaft nicht, so beschwert Euch bitte bei dem, der sie geschrieben hat.",
                "Wenn ich das ausgerufen hab, nehm ich die Beine in die Hand.",
            ],
            "Fuhrmann" => &[
                "Ich kann doch nicht gleichzeitig die Kiste schleppen und die Taler zählen!",
                "Was haben sie mir bloß in die Kiste gepackt, dass die so schwer ist?",
                "Neugierig bin ich erst, seit mein Herr gesagt hat, ich darf nicht hineinschauen.",
            ],
            "Hauptmann Zwickel" => {
                &["Ich fang am besten in den Ecken an, da hat seit Jahr und Tag keiner mehr gefegt.", "Ich wollte Bäcker werden.", "Von hier hinten hat man den besten Überblick."]
            }
            "Hauptfrau Hilde" => {
                &["Wer nicht hört, spült nachher die Töpfe!", "Ich zeig euch, wie man den ganzen Hof in einem Zug fegt.", "Wer wie ich fünf Söhne hat, erholt sich beim Fegen."]
            }
            "Bruder Ingbert" => &[
                "Ich wär ja lieber in Frieden daheim geblieben, doch der Abt hat mich geschickt.",
                "Darf ich beim Fegen knien?",
                "Ich wollt bloß den einen segnen, und da haben gleich drei den Segen abbekommen.",
            ],
            "Graf Kuno" => &[
                "Wie bringt Ihr’s bloß fertig, dass Eure Straßen so gerade sind?",
                "Das Bier schmeckt mir noch viel besser, seit wir uns wieder vertragen.",
                "Besuchen wir einander nächstes Jahr wieder?",
            ],
            "Frau Walburga" => &[
                "Wenn ich ehrlich bin, schmeckt der Kuchen hier beinahe so gut wie meiner.",
                "Seit wir Frieden haben, trau ich mich sogar in Pantoffeln zu Euch.",
                "Wer hat denn hier so sauber gefegt?",
            ],
            "Abt Ambros" => &[
                "Wenn ich schon das Bier prüfen soll, müsst Ihr mir auch Zeit für einen zweiten Krug lassen.",
                "Nach dem dritten Krug fällt mir das mit dem Frieden gleich viel leichter.",
                "Um dieses Fass beneide ich Euch von Herzen!",
            ],
            n if n.starts_with("Leute von") => &[
                "Wann gibt es Essen?",
                "Hätt ich daheim schon gewusst, wie hoch diese Mauern sind, wär mir ganz anders gewesen.",
                "Sobald wir gegessen haben, packen wir gern mit an.",
                "Mit vollem Magen kämpft sich’s leichter.",
            ],
            n if n.starts_with("Muhme") => &[
                "Setzt euch alle die Mützen auf, damit euch die Ohren warm bleiben.",
                "Der Ofen daheim ist schon an.",
                "Sie haben die Augen von meiner Schwester.",
                "Wir haben’s bald geschafft, und daheim wartet schon die kalte Suppe.",
            ],
            n if n.starts_with("Bruder") => &["Wir tragen dich zur letzten Ruhe.", "Wir sagen jeden Namen einmal laut.", "Wir bleiben, bis die Erde wieder glatt ist."],
            n if n.contains("Hans") => &[
                "Ich schau mir nur an, wie viele Fenster so ein Haus hat.",
                "Eigentlich heiß ich Hans, nur bei der Wache kennt man mich als Franz.",
                "Das Klopfen kommt doch nicht aus dem Sack, das ist mein Herz!",
            ],
            _ => &[
                "Mein Pferd wollte lieber oben auf dem Hügel auf mich warten.",
                "Wenn drüben wirklich alles besser ist, warum will dann keiner dort wohnen?",
                "Schlechte Nachrichten sing ich lieber, dann fällt mir das Überbringen leichter.",
                "Zur Eile hat mich mein Herr getrieben, und nun steh ich hier und wart auf Antwort.",
            ],
        });
    }
    if let regeln::leute::Rolle::Raeuber(b) = m.rolle {
        return match welt.banden.iter().any(|x| x.id == b && x.dieb) {
            _ if welt.herr_von(m).is_some() && welt.banden.iter().any(|x| x.id == b && x.wartet) => aus(&[
                "Wie soll ich denn „Euer Tor steht schief!“ rufen, ohne selber zu lachen?",
                "Hoffentlich machen sie das Tor auf, ich komm doch nie über die Mauer.",
                "Wenn ich den Braten da drinnen rieche, schmeckt mir unsere dünne Suppe noch weniger.",
                "Von unseren drei Schmähliedern reimt sich immerhin schon eins.",
                "Seit vier Jahren warten wir auf den Sold, den er uns für den Sieg versprochen hat.",
            ]),
            true => aus(&[
                "Wenn ich mich ganz klein mach, sehen sie mich vielleicht nicht.",
                "Den Sack hab ich schon so voll mitgebracht, das schwör ich!",
                "Bloß nicht auf den Hund treten.",
            ]),
            _ if welt.banden.iter().any(|x| x.id == b && (x.verjagt || x.umgekehrt)) => aus(&[
                "Wo haben die denn die ganzen Mistgabeln her?",
                "Ich hab gleich gesagt, wir nehmen das andere Dorf.",
                "Lauf nicht so schnell, ich hab nur einen Schuh.",
                "Wenn’s nach mir geht, kommen wir hier nie wieder her!",
            ]),
            _ if welt.banden.iter().any(|x| x.id == b && x.rast) => aus(&[
                "Wie soll ich denn leise singen, wenn ich nur die lauten Stellen kenn?",
                "Nun ist das Tagwerk endlich getan, und da verschüttet mir einer das Bier!",
                "Das Fass schlepp ich keinen Schritt weiter, wir trinken es hier aus.",
                "Wenn wir heut Abend teilen, hätt ich meinen Anteil gern zuerst.",
                "Hoffentlich sieht keiner den Rauch, sonst finden sie uns noch.",
            ]),
            _ => aus(&[
                "Wie bringt man einen bloß dazu, seine Taler herzugeben, ohne bitte zu sagen?",
                "Wer hat gesagt, hier wäre keine Wache?",
                "Mutter wollte, dass ich Müller werde.",
                "Meine Wache geht noch bis Sonnenaufgang.",
            ]),
        };
    }
    let h = welt.haushalt(m.haushalt);
    // Somewhere the joking stops.
    if m.wer == Wer::Kind && welt.muhme.is_some() {
        return aus(&["Die Muhme riecht nach Brot.", "Darf der Frosch mit?", "Ich hab heut Vaters Mütze auf.", "Ist es weit?"]);
    }
    if welt.liegt_im_sterben(m) {
        return aus(&[
            "Ich kann mich noch gut erinnern, wie jung der Vogt damals war.",
            "Setzt Ihr Euch noch ein Weilchen zu mir?",
            "Sagt ihr bitte, wie gut mir heute die Suppe geschmeckt hat.",
            "Ich würd so gern noch einmal zum Brunnen gehen.",
        ]);
    }
    if m.gross > 0 && welt.tag() < m.gross + 3 && m.arbeit.is_none() {
        return aus(&[
            "Endlich bin ich groß genug, dass mir die Ärmel bis ans Handgelenk reichen.",
            "Bloß weil ich groß bin, geb ich doch meinen Frosch nicht her!",
            "Eigentlich wollt ich Bäcker werden, bis ich gehört hab, wann die aufstehen müssen.",
            "Ob mich wohl schon einer mit „Ihr“ anredet, wenn ich durchs Dorf geh?",
        ]);
    }
    if welt.strenger_winter() && m.wer != Wer::Kind && !m.krank() && m.arbeit.is_none() && (m.id + welt.tag()) % 3 == 0 && h.is_some_and(|h| h.hunger() <= 0. && h.kalt() <= 0.3) {
        return if welt.jahreszeit() == 3 {
            aus(&[
                "Als draußen der Wolf geheult hat, hat unser Hund unterm Bett ganz leise mitgeheult.",
                "Draußen heult was. Hoffentlich ist das nur der Wind.",
                "Die Großmutter sagt, als sie klein war, sind die Winter noch viel kälter gewesen.",
            ])
        } else {
            aus(&[
                "Bei der Kälte beneide ich die Zwiebel um ihre sieben Häute.",
                "Ziehen die Gänse so früh fort, steht uns ein kalter Winter bevor.",
                "Wenn der Vogt übers Knie klagt, hack ich lieber Holz für den Winter.",
            ])
        };
    }
    if m.krank() && h.is_some_and(|h| h.hunger().max(h.kalt()) >= 3.) {
        return aus(&[
            "Bitte helft mir, ich bin so krank.",
            "Ich bin zu schwach, um aufzustehen.",
            "Mir geht es immer schlechter. Kann jemand nach uns sehen?",
            "Bitte kommt nach uns sehen. Ich bin sehr krank.",
        ]);
    }
    if m.krank() {
        return aus(&[
            "Ich bin krank und brauche Ruhe.",
            "Mir ist so schwindlig, dass ich mich kaum auf den Beinen halten kann.",
            "Ich hab Bauchweh, und die Großmutter will mir schon wieder Zwiebeln aufs Ohr legen.",
            "Ich bin krank und hätt so gern eine heiße Suppe.",
        ]);
    }
    if h.is_some_and(|h| h.hunger() > 0.) {
        return aus(&[
            "Daheim haben wir kaum noch was zu essen.",
            "Ich hab Hunger. Kann uns jemand Essen bringen?",
            "Bei uns reicht das Essen nicht mehr für alle.",
            "Ich hätt so gern eine warme Mahlzeit.",
        ]);
    }
    if h.is_some_and(|h| h.kalt() > 0.3) {
        return aus(&[
            "Wir frieren. Bringt Ihr uns bitte Holz für den Ofen?",
            "Bei uns ist es so kalt, dass sogar der Hund zu mir unter die Decke kriecht.",
            "Bei uns in der Stube ist es genauso kalt wie draußen.",
            "Hätten wir doch endlich wieder Brennholz für den Ofen!",
        ]);
    }
    if matches!(m.haltung, Haltung::Hinfallen | Haltung::Aufrappeln) {
        return aus(&[
            "Wer schubst da?",
            "Ich wollt mich ohnehin ein wenig setzen.",
            "Warum fall ich immer dann hin, wenn alle zuschauen?",
            "Auf die Knie wollt ich eigentlich erst zum Beten.",
        ]);
    }
    if welt.auf_dem_eis(m) || m.haltung == Haltung::Schlittern {
        return aus(match m.wer {
            Wer::Kind => &[
                "Darf ich bitte noch ein einziges Mal rutschen?",
                "Wenn Till da unten stehen bleibt, brauch ich gar nicht zu bremsen.",
                "Ob der Fisch da unten auch gern mal übers Eis rutschen würde?",
                "Vielleicht hat Mutter nur so leise Nein gesagt, damit ich’s überhör.",
            ],
            _ => &[
                "Ich wollt bloß sehen, wie gut das Eis rutscht.",
                "Als ich jünger war, bin ich schon mal rückwärts bis Weiherfeld gerutscht.",
                "Hoffentlich war das eben mein Knie und nicht das Eis.",
            ],
        });
    }
    if welt.bahn.as_ref().is_some_and(|b| regeln::abstand(m.ort, b.punkt(5., 0.)) < 11.)
        && matches!(m.haltung, Haltung::Rufen | Haltung::Staunen | Haltung::Zeigen | Haltung::Lachen | Haltung::Stehen)
        && m.wer != Wer::Kind
    {
        return aus(&[
            "Nach der nächsten Runde kommt ihr mir aber wirklich vom Eis!",
            "Mein Schwager ist schon drüben, der traut sich immer als Erster aufs Eis.",
            "Wenn ich schon auf die Kinder aufpass, kann ich doch auch einmal mitrutschen.",
            "Ich würd ihm gern zeigen, wie man da unten heil um die Kurve kommt.",
        ]);
    }
    if m.wer == Wer::Kind {
        return aus(&[
            "Ich hab meinen Frosch nach dem Vogt benannt, aber verratet ihm das bloß nicht!",
            "Wer als Letzter am Brunnen ist, muss baden!",
            "Ich schwank noch zwischen Räuber und Bäcker, was würdest du denn werden?",
            "Als ich hier ankam, war das Huhn schon grün, ehrlich!",
            "Willst du mal fühlen, wo mir der Zahn ausgefallen ist?",
            "Nimm mal den Fuß weg, da will meine Ameise durch!",
            "Wer unter einer Brücke wohnt, hört der jeden Schritt über sich?",
        ]);
    }
    // Just called off the field: the sickle is still in the hand, the head is elsewhere.
    let feld = m.arbeit.and_then(|a| welt.bau(a)).is_none_or(|b| b.art == Art::Acker);
    let tut: &[&'static str] = match m.haltung {
        Haltung::Faellen => &[
            "Hoffentlich hört mich jeder rufen, bevor der Baum fällt.",
            "Wie alt ich wohl bin, wenn der nächste Baum so groß ist wie der hier?",
            "Ich geh lieber einen Schritt zurück, der Baum neigt sich nach links.",
            "Seit zwanzig Schlägen sag ich mir, drei brauch ich noch.",
        ],
        Haltung::Hacken => &[
            "Wenn der Vogt die Stücke zählt, spalt ich jedes Scheit lieber zweimal.",
            "Den Knorren da lass ich dem Neuen.",
            "Beinahe hätt ich mir mit der Axt den Schuh ausgezogen!",
        ],
        Haltung::Eishacken => &[
            "Wie kann das Loch bloß jede Nacht so gründlich zufrieren?",
            "Ob die Fische da unten wohl hören, wie ich ans Eis klopfe?",
            "Beim Singen komm ich schneller durchs Eis, nur verscheuch ich damit die Fische.",
        ],
        Haltung::Angeln if welt.eis.dick >= regeln::eis::TRAEGT => &[
            "Ob dem Fisch der Weg bis unters Eis zu kalt ist?",
            "Wenn nicht bald was anbeißt, friert mir noch das Loch wieder zu.",
            "Sei mal ganz leise, ich glaub, er überlegt noch.",
        ],
        Haltung::Angeln => &[
            "Bloß keinen Mucks!",
            "So lang wie mein Arm war der Fisch bestimmt, wenn ich eine Faust mach.",
            "Seit Stunden schauen der Fisch und ich uns an und keiner gibt nach.",
            "Daheim glauben sie, das hier ist Arbeit.",
        ],
        Haltung::Haemmern => &[
            "Ich glaub, diesmal hält der Nagel.",
            "Den Nagel hab ich mit Absicht so krumm geschlagen.",
            "Gestern war mein Daumen noch blau, heute schimmert er schon lila.",
            "Bevor ich über den schimpfe, der das ausgemessen hat, schau ich lieber nach, ob ich’s selbst war.",
        ],
        Haltung::Decken => &["Von hier oben sieht man, wer nichts tut.", "Warum hab ich auch hinunterschauen müssen?", "Unten hieß es, die Leiter hält."],
        Haltung::Pflastern => &[
            "Wo find ich noch einen Stein, der genau in die Lücke passt?",
            "Den Stein hier kenn ich schon am Druck im Knie.",
            "Bleib doch liegen, ich hab dich eben erst ins Pflaster gesetzt!",
        ],
        Haltung::Saegen => &[
            "Sägen wir so weiter, wird das bis zum Abend noch ein Brett.",
            "Ich hätt die Finger doch ganz gern noch alle, wenn wir fertig sind.",
            "Das Sägemehl bekomm ich mein Lebtag nicht mehr aus den Haaren.",
        ],
        Haltung::Graben => &[
            "Von da oben lässt sich leicht rufen, ich soll tiefer graben.",
            "Wenn ich für jeden Stein hier einen Taler bekäme, könnt ich längst aufhören zu graben.",
            "Wer hat mir da oben den Himmel zugestellt?",
        ],
        Haltung::Schmieden => &[
            "So nah am Schmiedefeuer wird mir selbst im Winter warm.",
            "Riechst du auch, wie mir die Haare versengen?",
            "Seit ich an der Esse steh, muss man mir alles zweimal sagen.",
        ],
        Haltung::Liegen => &["Chrrr.", "Lasst mich noch ein Weilchen schlafen.", "Nein, Herr Vogt, das ist mein Schwein … chrrr.", "Wer hat die Decke?"],
        Haltung::Fegen => &[
            "Wie früh muss ich denn aufstehen, damit ich vor dem Dreck hier bin?",
            "Wer fegt eigentlich beim Vogt?",
            "Seit einer Stunde fegen der Nachbar und ich uns den Dreck gegenseitig vor die Tür.",
        ],
        Haltung::Schoepfen | Haltung::Kurbeln => &[
            "Ich möcht lieber gar nicht wissen, was da unten im Wasser schwimmt.",
            "Seit Ostern will ich schon das Loch in dem Eimer flicken.",
            "Ruf ich in den Brunnen, so gibt mir wenigstens einer Antwort.",
        ],
        Haltung::Giessen => &["Wenn’s schon nicht regnet, helf ich eben ein bisschen nach.", "Hoffentlich macht den Pflanzen das eiskalte Wasser nichts aus."],
        Haltung::Trauern => {
            &["Ich weiß noch, wie wir uns das letzte Ei geteilt haben.", "Ich komm immer noch her, um dir zu erzählen, was im Dorf passiert.", "So still war es hier noch nie."]
        }
        Haltung::Jaeten => &[
            "Wär das Unkraut so gut wie Kohl, könnten wir das halbe Dorf satt machen.",
            "Seit ich hier im Beet knie, knackt es beim Aufstehen auf beiden Seiten.",
            "Hoffentlich hab ich da nicht den Kohl mit ausgerupft!",
        ],
        Haltung::Saeen if feld => {
            &["Eins für mich, eins für die Krähe.", "Die Krähe schaut mir bei jedem Korn auf die Finger.", "Nach dem Säen kommt meine liebste Arbeit, da wart ich, bis es wächst."]
        }
        Haltung::Sicheln if feld => &[
            "Jedes Mal, wenn ich mich nach dem Korn bück, zieht’s mir im Kreuz.",
            "Ich bin froh, dass das Korn endlich reif ist.",
            "Da hat sich ja eine ganze Mäusefamilie im Korn versteckt!",
        ],
        Haltung::Kaufen => &[
            "Was kostet das? Nein, was kostet es wirklich?",
            "Vorige Woche hab ich für weniger Taler ein größeres Stück bekommen.",
            "Ich hab daheim versprochen, dass ich bloß schau und nichts kauf.",
        ],
        Haltung::Verkaufen => &[
            "So frisch wie das noch aussieht, glaubt mir kein Mensch, dass es von gestern ist!",
            "Wer die Ware so fest drückt, muss sie auch kaufen!",
            "Sag daheim, du hast mich übers Ohr gehauen.",
        ],
        Haltung::Einschiessen | Haltung::Ausbacken => &[
            "Machst du mir bitte die Ofentür zu, sobald das Brot drin ist?",
            "Der erste Laib, der mir missrät, gehört mir.",
            "So dunkel mögen bei uns alle die Kruste, jedenfalls hoff ich das.",
        ],
        Haltung::Kneten if m.arbeit.and_then(|a| welt.bau(a)).is_some_and(|b| b.art == Art::Backstube) => &[
            "Wie bekomm ich bloß all das Mehl wieder aus der Nase?",
            "Ich würd mich auch gern so lang ausruhen dürfen wie der Teig.",
            "Seit die Meisterin gesagt hat, ich soll den Teig hauen, denk ich dabei an meinen Schwager.",
        ],
        Haltung::Tanzen => {
            &["Hoffentlich hält mein Knie noch einen Tanz lang durch.", "Wer führt hier eigentlich?", "Wenn ich immer so schön stolpern könnt, würd ich’s den andern beibringen."]
        }
        Haltung::Musizieren => &[
            "Ich kann zwei Lieder und spiel aus Versehen immer beide gleichzeitig.",
            "Die Katze ist mir mitten im Lied davongelaufen, dabei kam die schönste Stelle erst noch.",
            "Spiel ich nur laut genug, singt vielleicht einer mit, der die Weise kennt.",
        ],
        Haltung::Reden => &[
            "Und dann sagt sie zu mir … nein, das kann ich nicht laut sagen.",
            "Hast du gehört? Der Vogt hat wieder im Stall geschlafen.",
            "Setz dich lieber hin, wenn ich dir das von Anfang an erzählen soll.",
            "Und der Ochse hat auch noch genickt!",
        ],
        Haltung::Essen => {
            &["Das riecht so gut, dass ich mir bestimmt gleich wieder die Zunge verbrenne.", "Isst du das noch?", "Gehört das, was da in der Suppe schwimmt, wirklich mit rein?"]
        }
        Haltung::Trinken | Haltung::Anstossen => {
            &["Das ist schon der dritte Krug, der mein letzter sein soll.", "Auf den Wirt, der mir das alles anschreibt!", "Wer morgen früh aufsteht, ist selber schuld."]
        }
        Haltung::Frieren if welt.jahreszeit() != 3 => &["Klapper ich so laut?", "Wer war das? Wer lacht da?", "Mir schlottern ja die Knie!"],
        Haltung::Frieren => &["Ist das k-k-kalt!", "Ich spür meine Nasenspitze kaum noch.", "Ob’s bis zum Frühling noch lang hin ist?"],
        _ => &[],
    };
    if !tut.is_empty() {
        return aus(tut);
    }
    if m.traegt().is_some() {
        return aus(&[
            "Ich schnauf doch immer so, auch wenn ich gar nichts trage!",
            "Wer hat das denn so weit weggestellt?",
            "Bei jedem Schritt knackt mir das Kreuz.",
            "Setz ich das einmal ab, komm ich selber nicht mehr hoch.",
        ]);
    }
    // Nothing special in hand: the trade, the weather or the hour comes to mind.
    use Art::*;
    let mut kopf: Vec<&'static str> = match m.arbeit.and_then(|a| welt.bau(a)).map(|b| b.art) {
        Some(Holzfaeller) => {
            vec!["Ich sag jedem Baum noch ein paar nette Worte, bevor ich ihn fälle.", "Wenn ich so weitermache, hab ich am Abend in jedem Finger einen Splitter."]
        }
        Some(Foerster) => {
            vec!["Aus meinem kleinen Udo da drüben wird eines Tages ein prächtiger Balken.", "Ich wär den Holzfällern dankbar, wenn sie meine Bäumchen erst mal wachsen ließen."]
        }
        Some(Saege) => vec!["Sogar im Traum säg ich noch Bretter.", "Steht die Säge schon still? Ich hör sie immer noch."],
        Some(Fischer) => vec!["Riech ich nach Fisch? Ich merk da nichts.", "Warum rücken die andern beim Essen immer so weit von mir weg?"],
        Some(Steinbruch) => vec!["Der Berg ist zwar härter als ich, aber ich bin sturer.", "Den Staub vom Steinbruch schmeck ich noch beim Abendbrot."],
        Some(Stollen) => vec!["Über Tage verlauf ich mich jedes Mal.", "Wenn’s hier unten nur ein bisschen stärker tropfen würde, könnt man’s schon Regen nennen."],
        Some(Bauernhof | Acker) => vec!["Kaum ist der Acker endlich trocken, wünsch ich mir schon wieder Regen.", "Der Gockel und ich, wir sind uns nicht grün."],
        Some(Weide) => vec!["Wie soll ich denn die Schafe alle zählen, wenn ich dabei immer einschlafe?", "Ausgerechnet das schwarze Schaf frisst mir aus der Hand."],
        Some(Muehle) => vec!["Bei Flaute würd ich am liebsten selber gegen die Mühlenflügel pusten.", "Sogar im Schlaf hör ich noch die Mühle klappern."],
        Some(Backstube) => vec!["Wer hat sich das bloß ausgedacht, dass ein Bäcker um vier aufstehen muss?", "Die Kruste hab ich mit Absicht so dunkel werden lassen."],
        Some(Schmiede) => vec![
            "Am liebsten hätten sie ihr Werkzeug schon gestern gehabt und möglichst umsonst.",
            "Ich wär schon froh, wenn ich mir heut mal keinen Finger an der Esse verbrenne.",
        ],
        Some(Salzerei) => vec!["Seit ich den ganzen Tag Fisch einsalze, schmeckt mir daheim alles zu fad.", "Das mit dem Einsalzen hat mir mein Onkel Gerold beigebracht."],
        Some(Braukeller) => vec!["Ich nehm mir beim Brauen besonders viel Zeit fürs Probieren.", "Wenn das Bier so gut wird, wie es riecht, behalt ich ein Fass für mich."],
        Some(Taverne) => {
            vec!["Bevor ich dir wieder was anschreibe, hätt ich gern die Taler vom letzten Mal.", "Wer bläst denn die Kerze aus, wenn der letzte Gast schon schläft?"]
        }
        Some(Karrenschuppen) => {
            vec!["Wenn ich rechts neben dem Karren lauf, zieht er mir immer nach links.", "Bergab macht mir der Karren am meisten Sorgen, weil er da ganz von allein fährt."]
        }
        Some(Ochsenstall) => {
            vec!["Ich nenn meinen Ochsen Herbert und hoff, dass er irgendwann drauf hört.", "Würdest du jetzt bitte den Karren ziehen, bevor ich dich auch noch anschieben muss?"]
        }
        Some(Wachturm) => vec![
            "Beinah hätt ich meinem eigenen Schatten „Wer da?“ zugerufen.",
            "Bei so viel Ruhe auf der Wache muss ich aufpassen, dass ich nicht einnicke.",
            "Ausgerechnet da, wo der Spieß an der Schulter liegt, juckt es mich.",
        ],
        _ => vec!["Ich würd ja gleich mit anpacken, wenn ich wüsste, wo ich anfangen soll.", "Wenn ich Euch schon die Tür aufhalte, könnt Ihr mich doch wenigstens grüßen."],
    };
    let (zeit, stunde) = (welt.jahreszeit(), welt.stunde());
    if regen && zeit != 3 {
        kopf.extend([
            "Bei dem Wetter wär ich lieber eine Ente.",
            "Hört Ihr, wie meine Schuhe im Schlamm schmatzen?",
            "Mein Vater hat bei so einem Regen eine Woche lang versprochen, dass es gleich aufhört.",
        ]);
    } else {
        kopf.extend(
            [
                ["Könnten die Vögel im Frühling mit dem Singen nicht warten, bis die Sonne aufgeht?", "Sobald die ersten Blumen blühen, fängt auch meine Nase an zu kitzeln."],
                ["Bei der Hitze würd ich am liebsten bis zum Herbst im Bach sitzen bleiben.", "Ich ruh mich im Sommer schon mal für die ganze Arbeit im Winter aus."],
                ["Könnten die Blätter mit dem Fallen bitte warten, bis ich fertig gefegt hab?", "Wenn ich mich auf meine Nase verlassen kann, regnet’s bald."],
                ["Beim Ausatmen mach ich mehr Dampf als der Suppentopf.", "Als wir klein waren, konnten wir uns noch ganz im Schnee verstecken."],
            ][zeit as usize % 4],
        );
    }
    if !(5.5..20.5).contains(&stunde) {
        kopf.extend(["Schön leise, damit die andern noch ein wenig schlafen können.", "Hoffentlich war ich das selbst, als es da hinten geraschelt hat."]);
    } else if stunde < 8. {
        kopf.push("Wach bin ich schon, nur wartet bitte noch ein Weilchen mit Euren Fragen.");
    }
    // Everybody has one thing on their mind, whatever the weather. It weighs as much as all the rest.
    let eigen = TICKS[m.id as usize % TICKS.len()];
    if (m.id + welt.tag()) % 2 == 0 { eigen[(m.id + welt.tag()) as usize / 2 % 3].into() } else { aus(&kopf) }
}
/// What somebody comes back to again and again.
const TICKS: [[&str; 3]; 20] = [
    [
        "Auf dem Weg von daheim bis hierher verzähl ich mich jedes Mal.",
        "Wie kommt’s, dass ich bis hierher zwei Schritte mehr gebraucht hab als gestern?",
        "Genau beim vierzigsten Schritt bin ich in den Bach gelaufen.",
    ],
    [
        "Mein Huhn heißt Frau Schmidt, und wir sagen immer noch „Ihr“ zueinander.",
        "Warum schaut mich denn Frau Schmidt so streng an?",
        "Zum ersten Ei hab ich Frau Schmidt gleich gratuliert.",
    ],
    [
        "Wenn mich das linke Knie so zwickt, gibt’s Regen.",
        "Mein rechtes Knie meint, es gibt Sonne, das linke ist anderer Meinung.",
        "Wenn sich keins von beiden Knien meldet, wird mir erst recht bang.",
    ],
    [
        "Was haltet Ihr von meiner neuen Erfindung, dem Eimer ohne Boden?",
        "An meinem Eimer muss ich noch was ändern, mir läuft das Wasser in die Schuhe.",
        "Stell dir mal vor, wie schnell die Kühe mit Rädern unter den Füßen wären!",
    ],
    [
        "Der Turm, den mein Vetter gesehen hat, wird jedes Mal höher, wenn er davon erzählt.",
        "Mein Vetter kennt den König, aber ob der König auch meinen Vetter kennt?",
        "Vor sechs Jahren hat mein Vetter gesagt, er kommt bald zu Besuch.",
    ],
    [
        "Ich hätt gern noch einen runden Stein für meine Sammlung.",
        "Hat jemand meinen Stein vertauscht? Ich könnt schwören, der sah gestern anders aus.",
        "Von meinen siebenundvierzig Steinen kennt meine Familie erst zwölf.",
    ],
    [
        "Ich glaub, der Mond schaut nur bei uns rein.",
        "Ob ich die Sonne morgen an dem kleinen Fleck wiedererkenn?",
        "Wieso muss die Sonne ausgerechnet hinter dem Zaun vom Nachbarn untergehen?",
    ],
    [
        "Am liebsten hätt ich von allem ein bisschen auf einmal auf dem Teller.",
        "Dass es heute Suppe gibt, hab ich schon drei Häuser weiter gerochen.",
        "Ich ess lieber noch einen Bissen, sonst hab ich gleich wieder Hunger.",
    ],
    ["Als die Ziege mich nachgemacht hat, musste sogar ich mitlachen.", "Schau mal, seh ich so schon aus wie die Ziege?", "Eines Tages blinzelt die Ziege vor mir!"],
    [
        "Verrat bloß keinem, dass ich selber nichts davon weiß.",
        "Ich würd dir mein Geheimnis ja erzählen, wenn ich mich bloß noch dran erinnern könnte.",
        "Wenn dich jemand fragt, hast du doch bestimmt nichts gesehen, oder?",
    ],
    [
        "Ich grüß jeden Baum, auch wenn ich bei zweien nicht so recht weiß, ob sie mich mögen.",
        "Ob der krumme Baum was gegen mich hat, weil er heut gar nicht gerauscht hat?",
        "Den Bäumen kann ich alles erzählen, die verraten’s höchstens den Spechten.",
    ],
    [
        "Wenn ich mich doch nur erinnern könnte, wohin ich’s so eilig hatte!",
        "Vor lauter Eile bin ich schon wieder am Ziel vorbeigelaufen.",
        "Ich lauf gern ein bisschen schneller, dann fragen die Leute, was es Neues gibt.",
    ],
    [
        "Vom vielen Schleppen bin ich bestimmt schon ein Stück kleiner geworden.",
        "Mein Vater war so groß, der hat sich im Freien gebückt.",
        "Von hier aus sieht man doch, wie schief der Boden unter meinen Füßen ist!",
    ],
    [
        "Wer mahlt denn da den ganzen Pfeffer? Ich komm aus dem Niesen nicht mehr raus!",
        "Ich musste doch bloß niesen, das war kein Widerspruch!",
        "Einer von euch hätte mir ruhig Gesundheit wünschen können.",
    ],
    [
        "Wenn der Geist schon bei uns wohnt, könnte er auch mal beim Aufräumen helfen.",
        "Wenigstens denkt unser Hausgeist daran, die Tür hinter sich zuzumachen.",
        "Wenn morgens die Milch für den Geist weg ist, schaut die Katze immer besonders unschuldig.",
    ],
    [
        "Fällt dir für mein Gedicht ein schönes Wort ein, das sich auf Kohl reimt?",
        "Die erste Zeile von meinem Gedicht gefällt mir so gut, dass ich sie gleich noch mal nehme.",
        "Seit mir zur Ziege die Fliege eingefallen ist, komm ich mit dem Dichten richtig voran.",
    ],
    [
        "Welche Seite vom Hut ich an Festtagen nach vorn dreh, verrat ich Euch nicht.",
        "Ich trag vorsichtshalber zwei Hüte, falls der Wind mir den ersten vom Kopf weht.",
        "Manchmal glaub ich, die Leute grüßen bloß meinen Hut, ohne den erkennt mich ja keiner.",
    ],
    [
        "Ich kann den Namen Otto schon genauso schnell rückwärts sagen wie vorwärts.",
        "Den Namen Anna kann ich auch schon rückwärts sagen.",
        "Ich hab so lang rückwärts gedacht, bis ich wieder bei gestern war.",
    ],
    [
        "Ich hab dem Wind die Wäsche versprochen, wenn er mir den Zaun stehen lässt.",
        "Dem Wind glaub ich kein Wort mehr, seit der Zaun im Graben liegt.",
        "Da nimmt mir der Wind den Zaun mit, wo ich ihm doch die Wäsche versprochen hab!",
    ],
    [
        "Wenn mich jemand fragt, wovor ich Angst hab, fallen mir eigentlich bloß Gänse ein.",
        "Seit mich die Gans so angeschaut hat, geh ich lieber außen herum.",
        "Diesmal hat die Gans auch noch die ganze Schar mitgebracht!",
    ],
];
/// What somebody with a spear says while it is loud.
pub fn im_kampf(id: u32) -> &'static str {
    ["Lasst mich, ich muss mich wehren!", "Wir werden angegriffen!", "Ich kämpfe noch!", "Ich kann hier nicht weg, wir sind mitten im Kampf!"][id as usize % 4]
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
