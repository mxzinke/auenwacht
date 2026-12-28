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
    (0, 0, "{n} wird vermisst. Hilfst du bei der Suche?", "Eben hat {n} noch mit dem Hund gespielt, und auf einmal ist das Kind wie vom Erdboden verschluckt. Helft Ihr uns suchen?", "Ich weiß doch genau, wo das Dorf war! Wo ist es denn hin?",
        "Suche beginnen|Auf die Rückkehr warten|Geh nach Hause!", "{n} ist wieder da|{n} hat allein heimgefunden und schmollt noch ein wenig.", ""),
    (0, 1, "{n} fehlt beim Essen", "Habt Ihr {n} gesehen? Sonst ist das Kind doch immer das erste beim Essen!", "Das Eichhörnchen hat doch gesagt, ich muss hier lang!",
        "Leute zur Suche schicken|Noch abwarten|Komm zum Essen heim!", "{n} sitzt wieder mit am Tisch und möchte noch einen Teller voll.|{n} hat allein heimgefunden, immer der Suppe nach.", ""),
    (0, 2, "Das Kind {n} wird vermisst. Wer hat es gesehen?", "Habt Ihr {n} gesehen? Das Kind hat noch ganz klebrige Finger vom Honig.", "Bloß weil ich ein bisschen Tau im Gesicht hab, hab ich doch nicht geweint!",
        "Sucht das Kind|Noch warten|Komm, ab nach Haus!", "Wir haben {n} an den klebrigen Fingern gleich wiedererkannt.|{n} ist wieder da und will nie wieder in den blöden Wald.", ""),
    (0, 3, "{n} hat sich im Wald verlaufen.", "{n} ist in den Wald gelaufen und wollt einen Bären streicheln. Hoffentlich war da keiner!", "Als ich mich näher rangetraut hab, war der Bär bloß ein Baum!",
        "Im Wald suchen|Allein heimfinden lassen|Zurück ins Dorf!", "{n} ist wieder da und hat uns erzählt, wie aus dem Bären ein Baum geworden ist.|{n} ist allein heimgekommen und hätte sich viel lieber vom Bären tragen lassen.", ""),
    // A pot in the ground. Ends: coins, kept.
    (1, 0, "{n} hat Münzen ausgegraben.", "Ich hab einen ganzen Topf voll Münzen ausgegraben. Wem gehören die denn?", "",
        "Alles in die Kasse|Den Fund teilen|Behalte die Münzen", "Von dem Geld aus dem Topf kommen {t} Taler in deine Kasse.|{n} darf die Münzen behalten und zählt sie schon zum dritten Mal.", "Weil keiner wusste, wem die Münzen gehören, hat {n} den Topf wieder eingegraben."),
    (1, 1, "{n} hat Geld im Boden gefunden.", "Als der Spaten auf den Münztopf stieß, dacht ich erst, es hätt in meinem Knie geknackt!", "",
        "Alles fürs ganze Dorf|Jeder bekommt die Hälfte|Das Geld gehört dir", "Aus dem Topf kommen {t} Taler in die Truhe.|{n} darf die Münzen behalten und klopft seither überall den Boden ab.", "{n} traut sich nicht, die Münzen einfach zu behalten, und lässt sie in der Erde."),
    (1, 2, "{n} hat einen Schatz gefunden.", "Wachsen bei uns denn Taler in der Erde? Da wüsst ich gern, wer die gesät hat!", "",
        "Den Schatz einziehen|Die Hälfte einziehen|Alles für dich", "Mit den ausgegrabenen Münzen hast du jetzt {t} Taler mehr.|{n} darf den Schatz behalten und gießt die Stelle, wo er gewachsen ist.", "{n} hat den Schatz wieder vergraben und für die Aussaat im Frühjahr ein Stöckchen dazugesteckt."),
    // A bet. Ends: won, lost, a draw, none.
    (2, 0, "{n} und {a} wollen um die Wette arbeiten.", "Wetten, dass ich mehr schaffe als {a}? Ich fang auch mit der linken Hand an.", "Wartet nur, bis ich die Wette gewonnen hab, dann reden wir weiter!",
        "Auf {n}|Auf {a}|Nicht mitwetten", "{n} gewinnt und du bekommst {t} Taler.|Du hast deinen Einsatz verloren, weil {n} die Wette gewonnen hat.|Beide haben gleich viel geschafft, deshalb bekommst du deinen Einsatz zurück.|Ohne deine Wette behaupten jetzt beide, sie hätten gewonnen.", "Die beiden haben schon auf ihren Sieg angestoßen, ehe noch einer wetten konnte."),
    (2, 1, "{n} und {a} schlagen dir eine Wette vor.", "Bis zum Abend schaff ich mit der linken Hand mehr als {a} mit beiden. Wettet Ihr auf mich?", "Wenn du mit der linken Hand arbeitest, hättest du sie gestern schon mal üben lassen sollen.",
        "Auf {n} setzen|Auf {a} setzen|Keine Wette", "{n} war schneller und du erhältst {t} Taler.|Du hast deinen Einsatz verloren, weil {n} schneller war.|Die beiden sind gleichauf und du bekommst deinen Einsatz zurück.|Weil die Wette ausfällt, darf die rechte Hand wieder mithelfen.", "Weil niemand gewettet hat, will {a} die Niederlage nicht gelten lassen."),
    (2, 2, "{n} fordert {a} heraus", "Wer heute mehr schafft, darf eine Woche lang recht haben. Auf wen wettet Ihr?", "Wenn ich die Wette gewinne, müsst ihr mir endlich mal recht geben!",
        "Ich setz auf {n}|Ich setz auf {a}|Wette ablehnen", "{n} gewinnt und hat eine Woche lang recht. Du bekommst {t} Taler.|Du hast deinen Einsatz verloren und jetzt darf {n} eine Woche lang recht haben.|Die Wette geht unentschieden aus und du bekommst deinen Einsatz zurück.|Weil du nicht mitwettest, darf der Vogt weiter das letzte Wort haben.", "Weil aus der Wette nichts wurde, geben sich {n} und {a} abwechselnd recht."),
    // The messenger from next door. Ends: sent, refused.
    (3, 0, "Ein Bote bittet um Vorräte für den Nachbarn.", "Mein Herr lässt fragen, ob Ihr uns mit {w} aushelfen könnt, bis die Kammer wieder voll ist.", "",
        "Vorräte schicken|Bitte ablehnen", "Der Nachbar hat deine Vorräte bekommen und will dir die Hilfe nicht vergessen.|Der Bote macht sich seufzend und ohne Vorräte auf den Heimweg.", "Der Bote hat bis zum Aufbruch vergebens auf Antwort gewartet."),
    (3, 1, "Der Nachbar bittet um eine Lieferung.", "Helft Ihr uns mit {w} aus? Mein Herr macht sich schon große Sorgen.", "",
        "Ware mitgeben|Nichts abgeben", "Der Nachbar hat vor Freude geweint, als deine Hilfe ankam.|Auf dem Heimweg zählt der Bote laut auf, was wir alles hätten entbehren können.", "Weil ihm keiner geantwortet hat, will der Bote daheim erzählen, bei uns wohne wohl niemand."),
    (3, 2, "Ein Bote vom Nachbarn braucht deine Hilfe.", "Mein Herr hat sein Pferd darauf verwettet, dass Ihr uns {w} mitgebt. Ich würd so gern darauf heimreiten.", "",
        "Dem Nachbarn helfen|Vorräte behalten", "Mit den Vorräten im Gepäck darf der Bote heimreiten.|Ohne die erhofften Vorräte muss der Bote nun zu Fuß heim.", "Der Bote hat sich ohne Antwort auf den Heimweg gemacht."),
    // The trader at the fire. Ends: traded, refused. What he gives stands on the answers.
    (20, 0, "Ein fremder Händler wärmt sich am Feuer.", "Für {w} kann ich Euch zweierlei anbieten. Sucht Euch eins davon aus.", "",
        "||Nicht tauschen", "Der Händler hat den Tausch gemacht und fährt mit seiner Ware weiter.|Der Händler wärmt sich noch kurz die Hände und zieht dann weiter.", "Der Händler hat auf eine Antwort gewartet und ist schließlich weitergezogen. Vielleicht kommt er wieder."),
    // A wedding. Ends: today, tomorrow, married, quietly.
    (4, 0, "{n} wollen heiraten.", "{a} und ich würden so gern mit allen zusammen Hochzeit feiern. Dürfen wir?", "Ich war so aufgeregt, dass ich gleich Ja gesagt hab, noch bevor ich wusste, wozu!",
        "Mit Fest heiraten|Still heiraten", "Heute Abend heiraten {n}|Morgen Abend heiraten {n}|{n} haben geheiratet.|{n} haben ohne Fest geheiratet.", "{n} lassen sich mit der Hochzeit noch Zeit, weil {a} den Antrag noch üben will."),
    (4, 1, "{n} bitten um ein Hochzeitsfest.", "{a} hat mir den letzten Fisch überlassen, und da wusst ich, wir zwei müssen heiraten!", "Heiraten will ich dich schon, aber den Fisch kannst du gern behalten.",
        "Hochzeitsfest geben|Ohne Fest trauen", "Die Hochzeit von {n} ist heute Abend.|Die Hochzeit von {n} ist morgen Abend.|{n} haben beide Ja gesagt, sogar gleichzeitig.|{n} haben geheiratet und hätten am liebsten den Fisch als Trauzeugen genommen.", "Mit der Hochzeit lassen sich {n} noch Zeit, den Fisch essen sie lieber gleich."),
    // Asleep at work. Ends: wet, woken, by himself.
    (5, 0, "{n} schläft bei der Arbeit.", "Muss ich schon aufstehen, Mutter? Ich bin doch grad erst eingeschlafen.", "",
        "Weckt {n}!|Schlafen lassen|Mit einem Eimer Wasser wecken", "Nach dem kalten Guss ist {n} hellwach und pitschnass.|{n} schwört, die ganze Zeit wach gewesen zu sein.|Als {n} von allein aufwacht, sind die andern schon fleißig bei der Arbeit.", "{n} hat ausgeschlafen und will die ganze Zeit bloß die Augen ausgeruht haben."),
    (5, 1, "Am Arbeitsplatz ist {n} eingeschlafen.", "Ich hab doch bloß die Augen kurz zugemacht. Muss ich denn schon wieder aufstehen?", "",
        "Zum Aufstehen rufen|Weiterschlafen lassen|Mit Wasser wecken", "{n} reibt sich das Wasser aus den Augen und ist jetzt hellwach.|Nach dem Weckruf hat {n} die Augen endlich wieder aufgemacht.|{n} hat ausgeschlafen und denkt übers nächste Nickerchen nach.", "{n} hat lange genug die Augen ausgeruht und ist wieder wach."),
    (5, 2, "{n} hält ein Nickerchen statt zu arbeiten.", "Darf ich noch ein paar Schafe zählen? Beim vierten seh ich immer unseren Vogt vor mir.", "",
        "Wachrufen|Weiterzählen lassen|Mit Wasser aufwecken", "Beim ersten Schwall kalten Wassers hat {n} den Faden verloren und ist hellwach.|Der Weckruf hat {n} mitten beim Schäfchenzählen aufgeschreckt.|Bis {n} beim hundertsten Schaf aufwachte, war der Vogt dreimal über den Zaun gesprungen.", "{n} ist inzwischen von allein aufgewacht."),
    (5, 3, "{n} macht kurz die Augen zu", "Ach, lasst mich noch fünf Minuten liegen! Die ersten fünf waren so schnell um!", "",
        "Jetzt wecken|Noch schlafen lassen|Wasser ins Gesicht", "Nach dem kalten Bad ist {n} hellwach und will dieses Jahr am liebsten gar nicht mehr baden.|Vom Rufen ist {n} wach geworden und bittet um weitere fünf Minuten.|Nach fünf recht langen Minuten steht {n} von selber auf.", "{n} ist aufgestanden, weil der Boden so hart war"),
    // Walks asleep. Ends: brought home, wakes outside, wakes on coins.
    (6, 0, "{n} läuft im Schlaf im Hemd durchs Dorf.", "Wartet auf mich! Ich bin doch auch ein Huhn und will mit euch baden gehen!", "",
        "Heimbringen|Laufen lassen", "{n} liegt wieder im Bett|Draußen ist {n} aufgewacht und hat vergebens nach den eigenen Federn gesucht.|{n} ist auf {t} Talern aufgewacht", ""),
    (6, 1, "{n} geht mit den Augen zu", "Wer hat denn das Schwein auf den Turm gelassen? Wie soll ich’s da wieder herunterbringen?", "",
        "Nach Hause führen|Allein weitergehen lassen", "{n} liegt wieder im Bett und hält im Traum das Kissen für das Schwein.|{n} ist draußen aufgewacht und fragt nach dem Schwein|Im Schlaf hat {n} angeblich ein Schwein gefunden, das {t} Taler legt.", ""),
    (6, 2, "{n} schlafwandelt im Mondschein.", "Ich geh dem Mond nach, der schuldet mir was.", "",
        "Ins Bett begleiten|Weiterwandeln lassen", "{n} liegt wieder im Bett und will die Taler morgen beim Mond holen.|{n} ist draußen aufgewacht und wartet noch immer auf die Taler vom Mond.|{n} hat im Schlaf {t} Taler gefunden und glaubt, der Mond hätte bezahlt.", ""),
    (6, 3, "{n} ist im Schlaf unterwegs.", "Wer mitfahren will, muss sich sputen! Gleich rollt das Fass den Berg hinab!", "",
        "Sicher heimführen|Im Schlaf weitergehen lassen", "Die nächtliche Fahrt von {n} endet im eigenen Bett.|Auf halbem Weg ist {n} aufgewacht.|{n} hat im Schlaf {t} Taler gefunden, angeblich unter einem Fass.", ""),
    // Looks for something at night. Ends: found, not.
    (7, 0, "{n} sucht im Dunkeln die Zähne.", "Helft Ihr mir meine Zähne suchen? Ich weiß noch genau, dass ich hier vorhin gelacht hab.", "",
        "Beim Suchen helfen|Suche beenden", "Zum Glück sind die Zähne im Bier wieder aufgetaucht.|Ohne Zähne wünscht {n} allen eine „Gufe Nafft“ und geht ins Bett.", "{n} hat die Suche aufgegeben und will morgen lieber Brei essen."),
    (7, 1, "{n} hat einen Ring verloren.", "Habt Ihr meinen Ring gesehen? Ich glaub, die Hühner haben ihn, eins von denen glitzert so verdächtig.", "",
        "Helft {n}|Allein suchen lassen", "Der Ring steckte die ganze Zeit am eigenen Finger.|{n} findet den Ring nicht und schläft vorsichtshalber bei den Hühnern.", "{n} hofft, dass der neue Ring aus Stroh wenigstens bis zum nächsten Fest hält."),
    (7, 2, "{n} vermisst ein Schaf namens Wolf.", "Helft Ihr mir, mein Schaf zu rufen? Ich trau mich nicht, weil es Wolf heißt.", "",
        "Mitsuchen lassen|Bis morgen warten", "Das Schaf stand die ganze Zeit hinter {n}.|{n} kommt ohne Wolf heim und will das nächste Schaf lieber „Schaf“ nennen.", "Bis Wolf von allein wiederkam, war schon das halbe Dorf wach."),
    (7, 3, "{n} sucht nach einem vergessenen Wort.", "Eben lag mir das Wort noch auf der Zunge. Wo kann’s denn hingefallen sein?", "",
        "Gemeinsam überlegen|Schlaf drüber", "Endlich fällt {n} das Wort wieder ein! Es war „Dings“!|{n} gibt das Grübeln auf und geht ins Bett.", "{n} behilft sich mit einem andern Wort."),
    (7, 4, "{n} sucht nachts nach etwas Verlorenem.", "Wenn ich bloß noch wüsste, was ich verloren hab! Es war doch so wichtig!", "",
        "Hilfe zur Suche schicken|Für heute aufhören", "{n} hat wiedergefunden, was verloren war, und weiß auch den Heimweg wieder.|{n} macht sich auf den Heimweg, vielleicht fällt’s ja unterwegs wieder ein.", "Jetzt hat {n} auch noch die Geduld verloren."),
    // Strangers. Ends: stays, something special, goes.
    (10, 0, "Ein Spielmann bittet um ein Bett.", "Gebt Ihr mir ein Bett, wenn ich Euch ein Lied vorspiele? Im letzten Dorf durfte ich schon nach zwei Takten bleiben.", "",
        "Über Nacht aufnehmen|Weiterziehen lassen", "{n} darf über Nacht bleiben und spielt gleich ein Lied, bei dem sogar die Hunde mitsingen.||Zum Abschied spielt {n} noch ein Lied, obwohl schon alle eifrig winken.", "{n} zieht mit der Laute weiter zum nächsten Dorf."),
    (10, 1, "Ein Musiker sucht ein Nachtquartier.", "Darf ich mir mit einem Lied ein Bett verdienen? Von meinen vierzig Liedern handeln dreißig von meinen müden Füßen.", "",
        "Ein Bett anbieten|Kein Quartier geben", "{n} darf über Nacht bleiben und endlich die Füße hochlegen.||Auf dem Weg zum nächsten Dorf dichtet {n} schon das einundvierzigste Lied.", "Beim Warten hat {n} im Stehen noch vier Strophen gedichtet und ist dann weitergezogen."),
    (10, 2, "Ein Spielmann möchte hier übernachten.", "Darf ich über Nacht bleiben? Eine Saite fehlt mir, dafür spiel ich auf den andern umso lauter.", "",
        "Hier spielen und schlafen|Musiker abweisen", "{n} darf bleiben und spielt so laut, dass sogar die Schafe aufhorchen.||{n} zieht weiter und hofft, im nächsten Dorf eine Saite zu bekommen.", "Seit {n} weitergezogen ist, haben die Schafe wieder ihre Ruhe."),
    (11, 0, "Ein Bader bietet Hilfe für die Kranken an.", "Habt Ihr ein Bett für mich, dann seh ich gern nach Euren Kranken.", "",
        "Den Bader aufnehmen|Den Bader wegschicken", "{n} bleibt als Bader über Nacht und wetzt schon mal die Zange.||Kaum ist {n} fort, können plötzlich alle wieder laufen.", "{n} hat vergeblich gewartet und sich selbst einen Zahn gezogen"),
    (11, 1, "Ein Bader sucht für die Nacht ein Bett.", "Gebt Ihr mir ein Bett für die Nacht? Dann seh ich mir gern den Fuß an, der Euch so plagt.", "",
        "Ein Nachtlager anbieten|Auf die Hilfe verzichten", "Weil {n} über Nacht bleibt, gibt sich jetzt jeder Mühe, schön gerade zu gehen.||Seit {n} fort ist, traut man sich auch wieder zu humpeln.", "{n} hat dem Torpfosten noch einen Verband angelegt und ist dann weitergezogen."),
    (12, 0, "Ein Soldat möchte im Dorf bleiben.", "Zwanzig Jahre hab ich gedient, nun möcht ich irgendwo daheim sein. Habt Ihr noch Platz für mich und ein wenig Kohl im Topf?", "",
        "Ins Dorf aufnehmen|Soldaten abweisen", "Humpel hat bei uns ein Zuhause gefunden.||{n} marschiert weiter und gibt sich selbst den Takt vor.", "Nach langem Warten ist {n} stramm ins Nachbardorf marschiert."),
    (12, 1, "Ein alter Soldat sucht ein neues Zuhause.", "Darf ich bei Euch bleiben? Drüben im Nachbardorf meinten sie, ich soll’s bei Euch versuchen.", "",
        "Hier wohnen lassen|Weiterschicken", "Humpel packt sein Bündel aus und will bei uns bleiben.||{n} zieht weiter und will im nächsten Dorf noch einmal um ein Zuhause bitten.", "Beim Warten hat {n} gleich noch den Boden geharkt."),
    (13, 0, "Ein Pilger mit zerrissenem Schuh sucht ein Bett.", "Darf ich bei Euch übernachten? Auf dem Weg nach Rom hab ich einen merkwürdigen Fels entdeckt.", "",
        "Den Pilger beherbergen|Pilger abweisen", "{n} bleibt über Nacht und lüftet die Füße.|{n} bleibt und zeigt dir eine mögliche Ader auf der Karte.|{n} macht sich mit dem zerrissenen Schuh wieder auf den Weg nach Rom.", "{n} ist weitergezogen, ohne uns den Weg zum Fels zu zeigen."),
    (13, 1, "Ein Pilger bittet um Unterkunft.", "Zwei Jahre bin ich schon zu Fuß unterwegs. Habt Ihr ein Bett für mich? Meine Schuhe stehen schon vor der Tür.", "",
        "Den Pilger einladen|Ohne Quartier weiterschicken", "{n} bleibt bei uns und darf endlich die müden Füße ausruhen.|{n} bleibt und zeigt dir mit dem großen Zeh, wo der Fels liegt.|{n} schlüpft wieder in die Schuhe und macht sich auf den Weg.", "Die Fußspuren riecht man noch lange, nachdem {n} weitergezogen ist."),
    (14, 0, "Ein Fremder fragt nach einem Bett und dem Lager.", "Hättet Ihr ein Bett für mich? Und wo habt Ihr das Lager? Ich frag nur so.", "",
        "Den Fremden aufnehmen|Den Fremden abweisen", "{n} bleibt über Nacht|Als der Fremde gehen musste, war sein Sack auffallend leer.|", "Seit Hans weg ist, fehlt auch der große Löffel."),
    (14, 1, "Ein Fremder erkundigt sich nach der Wache.", "Sagt, schläft Eure Wache recht fest? Ein Freund von mir wüsst das gern.", "",
        "Ein Nachtlager geben|Fremden wegschicken", "Hans darf über Nacht bleiben, sein Freund wartet draußen im Busch.|Als Hans geht, kommt noch jemand hinter dem Busch hervor.|", "Kaum zieht Hans weiter, läuft ihm der Busch hinterher."),
    // A fire. Ends: long, short.
    (30, 0, "{n} erzählt am Feuer eine Geschichte.", "Soll ich Euch noch erzählen, wie mir der Bär begegnet ist? Der hat vielleicht gegähnt, als ich ihn gegrüßt hab!", "",
        "Feuer länger brennen lassen|Alle schlafen schicken", "Alle bleiben am Feuer und hören, dass der Bär die Tante war. Morgen schlafen sie länger.|Das Feuer ist aus und die Geschichte vom Bären muss warten.", "Noch ehe die Geschichte zu Ende war, schlief am Feuer schon alles."),
    (30, 1, "{n} erzählt ein Märchen", "Legt Ihr noch ein Scheit nach? Dann erzähl ich Euch das Märchen vom fleißigen Vogt.", "",
        "Weitererzählen lassen|Den Abend beenden", "Alle rücken näher ans Feuer, um zu hören, wie der Vogt einmal fleißig war.|Auf dem Heimweg hatte es der Vogt von allen am eiligsten.", "Im Märchen, das ohne dich zu Ende ging, bist du ziemlich schlecht weggekommen."),
    (30, 2, "{n} möchte am Lagerfeuer singen.", "Soll ich Euch das Lied vorsingen, mit dem mein Großvater den Wolf vertrieben hat?", "",
        "Am Feuer singen lassen|Feuer löschen", "Am Feuer lauschen alle dem Lied von {n}, nur der Wolf lässt sich nicht blicken.|Alle gehen ohne Lied ins Bett und der Wolf hat seine Ruhe.", "Während {n} ganz leise gesungen hat, sind die anderen auf Zehenspitzen nach Hause geschlichen."),
    (30, 3, "{n} erzählt am Feuer von Gespenstern.", "Wollt Ihr hören, woran man den Mann ohne Kopf erkennt? Der nickt einem nie zum Gruß!", "",
        "Gruselgeschichte anhören|Alle heimschicken", "Alle bleiben lieber noch am Feuer, weil sich keiner allein nach Hause traut.|Auf dem Heimweg grüßen alle vorsichtshalber besonders freundlich.", "Als das Feuer ausging, hat {n} so laut geschrien, dass alle heimgerannt sind."),
    // Tomorrow first. Ends: wood, food, building.
    // The shopping list. The first two answers are goods. Ends: nothing wanted.
    (29, 0, "{n} nimmt Bestellungen für den Markt auf.", "Was soll ich für morgen auf den Marktzettel schreiben? Für ein Wort ist noch Platz.", "",
        "||Nichts bestellen", "{n} hat diesmal beim Händler nichts bestellt.", "{n} hat den leeren Bestellzettel auf dem Heimweg verloren."),
    (29, 1, "{n} fragt nach dem Einkauf für morgen.", "Beim letzten Mal hab ich alles vergessen und bloß einen Hut heimgebracht. Was brauchen wir morgen?", "",
        "||Einkauf auslassen", "{n} hat für morgen nichts beim Händler bestellt.", "Für morgen hat {n} nichts bestellt, der Korb bleibt leer."),
    (29, 2, "Der Bote wartet auf deine Bestellung.", "Der Bote reitet gleich los. Was soll morgen auf den Wagen?", "",
        "||Ohne Bestellung losschicken", "Der Bote ist ohne Bestellung losgeritten.", "Der Bote hat bloß ein „Äh“ zu hören bekommen und ist ohne Bestellung losgeritten."),
    (29, 3, "{n} plant den Einkauf auf dem Markt.", "Was soll der Händler morgen mitbringen? Auf dem Zettel steht bisher bloß mein Name.", "",
        "||Keine Ware bestellen", "Auf dem Zettel für morgen steht noch immer bloß ein Name.", "Auf dem Weg zum Händler ist {n} entfallen, was auf dem Einkaufszettel stand."),
    (31, 0, "{n} fragt nach der wichtigsten Arbeit für morgen.", "Sagt Ihr mir noch, womit wir morgen anfangen sollen? Sonst lieg ich wieder die halbe Nacht wach.", "",
        "Holz schlagen|Essen beschaffen|Bauarbeiten vorziehen", "Morgen geht’s zuerst zum Holzschlagen in den Wald.|Morgen kümmern sich die Leute zuerst ums Essen.|Gleich morgen früh geht’s auf die Baustellen.", "{n} hat für morgen nichts Neues aufgetragen bekommen und macht weiter wie bisher."),
    (31, 1, "{n} braucht einen Plan für morgen früh.", "Was soll ich morgen früh ausrufen? Ihr denkt wohl an Axt und Hammer, mir knurrt derweil der Magen.", "",
        "Holz beschaffen|Nahrung beschaffen|Bauten vorziehen", "{n} freut sich schon darauf, dass morgen zuerst Holz geschlagen wird.|{n} ruft die Leute morgen gleich in aller Frühe zusammen, damit alle satt werden.|{n} kann es kaum erwarten, dass morgen früh als Erstes gebaut wird.", "Ohne neuen Auftrag ruft {n} morgen einfach „Guten Morgen!“"),
    (31, 2, "Das Dorf wartet auf deinen Plan für morgen.", "Was sollen wir morgen zuerst tun? Alle rufen durcheinander, ich hab nur „Mutter!“ verstanden.", "",
        "Holz zuerst|Essen zuerst|Bauen zuerst", "Morgen wird zuerst Holz geschlagen, und wer am lautesten gerufen hat, muss am frühesten raus.|Morgen kümmern sich alle ums Essen, selbst der, der bloß Fisch haben wollte.|Morgen fangen die Leute mit dem Bauen an.", "Bei all dem Durcheinander ist für morgen alles beim Alten geblieben."),
    (31, 3, "{n} fragt, was morgen Vorrang hat.", "Was brauchen wir morgen zuerst? Hier steh ich mit der Axt in der Hand vor einem leeren Topf.", "",
        "Holzernte vorziehen|Essen vorziehen|Bauen vorziehen", "Morgen wird als Erstes Holz geschlagen.|Morgen sorgen wir zuerst dafür, dass alle satt werden.|Morgen geht es zuerst auf die Baustelle.", "{n} lässt für morgen alles beim Alten."),
    (31, 4, "{n} zeichnet den Plan für morgen.", "Was soll ich für morgen einzeichnen? Mein Fisch sieht leider aus wie ein Schuh.", "",
        "Holz einplanen|Essen einplanen|Bauen einplanen", "Zum Holzschlagen geht’s morgen zuerst, auch wenn der Baum auf dem Zettel wie ein Fisch aussieht.|Zuerst kümmern wir uns morgen ums Essen. Der Schuh auf dem Zettel soll ein Fisch sein.|Morgen wird zuerst gebaut, hoffentlich etwas gerader als auf der Zeichnung.", "Auf der Zeichnung sieht man nur noch die Fußspuren von {n}. Für morgen bleibt alles beim Alten."),
    (31, 5, "{n} möchte den morgigen Arbeitsplan wissen.", "Womit sollen wir morgen anfangen? Der Vogt meint, ich soll Euch fragen.", "",
        "Zuerst in den Wald|Zuerst für Essen sorgen|Zuerst auf den Bau", "Morgen früh gehen die Leute zuerst in den Wald, um Holz zu schlagen.|Morgen kümmern wir uns zuallererst darum, dass alle satt werden.|Die Leute fangen morgen als Erstes auf dem Bau an.", "{n} wartet weiter auf einen neuen Auftrag für morgen."),
    // Where shall the watch stand? Ends: store, road, round.
    (32, 0, "Die Wache fragt, wo sie heute Nacht stehen soll.", "Wo sollen wir heut Nacht Wache halten? Beim letzten Mal haben wir bloß aufeinander aufgepasst.", "",
        "Ans Lager|An die Straße|Geht die Runde", "Die Wache steht am Lager|Die Wache steht an der Straße|Die Wache geht ihre Runde", "Die Wache bleibt ohne neuen Befehl und bewacht derweil den Mond."),
    (32, 1, "{n} fragt, wo die Wache stehen soll.", "Wo soll ich die Nacht über Wache halten? Mit einer Laterne kann ich schlecht an zwei Orten leuchten.", "",
        "Lager bewachen|Straße bewachen|Streife gehen", "{n} passt am Lager auf, dass keiner an den Kohl geht.|{n} steht mit der Laterne an der Straße und gähnt.|{n} geht mit der Laterne die Runde.", "{n} wartet auf einen Befehl und leuchtet sich derweil auf die Stiefel."),
    (32, 2, "{n} wartet auf den Befehl für die Nacht.", "Wo sollen wir die Nacht über stehen? Ich frag lieber gleich, ehe wir’s uns im Bett bequem machen.", "",
        "Beim Lager bleiben|Am Weg aufpassen|Rundgang machen", "Am Lager hält einer Wache.|Die Wache steht an der Straße und übt, grimmig zu schauen.|Auf ihrer Runde gähnt die Wache vor jeder Haustür.", "Die Wache ist auf ihrem alten Posten geblieben."),
    // Sings. Ends: home, sung out, wet.
    (33, 0, "{n} singt laut vor den Häusern.", "Wollt Ihr das Lied von der Gerda hören? Alle neun Strophen kann ich aus voller Kehle singen!", "",
        "Bringt {n} heim|Noch eine Strophe!|Kaltes Wasser drauf", "Beim dritten Haus hat {n} endlich die eigene Haustür gefunden.|Als {n} mit dem Singen fertig ist, brennt in drei Häusern Licht.|Seit dem Guss hört man von {n} nur noch ein leises Gurgeln.", "In der neunten und letzten Strophe hat {n} vom Vogt gesungen."),
    (33, 1, "{n} singt so laut, dass die Nachbarn es hören.", "Singt doch alle mit, dann hört man mich kaum noch!", "",
        "Helft {n} heim|Lauter!|Wasser drüber", "{n} schläft wieder im eigenen Bett.|{n} singt so laut, dass man’s wohl bis zum Mond hört.|Seit dem Guss bringt {n} bloß noch ein Gurgeln heraus.", "{n} ist mitten im Lied eingeschlafen, im Stehen."),
    (33, 2, "Aus dem Fenster droht jemand {n} mit einem Schuh.", "Das nächste Lied sing ich für die da am Fenster mit dem Schuh in der Hand!", "",
        "Nach Hause begleiten|Weitersingen lassen|Mit dem Eimer abkühlen", "{n} hat es mitsamt dem Schuh nach Hause geschafft.|{n} hat weitergesungen und den Schuh abbekommen.|Nach dem kalten Guss hört {n} auf zu singen und wirft den Schuh zurück.", "{n} geht nach dem Lied mit drei linken Schuhen heim."),
    (33, 3, "{n} umarmt den Brunnen und nennt ihn Berta.", "Ach, lasst mich meiner Berta doch noch was vorsingen! So geduldig wie der Brunnen hört mir sonst keiner zu.", "",
        "Vom Brunnen heimbringen|Am Brunnen singen lassen|Mit Wasser abkühlen", "{n} liegt im Bett und fragt, ob Berta schon schläft.|{n} hat dem Brunnen das ganze Lied vorgesungen und wartet immer noch auf Beifall.|Seit dem Eimer Brunnenwasser ist {n} längst nicht mehr so verliebt in Berta.", "Weil es aus dem Brunnen zurückschallte, hat {n} der Berta gleich noch mal gute Nacht gesagt."),
    // Something in the store. Ends: found out, nothing, eaten.
    (34, 0, "Im Lager raschelt es", "Hört Ihr, wie da jemand im Lager an unseren Vorräten knabbert?", "",
        "Lager durchsuchen|Geräusch ignorieren", "Der Fuchs ist aus dem Lager geflüchtet, ohne einen Bissen mitzunehmen.|Das Knabbern im Lager hat aufgehört.|Der Fuchs hat uns {t} Stück vom Vorrat weggefressen.", "Statt im Lager nachzusehen, hat sich {n} lieber die Ohren zugehalten."),
    (34, 1, "{n} hört ein Tier im Lager.", "Hört Ihr das Knuspern im Lager? Das klingt ja, als hätten unsere Mäuse Stiefel an!", "",
        "Nach dem Tier suchen|Nichts unternehmen", "Im Lager hatte sich bloß ein Igel zum Schlafen verkrochen.|Seit die Schritte verklungen sind, ist wieder Ruhe am Lager.|Wir wissen bloß, dass uns vom Essen {t} Stück fehlen.", "Für alle Fälle hat {n} den Mäusen ein Paar alte Stiefel hingestellt."),
    (34, 2, "{n} hört ein Geräusch am Vorratshaus.", "Habt Ihr auch gehört, wie es eben am Lager geraschelt hat?", "",
        "Sieh im Lager nach|Lass es rascheln", "Zum Glück war’s bloß der Wind, der da am Lager geraschelt hat.|Am Lager blieb alles ruhig.|Da hat sich wohl doch jemand {t} Stück aus dem Vorrat geholt.", "{n} hat nicht herausgefunden, was da am Lager geraschelt hat."),
    (34, 3, "Es rülpst im Lager", "Eben hat einer im Lager gerülpst! Als ich „Gesundheit!“ gerufen hab, hat er sich auch noch bedankt!", "",
        "Vorräte prüfen|Bis zum Morgen abwarten", "Ein Fuchs ist aus dem Lager gehuscht und hat sich die Schnauze geleckt.|Aus dem Lager ist nichts mehr zu hören.|Nach {t} Stück aus unserm Vorrat musste das Tier wohl aufstoßen.", "Obwohl es noch einmal gerülpst hat, ist keiner im Lager nachsehen gegangen."),
    (34, 4, "Der Kohl bewegt sich", "Aus dem Lager ist mir ein Kohlkopf entgegengerollt, dabei ging’s doch bergauf!", "",
        "Im Lager nachsehen|Den Kohl liegen lassen", "Ein Igel hat den Kohl vor sich hergeschoben.|Der Kohl liegt wieder still im Lager.|Während alle dem Kohl nachsahen, hat sich jemand {t} Stück aus dem Lager geholt.", "{n} hat den Kohl weiterrollen lassen, bis er vor der Tür lag."),
    // Up before the birds. Ends: lies down again.
    (35, 0, "{n} ist schon wach und will arbeiten.", "Seit zwei Stunden lieg ich wach und denk an die Arbeit. Darf ich schon anfangen?", "",
        "Früher anfangen|Wieder hinlegen|Den Betrieb wecken", "{n} hat sich wieder hingelegt und denkt weiter an die Arbeit.", "Vor lauter Arbeit im Schlaf hat {n} das Kissen durchgescheuert."),
    (35, 1, "{n} will schon vor den Vögeln mit der Arbeit anfangen.", "Darf ich schon arbeiten, obwohl der Mond noch scheint? So gerade ist mein Rücken selten.", "",
        "Frühschicht erlauben|Weiterschlafen|Alle im Betrieb wecken", "{n} legt sich wieder hin und gönnt dem Rücken noch ein wenig Ruhe.", "Vom langen Warten hat {n} schon wieder einen krummen Rücken."),
    (35, 2, "{n} steht fertig angezogen da", "Darf ich schon anfangen? Dann wär ich bis Mittag fertig.", "",
        "Jetzt anfangen|Bis zum Morgen ruhen|Kollegen mitnehmen", "{n} ist wieder ins Bett gekrochen, noch halb angezogen.", "Bis {n} mit Fragen fertig war, hatten die andern längst angefangen."),
    (35, 3, "{n} will schon vor Tagesanbruch arbeiten.", "Die ganze Nacht hab ich im Traum gearbeitet, und es ist noch genauso viel zu tun wie gestern!", "",
        "Allein loslegen|Träum es zu Ende|Die anderen dazuholen", "{n} schläft weiter und kommt im Traum gut mit der Arbeit voran.", "{n} hat sich wieder hingelegt, weil im Traum nur noch zwei Nägel fehlten."),
    // The cock. Ends: soup, stays, steward.
    (36, 0, "{n} und {a} streiten um einen Hahn.", "Der Hahn von {a} kräht seit drei Uhr. Einer von uns muss gehen!", "Du warst doch wach. Wer hat denn zurückgekräht?",
        "In den Topf|Der Hahn bleibt|Der Vogt nimmt ihn", "Aus dem Hahn ist eine Suppe geworden.|Der Hahn darf bei {a} bleiben und {n} besorgt sich Wachs für die Ohren.|Der Hahn kräht fortan beim Vogt.", "Während {n} und {a} um die Wette schreien, hört der Hahn ganz still zu."),
];

