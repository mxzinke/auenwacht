//! Every word of the little stories, each heard once. Knows only the rules, so that a test there can read it too.
//! {n} is whose story it is, {a} the other one in it, {t} a number, {w} goods.
use regeln::{
    klein::{AB, STUMM},
    schritte::MAL,
    vorfall::Sache,
};

/// Number, wording; the slip; what they say, what the other one says; the answers; how it ends; how it ends if nobody listens.
type Worte = (u8, u8, &'static str, &'static str, &'static str, &'static str, &'static str, &'static str);

#[rustfmt::skip]
pub const ALTE: &[Worte] = &[
    // A child is lost. Ends: found, alone.
    (0, 0, "Wo ist {n}?", "{n} ist weg! Eben hat {n} noch den Hund gewaschen. Der Hund ist da. Er ist trocken.", "Ich hab mich nicht verlaufen. Das Dorf ist weg.",
        "Alle suchen!|Kommt schon wieder|Ab nach Hause!", "{n} ist wieder da|{n} kam allein heim und schmollt", ""),
    (0, 1, "{n} fehlt beim Essen", "{n} fehlt beim Essen. {n} fehlt nie beim Essen!", "Ein Eichhörnchen hat gesagt, hier geht es lang.",
        "Alle Mann suchen|Der Hunger bringt's|Komm, es gibt Suppe", "{n} sitzt am Tisch. Zweiter Teller.|{n} hat allein heimgefunden. Der Suppe nach.", ""),
    (0, 2, "Hat wer {n} gesehen?", "Hast du {n} gesehen? So groß, laut und klebrig.", "Ich wein gar nicht. Das ist Tau.",
        "Wir finden das|Warte noch ein bisschen|Nicht weinen. Heim!", "{n} gefunden. Noch klebriger.|{n} ist zurück und sagt, der Wald war doof", ""),
    (0, 3, "{n} ist einem Bären nach", "{n} wollte nur kurz einen Bären streicheln. Wir haben doch gar keinen Bären!", "Ich hab den Bären gefunden. Er ist ein Baum.",
        "Los, suchen!|Der Bär bringt es zurück|Sag dem Baum tschüss", "{n} ist da. Der Bär war ein Baum.|{n} kam zu Fuß. Der Bär wollte nicht tragen.", ""),
    // A pot in the ground. Ends: coins, kept.
    (1, 0, "{n} hat etwas ausgegraben", "Ein Topf voll Münzen! Eine Rübe wär mir lieber gewesen. Rüben zählt keiner nach.", "",
        "In die Kasse|Halbe-halbe|Behalt es", "+{t} Taler. Und ein leerer Topf.|{n} zählt zum dritten Mal", "{n} hat den Topf wieder eingegraben. Zu viel Aufregung."),
    (1, 1, "Bei {n} hat es geklonkt", "Klonk hat es gemacht. Erst dachte ich, das ist mein Knie.", "",
        "Das ist Burggeld|Wir teilen|Dein Knie, dein Geld", "Das Knie hat {t} Taler gebracht|{n} klopft jetzt überall", "{n} hält es weiter für das Knie"),
    (1, 2, "{n} starrt in ein Loch", "Da liegt Geld. In der Erde. Wer pflanzt denn so was?", "",
        "Ernten, für alle|Die Hälfte ernten|Gieß es schön", "Die Ernte: {t} Taler|{n} gießt jetzt das Loch", "{n} hat zugeschüttet und einen Stock drangesteckt. Fürs Frühjahr."),
    // A bet. Ends: won, lost, a draw, none.
    (2, 0, "{n} gibt an", "{a} sagt, ich wär langsam. Dabei verliert {a} sogar gegen den eigenen Schatten.", "Ich red nicht. Ich gewinne.",
        "Auf {n}|Auf {a}|Weiterarbeiten!", "{n} gewinnt! +{t} Taler|{n} gewinnt. Dein Einsatz ist weg.|Unentschieden. Beide sagen, sie waren besser.|Keine Wette. Beide sagen, sie hätten gewonnen.", "Die Wette fällt aus. Beide feiern den Sieg."),
    (2, 1, "{n} und {a} sind sich uneinig", "Bis heut Abend schaff ich mehr als {a}. Mit einer Hand. Gut, mit zwei.", "Die zweite Hand hat gestern auch nichts gemacht.",
        "Ein Taler auf {n}|Ein Taler auf {a}|Alle Hände arbeiten", "{n} war schneller. +{t} Taler|{n} war schneller. Du hast auf die falsche Hand gesetzt.|Gleich viel. Sie zählen noch mal. Und noch mal.|Die Hände gehen wieder an die Arbeit", "Keiner hat zugesehen. Damit zählt es nicht, sagt {a}."),
    (2, 2, "{n} fordert {a} heraus", "Wer heute mehr schafft, darf eine Woche lang recht haben.", "Ich hab schon recht. Ich will nur, dass es wer merkt.",
        "{n} soll recht haben|{a} soll recht haben|Recht hat der Vogt", "{n} hat eine Woche recht. Und du {t} Taler.|{n} hat eine Woche recht. Es wird eine lange Woche.|Beide haben recht. Das wollte keiner.|Der Vogt hat recht. Wie langweilig.", "{n} und {a} haben jetzt abwechselnd recht"),
    // The messenger from next door. Ends: sent, refused.
    (3, 0, "Ein Bote am Tor", "Mein Herr hat keine Vorräte mehr. Er sagt, es sei Absicht. Habt ihr {w}?", "",
        "Schickt es ihm|Selber knapp", "Der Nachbar will sich erinnern|Der Bote geht. Er seufzt sehr laut.", "Der Bote ist weg. Er hat ins Gästebuch gemalt. Einen Hintern."),
    (3, 1, "Der Nachbar lässt fragen", "Wir bräuchten {w}. Mein Herr weint nicht, das ist der Rauch.", "",
        "Hier, nehmt|Heute nicht", "Der Nachbar weint immer noch. Jetzt vor Freude.|Der Bote zählt laut, was hier alles herumliegt", "Der Bote sagt daheim, hier wohnt keiner"),
    (3, 2, "Schon wieder der Nachbar", "Mein Herr hat gewettet, dass ihr uns {w} gebt. Er hat sein Pferd gesetzt. Ich wär gern zurückgeritten.", "",
        "Rettet das Pferd|Dann lauft ihr eben", "Das Pferd ist gerettet. Es weiß es noch nicht.|Der Bote geht zu Fuß. Das Pferd auch, aber woanders.", "Der Bote ist zu Fuß heim. Jetzt hat das Pferd recht."),
    // A wedding. Ends: today, tomorrow, married, quietly.
    (4, 0, "{n}!", "Wir wollen heiraten! {a} weiß es auch schon.", "Ich hab ja gesagt. Dann hab ich gefragt, wozu.",
        "Dann wird gefeiert!|Aber leise", "Heute Abend heiraten {n}|Morgen Abend heiraten {n}|{n} sind ein Paar|{n} sind ein Paar. Psst.", "{n} fragen ein andermal. {a} übt noch den Satz."),
    (4, 1, "{n} halten Händchen", "{a} hat mir den letzten Fisch gegeben. Das ist Liebe.", "Ich mag gar keinen Fisch.",
        "Ein Fest für den Fisch!|Heiratet, aber still", "Heute Abend ist Hochzeit: {n}|Morgen Abend ist Hochzeit: {n}|{n} haben ja gesagt. Beide. Gleichzeitig.|{n} sind verheiratet. Der Fisch war Zeuge.", "{n} warten noch. Der Fisch hält sich nicht so lang."),
    // Asleep at work. Ends: wet, woken, by himself.
    (5, 0, "{n} ist sehr still", "Chrrr ... ich steh schon, Mutter ... chrrr ...", "",
        "Weckt {n}!|Schlafen lassen|Eimer Wasser", "{n} ist jetzt wach. Und nass.|{n} ist wach und war es angeblich immer|{n} ist von allein aufgewacht und erschrocken, wie fleißig alle sind", "{n} hat ausgeschlafen und sagt, es war eine Übung"),
    (5, 1, "Da schnarcht die Arbeit", "Ich schlaf nicht. Ich prüf von innen, ob die Augen zu sind. Chrrr.", "",
        "Aufwachen!|Lasst die Augen prüfen|Wasser marsch", "Die Augen von {n} sind offen. Alles andere tropft.|{n} meldet: Augen waren zu, alles in Ordnung|Prüfung beendet. {n} fängt gleich mit der nächsten an.", "{n} ist fertig mit Prüfen. Das andere Auge kommt morgen dran."),
    (5, 2, "{n} arbeitet im Liegen", "Chrrr ... drei Schafe ... chrrr ... das vierte ist der Vogt ...", "",
        "Zähl im Stehen!|Weiterzählen lassen|Das fünfte ist nass", "{n} hat sich verzählt. Und tropft.|{n} steht. Das vierte Schaf auch.|{n} ist bei hundert aufgewacht. Der Vogt war dreimal dabei.", "{n} ist wach. Die Schafe sind noch müde."),
    (5, 3, "{n} macht kurz die Augen zu", "Fünf Minuten hab ich gesagt. Ich hab nur nicht gesagt, welche.", "",
        "Diese hier sind um|Noch mal fünf|Fünf Liter", "{n} hat jetzt gebadet. Für dieses Jahr reicht es.|{n} steht auf und sucht die fünf Minuten|{n} kommt zurück. Es waren sehr lange fünf Minuten.", "{n} ist aufgestanden, weil der Boden so hart war"),
    // Walks asleep. Ends: brought home, wakes outside, wakes on coins.
    (6, 0, "Da läuft einer im Hemd", "Ich bin ein Huhn. Alle Hühner müssen jetzt baden.", "",
        "Heimbringen|Laufen lassen", "{n} liegt wieder im Bett|{n} ist im Freien aufgewacht. Kein Huhn mehr.|{n} ist auf {t} Talern aufgewacht", ""),
    (6, 1, "{n} geht mit den Augen zu", "Wer hat das Schwein auf den Turm gelassen? ... Schönes Schwein.", "",
        "Bring das Schwein heim|Lass das Schwein laufen", "{n} schläft. Das Schwein war das Kissen.|{n} ist draußen aufgewacht und fragt nach dem Schwein|Das Schwein hat {t} Taler gelegt, sagt {n}", ""),
    (6, 2, "Einer wandelt", "Psst. Der Mond ist mir etwas schuldig.", "",
        "Den Mond fragen wir morgen|Kassier ruhig", "{n} ist im Bett. Der Mond zahlt später.|{n} ist aufgewacht. Der Mond hat nicht gezahlt.|Der Mond hat gezahlt: {t} Taler", ""),
    (6, 3, "{n} schläft. Und läuft.", "Bitte alle einsteigen. Das Fass fährt gleich los.", "",
        "Aussteigen, Bettruhe|Gute Fahrt", "{n} ist gut angekommen. Endstation Bett.|{n} ist mitten auf der Strecke aufgewacht|Unter dem Fass lagen {t} Taler", ""),
    // Looks for something at night. Ends: found, not.
    (7, 0, "Da geht ein Licht umher", "Ich such meine Zähne. Vorhin hab ich hier noch gelacht.", "",
        "Einer hilft suchen|Geh ins Bett", "Die Zähne sind wieder da. Sie lagen im Bier.|{n} geht zahnlos ins Bett. Gute Nacht heißt jetzt Gufe Nafft.", "{n} hat aufgegeben. Es gibt morgen Brei."),
    (7, 1, "{n} leuchtet unter alles", "Mein Ring ist weg. Wenn das daheim wer merkt, schlaf ich bei den Hühnern.", "",
        "Helft {n}|Die Hühner freuen sich", "Der Ring war am Finger|{n} schläft bei den Hühnern. Rein vorsorglich.", "{n} trägt jetzt einen Ring aus Stroh. Bis Sonntag hält der."),
    (7, 2, "Es ruft einer leise nach Wolf", "Mein Schaf ist fort. Es heißt Wolf. Rufen ist deshalb schwierig.", "",
        "Einer ruft mit|Morgen ist es wieder da", "Das Schaf stand die ganze Zeit dahinter|{n} geht heim und nennt das nächste Schaf Schaf", "Wolf kam von allein. Das halbe Dorf ist wach."),
    (7, 3, "Jemand kriecht im Dunkeln", "Mir ist ein Wort runtergefallen. Es lag mir auf der Zunge.", "",
        "Zu zweit fällt es euch ein|Schlaf drüber", "Das Wort ist wieder da. Es war Dings.|{n} geht ins Bett. Ohne Dings.", "{n} nimmt jetzt ein anderes Wort"),
    (7, 4, "{n} sucht mit der Nase am Boden", "Ich hab was verloren und weiß nicht mehr, was. Aber es war wichtig.", "",
        "Such einer mit|Dann war es nicht wichtig", "Gefunden: den Heimweg|{n} geht heim. Unterwegs wird es {n} einfallen.", "Es war die Geduld. {n} hat sie jetzt endgültig verloren."),
    // Strangers. Ends: stays, something special, goes.
    (10, 0, "Eine Laute am Tor", "Ich spiele für ein Bett. Im letzten Dorf gab es das Bett, damit ich aufhöre.", "",
        "Bleib über Nacht|Gute Reise", "{n} bleibt. Haltet die Hunde fest.||{n} spielt zum Abschied. Alle winken sehr schnell.", "{n} zieht weiter. Die Laute hat noch kurz gemeckert."),
    (10, 1, "Es klimpert am Tor", "Ich kann vierzig Lieder. Dreißig davon sind über meine Füße.", "",
        "Dann die anderen zehn|Schon deine Füße", "{n} bleibt über Nacht. Die Füße auch.||{n} geht. Das gibt Lied einundvierzig.", "{n} hat im Stehen vier Strophen gedichtet und ist gegangen"),
    (10, 2, "Einer mit nur drei Saiten", "Mir fehlt eine Saite. Dafür spiel ich die anderen lauter.", "",
        "Spiel und schlaf hier|Such erst die Saite", "{n} bleibt. Die Schafe schauen besorgt nach.||{n} sucht jetzt woanders nach der Saite", "{n} ist fort. Die Schafe haben noch alle Därme."),
    (11, 0, "Ein Mann mit Zange am Tor", "Zähne, Warzen, Fieber! Zwei von drei heile ich. Meist dieselben zwei.", "",
        "Hier liegt wer mit Fieber|Uns geht es bestens", "{n} bleibt und wetzt schon mal was||{n} geht. Auf einmal kann jeder wieder laufen.", "{n} hat vergeblich gewartet und sich selbst einen Zahn gezogen"),
    (11, 1, "Es riecht nach Salbe", "Wer ist krank? Nicht weglaufen! Ich seh doch, dass du humpelst.", "",
        "Bleib, aber leise|Hier humpelt keiner", "{n} bleibt über Nacht. Alle gehen sehr gerade.||{n} geht. Alle dürfen wieder humpeln.", "{n} hat dem Torpfosten einen Verband gemacht und ist weiter"),
    (12, 0, "Ein Helm mit Bart am Tor", "Zwanzig Jahre Krieg, und keiner hat mir gesagt, worum es ging. Kann ich hier bleiben?", "",
        "Hier geht es um Kohl|Wir haben genug Helme", "Humpel bleibt für immer||{n} marschiert weiter. Links. Links. Links.", "{n} hat zwei Stunden strammgestanden und ist dann umgefallen. In Richtung Nachbardorf."),
    (12, 1, "Der Helm ist wieder da", "Ich noch mal. Ich hab drüben gefragt. Die haben auch gesagt, ich soll euch fragen.", "",
        "Na, dann komm rein|Frag noch eins weiter", "Humpel bleibt. Diesmal wirklich.||{n} fragt noch eins weiter. Das Tal ist rund. Bis bald.", "{n} hat gewartet und den Boden geharkt. Ordnung muss sein."),
    (13, 0, "Ein Pilger mit Loch im Schuh", "Ich war in Rom. Es war zu. Dafür hab ich unterwegs einen komischen Fels gesehen.", "",
        "Erzähl uns vom Fels|Rom ist woanders", "{n} bleibt und lüftet die Füße|Der Fels sah wirklich komisch aus|{n} geht weiter. Vielleicht hat Rom jetzt auf.", "{n} ist weiter. Der Fels bleibt ein Geheimnis zwischen den beiden."),
    (13, 1, "Barfuß steht einer am Tor", "Ich lauf seit zwei Jahren. Meine Schuhe sind schon da.", "",
        "Setz dich, Bruder|Dann beeil dich", "{n} bleibt. Bitte Abstand zu den Füßen.|{n} hat uns einen Fels gezeigt. Mit dem großen Zeh.|{n} läuft den Schuhen nach", "{n} ist fort. Die Fußspuren riechen noch."),
    (14, 0, "Einer schaut sich um", "Ein Bett für die Nacht? Ich heiße ... Moment ... Hans. Wo steht denn das Lager? Nur so.", "",
        "Willkommen, Moment Hans|Der Sack ist mir zu leer", "{n} bleibt über Nacht|Der hatte einen sehr leeren Sack|", "Hans ist weg. Der Löffel vom Tor auch."),
    (14, 1, "Schon wieder ein Hans", "Schönes Dorf. Schläft die Wache fest? Ich frag für einen Freund.", "",
        "Komm rein, du und der Freund|Die Wache ist wach", "Hans bleibt. Der Freund wartet draußen.|Hans geht. Hinter dem Busch geht noch einer.|", "Hans ist weitergegangen. Der Busch auch."),
    // A fire. Ends: long, short.
    (30, 0, "{n} hat ein Feuer an", "Und dann stand der Bär vor mir. Also hinter mir. Er hat gegähnt. Soll ich weitererzählen?", "",
        "Noch ein Scheit!|Ab ins Bett", "Der Bär war am Ende die Tante. Morgen schlafen alle länger.|Feuer aus. Der Bär steht immer noch da.", "Das Feuer ist aus. Der Bär ist an der spannendsten Stelle eingeschlafen."),
    (30, 1, "{n} erzählt ein Märchen", "Es war einmal ein Vogt, der war fleißig. Doch, doch, das ist ein Märchen. Noch ein Scheit?", "",
        "Das will ich hören|Das Märchen ist aus", "Und wenn er nicht gestorben ist, schläft er noch|Alle gehen heim. Der Vogt war schneller.", "Das Märchen ging ohne dich zu Ende. Du kamst nicht gut weg."),
    (30, 2, "Am Feuer räuspert sich einer", "Mein Großvater hat hier mal einen Wolf vertrieben. Mit Singen. Soll ich vorsingen?", "",
        "Sing!|Lieber der Wolf", "{n} hat gesungen. Es kam kein Wolf. Auch kein Reh. Auch kein Schlaf.|Keiner singt. Der Wolf bedankt sich.", "{n} hat leise gesungen. Alle sind gegangen, auch leise."),
    (30, 3, "Es knistert, und {n} flüstert", "Der Mann ohne Kopf! Woran man ihn erkennt? Er grüßt nie. Bleiben wir noch?", "",
        "Leg nach, mir ist kalt|Jetzt kann keiner schlafen", "Alle sind geblieben. Heim traut sich keiner als Erster.|Alle gehen heim. Alle grüßen sehr deutlich.", "Das Feuer ging aus. Einer hat gekreischt. Es war {n}."),
    // Tomorrow first. Ends: wood, food, building.
    // The shopping list. The first two answers are goods. Ends: nothing wanted.
    (29, 0, "{n} schreibt einen Zettel", "Morgen kommt der Markt. Ich schreib auf, was fehlt. Ich kann nur ein Wort, welches nehmen wir?", "",
        "||Die Taler bleiben hier", "{n} hat umsonst schreiben gelernt", "{n} hat den Zettel verloren. Er war auch leer."),
    (29, 1, "{n} steht mit leerem Korb da", "Letztes Mal hab ich alles vergessen und einen Hut gekauft. Was brauchen wir morgen?", "",
        "||Den Hut tragen wir auf", "{n} kauft nichts. Der Hut hält noch.", "{n} nimmt morgen einfach, was glänzt"),
    (29, 2, "Der Bote sattelt schon", "Der Bote reitet gleich los. Was soll morgen auf den Wagen?", "",
        "||Er kann leer fahren", "Der Bote reitet ohne Zettel. Das Pferd ist erleichtert.", "Der Bote ist los. Er hat nur Äh verstanden."),
    (29, 3, "{n} zählt an den Fingern ab", "Der Händler bringt alles, was auf dem Zettel steht. Auf dem Zettel steht mein Name.", "",
        "||Wir haben genug", "Auf dem Zettel steht jetzt nichts. Ordentlich untereinander.", "{n} hat sich den Einkauf gemerkt. Bis zur Haustür."),
    (31, 0, "{n} plant morgen", "Ich kann nicht schlafen, ohne zu wissen, was morgen dran ist. Was denn?", "",
        "Holz machen|Essen holen|Alle bauen", "Morgen zuerst: Holz|Morgen zuerst: Essen|Morgen zuerst: Bauen", "{n} hat nicht geschlafen. Morgen ist einfach morgen."),
    (31, 1, "{n} braucht einen Plan", "Morgen früh steh ich vor denen allen und muss was sagen. Was sag ich?", "",
        "Sag: Axt nehmen|Sag: Körbe nehmen|Sag: Hammer nehmen", "{n} übt den Satz: An die Bäume!|{n} übt den Satz: An die Töpfe!|{n} übt den Satz: An die Balken!", "{n} sagt morgen Guten Morgen. Das geht immer."),
    (31, 2, "Alle haben durcheinandergerufen", "Einer hat Holz gerufen, einer Fisch, einer Mama. Was machen wir zuerst?", "",
        "Holz hat recht|Fisch hat recht|Mama braucht ein Dach", "Der mit dem Holz hat gewonnen. Er muss als Erster raus.|Der mit dem Fisch hat gewonnen. Er wollte nur essen.|Morgen bauen alle. Mama ist stolz.", "Sie haben abgestimmt. Mama hat gewonnen."),
    (31, 3, "{n} zählt morgen durch", "Ich hab achtzehn Hände gezählt und neun Ideen. Eine davon brauch ich.", "",
        "Die mit der Axt|Die mit dem Kochtopf|Die mit dem Gerüst", "Achtzehn Hände gehen morgen in den Wald|Achtzehn Hände füllen morgen den Topf|Achtzehn Hände bauen. Achtzehn Daumen haben Angst.", "{n} hat die Ideen verloren. Hände sind noch alle da."),
    (31, 4, "{n} malt mit dem Stock im Dreck", "Das ist morgen. Das hier bin ich, und das da ist noch leer. Was kommt da hin?", "",
        "Mal einen Baum|Mal einen Fisch|Mal ein Haus", "Der Baum sieht aus wie ein Fisch. Gemeint ist Holz.|Der Fisch sieht aus wie ein Schuh. Gemeint ist Essen.|Das Haus ist schief. Gebaut wird es gerade. Hoffentlich.", "{n} ist selbst über den Plan gelaufen. Jetzt machen wir das."),
    (31, 5, "{n} steht da wie bestellt", "Daheim hieß es, frag den Vogt. Der Vogt sagt, ich soll dich fragen. Mehr Leute kenn ich nicht.", "",
        "Dann frag die Bäume|Dann frag den Magen|Dann frag das Dach", "Die Bäume sagen: na gut|Der Magen hat sofort geantwortet|Das Dach sagt: endlich", "{n} hat keinen gefragt. Morgen wird gestanden."),
    // Where shall the watch stand? Ends: store, road, round.
    (32, 0, "Die Wache fragt, wohin", "Wohin heute Nacht? Letztes Mal haben wir uns gegenseitig bewacht.", "",
        "Ans Lager|An die Straße|Geht die Runde", "Die Wache steht am Lager|Die Wache steht an der Straße|Die Wache geht ihre Runde", "Die Wache bewacht heute den Mond. Er ist noch da."),
    (32, 1, "{n} hat nur eine Laterne", "Meine Laterne reicht für eine Stelle. Welche?", "",
        "Leuchte dem Kohl|Leuchte dem Weg|Trag sie herum", "Der Kohl hat jetzt Licht|Die Straße hat jetzt Licht. Und einen, der gähnt.|Die Laterne geht spazieren. {n} hinterher.", "{n} leuchtet sich selbst. Da weiß man wenigstens, wer da ist."),
    (32, 2, "{n} salutiert mit dem falschen Arm", "Wo sollen wir stehen? Im Bett war kein Vorschlag, ich frag nur.", "",
        "Vor die Vorräte|Wo die Räuber kommen|Überall ein bisschen", "Am Lager steht jetzt einer. Er lehnt, aber er lehnt streng.|Am Weg steht einer und übt grimmig|Die Wache ist jetzt überall ein bisschen müde", "Die Wache steht. Wo, hat sie nicht gesagt."),
    // Sings. Ends: home, sung out, wet.
    (33, 0, "{n} singt", "Oooh, die Gerda, die hat Waaaden ... Kennst du das? Es hat neun Strophen!", "",
        "Bringt {n} heim|Noch eine Strophe!|Kaltes Wasser drauf", "{n} ist zu Hause. Es war das dritte Haus.|{n} hat fertig gesungen. Drei Häuser sind wach.|{n} ist nüchtern. Und nass.", "Strophe neun ging über den Vogt. Schade, verpasst."),
    (33, 1, "Das war mal ein Lied", "Ich bin gar nicht laut. Die Nacht ist so leise. Laaaa!", "",
        "Führt {n} ab, sanft|Lauter!|Kalt abduschen", "{n} schläft. Sogar die Tür hat geseufzt.|{n} war lauter. Sogar der Mond ist ein Stück gerückt.|{n} singt nicht mehr. {n} gurgelt.", "{n} ist mitten im Laaaa eingeschlafen. Im Stehen."),
    (33, 2, "{n} hat Durst gehabt", "Das nächste Lied ist für die da am Fenster. Mit dem Schuh in der Hand.", "",
        "Heim, bevor er fliegt|Sing für den Schuh|Eimer statt Schuh", "{n} ist daheim. Der Schuh bleibt am Fuß.|Der Schuh ist geflogen. Und getroffen hat er auch.|Erst der Eimer, dann der Schuh. Volles Programm.", "{n} hat jetzt drei linke Schuhe und geht heim"),
    (33, 3, "Jemand umarmt den Brunnen", "Das ist Berta. Berta hört mir zu. Berta ist tief.", "",
        "Trennt die beiden|Lasst sie reden|Berta schüttet aus", "{n} ist im Bett und fragt nach Berta|{n} hat Berta alles erzählt. Sie hat geplätschert.|Berta war kalt zu {n}", "{n} hat sich von Berta verabschiedet. Zweimal. Es hallte."),
    // Something in the store. Ends: found out, nothing, eaten.
    (34, 0, "Im Lager raschelt es", "Pst! Hörst du das? Im Lager kaut was. Und ich bin es nicht.", "",
        "Einer sieht nach|Das ist der Wind", "Der Fuchs! Er war schneller, das Essen ist noch da.|Es hat aufgehört zu kauen|Der Wind hat Zähne. −{t} Essen", "{n} hat sich die Ohren zugehalten. Seitdem raschelt es nicht mehr."),
    (34, 1, "Da knuspert was", "Entweder haben wir Mäuse mit Stiefeln, oder da ist einer.", "",
        "Seht nach den Stiefeln|Mäuse frieren auch", "Ein Igel. Er wollte auch nur schlafen.|Die Stiefel sind leise wieder gegangen|Die Stiefel hatten Hunger. −{t} Essen", "{n} hat Schuhe vor das Lager gestellt. Zur Auswahl."),
    (34, 2, "{n} hört Gespenster", "Da war was am Lager. Es hat geraschelt und dann so getan, als wär nichts.", "",
        "Tu so, als sähst du nach|Tu, als wär nichts", "Der Wind. Er hat sich nicht entschuldigt.|Alle tun, als wär nichts. Es war auch nichts.|Es tut weiter, als wär nichts. −{t} Essen", "{n} und das Rascheln gehen sich aus dem Weg"),
    (34, 3, "Es rülpst im Lager", "Im Lager hat was gerülpst. Ich hab Gesundheit gesagt. Es hat sich bedankt.", "",
        "Geht nachsehen, höflich|Dann ist es ja satt", "Der Fuchs. Er hat noch schnell den Mund abgewischt.|Es schläft jetzt. Es hatte gute Manieren.|Satt war es vorher nicht. −{t} Essen", "Es hat noch mal gerülpst und ist gegangen"),
    (34, 4, "Der Kohl bewegt sich", "Ein Kohl ist mir entgegengerollt. Bergauf.", "",
        "Hinterher!|Lass ihn, er hat ein Ziel", "Hinter dem Kohl war ein Igel. Er wollte umziehen.|Der Kohl ist oben angekommen|Der Kohl kam nicht zurück. −{t} Essen", "Der Kohl liegt morgens vor {n}s Tür. Keiner sagt was."),
    // Up before the birds. Ends: lies down again.
    (35, 0, "{n} ist schon wach", "Ich lieg seit zwei Stunden wach und denk an Arbeit. Kann ich anfangen?", "",
        "Fang an|Leg dich hin|Weck die anderen", "{n} liegt wieder und denkt weiter", "{n} hat im Bett weitergearbeitet. Das Kissen ist durch."),
    (35, 1, "Vor den Vögeln ist {n} auf", "Der Mond ist hell, der Rücken geht grad. Das gibt es nur einmal im Jahr. Darf ich?", "",
        "Nutz den Rücken|Schon den Rücken|Alle Rücken raus!", "{n} liegt. Der Rücken ist beleidigt.", "Der Rücken von {n} ist wieder krumm. Bis nächstes Jahr."),
    (35, 2, "{n} steht fertig angezogen da", "Wenn ich jetzt anfang, bin ich mittags fertig. Und abends tot. Soll ich?", "",
        "Bis mittags dann|Bleib lieber am Leben|Nimm alle mit", "{n} schläft. In Schuhen.", "{n} hat so lang gefragt, jetzt ist es eh fast hell"),
    (35, 3, "Bei {n} rumort es", "Ich hab geträumt, ich arbeite. Jetzt bin ich wach, und nichts ist fertig!", "",
        "Dann mach es fertig|Träum es zu Ende|Hol die aus dem Traum", "{n} träumt weiter und kommt gut voran", "{n} hat sich wieder hingelegt. Es fehlten nur noch zwei Nägel."),
    // The cock. Ends: soup, stays, steward.
    (36, 0, "Streit um einen Hahn", "Der Hahn von {a} kräht seit drei. Einer von uns muss gehen. Der Hahn oder ich!", "Der Hahn meint es nicht so. Er meint es anders.",
        "In den Topf|Der Hahn bleibt|Der Vogt nimmt ihn", "Der Hahn ist jetzt Suppe|Der Hahn bleibt. {n} kauft Wachs.|Der Hahn wohnt jetzt beim Vogt", "{n} und {a} schreien jetzt um die Wette. Der Hahn hört zu."),
];

