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
    (0, 0, "{n} wird vermisst. Hilfst du bei der Suche?", "Eben hat {n} noch mit dem Hund gespielt und jetzt finden wir das Kind nirgends. Helft Ihr uns suchen?", "Ich weiß doch noch genau, wo das Dorf war, aber jetzt ist es weg!",
        "Suche beginnen|Auf die Rückkehr warten|Geh nach Hause!", "{n} ist wieder da|{n} kam allein heim und schmollt", ""),
    (0, 1, "{n} fehlt beim Essen", "Habt Ihr {n} gesehen? Sonst ist das Kind doch immer das erste beim Essen!", "Ein Eichhörnchen hat gesagt, hier geht es lang.",
        "Leute zur Suche schicken|Noch abwarten|Komm zum Essen heim!", "{n} sitzt wieder am Tisch und verlangt den zweiten Teller.|{n} hat allein heimgefunden, immer der Suppe nach.", ""),
    (0, 2, "Das Kind {n} wird vermisst. Wer hat es gesehen?", "Habt Ihr {n} gesehen? An den klebrigen Fingern würdet Ihr das Kind erkennen.", "Bloß weil ich ein bisschen Tau im Gesicht hab, hab ich doch nicht geweint!",
        "Sucht das Kind|Noch warten|Komm, ab nach Haus!", "Wir haben {n} an den klebrigen Fingern gleich wiedererkannt.|{n} ist zurück und sagt, der Wald war doof", ""),
    (0, 3, "{n} hat sich im Wald verlaufen.", "{n} wollte nur kurz einen Bären streicheln. Wir haben doch gar keinen Bären!", "Als ich mich näher rangetraut hab, war der Bär bloß ein Baum!",
        "Im Wald suchen|Allein heimfinden lassen|Zurück ins Dorf!", "{n} ist wieder da und erzählt, dass der Bär aus der Nähe wie ein Baum aussah.|{n} ist allein heimgekommen und hätte sich viel lieber vom Bären tragen lassen.", ""),
    // A pot in the ground. Ends: coins, kept.
    (1, 0, "{n} hat Münzen ausgegraben.", "Ich hab einen Topf voller Münzen gefunden. Wem gehört der jetzt?", "",
        "Alles in die Kasse|Den Fund teilen|Behalte die Münzen", "Von dem Geld aus dem Topf kommen {t} Taler in deine Kasse.|{n} behält das Geld und zählt zum dritten Mal nach.", "Weil keiner gesagt hat, wem das Geld gehört, hat {n} den Topf wieder eingegraben."),
    (1, 1, "{n} hat Geld im Boden gefunden.", "Beim Graben hab ich Geld gefunden und erst noch gedacht, es hätte in meinem Knie geknackt!", "",
        "Alles fürs ganze Dorf|Jeder bekommt die Hälfte|Das Geld gehört dir", "Aus dem Fund gehen {t} Taler in die Kasse.|{n} behält die Münzen und klopft jetzt überall auf den Boden.", "{n} hat das Geld in der Erde gelassen und traut sich nicht, es einfach zu behalten."),
    (1, 2, "{n} hat einen Schatz gefunden.", "Wenn man hier Geld aus der Erde holt, möcht ich wissen, wer das gepflanzt hat!", "",
        "Den Schatz einziehen|Die Hälfte einziehen|Alles für dich", "Mit den ausgegrabenen Münzen hast du jetzt {t} Taler mehr.|{n} behält den Schatz und gießt jetzt das Loch.", "{n} hat den Schatz wieder vergraben und die Stelle fürs Frühjahr markiert."),
    // A bet. Ends: won, lost, a draw, none.
    (2, 0, "{n} und {a} wollen um die Wette arbeiten.", "Wetten, dass ich mehr schaffe als {a}? Ich fang auch mit der linken Hand an.", "Wartet nur, bis ich die Wette gewonnen hab, dann reden wir weiter!",
        "Auf {n}|Auf {a}|Nicht mitwetten", "{n} gewinnt und du bekommst {t} Taler.|Du hast deinen Einsatz verloren, weil {n} die Wette gewonnen hat.|Beide haben gleich viel geschafft, deshalb bekommst du deinen Einsatz zurück.|Ohne deine Wette behaupten jetzt beide, sie hätten gewonnen.", "Die beiden feiern schon ihren Sieg, obwohl die Wette gar nicht stattgefunden hat."),
    (2, 1, "{n} und {a} schlagen dir eine Wette vor.", "Ich schaff bis heute Abend mit einer Hand mehr als {a}, wettet Ihr auf mich?", "Wenn du mit der linken Hand arbeitest, hättest du sie gestern schon mal üben lassen sollen.",
        "Auf {n} setzen|Auf {a} setzen|Keine Wette", "{n} war schneller und du erhältst {t} Taler.|Du hast deinen Einsatz verloren, weil {n} schneller war.|Die beiden sind gleichauf und du bekommst deinen Einsatz zurück.|Die Wette fällt aus, beide Hände arbeiten wieder.", "Weil niemand gewettet hat, will {a} die Niederlage nicht gelten lassen."),
    (2, 2, "{n} fordert {a} heraus", "Wer heute mehr schafft, darf eine Woche lang recht haben. Auf wen wettet Ihr?", "Wenn ich die Wette gewinne, müsst ihr mir endlich mal recht geben!",
        "Ich setz auf {n}|Ich setz auf {a}|Wette ablehnen", "{n} gewinnt und hat eine Woche lang recht. Du bekommst {t} Taler.|Du hast deinen Einsatz verloren und jetzt darf {n} eine Woche lang recht haben.|Die Wette geht unentschieden aus und du bekommst deinen Einsatz zurück.|Weil du nicht mitwettest, darf der Vogt weiter das letzte Wort haben.", "Ohne Wette geben sich {n} und {a} abwechselnd recht."),
    // The messenger from next door. Ends: sent, refused.
    (3, 0, "Ein Bote bittet um Vorräte für den Nachbarn.", "Mein Herr lässt fragen, ob Ihr uns mit {w} aushelfen könnt, bis die Kammer wieder voll ist.", "",
        "Vorräte schicken|Bitte ablehnen", "Der Nachbar hat deine Vorräte bekommen und will dir die Hilfe nicht vergessen.|Der Bote macht sich seufzend und ohne Vorräte auf den Heimweg.", "Bevor der Bote ohne Antwort abgereist ist, hat er sich noch im Gästebuch verewigt."),
    (3, 1, "Der Nachbar bittet um eine Lieferung.", "Könnt Ihr uns mit {w} aushelfen? Mein Herr macht sich schon große Sorgen.", "",
        "Ware mitgeben|Nichts abgeben", "Der Nachbar hat vor Freude geweint, als deine Hilfe ankam.|Der Bote fährt ohne Vorräte heim und zählt laut, was hier alles herumliegt.", "Der Bote will daheim erzählen, dass hier wohl keiner wohnt, weil er keine Antwort bekommen hat."),
    (3, 2, "Ein Bote vom Nachbarn braucht deine Hilfe.", "Mein Herr wettet um sein Pferd, dass Ihr uns {w} gebt. Ich wär gern zurückgeritten.", "",
        "Dem Nachbarn helfen|Vorräte behalten", "Der Bote darf sein Pferd behalten und hat die Ware bekommen.|Ohne die erhofften Vorräte muss der Bote nun zu Fuß heim.", "Der Bote hat sich ohne Antwort auf den Heimweg gemacht."),
    // The trader at the fire. Ends: traded, refused. What he gives stands on the answers.
    (20, 0, "Ein fremder Händler wärmt sich am Feuer.", "Für {w} hätte ich zweierlei auf dem Karren. Eins davon könnt Ihr haben, sucht es Euch aus.", "",
        "||Nicht tauschen", "Der Tausch ist gemacht, und der Händler fährt mit vollem Karren weiter.|Der Händler wärmt sich noch kurz die Hände und zieht dann weiter.", "Der Händler hat auf eine Antwort gewartet und ist schließlich weitergezogen. Vielleicht kommt er wieder."),
    // A wedding. Ends: today, tomorrow, married, quietly.
    (4, 0, "{n} wollen heiraten.", "{a} und ich würden so gern mit allen zusammen Hochzeit feiern. Dürfen wir?", "Ich war so aufgeregt, dass ich gleich Ja gesagt hab, noch bevor ich wusste, wozu!",
        "Mit Fest heiraten|Still heiraten", "Heute Abend heiraten {n}|Morgen Abend heiraten {n}|{n} haben geheiratet.|{n} haben ohne Fest geheiratet.", "{n} lassen sich mit der Hochzeit noch Zeit, weil {a} den Antrag noch üben will."),
    (4, 1, "{n} bitten um ein Hochzeitsfest.", "{a} hat mir den letzten Fisch überlassen und da wusste ich, dass wir heiraten müssen!", "Heiraten will ich dich schon, aber den Fisch kannst du gern behalten.",
        "Hochzeitsfest geben|Ohne Fest trauen", "Die Hochzeit von {n} ist heute Abend.|Die Hochzeit von {n} ist morgen Abend.|{n} haben beide Ja gesagt, sogar gleichzeitig.|{n} haben geheiratet und hätten am liebsten den Fisch als Trauzeugen genommen.", "{n} warten noch mit der Hochzeit, aber den Fisch essen sie lieber gleich."),
    // Asleep at work. Ends: wet, woken, by himself.
    (5, 0, "{n} schläft bei der Arbeit.", "Muss ich schon aufstehen, Mutter? Ich bin doch grad erst eingeschlafen.", "",
        "Weckt {n}!|Schlafen lassen|Mit einem Eimer Wasser wecken", "Nach dem kalten Guss ist {n} hellwach und pitschnass.|{n} ist wach und war es angeblich immer|{n} ist von allein aufgewacht und erschrocken, wie fleißig alle sind", "{n} hat ausgeschlafen und sagt, es war eine Übung"),
    (5, 1, "Am Arbeitsplatz ist {n} eingeschlafen.", "Ich hab doch bloß die Augen kurz zugemacht. Muss ich denn schon wieder aufstehen?", "",
        "Zum Aufstehen rufen|Weiterschlafen lassen|Mit Wasser wecken", "{n} reibt sich das Wasser aus den Augen und ist jetzt hellwach.|Nach dem Weckruf hat {n} die Augen endlich wieder aufgemacht.|{n} hat ausgeschlafen und denkt übers nächste Nickerchen nach.", "{n} hat lange genug die Augen ausgeruht und ist wieder wach."),
    (5, 2, "{n} hält ein Nickerchen statt zu arbeiten.", "Darf ich noch ein paar Schafe zählen? Beim vierten seh ich immer unseren Vogt vor mir.", "",
        "Wachrufen|Weiterzählen lassen|Mit Wasser aufwecken", "Vor lauter kaltem Wasser hat sich {n} beim Schäfchenzählen verzählt und ist hellwach.|Der Weckruf hat {n} mitten beim Schäfchenzählen aufgeschreckt.|{n} ist beim hundertsten Schaf aufgewacht. Der Vogt war dreimal dabei.", "{n} ist inzwischen von allein aufgewacht."),
    (5, 3, "{n} macht kurz die Augen zu", "Ach, lasst mich doch noch fünf Minuten liegen, die ersten fünf gingen so schnell vorbei!", "",
        "Jetzt wecken|Noch schlafen lassen|Wasser ins Gesicht", "Nach dem kalten Bad ist {n} hellwach und will dieses Jahr am liebsten gar nicht mehr baden.|{n} hat den Ruf gehört und sucht die fehlenden fünf Minuten.|Nach ziemlich langen fünf Minuten kommt {n} von allein zurück.", "{n} ist aufgestanden, weil der Boden so hart war"),
    // Walks asleep. Ends: brought home, wakes outside, wakes on coins.
    (6, 0, "{n} läuft im Schlaf im Hemd durchs Dorf.", "Wenn die anderen Hühner jetzt baden gehen, will ich als Huhn doch auch mit!", "",
        "Heimbringen|Laufen lassen", "{n} liegt wieder im Bett|{n} wacht draußen auf und ist wieder ein Mensch.|{n} ist auf {t} Talern aufgewacht", ""),
    (6, 1, "{n} geht mit den Augen zu", "Ich träum von einem Schwein auf dem Turm. Wer hat das da raufgelassen?", "",
        "Nach Hause führen|Allein weitergehen lassen", "{n} schläft wieder im Bett und hält im Traum noch das Schwein für ein Kissen.|{n} ist draußen aufgewacht und fragt nach dem Schwein|Im Schlaf hat {n} angeblich ein Schwein gefunden, das {t} Taler legt.", ""),
    (6, 2, "{n} schlafwandelt im Mondschein.", "Ich geh dem Mond nach, der schuldet mir was.", "",
        "Ins Bett begleiten|Weiterwandeln lassen", "{n} liegt wieder im Bett und will das Geld morgen beim Mond holen.|{n} ist draußen aufgewacht und wartet immer noch aufs Geld vom Mond.|{n} hat im Schlaf {t} Taler gefunden und glaubt, der Mond hätte bezahlt.", ""),
    (6, 3, "{n} ist im Schlaf unterwegs.", "Einsteigen bitte, im Traum fährt gleich das Fass los!", "",
        "Sicher heimführen|Im Schlaf weitergehen lassen", "Die nächtliche Fahrt von {n} endet im eigenen Bett.|{n} ist mitten auf der Strecke aufgewacht.|{n} hat im Schlaf {t} Taler gefunden, angeblich unter einem Fass.", ""),
    // Looks for something at night. Ends: found, not.
    (7, 0, "{n} sucht im Dunkeln die Zähne.", "Helft Ihr mir meine Zähne suchen? Ich weiß noch genau, dass ich hier vorhin gelacht hab.", "",
        "Beim Suchen helfen|Suche beenden", "Zum Glück sind die Zähne im Bier wieder aufgetaucht.|Ohne Zähne wünscht {n} allen eine „Gufe Nafft“ und geht ins Bett.", "{n} hat die Suche aufgegeben und will morgen lieber Brei essen."),
    (7, 1, "{n} hat einen Ring verloren.", "Habt Ihr meinen Ring gesehen? Ich glaub, die Hühner haben ihn, eins von denen glitzert so verdächtig.", "",
        "Helft {n}|Allein suchen lassen", "Der Ring war am Finger|{n} findet den Ring nicht und schläft vorsichtshalber bei den Hühnern.", "{n} hofft, dass der neue Ring aus Stroh wenigstens bis zum nächsten Fest hält."),
    (7, 2, "{n} vermisst ein Schaf namens Wolf.", "Könnt Ihr mir helfen, mein Schaf zu rufen? Ich trau mich nicht, weil es Wolf heißt.", "",
        "Mitsuchen lassen|Bis morgen warten", "Das Schaf stand die ganze Zeit hinter {n}.|{n} kommt ohne Schaf heim und nennt das nächste lieber Schaf.", "Bis Wolf von allein wiederkam, war schon das halbe Dorf wach."),
    (7, 3, "{n} sucht nach einem vergessenen Wort.", "Eben lag mir das Wort noch auf der Zunge, jetzt muss es mir doch irgendwo runtergefallen sein.", "",
        "Gemeinsam überlegen|Schlaf drüber", "Endlich weiß {n} wieder, wie das Wort heißt, nämlich „Dings“!|{n} hat das Wort vergessen und geht ohne „Dings“ ins Bett.", "{n} nimmt jetzt ein anderes Wort"),
    (7, 4, "{n} sucht nachts nach etwas Verlorenem.", "Wenn ich bloß noch wüsste, was ich verloren hab, es war doch so wichtig!", "",
        "Hilfe zur Suche schicken|Für heute aufhören", "{n} hat das Verlorene wiedergefunden und weiß jetzt auch wieder, wo es heimgeht.|{n} geht heim und hofft, dass es unterwegs wieder einfällt.", "Jetzt hat {n} auch noch die Geduld verloren."),
    // Strangers. Ends: stays, something special, goes.
    (10, 0, "Ein Spielmann bittet um ein Bett.", "Darf ich Euch für ein Bett etwas vorspielen? Im letzten Dorf durfte ich schon nach zwei Takten bleiben.", "",
        "Über Nacht aufnehmen|Weiterziehen lassen", "{n} darf über Nacht bleiben und spielt gleich ein Lied, bei dem sogar die Hunde mitsingen.||Zum Abschied spielt {n} noch ein Lied, obwohl schon alle eifrig winken.", "{n} zieht mit der Laute weiter zum nächsten Dorf."),
    (10, 1, "Ein Musiker sucht ein Nachtquartier.", "Darf ich für ein Bett ein Lied spielen? Dreißig meiner vierzig Lieder handeln von meinen Füßen.", "",
        "Ein Bett anbieten|Kein Quartier geben", "{n} darf über Nacht bleiben und endlich die Füße hochlegen.||Auf dem Weg zum nächsten Dorf dichtet {n} schon das einundvierzigste Lied.", "{n} hat im Stehen vier Strophen gedichtet und ist gegangen"),
    (10, 2, "Ein Spielmann möchte hier übernachten.", "Darf ich hier übernachten? Mir fehlt eine Saite, dafür spiel ich die anderen lauter.", "",
        "Hier spielen und schlafen|Musiker abweisen", "{n} darf bleiben und spielt so laut, dass sogar die Schafe aufhorchen.||{n} zieht weiter und sucht woanders nach der Saite.", "Seit {n} weitergezogen ist, haben die Schafe wieder ihre Ruhe."),
    (11, 0, "Ein Bader bietet Hilfe für die Kranken an.", "Wenn Ihr ein Bett für mich habt, kümmer ich mich gern um Eure Kranken.", "",
        "Den Bader aufnehmen|Den Bader wegschicken", "{n} bleibt als Bader über Nacht und wetzt schon mal die Zange.||Kaum ist {n} fort, können plötzlich alle wieder laufen.", "{n} hat vergeblich gewartet und sich selbst einen Zahn gezogen"),
    (11, 1, "Ein Bader sucht für die Nacht ein Bett.", "Wenn Ihr mir für die Nacht ein Bett gebt, schau ich mir gern mal an, warum Ihr so humpelt.", "",
        "Ein Nachtlager anbieten|Auf die Hilfe verzichten", "Weil {n} über Nacht bleibt, gibt sich jetzt jeder Mühe, schön gerade zu gehen.||Seit {n} fort ist, traut man sich auch wieder zu humpeln.", "{n} hat dem Torpfosten noch einen Verband angelegt und ist dann weitergezogen."),
    (12, 0, "Ein Soldat möchte im Dorf bleiben.", "Nach zwanzig Jahren Dienst such ich ein Zuhause. Habt Ihr Platz für mich und etwas Kohl?", "",
        "Ins Dorf aufnehmen|Soldaten abweisen", "Humpel bleibt für immer||{n} marschiert weiter und gibt sich selbst den Takt vor.", "Nach langem Warten ist {n} stramm ins Nachbardorf marschiert."),
    (12, 1, "Ein alter Soldat sucht ein neues Zuhause.", "Darf ich bei Euch wohnen? Im Nachbardorf sagen sie auch, ich soll Euch fragen.", "",
        "Hier wohnen lassen|Weiterschicken", "Diesmal will Humpel wirklich bei uns bleiben.||{n} fragt im nächsten Dorf nach einem Zuhause. Das Tal ist rund, bis bald!", "Beim Warten hat {n} gleich noch den Boden geharkt."),
    (13, 0, "Ein Pilger mit zerrissenem Schuh sucht ein Bett.", "Darf ich bei Euch übernachten? Auf dem Weg nach Rom hab ich einen merkwürdigen Fels entdeckt.", "",
        "Den Pilger beherbergen|Pilger abweisen", "{n} bleibt über Nacht und lüftet die Füße.|{n} bleibt und zeigt dir eine mögliche Ader auf der Karte.|{n} zieht weiter und hofft, dass Rom inzwischen aufgemacht hat.", "Wohin {n} weitergezogen ist, weiß man genauso wenig wie den Weg zum Fels."),
    (13, 1, "Ein Pilger bittet um Unterkunft.", "Ich lauf seit zwei Jahren, habt Ihr ein Bett für mich? Meine Schuhe sind schon da.", "",
        "Den Pilger einladen|Ohne Quartier weiterschicken", "{n} bleibt bei uns und darf endlich die müden Füße ausruhen.|{n} bleibt und zeigt dir mit dem großen Zeh, wo der Fels liegt.|{n} zieht weiter, den eigenen Schuhen hinterher.", "Die Fußspuren riecht man noch lange, nachdem {n} weitergezogen ist."),
    (14, 0, "Ein Fremder fragt nach einem Bett und dem Lager.", "Habt Ihr ein Bett für mich und wo ist das Lager? Ich frag nur so.", "",
        "Den Fremden aufnehmen|Den Fremden abweisen", "{n} bleibt über Nacht|Als der Fremde gehen musste, war sein Sack auffallend leer.|", "Seit Hans weg ist, fehlt auch der große Löffel."),
    (14, 1, "Ein Fremder erkundigt sich nach der Wache.", "Schläft die Wache hier fest? Ich frag für einen Freund.", "",
        "Ein Nachtlager geben|Fremden wegschicken", "Hans darf über Nacht bleiben, sein Freund muss draußen warten.|Als Hans geht, kommt noch jemand hinter dem Busch hervor.|", "Kaum zieht Hans weiter, läuft ihm der Busch hinterher."),
    // A fire. Ends: long, short.
    (30, 0, "{n} erzählt am Feuer eine Geschichte.", "Soll ich weitererzählen, wie ich den Bären traf? Er hat gegähnt, als wär ich langweilig.", "",
        "Feuer länger brennen lassen|Alle schlafen schicken", "Alle bleiben am Feuer und hören, dass der Bär die Tante war. Morgen schlafen sie länger.|Das Feuer ist aus und die Geschichte vom Bären muss warten.", "Noch bevor das Feuer ausging, ist der Bär an der spannendsten Stelle eingeschlafen."),
    (30, 1, "{n} erzählt ein Märchen", "Noch ein Scheit fürs Märchen vom fleißigen Vogt? Ja, Ihr habt richtig gehört, ein Märchen.", "",
        "Weitererzählen lassen|Den Abend beenden", "Am Feuer hören alle weiter vom fleißigen Vogt. Im Märchen geht eben alles.|Auf dem Heimweg hatte es der Vogt von allen am eiligsten.", "Im Märchen, das ohne dich zu Ende ging, bist du ziemlich schlecht weggekommen."),
    (30, 2, "{n} möchte am Lagerfeuer singen.", "Soll ich Euch vorsingen, wie mein Großvater den Wolf vertrieben hat? Es ging ganz schnell.", "",
        "Am Feuer singen lassen|Feuer löschen", "Am Feuer lauschen alle dem Lied von {n}, nur der Wolf lässt sich nicht blicken.|Alle gehen ohne Lied ins Bett und der Wolf hat seine Ruhe.", "Während {n} ganz leise gesungen hat, sind die anderen auf Zehenspitzen nach Hause geschlichen."),
    (30, 3, "{n} erzählt am Feuer von Gespenstern.", "Wollt Ihr am Feuer hören, woran man den Mann ohne Kopf erkennt? Er grüßt nie.", "",
        "Gruselgeschichte anhören|Alle heimschicken", "Alle bleiben lieber noch am Feuer, weil sich keiner allein nach Hause traut.|Auf dem Heimweg grüßen alle vorsichtshalber besonders freundlich.", "Als das Feuer ausging, hat {n} so laut gekreischt, dass jetzt alle heimgehen."),
    // Tomorrow first. Ends: wood, food, building.
    // The shopping list. The first two answers are goods. Ends: nothing wanted.
    (29, 0, "{n} nimmt Bestellungen für den Markt auf.", "Was soll ich für morgen auf den Marktzettel schreiben? Für ein Wort reicht’s.", "",
        "||Nichts bestellen", "{n} hat diesmal beim Händler nichts bestellt.", "{n} hat den leeren Bestellzettel auf dem Heimweg verloren."),
    (29, 1, "{n} fragt nach dem Einkauf für morgen.", "Letztes Mal hab ich alles vergessen und einen Hut gekauft. Was brauchen wir morgen?", "",
        "||Einkauf auslassen", "{n} hat für morgen nichts beim Händler bestellt.", "Für morgen hat {n} nichts bestellt, der Korb bleibt leer."),
    (29, 2, "Der Bote wartet auf deine Bestellung.", "Der Bote reitet gleich los. Was soll morgen auf den Wagen?", "",
        "||Ohne Bestellung losschicken", "Der Bote ist ohne Bestellung losgeritten.", "Der Bote ist ohne Bestellung losgeritten. Er hat nur „Äh“ verstanden."),
    (29, 3, "{n} plant den Einkauf auf dem Markt.", "Was soll der Händler morgen mitbringen? Auf dem Zettel steht bisher bloß mein Name.", "",
        "||Keine Ware bestellen", "Auf dem Einkaufszettel für morgen steht noch immer nichts.", "Auf dem Weg zum Händler ist {n} entfallen, was auf dem Einkaufszettel stand."),
    (31, 0, "{n} fragt nach der wichtigsten Arbeit für morgen.", "Könnt Ihr mir noch sagen, was wir morgen zuerst machen? Sonst lieg ich wieder die halbe Nacht wach.", "",
        "Holz schlagen|Essen beschaffen|Bauarbeiten vorziehen", "Morgen hat die Holzernte Vorrang.|Morgen kümmern sich die Leute zuerst ums Essen.|Morgen haben die Baustellen Vorrang.", "{n} hat für morgen keinen neuen Auftrag bekommen und macht weiter wie bisher."),
    (31, 1, "{n} braucht einen Plan für morgen früh.", "Was soll ich morgen früh ausrufen? Bei der Wahl zwischen Axt und Hammer knurrt mir der Magen.", "",
        "Holz beschaffen|Nahrung beschaffen|Bauten vorziehen", "{n} freut sich schon darauf, dass morgen zuerst Holz geschlagen wird.|{n} will die Leute morgen gleich zum Kochen rufen, weil das Essen vorgeht.|{n} kann es kaum erwarten, dass morgen früh als Erstes gebaut wird.", "Ohne neuen Auftrag ruft {n} morgen einfach „Guten Morgen!“"),
    (31, 2, "Das Dorf wartet auf deinen Plan für morgen.", "Was sollen wir morgen zuerst tun? Vor lauter Zurufen hab ich bloß „Mama“ verstanden.", "",
        "Holz zuerst|Essen zuerst|Bauen zuerst", "Morgen wird zuerst Holz geschlagen und wer am lautesten dafür war, muss am frühesten raus.|Morgen kümmern sich alle zuerst ums Essen, auch wenn einer bloß Hunger auf Fisch hatte.|Morgen fangen die Leute mit dem Bauen an.", "Für morgen hat sich bei der Abstimmung kein neuer Auftrag ergeben."),
    (31, 3, "{n} fragt, was morgen Vorrang hat.", "Was brauchen wir morgen zuerst, Holz oder Essen? Ich steh mit der Axt vor dem leeren Topf.", "",
        "Holzernte vorziehen|Essen vorziehen|Bauen vorziehen", "Die Holzernte geht morgen vor.|Die Versorgung mit Essen geht morgen vor.|Morgen geht es zuerst auf die Baustelle.", "{n} lässt für morgen alles beim Alten."),
    (31, 4, "{n} zeichnet den Plan für morgen.", "Was soll ich für morgen einzeichnen? Mein Fisch sieht leider aus wie ein Schuh.", "",
        "Holz einplanen|Essen einplanen|Bauen einplanen", "Morgen wird zuerst Holz geschlagen, auch wenn der Baum auf der Zeichnung wie ein Fisch aussieht.|Morgen kümmern wir uns zuerst ums Essen, auch wenn der gezeichnete Fisch eher einem Schuh ähnelt.|Trotz des schief gezeichneten Hauses wird morgen zuerst gebaut.", "Weil {n} über die Zeichnung gelaufen ist, gibt es für morgen keinen neuen Plan."),
    (31, 5, "{n} möchte den morgigen Arbeitsplan wissen.", "Was soll morgen zuerst getan werden? Der Vogt schickt mich zu Euch, mehr Leute kenn ich nicht.", "",
        "Zuerst in den Wald|Zuerst für Essen sorgen|Zuerst auf den Bau", "Morgen früh gehen die Leute zuerst in den Wald, um Holz zu schlagen.|Morgen kümmern wir uns zuallererst darum, dass alle satt werden.|Die Leute fangen morgen als Erstes auf dem Bau an.", "{n} wartet weiter auf einen neuen Auftrag für morgen."),
    // Where shall the watch stand? Ends: store, road, round.
    (32, 0, "Die Wache fragt, wo sie heute Nacht stehen soll.", "Wohin heute Nacht? Letztes Mal haben wir uns gegenseitig bewacht.", "",
        "Ans Lager|An die Straße|Geht die Runde", "Die Wache steht am Lager|Die Wache steht an der Straße|Die Wache geht ihre Runde", "Die Wache bleibt ohne neuen Befehl und bewacht derweil den Mond."),
    (32, 1, "{n} fragt, wo die Wache stehen soll.", "Wo soll ich heute Nacht Wache halten? Meine Laterne reicht nur für eine Stelle.", "",
        "Lager bewachen|Straße bewachen|Streife gehen", "{n} passt jetzt am Lager auf, damit niemand an den Kohl geht.|{n} steht mit der Laterne an der Straße und gähnt.|{n} geht auf Streife, immer der Laterne nach.", "{n} hat keinen neuen Befehl und leuchtet sich selbst."),
    (32, 2, "{n} wartet auf den Befehl für die Nacht.", "Wo sollen wir heute Nacht stehen? Im Bett war kein Vorschlag, ich frag nur.", "",
        "Beim Lager bleiben|Am Weg aufpassen|Rundgang machen", "Am Lager steht jetzt jemand Wache.|Die Wache steht an der Straße und übt, grimmig zu schauen.|Die Wache geht ihre Runde und ist jetzt überall ein bisschen müde.", "Die Wache hat keinen neuen Posten bekommen. Wo sie steht, hat sie auch nicht gesagt."),
    // Sings. Ends: home, sung out, wet.
    (33, 0, "{n} singt laut vor den Häusern.", "Wollt Ihr das Lied von der Gerda hören? Neun Strophen hab ich und alle sind laut.", "",
        "Bringt {n} heim|Noch eine Strophe!|Kaltes Wasser drauf", "Beim dritten Haus hat {n} endlich die eigene Haustür gefunden.|Als {n} mit dem Singen fertig ist, brennt in drei Häusern Licht.|Seit dem Guss hört man von {n} nur noch ein leises Gurgeln.", "Die letzte der neun Strophen, die {n} gesungen hat, handelte vom Vogt."),
    (33, 1, "{n} singt so laut, dass die Nachbarn es hören.", "Ich würd mich doch gar nicht so laut anhören, wenn Ihr alle mitsingen würdet!", "",
        "Helft {n} heim|Lauter!|Wasser drüber", "{n} schläft jetzt wieder im eigenen Bett.|{n} singt jetzt bis zum Mond hinauf.|Nach dem Guss singt {n} nicht mehr, jetzt wird gegurgelt.", "{n} ist mitten im Lied eingeschlafen, im Stehen."),
    (33, 2, "Aus dem Fenster droht jemand {n} mit einem Schuh.", "Das nächste Lied ist für die da am Fenster. Mit dem Schuh in der Hand.", "",
        "Nach Hause begleiten|Weitersingen lassen|Mit dem Eimer abkühlen", "{n} hat es mitsamt dem Schuh nach Hause geschafft.|{n} hat weitergesungen und den Schuh abbekommen.|Nach dem Guss hört {n} auf zu singen und wirft noch den Schuh hinterher.", "{n} geht nach dem Lied mit drei linken Schuhen heim."),
    (33, 3, "{n} umarmt den Brunnen und nennt ihn Berta.", "Ach, lasst mich meiner Berta doch noch was vorsingen! So geduldig wie der Brunnen hört mir sonst keiner zu.", "",
        "Vom Brunnen heimbringen|Am Brunnen singen lassen|Mit Wasser abkühlen", "{n} liegt im Bett und fragt nach dem Brunnen Berta.|{n} hat dem Brunnen das ganze Lied vorgesungen und wartet immer noch auf Beifall.|Nach der kalten Dusche am Brunnen ist {n} gar nicht mehr so verliebt in Berta.", "Weil es aus dem Brunnen zurückschallte, hat {n} der Berta gleich noch mal gute Nacht gesagt."),
    // Something in the store. Ends: found out, nothing, eaten.
    (34, 0, "Im Lager raschelt es", "Hört Ihr, wie da jemand im Lager an unseren Vorräten knabbert?", "",
        "Lager durchsuchen|Geräusch ignorieren", "Der Fuchs ist aus dem Lager geflohen, ohne etwas vom Essen mitzunehmen.|Das Knabbern im Lager hat aufgehört.|Der Fuchs hat sich im Lager bedient und nun fehlen uns {t} Stück Essen.", "{n} hat lieber die Ohren zugehalten, als am Lager nachzusehen."),
    (34, 1, "{n} hört ein Tier im Lager.", "Hört Ihr das Knuspern im Lager? Das klingt ja, als hätten unsere Mäuse Stiefel an!", "",
        "Nach dem Tier suchen|Nichts unternehmen", "Im Lager hatte sich bloß ein Igel zum Schlafen verkrochen.|Seit die Schritte verklungen sind, ist wieder Ruhe am Lager.|Vom Essen fehlen {t} Stück, aber wer da geknuspert hat, weiß niemand.", "{n} ist dem Knuspern nicht nachgegangen und hat Schuhe zur Auswahl hingestellt."),
    (34, 2, "{n} hört ein Geräusch am Vorratshaus.", "Habt Ihr auch gehört, wie es eben am Lager geraschelt hat?", "",
        "Sieh im Lager nach|Lass es rascheln", "Zum Glück hat bloß der Wind am Lager geraschelt.|Am Lager blieb alles ruhig.|Aus dem Vorrat fehlen {t} Stück Essen, da war wohl doch mehr als der Wind am Werk.", "{n} hat nicht herausgefunden, was da am Lager geraschelt hat."),
    (34, 3, "Es rülpst im Lager", "Eben hat im Lager jemand gerülpst und sich auch noch bedankt, als ich Gesundheit gerufen hab!", "",
        "Vorräte prüfen|Bis zum Morgen abwarten", "Ein Fuchs ist aus dem Lager geflohen und hat sich noch den Mund abgewischt.|Jetzt hört man aus dem Lager nichts mehr.|Ein Tier hat sich am Essen bedient und {t} Stück gefressen. Jetzt wissen wir, wer da gerülpst hat.", "Niemand ist am Lager nachsehen gegangen, obwohl es noch einmal gerülpst hat."),
    (34, 4, "Der Kohl bewegt sich", "Aus dem Lager ist mir ein Kohlkopf entgegengerollt, dabei ging’s doch bergauf!", "",
        "Im Lager nachsehen|Den Kohl liegen lassen", "Ein Igel hat den Kohl vor sich hergeschoben.|Jetzt liegt der Kohl oben im Lager wieder still.|Als der Kohl aus dem Lager rollte, sind {t} Stück Essen verschwunden.", "{n} hat den Kohl weiterrollen lassen, bis er vor der Tür lag."),
    // Up before the birds. Ends: lies down again.
    (35, 0, "{n} ist schon wach und will arbeiten.", "Ich lieg seit zwei Stunden wach und denk an Arbeit. Kann ich anfangen?", "",
        "Früher anfangen|Wieder hinlegen|Den Betrieb wecken", "{n} hat sich wieder hingelegt und denkt weiter an die Arbeit.", "{n} hat im Bett weitergearbeitet und dabei das Kissen durchgescheuert."),
    (35, 1, "{n} will schon vor den Vögeln mit der Arbeit anfangen.", "Darf ich schon arbeiten, obwohl der Mond noch scheint? So gerade ist mein Rücken selten.", "",
        "Frühschicht erlauben|Weiterschlafen|Alle im Betrieb wecken", "{n} gönnt dem müden Rücken noch ein bisschen Ruhe, bis die Arbeit anfängt.", "{n} wartet auf den Arbeitsbeginn und der Rücken ist schon wieder krumm."),
    (35, 2, "{n} steht fertig angezogen da", "Darf ich jetzt schon anfangen? Dann wär ich mittags fertig.", "",
        "Jetzt anfangen|Bis zum Morgen ruhen|Kollegen mitnehmen", "{n} ist wieder ins Bett gekrochen, noch halb angezogen.", "Vor lauter Fragen hat {n} den Anfang der Frühschicht verpasst."),
    (35, 3, "{n} will schon vor Tagesanbruch arbeiten.", "Ich hab die ganze Nacht im Traum gearbeitet und jetzt ist noch genauso viel zu tun wie gestern!", "",
        "Allein loslegen|Träum es zu Ende|Die anderen dazuholen", "{n} schläft weiter und kommt im Traum gut mit der Arbeit voran.", "{n} hat sich wieder hingelegt, weil im Traum nur noch zwei Nägel fehlten."),
    // The cock. Ends: soup, stays, steward.
    (36, 0, "{n} und {a} streiten um einen Hahn.", "Der Hahn von {a} kräht seit drei Uhr. Einer von uns muss gehen!", "Du warst doch wach. Wer hat denn zurückgekräht?",
        "In den Topf|Der Hahn bleibt|Der Vogt nimmt ihn", "Der Hahn ist jetzt Suppe|Der Hahn darf bei {a} bleiben und {n} besorgt sich Wachs für die Ohren.|Der Hahn wohnt jetzt beim Vogt", "Während {n} und {a} um die Wette schreien, hört der Hahn ganz still zu."),
];