/// The many that come only once, in the order of klein.rs.
#[rustfmt::skip]
pub const KLEINE: &[(&str, &str, &str, &str, &str, &str)] = &[
    // 0 The cock and the steward.
    ("Der Hahn hat Wendelins Mütze auf.", "Schaut nur, der Hahn hat die Mütze vom Vogt auf, und ein Ei liegt auch noch drin! Seit wann legen Hähne Eier?", "",
        "Mütze zurückbringen|Das Ei essen", "Die Mütze ist samt Ei zurück beim Vogt.|{n} hat das Ei aus der Mütze gegessen, bevor der Hahn etwas merken konnte.", "{n} hat das Ei zurückgelegt und ist gespannt, was der Vogt dazu sagt."),
    // 1 The cock was soup.
    ("Alle haben verschlafen", "Seit wir den Hahn in den Topf getan haben, verschlafen wir alle. Wer soll uns denn wecken?", "",
        "Kauf einen neuen Hahn|Dann krähst du", "Der neue Hahn übt schon für morgen früh.|Seither kräht {n} selbst das ganze Dorf aus den Betten, pünktlich um halb vier.", "Ohne Hahn verschläft {n} einen Morgen wie den andern."),
    // 2 The cock that stayed.
    ("{n} hört wegen des Käses in den Ohren nichts.", "Ich hör nichts mehr, seit ich mir wegen des Hahns Käse in die Ohren gesteckt hab!", "Und ausgerechnet mein Käse musste es sein!",
        "Käse herausholen|Laut zurückrufen", "Seit der Käse raus ist, kann {n} endlich wieder hören.|Ihr braucht nicht mehr so zu rufen, man hört Euch ja bis ans andere Ende vom Tal!", "{n} lässt den Käse lieber in den Ohren und fragt weiter bei jedem Wort nach."),
    // 3 The fence.
    ("{n} und {a} streiten um einen Schuhbreit Land am Zaun.", "Gestern stand der Zaun noch einen Schuh weiter drüben. Ich hab’s mit meinem eigenen Schuh nachgemessen!", "Wenn der Zaun noch richtig steht, muss wohl dein Schuh gewachsen sein.",
        "Zaun zurücksetzen|Zweiten Zaun bauen", "Der Schuh passt wieder genau bis an den Zaun.|Zwischen den beiden Zäunen hat sich ein Huhn häuslich eingerichtet.", "Weil der Zaun keinen Schritt gewichen ist, glaubt {n} allmählich selber, der Schuh sei gewachsen."),
    // 4 The ladder.
    ("{n} möchte die verliehene Leiter zurück.", "Wie viele Winter ist es schon her, dass ich {a} meine Leiter geliehen hab? Ich weiß es selber nicht mehr.", "Die gehört bei uns längst zur Familie!",
        "{a} gibt sie zurück|Kauf dir eine neue", "{a} hat die Leiter endlich wieder zurückgebracht.|Kaum hat {n} eine neue Leiter, wirft {a} auch schon ein Auge darauf.", "Die Leiter bleibt bei {a} und {n} kommt nicht mehr durchs Dachfenster ins Haus."),
    // 5 One shoe.
    ("{n} hat am Brunnen einen einzelnen Schuh gefunden.", "Der linke Schuh hier passt mir! Hat wer den rechten gesehen?", "",
        "Such den rechten|Hüpf doch", "{n} hat den rechten Schuh gefunden, am eigenen Fuß.|Wer {n} auf einem Schuh durchs Dorf hüpfen sieht, hüpft gleich mit.", "Weil der Schuh sowieso gedrückt hat, hat {n} ihn wieder an den Brunnen gelegt."),
    // 6 The pig.
    ("{n}s Schwein läuft davon.", "Mein Schwein läuft in den Wald und schaut sich immer wieder nach mir um. Soll ich hinterher?", "",
        "Schwein heimholen|Schwein ziehen lassen", "Das Schwein ist wieder da, doch von {n} will es noch nichts wissen.|{n} hat dem Schwein hinterhergewinkt und es im Wald laufen lassen.", "Das Schwein kam heim und tat, als wär {n} weg gewesen."),
    // 7 The pig visits.
    ("Das Schwein ist auf Besuch", "Mein Schwein hat Besuch mitgebracht. Deck ich für zwei?", "",
        "Deck ihnen den Tisch|Grüß es schön", "Die beiden haben den Trog bis auf den letzten Krümel leer gefressen.|Die beiden sind zurück im Wald und wollen zu Ostern wiederkommen.", "Die beiden Schweine haben lange auf {n} gewartet und sind dann zusammen abgezogen."),
    // 8 The mouse.
    ("{n} vermutet eine Maus im Brot.", "Heut früh saß eine Maus im Teig. Das Brot ist schon fertig, wo ist denn die Maus geblieben?", "",
        "Schau ins Brot|Sag es keinem", "Die Maus hat sich im Brot satt gefressen und ist längst wieder weg.|{n} hat so laut vor der Maus gewarnt, dass man’s noch am Brunnen gehört hat.", "{n} isst heute lieber Suppe und überlässt das Brot der Maus."),
    // 9 The beard.
    ("{n} hat noch Eintopf im Bart.", "{a} riecht noch den Eintopf in meinem Bart. Hab ich beim Abwischen was übersehen?", "Ich würd den Eintopf von vorgestern überall wiedererkennen!",
        "Wasch den Bart|Iss den Bart leer", "Seit der Bart gewaschen ist, riecht er bloß noch nach Brunnenwasser.|{n} hat den Bart leer gegessen und ist satt bis übermorgen.", "{n} hebt den Rest im Bart für später auf."),
    // 10 The weather frog.
    ("{n} hat einen Frosch nach dem Wetter gefragt.", "Ich hab den Frosch gefragt, ob’s regnen wird, und er hat gequakt. Das heißt doch gewiss Ja?", "",
        "Vorhersage aushängen|Zweiten Frosch fragen", "Am Brunnen hängt die Vorhersage, und alle wollen wissen, was „Quak“ heißt.|Seit der zweite Frosch genauso gequakt hat, rechnen alle mit Regen.", "Als der Frosch baden geht, ist sich {n} sicher, dass es regnen wird."),
    // 11 The wish.
    ("{n} will einen Taler aus dem Brunnen holen.", "Ich hab einen Taler in den Brunnen geworfen und ihn mir gleich wieder zurückgewünscht. Wo bleibt der denn?", "",
        "Noch einen Taler geben|Taler herausfischen", "Der zweite Taler liegt im Brunnen neben dem ersten.|Statt des Talers hat {n} einen Frosch aus dem Brunnen gefischt.", "{n} steht noch am Brunnen und wartet, dass der Taler wieder auftaucht."),
    // 12 The carved steward.
    ("{a} hat den hölzernen Vogt verheizt, den {n} geschnitzt hat.", "Drei Wochen hab ich gebraucht, um den Vogt aus Eichenholz zu schnitzen. Und da verheizt ihn {a}!", "An der Nase hab ich ihn noch erkannt, da brannte er schon.",
        "Schnitz ihn noch mal|Schnitz lieber {a}", "Dem zweiten Vogt ist ein ganzer Ast als Nase geblieben.|Seit {n} das Ebenbild von {a} geschnitzt hat, traut sich keiner mehr, den Ofen anzuheizen.", "{n} meißelt den Vogt diesmal in Stein, und das kann dauern."),
    // 13 The egg.
    ("{n} fordert von {a} ein geliehenes Ei zurück.", "Seit Ostern schuldet mir {a} ein Ei. Hätt ich’s damals ausbrüten lassen, hätt ich längst ein Huhn!", "Woher sollt ich denn beim Essen wissen, was aus dem Ei noch alles geworden wär?",
        "Huhn zurückgeben|Ei zurückgeben", "{n} wartet schon gespannt auf das erste Ei vom neuen Huhn.|{n} hat das geliehene Ei hart gekocht zurückbekommen.", "{a} schuldet {n} immer noch ein Ei und nächstes Jahr womöglich schon zwei Hühner."),
    // 14 The tooth.
    ("{n} hat einen lockeren Zahn an der Tür festgebunden.", "Mein Wackelzahn hängt an der Türklinke. Macht einer die Tür zu, bevor ich’s mir anders überlege?", "Ich würd die Tür ja zumachen, nur klemmt sie ausgerechnet jetzt!",
        "Tür zu!|Sing dem Zahn was vor", "Der Zahn hängt an der Klinke, und im Mund ist endlich Ruhe.|{n} singt so laut gegen die Zahnschmerzen an, dass auch {a} die Zähne wehtun.", "{n} hat sich losgebunden und den Zahn an der Tür hängen lassen."),
    // 15 Granny.
    ("{n} glaubt, dass der Mond Warzen verursacht.", "Die Großmutter sagt, bei Vollmond bekommt man Warzen. Woher weiß sie das bloß ohne Spiegel?", "Verrat ihr bloß nichts davon!",
        "Behalt es für dich|Schenk ihr einen Spiegel", "{n} sagt nichts über die Warzen und zeigt bloß auf den Mond.|Seit die Großmutter den Spiegel gefunden hat, hört man sie drinnen lachen.", "Die Großmutter hat natürlich wieder jedes Wort gehört."),
    // 16 The hat.
    ("{n}s Hut ist unterwegs", "Mein Hut ist fortgeflogen! Dabei war er noch ganz neu, als mein Vater ihn bekam.", "Ich find ja, dem Baum steht der Hut sogar besser.",
        "Hinterherlaufen|Fliegen lassen", "{n} hat den Hut wieder, nur hat ihn der Ast ordentlich ausgeleiert.|Der Hut fliegt weiter, und {n} trägt einen Topf auf dem Kopf.", "Seit der Wind den Hut mitgenommen hat, grüßt {n} mit der flachen Hand."),
    // 17 The cabbage.
    ("{n} hat den größten Kohl im Beet Vogt genannt.", "Verratet dem Vogt bloß nicht, dass ich den dicksten Kohl nach ihm benannt hab!", "",
        "Zeig ihn allen|Ernten", "Alle haben den dicken Kohl bestaunt, nur dem Vogt hat keiner verraten, wie er heißt.|Der dicke Kohl namens Vogt liegt wohlbehalten im Lager.", "Der Kohl namens Vogt darf im Beet noch ein bisschen dicker werden."),
    // 18 The snails.
    ("Am Brunnen kannst du auf ein Schneckenrennen wetten.", "Auf welche Schnecke wettet Ihr, auf Blitz oder auf Morgen? Blitz nimmt schon seit gestern Anlauf.", "Meine heißt Morgen, und ich wette, die gewinnt!",
        "Auf Blitz wetten|Auf Morgen wetten|Rennen absagen", "Blitz gewinnt das Schneckenrennen um ein Fühlerhorn und bringt dir 2 Taler ein.|Blitz ist umgedreht und dein Einsatz ist weg. Die Schnecke hatte wohl was vergessen.|Deine Schnecke Morgen hat gewonnen und du bekommst die 2 Taler sogar noch heute!|Weil die Schnecke Morgen zu spät ankommt, verlierst du deinen Einsatz.|Während {n} und {a} wieder arbeiten, machen die Schnecken das Rennen unter sich aus.", "Das Rennen fällt aus, auch wenn die Schnecken noch unterwegs sind."),
    // 19 The hole in the bucket.
    ("Der Eimer von {n} hat ein Loch.", "Soll ich einen neuen Eimer kaufen oder den ganzen Tag den Daumen ins Loch halten?", "Ich sag seit Jahren: Kauf einen Topf.",
        "Kauf einen Eimer|Halt den Daumen rein", "Beim neuen Eimer fehlt {n} beinahe das vertraute Tropfen.|Solange {n} den Daumen ins Loch hält, bleibt der Eimer dicht.", "{n} läuft mit dem Eimer heim, so schnell es geht, damit noch Wasser drin bleibt."),
    // 20 The song.
    ("{n} hält sich wegen des Gesangs von {a} die Ohren zu.", "Den ganzen Tag singt {a} vom Schnittlauch, und außer „Schnittlauch“ kommt in dem Lied kein Wort vor!", "Soll ich dir mein Lied vom Schnittlauch noch mal vorsingen?",
        "Sing doch mit|Ein neues Wort, bitte", "Die beiden singen „Schnittlauch“ schon zweistimmig.|{a} singt dasselbe Lied noch einmal, diesmal vom Lauch.", "Obwohl {n} nur ganz leise mitgesummt hat, hat {a} es gehört."),
    // 21 The apples.
    ("{n} und {a} wissen nicht, wie sie drei Äpfel teilen sollen.", "Wie sollen wir denn zu zweit drei Äpfel gerecht aufteilen?", "Wenn’s hilft, ess ich heut gern für zwei!",
        "Dem Vogt geben|Um den Apfel laufen", "Nach langem Überlegen hat der Vogt den dritten Apfel selbst gegessen.|{n} war schneller und bekam den dritten Apfel. Für {a} blieb nur der Stiel.", "Sie haben so lange geteilt, bis aus den Äpfeln Mus wurde."),
    // 22 The bees.
    ("{n} traut sich kaum zu atmen, weil auf dem Kopf von {a} ein ganzer Bienenschwarm sitzt.", "Auf dem Kopf von {a} sitzt ein ganzes Bienenvolk samt Königin!", "Ich hab mich schon gewundert, warum es beim Nachdenken so summt.",
        "Kopf unter Wasser!|Stillhalten", "Sobald {a} am Brunnen ankam, sind die Bienen davongeflogen.|Seit die Bienen weg sind, hat {a} endlich wieder Ruhe im Kopf.", "{a} wartet, bis die Bienen abziehen, und grüßt nur noch mit den Augen."),
    // 23 The puddle.
    ("Vor {n}s Tür ist ein See", "In der Pfütze ist mein Schemel verschwunden. Und heut früh hat er geblubbert.", "",
        "Grabt ihn aus|Warte auf Ebbe", "{n} hat zwei Schemel aus der Pfütze geholt, obwohl nur einer fehlte.|{n} wartet noch immer darauf, dass in der Pfütze endlich Ebbe ist.", "Um die Pfütze zu umgehen, steigt {n} hinten aus dem Fenster."),
    // 24 The snowman.
    ("Der Schneemann schaut so streng", "Ich wollt einen Schneemann bauen, der aussieht wie der Vogt. Nach dem Bauch war kein Schnee mehr übrig.", "Am Bauch erkennt man ihn doch schon!",
        "Kopf ergänzen|Ohne Kopf lassen", "Der Schneemann hat einen noch größeren Kopf als der Vogt.|Ohne Kopf sieht der Schneemann eigentlich ganz freundlich aus.", "Der Vogt hat den Schneemann gegrüßt und wartet noch auf Antwort."),
    // 25 The snowball.
    ("{a} hat einen Schneeball durch den Kamin geworfen.", "{a} hat aus dreißig Schritt einen Schneeball durch unseren Kamin genau in die Suppe geworfen!", "Das waren doch mindestens vierzig Schritt!",
        "Wirf zurück|Vertragt euch", "Beim Schneeballwerfen steht’s unentschieden und die Suppe ist inzwischen kalt.|Die beiden haben sich vertragen, und {a} zeigt {n}, wie man so weit wirft.", "Seit {n} den Kamin zugedeckt hat, kratzt der Rauch im Hals."),
    // 26 The pot is spent.
    ("{n} hat das Geld aus dem Münztopf ausgegeben.", "Für die Taler aus dem Topf hab ich einen Hut gekauft. Der Topf sah obenrum so kahl aus!", "",
        "Hier, für die Feder|Tanz mit dem Hut", "Auf dem Hut vom Münztopf steckt sogar eine Feder.|Beim Tanzen mit dem Topf lässt {n} sich lieber führen.", "Keiner traut sich, {n} zu sagen, dass der Hut dem Topf besser steht."),
    // 27 The lid.
    ("{n} hat nur den Deckel vom Münztopf behalten.", "Vom ganzen Schatz blieb mir bloß der Deckel, und der passt auf keinen Topf im Haus!", "",
        "Behalt ihn als Schild|Wein ruhig", "{n} trägt den Deckel wie einen Schild und meint, man rieche noch die Taler daran.|{n} hat fast den ganzen Deckel mit Tränen gefüllt.", "{n} sucht zum Deckel einen Topf mit genug Talern für eine Hochzeit."),
    // 28 Half and half.
    ("{a} möchte einen Teil von {n}s Münzen.", "Mir gehört die Hälfte der Münzen, und davon will {a} wieder die Hälfte. Wo hört das auf?", "Na, bei mir ist Schluss mit dem Teilen!",
        "Grab nach einem zweiten|Gib {a} die Hälfte", "{n} ist stolz auf das schöne Loch, auch wenn kein zweiter Topf darin lag.|{n} hat die Hälfte der Hälfte an {a} abgegeben. Zum Glück ist noch was übrig.", "Die beiden sind immer noch am Teilen, weil einer jedes Mal von vorn zu zählen anfängt."),
    // 29 The captain.
    ("Humpel sucht eine Aufgabe als Wache.", "Wenn Ihr mich braucht, steh ich gern am Brunnen Wache. Soll ich gleich anfangen?", "",
        "Bewach den Brunnen|Schreib dem Feind", "Humpel lässt den Brunnen nicht aus den Augen, als könnt der ihm davonlaufen.|Humpel hat dem Feind einen freundlichen Brief im Wald hinterlassen.", "Seit Humpel sich selbst zum General befördert hat, grüßt er besonders feierlich."),
    // 30 Lost on purpose.
    ("{n} will sich noch einmal suchen lassen.", "Ich möcht mich noch mal verlaufen und hab mir schon ein Brot mitgenommen. Ruft Ihr wieder so laut?", "Wir haben vier Stunden gerufen!",
        "Eine Stunde erlauben|Im Dorf bleiben", "{n} ist mit vollem Bauch wieder heimgekommen.|Im Garten hat sich {n} gleich zweimal im Kohl verlaufen.", "{n} war zurück, bevor jemand mit der Suche anfing. Wie soll denn das Verlaufen Spaß machen, wenn einen keiner sucht?"),
    // 31 Talks asleep.
    ("{a} redet nachts im Schlaf mit einem Schaf.", "Seit der Hochzeit redet {a} im Schlaf mit dem Schaf. Ich fürcht, die beiden reden über mich.", "Mit dem Schaf? Hat es was gesagt?",
        "Frag das Schaf|Antworte als Schaf", "Als {n} das Schaf gefragt hat, hat es nur lange zurückgeschaut.|Kaum hat {n} geblökt, hat {a} auch schon Ja gesagt.", "Sobald das Gespräch mit dem Schaf anfängt, zieht sich {n} die Decke über die Ohren."),
    // 32 The ribbon.
    ("{n} vermisst den Schnürsenkel, den {a} als Siegerband trägt.", "{a} trägt meinen Schnürsenkel als Siegerband! Mir rutscht der Schuh vom Fuß, und alle klatschen!", "Den Knoten hab ich aber selber gemacht!",
        "Hol ihn dir|Kauf zwei neue", "{n} hat den Schnürsenkel zurück, aber der Sieg bleibt bei {a}.|Mit den neuen Senkeln kann {n} endlich wieder laufen, ohne den Schuh zu verlieren.", "Beim Flicken hat {n} den Schuh aus Versehen am Boden festgenagelt."),
    // 33 Since the bucket.
    ("{n} beschwert sich über das Wecken mit Wasser.", "Seit dem Guss aus dem Eimer schlaf ich mit dem Hut auf dem Kopf und lass ein Auge offen. Bei wem kann ich mich da beklagen?", "",
        "Beim Eimer|Beim Vogt, der war es", "{n} hat dem leeren Eimer gründlich die Meinung gesagt.|Inzwischen glaubt {n}, dass der Vogt an allem schuld ist.", "{n} schläft weiter mit Hut und behält den Eimer im Auge."),
    // 34 The tree groans.
    ("Ein Baum hat gestöhnt", "Wie kann der Baum denn schon stöhnen, wenn ich noch gar nicht angefangen hab?", "",
        "Verbeug dich und hack|Red mit ihm", "Bei der Verbeugung hat {n} gleich gemerkt, dass das Stöhnen aus dem eigenen Kreuz kam.|Der Baum hat {n} erzählt, wie ihm früher jedes Frühjahr die Rehe die frischen Triebe abgefressen haben.", "{n} fällt nur noch Bäume, die keinen Laut von sich geben."),
    // 35 The fish.
    ("Ein Fisch hat gezwinkert", "Der Fisch hat mir zugezwinkert. Wie macht der das bloß ohne Augenlider?", "",
        "Fang ihn!|Zwinker zurück", "Von den drei Fischen, die {n} gefangen hat, konnte nur einer zwinkern.|Beim Davonschwimmen hat der Fisch zum Abschied noch mal gezwinkert.|Jedes Mal, wenn {n} zwinkert, scheint der ganze See zurückzuzwinkern.", "{n} ließ den Fisch in Ruhe und sah den ganzen Tag höflich weg."),
    // 36 The plank.
    ("{n} hat ein Brett zu kurz gesägt.", "Dreimal hab ich es abgesägt, und es ist immer noch zu kurz!", "",
        "Säg am anderen Ende|Verkauf es als Löffel", "Nun ist das Brett an beiden Enden zu kurz.|Der neue Löffel für den Vogt ist so groß geworden, dass er durch keine Tür passt.", "Für den Ofen war das Brett von {n} gerade lang genug."),
    // 37 The scarecrow.
    ("Die Vogelscheuche lockt Krähen an.", "Die Krähen finden meine Vogelscheuche so mager, dass sie ihr schon Futter bringen!", "Mir haben sie noch nie was gebracht.",
        "Stell dich daneben|Mach ihr ein böses Gesicht", "Zum ersten Mal haben die Krähen auch {n} zwei Körner abgegeben.|Seit die Vogelscheuche so mürrisch schaut wie {a} am frühen Morgen, bleiben die Krähen weg.", "Die Krähen haben die Vogelscheuche so gut gefüttert, dass sie schon dicker ist als {n}."),
    // 38 The stone.
    ("Ein Stein hat ein Gesicht", "Der Stein sieht aus wie meine Schwiegermutter. Ich hab mich vor lauter Schreck gleich entschuldigt.", "",
        "Dreh ihn um|Stell ihn vor die Tür", "Dreht man den Stein um, schaut einen der Schwiegervater an.|Seit der Stein vor der Tür von {n} steht, hat sich kein Einbrecher mehr blicken lassen.", "{n} hat den Stein gegrüßt und klopft lieber an einem andern weiter."),
    // 39 The barber.
    ("Der Topf sitzt auf {a}s Kopf fest.", "Zum Haareschneiden hab ich {a} einen Topf aufgesetzt. Nun bekomm ich ihn nicht mehr herunter!", "Warum ist es hier drin so dunkel?",
        "Topf abziehen|Topf auflassen", "Als der Topf endlich vom Kopf von {a} rutschte, hat’s so laut geploppt, dass man’s im ganzen Dorf gehört hat.|{a} tanzt mit dem Topf, weil es dabei so schön scheppert.", "Seit {a} den Topf auf dem Kopf hat, klingt alles doppelt so laut."),
    // 40 The ghost.
    ("{n} hört ein Heulen an der Burg.", "Erst dacht ich, an der Burg heult der Wind, und dann ruft der Wind auf einmal „Autsch“!", "",
        "Einer klopft mal an|Sag huuu zurück", "Der Vogt ist im Dunkeln mit dem großen Zeh an die Truhe gestoßen.|Als der Wind im Dunkeln zu lachen anfing, ist {n} nach Hause gerannt wie noch nie.", "An der Burg hat wieder einer „Autsch“ gerufen und dann geflucht, wie’s der Wind gewiss nicht kann."),
    // 41 The moon in the well.
    ("Der Mond ist in den Brunnen gefallen", "Der Mond ist in den Brunnen gefallen! Einer muss ihn rausholen, sonst ist morgen kein Vollmond!", "",
        "Schöpf ihn raus|Lass ihn baden", "{n} hat den Mond wieder an den Himmel geschöpft und ist mächtig stolz darauf.|Damit der Mond in Ruhe baden kann, hat {n} sich höflich umgedreht.", "Als eine Wolke den Mond verdeckte, konnte {n} ihn auch im Brunnen nicht mehr sehen."),
    // 42 The wrong window.
    ("{n} singt ein Liebeslied vor dem Lager.", "Seit drei Wochen sing ich unter diesem Fenster. Sie ist wohl recht schüchtern, ich hab noch kein Wort von ihr gehört.", "",
        "Tiefer singen|Auf das Lager hinweisen", "Von dem ganzen Ständchen hat bloß der Kohl im Lager etwas mitbekommen.|{n} singt inzwischen vor einem Wohnhaus, nur stimmt das Fenster noch immer nicht.", "{n} wartet noch darauf, dass der Kohl zum Heiratsantrag Ja sagt."),
    // 43 Under the bed.
    ("Unter {n}s Bett atmet einer", "Will der Bruno weiter unter meinem Bett schlafen, dann soll er mir auch Miete zahlen!", "Ich hoffe doch sehr, dass da bloß der Hund unterm Bett liegt.",
        "Seht unters Bett|Er soll Miete zahlen", "Unterm Bett lag wirklich bloß der Hund, und der hört seitdem auf Bruno.|Bruno hat die Miete mit einem Knochen bezahlt.", "Bruno hat sich unter dem Bett die Seite an der Wand ausgesucht und darf bleiben."),
    // 44 The missing star.
    ("{n} vermisst beim Zählen einen Stern.", "Zählt Ihr die Sterne mit mir? Ich bin fast sicher, dass gestern noch einer mehr da war.", "",
        "Zähl noch mal|Weck den Vogt", "Endlich ist der vermisste Stern hinter dem Schornstein wieder aufgetaucht.|Der Vogt hat sogar unter seiner Bettdecke nach dem fehlenden Stern gesucht.", "Beim Sternezählen ist {n} noch bis „ganz viele“ gekommen und dann eingeschlafen."),
    // 45 The stomach.
    ("{n} hat nachts Hunger und bittet um Fisch.", "Ich bin vor Hunger aufgewacht. Darf ich etwas Fisch aus dem Lager holen?", "",
        "Fisch geben|Bis zum Frühstück warten", "{n} hat Fisch gegessen und schläft wieder.|{n} muss mit dem Essen noch warten.", "{n} hat keinen Fisch bekommen."),
    // 46 The washing.
    ("{n} wäscht im Dunkeln", "Seh ich im Dunkeln keinen Fleck mehr, dann ist das Hemd doch sauber, oder?", "",
        "Klar, alles sauber|Zeig das bei Tag", "Erst als das Hemd sauber war, fiel {n} auf, dass es jemand anderem gehörte.|{n} will die Flecken morgen bei Tageslicht noch einmal auswaschen.", "{n} schrubbt immer noch an denselben hartnäckigen Flecken."),
    // 47 The fox.
    ("{n} hat einen Fuchs beim Lesen erwischt.", "Als ich um die Ecke kam, hat der Fuchs doch tatsächlich so getan, als würde er lesen!", "",
        "Verjag ihn|Frag, was er liest", "Bevor der Fuchs weglief, hat er noch ein Eselsohr in die Seite gemacht.|{n} hat dem Fuchs über die Schulter geschaut und ein ganzes Buch voll Hühner entdeckt.", "Der Fuchs liest weiter, weil er unbedingt wissen will, wie die Geschichte ausgeht."),
    // 48 The snoring.
    ("Das Schnarchen hält {n} wach.", "Ich könnt bei dem Schnarchen ja einschlafen, wenn der eine nicht immer aus dem Takt käme!", "Chrrr … chrrr … und … chrrr …",
        "Weck den Letzten|Mach Musik dazu", "Statt zu schnarchen, erzählt {a} den andern, warum es mit dem Einschlafen nicht recht gehen will.|{n} spielt auf der Flöte so gut zum Schnarchen mit, dass es fast wie Musik klingt.", "Kaum schläft {n}, schon schnarcht da noch jemand aus dem Takt."),
    // 49 The letter.
    ("{n} hat einen Liebesbrief mit einem gemalten Huhn gefunden.", "Auf meinem Liebesbrief ist bloß ein Huhn, aber so lieb hat mich noch nie eins angeschaut!", "Du sollst doch mich auf dem Brief erkennen und kein Huhn!",
        "Bring ihn zurück|Mal eins zurück", "Als {a} das gemalte Huhn gesehen hat, sind sogar die Ohren rot geworden.|Den Hahn, den {n} gemalt hat, hat {a} gleich übers Bett gehängt.", "{n} hat den Brief mit dem Huhn zum Schlafen unters Kissen gelegt."),
    // 50 The dream of fire.
    ("{n} hat von Feuer geträumt und schnuppert jetzt an jeder Tür.", "Ich hab geträumt, es brennt, und schnuppere seither an jeder Tür. Drei Häuser hab ich noch.", "",
        "Weitersuchen|Das Hemd raucht nicht", "An keiner der Türen hat {n} Rauch gerochen, bloß gebratene Zwiebeln.|{n} hat vorsichtshalber einen Eimer ans Bett gestellt und ist gleich hineingetreten.", "Auf der Suche nach Rauch ist {n} mit der Nase an der letzten Tür eingeschlafen."),
    // 51 The spoon.
    ("{n} kann sich nach dem Bücken nicht mehr aufrichten.", "Seit ich mich nach dem Löffel gebückt hab, komm ich nicht mehr hoch. Reicht Ihr mir die Hand?", "",
        "Zieht {n} hoch!|Dann iss da unten", "{n} steht wieder aufrecht und lässt den Löffel lieber liegen.|{n} isst am Boden, und die Katze schaut bei jedem Bissen zu.", "{n} hat sich von allein wieder aufgerichtet. Diesmal hebt jemand anders den Löffel auf."),
    // 52 The glow-worm.
    ("{n} hat ein Glühwürmchen im Glas.", "Mein Glühwürmchen heißt Kerze und blinkt, wenn ich lüge. Soll ich’s beim Vogt versuchen?", "",
        "Lass es fliegen|Frag damit den Vogt", "Seit {n} das Glühwürmchen freigelassen hat, trauen sich alle wieder zu flunkern.|Als der Vogt {n} versichert hat, er sei fleißig bei der Arbeit, hat das Glühwürmchen den ganzen Platz erhellt.", "Weil {n} so lange geschwiegen hat, blieb das Glühwürmchen dunkel."),
    // 53 The lake burps.
    ("Der See hat gerülpst", "Habt Ihr auch gehört, wie laut da eben was im See gerülpst hat?", "",
        "Rülps zurück|Sag Gesundheit", "Seit {n} genauso laut geantwortet hat, hört man vom See nichts mehr.|Aus dem See hat’s „Danke“ zurückgeblubbert.", "Vom See hört {n} nichts mehr, doch riechen kann man’s bis hierher."),
    // 54 The dream about the steward.
    ("{n} hat vom Vogt als Pferd geträumt.", "Mir hat geträumt, unser Vogt wär ein Pferd und hätt den lieben langen Tag gearbeitet!", "",
        "Erzähl es allen|Sag es ihm nicht", "Seit {n} den Traum im Dorf erzählt hat, legen die Leute dem Vogt Äpfel vor die Tür.|{n} sagt nichts und wiehert bloß, wenn der Vogt kommt.", "Als {n} es dem Vogt erzählt hat, wollte der unbedingt wissen, ob er wenigstens schnell war."),
    // 55 The sock.
    ("Es fehlt ein linker Socken", "Mein linker Socken ist fort, und {a} trägt gleich zwei übereinander. Das fällt doch auf!", "Mir war an beiden Füßen kalt.",
        "Tanz den Fuß warm|Socken her!", "{n} tanzt sich den Fuß warm und {a} klatscht mit den Socken dazu.|{n} hat wieder zwei Socken, nur sind’s zwei rechte.", "Von Weitem könnt man meinen, {n} hätt auch am angemalten Fuß einen Socken an."),
    // 56 The hen.
    ("Ein Huhn grüßt nicht mehr", "Seit ich gestern das Ei gegessen hab, schaut mich das Huhn nicht mehr an. Soll ich mich entschuldigen?", "",
        "Entschuldige dich|Ei ist Ei", "Ob das Huhn zur Versöhnung genickt hat oder bloß ein Korn aufpicken wollte, weiß keiner so recht.|Seither schauen auch die andern Hühner weg.", "Das Huhn und {n} tun beide so, als sähen sie einander nicht."),
    // 57 Both woke the cock.
    ("{n} und {a} haben den Hahn zu früh geweckt.", "{a} und ich waren heut früh noch vor dem Hahn wach und haben ihn aus dem Schlaf gerissen!", "Ich stand doch schon vor dir hier, du hast mich bloß nicht gehört!",
        "Zurück auf Anfang|Trinkt was drauf", "Die beiden haben sich noch einmal hingelegt, doch diesmal hat {a} beim Aufstehen geschummelt.|{n} und {a} stoßen schon beim Frühstück auf den neuen Morgen an.", "Morgen darf der Hahn zur Belohnung mal ausschlafen."),
    // 58 The hungry ghost.
    ("Am Lager spukt es", "Der hungrige Geist in unserem Lager hört sich verdächtig nach meinem Schwager an.", "",
        "Ruf den Geist beim Namen|Wasser gegen Geister!", "Der Schwager hat gestanden, dass er im Lager gespukt hat.|Das Wasser war für den Geist bestimmt, doch den ganzen Eimer hat {n} abbekommen.", "Der Geist hat sich satt gegessen und ist heimgegangen, bloß zwei Häuser weiter."),
    // 59 The stool.
    ("{n} hat einen Schemel mit fünf Beinen gebaut.", "Ich hab meinem neuen Schemel gleich ein Bein mehr gegönnt, falls mal eins abbricht.", "Erst soll sich {n} draufsetzen, dann trau ich mich auch.",
        "Bau noch einen|Schenk ihn {a}", "Ausgerechnet der zweite Schemel von {n} wackelt auf seinen vier Beinen.|{a} hat sich auf den neuen Schemel gesetzt und bisher hält er.", "Schon als sich {n} zum ersten Mal draufgesetzt hat, war das fünfte Bein nötig."),
    // 60 Who greets first.
    ("{n} und {a} warten darauf, dass der andere zuerst grüßt.", "Seit vorgestern warten {a} und ich darauf, dass der andere zuerst grüßt. Wer soll denn anfangen?", "Ich hab dir doch zugenickt, jedenfalls hab ich’s mir ganz fest vorgenommen.",
        "Gleichzeitig grüßen|Lauter grüßen", "{a} hat zuerst guten Morgen gesagt, und so konnte {n} endlich zurückgrüßen.|Die beiden grüßen so laut, dass das halbe Dorf antwortet.", "Beide wünschen dem Brunnen einen guten Morgen und hoffen, dass er den Gruß weitergibt."),
    // 61 The cat.
    ("{n} und {a} streiten darüber, wem die Katze gehört.", "Meine Katze heißt Mieze und bei {a} heißt sie Gertrud. Wo wohnt sie denn nun?", "Bei mir daheim rührt Gertrud jedenfalls keinen Fisch an.",
        "Die Katze wählen lassen|Den Tag aufteilen", "Die Katze ist zum Vogt gezogen und lässt sich mit „Herr Vogt“ anreden.|Die Katze wohnt vormittags bei {n} und nachmittags bei {a}. Abends weiß sie von nichts.", "Die Katze frisst bei beiden und schläft bei einem Dritten."),
    // 62 The town has grown round the house.
    ("{n} findet nicht heim", "Mein Haus ist weg! Gestern stand es noch am Dorfrand.", "Dein Haus steht noch an derselben Stelle, nur der Dorfrand ist weiter weg als früher.",
        "Zeig {n} den Weg|Häng ein Brett ans Haus", "Nach vierzig Schritten hat {n} endlich die eigene Haustür gefunden.|Seit auf dem Brett „Hier“ steht, wollen alle genau da wohnen.", "{n} hat die eigenen Nachbarn für Fremde gehalten und bei ihnen angeklopft."),
    // 63 Who goes first.
    ("Zwei kommen nicht aneinander vorbei", "Wer muss hier ausweichen? In der Stadt gibt’s doch gewiss eine Regel dafür.", "Ich komm doch von rechts, auch wenn ich umkehr und von der andern Seite komm!",
        "Einen Umweg machen|Tiefer verbeugen gewinnt", "Nach dem Umweg steht {n} den Leuten am Brunnen im Weg.|{a} hat sich am tiefsten verbeugt und kommt nicht mehr hoch.", "Die beiden wollten einander Platz machen und sind wieder auf dieselbe Seite getreten."),
    // 64 A lane of one's own.
    ("{n} möchte eine Gasse nach sich benennen.", "Darf ich die Gasse {n}gasse nennen? Sie fängt bei mir an und hört bei mir auf.", "",
        "So soll sie heißen|Nenn sie nach dem Vogt", "Die {n}gasse hat ein einziges Haus und keine Kurve.|Die Sackgasse heißt fortan Vogtgasse.", "{n} grübelt, wie der Bote das Haus in der Gasse ohne Namen finden soll."),
    // 65 The guide.
    ("{n} bietet eine Stadtführung an.", "Für einen Taler zeig ich Euch links die Burg. Dreht Ihr Euch um, ist rechts auch die Burg!", "So lang wohn ich schon hier, und noch nie hab ich nach rechts geschaut!",
        "Führung bezahlen|Alle mitnehmen", "Am Ende der Führung fragt {a} nach dem Ausgang.|Auf der Führung haben alle zum ersten Mal so richtig über die Burg gestaunt.", "{n} hat sich nach der eigenen Führung sogar Trinkgeld gegeben."),
    // 66 All is asleep.
    ("{n} ruft die Stunde aus", "Hört, ihr Leute! Es ist Nacht, und alles schläft!", "Bis eben hab ich noch geschlafen!",
        "Flüster es|Ruf was Schönes", "{n} flüstert so leise, dass alle wach liegen und lauschen.|{n} ruft „Ich geh ins Bett!“ und bekommt Beifall aus allen Fenstern.", "{n} ist beim Ausrufen der Stunde im Stehen eingeschlafen."),
    // 67 Crows for pigeons.
    ("{n} will den Krähen das Gurren beibringen.", "Bis wir richtige Stadttauben haben, könnten doch die Krähen schon mal das Gurren üben.", "",
        "Noch mal, mit Gurren|Lass sie gehen", "Die Krähen geben sich alle Mühe, aber ihr Gurren hört sich noch an wie Husten.|Die Krähen sind auf und davon und üben das Gurren wohl in der nächsten Stadt.", "{n} hat es aufgegeben, den Krähen das Gurren beizubringen."),
    // 68 A queue.
    ("Vor der Burg steht man an", "Ich steh schon ganz vorn und weiß immer noch nicht, wofür wir eigentlich anstehen. Wisst Ihr’s?", "Ich steh an, weil {n} ansteht.",
        "Brot ausgeben|Nichts verteilen", "{a} schwärmt noch von den letzten Brotlaiben. Gibt es bald wieder was?|Nach der langen Warterei muss {a} mit leeren Händen heim.", "Selbst {n} weiß nicht mehr, worauf alle warten, und so verläuft sich die Menge."),
    // 69 The monument.
    ("{n} steht als Denkmal vor der Burg.", "Bis wir ein richtiges Denkmal für die Stadt haben, könnt ich doch hier vorn stehen bleiben!", "",
        "Halt durch!|Schreib was drunter", "Mit der Krähe auf dem Kopf sieht das lebende Denkmal aus wie ein richtiges.|Am Denkmal hängt ein Schild mit der Aufschrift „Bitte nicht füttern“.", "Weil {n} nicht stillhalten konnte, wird es vorerst nichts mit dem Denkmal."),
    // 70 Number one.
    ("{n} verteilt Hausnummern", "Jedes Haus bekommt die Eins, dann gibt’s keinen Streit. Machen wir für {a} eine Ausnahme?", "Ich wohn in der Nummer eins, gleich neben der andern Nummer eins.",
        "{a} kriegt die Sieben|Lauter Einsen, fertig", "{a} hat die Sieben bekommen und sucht die andern sechs.|Weil jedes Haus die Nummer eins hat, sucht der Bote schon den ganzen Morgen nach der richtigen Tür.", "{n} hat sich schon bei der ersten Hausnummer verzählt."),
    // 71 People in towns do not greet.
    ("{n} grüßt nur noch mit Hut", "Wie hoch hebt man in der Stadt den Hut zum Gruß? Bis der Arm wehtut?", "Heut früh hat {n} noch mit der Ziege geredet.",
        "Heb ihn richtig hoch|Gib {a} den Hut", "Unter dem Hut kam tatsächlich nur der Kopf von {n} zum Vorschein.|Mit dem Hut auf dem Kopf grüßt {a} nicht einmal mehr {n}.", "{n} und {a} warten beide darauf, dass der andere zuerst den Hut zum Gruß hebt."),
    // 72 The crow misses its monument.
    ("Die Krähe sucht das lebende Denkmal von {n}.", "So oft, wie die Krähe wiederkommt, hält sie mich wohl schon für einen Baum!", "",
        "Dann steh ihr noch mal|Sag ihr die Wahrheit", "Die Krähe sitzt wieder auf {n} und lässt sich diesmal nicht einmal vom Blinzeln stören.|Die Krähe wollte bloß die Aussicht vom Denkmal genießen.", "Die Krähe hat sich den Vogt als neues Denkmal ausgesucht."),
    // 73 How many logs tonight.
    ("{n} fragt, wie viel Holz wir verheizen sollen.", "Wie stark sollen wir die nächsten zwei Tage heizen? Bei drei Scheiten muss ich nachzählen, ob ich noch alle Zehen hab.", "Beim Zählen meiner Zehen bin ich bloß bis neun gekommen!",
        "Kräftig heizen|Holz sparen", "{n} freut sich auf eine warme Stube. Zwei Tage lang verheizen wir dafür um die Hälfte mehr Holz als sonst.|Zwei Tage lang sparen wir 40 Prozent Brennholz, und {a} rückt schon näher an die Nachbarn heran.", "{n} heizt vorerst weiter wie bisher."),
    // 74 Somebody has thawed at the gate.
    ("{n} friert in der Kälte", "Mich friert so, habt Ihr ein Bett für mich? Eigentlich wollt ich weiter nach Süden.", "",
        "Dauerhaft aufnehmen|Für eine Nacht aufnehmen", "{n} zieht zu uns und freut sich über die erste warme Mahlzeit im Dorf.|{n} bekommt für eine Nacht ein Bett und was zu essen. Beinahe wär beim Essen die Nase in der Suppe gelandet.", "Auf der Suche nach einem Bett ist {n} nach Norden weitergezogen, statt wie geplant nach Süden."),
    // 75 The ice holds.
    ("{n} fragt, ob wir lieber angeln oder übers Eis rutschen wollen.", "Zünden wir am Ufer ein Feuer an, dann beißen die Fische schneller. Oder soll das Dorf zwei Tage lang auf dem Eis rutschen?", "",
        "Feuer zum Eisangeln anzünden|Auf dem Eis rutschen", "Zwei Tage lang lockt der Feuerschein die Fische ans Eisloch.|{n} zeigt dem ganzen Dorf, wie man übers Eis rutscht, und zwei Tage lang machen alle mit.", "Ohne Feuer am Ufer hüpft {n} vor Kälte von einem Fuß auf den anderen."),
    // 76 The purse is empty, and the tax is due.
    ("{n} kann die Steuer nicht bezahlen.", "Zweimal wart Ihr schon wegen der Steuer bei uns, und unser Beutel ist noch immer leer. Was sollen wir bloß tun?", "",
        "Die Schuld erlassen|Mehr Zeit geben|Trotzdem eintreiben", "{n} schuldet Euch nichts mehr und erzählt es schon im ganzen Dorf.|{n} hat noch acht Tage Zeit und will bis dahin alle Taler beisammenhaben.|{n} hat die letzten Taler hergegeben und ist weinend heimgegangen.", "{n} hat vergebens auf Eure Antwort gewartet und bleibt Euch die Steuer schuldig."),
];