/// The many that come only once, in the order of klein.rs.
#[rustfmt::skip]
pub const KLEINE: &[(&str, &str, &str, &str, &str, &str)] = &[
    // 0 The cock and the steward.
    ("Der Hahn trägt eine Mütze", "Der Hahn wohnt jetzt beim Vogt. Er trägt seine Mütze. Und das Ei hier lag drin. Seit wann legt ein Hahn?", "",
        "Hol die Mütze|Frag nicht, iss es", "Die Mütze ist zurück beim Vogt. Mit Ei.|{n} hat das Ei gegessen. Der Hahn weiß von nichts.", "{n} hat das Ei zurückgelegt. Der Vogt soll es selbst erklären."),
    // 1 The cock was soup.
    ("Alle haben verschlafen", "Seit mein Hahn Suppe ist, steht keiner mehr auf. Ich auch nicht. Heut früh war es Mittag.", "",
        "Kauf einen neuen Hahn|Dann krähst du", "Der neue Hahn ist da. Er hat schon mal geübt.|{n} kräht jetzt. Um halb vier.", "Alle schlafen weiter. {n} hat Bescheid gesagt, sehr leise."),
    // 2 The cock that stayed.
    ("{n} redet sehr laut", "WAS? Ich hör nichts! Ich hab Käse in den Ohren! Wegen dem Hahn!", "Es war mein Käse.",
        "Holt den Käse raus|SCHREIT ZURÜCK", "{n} hört wieder. Der Käse schmeckt nach nichts.|Man versteht jetzt jedes Wort. Im ganzen Tal.", "WAS HAT {n} GESAGT? Ach so. Nichts."),
    // 3 The fence.
    ("{n} misst mit dem Schuh", "Der Zaun stand gestern noch einen Schuh weiter drüben. Ich hab nachgemessen. Mit dem Schuh.", "Der Zaun steht. Der Schuh ist gewachsen.",
        "Zaun zurück!|Baut einen zweiten", "Der Zaun sitzt wieder. Der Schuh auch.|Zwischen den Zäunen wohnt jetzt ein Huhn. Es zahlt keinem.", "Der Zaun ist über Nacht noch einen Schuh gewandert. {n} trägt jetzt größere."),
    // 4 The ladder.
    ("{n} will eine Leiter wieder", "{a} hat meine Leiter. Seit dem Winter. Sagt mir aber nicht, welchem.", "Die gehört längst zur Familie.",
        "{a} gibt sie zurück|Kauf dir eine neue", "Die Leiter ist wieder da. {a} hat zum Abschied gewunken.|{n} hat eine neue Leiter. {a} hat sie schon gesehen.", "{n} wollte durchs Dachfenster rein und sie holen. Dafür braucht man eine Leiter."),
    // 5 One shoe.
    ("Ein Schuh lag am Brunnen", "Ich hab einen linken Schuh gefunden. Er passt genau! Jetzt fehlt nur der, der rechts hat.", "",
        "Such den rechten|Hüpf doch", "{n} hat den rechten gefunden. An der eigenen Ferse.|{n} hüpft. Wer vorbeikommt, hüpft mit.", "{n} hat den Schuh wieder hingelegt. Nur eben kürzer getragen als gedacht."),
    // 6 The pig.
    ("{n}s Schwein ist gegangen", "Mein Schwein geht. Es läuft nicht weg. Es geht. Mit Blick zurück.", "",
        "Holt es heim!|Es hat sich entschieden", "Das Schwein ist zurück. Es redet nicht mit {n}.|{n} hat gewunken. Das Schwein ist jetzt ein Waldschwein.", "Das Schwein war am Abend zurück und hat getan, als wär {n} weg gewesen"),
    // 7 The pig visits.
    ("Das Schwein ist auf Besuch", "Mein Schwein ist da. Es hat jemanden mitgebracht. Sie wollen nur kurz schauen.", "",
        "Deck ihnen den Tisch|Grüß es schön", "Beide haben aufgegessen. Das Schwein hat das Besteck bemängelt.|Sie sind wieder im Wald. Sie kommen zu Ostern.", "Sie haben auf {n} gewartet, dann sind sie gegangen. Arm in Arm."),
    // 8 The mouse.
    ("In der Backstube fehlt eine Maus", "Im Teig war heut früh eine Maus. Jetzt ist der Teig ein Brot. Und die Maus?", "",
        "Schau ins Brot|Sag es keinem", "Sie saß im Brot und kaute. Jetzt ist sie satt und weg.|{n} hat es keinem gesagt. {n} hat es gerufen.", "{n} isst heute Suppe. Ohne Brot. Ohne Grund."),
    // 9 The beard.
    ("{n} soll sich waschen", "{a} sagt, mein Bart riecht nach Eintopf. Natürlich! Da ist ja welcher drin!", "Er ist von Sonntag. Ich hab ihn erkannt.",
        "Wasch den Bart|Iss den Bart leer", "Der Bart ist sauber. Er riecht jetzt nach Brunnen.|Der Bart ist leer. {n} ist satt bis Mittwoch.", "{n} wartet auf den Winter. Dann hält sich der Eintopf."),
    // 10 The weather frog.
    ("{n} hat einen Frosch gefragt", "Der Frosch hier kann Wetter. Ich hab gefragt, ob es regnet. Er hat quak gesagt. Also ja.", "",
        "Häng das Wetter aus|Frag einen zweiten", "Der Frosch sagt jetzt jedem das Wetter. Es heißt immer quak.|Der zweite sagt auch quak. Jetzt ist es sicher.", "Der Frosch ist baden gegangen. {n} wertet das als Regen."),
    // 11 The wish.
    ("{n} hängt im Brunnen, halb", "Ich hab einen Taler reingeworfen und mir was gewünscht. Den Taler zurück. Es klappt nicht!", "",
        "Hier, noch einer|Fischt ihn raus", "Der zweite Taler liegt jetzt neben dem ersten|Der Taler bleibt unten. Oben ist jetzt ein Frosch. {n} ist glücklich.", "{n} hat sich etwas anderes gewünscht. Es war Pudding. Es klappt auch nicht."),
    // 12 The carved steward.
    ("{n} vermisst den Vogt", "Ich hab den Vogt geschnitzt. Aus Eiche. Drei Wochen lang. {a} hat ihn verheizt!", "Er hat gut gebrannt. Er war ja trocken.",
        "Schnitz ihn noch mal|Schnitz lieber {a}", "Der neue Vogt ist fertig. Die Nase ist ein Ast geblieben.|{n} hat {a} geschnitzt. {a} hält sich ab jetzt vom Ofen fern.", "{n} schnitzt jetzt aus Stein. Es dauert."),
    // 13 The egg.
    ("Es geht um ein Ei", "{a} schuldet mir ein Ei. Seit Ostern. Inzwischen wär es ein Huhn. Mit eigenen Eiern!", "Ich hab es gegessen. Als Ei.",
        "{n} kriegt ein Huhn|Ein Ei ist ein Ei", "{n} hat ein Huhn. Es schuldet {n} jetzt ein Ei.|{n} hat das Ei bekommen. Es war hart.", "{a} schuldet es weiter. Nächstes Jahr sind es zwei Hühner."),
    // 14 The tooth.
    ("{n} ist an die Tür gebunden", "Der Pfahn mupf rauf. Haf einer mal die Tür zu?", "Ich mach schon. Eins, zwei, ach, die Tür klemmt.",
        "Tür zu!|Sing dem Zahn was vor", "Der Zahn ist raus. Er wohnt jetzt an der Klinke.|{n} singt. {a} hat jetzt auch Schmerzen.", "{n} hat sich losgebunden. Jetzt hat die Tür den Zahn."),
    // 15 Granny.
    ("{n} zeigt auf den Mond", "Oma sagt, bei Vollmond kommen die Warzen. Sie hat aber gar keinen Spiegel.", "Pst. Sag ihr nichts.",
        "Behalt es für dich|Schenk ihr einen Spiegel", "{n} sagt nichts. {n} zeigt nur.|Drinnen lacht jetzt wer. Oma hat den Spiegel gefunden.", "Oma hat alles gehört. Oma hört alles."),
    // 16 The hat.
    ("{n}s Hut ist unterwegs", "Mein Hut ist weggeflogen! Er war neu. Also neu von meinem Vater.", "Er sitzt jetzt im Baum. Er sieht dort besser aus.",
        "Lauf ihm nach|Ein Hut will frei sein", "{n} hat den Hut. Der Baum hat ihn ausgeleiert.|Der Hut ist frei. {n} trägt jetzt einen Topf.", "Der Wind hat den Hut. {n} grüßt jetzt mit der flachen Hand."),
    // 17 The cabbage.
    ("{n} stellt einen Kohl vor", "Das ist der größte Kohl von allen. Er heißt Vogt. Er ist innen hohl.", "",
        "Zeig ihn allen|Ernten", "Alle haben den Kohl bestaunt. Der Vogt auch. Er weiß es nicht.|Vogt ist im Lager. Der Kohl.", "Der Vogt steht noch im Beet. Er wird nur nicht jünger."),
    // 18 The snails.
    ("Am Brunnen läuft ein Rennen", "Wir lassen Schnecken laufen. Meine heißt Blitz. Sie macht sich seit gestern warm.", "Meine heißt Morgen. Morgen gewinnt.",
        "Auf Blitz|Auf Morgen|Zurück an die Arbeit", "Blitz gewinnt! Um ein Horn. +2 Taler|Blitz ist umgedreht. Er hatte was vergessen.|Morgen gewinnt. Heute! +2 Taler|Morgen kommt nicht heute. Einsatz weg.|{n} und {a} arbeiten. Die Schnecken auch.", "Das Rennen fällt aus. Die Schnecken haben es nicht gemerkt."),
    // 19 The hole in the bucket.
    ("Bei {n} ist der Eimer leer", "Der Eimer hat ein Loch. Zum Flicken brauch ich Stroh. Zum Strohschneiden ein Messer. Zum Wetzen Wasser. Merkst du was?", "Ich sag seit Jahren: Kauf einen Topf.",
        "Kauf einen Eimer|Halt den Daumen rein", "Der neue Eimer ist dicht. {n} vermisst das Tropfen.|Der Daumen hält dicht. {n} kommt nur nicht mehr weg.", "{n} trägt das Wasser jetzt schneller"),
    // 20 The song.
    ("{n} hält sich die Ohren zu", "{a} singt den ganzen Tag dasselbe Lied. Es hat nur ein Wort. Das Wort ist Schnittlauch.", "Schniiiittlauch. Kennst du es?",
        "Sing doch mit|Ein neues Wort, bitte", "Beide singen. Zweistimmig. Schnittlauch.|Das neue Wort ist Schnittlauchs", "{n} hat heimlich mitgesummt. {a} hat es gemerkt."),
    // 21 The apples.
    ("Zwei Leute, drei Äpfel", "Wir sind zu zweit und haben drei Äpfel. Das geht nicht auf. Einer von uns muss wer anderes sein.", "Ich könnte zwei sein. Ich hab heut nichts vor.",
        "Den dritten kriegt der Vogt|Wer schneller ist", "Der Vogt hat den Apfel. Er sagt, es war sehr schwierig.|{n} hat ihn. {a} hat noch den Stiel.", "Sie haben so lang gerechnet, dass es jetzt Mus ist"),
    // 22 The bees.
    ("{n} steht sehr still", "Rühr dich nicht. Auf {a}s Kopf wohnt jetzt ein Volk. Mit Königin.", "Es summt. Ich glaub, ich denke.",
        "Kopf unter Wasser!|Stillhalten", "Das Volk ist ausgezogen. {a} war sehr schnell am Brunnen.|Die Bienen sind gegangen. {a} vermisst das Denken.", "{a} grüßt jetzt nur noch mit den Augen. Das Volk ist dafür."),
    // 23 The puddle.
    ("Vor {n}s Tür ist ein See", "In der Pfütze ist mein Schemel verschwunden. Und heut früh hat er geblubbert.", "",
        "Grabt ihn aus|Warte auf Ebbe", "Der Schemel ist da. Und ein zweiter. {n} hatte nur einen.|{n} wartet auf Ebbe. Die Flut lässt sich Zeit.", "{n} geht jetzt hinten raus. Da ist nur ein Fenster."),
    // 24 The snowman.
    ("Der Schneemann schaut so streng", "Er sieht aus wie der Vogt! Der Bauch ist fertig. Für den Kopf ist kein Schnee mehr da.", "Dem Vogt reicht das.",
        "Mach ihm einen Kopf|So ist er besser", "Der Schneemann hat einen Kopf. Er ist größer als der vom Vogt.|Der Schneemann bleibt ohne Kopf. Er grüßt freundlicher.", "Der Vogt hat ihm guten Morgen gesagt. Ziemlich lang."),
    // 25 The snowball.
    ("Es kam durch den Kamin", "{a} hat einen Schneeball durch unseren Kamin geworfen. In die Suppe. Aus dreißig Schritt!", "Vierzig. Es waren vierzig.",
        "Wirf zurück|Vertragt euch", "Es steht zwei zu zwei. Die Suppe hat verloren.|Sie haben sich vertragen. {a} zeigt {n}, wie es geht.", "{n} hat jetzt einen Deckel auf dem Kamin. Und Husten."),
    // 26 The pot is spent.
    ("{n} ist wieder arm", "Weißt du noch, der Topf mit den Münzen? Den durfte ich behalten. Er ist leer. Ich hab einen Hut gekauft. Für den Topf.", "",
        "Hier, für die Feder|Tanz mit dem Hut", "Der Hut hat jetzt eine Feder. Der Topf ist gerührt.|{n} tanzt mit einem Topf. Der Topf führt.", "Der Hut steht dem Topf besser als {n}. Keiner sagt es laut."),
    // 27 The lid.
    ("{n} hat den Deckel noch", "Der Topf mit den Münzen ging ja an die Burg. Und wer hat den Deckel? Ich. Er passt auf nichts. Seit Tagen nicht!", "",
        "Behalt ihn als Schild|Wein ruhig", "{n} hat jetzt einen Schild. Er riecht nach Geld.|{n} hat in den Deckel geweint. Er fasst erstaunlich viel.", "{n} sucht jetzt einen Topf zum Deckel. Heiraten soll er auch können."),
    // 28 Half and half.
    ("{n} hat halbe Sorgen", "Halbe-halbe, hast du bei dem Münztopf gesagt. {a} sagt, von meiner Hälfte gehört wieder eine Hälfte {a}. Wo hört das auf?", "Bei mir.",
        "Grab nach einem zweiten|Gib {a} die Hälfte", "Kein zweiter Topf. Aber ein sehr schönes Loch.|{a} hat die Hälfte. {n} hat die Hälfte vom Rest vom Geld vom Topf.", "Sie haben so lang geteilt, bis nichts mehr da war"),
    // 29 The captain.
    ("Humpel hat alles vermessen", "Melde: Der Brunnen ist rund, das Dorf ist schief, und der Feind ist nicht gekommen. Ich vermiss ihn ein bisschen.", "",
        "Bewach den Brunnen|Schreib dem Feind", "Der Brunnen wird bewacht. Er hat sich ergeben.|Humpel hat dem Feind einen Brief in den Wald gelegt. Mit Gruß.", "Humpel hat sich selbst befördert. Jetzt humpelt ein General."),
    // 30 Lost on purpose.
    ("{n} will sich verlaufen", "Ich verlauf mich heut noch mal. Da wachsen Himbeeren. Ihr könnt ja wieder alle rufen!", "Wir haben vier Stunden gerufen!",
        "Eine Stunde, dann heim|Heute verläuft sich keiner", "{n} ist zurück. Satt bis zu den Ohren.|{n} verläuft sich im Beet. Zweimal um den Kohl.", "{n} ist weg und wieder da. Diesmal hat es keiner gemerkt. {n} ist empört."),
    // 31 Talks asleep.
    ("Seit der Hochzeit wird geredet", "Wir sind jetzt verheiratet. {a} redet im Schlaf. Mit dem Schaf da. Und ich glaub, ich komm nicht gut weg.", "Mit dem Schaf? Hat es was gesagt?",
        "Frag das Schaf|Antworte als Schaf", "Das Schaf sagt nichts. Es hat aber geschaut.|{n} hat geblökt. {a} hat sofort Ja gesagt.", "{n} schläft jetzt mit einem Ohr. Das andere will es nicht wissen."),
    // 32 The ribbon.
    ("Der Sieger trägt ein Band", "Das Siegerband von der Wette ist mein Schnürsenkel! Seit Tagen verlier ich den Schuh, und alle klatschen.", "Verdient ist verdient.",
        "Hol ihn dir|Kauf zwei neue", "{n} hat den Senkel. {a} hat jetzt nur noch recht.|Neue Senkel! {n} hat gewonnen. An Halt.", "{n} hat den Schuh angenagelt. Von innen."),
    // 33 Since the bucket.
    ("{n} schläft nur noch mit Hut", "Seit dem Eimer schlaf ich mit Hut. Und mit einem Auge. Das andere ist müde. Bei wem beschwer ich mich?", "",
        "Beim Eimer|Beim Vogt, der war es", "{n} hat dem Eimer die Meinung gesagt. Er stand dabei leer.|{n} glaubt es sofort. Der Eimer ist erleichtert.", "{n} lässt den Eimer nicht mehr aus dem Auge. Aus dem einen."),
    // 34 The tree groans.
    ("Ein Baum hat gestöhnt", "Der Baum hat gestöhnt. Ich hab noch gar nicht angefangen!", "",
        "Verbeug dich und hack|Red mit ihm", "Das Stöhnen kam vom Rücken von {n}|{n} hat geredet. Der Baum hat eine schwere Kindheit gehabt.", "{n} hackt jetzt nur noch Bäume, die nichts sagen"),
    // 35 The fish.
    ("Ein Fisch hat gezwinkert", "Der Große hat mir zugezwinkert. Fische haben gar keine Lider! Was mach ich jetzt?", "",
        "Fang ihn!|Zwinker zurück", "{n} hat ihn. Drinnen saßen noch zwei. +3 Fisch|Weg ist er. Er hat vorher gegrüßt.|{n} zwinkert. Der See zwinkert jetzt auch.", "{n} hat den ganzen Tag weggeschaut. Aus Anstand."),
    // 36 The plank.
    ("Das Brett wird immer kürzer", "Dreimal hab ich es abgesägt, und es ist immer noch zu kurz!", "",
        "Säg am anderen Ende|Verkauf es als Löffel", "Jetzt ist es auf beiden Seiten zu kurz|Der Löffel ist für den Vogt. Er passt durch keine Tür.", "{n} hat das Brett in den Ofen gelegt. Dafür war es lang genug."),
    // 37 The scarecrow.
    ("Die Krähen kommen gern", "Die Krähen füttern meine Vogelscheuche. Sie sagen, sie ist so dünn.", "Mir haben sie noch nie was gebracht.",
        "Stell dich daneben|Mach ihr ein böses Gesicht", "{n} hat zwei Körner bekommen. Man merkt den Unterschied nicht.|Sie schaut jetzt wie {a} am Montag. Alle Krähen sind weg.", "Die Vogelscheuche ist dicker als {n}"),
    // 38 The stone.
    ("Ein Stein hat ein Gesicht", "Der Stein hier sieht aus wie meine Schwiegermutter. Ich trau mich nicht zuzuschlagen. Doch. Nein. Doch.", "",
        "Dreh ihn um|Stell ihn vor die Tür", "Auf der anderen Seite ist der Schwiegervater|Der Stein steht vor der Tür von {n}. Es war noch kein Einbrecher da.", "{n} hat Guten Tag gesagt und woanders gehauen"),
    // 39 The barber.
    ("{a} hat einen Topf auf", "Ich schneid {a} die Haare. Topf auf, alles ab, was rausschaut. Nur der Topf geht nicht mehr runter.", "Warum ist es hier drin so dunkel?",
        "Zieh am Topf!|Steht {a} doch", "Plopp. {a} sieht wieder was. Gefragt war es nicht.|{a} trägt jetzt Topf. Bei Regen klingt es schön.", "{a} hört jetzt alles zweimal"),
    // 40 The ghost.
    ("An der Burg macht es huuu", "An der Burg hat es huuu gemacht. Ich hab gesagt, das ist der Wind. Da hat der Wind Autsch gesagt.", "",
        "Einer klopft mal an|Sag huuu zurück", "Es war der Vogt. Er hat im Dunkeln die Truhe gefunden. Mit dem Zeh.|Der Wind hat gelacht. {n} ist jetzt sehr schnell daheim.", "Es hat noch mal Autsch gesagt. Und dann ein Wort, das der Wind nicht kennt."),
    // 41 The moon in the well.
    ("Der Mond ist in den Brunnen gefallen", "Der Mond ist in den Brunnen gefallen! Einer muss ihn rausholen, sonst ist morgen kein Vollmond!", "",
        "Schöpf ihn raus|Lass ihn baden", "{n} hat so lang geschöpft, bis er wieder oben hing. Heldentat.|Der Mond badet. {n} hat höflich weggeschaut.", "Eine Wolke hat ihn geholt. {n} hat sich bedankt."),
    // 42 The wrong window.
    ("Einer singt am Lager", "Unter diesem Fenster sing ich seit drei Wochen. Sie sagt nie was. Sie ist so scheu.", "",
        "Sing, aber tiefer|Das ist das Lager", "Der Kohl war sehr ergriffen|{n} singt jetzt vor einem Haus. Es wohnt der Falsche drin.", "{n} hat dem Kohl einen Antrag gemacht. Er überlegt."),
    // 43 Under the bed.
    ("Unter {n}s Bett atmet einer", "Unter meinem Bett atmet einer. Er heißt Bruno. Er zahlt keine Miete.", "Unter dem Bett liegt nur der Hund. Hoffe ich.",
        "Seht unters Bett|Er soll Miete zahlen", "Es war der Hund. Bruno ist sein Künstlername.|Bruno hat gezahlt. Mit einem Knochen.", "Bruno durfte bleiben. Er nimmt die Seite an der Wand."),
    // 44 The missing star.
    ("{n} zählt den Himmel", "Einer fehlt. Gestern waren es noch viele, heute sind es nur noch sehr viele.", "",
        "Zähl noch mal|Weck den Vogt", "Der Stern ist wieder da. Er war hinter dem Schornstein.|Der Vogt hat gesagt, er hat ihn nicht. Er hat trotzdem nachgesehen.", "{n} ist bei sehr viele eingeschlafen"),
    // 45 The stomach.
    ("Bei {n} knurrt es", "Mein Magen hat mich geweckt. Er sagt, es wär noch Fisch da. Woher weiß er das?", "",
        "Dann gib ihm Fisch|Er soll warten", "Der Magen schläft. {n} auch, mit Gräte.|Der Magen wartet. Man hört ihn bis zum Brunnen.", "Der Magen hat den Gürtel gefressen. Fast."),
    // 46 The washing.
    ("{n} wäscht im Dunkeln", "Nachts seh ich die Flecken nicht. Also gehen sie raus. Oder?", "",
        "Klar, alles sauber|Zeig das bei Tag", "Das Hemd ist sauber. Es ist nur nicht das von {n}.|{n} wäscht bei Tag weiter. Die Flecken schlafen drin.", "{n} wäscht noch. Die Flecken halten zusammen."),
    // 47 The fox.
    ("Der Fuchs tut unschuldig", "Da sitzt der Fuchs. Als ich kam, hat er getan, als würd er lesen.", "",
        "Verjag ihn|Frag, was er liest", "Der Fuchs ist weg. Er hat seine Seite geknickt.|Er liest was über Hühner, sagt {n}", "Der Fuchs ist mit der Seite durch. Er will wissen, wie es ausgeht."),
    // 48 The snoring.
    ("{n} hält es drinnen nicht aus", "Drinnen schnarchen alle. Im Takt! Nur einer ist immer zu spät. Das halt ich nicht aus.", "Chrrr ... chrrr ... und.",
        "Weck den Letzten|Mach Musik dazu", "{a} schnarcht jetzt gar nicht mehr. {a} redet.|{n} flötet dazu. Es klingt fast gewollt.", "{n} schläft jetzt mit. Zu spät ist er trotzdem noch."),
    // 49 The letter.
    ("{n} hat Post", "Ich hab einen Liebesbrief gefunden. Da ist nur ein Huhn draufgemalt. Aber wie es schaut!", "Das ist gar kein Huhn. Das bin ich.",
        "Bring ihn zurück|Mal eins zurück", "{a} ist rot bis zum Hals. Das Huhn hat gewirkt.|{n} hat einen Hahn gemalt. {a} hat ihn übers Bett gehängt.", "{n} hat das Huhn unter das Kissen gelegt. Es passt auf."),
    // 50 The dream of fire.
    ("{n} schnuppert an allen Türen", "Ich hab geträumt, es brennt. Jetzt riech ich überall dran. Drei Häuser hab ich noch.", "",
        "Riech zu Ende|Dein Hemd qualmt nicht", "Nichts brennt. In einem Haus gibt es morgen Zwiebeln.|{n} geht heim und stellt den Eimer neben das Bett. Und tritt rein.", "{n} ist an der letzten Tür eingeschlafen. Mit der Nase."),
    // 51 The spoon.
    ("{n} kommt nicht mehr hoch", "Ich hab mich nach dem Löffel gebückt. Vorhin. Es war noch hell.", "",
        "Zieht {n} hoch!|Dann iss da unten", "{n} steht wieder. Der Löffel liegt noch da.|{n} isst da unten. Die Katze schaut beim Kauen zu.", "{n} ist irgendwann von allein wieder aufgegangen"),
    // 52 The glow-worm.
    ("{n} hat ein Licht im Glas", "Ich hab ein Glühwürmchen. Es heißt Kerze. Es blinkt immer, wenn ich lüge.", "",
        "Lass es fliegen|Frag damit den Vogt", "Kerze ist frei. {n} darf wieder lügen.|{n} hat den Vogt gefragt, ob er arbeitet. Es war taghell.", "Kerze ist aus. {n} hat zu lang nichts gesagt."),
    // 53 The lake burps.
    ("Der See hat gerülpst", "Im Wasser hat was gerülpst. Etwas Großes. Es hat sich nicht entschuldigt.", "",
        "Rülps zurück|Sag Gesundheit", "{n} hat gewonnen. Der See ist ganz glatt.|Der See hat Danke geblubbert", "Der See schweigt. {n} hat ihn trotzdem gerochen."),
    // 54 The dream about the steward.
    ("{n} lacht schon vor dem Frühstück", "Ich hab geträumt, der Vogt war ein Pferd. Er hat gezogen! Den ganzen Tag! Ohne Pause!", "",
        "Erzähl es allen|Sag es ihm nicht", "Alle wissen es. {n} hat ihm einen Apfel hingelegt.|{n} sagt nichts. Aber {n} wiehert, wenn er kommt.", "{n} hat es dem Vogt selbst erzählt. Er fragt, ob er wenigstens schnell war."),
    // 55 The sock.
    ("Es fehlt ein linker Socken", "Mein linker Socken ist weg. {a} hat heut zwei an. Zwei! Das fällt doch auf!", "Mir war an beiden Füßen kalt.",
        "Tanz den Fuß warm|Socken her!", "{n} tanzt auf einem Fuß. {a} klatscht. Mit Socken.|{n} hat zwei Socken. Beide sind rechts.", "{n} hat sich den Fuß angemalt. Von weitem geht es."),
    // 56 The hen.
    ("Ein Huhn grüßt nicht mehr", "Die eine da schaut mich nicht an. Seit gestern. Gestern gab es Ei.", "",
        "Entschuldige dich|Ei ist Ei", "Sie hat genickt. Vielleicht auch gepickt.|Jetzt haben sich auch die anderen umgedreht", "Sie schaut weiter weg. {n} schaut jetzt auch weg."),
    // 57 Both woke the cock.
    ("Zwei haben den Hahn geweckt", "Ich war heut vor dem Hahn wach. {a} auch. Wir haben ihn beide geweckt. Jetzt redet er mit keinem.", "Ich war zuerst da. Ich hab nur leiser gestanden.",
        "Zurück auf Anfang|Trinkt was drauf", "Beide sind noch mal ins Bett und wieder raus. {a} hat geschummelt.|{n} und {a} frühstücken flüssig", "Der Hahn schläft morgen aus. Er hat sich das verdient."),
    // 58 The hungry ghost.
    ("Am Lager spukt es", "Da ist ein Geist im Lager. Er hat Hunger und klingt wie mein Schwager.", "",
        "Ruf den Geist beim Namen|Wasser gegen Geister!", "Der Geist hat Ja gesagt. Es war der Schwager.|Getroffen. Aber es war {n}.", "Der Geist ist satt heimgegangen. Er wohnt zwei Häuser weiter."),
    // 59 The stool.
    ("{n} hat etwas gebaut", "Der Schemel ist fertig! Er hat fünf Beine. Eins ist Ersatz.", "Ich setz mich erst, wenn {n} gesessen hat.",
        "Bau noch einen|Schenk ihn {a}", "Der zweite hat vier. Er wackelt. {n} hat es ja gewusst.|{a} hat den Schemel. Er steht. {a} auch noch.", "{n} hat Probe gesessen. Das Ersatzbein ist jetzt im Dienst."),
    // 60 Who greets first.
    ("Zwei grüßen sich nicht", "{a} hat mich nicht gegrüßt. Also hab ich nicht zurückgegrüßt. Das geht seit Dienstag.", "Ich hab genickt. Innerlich.",
        "Beide auf drei!|Lauter grüßen", "Eins, zwei, drei. {a} hat bei zwei gegrüßt. {n} hat gewonnen.|Sie grüßen jetzt so laut, dass alle antworten", "Sie grüßen jetzt beide den Brunnen. Der richtet es aus."),
    // 61 The cat.
    ("Eine Katze, zwei Näpfe", "Die Katze wohnt bei mir. Sie heißt Mieze. {a} sagt, sie wohnt drüben und heißt Gertrud.", "Gertrud mag keinen Fisch. Bei mir jedenfalls nicht.",
        "Ruft beide, sie wählt|Jeder eine Hälfte vom Tag", "Die Katze ist zum Vogt gegangen. Da heißt sie Herr Vogt.|Bis Mittag Mieze, danach Gertrud. Abends weiß sie von nichts.", "Die Katze war bei beiden satt und schläft jetzt bei einem dritten"),
    // 62 The town has grown round the house.
    ("{n} findet nicht heim", "Mein Haus ist weg! Gestern stand es noch am Rand.", "Es steht noch da. Der Rand ist umgezogen.",
        "Zeig {n} den Weg|Häng ein Brett ans Haus", "{n} ist daheim. Es waren vierzig Schritte.|Auf dem Brett steht „Hier“. Jetzt wollen alle da wohnen.", "{n} hat bei Fremden geklopft. Es waren die Nachbarn."),
    // 63 Who goes first.
    ("Zwei kommen nicht aneinander vorbei", "Ich war zuerst hier. Eine Stadt hat Regeln! Ich kenn sie nur nicht.", "Rechts geht vor. Ich bin von allen Seiten rechts.",
        "Einer geht woandershin|Wer sich tiefer verbeugt", "{n} steht jetzt am Brunnen im Weg|{a} hat gewonnen und kommt nicht mehr hoch", "Beide sind außen herum. Auf derselben Seite."),
    // 64 A lane of one's own.
    ("{n} hat ein Brett beschriftet", "Das ist ab heute die {n}gasse. Sie fängt bei mir an. Und da drüben hört sie auf, auch bei mir.", "",
        "So soll sie heißen|Nenn sie nach dem Vogt", "Die {n}gasse hat ein Haus und keine Kurve|Jetzt heißt sie Vogtgasse. Sie ist eine Sackgasse.", "{n} wohnt jetzt in der Gasse ohne Namen. Klingt gefährlich."),
    // 65 The guide.
    ("{n} zeigt Leuten die Stadt", "Links die Burg. Und wenn du dich umdrehst, ist rechts auch die Burg! Macht einen Taler.", "Ich wohn hier. Aber das mit rechts hab ich nicht gewusst.",
        "Ich zahl die Führung|Dann schauen alle mit", "{a} hat alles gesehen und fragt nach dem Ausgang|Alle haben die Burg bestaunt. Sie steht da seit Jahren.", "{n} hat sich selbst herumgeführt. Mit Trinkgeld."),
    // 66 All is asleep.
    ("{n} ruft die Stunde aus", "Hört, ihr Leute! Es ist Nacht, und alles schläft!", "Hat geschlafen. HAT.",
        "Flüster es|Ruf was Schönes", "{n} flüstert jetzt. Alle sind wach und horchen.|{n} ruft, dass morgen auch ein Tag ist. Es gab Beifall.", "Alles schläft. {n} auch. Im Stehen."),
    // 67 Crows for pigeons.
    ("{n} übt mit drei Krähen", "Eine richtige Stadt hat Tauben. Wir üben erst mal mit Krähen.", "",
        "Noch mal, mit Gurren|Lass sie gehen", "Sie gurren schon. Es klingt nach Husten.|Die Krähen sind fort. In eine bessere Stadt.", "Die Krähen haben aufgegeben. {n} lernt es nicht."),
    // 68 A queue.
    ("Vor der Burg steht man an", "Ich steh hier an. Wofür, weiß ich nicht. Aber ich bin ganz vorn!", "Ich steh an, weil {n} ansteht.",
        "Gib was aus, irgendwas|Hier gibt es nichts", "Es gab Brot. {a} sagt, letztes Mal war mehr.|Nichts war schnell aus. {a} hat keins mehr bekommen.", "{n} war dran und hat vergessen, womit"),
    // 69 The monument.
    ("{n} steht da wie aus Stein", "Eine Stadt braucht ein Denkmal. Ich halt so lang still, bis eins kommt.", "",
        "Halt durch!|Schreib was drunter", "Eine Krähe hat Platz genommen. Damit ist es amtlich.|Auf dem Brett steht: „Bitte nicht füttern“", "{n} hat gezuckt. Das Denkmal ist abgesagt."),
    // 70 Number one.
    ("{n} verteilt Hausnummern", "Jedes Haus kriegt eine Nummer. Alle die Eins! Dann gibt es keinen Streit.", "Ich wohn jetzt in der Eins. Neben der Eins.",
        "{a} kriegt die Sieben|Lauter Einsen, fertig", "{a} hat die Sieben und sucht die anderen sechs|Der Bote steht vor der Eins. Seit heute früh.", "{n} hat sich verzählt. Bei eins."),
    // 71 People in towns do not greet.
    ("{n} grüßt nur noch mit Hut", "In der Stadt grüßt man nicht. Man hebt den Hut. So hoch. Nicht höher.", "Heut früh hat {n} noch mit der Ziege geredet.",
        "Heb ihn richtig hoch|Gib {a} den Hut", "Der Hut war oben. Drunter war auch nur {n}.|{a} hat den Hut auf und kennt {n} nicht mehr", "{n} hat so lang gewartet, bis {a} zuerst grüßt. Das war am Abend."),
    // 72 The crow misses its monument.
    ("Eine Krähe sucht ihr Denkmal", "Die Krähe ist wieder da. Sie glaubt, ich bin ein Baum.", "",
        "Dann steh ihr noch mal|Sag ihr die Wahrheit", "Die Krähe frisst, {n} steht. So geht Ehe.|Sie hat es längst gewusst. Sie wollte nichts sagen.", "Die Krähe hat ein neues Denkmal. Es ist der Vogt."),
    // 73 How many logs tonight.
    ("{n} zählt Scheite und Zehen", "Drei Scheite am Abend, dann zählt man Zehen. Fünf Scheite, dann zählt man Scheite. Was wollen wir zählen?", "Ich hab schon bei neun aufgehört. Bei den Zehen.",
        "Heizt, bis es knackt!|Drei Scheite, Decke drauf", "Im Haus von {n} schwitzt die Butter. Zwei Tage lang.|Zwei Tage kuscheln. {a} hat kalte Füße und viele Freunde.", "Keiner hat was gesagt. {n} heizt wie immer und beschwert sich."),
    // 74 Somebody has thawed at the gate.
    ("{n} steht im Schnee", "Ich war auf dem Weg nach Süden. Vor drei Wochen. Habt ihr ein Bett? Ich esse wenig. Beim Reden.", "",
        "Bleib, hier gibt es Arbeit|Suppe, Bett, morgen weiter", "{n} bleibt. Er fragt, ob das hier Süden ist.|{n} schläft schon. In der Suppe.", "{n} ist weitergezogen. Nach Norden. Keiner hat was gesagt."),
    // 75 The ice holds.
    ("{n} ist auf dem Eis gehüpft", "Das Eis hält! Mit einem Feuer am Ufer kommt der halbe See gucken. Oder wir rutschen alle. Ich rutsch auch im Sitzen.", "",
        "Feuer ans Ufer, angelt!|Alle aufs Eis!", "Das Feuer brennt, die Finger biegen sich wieder. Im See spricht es sich rum.|{n} ist losgerutscht. Zwei Tage lang rutscht jeder mal vorbei.", "{n} hüpft noch. Jetzt vor Kälte."),
];