/// The many that come only once, in the order of klein.rs.
#[rustfmt::skip]
pub const KLEINE: &[(&str, &str, &str, &str, &str, &str)] = &[
    // 0 The cock and the steward.
    ("Der Hahn hat Wendelins Mütze auf.", "Der Hahn trägt die Mütze vom Vogt und da liegt ein Ei drin. Seit wann legt ein Hahn?", "",
        "Mütze zurückbringen|Das Ei essen", "Die Mütze ist samt Ei zurück beim Vogt.|{n} hat das Ei aus der Mütze gegessen, bevor der Hahn etwas merken konnte.", "{n} hat das Ei zurückgelegt und ist gespannt, was der Vogt dazu sagt."),
    // 1 The cock was soup.
    ("Alle haben verschlafen", "Seit der Hahn Suppe ist, verschlafen wir alle. Wer kräht jetzt?", "",
        "Kauf einen neuen Hahn|Dann krähst du", "Der neue Hahn übt schon für morgen früh.|{n} weckt das Dorf jetzt selbst, pünktlich um halb vier.", "Ohne Hahn verschläft {n} auch weiterhin den Morgen."),
    // 2 The cock that stayed.
    ("{n} hört wegen des Käses in den Ohren nichts.", "Ich hör nichts mehr, seit ich mir wegen des Hahns Käse in die Ohren gesteckt hab!", "Es war mein Käse.",
        "Käse herausholen|Laut zurückrufen", "Seit der Käse raus ist, kann {n} endlich wieder hören.|Ihr braucht gar nicht mehr so laut zu rufen, man hört euch ja bis ans andere Ende vom Tal!", "{n} lässt den Käse lieber in den Ohren und fragt weiter bei jedem Wort nach."),
    // 3 The fence.
    ("{n} und {a} streiten um einen Schuhbreit Land am Zaun.", "Der Zaun stand gestern einen Schuh weiter drüben. Ich hab nachgemessen, mit dem Schuh.", "Wenn der Zaun noch richtig steht, muss wohl dein Schuh gewachsen sein.",
        "Zaun zurücksetzen|Zweiten Zaun bauen", "Jetzt passt der Schuh wieder genau bis an den Zaun.|Zwischen den beiden Zäunen hat sich ein Huhn häuslich eingerichtet.", "{n} glaubt allmählich, dass der Schuh gewachsen ist, weil der Zaun noch genauso steht wie vorher."),
    // 4 The ladder.
    ("{n} möchte die verliehene Leiter zurück.", "{a} hat meine Leiter schon so viele Winter, dass ich gar nicht mehr weiß, wann ich sie verliehen hab.", "Die gehört längst zur Familie.",
        "{a} gibt sie zurück|Kauf dir eine neue", "{a} hat die Leiter endlich wieder zurückgebracht.|Kaum hat {n} eine neue Leiter, wirft {a} auch schon ein Auge darauf.", "Die Leiter bleibt bei {a} und {n} kommt nicht mehr durchs Dachfenster ins Haus."),
    // 5 One shoe.
    ("{n} hat am Brunnen einen einzelnen Schuh gefunden.", "Der linke Schuh hier passt mir! Hat wer den rechten gesehen?", "",
        "Such den rechten|Hüpf doch", "{n} hat den rechten Schuh gefunden, am eigenen Fuß.|Wer {n} auf einem Schuh durchs Dorf hüpfen sieht, hüpft gleich mit.", "Weil der Schuh sowieso gedrückt hat, hat {n} ihn wieder an den Brunnen gelegt."),
    // 6 The pig.
    ("{n}s Schwein läuft davon.", "Mein Schwein geht in den Wald und schaut sich noch mal um. Soll ich hinterher?", "",
        "Schwein heimholen|Schwein ziehen lassen", "Das Schwein ist zurück, scheint aber noch ziemlich beleidigt mit {n} zu sein.|{n} hat dem Schwein hinterhergewinkt und es im Wald laufen lassen.", "Das Schwein kam heim und tat, als wär {n} weg gewesen."),
    // 7 The pig visits.
    ("Das Schwein ist auf Besuch", "Mein Schwein hat Besuch mitgebracht. Deck ich für zwei?", "",
        "Deck ihnen den Tisch|Grüß es schön", "Beide haben aufgegessen, obwohl dem Schwein das Besteck nicht gefallen hat.|Die beiden sind zurück im Wald und wollen zu Ostern wiederkommen.", "Die beiden Schweine haben lange auf {n} gewartet und sind dann zusammen abgezogen."),
    // 8 The mouse.
    ("{n} vermutet eine Maus im Brot.", "Im Teig war heut früh eine Maus. Jetzt ist der Teig ein Brot, aber wo ist die Maus?", "",
        "Schau ins Brot|Sag es keinem", "Die Maus hat sich im Brot satt gefressen und ist längst wieder weg.|{n} hat die ganze Backstube vor der Maus gewarnt. Man hat’s bis zum Brunnen gehört.", "{n} isst heute lieber Suppe und überlässt das Brot der Maus."),
    // 9 The beard.
    ("{n} hat noch Eintopf im Bart.", "Wenn {a} meinen Eintopf noch im Bart riechen kann, hab ich wohl beim Abwischen was übersehen.", "Ich würd den Eintopf von vorgestern überall wiedererkennen!",
        "Wasch den Bart|Iss den Bart leer", "Jetzt riecht der frisch gewaschene Bart nur noch nach Brunnenwasser.|{n} hat den Bart leer gegessen und ist satt bis übermorgen.", "{n} hebt den Rest im Bart für später auf."),
    // 10 The weather frog.
    ("{n} hat einen Frosch nach dem Wetter gefragt.", "Als ich den Frosch gefragt hab, ob es regnet, hat er gequakt. Das heißt doch bestimmt ja?", "",
        "Vorhersage aushängen|Zweiten Frosch fragen", "Wer den Frosch jetzt nach dem Wetter fragt, bekommt immer dasselbe Quaken zu hören.|Weil der zweite Frosch genauso quakt, sind sich jetzt alle sicher, wie das Wetter wird.", "Als der Frosch baden geht, ist sich {n} sicher, dass es regnen wird."),
    // 11 The wish.
    ("{n} will einen Taler aus dem Brunnen holen.", "Ich hab einen Taler in den Brunnen geworfen und mir den Taler zurückgewünscht. Es klappt nicht!", "",
        "Noch einen Taler geben|Taler herausfischen", "Der zweite Taler liegt im Brunnen neben dem ersten.|Der Taler bleibt im Brunnen, dafür hat {n} jetzt einen Frosch.", "{n} wartet noch immer auf den Taler aus dem Brunnen und den versprochenen Pudding."),
    // 12 The carved steward.
    ("{a} hat den hölzernen Vogt verheizt, den {n} geschnitzt hat.", "Drei Wochen hab ich den Vogt aus Eiche geschnitzt. Jetzt hat {a} ihn verheizt!", "Die Nase hab ich noch erkannt.",
        "Schnitz ihn noch mal|Schnitz lieber {a}", "Beim Schnitzen des hölzernen Vogts ist ein ganzer Ast als Nase stehen geblieben.|Seit {n} eine Figur von {a} geschnitzt hat, bleibt der Ofen lieber kalt.", "{n} versucht sich jetzt an Stein und braucht dafür noch eine ganze Weile."),
    // 13 The egg.
    ("{n} fordert von {a} ein geliehenes Ei zurück.", "Wenn ich das Ei, das mir {a} seit Ostern schuldet, ausgebrütet hätte, hätt ich längst ein Huhn!", "Woher sollt ich denn beim Essen wissen, was aus dem Ei noch alles geworden wär?",
        "Huhn zurückgeben|Ei zurückgeben", "{n} wartet schon gespannt auf das erste Ei vom neuen Huhn.|{n} hat das geliehene Ei hart gekocht zurückbekommen.", "{a} schuldet {n} immer noch ein Ei und nächstes Jahr womöglich schon zwei Hühner."),
    // 14 The tooth.
    ("{n} hat einen lockeren Zahn an der Tür festgebunden.", "Mein Wackelzahn hängt an der Türklinke. Macht einer die Tür zu, bevor ich’s mir anders überlege?", "Ich würd die Tür ja zumachen, aber ausgerechnet jetzt klemmt sie!",
        "Tür zu!|Sing dem Zahn was vor", "Der Zahn hängt jetzt an der Klinke und der Mund ist ihn endlich los.|{n} singt so laut gegen die Zahnschmerzen an, dass {a} jetzt auch die Zähne wehtun.", "{n} hat sich losgebunden und den Zahn an der Tür hängen lassen."),
    // 15 Granny.
    ("{n} glaubt, dass der Mond Warzen verursacht.", "Oma sagt, bei Vollmond kommen die Warzen. Sie hat aber gar keinen Spiegel.", "Verrat ihr bloß nichts davon!",
        "Behalt es für dich|Schenk ihr einen Spiegel", "{n} sagt nichts über die Warzen und zeigt bloß auf den Mond.|Drinnen hört man Oma lachen, seit sie den Spiegel gefunden hat.", "Natürlich hat Oma wieder jedes Wort mitbekommen."),
    // 16 The hat.
    ("{n}s Hut ist unterwegs", "Mein Hut ist weggeflogen! Er war neu, jedenfalls für meinen Vater damals.", "Ich find ja, dem Baum steht der Hut sogar besser.",
        "Hinterherlaufen|Fliegen lassen", "{n} hat den Hut wieder, aber der Baum hat ihn ganz schön ausgeleiert.|Der Hut fliegt frei und {n} trägt jetzt einen Topf.", "Seit der Wind den Hut mitgenommen hat, grüßt {n} mit der flachen Hand."),
    // 17 The cabbage.
    ("{n} hat den größten Kohl im Beet Vogt genannt.", "Verratet dem Vogt bloß nicht, dass ich den dicksten Kohl nach ihm benannt hab!", "",
        "Zeig ihn allen|Ernten", "Alle haben den Kohl namens Vogt bestaunt. Der echte Vogt weiß noch nichts vom Namen.|Der Kohl mit dem Namen Vogt ist wohlbehalten im Lager angekommen.", "Der Kohl namens Vogt darf im Beet noch ein bisschen dicker werden."),
    // 18 The snails.
    ("Am Brunnen kannst du auf ein Schneckenrennen wetten.", "Auf welche Schnecke wettet Ihr, Blitz oder Morgen? Blitz macht sich seit gestern warm.", "Meine Schnecke heißt Morgen und ich wette, die gewinnt!",
        "Auf Blitz wetten|Auf Morgen wetten|Rennen absagen", "Blitz gewinnt das Schneckenrennen um ein Fühlerhorn und bringt dir 2 Taler ein.|Blitz ist umgedreht und dein Einsatz ist weg. Die Schnecke hatte wohl was vergessen.|Deine Schnecke Morgen hat gewonnen und du bekommst die 2 Taler sogar noch heute!|Weil die Schnecke Morgen zu spät ankommt, verlierst du deinen Einsatz.|Während {n} und {a} wieder arbeiten, machen die Schnecken das Rennen unter sich aus.", "Das Rennen fällt aus, auch wenn die Schnecken noch unterwegs sind."),
    // 19 The hole in the bucket.
    ("Der Eimer von {n} hat ein Loch.", "Soll ich einen neuen Eimer kaufen oder kann ich meinen Daumen heute im Loch stecken lassen?", "Ich sag seit Jahren: Kauf einen Topf.",
        "Kauf einen Eimer|Halt den Daumen rein", "{n} vermisst beim neuen Eimer fast schon das vertraute Tropfen.|Solange {n} den Daumen ins Loch hält, bleibt der Eimer dicht.", "{n} rennt jetzt mit dem Eimer heim, damit unterwegs nicht alles rausläuft."),
    // 20 The song.
    ("{n} hält sich wegen des Gesangs von {a} die Ohren zu.", "Ich hör den ganzen Tag nur noch Schnittlauch, weil {a} ein Lied mit genau einem Wort singt!", "Soll ich dir mein Lied vom Schnittlauch noch mal vorsingen?",
        "Sing doch mit|Ein neues Wort, bitte", "Jetzt singen beide „Schnittlauch“, sogar zweistimmig.|{a} hat das Lied geändert und singt jetzt „Schnittlauchs“.", "Obwohl {n} nur ganz leise mitgesummt hat, hat {a} es gehört."),
    // 21 The apples.
    ("{n} und {a} wissen nicht, wie sie drei Äpfel teilen sollen.", "Wie sollen wir denn zu zweit drei Äpfel gerecht aufteilen?", "Wenn’s hilft, ess ich heut gern für zwei!",
        "Dem Vogt geben|Um den Apfel laufen", "Nach langem Überlegen hat der Vogt den dritten Apfel selbst gegessen.|{n} war schneller und hat den dritten Apfel bekommen, für {a} blieb nur der Stiel.", "Sie haben so lange geteilt, bis aus den Äpfeln Mus wurde."),
    // 22 The bees.
    ("{n} traut sich kaum zu atmen, weil auf dem Kopf von {a} ein ganzer Bienenschwarm sitzt.", "Auf dem Kopf von {a} sitzt ein ganzes Bienenvolk samt Königin!", "Ich hab mich schon gewundert, warum es beim Nachdenken so summt.",
        "Kopf unter Wasser!|Stillhalten", "Sobald {a} am Brunnen ankam, sind die Bienen davongeflogen.|Seit die Bienen weg sind, hat {a} endlich wieder Ruhe im Kopf.", "{a} wartet, bis die Bienen abziehen, und grüßt nur noch mit den Augen."),
    // 23 The puddle.
    ("Vor {n}s Tür ist ein See", "In der Pfütze ist mein Schemel verschwunden. Und heut früh hat er geblubbert.", "",
        "Grabt ihn aus|Warte auf Ebbe", "{n} hat zwei Schemel aus der Pfütze geholt, obwohl nur einer fehlte.|{n} wartet noch immer darauf, dass in der Pfütze endlich Ebbe ist.", "Um die Pfütze zu umgehen, steigt {n} jetzt hinten aus dem Fenster."),
    // 24 The snowman.
    ("Der Schneemann schaut so streng", "Der Schneemann soll aussehen wie der Vogt. Nach dem Bauch war der Schnee alle.", "Dem Vogt reicht das.",
        "Kopf ergänzen|Ohne Kopf lassen", "Der Schneemann hat jetzt einen noch größeren Kopf als der Vogt.|Ohne Kopf sieht der Schneemann eigentlich ganz freundlich aus.", "Der Vogt hat den Schneemann gegrüßt und wartet noch auf Antwort."),
    // 25 The snowball.
    ("{a} hat einen Schneeball durch den Kamin geworfen.", "{a} hat aus dreißig Schritt einen Schneeball durch unseren Kamin genau in die Suppe geworfen!", "Das waren doch mindestens vierzig Schritt!",
        "Wirf zurück|Vertragt euch", "Beim Schneeballwerfen steht’s unentschieden und die Suppe ist inzwischen kalt.|Die beiden haben sich vertragen und {a} zeigt {n} jetzt den Wurf.", "Seit {n} den Kamin zugedeckt hat, kratzt der Rauch im Hals."),
    // 26 The pot is spent.
    ("{n} hat das Geld aus dem Münztopf ausgegeben.", "Ich hab das ganze Geld aus dem Münztopf für einen Hut ausgegeben, weil der Topf so kahl aussah.", "",
        "Hier, für die Feder|Tanz mit dem Hut", "Jetzt schmückt sogar eine Feder den Hut auf dem Topf.|Beim Tanzen mit dem Topf lässt {n} sich lieber führen.", "Keiner traut sich, {n} zu sagen, dass der Hut dem Topf besser steht."),
    // 27 The lid.
    ("{n} hat nur den Deckel vom Münztopf behalten.", "Vom Fund durfte ich bloß den Deckel behalten und jetzt passt der auf keinen einzigen Topf!", "",
        "Behalt ihn als Schild|Wein ruhig", "{n} trägt den Deckel wie einen Schild und kann das Geld daran noch riechen.|{n} hat fast den ganzen Deckel mit Tränen gefüllt.", "{n} sucht für den Deckel einen Topf, der auch zum Heiraten taugt."),
    // 28 Half and half.
    ("{a} möchte einen Teil von {n}s Münzen.", "Die Hälfte der Münzen gehört mir und {a} will davon wieder die Hälfte. Wo hört das auf?", "Bei mir.",
        "Grab nach einem zweiten|Gib {a} die Hälfte", "{n} ist stolz auf das schöne Loch, auch wenn kein zweiter Topf darin lag.|{n} hat die Hälfte der Hälfte an {a} abgegeben. Zum Glück ist noch was übrig.", "Die beiden sind immer noch am Teilen, weil einer jedes Mal von vorn zu zählen anfängt."),
    // 29 The captain.
    ("Humpel sucht eine Aufgabe als Wache.", "Wenn Ihr mich braucht, steh ich gern am Brunnen Wache. Soll ich gleich anfangen?", "",
        "Bewach den Brunnen|Schreib dem Feind", "Jetzt passt jemand auf den Brunnen auf, damit er bloß nicht wegläuft.|Humpel hat dem Feind einen freundlichen Brief im Wald hinterlassen.", "Seit Humpel sich selbst zum General befördert hat, grüßt er besonders feierlich."),
    // 30 Lost on purpose.
    ("{n} will sich noch einmal suchen lassen.", "Ich will mich noch mal verlaufen und hab schon Essen dabei. Ruft Ihr wieder so laut?", "Wir haben vier Stunden gerufen!",
        "Eine Stunde erlauben|Im Dorf bleiben", "{n} ist mit vollem Bauch wieder nach Hause gekommen.|{n} hat sich im Beet verlaufen, zweimal um den Kohl.", "{n} war zurück, bevor jemand mit der Suche anfing. So macht Verlaufen keinen Spaß."),
    // 31 Talks asleep.
    ("{a} redet nachts im Schlaf mit einem Schaf.", "Seit der Hochzeit redet {a} im Schlaf mit dem Schaf. Ich glaub, ich komm nicht gut weg.", "Mit dem Schaf? Hat es was gesagt?",
        "Frag das Schaf|Antworte als Schaf", "Auf die Frage von {n} antwortet das Schaf nur mit einem langen Blick.|Kaum hat {n} geblökt, hat {a} auch schon Ja gesagt.", "{n} hört nachts nur noch mit einem Ohr zu. Das andere will’s nicht wissen."),
    // 32 The ribbon.
    ("{n} vermisst den Schnürsenkel, den {a} als Siegerband trägt.", "{a} trägt meinen Schnürsenkel als Siegerband! Ich verlier den Schuh und alle klatschen.", "Der Knoten war meiner.",
        "Hol ihn dir|Kauf zwei neue", "{n} hat den Schnürsenkel zurück, aber der Sieg bleibt bei {a}.|Mit den neuen Senkeln hat {n} auch was gewonnen, nämlich Halt.", "{n} hat den Schuh aus Versehen von innen festgenagelt."),
    // 33 Since the bucket.
    ("{n} beschwert sich über das Wecken mit Wasser.", "Seit dem Eimer Wasser schlaf ich mit Hut und einem offenen Auge. Wo beschwer ich mich?", "",
        "Beim Eimer|Beim Vogt, der war es", "{n} hat dem leeren Eimer gründlich die Meinung gesagt.|Inzwischen glaubt {n}, dass der Vogt an allem schuld ist.", "{n} schläft weiter mit Hut und behält den Eimer im Auge."),
    // 34 The tree groans.
    ("Ein Baum hat gestöhnt", "Wie kann der Baum denn schon stöhnen, wenn ich noch gar nicht angefangen hab?", "",
        "Verbeug dich und hack|Red mit ihm", "Das Stöhnen kam wohl doch vom Rücken von {n} und der Baum war unschuldig.|Nach dem Gespräch mit dem Baum hat {n} viel Verständnis für dessen schwere Kindheit.", "{n} hackt jetzt nur noch Bäume, die nichts sagen"),
    // 35 The fish.
    ("Ein Fisch hat gezwinkert", "Der Fisch hat mir zugezwinkert. Wie macht der das ohne Lider?", "",
        "Fang ihn!|Zwinker zurück", "Von den drei Fischen, die {n} gefangen hat, konnte nur einer zwinkern.|Beim Davonschwimmen hat der Fisch zum Abschied noch mal gezwinkert.|Jedes Mal, wenn {n} zwinkert, scheint der ganze See zurückzuzwinkern.", "{n} ließ den Fisch in Ruhe und sah den ganzen Tag höflich weg."),
    // 36 The plank.
    ("{n} hat ein Brett zu kurz gesägt.", "Dreimal hab ich es abgesägt, und es ist immer noch zu kurz!", "",
        "Säg am anderen Ende|Verkauf es als Löffel", "Jetzt ist das Brett an beiden Enden zu kurz.|Der neue Löffel für den Vogt ist so groß geworden, dass er durch keine Tür passt.", "Für den Ofen war das Brett von {n} gerade lang genug."),
    // 37 The scarecrow.
    ("Die Vogelscheuche lockt Krähen an.", "Die Krähen finden meine Vogelscheuche so dünn, dass sie ihr jetzt Futter bringen!", "Mir haben sie noch nie was gebracht.",
        "Stell dich daneben|Mach ihr ein böses Gesicht", "Zum ersten Mal haben die Krähen auch {n} zwei Körner abgegeben.|Seit die Vogelscheuche so mürrisch schaut wie {a} am frühen Morgen, bleiben die Krähen weg.", "Die Krähen haben die Vogelscheuche so gut gefüttert, dass sie jetzt dicker ist als {n}."),
    // 38 The stone.
    ("Ein Stein hat ein Gesicht", "Der Stein sieht aus wie meine Schwiegermutter. Ich hab mich schon entschuldigt.", "",
        "Dreh ihn um|Stell ihn vor die Tür", "Dreht man den Stein um, schaut einen der Schwiegervater an.|Seit der Stein vor der Tür von {n} steht, hat sich kein Einbrecher mehr blicken lassen.", "{n} hat den Stein gegrüßt und haut woanders weiter."),
    // 39 The barber.
    ("Der Topf sitzt auf {a}s Kopf fest.", "Zum Haareschneiden hab ich {a} einen Topf aufgesetzt. Jetzt krieg ich ihn nicht mehr runter!", "Warum ist es hier drin so dunkel?",
        "Topf abziehen|Topf auflassen", "Als der Topf endlich vom Kopf von {a} rutschte, hat man das Ploppen im ganzen Dorf gehört.|{a} tanzt mit dem Topf, weil es dabei so schön scheppert.", "Seit der Topf auf dem Kopf von {a} feststeckt, klingt alles doppelt so laut."),
    // 40 The ghost.
    ("{n} hört ein Heulen an der Burg.", "Erst dachte ich, da heult der Wind an der Burg, aber dann hat der Wind „Autsch“ gerufen!", "",
        "Einer klopft mal an|Sag huuu zurück", "Der Vogt hat im Dunkeln die Truhe gefunden, mit dem Zeh.|Als der Wind im Dunkeln zu lachen anfing, ist {n} nach Hause gerannt wie noch nie.", "An der Burg hat’s noch mal „Autsch“ gemacht. Dann kam ein Wort, das der Wind nicht kennt."),
    // 41 The moon in the well.
    ("Der Mond ist in den Brunnen gefallen", "Der Mond ist in den Brunnen gefallen! Einer muss ihn rausholen, sonst ist morgen kein Vollmond!", "",
        "Schöpf ihn raus|Lass ihn baden", "{n} ist mächtig stolz, den Mond aus dem Brunnen zurück an den Himmel geschöpft zu haben.|Damit der Mond in Ruhe baden kann, hat {n} sich höflich umgedreht.", "Als eine Wolke den Mond verdeckte, konnte {n} ihn auch im Brunnen nicht mehr sehen."),
    // 42 The wrong window.
    ("{n} singt ein Liebeslied vor dem Lager.", "Seit drei Wochen sing ich unter diesem Fenster. Sie muss sehr schüchtern sein, sie sagt nie was.", "",
        "Tiefer singen|Auf das Lager hinweisen", "Von dem ganzen Ständchen hat bloß der Kohl im Lager etwas mitbekommen.|Jetzt singt {n} zwar vor einem Wohnhaus, aber immer noch unter dem falschen Fenster.", "{n} wartet noch auf eine Antwort auf den Heiratsantrag an den Kohl."),
    // 43 Under the bed.
    ("Unter {n}s Bett atmet einer", "Wenn dieser Bruno weiter unter meinem Bett schlafen will, möcht ich langsam Miete von ihm haben!", "Ich hoffe doch sehr, dass da bloß der Hund unterm Bett liegt.",
        "Seht unters Bett|Er soll Miete zahlen", "Unter dem Bett lag tatsächlich nur der Hund, der jetzt auf Bruno hört.|Hund Bruno hat die Miete mit einem Knochen bezahlt.", "Bruno hat sich unter dem Bett die Seite an der Wand ausgesucht und darf bleiben."),
    // 44 The missing star.
    ("{n} vermisst beim Zählen einen Stern.", "Könnt Ihr mal mit mir die Sterne zählen? Ich bin fast sicher, dass gestern noch einer mehr da war.", "",
        "Zähl noch mal|Weck den Vogt", "Endlich ist der vermisste Stern hinter dem Schornstein wieder aufgetaucht.|Vorsichtshalber hat der Vogt nachgesehen, ob er den Stern wirklich nicht hat.", "{n} ist beim Sternezählen eingeschlafen, irgendwo bei „sehr viele“."),
    // 45 The stomach.
    ("{n} hat nachts Hunger und bittet um Fisch.", "Ich bin vor Hunger aufgewacht. Darf ich etwas Fisch aus dem Lager holen?", "",
        "Fisch geben|Bis zum Frühstück warten", "{n} hat Fisch gegessen und schläft wieder.|{n} muss mit dem Essen noch warten.", "{n} hat keinen Fisch bekommen."),
    // 46 The washing.
    ("{n} wäscht im Dunkeln", "Wenn ich die Flecken nachts nicht mehr seh, sind sie doch eigentlich weg, oder?", "",
        "Klar, alles sauber|Zeig das bei Tag", "Erst als das Hemd sauber war, fiel {n} auf, dass es jemand anderem gehörte.|{n} will die Flecken morgen bei Tageslicht noch einmal auswaschen.", "{n} schrubbt immer noch an denselben hartnäckigen Flecken."),
    // 47 The fox.
    ("{n} hat einen Fuchs beim Lesen erwischt.", "Als ich um die Ecke kam, hat der Fuchs doch tatsächlich so getan, als würde er lesen!", "",
        "Verjag ihn|Frag, was er liest", "Bevor der Fuchs weglief, hat er noch ein Eselsohr in die Seite gemacht.|Der Fuchs liest ein Buch über Hühner, sagt {n}.", "Der Fuchs liest weiter, weil er unbedingt wissen will, wie die Geschichte ausgeht."),
    // 48 The snoring.
    ("Das Schnarchen hält {n} wach.", "Ich könnt bei dem Schnarchen ja einschlafen, wenn der eine nicht immer aus dem Takt käme!", "Chrrr ... chrrr ... und.",
        "Weck den Letzten|Mach Musik dazu", "Statt zu schnarchen erzählt {a} jetzt, warum es mit dem Schlafen nicht klappt.|{n} spielt auf der Flöte so gut zum Schnarchen mit, dass es fast wie Musik klingt.", "{n} schläft jetzt auch und schnarcht prompt aus dem Takt."),
    // 49 The letter.
    ("{n} hat einen Liebesbrief mit einem gemalten Huhn gefunden.", "Auf meinem Liebesbrief ist bloß ein Huhn, aber so lieb hat mich noch nie eins angeschaut!", "Du sollst doch mich auf dem Brief erkennen und kein Huhn!",
        "Bring ihn zurück|Mal eins zurück", "Beim Anblick des gemalten Huhns ist {a} bis zum Hals rot geworden.|Den Hahn, den {n} gemalt hat, hat {a} gleich übers Bett gehängt.", "{n} hat den Brief mit dem Huhn zum Schlafen unters Kissen gelegt."),
    // 50 The dream of fire.
    ("{n} hat von Feuer geträumt und schnuppert jetzt an jeder Tür.", "Ich hab geträumt, es brennt, und riech jetzt an jeder Tür. Drei Häuser hab ich noch.", "",
        "Weitersuchen|Das Hemd raucht nicht", "Auf der Suche nach dem Brand hat {n} bloß den Duft von Zwiebeln entdeckt.|{n} stellt den Eimer sicherheitshalber ans Bett und tritt hinein.", "Auf der Suche nach Rauch ist {n} mit der Nase an der letzten Tür eingeschlafen."),
    // 51 The spoon.
    ("{n} kann sich nach dem Bücken nicht mehr aufrichten.", "Seit ich mich nach dem Löffel gebückt hab, komm ich nicht mehr hoch. Könnt Ihr mir mal helfen?", "",
        "Zieht {n} hoch!|Dann iss da unten", "{n} steht wieder auf den Beinen und lässt den Löffel lieber liegen.|{n} isst jetzt auf dem Boden und die Katze schaut bei jedem Bissen zu.", "{n} hat sich von allein wieder aufgerichtet. Den Löffel hebt jetzt jemand anders auf."),
    // 52 The glow-worm.
    ("{n} hat ein Glühwürmchen im Glas.", "Mein Glühwürmchen heißt Kerze und blinkt, wenn ich lüge. Soll ich’s beim Vogt versuchen?", "",
        "Lass es fliegen|Frag damit den Vogt", "Seit {n} das Glühwürmchen freigelassen hat, trauen sich alle wieder zu flunkern.|Als {n} den Vogt gefragt hat, ob er arbeitet, hat das Glühwürmchen den ganzen Platz erhellt.", "Weil {n} so lange geschwiegen hat, blieb das Glühwürmchen dunkel."),
    // 53 The lake burps.
    ("Der See hat gerülpst", "Habt Ihr auch gehört, wie laut da eben was im See gerülpst hat?", "",
        "Rülps zurück|Sag Gesundheit", "Seit {n} genauso laut geantwortet hat, hört man vom See nichts mehr.|Der See hat ein Danke zurückgeblubbert.", "{n} hört am See nichts mehr, aber der Geruch ist noch da."),
    // 54 The dream about the steward.
    ("{n} hat vom Vogt als Pferd geträumt.", "Ich hab tatsächlich geträumt, unser Vogt wär ein Pferd und hätte den ganzen Tag ohne Pause gearbeitet!", "",
        "Erzähl es allen|Sag es ihm nicht", "Seit {n} allen vom Vogt als Pferd erzählt hat, liegt ein Apfel für ihn bereit.|{n} sagt nichts und wiehert bloß, wenn der Vogt kommt.", "Als {n} es dem Vogt erzählt hat, wollte der unbedingt wissen, ob er wenigstens schnell war."),
    // 55 The sock.
    ("Es fehlt ein linker Socken", "Mein linker Socken ist weg und {a} trägt heute zwei übereinander. Das fällt doch auf!", "Mir war an beiden Füßen kalt.",
        "Tanz den Fuß warm|Socken her!", "{n} tanzt sich den Fuß warm und {a} klatscht mit den Socken dazu.|Jetzt hat {n} wieder zwei Socken, nur passen beide an den rechten Fuß.", "Aus der Ferne sieht der angemalte Fuß von {n} fast so aus wie mit Socke."),
    // 56 The hen.
    ("Ein Huhn grüßt nicht mehr", "Seit es gestern Ei gab, schaut mich das Huhn nicht mehr an. Soll ich mich entschuldigen?", "",
        "Entschuldige dich|Ei ist Ei", "Vielleicht hat das Huhn zur Entschuldigung genickt, vielleicht wollte es aber auch nur picken.|Jetzt schauen auch die anderen Hühner weg.", "Das Huhn schaut weiter weg und {n} tut’s ihm gleich."),
    // 57 Both woke the cock.
    ("{n} und {a} haben den Hahn zu früh geweckt.", "{a} und ich waren heute vor dem Hahn wach und haben ihn aus dem Schlaf gerissen!", "Ich stand doch schon vor dir hier, du hast mich bloß nicht gehört!",
        "Zurück auf Anfang|Trinkt was drauf", "Die beiden sind noch mal aufgestanden, aber diesmal hat {a} geschummelt.|{n} und {a} stoßen schon beim Frühstück auf den neuen Morgen an.", "Morgen darf der Hahn zur Belohnung mal ausschlafen."),
    // 58 The hungry ghost.
    ("Am Lager spukt es", "Der hungrige Geist in unserem Lager hört sich verdächtig nach meinem Schwager an.", "",
        "Ruf den Geist beim Namen|Wasser gegen Geister!", "Jetzt hat der Schwager zugegeben, dass er der Geist im Lager war.|Der Guss galt dem Geist, getroffen hat er {n}.", "Der Geist hat sich satt gegessen und ist die zwei Häuser bis nach Hause gelaufen."),
    // 59 The stool.
    ("{n} hat einen Schemel mit fünf Beinen gebaut.", "Ich hab meinem neuen Schemel gleich ein Bein mehr gegönnt, falls mal eins abbricht.", "Ich setz mich erst, wenn {n} gesessen hat.",
        "Bau noch einen|Schenk ihn {a}", "Ausgerechnet der zweite Schemel, den {n} mit vier Beinen gebaut hat, wackelt.|{a} hat sich auf den neuen Schemel gesetzt und bisher hält er.", "Schon beim ersten Probesitzen hat {n} das Ersatzbein gebraucht."),
    // 60 Who greets first.
    ("{n} und {a} warten darauf, dass der andere zuerst grüßt.", "Seit vorgestern warten {a} und ich darauf, dass der andere zuerst grüßt. Wer soll denn anfangen?", "Ich hab dir doch zugenickt, jedenfalls hab ich’s mir ganz fest vorgenommen.",
        "Gleichzeitig grüßen|Lauter grüßen", "Weil {a} zuerst gegrüßt hat, kann {n} jetzt endlich zurückgrüßen.|Sie grüßen jetzt so laut, dass alle antworten", "Jetzt grüßen beide den Brunnen und hoffen, dass er den Gruß weitergibt."),
    // 61 The cat.
    ("{n} und {a} streiten darüber, wem die Katze gehört.", "Meine Katze heißt Mieze und bei {a} heißt sie Gertrud. Wo wohnt sie denn nun?", "Bei mir zu Hause rührt Gertrud jedenfalls keinen Fisch an.",
        "Die Katze wählen lassen|Den Tag aufteilen", "Die Katze wohnt jetzt beim Vogt und lässt sich mit Herr Vogt anreden.|Die Katze wohnt vormittags bei {n} und nachmittags bei {a}. Abends weiß sie von nichts.", "Die Katze frisst bei beiden und schläft bei einem Dritten."),
    // 62 The town has grown round the house.
    ("{n} findet nicht heim", "Mein Haus ist weg! Gestern stand es noch am Rand.", "Dein Haus steht noch an derselben Stelle, nur der Dorfrand ist weiter weg als früher.",
        "Zeig {n} den Weg|Häng ein Brett ans Haus", "Nach vierzig Schritten hat {n} endlich die eigene Haustür gefunden.|Seit auf dem Brett „Hier“ steht, wollen alle genau da wohnen.", "{n} hat die eigenen Nachbarn für Fremde gehalten und bei ihnen angeklopft."),
    // 63 Who goes first.
    ("Zwei kommen nicht aneinander vorbei", "Wer muss hier ausweichen? Eine Stadt hat doch Regeln, ich kenn sie bloß nicht.", "Wenn rechts vorgeht, bin ich doch dran, egal von welcher Seite ich komme!",
        "Einen Umweg machen|Tiefer verbeugen gewinnt", "{n} steht jetzt am Brunnen im Weg|{a} hat sich am tiefsten verbeugt und kommt nicht mehr hoch.", "Beide sind einander ausgewichen, auf derselben Seite."),
    // 64 A lane of one's own.
    ("{n} möchte eine Gasse nach sich benennen.", "Darf ich die Gasse {n}gasse nennen? Sie fängt bei mir an und hört bei mir auf.", "",
        "So soll sie heißen|Nenn sie nach dem Vogt", "Die {n}gasse hat ein Haus und keine Kurve|Die Sackgasse heißt jetzt Vogtgasse.", "{n} findet die neue Anschrift in der Gasse ohne Namen ganz schön unheimlich."),
    // 65 The guide.
    ("{n} bietet eine Stadtführung an.", "Für einen Taler zeig ich Euch links die Burg. Dreht Ihr Euch um, ist rechts auch die Burg!", "Dabei wohn ich schon so lange hier und hab noch nie nach rechts geschaut!",
        "Führung bezahlen|Alle mitnehmen", "Am Ende der Führung fragt {a} nach dem Ausgang.|Auf der Führung haben alle zum ersten Mal so richtig über die Burg gestaunt.", "{n} hat sich nach der eigenen Führung sogar Trinkgeld gegeben."),
    // 66 All is asleep.
    ("{n} ruft die Stunde aus", "Hört, ihr Leute! Es ist Nacht, und alles schläft!", "Bis eben hab ich tatsächlich noch geschlafen!",
        "Flüster es|Ruf was Schönes", "Jetzt flüstert {n} so leise, dass alle wach liegen und lauschen.|{n} ruft „Ich geh ins Bett!“ und bekommt Beifall aus allen Fenstern.", "{n} ist beim Ausrufen der Stunde eingeschlafen, im Stehen."),
    // 67 Crows for pigeons.
    ("{n} will den Krähen das Gurren beibringen.", "Bis wir richtige Stadttauben haben, könnten doch die Krähen schon mal das Gurren üben.", "",
        "Noch mal, mit Gurren|Lass sie gehen", "Die Krähen geben sich alle Mühe, aber ihr Gurren hört sich noch an wie Husten.|Die Krähen sind fort, wohl in eine bessere Stadt.", "{n} hat es aufgegeben, den Krähen das Gurren beizubringen."),
    // 68 A queue.
    ("Vor der Burg steht man an", "Ich steh schon ganz vorn und weiß immer noch nicht, wofür wir eigentlich anstehen. Wisst Ihr’s?", "Ich steh an, weil {n} ansteht.",
        "Brot ausgeben|Nichts verteilen", "{a} schwärmt noch von den letzten Brotlaiben. Gibt es bald wieder was?|Nach der langen Warterei muss {a} nun doch mit leeren Händen heimgehen.", "Die Schlange löst sich auf, weil selbst {n} ganz vorn nicht mehr weiß, worauf alle warten."),
    // 69 The monument.
    ("{n} steht als Denkmal vor der Burg.", "Bis wir ein richtiges Denkmal für die Stadt haben, könnt ich doch hier vorn stehen bleiben!", "",
        "Halt durch!|Schreib was drunter", "Seit die Krähe auf dem Kopf sitzt, sieht das lebende Denkmal richtig echt aus.|Am Denkmal hängt ein Schild mit der Bitte, es nicht zu füttern.", "Weil {n} nicht stillhalten konnte, wird es vorerst nichts mit dem Denkmal."),
    // 70 Number one.
    ("{n} verteilt Hausnummern", "Jedes Haus kriegt die Eins, dann streitet keiner. Machen wir für {a} eine Ausnahme?", "Ich wohn jetzt in der Nummer eins, gleich neben der anderen Nummer eins.",
        "{a} kriegt die Sieben|Lauter Einsen, fertig", "{a} hat die Sieben und sucht die anderen sechs|Weil jedes Haus die Nummer eins hat, sucht der Bote schon den ganzen Morgen nach der richtigen Tür.", "{n} hat sich bei den Hausnummern verzählt, gleich bei eins."),
    // 71 People in towns do not greet.
    ("{n} grüßt nur noch mit Hut", "Wie hoch hebt man in der Stadt den Hut zum Gruß? Bis der Arm wehtut?", "Heut früh hat {n} noch mit der Ziege geredet.",
        "Heb ihn richtig hoch|Gib {a} den Hut", "Unter dem Hut kam tatsächlich nur der Kopf von {n} zum Vorschein.|{a} hat den Hut auf und kennt {n} nicht mehr", "{n} und {a} warten beide darauf, dass der andere zuerst den Hut zum Gruß hebt."),
    // 72 The crow misses its monument.
    ("Die Krähe sucht das lebende Denkmal von {n}.", "Ich glaub, die Krähe hält mich inzwischen für einen Baum, so oft wie sie wiederkommt!", "",
        "Dann steh ihr noch mal|Sag ihr die Wahrheit", "Die Krähe sitzt wieder auf {n} und lässt sich diesmal nicht mal vom Blinzeln stören.|Die Krähe wollte bloß die Aussicht vom Denkmal genießen.", "Die Krähe hat sich den Vogt als neues Denkmal ausgesucht."),
    // 73 How many logs tonight.
    ("{n} fragt, wie viel Holz wir verheizen sollen.", "Wie stark sollen wir die nächsten zwei Tage heizen? Bei drei Scheiten zähl ich meine Zehen.", "Beim Zählen meiner Zehen bin ich bloß bis neun gekommen!",
        "Kräftig heizen|Holz sparen", "{n} freut sich auf eine warme Stube. Zwei Tage lang verheizen wir die Hälfte mehr Holz.|Zwei Tage sparen wir 40 Prozent Brennholz und {a} rückt schon näher an die Nachbarn heran.", "{n} heizt vorerst weiter wie bisher."),
    // 74 Somebody has thawed at the gate.
    ("{n} friert in der Kälte", "Ich friere, habt Ihr ein Bett für mich? Ich wär eigentlich auf dem Weg nach Süden.", "",
        "Dauerhaft aufnehmen|Für eine Nacht aufnehmen", "{n} zieht zu uns und freut sich über die erste warme Mahlzeit im Dorf.|{n} bekommt für eine Nacht ein Bett und was zu essen. Fast wär’s ein Nickerchen in der Suppe geworden.", "{n} zieht ohne Quartier weiter nach Norden. Eigentlich sollte es nach Süden gehen."),
    // 75 The ice holds.
    ("{n} fragt, ob wir lieber angeln oder übers Eis rutschen wollen.", "Mit Feuer am Ufer beißen sie schneller. Oder soll das Dorf zwei Tage lang auf dem Eis rutschen?", "",
        "Feuer zum Eisangeln anzünden|Auf dem Eis rutschen", "Zwei Tage lang hilft uns das Feuer am Ufer beim Eisangeln.|{n} zeigt dem ganzen Dorf, wie man übers Eis rutscht, und zwei Tage lang machen alle mit.", "Ohne Feuer am Ufer hüpft {n} vor Kälte von einem Fuß auf den anderen."),
    // 76 The purse is empty, and the tax is due.
    ("{n} kann die Steuer nicht bezahlen.", "Ihr wart jetzt schon zweimal wegen der Steuer bei uns, und unser Beutel ist immer noch leer. Was machen wir denn jetzt?", "",
        "Die Schuld erlassen|Mehr Zeit geben|Trotzdem eintreiben", "{n} schuldet Euch nichts mehr und erzählt es schon im ganzen Dorf.|{n} hat acht Tage mehr Zeit und will bis dahin alles zusammenhaben.|{n} hat das letzte Geld hergegeben und ist weinend nach Hause gegangen.", "{n} hat vergeblich auf Eure Antwort gewartet und bleibt die Steuer weiter schuldig."),
];