/// Scenes of the night, in the order of szene.rs: the slip, what is on the mind of the first, and of the second; and again.
#[rustfmt::skip]
pub const SZENEN: &[[(&str, &str, &str); 2]] = &[
    [("{n} und {a} schleichen sich davon, um ein Weilchen für sich zu sein.", "Komm, solange die Kinder schlafen, haben wir ein bisschen Zeit für uns.", "Aber sei schön leise, sonst wollen sie gleich mitkommen."),
     ("Ein Ehepaar trifft sich am Brunnen wie vor der Hochzeit.", "Weißt du noch, wie weit wir früher zum Küssen in den Wald gelaufen sind?", "So weit tragen mich meine Schuhe nicht mehr, aber zum Brunnen schaffen wir’s noch.")],
    [("{n} schimpft mit dem Ofen", "Jeden Morgen um drei muss ich dich wieder anflehen, bis du mir endlich warm wirst!", ""),
     ("In der Backstube ist schon jemand wach. Das Dorf schläft noch.", "Ging ich morgens so schön auf wie der Teig, käm ich leichter aus dem Bett.", "")],
    [("{n} sagt dem See guten Morgen", "Ich sag den Fischen immer erst guten Morgen, bevor ich die Angel auswerf.", ""),
     ("Am Wasser steht schon {n}", "Um die Stunde beißen sie am besten, schwört ausgerechnet der, der noch im Bett liegt.", "")],
    [("{n} schleicht sich nachts aus dem Bett.", "Wenn Euch einer fragt, habt Ihr bloß eine kleine Maus gehört, ja?", ""),
     ("{n} schleicht auf leisen Sohlen zum Lager.", "Ich will doch bloß nachzählen, wie viel noch da ist, wenn ich mir zwei mitnehme.", "")],
    [("{n} steht im falschen Beet", "Ich könnt schwören, dass das Beet gestern noch zu meinem Garten gehört hat.", ""),
     ("Ein Beet wächst über Nacht", "Schieb ich den Rand wieder nur einen Schuh breit weiter, merkt’s auch heuer keiner.", "")],
    [("{n} zählt fremden Kohl", "Wie kommt’s bloß, dass bei denen elf Kohlköpfe wachsen und bei uns nur neun?", ""),
     ("Da kniet {n} beim Nachbarn im Kohl", "Wenn ich riech, womit die ihren Kohl gießen, bleib ich lieber bei Wasser.", "")],
    [("{n} übt heimlich tanzen", "Wie soll ich mich denn im Kreis drehen, wenn mir immerzu das Huhn vor die Füße läuft?", ""),
     ("Da tanzt einer ganz allein", "Ich will beim nächsten Fest endlich mal tanzen können, ohne dass jemand nach dem Bader ruft.", "")],
    [("Die Wache hat einen Igel gestellt.", "Bleib doch mal stehen und sag mir deinen Namen, du kleiner Stachelkerl!", ""),
     ("Die Wache verhört einen Igel", "Da rollt er sich auch noch ein! Ich hab doch bloß gefragt, was er hier treibt.", "")],
    [("{n} zeigt {a} den Mond", "Siehst du den großen gelben Mond da oben? Den hab ich ganz allein gefunden!", "Dann leg ihn bitte wieder zurück, wir müssen jetzt ins Bett."),
     ("{n} kennt die Namen fast aller Sterne und denkt sich die übrigen aus.", "Wenn ich mir einen Stern nicht merken kann, nenn ich ihn Klaus. Da oben sind schon ganz viele Kläuse.", "Und welcher davon schläft jetzt gleich?")],
    [("{n} zieht zum Schlafen nach draußen, weil {a} schnarcht.", "Wenn {a} drinnen einen ganzen Wald umsägt, schlaf ich lieber hier auf dem harten Boden.", "Ich schnarche doch gar nicht, ich hätt’s ja sonst gehört."),
     ("{n} hat das Kissen mit hinausgenommen und das Schnarchen drinnen gelassen.", "Ich schlaf heut bei den Schnecken, die sind leiser und lassen mir mehr von der Decke.", "Dann kann ich mich ja endlich mal ausstrecken.")],
    [("{n} und {a} trinken auf den, der die Zeche zahlt.", "Auf den, der heute zahlt! Wo ist der eigentlich?", "Der schlaue Hund hat sich heimgeschlichen, eh der Wirt die Zeche verlangt."),
     ("Zwei stoßen noch einmal an", "Das ist mein allerletztes Bier, auch wenn ich das beim vorigen Krug schon gesagt hab.", "Unter Freunden zählt man doch die Krüge nicht mit.")],
    [("{n} läuft vor dem eigenen Schatten davon.", "Das Ding ist so groß wie ich und macht mir alles nach! Wie werd ich’s bloß wieder los?", ""),
     ("{n} rennt und der eigene Schatten holt auf.", "Jetzt steht mein Schatten schon vor der Tür und lässt mich nicht rein!", "")],
    [("{n} holt Wasser im Hemd", "Ich wollt doch bloß schnell Wasser holen, bevor mich die Nachbarin im Hemd sieht.", ""),
     ("Am Brunnen holt jemand im Nachthemd Wasser. Die Nachbarn sind schon wach.", "Ich hätt zum Wasserholen doch lieber noch eine Hose anziehen sollen.", "")],
    [("{n} kommt spät nach Hause.", "Ich wollt wirklich nur kurz fort, und eh ich mich versah, war der ganze Nachmittag um.", "Wer ist da? Ich kenn keinen, der so spät kommt."),
     ("{n} klopft daheim an", "Lass mich doch rein, ich hab bei jedem Krug an dich gedacht!", "Dann denk draußen weiter.")],
    [("{n} singt unter einem Fenster", "Bestimmt macht sie gleich das Fenster auf, wenn ich noch eine Strophe singe.", "Das Lied kenn ich schon, wo hab ich denn bloß den Eimer hingestellt?"),
     ("{n} singt so laut für {a}, dass die ganze Nachbarschaft das Ständchen hört.", "Bei der zweiten Strophe schmelzen sie alle.", "Dann hol ich lieber rasch einen Eimer kaltes Wasser!")],
    [("{n} hämmert noch mitten in der Nacht.", "Ich wollt bloß einen Nagel einschlagen, und da verbiegt sich mir schon der zweite!", "Kannst du damit bitte bis morgen warten? Wir wollen schlafen!"),
     ("{n} versucht nachts ganz leise zu hämmern.", "Leise hämmern dauert doppelt so lang.", "Gib mir mal den Hammer, dann zeig ich dir, wie leise der sein kann.")],
    [("{n} und {a} rennen um die Wette", "Wer verliert, füttert morgen die Schweine!", "Warte! Ich war noch bei Achtung!"),
     ("Zwei Erwachsene rennen zum Brunnen", "Ich lauf nur so schnell, weil ich nicht mehr anhalten kann!", "Das gilt nicht, ich musste mitten im Rennen niesen!")],
    [("{n} weckt den Hahn", "Na, wie gefällt dir das, wenn dir einer so früh ins Ohr kräht?", ""),
     ("Heute kräht {n} zuerst", "Nach drei Jahren bin ich auch einmal dran mit dem Krähen!", "")],
    [("{n} fegt vor fremder Tür", "Wenn ich hier schon für die Nachbarn fege, sollen sie morgen auch erfahren, wer’s war.", ""),
     ("{n} fegt im Dunkeln vor der Tür der Nachbarn.", "Vor meiner Tür bin ich fertig. Da seh ich erst, wie viel es hier noch zu fegen gibt.", "")],
    [("{n} und {a} nehmen zum dritten Mal Abschied.", "Eigentlich wollt ich schon längst im Bett sein, aber eins muss ich dir noch erzählen.", "Jetzt bin ich aber neugierig, was hast du denn noch auf dem Herzen?"),
     ("Keiner geht zuerst", "Geh du zuerst, sonst redest du über mich.", "Ich red auch, wenn du dabei bist.")],
    [("{n} sucht die Laterne", "Halt mir das mal, ich brauch beide Hände zum Suchen. Wo steckt bloß die Laterne?", ""),
     ("{n} sucht mit der Laterne nach den eigenen Spuren.", "Die Spur kenn ich doch, da bin ich ja im Kreis gelaufen!", "")],
    [("{n} und {a} planen einen Turm mit Rutsche.", "Hier bauen wir einen Turm, von dem wir bis zum See runterrutschen können!", "Und wer putzt den?"),
     ("Zwei malen sich aus, wie schön ein eigenes Schloss am See wäre.", "Da kommt der See hin, da das Schloss und da endlich ein Abort.", "Fang mit dem an.")],
    [("{n} klebt mit der Zunge am kalten Brunnen fest.", "Ich wollt doch nur mal probieren, wie kalt der Brunnen wirklich ist!", ""),
     ("Seit {n} am eiskalten Brunnen geleckt hat, klebt die Zunge daran fest.", "Lasst Euch ruhig Zeit, ich komm hier so schnell ohnehin nicht weg!", "")],
];
/// Called out in the morning, one for each plan, and again in other words.
#[rustfmt::skip]
pub const AUFRUF: [(&str, &str); 9] = [
    ("{n} ruft „Zuerst das Holz!“", "Vom Rufen bin ich schon ganz heiser, dafür sind alle mit ihren Äxten auf den Beinen!"),
    ("{n} ruft „Zuerst das Essen!“", "Ruf ich zum Essen, sind sie viel geschwinder aus den Federn als zur Arbeit."),
    ("{n} ruft die Leute zum Bauen und schwingt schon den Hammer.", "Wer keinen Hammer hat, kann wenigstens das Brett festhalten!"),
    ("{n} weckt das Dorf zum Holzschlagen und klopft gleich mit der Axt an.", "Ich klopf auch ganz vorsichtig mit der flachen Seite an, versprochen!"),
    ("{n} trommelt auf dem Topf, heute geht das Essen vor.", "Hört Ihr, wie hohl der Topf klingt? Sehen wir zu, dass erst einmal was hineinkommt!"),
    ("{n} trägt die Leiter durchs Dorf und ruft zur Arbeit am Bau.", "Ich muss mit der Leiter bloß einmal um die Ecke biegen, dann sind alle hellwach."),
    ("{n} ruft „Erst das Holz!“ und der Wald ruft zurück.", "Habt Ihr’s gehört? Sogar der Wald ruft, dass wir zuerst Holz schlagen sollen!"),
    ("{n} singt dem Dorf vor, was zuerst auf den Tisch kommen soll.", "Kaum hab ich vom Fisch gesungen, waren sie alle wach!"),
    ("{n} hämmert alle aus dem Bett, heute geht’s zuerst auf den Bau.", "Für den ersten Nagel hab ich mir ausgerechnet den Türrahmen vom Vogt ausgesucht."),
];

/// Told once more: what stands on the slip, what they begin with, and what is added at the end.
const NOCHMAL: [&str; 6] = ["Schon wieder: ", "Zum dritten Mal: ", "Noch einmal: ", "Wieder mal: ", "Schon mehrfach passiert: ", "Wie beim letzten Mal: "];
const KENNT_MAN: [&str; 6] = [
    "Das hatten wir schon.",
    "Es ist wieder geschehen.",
    "Ihr kennt die Geschichte schon.",
    "Ich weiß, ich weiß.",
    "Ich war deshalb schon einmal hier.",
    "Es geht wieder um dasselbe.",
];
/// Asleep one says it in another way, and a stranger has his own.
const IM_SCHLAF: &str = "Chrrr … die schon wieder …";
const FREMDER: [&str; 3] = ["Wir kennen uns.", "Ich war schon mal hier.", "Ja, ich bin’s wieder."];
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