/// Scenes of the night, in the order of szene.rs: the slip, what is on the mind of the first, and of the second; and again.
#[rustfmt::skip]
pub const SZENEN: &[[(&str, &str, &str); 2]] = &[
    [("{n} und {a} schleichen sich davon", "Die Kinder schlafen. Wir haben genau so lang, bis eins Durst hat.", "Red leise. Sonst wollen sie mit."),
     ("Zwei Verheiratete am Brunnen", "Früher sind wir zum Küssen in den Wald. Der Weg ist zu weit geworden.", "Mir tun die Schuhe weh. Aber schön.")],
    [("{n} schimpft mit dem Ofen", "Jede Nacht um drei sag ich ihm, er soll angehen. Jede Nacht tut er überrascht.", ""),
     ("In der Backstube ist schon wer", "Der Teig ist gegangen. Ich würd auch gern.", "")],
    [("{n} sagt dem See guten Morgen", "Erst grüßen, dann angeln. Sonst sind die beleidigt.", ""),
     ("Am Wasser steht schon {n}", "Um die Zeit beißen sie am besten. Leider mich, die Mücken.", "")],
    [("{n} ist nicht im Bett", "Ich bin gar nicht hier. Ich bin eine Maus. Piep.", ""),
     ("Kleine Schritte zum Lager", "Ich zähl nur nach, ob noch alles da ist. Eins weniger. Zwei weniger.", "")],
    [("{n} steht im falschen Beet", "Das Beet war immer meins. Also ab jetzt.", ""),
     ("Ein Beet wächst über Nacht", "Nur einen Schuh breit. Das merkt keiner. Letztes Jahr auch nicht.", "")],
    [("{n} zählt fremden Kohl", "Elf. Wir haben neun. Einer davon hat mich angeschaut.", ""),
     ("Da kniet {n} beim Nachbarn im Kohl", "Womit gießen die? Riecht nach ... nein. Doch nicht damit.", "")],
    [("{n} übt heimlich tanzen", "Links, rechts, Huhn. Nein. Links, rechts, Drehung.", ""),
     ("Vor der Burg tanzt einer allein", "Beim nächsten Fest staunen die. Oder sie holen den Bader.", "")],
    [("Die Wache hat wen gestellt", "Halt! Name? ... Er sagt nichts. Er ist auch sehr klein. Und stachelig.", ""),
     ("Die Wache verhört einen Igel", "Er rollt sich ein. Das machen die Schuldigen immer.", "")],
    [("{n} zeigt {a} den Mond", "Da oben! Das Gelbe! Das hab ich gefunden.", "Schön. Leg es wieder hin, wir gehen ins Bett."),
     ("{n} weiß was über Sterne", "Der da heißt Klaus. Der daneben auch. Es sind viele Kläuse.", "Und welcher davon schläft jetzt gleich?")],
    [("{n} zieht nach draußen", "Drinnen sägt {a} einen ganzen Wald um. Hier draußen ist nur der Boden hart.", "Chrrr. Ich schnarch nicht. Chrrr."),
     ("{n} nimmt das Kissen mit", "Ich schlaf bei den Schnecken. Die sind leiser und nehmen weniger Decke.", "Endlich Platz.")],
    [("{n} und {a} trinken auf wen", "Auf den, der heute zahlt! Wo ist der eigentlich?", "Heimgegangen. Schlauer Hund."),
     ("Zwei stoßen noch einmal an", "Das ist das letzte. Das vorige war das vorletzte. Das davor auch.", "Ich zähl nicht mit. Ich bin ja Freund.")],
    [("{n} flieht vor etwas", "Es ist so groß wie ich! Es macht alles nach! Und am Bein hängt es fest!", ""),
     ("{n} rennt. Hinter {n} ist keiner.", "Der Schatten war zuerst an der Tür. Jetzt lässt er mich nicht rein.", "")],
    [("{n} holt Wasser im Hemd", "Kurz raus, hab ich gedacht. Sieht ja keiner. Guten Morgen, Frau Nachbarin.", ""),
     ("Zwei nackte Beine am Brunnen", "Der Wind kommt von unten. Das ist neu.", "")],
    [("{n} kommt spät", "Ich war nur kurz weg. Seit Mittag kurz.", "Wer ist da? Ich kenn keinen, der so spät kommt."),
     ("{n} klopft daheim an", "Lass mich rein! Ich hab an dich gedacht! Bei jedem Krug!", "Dann denk draußen weiter.")],
    [("{n} singt unter einem Fenster", "Gleich geht das Fenster auf. Ich spür das.", "Das Lied ist schön. Wo ist der Eimer?"),
     ("Ein Ständchen für {a}", "Bei der zweiten Strophe schmelzen sie alle.", "Schmelzen? Kann er haben.")],
    [("{n} hämmert. Jetzt noch.", "Nur den einen Nagel. Er ist krumm. Der nächste auch.", "Es ist NACHT!"),
     ("Es klopft, und es ist keine Tür", "Leise hämmern dauert doppelt so lang.", "Gib mir den Hammer. Ich weiß schon, wohin.")],
    [("{n} und {a} rennen um die Wette", "Wer verliert, füttert morgen die Schweine!", "Warte! Ich war noch bei Achtung!"),
     ("Zwei Erwachsene rennen zum Brunnen", "Ich bin nur so schnell, weil ich nicht bremsen kann.", "Das zählt nicht. Ich hab geniest.")],
    [("{n} weckt den Hahn", "Kikeriki! Na? Wie ist das? Schön, oder?", ""),
     ("Heute kräht {n} zuerst", "Drei Jahre hat er mich geweckt. Heute bin ich dran.", "")],
    [("{n} fegt vor fremder Tür", "Einer muss es ja tun. Und morgen sag ich es allen.", ""),
     ("Es fegt im Dunkeln", "Bei mir ist sauber. Jetzt mach ich hier, damit man es sieht. Den Unterschied.", "")],
    [("{n} und {a} gehen gleich", "Also, gute Nacht. Aber eins noch.", "Ja, gute Nacht. Was denn noch?"),
     ("Keiner geht zuerst", "Geh du zuerst, sonst redest du über mich.", "Ich red auch, wenn du dabei bist.")],
    [("{n} sucht die Laterne", "Ich such meine Laterne. Gut, dass ich die Laterne dabeihab.", ""),
     ("{n} leuchtet sich im Kreis", "Hier war ich schon. Da sind ja meine Spuren. Beide.", "")],
    [("{n} und {a} planen Großes", "Und hier kommt ein Turm hin. So hoch! Mit einer Rutsche.", "Und wer putzt den?"),
     ("Zwei bauen in der Luft", "Da ein See, da ein Schloss, und da endlich ein Abort.", "Fang mit dem an.")],
    [("{n} klebt am Brunnen", "Ich hab nur kurz dran geleckt. Ed ift fehr kalp.", ""),
     ("{n} hat eine Zunge zu viel gewagt", "Allef guk. If fteh hier gern.", "")],
];
/// Called out in the morning, one for each plan, and again in other words.
#[rustfmt::skip]
pub const AUFRUF: [(&str, &str); 9] = [
    ("{n} ruft: Zuerst das Holz!", "Ich hab geschrien, bis alle auf waren. Jetzt hab ich keine Stimme. Und alle haben Äxte."),
    ("{n} ruft: Zuerst das Essen!", "Bei Essen stehen sie auf. Bei Arbeit hab ich dreimal rufen müssen."),
    ("{n} ruft: Heute bauen alle!", "Wer keinen Hammer hat, hält was fest. Wer nichts festhält, steht im Weg."),
    ("{n} klopft mit der Axt an Türen", "Mit der flachen Seite. Meistens."),
    ("{n} schlägt auf den leeren Topf", "Der Topf sagt es besser als ich. Er ist leer, und das hört man."),
    ("{n} trägt eine Leiter durchs Dorf", "Ich weck keinen. Ich dreh mich nur um, und dann sind sie wach."),
    ("{n} ruft Holz, und es hallt", "Der Wald hat auch Holz gerufen. Wir sind uns einig."),
    ("{n} singt die Speisekarte vor", "Kohl, Kohl, vielleicht Fisch, Kohl. Die sind so schnell aufgestanden!"),
    ("{n} hämmert alle aus dem Bett", "Der erste Nagel sitzt. Im Türrahmen vom Vogt."),
];