/// Scenes of the night, in the order of szene.rs: the slip, what is on the mind of the first, and of the second; and again.
#[rustfmt::skip]
pub const SZENEN: &[[(&str, &str, &str); 2]] = &[
    [("{n} und {a} schleichen sich auf ein paar ruhige Minuten davon.", "Komm, solange die Kinder schlafen, haben wir ein bisschen Zeit für uns.", "Aber sei schön leise, sonst wollen sie gleich mitkommen."),
     ("Ein Ehepaar trifft sich am Brunnen wie vor der Hochzeit.", "Weißt du noch, wie weit wir früher zum Küssen in den Wald gelaufen sind?", "So weit tragen mich meine Schuhe nicht mehr, aber zum Brunnen schaffen wir’s noch.")],
    [("{n} schimpft mit dem Ofen", "Jeden Morgen um drei muss ich dich wieder anflehen, bis du mir endlich warm wirst!", ""),
     ("In der Backstube ist schon jemand wach. Das Dorf schläft noch.", "Wenn ich so schön aufgehen würd wie der Teig, käm ich morgens leichter aus dem Bett.", "")],
    [("{n} sagt dem See guten Morgen", "Ich sag den Fischen immer erst guten Morgen, bevor ich die Angel auswerf.", ""),
     ("Am Wasser steht schon {n}", "Ausgerechnet der, der noch im Bett liegt, schwört, dass sie um die Zeit am besten beißen.", "")],
    [("{n} schleicht sich nachts aus dem Bett.", "Wenn euch jemand fragt, habt ihr bloß eine kleine Maus gehört, ja?", ""),
     ("{n} schleicht auf leisen Sohlen zum Lager.", "Ich will doch bloß nachzählen, wie viel noch da ist, wenn ich mir zwei mitnehme.", "")],
    [("{n} steht im falschen Beet", "Ich könnt schwören, dass das Beet gestern noch zu meinem Garten gehört hat.", ""),
     ("Ein Beet wächst über Nacht", "Wenn ich den Rand wieder nur einen Schuh breit verschieb, merkt’s bestimmt auch dieses Jahr keiner.", "")],
    [("{n} zählt fremden Kohl", "Wie kriegen die bloß elf Kohlköpfe hin, wenn bei uns immer nur neun wachsen?", ""),
     ("Da kniet {n} beim Nachbarn im Kohl", "Wenn ich riech, womit die ihren Kohl gießen, bleib ich lieber bei Wasser.", "")],
    [("{n} übt heimlich tanzen", "Wie soll ich denn die Drehung hinkriegen, wenn mir dauernd das Huhn vor die Füße läuft?", ""),
     ("Da tanzt einer ganz allein", "Ich will beim nächsten Fest endlich mal tanzen können, ohne dass jemand nach dem Bader ruft.", "")],
    [("Die Wache hat einen Igel gestellt.", "Bleib doch mal stehen und sag mir deinen Namen, du kleiner Stachelkerl!", ""),
     ("Die Wache verhört einen Igel", "Jetzt rollt er sich auch noch ein, dabei hab ich bloß gefragt, was er hier macht!", "")],
    [("{n} zeigt {a} den Mond", "Siehst du den großen gelben Mond da oben? Den hab ich ganz allein gefunden!", "Dann leg ihn bitte wieder zurück, wir müssen jetzt ins Bett."),
     ("{n} kennt für jeden Stern einen Namen und erfindet die übrigen.", "Wenn ich mir einen Stern nicht merken kann, nenn ich ihn Klaus. Da oben sind schon ganz viele Kläuse.", "Und welcher davon schläft jetzt gleich?")],
    [("{n} zieht zum Schlafen nach draußen, weil {a} schnarcht.", "Wenn {a} drinnen einen ganzen Wald umsägt, schlaf ich lieber hier auf dem harten Boden.", "Ich schnarche doch gar nicht, ich hätt’s ja sonst gehört."),
     ("{n} hat das Kissen mit nach draußen genommen, damit wenigstens das Schnarchen drinnen bleibt.", "Ich schlaf heut bei den Schnecken, die sind leiser und lassen mir mehr von der Decke.", "Dann kann ich mich ja endlich mal ausstrecken.")],
    [("{n} und {a} trinken auf den, der die Zeche zahlt.", "Auf den, der heute zahlt! Wo ist der eigentlich?", "Der schlaue Hund hat sich schon nach Hause geschlichen, bevor die Rechnung kommt."),
     ("Zwei stoßen noch einmal an", "Das hier ist jetzt aber wirklich mein letztes Bier, auch wenn ich das beim vorigen schon gesagt hab.", "Unter Freunden zählt man doch die Krüge nicht mit.")],
    [("{n} läuft vor dem eigenen Schatten davon.", "Das Ding ist genauso groß wie ich und macht alles nach, wie krieg ich das bloß vom Bein ab?", ""),
     ("{n} rennt und der eigene Schatten holt auf.", "Jetzt steht mein Schatten schon vor der Tür und lässt mich nicht rein!", "")],
    [("{n} holt Wasser im Hemd", "Ich wollt doch bloß schnell Wasser holen, bevor mich die Nachbarin im Hemd sieht.", ""),
     ("Am Brunnen holt jemand im Nachthemd Wasser. Die Nachbarn sind schon wach.", "Ich hätt zum Wasserholen doch lieber noch eine Hose anziehen sollen.", "")],
    [("{n} kommt spät nach Hause.", "Ich wollte wirklich nur kurz fort, aber dann war der ganze Nachmittag so schnell vorbei.", "Wer ist da? Ich kenn keinen, der so spät kommt."),
     ("{n} klopft daheim an", "Lass mich doch rein, ich hab bei jedem Krug an dich gedacht!", "Dann denk draußen weiter.")],
    [("{n} singt unter einem Fenster", "Bestimmt macht sie gleich das Fenster auf, wenn ich noch eine Strophe singe.", "Das Lied kenn ich schon, wo hab ich denn bloß den Eimer hingestellt?"),
     ("{n} singt so laut für {a}, dass die ganze Nachbarschaft das Ständchen hört.", "Bei der zweiten Strophe schmelzen sie alle.", "Schmelzen? Kann er haben.")],
    [("{n} hämmert noch mitten in der Nacht.", "Ich wollte doch bloß den einen Nagel einschlagen und jetzt verbiegt sich schon der zweite!", "Kannst du damit bitte bis morgen warten? Wir wollen schlafen!"),
     ("{n} versucht nachts ganz leise zu hämmern.", "Leise hämmern dauert doppelt so lang.", "Gib mir mal den Hammer, dann zeig ich dir, wie leise der sein kann.")],
    [("{n} und {a} rennen um die Wette", "Wer verliert, füttert morgen die Schweine!", "Warte! Ich war noch bei Achtung!"),
     ("Zwei Erwachsene rennen zum Brunnen", "Ich bin nur so schnell, weil ich nicht bremsen kann.", "Das gilt nicht, ich musste mitten im Rennen niesen!")],
    [("{n} weckt den Hahn", "Na, wie gefällt dir das, wenn dir einer so früh ins Ohr kräht?", ""),
     ("Heute kräht {n} zuerst", "Nach drei Jahren darf ich doch auch mal den Hahn aus dem Schlaf holen.", "")],
    [("{n} fegt vor fremder Tür", "Wenn ich hier schon für die Nachbarn fege, sollen sie morgen auch erfahren, wer’s war.", ""),
     ("{n} fegt im Dunkeln vor der Tür der Nachbarn.", "Vor meiner Tür bin ich fertig, jetzt sieht man erst richtig, wie viel hier noch zu fegen ist.", "")],
    [("{n} und {a} nehmen zum dritten Mal Abschied.", "Eigentlich wollt ich schon längst im Bett sein, aber eins muss ich dir noch erzählen.", "Jetzt bin ich aber neugierig, was hast du denn noch auf dem Herzen?"),
     ("Keiner geht zuerst", "Geh du zuerst, sonst redest du über mich.", "Ich red auch, wenn du dabei bist.")],
    [("{n} sucht die Laterne", "Halt mir mal kurz das hier, ich brauch beide Hände, um die Laterne zu suchen.", ""),
     ("{n} sucht mit der Laterne nach den eigenen Spuren.", "Die Fußspuren hier kenn ich doch, jetzt bin ich im Kreis gelaufen!", "")],
    [("{n} und {a} planen einen Turm mit Rutsche.", "Hier bauen wir einen Turm, von dem wir bis zum See runterrutschen können!", "Und wer putzt den?"),
     ("Zwei malen sich aus, wie schön ein eigenes Schloss am See wäre.", "Da ein See, da ein Schloss, und da endlich ein Abort.", "Fang mit dem an.")],
    [("{n} klebt mit der Zunge am kalten Brunnen fest.", "Ich wollt doch nur mal probieren, wie kalt der Brunnen wirklich ist!", ""),
     ("Seit {n} am eiskalten Brunnen geleckt hat, klebt die Zunge daran fest.", "Lasst euch ruhig Zeit, ich komm hier so schnell sowieso nicht weg!", "")],
];
/// Called out in the morning, one for each plan, and again in other words.
#[rustfmt::skip]
pub const AUFRUF: [(&str, &str); 9] = [
    ("{n} ruft „Zuerst das Holz!“", "Vom Rufen bin ich schon ganz heiser, aber jetzt sind alle mit ihren Äxten auf den Beinen!"),
    ("{n} ruft „Zuerst das Essen!“", "Wenn ich zum Essen rufe, sind sie alle viel schneller aus den Betten als zum Arbeiten."),
    ("{n} ruft die Leute zum Bauen und schwingt schon den Hammer.", "Wer keinen Hammer hat, kann doch wenigstens mal das Brett festhalten!"),
    ("{n} weckt das Dorf zum Holzschlagen und klopft gleich mit der Axt an.", "Ich klopf auch ganz vorsichtig mit der flachen Seite an, versprochen!"),
    ("{n} trommelt auf dem Topf, heute geht das Essen vor.", "Hört Ihr, wie hohl der Topf klingt? Wir sollten uns als Erstes ums Essen kümmern."),
    ("{n} trägt die Leiter durchs Dorf und ruft zur Arbeit am Bau.", "Ich muss mit der Leiter bloß einmal um die Ecke biegen, dann sind alle hellwach."),
    ("{n} ruft „Erst das Holz!“ und der Wald ruft zurück.", "Habt Ihr’s gehört? Sogar der Wald ruft, dass wir zuerst Holz schlagen sollen!"),
    ("{n} singt die Speisekarte vor, denn heute kommt das Essen zuerst.", "Als ich beim Aufzählen zum Fisch kam, waren sie plötzlich alle wach!"),
    ("{n} hämmert alle aus dem Bett, heute geht’s zuerst auf den Bau.", "Für den ersten Nagel hab ich mir ausgerechnet den Türrahmen vom Vogt ausgesucht."),
];

/// Told once more: what stands on the slip, what they begin with, and what is added at the end.
const NOCHMAL: [&str; 6] = ["Schon wieder: ", "Zum dritten Mal: ", "Noch einmal: ", "Wieder mal: ", "Schon mehrfach passiert: ", "Wie beim letzten Mal: "];
const KENNT_MAN: [&str; 6] = [
    "Das hatten wir schon.",
    "Es ist wieder passiert.",
    "Ihr kennt die Geschichte schon.",
    "Ich weiß, ich weiß.",
    "Ich war deshalb schon einmal hier.",
    "Es geht wieder um dasselbe.",
];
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
        Sache::Nachbar | Sache::Tausch | Sache::Fremder(_) => format!("{} {text}", FREMDER[los % FREMDER.len()]),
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
        Sache::Nachbar | Sache::Tausch | Sache::Nachtsuche | Sache::Lagerfeuer => ((wie != 1) as usize, 0),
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
            _ => format!(
                "{t}{} {}",
                if t.ends_with(['.', '!', '?', '“']) { "" } else { "." },
                NUMMER.get(mal - 1).map_or("Ich zähl nicht mehr mit.".into(), |n| format!("Das war Nummer {n}."))
            ),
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