/// Told once more: what stands on the slip, what they begin with, and what is added at the end.
const NOCHMAL: [&str; 6] = ["Schon wieder: ", "Zum dritten Mal: ", "Wie immer: ", "Wieder mal: ", "Alle Jahre wieder: ", "Es ist so weit: "];
const KENNT_MAN: [&str; 6] = ["Das hatten wir schon.", "Nicht lachen. Es ist wieder so weit.", "Du kennst das ja.", "Ich weiß, ich weiß.", "Frag nicht.", "Rate mal."];
/// Asleep one says it in another way, and a stranger has his own.
const IM_SCHLAF: &str = "Chrrr ... die schon wieder ...";
const FREMDER: [&str; 3] = ["Wir kennen uns.", "Ich war schon mal hier.", "Ja, wieder ich."];
const NUMMER: [&str; 8] = ["zwei", "drei", "vier", "fünf", "sechs", "sieben", "acht", "neun"];
/// The wording, and how often it has been heard before.
fn teile(nr: u8) -> (u8, usize) {
    (nr % MAL, (nr / MAL) as usize)
}
fn worte(was: Sache, fassung: u8) -> (&'static str, &'static str, &'static str, &'static str, &'static str, &'static str) {
    let fassung = teile(fassung).0;
    match was {
        Sache::Klein(k) => KLEINE.get(k as usize).copied().unwrap_or_default(),
        _ => {
            let nr = was.nummer();
            let passt = |w: &&Worte| w.0 == nr;
            ALTE.iter().find(|w| w.0 == nr && w.1 == fassung).or_else(|| ALTE.iter().find(passt)).map_or(Default::default(), |w| (w.2, w.3, w.4, w.5, w.6, w.7))
        }
    }
}
/// Whose it is: Gerda has an s, Hannes has only the hook for it.
pub fn wessen(name: &str) -> String {
    if name.ends_with(['s', 'x', 'z', 'ß']) { format!("{name}’") } else { format!("{name}s") }
}
/// Puts the names in. They come as one word with a bar between.
pub fn setze(text: &str, namen: &str, zahl: i32) -> String {
    let (n, a) = namen.split_once('|').unwrap_or((namen, "wer"));
    let text = text.replace("{n}s ", &format!("{} ", wessen(n))).replace("{a}s ", &format!("{} ", wessen(a)));
    text.replace("{n}", n).replace("{a}", a).replace("{t}", &zahl.to_string())
}
pub fn zettel(was: Sache, fassung: u8, namen: &str) -> String {
    let (nr, mal) = teile(fassung);
    let t = worte(was, fassung).0;
    let vorn = match mal {
        0 => "",
        // It says so itself.
        _ if t.contains("wieder") => "",
        1 | 2 => NOCHMAL[mal - 1],
        _ => NOCHMAL[2 + (mal + nr as usize + was.nummer() as usize) % 4],
    };
    vorn.to_string() + &setze(t, namen, 0)
}
pub fn sagt(was: Sache, fassung: u8, namen: &str, zweiter: bool) -> String {
    let w = worte(was, fassung);
    let text = setze(if zweiter { w.2 } else { w.1 }, namen, 0);
    let (nr, mal) = teile(fassung);
    let los = mal + nr as usize + was.nummer() as usize;
    match was {
        _ if mal == 0 || text.is_empty() => text,
        _ if zweiter => format!("Wie letztes Mal: {text}"),
        Sache::Nickerchen | Sache::Schlafwandler => format!("{IM_SCHLAF} {text}"),
        Sache::Nachbar | Sache::Fremder(_) => format!("{} {text}", FREMDER[los % FREMDER.len()]),
        _ => format!("{} {text}", KENNT_MAN[los % KENNT_MAN.len()]),
    }
}
pub fn antwort(was: Sache, fassung: u8, namen: &str, k: u8) -> String {
    setze(worte(was, fassung).3.split('|').nth(k as usize).unwrap_or_default(), namen, 0)
}
/// Which of the ends it is, and the number in it.
fn ende(was: Sache, namen: &str, wie: i32) -> (usize, i32) {
    match was {
        Sache::Verlaufen => ((wie != 1) as usize, 0),
        Sache::Fremder(_) => ([2, 0, 1][wie.clamp(0, 2) as usize], 0),
        Sache::Nachbar | Sache::Nachtsuche | Sache::Lagerfeuer => ((wie != 1) as usize, 0),
        Sache::Fund => ((wie == 0) as usize, wie),
        Sache::Wette if wie < 0 => (3, 0),
        Sache::Wette if namen.is_empty() => (2, 0),
        Sache::Wette => ((wie == 0) as usize, wie),
        Sache::Hochzeit => ([3, 2, 0, 1][wie.clamp(0, 3) as usize], 0),
        Sache::Schlafwandler => (if wie < 0 { 2 } else { (wie == 0) as usize }, -wie),
        Sache::Raschelt => (if wie < 0 { 2 } else { (wie == 0) as usize }, -wie),
        Sache::Fruehauf | Sache::Einkauf => (0, 0),
        _ => (wie.max(0) as usize, 0),
    }
}
/// How it went, if there are words for it.
pub fn ausgang(was: Sache, fassung: u8, namen: &str, wie: i32) -> Option<String> {
    let w = worte(was, fassung);
    let (k, zahl) = ende(was, namen, wie);
    let t = if wie == STUMM as i32 { w.5 } else { w.4.split('|').nth(k)? };
    let mal = teile(fassung).1;
    (!t.is_empty()).then(|| {
        let t = setze(t, namen, zahl);
        match mal {
            0 => t,
            _ => format!("{t}{} {}", if t.ends_with(['.', '!', '?', '“']) { "" } else { "." }, NUMMER.get(mal - 1).map_or("Ich zähl nicht mehr mit.".into(), |n| format!("Das war Nummer {n}."))),
        }
    })
}
pub fn szene(nr: u8, fassung: u8, namen: &str) -> String {
    let t = if nr == regeln::szene::AUFRUF { AUFRUF.get(fassung as usize).map(|x| x.0) } else { SZENEN.get(nr as usize).and_then(|s| s.get(fassung as usize)).map(|x| x.0) };
    setze(t.unwrap_or_default(), namen, 0)
}
/// What the ones in a scene think about it.
pub fn szene_denkt(nr: u8, fassung: u8, namen: &str, zweiter: bool) -> String {
    if nr == regeln::szene::AUFRUF {
        return AUFRUF.get(fassung as usize).map_or(String::new(), |x| x.1.into());
    }
    let t = SZENEN.get(nr as usize).and_then(|s| s.get(fassung as usize)).map_or("", |x| if zweiter { x.2 } else { x.1 });
    setze(t, namen, 0)
}
/// Every piece of text. Only the rules' own test reads it, which takes this file in by its path.
#[allow(dead_code)]
pub fn alle() -> Vec<(String, &'static str)> {
    let mut v = vec![];
    let mut dazu = |wo: String, t: [&'static str; 6]| {
        for t in t {
            v.extend(t.split('|').filter(|t| !t.is_empty()).map(|t| (wo.clone(), t)));
        }
    };
    for w in ALTE {
        dazu(format!("{}/{}", w.0, w.1), [w.2, w.3, w.4, w.5, w.6, w.7]);
    }
    for (k, w) in KLEINE.iter().enumerate() {
        dazu(format!("{}", AB as usize + k), [w.0, w.1, w.2, w.3, w.4, w.5]);
    }
    for (k, s) in SZENEN.iter().enumerate() {
        s.iter().for_each(|w| dazu(format!("Szene {k}"), [w.0, w.1, w.2, "", "", ""]));
    }
    AUFRUF.iter().for_each(|w| dazu("Aufruf".into(), [w.0, w.1, "", "", "", ""]));
    v
}
