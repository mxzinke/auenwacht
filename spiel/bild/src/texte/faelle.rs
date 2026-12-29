//! What the people say who want something decided, in the order of regeln/src/faelle.rs. {n} comes with it, {a} is the other one.
//! Knows only the rules, so that a test there can read it too.

/// The slip; what {n} asks; what {a} says to it; button and end of every way; how it goes if nobody answers.
pub type Wort = (&'static str, &'static str, &'static str, &'static [(&'static str, &'static str)], &'static str);

#[rustfmt::skip]
pub const FAELLE: &[Wort] = &[
    // 0
    ("{n} möchte mit dem Zelt näher ans Feuer", "Dürften wir mit dem Zelt näher ans Feuer? Unser Kleines schnarcht die ganze Nacht, und drüben bei {a} ist es so schön warm.", "Wir waren doch als Erste hier. Müssen wir nun wirklich hinüber in den Wind?",
        &[("Ans Feuer mit euch", "{n} schläft nun am Feuer. {a} ist hinübergezogen und wünscht den beiden seither keinen guten Morgen mehr."), ("Bleibt, wo ihr seid", "{a} darf am Feuer bleiben. {n} stopft missmutig die Ritzen im Zelt mit Moos aus."), ("Zweites Feuer anzünden", "Es brennen zwei Feuer. Abends sitzen {n} und {a} mal am einen zusammen, mal am andern.")],
        "{n} und {a} haben sich um den Platz am Feuer gestritten. Am Ende sind beide sitzen geblieben."),
    // 1
    ("{a} hackt schon vor Sonnenaufgang Holz", "Sagt Ihr {a} bitte, dass vor Sonnenaufgang keiner Holz zu hacken braucht? Ich hab seit Tagen kein Auge mehr zugetan.", "Fang ich später an, so werd ich bis zum Abend nicht fertig. Und frieren will doch gewiss auch keiner!",
        &[("Erst ausschlafen lassen", "{n} hat endlich wieder ausgeschlafen. Dafür liegt am Abend etwas weniger Brennholz da."), ("Lass {a} hacken", "{a} hackt weiter in aller Frühe. {n} zieht sich die Decke über die Ohren und schimpft."), ("Hackplatz verlegen", "Seit {a} hinten am Waldrand Holz hackt, bringt {n} morgens sogar einen Becher Milch vorbei.")],
        "{n} hat {a} die Axt versteckt. Seitdem reden sie nicht mehr viel miteinander."),
    // 2
    ("{n} hat einen riesigen Hecht gefangen", "Seht nur, was für ein Hecht! Darf ich den heut mit heimnehmen? So einen hab ich mein Lebtag nicht gefangen.", "Von dem Fisch würden heut drei Familien satt. Wollen wir ihn nicht lieber miteinander essen?",
        &[("Nimm ihn mit heim", "{n} hat den Hecht daheim gebraten und erzählt noch Tage danach davon."), ("In den großen Topf", "Der Hecht hat für alle gereicht. {n} hätt ihn gern behalten, hat sich dann aber den Teller zweimal vollgemacht.")],
        "{n} hat den Hechtkopf für sich behalten und den Rest verteilt. So recht zufrieden war damit keiner."),
    // 3
    ("{n} und {a} streiten um den Zaun", "Seit heut früh steht der Zaun von {a} einen Schritt weit in unserm Garten. Kommt Ihr und seht es Euch an?", "Der Pfosten steht da seit Menschengedenken! Man hat ihn bloß vor lauter Brennnesseln nicht gesehen.",
        &[("Zaun zurücksetzen", "{a} hat den Zaun zurückgesetzt und dabei jeden Pfosten einzeln verflucht."), ("Der Zaun bleibt", "Der Zaun bleibt stehen. {n} schreitet seither jeden Abend den Garten ab."), ("Mit der Schnur ausmessen", "Ihr habt die Schnur angelegt, und am Ende waren sich beide einig, wo der Zaun hingehört.")],
        "Bis in die Nacht haben die beiden gestritten. Der Zaun steht nun ungefähr in der Mitte."),
    // 4
    ("Der Zaun ist über Nacht gewandert", "Heut früh stand der Zaun schon wieder woanders! Wollt Ihr dem nicht endlich ein Ende machen?", "Ich hab ihn bloß ein wenig gerade gerückt. Das hätt doch jeder getan.",
        &[("{a} zahlt Strafe", "{a} hat drei Taler Strafe gezahlt. Seither rührt sich der Zaun nicht mehr, und keiner grüßt den andern."), ("Pflanzt eine Hecke", "{n} und {a} haben zusammen eine Hecke gepflanzt. Die läuft nachts niemandem davon."), ("Lass es gut sein", "{n} hat nachgegeben und stellt nun Kübel vor den Zaun, damit er nicht noch einmal wandert.")],
        "Nacht für Nacht rückt einer den Zaun wieder zurück. Die Familien sehen einander nicht mehr an."),
    // 5
    ("Am Brunnen geht es morgens nicht voran", "Wollt Ihr bestimmen, wer morgens zuerst Wasser holen darf? Bis ich dran bin, hat {a} schon vier Eimer voll.", "Dafür steh ich auch vor allen andern auf! Wer zuerst kommt, der darf doch wohl auch zuerst schöpfen?",
        &[("Zwei Eimer für jeden", "Jeder darf nur zwei Eimer auf einmal füllen. {a} geht zweimal und seufzt so laut, dass es alle hören."), ("Wer kommt, der schöpft", "Wer zuerst kommt, darf zuerst schöpfen. {n} stellt den Eimer schon am Abend an den Brunnen."), ("Zweite Bank bauen", "Auf der zweiten Bank am Brunnen lässt sich’s so gut plaudern, dass keiner mehr drängelt.")],
        "Am Brunnen drängeln sie weiter. Als neulich ein Eimer überlief, bekam {n} nasse Füße."),
    // 6
    ("Die Lauge im Bach vertreibt die Fische", "Bittet Ihr {a}, ein Stück bachabwärts zu waschen? Seit die Lauge im Wasser ist, beißt bei mir kein Fisch mehr.", "Weiter unten ist doch alles voller Schlamm. Da wird die Wäsche ja schmutziger als vorher!",
        &[("Unten waschen", "Die Fische sind wieder da. Dafür trägt {a} die Wäsche bis hinter die Bachbiegung."), ("Wäsche geht vor", "{a} darf hier weiter waschen. {n} muss zum Angeln ein ganzes Stück laufen."), ("Waschsteg bauen", "Zum neuen Waschsteg hat {n} gleich am ersten Abend einen Fisch für {a} gebracht.")],
        "{a} wäscht weiter an derselben Stelle, und {n} kommt mit halb leerem Korb heim."),
    // 7
    ("Darf {n} die alte Eiche fällen?", "Darf ich die alte Eiche fällen? Die allein gäb uns Balken für ein halbes Haus.", "Unter der Eiche haben wir am ersten Abend alle Schutz gefunden. Ich bitt Euch, lasst sie stehen!",
        &[("Fäll sie", "Die Eiche ist gefallen. {n} hat zwei Stämme daraus gemacht, und {a} hat sich ein Blatt aufgehoben."), ("Die Eiche bleibt", "Die Eiche darf stehen bleiben. {a} hat gleich den Kindern gezeigt, wo man am besten hinaufklettert.")],
        "{n} hat einen andern Baum gefällt und den ganzen Tag kein Wort mit {a} geredet."),
    // 8
    ("{n} und {a} brauchen dieselben Bretter", "Bei uns regnet es durchs Dach. Könnten wir die letzten guten Bretter dafür haben?", "Uns ist die Tür aus den Angeln gefallen! Heut Nacht stand auf einmal ein Fuchs in der Stube.",
        &[("Für das Dach", "Bei {n} ist es wieder trocken. {a} behilft sich fürs Erste mit einer Decke vor der Tür."), ("Für die Tür", "Bei {a} geht die Tür wieder zu. {n} stellt noch eine Weile Schüsseln unter das Dach."), ("Die bleiben im Lager", "Die Bretter bleiben im Lager. {n} und {a} helfen einander mit Moos und Lehm aus.")],
        "Die Bretter liegen noch im Lager. In der Nacht haben sich beide hingeschlichen und nachgezählt."),
    // 9
    ("Ein Kind von {n} soll etwas lernen", "{a} würd unser Ältestes in die Lehre nehmen. Wer hilft mir dann daheim? Was ratet Ihr mir?", "Das Kind hat so geschickte Hände! Es wär doch schade, wenn es immer nur Wasser schleppt.",
        &[("Ab in die Lehre", "Das Kind geht bei {a} in die Lehre und kommt jeden Abend mit neuen Geschichten heim."), ("Erst mal daheim helfen", "Das Kind bleibt daheim, und {n} ist froh darüber. {a} hätte sich so über einen Lehrling gefreut."), ("Halbe Tage, ich zahle", "Vormittags hilft das Kind daheim, nachmittags lernt es bei {a}. Abends schläft es beim Essen ein.")],
        "{n} hat sich nicht entscheiden können. {a} fragt nächstes Jahr noch einmal."),
    // 10
    ("Das Lehrkind von {a} hat ausgelernt", "Unser Kind hat bei {a} ausgelernt und wünscht sich eine eigene Werkbank. Würdet Ihr dabei helfen?", "Wo uns die Arbeit zu zweit so gut von der Hand geht? Ich hatte gehofft, das Kind bliebe noch bei mir.",
        &[("Bleib bei {a}", "Die beiden arbeiten weiter zusammen, und die gute Säge hat {a} dem Kind überlassen."), ("Eigene Werkbank", "Die neue Werkbank steht. {n} platzt fast vor Stolz und zeigt sie jedem, der vorbeikommt.")],
        "Das Kind bleibt fürs Erste bei {a}. Auf die eigene Werkbank muss es noch warten."),
    // 11
    ("{n} und {a} treffen sich heimlich", "{a} und ich treffen uns jeden Abend hier am Wasser. Unsere Eltern dürfen es nicht wissen. Legt Ihr ein gutes Wort für uns ein?", "Ich bitt Euch, sagt nicht nein! Den ganzen Tag hab ich geübt, was ich Euch sagen wollt, und nun ist es mir entfallen.",
        &[("Ich rede mit ihnen", "Die Eltern haben zugehört und am Ende sogar gelacht. {n} und {a} dürfen sich auch bei Tag treffen."), ("Sagt es ihnen selbst", "{n} und {a} haben ihren ganzen Mut zusammengenommen. Die Eltern wollen noch darüber schlafen."), ("Schluss damit", "{n} und {a} dürfen sich nicht mehr treffen. Beide Familien geben nun einander die Schuld.")],
        "Die Eltern sind von selbst dahintergekommen. Da hatten {n} und {a} allerhand zu erklären."),
    // 12
    ("Für {n} und {a} fehlt noch die Mitgift", "Wir möchten Hochzeit halten! Doch meine Eltern verlangen eine Mitgift, und {a} hat ja nichts. Könnt Ihr uns nicht helfen?", "Ich könnte höchstens meine gute Decke mitbringen. Meint Ihr, das reicht ihnen?",
        &[("Die Burg zahlt", "Die Burg hat die Mitgift bezahlt. {n} und {a} sind Euch vor lauter Freude beide um den Hals gefallen."), ("Heiratet ohne Mitgift", "{n} und {a} heiraten auch ohne Mitgift. Die Eltern mussten erst einmal schlucken."), ("Spart noch ein Jahr", "{n} und {a} wollen noch ein Jahr sparen. {n} hat auf dem Heimweg geweint.")],
        "Die beiden legen ihre Taler zusammen und zählen jeden Abend nach, wie viele noch fehlen."),
    // 13
    ("Bei {n} verschwindet nachts Brennholz", "Jeden Morgen fehlen uns ein paar Scheite, und bei {a} raucht den ganzen Tag der Schornstein. Seht Ihr einmal nach?", "Ich wollt es ja wieder hinlegen! Doch daheim war es so bitterkalt, und meine Kleine hat gezittert.",
        &[("Zurück damit, und Strafe", "{a} hat alles zurückgebracht und zwei Taler gezahlt. Die Leute tuscheln."), ("Nehmt Holz von der Burg", "{a} hat Holz von der Burg bekommen und Euch lange die Hand geschüttelt."), ("{a} hackt es nach", "{a} hat für {n} das fehlende Holz nachgehackt. Beim dritten Stapel haben die beiden wieder miteinander geredet.")],
        "{n} schläft seither neben dem Holzstapel und schaut {a} böse an."),
    // 14
    ("Schon wieder fehlt Brennholz", "Diesmal fehlt Holz im Lager, und die Spur führt wieder zu {a}. Was sollen wir tun?", "Ja, ich war es wieder. Ich hab mich einfach nicht getraut, noch einmal zu fragen.",
        &[("Vor allen rügen", "{a} musste es vor allen zugeben. Seither fehlt nichts mehr, aber {a} geht jedem aus dem Weg."), ("Winterholz schenken", "{a} hat genug Holz für den ganzen Winter bekommen und konnte vor Rührung nichts sagen."), ("Eine Woche Holz machen", "{a} macht eine Woche lang Holz für alle. {n} hat am zweiten Tag Suppe hingebracht.")],
        "Wieder fehlt Holz im Lager. Diesmal hat {n} ein Glöckchen an die Tür gehängt."),
    // 15
    ("{a} hat bei {n} Schulden", "Drei Taler hab ich {a} geliehen, und so oft ich auch frage, ich bekomm sie nicht wieder. Helft Ihr mir?", "{n} bekommt die Taler ja! Nur heut noch nicht, zuvor muss ich den Zaun bezahlen.",
        &[("Zahl jetzt gleich", "Für die drei Taler hat {a} den guten Mantel hergeben müssen. Seitdem bekommt {n} keinen Gruß mehr."), ("Lass {a} mehr Zeit", "{n} wartet noch ein paar Tage und schreibt sich das Datum an die Tür."), ("Ich leg es aus", "Ihr habt die drei Taler ausgelegt. {a} hat versprochen, dass Ihr sie wiederbekommt.")],
        "Jeden Morgen fragt {n} nach den Talern. Darum schleicht sich {a} zur Hintertür hinaus."),
    // 16
    ("{a} kann immer noch nicht zahlen", "Die Frist ist um, und {a} hat noch immer keinen Taler für mich. Soll ich denn ewig warten?", "Zwei Taler hatte ich schon zusammen! Dann ist mir der Topf gesprungen, und wir brauchten doch einen neuen.",
        &[("Hol dir ein Pfand", "{n} hat den neuen Topf als Pfand mitgenommen. Seither kocht {a} bei der Schwester."), ("{a} arbeitet es ab", "Drei Tage hat {a} bei {n} am Dach mitgeholfen. Damit sind die Schulden beglichen."), ("Vergiss die drei Taler", "{a} ist die Schulden los und strahlt. {n} verleiht so bald nichts mehr.")],
        "{n} hat die Schulden mit Kreide an die Haustür von {a} geschrieben."),
    // 17
    ("{n} bringt die ausgelegten Taler zurück", "{a} hat die drei Taler beisammen und noch einen dazugelegt. Nehmt Ihr sie, oder darf {a} ein Huhn dafür kaufen?", "Vier Taler hab ich mir ganz allein zusammengespart! So ein Huhn wär schon schön, dann hätten die Kinder Eier.",
        &[("Ich nehm sie gern", "Vier Taler liegen wieder in der Truhe. {a} hat erleichtert aufgeatmet."), ("Kauf das Huhn", "{a} hat ein Huhn gekauft und nach Euch benannt. Das erste Ei bekommt {n}.")],
        "{n} hat die vier Taler einfach auf Euren Tisch gelegt."),
    // 18
    ("{n} und {a} erben dieselbe Truhe", "Meine Tante hat mir ihre Truhe versprochen, und auf einmal steht sie bei {a}. Könnt Ihr mir da helfen?", "Ich hab die Tante doch das ganze letzte Jahr gepflegt! Zählt das denn gar nicht?",
        &[("Sie gehört {n}", "Die Truhe steht bei {n}. {a} hat noch lange auf den leeren Platz an der Wand geschaut."), ("Sie gehört {a}", "{a} darf die Truhe behalten. {n} hat sich umgedreht und ist ohne ein Wort gegangen."), ("Verkaufen und teilen", "Die beiden haben den Erlös für die Truhe geteilt. So recht froh ist keiner, doch böse sind sie einander auch nicht.")],
        "Weil keiner dem andern die Truhe gönnt, steht sie draußen im Regen."),
    // 19
    ("In der Truhe war ein geheimes Fach", "Die Truhe der Tante hat einen doppelten Boden, und drunter lagen lauter Taler! Wem gehören die denn?", "Die Tante hat immer gesagt, wir sollen uns vertragen. Vielleicht hat sie das ja so gemeint?",
        &[("Wer die Truhe hat", "Wer die Truhe hat, darf auch die Taler behalten. Damit geht der alte Streit von vorn los."), ("Teilt es euch", "{n} und {a} haben die Taler geteilt und danach den ganzen Abend von der Tante erzählt."), ("In die Dorfkasse", "Sechs Taler liegen in der Burgtruhe. Da hätte die Tante wohl gestaunt.")],
        "{n} hat die Taler fürs Erste vergraben und verrät niemandem, wo."),
    // 20
    ("{a} erzählt Schlechtes über {n}", "{a} erzählt im ganzen Dorf, ich hätt beim Verteilen der Fische gemogelt. Sagt Ihr den Leuten, dass das nicht wahr ist?", "Ich hab bloß gesagt, dass der größte Fisch ausgerechnet bei {n} im Korb lag. Das hab ich doch selbst gesehen!",
        &[("Entschuldige dich", "{a} hat vor allen um Verzeihung gebeten. Dabei konnte man die Zähne knirschen hören."), ("Redet unter vier Augen", "{n} und {a} haben miteinander geredet. Die beiden hatten einander wohl bloß falsch verstanden."), ("Hör einfach weg", "{n} versucht wegzuhören, aber am Brunnen wird weiter gekichert.")],
        "Aus dem einen Fisch sind beim Weitererzählen inzwischen drei geworden."),
    // 21
    ("Die Hühner von {a} waren im Beet", "Die Hühner von {a} haben uns alle Setzlinge ausgescharrt! Bekommen wir dafür etwas zurück?", "Hühner können doch nicht lesen, wem das Beet gehört. Und die Eier habt ihr letzte Woche gern genommen.",
        &[("Ersetz den Kohl", "{a} hat zwei Köpfe Kohl hergegeben, und die Hühner müssen erst einmal drinbleiben."), ("Gehege bauen", "Die Hühner haben ein eigenes Gehege. Manchmal füttert {n} sie sogar durch den Zaun."), ("So sind Hühner eben", "Die Hühner laufen weiter frei herum, und {n} steht mit dem Besen am Beet Wache.")],
        "{n} hat ein Huhn eingefangen und gibt es nimmer her."),
    // 22
    ("Dürfen heute alle früher heim?", "Wir sind heut alle rechtschaffen müde. Dürfen wir ein Stündlein früher heim?", "",
        &[("Geht ruhig", "Die Leute durften früher heim. Vor den Häusern sitzen sie und strecken die Beine aus."), ("Heute noch nicht", "Alle haben bis zum Abend gearbeitet. Der Holzstapel ist größer als sonst, gesungen hat heut keiner.")],
        "Die einen sind früher gegangen, die anderen geblieben. Morgen fragen sie Euch wieder."),
    // 23
    ("Ein Kreuz am Weg oder ein Dach überm Backtrog?", "Wir hätten so gern ein kleines Kreuz am Weg, wo man ein Gebet sprechen kann. Gebt Ihr uns zwei Bretter dafür?", "Beten kann ich überall. Nur wie soll ich backen, wenn’s in den Trog regnet? Bauen wir nicht erst ein Dach darüber?",
        &[("Das Kreuz", "Am neuen Kreuz am Weg liegen schon Blumen. {a} muss den Teig weiter mit einem Tuch vor dem Regen schützen."), ("Das Dach", "Der Backtrog steht im Trockenen. {n} hat sich ein kleines Kreuz aus Zweigen gebunden."), ("Beides zu teuer", "Beide sind leer ausgegangen und haben auf dem Heimweg einträchtig über Euch geschimpft.")],
        "{n} hat ein Kreuz aus Ästen aufgestellt. Beim ersten Wind ist es umgefallen."),
    // 24
    ("Eine nasse Familie sitzt am Weg", "Unten am Weg sitzt eine Familie, nass bis auf die Haut. Dürfen die Leute bei uns essen, bevor es dunkel wird?", "Wir haben doch selber gerade so genug im Topf. Was machen wir denn, wenn morgen die nächsten kommen?",
        &[("Gebt ihnen Fisch", "Die Familie hat sich satt gegessen und beim Abschied noch dreimal umgedreht und gewunken."), ("Nur ans Feuer", "Die Familie durfte sich trocknen und ist früh am Morgen weitergezogen."), ("Schickt sie weiter", "Die Familie ist weitergezogen. {n} hat den Leuten lange nachgeschaut.")],
        "Die Familie hat vergebens gewartet und musste im Dunkeln weiterziehen."),
    // 25
    ("Die Familie von neulich schickt etwas", "Wisst Ihr noch, die Familie, die so durchnässt bei uns ankam? Sie hat ein neues Heim gefunden und lässt fragen, womit sie Euch eine Freude machen kann.", "",
        &[("Taler nehm ich gern", "Der Bote hat sechs Taler dagelassen und Grüße von allen fünfen ausgerichtet."), ("Wolle wäre schön", "Der Bote hat zwei Ballen Wolle gebracht. {n} hat gleich die Nase hineingesteckt."), ("Behaltet es, alles Gute", "Der Bote hat alles wieder mit heimgenommen, dazu noch ein Brot von uns. Das spricht sich herum.")],
        "Der Bote hat drei Taler dagelassen und musste weiter."),
    // 26
    ("Im Bach liegt ein Baumstamm", "Nach dem Regen liegt ein dicker Stamm im Bach. Ziehen wir ihn heraus? Der gäb gutes Holz.", "Über den Stamm kommen wir trockenen Fußes zu den Beeren am andern Ufer. Lasst ihn doch liegen!",
        &[("Zieht ihn raus", "Der Stamm ist draußen und schon halb zersägt. {a} holt sich beim Beerensammeln wieder nasse Füße."), ("Lasst ihn als Steg", "Der Stamm bleibt als Steg liegen. Die Kinder laufen den ganzen Tag darauf hin und her.")],
        "Der Bach hat den Stamm über Nacht wieder mitgenommen."),
    // 27
    ("Wilde Bienen im hohlen Baum", "Da vorn im hohlen Baum wohnen Bienen! Darf ich sie ausräuchern und den Honig verkaufen?", "Lasst mir die Bienen am Leben! Ich flecht ihnen Körbe, dann haben wir jedes Jahr Honig.",
        &[("Honig jetzt holen", "Beim Honigholen ist {n} elfmal gestochen worden. Der Honig ist verkauft, und {a} trauert um die Bienen."), ("Bau ihnen Körbe", "{a} hat drei Körbe geflochten, und die Bienen sind wirklich eingezogen. Auf den Honig müssen wir noch warten.")],
        "{n} hat ein bisschen Honig genascht und dafür eine dicke Backe bekommen."),
    // 28
    ("Die Bienenkörbe sind voll", "Die Bienen von {a} haben uns reichlich Honig beschert! Was sollen wir mit all den vollen Töpfen anfangen?", "Ich hab gar nicht gewusst, dass Bienen so fleißig sind. Wollen wir ihn nicht mit allen teilen?",
        &[("Verkaufen", "Der Honig hat acht Taler gebracht. Die Kinder haben wenigstens die Töpfe auslecken dürfen."), ("Für jeden einen Topf", "In jedem Haus steht ein Topf Honig, und alle haben klebrige Finger."), ("Den verkauft {n}", "{n} hat den Honig verkauft und Euch drei Taler gegeben. {a} hätte gern auch etwas davon gehabt.")],
        "{a} hat den Honig verteilt, so gut es ging. Für die Burg war leider nichts mehr übrig."),
    // 29
    ("Die Kinder wollen drüben Beeren pflücken", "Hinter der Grenze hängt alles voller Beeren. Dürfen unsere Kinder da hinüber? Es sieht sie doch keiner.", "Und wenn der Nachbar sie erwischt? Dann haben wir den Verdruss, und das um ein paar Beeren.",
        &[("Lasst sie pflücken", "Die Kinder kamen mit vollen Körben und blauen Mündern zurück. Der Nachbar hat zum Glück nichts gemerkt."), ("Wir bleiben hier", "Die Kinder haben auf unserer Seite gesucht und nur eine Handvoll gefunden."), ("Fragt drüben und zahlt", "Der Nachbar hat zwei Taler genommen und den Kindern noch die besten Stellen gezeigt.")],
        "Die Kinder waren längst drüben, und {n} wollte von nichts gewusst haben."),
    // 30
    ("Der Fuchs war im Hühnerstall", "Der Fuchs hat heut Nacht zwei Hühner geholt! Darf ich ihm eine Falle stellen?", "Da kann doch eins der Kinder hineintreten! Wollen wir nicht lieber den Stall dichtmachen?",
        &[("Stell die Falle auf", "Der Fuchs ist gefangen, und der Pelz hat zwei Taler gebracht. {a} lässt die Kinder trotzdem nicht mehr dorthin."), ("Stall dicht machen", "Vor der neuen Stalltür hat der Fuchs eine Weile gesessen. Dann ist er wieder abgezogen."), ("Er kommt schon nicht wieder", "Seit der Fuchs wieder da war, hat {n} nur noch ein Huhn. Das schläft mit in der Stube.")],
        "{n} hat die Hühner erst einmal mit in die Stube genommen."),
    // 31
    ("Ein Sturm zieht auf", "Seht nur, wie schwarz es da hinten wird! Sollen wir rasch die Dächer sichern, eh uns alles davonfliegt?", "Das Korn liegt noch draußen! Wird es nass, dann verdirbt es uns.",
        &[("Zuerst die Dächer", "Die Dächer haben gehalten. Ein Teil vom Korn ist nass geworden und verdorben."), ("Zuerst das Korn", "Das Korn liegt im Trockenen. Dafür hat der Wind bei {n} das halbe Dach mitgenommen."), ("Beides, ich zahl’s", "Für vier Taler haben alle mit angepackt. Als der Sturm kam, waren die Dächer fest und das Korn im Trockenen.")],
        "Ehe wir uns versahen, hat der Sturm Bretter und Korn mitgenommen."),
    // 32
    ("Heute Nacht gibt es Frost", "Heut Nacht friert es, und der Kohl kommt gerade erst heraus. Dürfen wir Feuer zwischen den Beeten machen?", "Wenn wir das ganze Holz draußen verbrennen, womit heizen wir denn dann drinnen?",
        &[("Macht Feuer", "Zwischen den Beeten haben die ganze Nacht kleine Feuer gebrannt. Der junge Kohl hat den Frost gut überstanden."), ("Holz sparen", "Am Morgen waren die jungen Pflanzen schwarz. {n} fängt noch einmal von vorn an.")],
        "Der Frost hat einen Teil vom Kohl erwischt."),
    // 33
    ("Der Bach hat kaum noch Wasser", "Der Kohl lässt schon die Blätter hängen. Dürfen wir das Bachwasser zuerst auf die Beete leiten?", "Und was sollen wir trinken? Ich schöpf ja schon mehr Schlamm als Wasser aus dem Bach.",
        &[("Erst die Beete", "Der Kohl hat sich erholt. Dafür muss {a} das Trinkwasser oben an der Quelle holen."), ("Erst die Eimer", "Alle haben genug zu trinken. Nur der Kohl von {n} will nicht recht wachsen."), ("Morgens Eimer, abends Beete", "Morgens füllen wir die Eimer, abends gießen wir die Beete. Das Wasser reicht gerade für beides.")],
        "{n} hat nachts heimlich den Bach umgeleitet, und am Morgen war das Geschrei groß."),
    // 34
    ("Der Hund von {a} bellt die ganze Nacht", "Der Hund von {a} bellt jede Nacht den Mond an. Kann er nicht drinnen schlafen?", "Neulich hat er doch den Fremden am Lager verbellt! Da waren alle froh, dass er draußen war.",
        &[("Der Hund schläft drinnen", "Drinnen schläft der Hund am liebsten auf den Füßen von {a}. {n} hört endlich wieder die Grillen."), ("Ein Wachhund bellt eben", "Der Hund bleibt draußen und passt auf. {n} hat sich Wachs in die Ohren gesteckt."), ("Hütte am Lager bauen", "Der Hund hat seine Hütte beim Lager. Dort kann er bellen, ohne dass er einen weckt.")],
        "{n} bellt inzwischen nachts zurück."),
    // 35
    ("{a} übt nachts auf der Fiedel", "Jeden Abend fiedelt {a} dasselbe Lied, und immer an derselben Stelle kommt der falsche Ton. Schafft Ihr uns ein wenig Ruhe?", "Wie soll ich die Stelle denn lernen, wenn ich nicht üben darf? Beim nächsten Fest wollen doch alle tanzen!",
        &[("Abends ist Ruhe", "Die Fiedel hängt am Nagel, und {n} schläft wieder gut. Beim nächsten Fest müssen wir wohl den Takt klatschen."), ("Üb ruhig weiter", "Gestern hat {a} die Stelle zum ersten Mal ohne einen falschen Ton gespielt. Geklatscht hat {n} trotzdem nicht."), ("Üb draußen am Feld", "Seit {a} draußen am Feld übt, hört sogar {n} gern zu.")],
        "{n} hat eine Saite versteckt, und {a} fiedelt auf den übrigen weiter."),
    // 36
    ("Andacht oder Wirtshaus?", "Gestern waren wir zu dritt bei der Andacht. Alle andern saßen im Wirtshaus. Lasst Ihr es zur Andacht zusperren?", "Die ganze Woche plagen wir uns. Darf man da nicht einmal in Ruhe sein Bier trinken?",
        &[("Zur Andacht bleibt zu", "Seit das Wirtshaus zur Andacht schließt, kommen viele zum Beten und schielen dabei immer wieder zur Tür."), ("Das Wirtshaus bleibt offen", "Das Wirtshaus bleibt offen. {n} betet nun auch für alle, die dort sitzen."), ("Erst Andacht, dann Bier", "Nach der Andacht gehen alle miteinander ins Wirtshaus. Sogar {n} hat einen kleinen Krug Bier getrunken.")],
        "{n} hat die Andacht vor der Wirtshaustür gehalten, sehr zum Verdruss von {a}."),
    // 37
    ("{n} wünscht sich dich als Paten", "Wollt Ihr bei unserm Kleinen Pate stehen? Wir würden uns so freuen!", "",
        &[("Mit Freude, hier ein Geschenk", "Ihr seid Pate geworden! Das Kleine hat sich die Münzen gleich in den Mund gesteckt."), ("Gern, aber ohne Geschenk", "Ihr seid Pate geworden. Die andern Eltern fragen schon, wann Ihr zu ihnen kommt."), ("Dann wollen das alle", "{n} hat’s verstanden und ist doch ein wenig traurig heimgegangen.")],
        "{n} hat die Großmutter gefragt. Die hat sofort ja gesagt."),
    // 38
    ("Sollen die Kinder mithelfen?", "Unsere Kinder sammeln den ganzen Tag Holz, und die von {a} spielen nur. Sollen nicht alle mithelfen?", "Ach, sie sind doch nur einmal klein! Holz schleppen müssen sie noch ihr ganzes Leben.",
        &[("Alle helfen mit", "Alle Kinder sammeln Holz. Der Stapel wächst, und auf der Wiese ist es ganz still geworden."), ("Lasst sie spielen", "Alle Kinder dürfen spielen, und man hört sie bis zur Burg lachen. {n} sammelt das Holz nun allein."), ("Vormittags helfen", "Vormittags sammeln die Kinder um die Wette Holz. Den Nachmittag haben sie zum Spielen.")],
        "Die Kinder haben sich selbst geeinigt und spielen jetzt zusammen Holzsammeln."),
    // 39
    ("Die Kinder von {a} haben einen Topf zerschossen", "Die Kinder von {a} haben mit der Schleuder unsern guten Topf getroffen! Wer zahlt uns denn einen neuen?", "Sie haben doch auf den Zaunpfahl gezielt! Es tut ihnen auch schon furchtbar leid.",
        &[("{a} zahlt den Topf", "{a} hat einen neuen Topf besorgt und die Schleuder ins Feuer geworfen. Die Kinder haben geweint."), ("Die Kinder helfen dafür", "Die Kinder haben zwei Tage bei {n} Holz gestapelt und am Ende sogar Kuchen bekommen."), ("Ich kauf einen neuen", "Der neue Topf ist schöner als der alte. {n} und {a} haben ihn zusammen eingeweiht.")],
        "{n} kocht im gesprungenen Topf weiter und erzählt jedem, warum die Suppe tropft."),
    // 40
    ("{a} mahlt das eigene Korn zuerst", "Ehe unser Korn an die Reihe kommt, mahlt {a} erst das eigene. Da steh ich stundenlang mit meinem Sack. Redet Ihr mit {a}?", "Ich steh ja auch vor allen andern auf! Ein wenig muss mir die Mühle doch einbringen.",
        &[("Der Reihe nach!", "Es wird der Reihe nach gemahlen, und {a} macht ein Gesicht wie drei Tage Regenwetter."), ("Lass {a} den Vorteil", "{a} darf weiter zuerst mahlen und ist seither doppelt so fleißig. Zum Warten bringt sich {n} einen Schemel mit."), ("Lohn für {a} statt Vorrang", "{a} bekommt einen kleinen Lohn, und keiner muss mehr so lang mit seinem Sack vor der Mühle warten.")],
        "{n} hat sich vorgedrängelt, und dabei ist ein Sack geplatzt."),
    // 41
    ("Die Brote von {a} werden kleiner", "Findet Ihr nicht auch, dass die Brote von {a} immer kleiner werden? Legt Ihr mal eins auf die Waage?", "Das Mehl geht mir zur Neige! Soll ich große Laibe backen und zu Mittag schon kein Brot mehr haben?",
        &[("Ich wiege nach", "Ihr habt nachgewogen, und {n} hatte recht. Die Laibe sind wieder so groß wie früher."), ("Klein ist besser als keins", "Die Brote bleiben klein, dafür reicht das Mehl länger. {n} isst seither zwei auf einmal."), ("Mehr Mehl für {a}", "{a} hat zwei Säcke Mehl bekommen und gleich für {n} ein Brot in Form eines Herzens gebacken.")],
        "{n} hat das Brot vor allen Leuten auf die Waage gelegt. {a} war sehr gekränkt."),
    // 42
    ("Funken fliegen auf das Dach von {n}", "Gestern ist uns ein Funke aufs Strohdach geflogen! Kann {a} nicht anderswo schmieden?", "Ein Feuer ohne Funken hab ich noch nie gesehen. Und Werkzeug wollen am Ende ja doch alle.",
        &[("Nur bei Windstille", "{a} schmiedet nur noch bei Windstille. So gibt’s weniger Werkzeug, doch {n} schläft wieder ruhig."), ("Die Arbeit geht vor", "{a} schmiedet weiter wie bisher. Bei {n} stehen stets zwei volle Wassereimer vor der Tür."), ("Mauer dazwischen bauen", "Die kleine Mauer zwischen Schmiede und Haus wird im Winter sogar schön warm.")],
        "{n} hat einen Eimer Wasser ins Schmiedefeuer geschüttet. {a} war außer sich."),
    // 43
    ("Die Säge kreischt bis in den Abend", "Selbst beim Abendbrot hör ich noch die Säge von {a} kreischen. Könnten wir da nicht wenigstens in Ruhe essen?", "Jeder will seine Bretter haben, am liebsten gleich! Wann soll ich die denn alle sägen?",
        &[("Abends ist Ruhe", "Seit die Säge abends ruht, gibt’s ein paar Bretter weniger. {n} summt beim Spülen vor sich hin."), ("Wir brauchen die Bretter", "{a} sägt weiter bis zum Dunkelwerden. {n} schreit beim Essen gegen den Lärm an.")],
        "Abend für Abend singt {n} aus voller Kehle gegen die Säge an."),
    // 44
    ("Steinstaub auf der Wäsche von {n}", "Meine Wäsche ist schon wieder grau vom Steinstaub! Kann {a} den Hammer am Waschtag nicht ruhen lassen?", "Und wer klopft dann die Steine? Auf der Baustelle warten sie doch schon auf mich.",
        &[("Am Waschtag ist Pause", "Am Waschtag ruht die Arbeit im Steinbruch. Die Hemden sind weiß, nur liegen weniger Steine bereit."), ("Die Steine gehen vor", "{a} klopft weiter Steine, und {n} trägt nur noch graue Hemden."), ("Wäscheplatz verlegen", "Die Wäsche hängt hinter der Hecke. {a} hat geholfen, die Leine zu spannen.")],
        "{n} hat {a} eine nasse graue Hose vor die Füße gelegt."),
    // 45
    ("{a} läuft quer durchs Kornfeld", "Jeden Morgen läuft {a} quer durch mein Korn und tritt mir die Halme nieder. Könnt Ihr das verbieten?", "Außen herum ist es doppelt so weit! Und ich trag ja jedes Mal einen schweren Korb.",
        &[("Außen herum gehen", "{a} geht außen herum und kommt ein wenig später an. Das Korn richtet sich wieder auf."), ("Der Pfad bleibt", "Mitten durchs Feld führt ein schmaler Pfad, den alle nehmen. {n} rauft sich die Haare."), ("Bretterweg am Rand", "Auf dem neuen Bretterweg am Feldrand geht’s sogar schneller, wie {a} zugeben muss.")],
        "{n} hat einen Graben gezogen, und {a} ist prompt hineingefallen."),
    // 46
    ("{a} angelt nachts heimlich", "Ich hab {a} heut Nacht mit einer Angel erwischt! Die Fische gehören doch allen, oder nicht?", "Es waren nur drei kleine. Meine Kinder können keinen Kohl mehr sehen, was soll ich denn machen?",
        &[("Zwei Taler Strafe", "{a} hat zwei Taler gezahlt und die Angel abgegeben. Die Kinder essen wieder Kohl."), ("Für die Kinder geht das", "{a} darf für die Kinder angeln. {n} findet, dann müsste das eigentlich jeder dürfen."), ("Angelt zusammen", "{n} und {a} fahren des Nachts miteinander hinaus und bringen doppelt so viel Fisch heim.")],
        "{n} hat die Angel von {a} ins Wasser geworfen."),
    // 47
    ("Jemand holzt die jungen Bäume ab", "{a} hat drei von meinen jungen Bäumen umgehackt! Die hab ich erst im Frühjahr gesetzt.", "Die waren so dünn, ich hab sie für Gestrüpp gehalten. Wir brauchten doch dringend Holz für den Ofen.",
        &[("Zahl zwei Taler", "{a} hat für die Bäume bezahlt und macht nun einen großen Bogen um den jungen Wald."), ("Holz ist Holz", "{a} hat das Holz verheizt. {n} steht oft vor den drei Stümpfen."), ("Pflanz neue Bäume", "{a} hat unter den strengen Augen von {n} sechs neue Bäume gesetzt und ihnen Namen gegeben.")],
        "{n} hat um die übrigen Bäume Stroh gebunden und steht den halben Tag Wache."),
    // 48
    ("{a} ist auf dem Turm eingeschlafen", "Bis ins Bett hab ich {a} auf dem Turm schnarchen hören! Wer hält denn da Wache?", "Da oben ist’s so kalt, und die ganze Nacht sitz ich allein. Ich hab doch nur kurz die Augen zugemacht.",
        &[("Drei Taler Strafe", "Seit der Strafe von drei Talern bleibt {a} wach und redet mit keinem mehr."), ("Das passiert jedem mal", "{a} hat sich hundertmal bedankt. {n} schläft seitdem mit einem offenen Auge."), ("Feuerkorb auf den Turm", "Oben auf dem Turm brennt ein Feuer im Korb, und {a} winkt jeden Abend herunter.")],
        "{n} ist selbst auf den Turm gestiegen und hat {a} mit einem Topfdeckel geweckt."),
    // 49
    ("Streit um den besten Marktplatz", "Der Platz vorn am Brunnen war immer meiner, und heut steht {a} dort. Wem steht der Platz denn zu?", "Hinten sieht mich doch kein Mensch! Beim letzten Markt hab ich den lieben langen Tag bloß drei Eier verkauft.",
        &[("Vorn steht {n}", "{n} steht wieder vorn am Brunnen, und von hinten ruft {a} umso lauter."), ("Vorn steht {a}", "Vorn am Brunnen hatte {a} schon zu Mittag alles verkauft. {n} hat früh zusammengepackt."), ("Wer zahlt, steht vorn", "Für die guten Plätze haben die beiden zusammen vier Taler gezahlt. Gemurrt wird immer noch."), ("Wechselt euch ab", "{n} und {a} stehen abwechselnd vorn und hüten einander den Stand.")],
        "Die beiden haben ihre Stände so dicht nebeneinandergestellt, dass keiner mehr durchkam."),
    // 50
    ("{n} kann die Axt nicht mehr heben", "Meine Arme wollen nicht mehr so wie früher. Darf ich mich öfter ein Weilchen ans Feuer setzen?", "",
        &[("Ruh dich aus", "Wenn {n} am Feuer Geschichten erzählt, rücken jeden Tag ein paar Kinder mehr heran."), ("Mach leichte Arbeit", "Bei der Arbeit in Haus und Hof fühlt sich {n} so nützlich wie lange nicht mehr."), ("Wir brauchen jede Hand", "{n} arbeitet weiter und muss sich nach jedem Baum lange hinsetzen.")],
        "{n} hat sich einfach hingesetzt, und keiner hat etwas gesagt."),
    // 51
    ("Heute Abend tanzen?", "Es ist so ein schöner Abend! Dürfen wir ein großes Feuer machen und ein bisschen tanzen?", "Morgen müssen wir früh aus den Federn. Wie soll denn einer schlafen, wenn alle singen?",
        &[("Macht ein Feuer!", "Bis spät wurde getanzt. {a} hat erst geschimpft und am Ende doch mit dem Fuß gewippt."), ("Heute wird geschlafen", "Alle sind früh ins Bett gegangen. {n} hat noch eine Weile allein vor sich hin gesummt.")],
        "Ein paar haben auch ohne Feuer getanzt, bis {a} laut um Ruhe gerufen hat."),
    // 52
    ("Wie soll der Bach heißen?", "Ich hab den Bach doch vor allen andern entdeckt. Darf er nach mir heißen?", "Entdeckt? Hineingefallen ist {n}! Ich hab den Steg gebaut, da könnt der Bach doch meinen Namen tragen.",
        &[("Nach {n}", "Der Bach trägt den Namen von {n}. Für {a} bleibt er „das Wasser da“."), ("Nach {a}", "Seit der Bach nach {a} heißt, klingt sein Plätschern für {n} ein wenig anders."), ("Wir feiern eine Taufe", "Bei der Taufe haben die Kinder mit ihrem „Plitschbach!“ alle andern übertönt. So heißt er seither.")],
        "Der Bach hat zwei Namen, je nachdem, wen man fragt."),
    // 53
    ("Wo soll die Bank stehen?", "Bei uns scheint die Sonne bis spät am Abend vors Haus. Dürfen wir die Bank dorthin stellen?", "Bei uns kommt jeder vorbei! Da hätten doch viel mehr Leute etwas von der Bank.",
        &[("In die Sonne zu {n}", "Die Bank bei {n} steht in der schönsten Abendsonne. Nur {a} mag sich nicht dazusetzen."), ("An den Weg zu {a}", "Die Bank steht am Weg bei {a}, und es sitzt immer jemand drauf. {n} schaut von drüben zu."), ("Dann bauen wir zwei", "Obwohl jeder eine Bank hat, sitzen {n} und {a} meist zu zweit auf derselben.")],
        "{n} und {a} haben die Bretter unter sich aufgeteilt und heimgetragen. Eine Bank ist daraus nicht geworden."),
    // 54
    ("{a} hat {n} ein Wunderöl verkauft", "Zwei Taler hab ich {a} für ein Wunderöl gegeben, und mein Kreuz tut noch genauso weh! Bekomm ich die Taler wieder?", "Bei mir hat’s geholfen! Ein wenig dran glauben muss man schon, vom Schimpfen wird’s nicht besser.",
        &[("Gib das Geld zurück", "{n} hat die zwei Taler wieder, und {a} bleibt auf neun Flaschen Öl sitzen."), ("Gekauft ist gekauft", "Mit dem Wunderöl hat {n} die Türangeln geschmiert. Die quietschen seither nicht mehr."), ("Ich kauf das ganze Öl", "Die Burg hat das Öl gekauft. {n} hat die Taler wieder, und bei uns quietscht keine Tür mehr.")],
        "{n} hat das Öl vor der Haustür von {a} ausgegossen. Seither muss man dort aufpassen, wo man hintritt."),
    // 55
    ("Äpfel hängen über den Zaun", "Der Ast hängt doch auf unserer Seite. Dürfen wir die Äpfel dann nicht auch pflücken?", "Der Baum steht doch bei uns! Ich hab ihn gegossen und geschnitten, und ihr wollt die Äpfel ernten?",
        &[("Was drüben hängt, gehört {n}", "{n} hat die Äpfel gepflückt, und {a} überlegt, ob es nicht Zeit wär, den Ast abzusägen."), ("Der Baum gehört {a}", "{a} hat alle Äpfel geerntet, auch die über dem Zaun. {n} hat beim Zusehen Hunger bekommen."), ("Apfelmus für alle", "Aus den Äpfeln gab es Mus für das ganze Dorf. {n} hat geschält und {a} gerührt.")],
        "Die Äpfel sind nachts verschwunden. Beide sagen, der andere war es."),
    // 56
    ("Alle Hände aufs Feld?", "Das Korn ist reif, und es sieht nach Regen aus! Können heut alle mit aufs Feld kommen?", "Wir haben doch eben erst die Wand aufgerichtet. Gehen wir fort, wird uns alles nass.",
        &[("Alle aufs Feld", "Das Korn ist im Trockenen! Auf der Baustelle sind dafür ein paar Bretter nass geworden."), ("Baut weiter", "Auf der Baustelle ging es gut voran. Auf dem Feld hat {n} allein nicht alles geschafft."), ("Wer hilft, bekommt Lohn", "Für vier Taler sind viele nach der Arbeit noch aufs Feld gekommen. Fast alles ist im Trockenen.")],
        "Der Regen war schneller, und ein Teil vom Korn ist verdorben."),
    // 57
    ("Darf {n} bei {a} mit einziehen?", "Unser Holz reicht nicht. Dürften wir bis zum Frühling bei {a} in der warmen Stube schlafen?", "Wir schlafen schon zu fünft in einer Stube! Freilich soll auch keiner erfrieren.",
        &[("Rückt zusammen", "Zwei Familien teilen sich eine Stube. Es ist eng und laut und wunderbar warm."), ("Jeder bleibt daheim", "{n} bleibt daheim und zieht alle Kleider übereinander an."), ("Holz von der Burg", "{n} hat Holz von der Burg bekommen, und {a} hat noch eine warme Decke dazugelegt.")],
        "Die ganze Familie von {n} rückt nachts in einem Bett zusammen. So halten sie sich warm."),
    // 58
    ("Wer schaufelt den Schnee weg?", "Ich schaufle hier jeden Morgen den ganzen Weg frei, und {a} stapft einfach durch! Muss da nicht jeder mithelfen?", "Ich steh um vier im Stall! Soll ich danach auch noch Schnee schaufeln?",
        &[("Heute schaufelt {a}", "{a} hat geschaufelt und den Schnee dabei genau vor die Tür von {n} geworfen."), ("Jeder vor seinem Haus", "Jeder schaufelt vor der eigenen Tür. Über die Schneehaufen hinweg wünschen sie einander guten Morgen."), ("Ich bezahl jemanden", "Für drei Taler schaufeln die Jungen alle Wege frei und bauen aus dem Schnee eine Burg.")],
        "Keiner schaufelt mehr. {n} und {a} rutschen jetzt beide zum Brunnen."),
    // 59
    ("Hinter dem Hügel steht altes Gemäuer", "Hinterm Hügel hab ich ein altes Gemäuer gefunden, und drinnen klingt der Boden hohl! Darf ich dort graben? Ich bräuchte nur Fisch für zwei Tage.", "Da haben einmal Menschen gewohnt. Mir ist nicht wohl dabei. Lasst die Steine lieber liegen.",
        &[("Grab nach", "{n} ist mit Schaufel und Fisch losgezogen. {a} hat noch lange hinterhergerufen."), ("Holt nur die Steine", "Wir haben fünf gute Steine geholt. Vom hohlen Boden will keiner mehr etwas wissen."), ("Lasst es in Ruhe", "Das Gemäuer bleibt, wie es ist. {a} hat dort ein paar Blumen hingelegt.")],
        "{n} war heimlich beim Gemäuer und kam kreidebleich heim. Dort hatte eine Eule gerufen."),
    // 60
    ("{n} hat einen Silberbecher gefunden", "Unter dem Boden lag ein Silberbecher mit einem fremden Wappen! Was sollen wir damit tun?", "Den vermisst gewiss jemand. Würdet Ihr so einen Becher nicht auch wiederhaben wollen?",
        &[("Einschmelzen", "Aus dem Becher sind neun Taler geworden. {a} hat gesagt, das bringt kein Glück."), ("Dem Besitzer schicken", "Der Becher ist auf dem Weg zu seinem Besitzer. Man erzählt sich, wie ehrlich es bei uns zugeht."), ("Behalt ihn, {n}", "Selbst das Wasser trinkt {n} aus dem Silberbecher und lässt jeden einmal kosten.")],
        "{n} hat den Becher im Garten vergraben und sucht seither die Stelle."),
    // 61
    ("Die Leute haben Angst vor dir", "Manche trauen sich kaum noch zu Euch. Wollt Ihr Euch heut Abend nicht zu uns ans Feuer setzen?", "",
        &[("Ich komm gern", "Ihr habt bis spät am Feuer gesessen. Erst war es still, dann wollten alle neben Euch sitzen."), ("Respekt ist nichts Schlechtes", "Die Leute arbeiten fleißig. Sobald Ihr vorbeikommt, verstummen die Gespräche.")],
        "Am Feuer haben sie Euch einen Platz freigehalten. Er ist leer geblieben."),
    // 62
    ("Keiner hört mehr auf {n}", "Sag ich den Leuten, was zu tun ist, lachen sie bloß. Ihr scheltet ja doch keinen, meinen sie. Redet Ihr ein ernstes Wort mit ihnen?", "",
        &[("Ab jetzt wird gespurt", "Seit Ihr ein ernstes Wort mit den Leuten geredet habt, arbeiten sie wieder. Nur hört man sie seltener lachen."), ("Lachen schadet nicht", "Die Leute lassen sich den Spaß nicht nehmen, und {n} macht die halbe Arbeit allein.")],
        "Es blieb viel Holz liegen, weil jeder dachte, der andere macht das schon."),
    // 63
    ("Die Leute nennen dich geizig", "Die Leute erzählen schon, Ihr zählt abends die Rüben. Wollt Ihr nicht einmal das ganze Dorf zum Essen einladen?", "",
        &[("Ich lade alle ein", "Alle haben gegessen, bis nichts mehr hineinging. Vom Rübenzählen spricht keiner mehr."), ("Einer muss ja zählen", "Wenn Ihr abends die Rüben zählt, singen die Kinder schon ihr Lied dazu.")],
        "Die Leute zählen die Tage, die sie schon auf Eure Einladung warten."),
    // 64
    ("Alle wollen etwas von dir", "Ihr seid doch immer so großzügig. Könntet Ihr mir vier Taler für einen neuen Wagen geben?", "Dann hätt ich auch eine Bitte! Wir brauchen die Taler fürs Dach dringender als {n} für den Wagen.",
        &[("Der Wagen für {n}", "Mit dem neuen Wagen fährt {n} durchs ganze Dorf. Jedes Mal, wenn er vorbeirumpelt, schaut {a} weg."), ("Das Dach für {a}", "Bei {a} ist das Dach wieder dicht. {n} schiebt weiter den alten Karren, bei dem ein Rad eiert."), ("Heute für keinen", "Beide sind leer ausgegangen. Die anderen im Dorf fanden das ganz richtig so.")],
        "{n} und {a} haben sich vor der Burg gestritten, wer zuerst gefragt hat."),
    // 65
    ("Das Nachbardorf bittet um dein Urteil", "Drüben im Nachbardorf streiten sie seit Wochen. Sie haben gehört, wie gerecht Ihr urteilt. Reitet Ihr hin und schlichtet den Streit? Sie wollen Euch auch dafür bezahlen.", "",
        &[("Ich reite hin", "Ihr habt den Streit geschlichtet und sieben Taler heimgebracht. Hier haben derweil alle auf Euch gewartet."), ("Ich werde hier gebraucht", "Ihr seid geblieben. Die Leute haben sich gefreut, dass Ihr zuerst an sie denkt.")],
        "Die Nachbarn haben den Würfel entscheiden lassen und streiten ärger als zuvor."),
    // 66
    ("{n} und {a} reden kein Wort mehr", "Mit {a} red ich kein Wort mehr, und schon machen’s uns die Kinder nach. Helft Ihr uns, dass wir uns wieder vertragen?", "Mir ist auch nicht wohl dabei. Nur den ersten Schritt, den mag ich nicht tun!",
        &[("Esst zusammen, ich zahle", "Beim Essen haben {n} und {a} erst geschwiegen, dann geweint und dann gelacht."), ("Gebt euch die Hand, sofort!", "{n} und {a} haben einander die Hand gereicht, beide mit steifem Arm und ohne sich anzusehen."), ("Geht euch aus dem Weg", "Die beiden gehen einander aus dem Weg, und das ganze Dorf schleicht auf Zehenspitzen um sie herum.")],
        "Die beiden schweigen weiter. Wenn sie sich etwas sagen müssen, schicken sie die Kinder."),
    // 67
    ("{n} und {a} wollen einen gemeinsamen Schuppen", "{a} und ich wollen unsere Vorräte zusammenlegen. Bekommen wir drei Bretter für einen Schuppen?", "Dann kochen wir immer für beide Familien, und keiner steht mehr allein am Herd!",
        &[("Baut euren Schuppen", "Der Schuppen ist kaum fertig und schon voll. Ein paar Nachbarn hätten auch gern einen."), ("Alles bleibt im Lager", "{n} und {a} sind ein wenig enttäuscht. Den andern ist es lieb, dass die Vorräte für alle im Lager bleiben.")],
        "{n} und {a} haben sich aus Ästen selbst etwas zusammengebaut."),
    // 68
    ("Sollen alle weniger essen?", "Der Winter ist noch lang. Sollten wir nicht alle etwas weniger essen, damit es bis zum Frühling reicht?", "Mit leerem Bauch friert man doch doppelt! Lasst uns essen, solange etwas da ist.",
        &[("Kleinere Portionen", "Bis zum Frühling gibt’s nur drei Kellen statt vier, dafür reichen die Vorräte länger. {a} träumt nachts von Knödeln."), ("Jeder isst sich satt", "Alle essen sich satt und sind guter Dinge. {n} zählt jeden Abend die Kohlköpfe.")],
        "Jeder macht es nun, wie er will, und schaut dem anderen auf den Teller."),
    // 69
    ("Ein alter Soldat möchte überwintern", "Am Tor steht ein alter Soldat mit nur einem Schuh. Darf er bis zum Frühling bei uns bleiben?", "Wer weiß, was der alles angestellt hat! Und das Brennholz wird uns ohnehin schon knapp.",
        &[("Er darf bleiben", "Der Soldat schläft im Stall und angelt den ganzen Tag. Den zweiten Schuh hat ihm {n} geschenkt."), ("Er muss weiter", "Der Soldat hat genickt und ist weitergegangen. {n} hat ihm noch ein Brot zugesteckt."), ("Nur wenn er mithilft", "Der alte Soldat hackt so viel Holz wie zwei junge Burschen. Sogar {a} grüßt ihn inzwischen.")],
        "Der Soldat hat bis zum Abend gewartet und ist dann allein weitergezogen."),
    // 70
    ("Das Kind von {n} will in die Welt hinaus", "Unser Kind will mit den Flößern fort, bis ans Meer! Bitte sagt ihm doch, dass es hierbleiben soll.", "Als ich jung war, wollt ich auch ans Meer. Für mich ist es nun zu spät. Lasst das Kind doch gehen!",
        &[("Geh, hier ist Reisegeld", "Das Kind ist mit drei Talern und einem großen Bündel losgezogen. {n} steht jeden Abend am Ufer."), ("Du bleibst hier", "Das Kind bleibt hier und wirft den lieben langen Tag Steine ins Wasser."), ("Erst bis zur nächsten Stadt", "Das Kind ist für drei Tage mit den Flößern unterwegs. In der Stadt will es nach einer Muschel suchen.")],
        "Am Morgen der Abreise hat das Kind verschlafen und ist dann doch hiergeblieben."),
    // 71
    ("Über {n} geht ein Spottlied um", "Nun singen sogar die Kinder ein Spottlied über mich! Wollt Ihr’s nicht verbieten?", "Von mir ist bloß die erste Strophe! Die andern fünf sind ganz von allein dazugekommen.",
        &[("Das Lied ist verboten", "Seit das Lied verboten ist, hört man es an allen Ecken summen."), ("Sing doch selbst mit", "Die siebte Strophe hat sich {n} ausgedacht. Die geht über {a}, und beide haben Tränen gelacht."), ("Das vergeht wieder", "Die Leute singen das Lied noch immer, und {n} geht nur noch im Dunkeln zum Brunnen.")],
        "{n} hat ein Lied über {a} gemacht, und das reimt sich sogar."),
    // 72
    ("Wo sollen {n} und {a} wohnen?", "Da haben wir Hochzeit gehalten und wissen nicht, wohin wir sollen! Dürfen wir bei meinen Eltern wohnen?", "Meine Mutter ist doch ganz allein daheim. Ich dachte, wir ziehen zu ihr.",
        &[("Zu den Eltern von {n}", "Die beiden wohnen bei den Eltern von {n}. Die Mutter von {a} kommt jeden Tag zu Besuch."), ("Zur Mutter von {a}", "Das junge Paar wohnt bei {a}, und die Mutter kocht jeden Tag für vier."), ("Baut euch etwas Eigenes an", "Die beiden haben sich eine kleine Stube angebaut. Beide Mütter haben schon die Möbel verrückt.")],
        "Vorerst schläft jeder wieder daheim, und abends rufen sie einander gute Nacht zu."),
    // 73
    ("Am Brunnen steht alles voll Matsch", "Am Brunnen stecken wir bis zu den Knöcheln im Schlamm. Habt Ihr ein paar Steine übrig, auf die wir treten können?", "Ein paar Äste würden es doch auch tun. Die Steine brauchen wir auf der Baustelle.",
        &[("Legt Steine hin", "Seit die Steine um den Brunnen liegen, bleibt keinem mehr der Schuh im Schlamm stecken."), ("Äste tun es auch", "Die Äste halten ein paar Tage. {n} hat trotzdem noch einen Schuh im Matsch gefunden."), ("Der trocknet schon", "Wer Wasser geholt hat, dem sieht man’s an den Hosenbeinen an. Der Schlamm ist noch knöcheltief.")],
        "{n} hat ein altes Brett hingelegt. Es ist noch am selben Tag versunken."),
    // 74
    ("{a} schnarcht das halbe Lager wach", "Wenn {a} schnarcht, wackelt bei uns die Zeltstange! Könnt Ihr das Zelt nicht ein Stück weiterrücken lassen?", "Ich merk davon doch gar nichts! Und ganz allein da draußen im Dunkeln fürchte ich mich.",
        &[("Zieh ein Stück weiter", "Das Zelt von {a} steht am Waldrand, und in der Nacht hat etwas aus dem Wald zurückgeschnarcht."), ("Alle schnarchen mal", "Das Zelt von {a} bleibt, wo es ist. {n} hat sich Moos in die Ohren gestopft."), ("Schlaf auf der Seite", "{n} hat {a} einen Tannenzapfen hinten ins Hemd genäht. Seitdem ist Ruhe, und beide lachen darüber.")],
        "{n} hat {a} in der Nacht dreimal geweckt, und am Morgen fielen beiden die Augen zu."),
    // 75
    ("Ein Flößer will unseren Fisch kaufen", "Unten hat ein Flößer angelegt und will uns Fisch abkaufen. Darf ich ihm welchen geben? Er zahlt sechs Taler!", "Und was kommt dann heut Abend auf den Tisch? Taler kann man doch nicht in die Pfanne legen.",
        &[("Verkauf ihm Fisch", "Der Flößer hat sechs Taler gezahlt. Zum Abendessen gab es dafür recht dünne Suppe."), ("Den essen wir selbst", "Der Flößer ist weitergefahren, und bei uns hat es bis in die Nacht nach gebratenem Fisch geduftet.")],
        "Der Flößer konnte nicht länger warten und hat vom Wasser aus gewunken."),
    // 76
    ("Welcher Hang wird zuerst gefällt?", "Drüben am Hang stehen die dicksten Bäume. Darf ich dort anfangen?", "Die Bäume halten uns doch den Wind vom Haus ab! Könnt Ihr nicht weiter hinten anfangen?",
        &[("Fang drüben an", "Seit die dicken Stämme am Hang liegen, pfeift bei {a} der Wind durch die Ritzen."), ("Weiter hinten fällen", "{n} fällt die Bäume weiter hinten und hat mit jedem Stamm einen längeren Weg. {a} hat Brot hinausgebracht.")],
        "{n} hat einfach drauflosgehackt, und {a} schaut jeden Tag nach, wie nah die Axt dem Haus schon kommt."),
    // 77
    ("Wer bekommt das nächste Haus?", "Wir schlafen schon am längsten im Zelt. Bekommen wir das nächste Haus, das fertig wird?", "Unser Kleines liegt nachts auf dem kalten Boden! Wollt Ihr uns nicht zuerst ins Haus lassen?",
        &[("{n} ist an der Reihe", "Das nächste Haus ist für {n}. Bis auch für {a} eins frei ist, schläft das Kind in drei Decken gewickelt."), ("Das Kind geht vor", "Das nächste Haus ist für {a} und das Kind. {n} lächelt tapfer und dreht sich weg."), ("Zieht das Los", "Ihr habt Hölzchen ziehen lassen und danach beiden einen Becher eingeschenkt. Da war keiner mehr böse.")],
        "Beide Familien haben ihre Bündel schon vor die Baustelle gestellt."),
    // 78
    ("Bei {n} riecht es nach Mist", "Der Misthaufen von {a} liegt uns gerade unterm Fenster. Muss der denn ausgerechnet da liegen?", "Wohin denn? Hinters Haus komm ich mit der Karre gar nicht durch.",
        &[("Der Mist muss weg", "{a} hat den ganzen Misthaufen fortgeschaufelt. Bei {n} steht das Fenster wieder offen."), ("Der Mist bleibt", "Weil der Mist liegen bleibt, bindet sich {n} zum Schlafen ein Tuch vor die Nase."), ("Bretterwand davorstellen", "An der neuen Bretterwand vor dem Misthaufen lässt {n} schon Bohnen hochranken.")],
        "{n} hat das Fenster zugenagelt und grüßt {a} nur noch mit zugehaltener Nase."),
    // 79
    ("{n} und {a} streiten um ein Suppenrezept", "{a} kocht meine Kohlsuppe nach und erzählt überall, die gäb’s in der Familie schon immer! Sagt Ihr den Leuten, von wem sie wirklich ist?", "Kohlsuppe kocht doch jeder! Meine Großmutter hat sie schon genauso gemacht.",
        &[("Kocht um die Wette", "Beide Töpfe waren leer, ehe wir uns versahen. Gewonnen haben alle, die mitessen durften."), ("Das Rezept gehört {n}", "{n} strahlt und setzt gleich noch einen Topf auf. Bei {a} kommt seither reichlich Pfeffer an die Suppe."), ("Die Oma von {a} war’s", "{a} hat auf die Großmutter angestoßen. Was bei {n} in den Topf kommt, erfährt kein Mensch mehr.")],
        "Seither kochen beide mittags dieselbe Suppe, und jeder soll sagen, welche besser schmeckt."),
    // 80
    ("{n} braucht die Wiese für die Wäsche", "Dürfen wir unsere Wäsche auf der Wiese trocknen? Die Kinder von {a} rennen uns ständig über die Laken.", "Wo sollen die Kinder denn sonst spielen? Im Wald ist es mir zu gefährlich.",
        &[("Die Wiese ist für die Wäsche", "Auf der Wiese liegen lauter weiße Laken. Die Kinder von {a} schauen vom Zaun herüber."), ("Die Kinder dürfen spielen", "Die Kinder toben weiter über die Wiese, und {n} hängt die Laken in die Bäume."), ("Vormittags Wäsche, dann Spiel", "Bis Mittag gehört die Wiese der Wäsche, danach den Kindern. Da muss man mit dem Waschen früh anfangen.")],
        "Auf den Laken von {n} kann man die Spuren der kleinen Füße bis zum letzten Zeh erkennen."),
    // 81
    ("Bei {a} weint jede Nacht ein Kind", "Jede Nacht weint das Kind von {a}, und wir liegen alle wach. Könnte die Familie nicht ein Stück weiter hinten schlafen?", "Es bekommt doch gerade Zähne! Ich hab selber seit einer Woche kein Auge zugemacht.",
        &[("Schlaft weiter hinten", "Seit {a} mit dem Kind ganz hinten im Lager schläft, hat {n} wieder ruhige Nächte und ein schlechtes Gewissen."), ("Kinder weinen eben", "Das Kind weint weiter, bis der Zahn da ist. {n} gähnt den ganzen Tag."), ("Tragt es abwechselnd herum", "Jede Nacht trägt jemand anderes das Kind herum. Beim Nachbarn schläft es immer sofort ein.")],
        "{n} hat dem Kind die halbe Nacht vorgesungen und dabei auch die Letzten geweckt."),
    // 82
    ("{a} hat die Säge von {n} zerbrochen", "Ich hab {a} meine Säge geliehen, und nun hab ich zwei halbe Sägen! Wer macht mir die wieder ganz?", "Die war doch schon ganz rostig, als ich sie bekommen hab! Das wäre jedem passiert.",
        &[("{a} muss sie ersetzen", "{a} legt für eine neue Säge Taler beiseite. Bei {n} bekommt vorerst keiner mehr etwas geliehen."), ("Das war einfach Pech", "{n} hat die beiden Hälften aufgehoben und zeigt sie jedem, der danach fragt."), ("Kauf {n} eine neue", "An der neuen Säge hat {n} gleich einmal gezeigt, wie {a} sie halten soll.")],
        "{n} will die Säge selbst flicken und leiht {a} nie wieder etwas."),
    // 83
    ("{n} hat einen Geldbeutel gefunden", "Am Weg lag ein Beutel mit fünf Talern! Darf ich den behalten, oder muss ich erst herumfragen?", "",
        &[("Frag erst herum", "Der Beutel gehörte einem Fuhrmann, der schon ganz verzweifelt war. {n} bekam einen Apfel zum Dank."), ("Behalt ihn", "{n} hat sich von den Talern etwas gegönnt. Manche fragen sich, wem der Beutel wohl fehlt."), ("Die Taler kommen zu mir", "Die fünf Taler liegen jetzt in deiner Truhe. {n} hätte wohl besser nichts gesagt.")],
        "{n} hat den Beutel an einen Ast am Weg gehängt. Am nächsten Tag war er weg."),
    // 84
    ("Krähen fressen die Saat auf", "Die Krähen picken uns die ganze Saat weg! Dürfen die Kinder von {a} sie heute verscheuchen?", "Meine Kinder sollen den lieben langen Tag auf dem Acker stehen? Die wollen auch einmal spielen!",
        &[("Kinder aufs Feld", "Die Kinder haben so laut gebrüllt, dass keine einzige Krähe gelandet ist. Abends waren sie heiser."), ("Lass die Kinder spielen", "Die Kinder haben gespielt, und die Krähen sind satt geworden. {n} sät eine Reihe noch einmal."), ("Vogelscheuche aufstellen", "Auf dem Acker steht eine Vogelscheuche mit einem Hut, den die Kinder ihr gemacht haben.")],
        "{n} hat den ganzen Tag selbst mit den Armen gerudert."),
    // 85
    ("{a} erzählt abends Gruselgeschichten", "Seit {a} am Feuer diese Schauergeschichten erzählt, traut sich unser Kind nicht mehr allein ins Bett. Gibt’s denn nichts Lustiges zu erzählen?", "Aber die Kinder betteln doch jeden Abend darum! Bei den lustigen schlafen sie mir ein.",
        &[("Nur noch lustige", "Bei der Geschichte vom Esel mit dem Hut sind die Großen schon früh zu Bett gegangen."), ("Weiter gruseln", "Abends rücken alle wieder dicht zusammen. Bei {n} darf das Kind mit ins große Bett."), ("Erst die Kleinen ins Bett", "Die Schauergeschichten gibt’s erst spät am Abend, wenn die Kleinen heimlich hinter der Zeltwand lauschen.")],
        "Sobald es spannend wird, hält {n} dem Kind die Ohren zu."),
    // 86
    ("Das Huhn von {n} legt bei {a}", "Unser Huhn läuft jeden Morgen zu {a} und legt dort sein Ei. Gehören die Eier dann nicht trotzdem uns?", "Es frisst doch auch jeden Tag bei mir! Da darf ich das Ei wohl behalten.",
        &[("Die Eier gehören {n}", "{n} holt jeden Morgen das Ei ab. {a} streut dem Huhn seither keine Körner mehr hin."), ("Die Eier gehören {a}", "{a} brät sich jeden Morgen ein Ei. {n} hat dem Huhn gründlich ins Gewissen geredet."), ("Teilt euch die Eier", "Einmal bekommt {n} das Ei und einmal {a}. Sonntags essen sie es zusammen.")],
        "Kaum sitzt das Huhn im Nest, stehen beide schon da und wollen als Erste ans Ei."),
    // 87
    ("Vom Dach von {a} läuft Wasser zu {n}", "Bei jedem Regen läuft uns das Wasser vom Dach von {a} geradewegs in die Stube. Wisst Ihr da Rat?", "Ich kann dem Regen doch nicht sagen, wo er hinlaufen soll! Zieht einen Graben ums Haus.",
        &[("{a} muss das Dach ändern", "Zwei Tage hat {a} auf dem Dach zugebracht. Bei {n} bleibt die Stube wieder trocken."), ("{n} soll einen Graben ziehen", "{n} hat einen Graben gezogen und ist dabei selbst zweimal hineingetreten."), ("Eine Rinne aus Brettern", "Durch die neue Rinne läuft das Wasser in eine Tonne, und beide holen sich dort ihr Gießwasser.")],
        "{n} hat vor der Tür einen kleinen Damm aus Lehm gebaut."),
    // 88
    ("Mittags ist es zu heiß zum Arbeiten", "Mittags ist es so heiß, dass mir die Axt aus den Händen rutscht. Dürfen wir uns dann ein Weilchen in den Schatten setzen?", "Dann stehen wir am Abend noch da, wenn alle anderen schon essen! Lasst uns lieber durcharbeiten.",
        &[("Macht mittags Pause", "Mittags ruht das halbe Dorf unterm Baum. Dafür kommt etwas weniger Holz ins Lager."), ("Arbeitet durch", "Alle haben durchgearbeitet. {n} hat den Kopf danach in den Brunneneimer gesteckt."), ("Fangt früher an", "Die Arbeit beginnt in aller Frühe, und mittags wird geruht. Für {a} könnt die Sonne ruhig später aufgehen.")],
        "{n} ist einfach im Schatten sitzen geblieben, und {a} hat laut geseufzt."),
    // 89
    ("{n} möchte lieber Kräuter sammeln", "Ich kenn mich gut mit Kräutern aus. Darf ich öfter in den Wald gehen und welche für die Kranken sammeln?", "Und wer trägt mir den zweiten Korb Holz? Ich kann doch nicht beide auf einmal schleppen!",
        &[("Geh Kräuter sammeln", "Bei {n} hängen überall Kräuter zum Trocknen, und {a} schleppt seufzend beide Körbe Holz."), ("Erst das Brennholz", "{n} trägt weiter Holz und steckt sich unterwegs ein paar Blätter in die Tasche."), ("Immer nur frühmorgens", "Vor der Arbeit geht {n} in den Wald und bringt {a} jedes Mal einen Becher Kräutertee mit.")],
        "{n} sammelt heimlich Kräuter, doch die grünen Finger verraten es."),
    // 90
    ("Auf dem Haus von {n} soll ein Fluch liegen", "{a} erzählt überall, unser Haus sei verflucht. Seither kommt kein Mensch mehr zu Besuch! Könnt Ihr uns helfen?", "Bei denen ist dreimal der Topf zersprungen! Das kann doch kein Zufall sein.",
        &[("{a} soll damit aufhören", "{a} verliert kein Wort mehr über das Haus, macht aber noch immer einen weiten Bogen darum."), ("Das Haus ausräuchern lassen", "Das ganze Haus riecht nach Kräutern. {a} hat geprüft, ob der Fluch weg ist, und ist zum Essen geblieben."), ("Iss dort zu Abend", "Du hast bei {n} gegessen, und kein Topf ist zersprungen. Danach wollten auf einmal alle zu Besuch kommen.")],
        "{n} hat ein Hufeisen über die Tür genagelt. Das ist {a} auf den Fuß gefallen."),
    // 91
    ("{a} war mit dem Boot von {n} unterwegs", "In aller Frühe ist {a} einfach mit meinem Boot davongefahren, und ich stand mit den Netzen am Ufer! Darf man das?", "Ich wollte doch nur schnell ans andere Ufer! Ich hab’s auch wieder ordentlich festgebunden.",
        &[("{a} hilft beim Fischen", "{a} hat den ganzen Tag für {n} die Netze eingeholt. Den Fisch riecht man noch von Weitem."), ("Das Boot ist für alle da", "Seit alle mit dem Boot fahren dürfen, muss {n} morgens oft erst nachsehen, an welchem Ufer es liegt."), ("Beim nächsten Mal fragen", "{a} hat versprochen, das nächste Mal zu fragen. {n} hat trotzdem die Ruder mit heimgenommen.")],
        "{n} hat das Boot mit drei Knoten festgemacht und bekommt sie selber kaum wieder auf."),
    // 92
    ("Ein Kesselflicker wartet am Weg", "Unten am Weg sitzt ein Kesselflicker. Für zwei Taler und eine warme Suppe flickt er uns sämtliche Töpfe. Soll ich ihn holen?", "",
        &[("Lass ihn alle flicken", "Alle Töpfe sind wieder dicht. Der Kesselflicker hat beim Abschied auf jedem einmal getrommelt."), ("Wir flicken selbst", "Der Kesselflicker ist weitergezogen, und {n} versucht, das Loch im Topf mit Teig zu stopfen."), ("Eine Suppe für einen Topf", "Fürs Flicken des größten Topfs gab’s zwei Teller Suppe. {n} fand das nur recht und billig.")],
        "Der Kesselflicker hat bis zum Abend gewartet und ist dann weitergezogen."),
    // 93
    ("Ein Flößer tauscht Steine gegen Bretter", "Unten liegt ein Floß voller Steine! Der Flößer will Bretter dafür. Sollen wir mit ihm tauschen?", "",
        &[("Tausch ehrlich", "Fünf Steine liegen am Ufer, und der Flößer hat mit den Brettern gleich sein Floß geflickt."), ("Handle ihn herunter", "Du hast vier Steine für zwei Bretter bekommen. {n} war das Feilschen ziemlich peinlich."), ("Wir behalten die Bretter", "Der Flößer ist mit seinen Steinen weitergefahren. {n} hat ihm noch lange nachgesehen.")],
        "Der Flößer hat keine Antwort bekommen und wieder abgelegt."),
    // 94
    ("{n} möchte mit allen in die Pilze", "Nach dem Regen steht der Wald voller Pilze! Dürfen wir heut die Arbeit ruhen lassen und alle miteinander in die Pilze gehen?", "Und wer baut dann weiter? Wir kommen ja so schon kaum voran.",
        &[("Geht in die Pilze", "Alle kamen mit vollen Körben heim. Wie laut {a} geschimpft hat, weil die Arbeit liegen blieb, hat das ganze Dorf gehört."), ("Heute wird gearbeitet", "Die Pilze bleiben stehen. {n} schaut bei der Arbeit immer wieder zum Waldrand."), ("Schick nur die Kinder", "Die Kinder haben einen ganzen Korb voll Pilze heimgebracht, und {a} hat sie allesamt geputzt.")],
        "{n} ist allein losgezogen und mit einem einzigen Pilz zurückgekommen."),
    // 95
    ("{n} hat nachts Wölfe gehört", "Heut Nacht haben ganz nah die Wölfe geheult! Können wir am Waldrand ein Feuer brennen lassen?", "Das schöne Brennholz! Das fehlt uns doch nachher, wenn es richtig kalt wird.",
        &[("Zündet ein Feuer an", "Seit nachts am Waldrand ein Feuer brennt, hört man die Wölfe nur noch aus der Ferne."), ("Spart das Holz", "Das Holz bleibt im Lager, und {n} legt sich abends die Axt neben das Bett."), ("Haltet zu zweit Wache", "{n} und {a} haben zusammen Wache gehalten. Gesehen haben sie nur einen sehr müden Fuchs.")],
        "{n} hat die ganze Nacht mit zwei Topfdeckeln geklappert."),
    // 96
    ("Wer darf beim Essen neben dir sitzen?", "Darf ich beim Essen einmal neben Euch sitzen? Beim letzten Mal saß da schon wieder {a}.", "Ich sitz doch so gern dort! Da hört man die schönsten Geschichten.",
        &[("Heute sitzt {n} hier", "{n} hat den ganzen Abend von früher erzählt. {a} hat am anderen Ende nur in der Suppe gerührt."), ("{a} bleibt sitzen", "{a} hat wieder den besten Platz bekommen. {n} hat sich mit dem Teller nach draußen gesetzt."), ("Jeden Abend jemand anderes", "Jeden Abend sitzt jetzt jemand anderes neben dir. Alle überlegen schon, was sie dir erzählen.")],
        "Beide haben sich auf denselben Stuhl gesetzt, und er hat sogar gehalten."),
    // 97
    ("Darf die Katze von {n} ins Lager?", "Unsere Katze würd so gern im Lager schlafen. Darf sie hinein? Mäuse fängt sie Euch auch.", "Die stiehlt mir jedes Mal den Fisch! Gestern hat sie einen halben weggeschleppt.",
        &[("Lass die Katze rein", "Seit die Mäuse fort sind, bleibt mehr im Lager übrig. Beim Essen hält {a} vorsichtshalber eine Hand über den Teller."), ("Die Katze bleibt draußen", "Die Katze sitzt vor der Lagertür und miaut. {n} setzt sich abends manchmal dazu."), ("Ein Brett für den Fisch", "Der Fisch liegt hoch oben auf einem Brett. Die Katze fängt Mäuse und schaut ab und zu hinauf.")],
        "Die Katze ist nachts durchs Fenster gestiegen und hat gar nicht erst gefragt."),
    // 98
    ("{a} gibt die Leiter nicht zurück", "Vor drei Wochen hab ich {a} unsere Leiter geliehen. Sorgt Ihr dafür, dass ich sie endlich wiederbekomme?", "Ich brauch sie doch bloß noch, bis mein Dach dicht ist! Soll ich vielleicht fliegen?",
        &[("Die Leiter geht zurück", "{n} hat die Leiter wieder. Bei {a} tropft es weiter, und zwar genau aufs Kopfkissen."), ("Erst wird das Dach fertig", "{a} macht erst das Dach fertig. {n} pflückt so lange nur die unteren Äpfel."), ("Baut eine zweite", "Jeder hat seine eigene Leiter, und {n} hat {a} sogar beim Dach geholfen.")],
        "{n} hat die Leiter nachts selbst geholt. {a} saß da noch auf dem Dach."),
    // 99
    ("Die Ziege von {a} hat ein Hemd gefressen", "Mein gutes Hemd hing auf der Leine, und die Ziege von {a} hat es gefressen! Wer gibt mir denn ein neues?", "Eine Ziege weiß doch nicht, was ein gutes Hemd ist! Hättest du es nicht höher hängen können?",
        &[("{a} näht ein neues", "Abend für Abend hat {a} am neuen Hemd genäht. Ein Ärmel ist ein wenig länger geraten als der andere."), ("Häng es nächstes Mal höher", "{n} hängt die Wäsche so hoch, dass man sie nur noch mit dem Schemel wieder herunterbekommt."), ("Ich bezahle das Hemd", "{n} hat ein neues Hemd, und sobald Wäsche auf der Leine hängt, bindet {a} die Ziege an.")],
        "Was vom Hemd übrig ist, trägt {n} als Halstuch, damit {a} es auch jeden Tag sieht."),
    // 100
    ("Auf dem Dach von {a} nistet ein Storch", "Bei {a} baut ein Storch sein Nest! Das bringt uns allen Glück. Darf er bleiben, auch wenn {a} schimpft?", "Glück? Das Nest wiegt so viel wie ein Ochse! Wenn das Dach einbricht, sitzt der Storch bei uns am Tisch.",
        &[("Der Storch bleibt", "Der Storch klappert jeden Morgen vom Dach. {a} schaut beim Frühstück dauernd nach oben."), ("Das Nest muss weg", "Das Nest ist weg, und das Dach von {a} hält. {n} hat dem Storch noch lange nachgeschaut."), ("Stützt das Dach ab", "Seit ein Balken das Dach stützt, hat {a} dem Storch sogar einen Namen gegeben.")],
        "Der Storch hat selbst entschieden und ist auf einen Baum umgezogen."),
    // 101
    ("{n} möchte einen fremden Hund behalten", "Mir ist ein Hund nachgelaufen, und er geht einfach nicht mehr weg. Darf ich ihn behalten?", "Gestern hat er meine Hühner angeschaut, als wären sie schon gebraten! Muss der wirklich bleiben?",
        &[("Der Hund darf bleiben", "Der Hund schläft bei {n} vor der Tür, und {a} zählt morgens und abends die Hühner."), ("Bring ihn wieder weg", "{n} hat den Hund weit weggebracht und ist ohne ein Wort wiedergekommen."), ("Bau ihm einen Zwinger", "Der Hund hat einen eigenen Verschlag, und {a} wirft ihm manchmal heimlich eine Rinde hin.")],
        "Der Hund hat sich einfach zwischen die beiden Türen gelegt und ist dort eingeschlafen."),
    // 102
    ("{n} hätte gern das Beet von {a}", "Bei {a} scheint den ganzen Tag die Sonne, und bei mir wächst nur Moos. Könnten wir die Beete nicht tauschen?", "Jeden Stein hab ich mit eigenen Händen aus dem Beet getragen! Warum soll ich’s denn hergeben?",
        &[("Tauscht die Beete", "{n} hat das Beet in der Sonne bekommen. Zum Abschied hat {a} noch einen Stein hineingeworfen."), ("Jeder behält sein Beet", "{a} gräbt zufrieden weiter. {n} sucht noch nach etwas, das gern im Schatten wächst."), ("Pflanzt beide Beete zusammen", "Der Kohl steht in der Sonne, der Salat im Schatten, und geerntet wird miteinander.")],
        "{n} hat das Moos gegossen, bis es richtig schön aussah."),
    // 103
    ("Es gibt nur einen Schleifstein", "Meine Axt ist so stumpf, dass die Bäume mich auslachen. Darf ich zuerst an den Schleifstein?", "Ich steh hier schon seit dem Frühstück! Mit meinem Beil kann man höchstens noch Butter streichen.",
        &[("Erst die Axt", "Mit der frisch geschärften Axt hat {n} gleich einen Stamm mehr gefällt. {a} hat derweil auf dem Hackklotz gesessen."), ("Erst das Beil", "{a} hackt wieder wie der Wind. {n} hat aus lauter Langeweile alle Äste sortiert."), ("Kauf einen zweiten", "Seit es zwei Schleifsteine gibt, schleifen {n} und {a} um die Wette.")],
        "Beide haben gleichzeitig geschliffen, einer links und einer rechts. Es hat furchtbar gequietscht."),
    // 104
    ("Seife oder Kerzen?", "Aus dem alten Fett könnt ich Seife kochen. Dann würden wir alle wieder einmal gut riechen. Wär das nichts?", "Aber dann sitzen wir abends im Dunkeln! Aus demselben Fett könnt ich zwanzig Kerzen ziehen.",
        &[("Koch Seife daraus", "Das ganze Dorf riecht nach Seife. {a} hat sich im Dunkeln am Tisch gestoßen."), ("Zieh Kerzen daraus", "Beim Licht der Kerzen sparen wir abends Brennholz. Wo viele Leute beisammenstehen, rümpft {n} die Nase."), ("Halb und halb", "Das Fett hat für ein Stück Seife und ein paar Kerzen gereicht. {a} hat sich nur einmal mit einer Kerze gewaschen.")],
        "Das Fett steht immer noch da und riecht inzwischen selbst nicht mehr gut."),
    // 105
    ("Ein Paar Stiefel ist übrig", "Der Händler hat ein Paar Stiefel vergessen, und mir passen sie wie angegossen. Darf ich sie behalten?", "Mir passen sie auch! Bei meinen Schuhen schauen vorn schon die Zehen heraus.",
        &[("{n} bekommt sie", "{n} stapft durch jede Pfütze, die sich finden lässt, und {a} geht außen herum."), ("{a} bekommt sie", "{a} hat endlich trockene Füße. {n} meint, die Stiefel hätten ohnehin gedrückt."), ("Verkauft die Stiefel", "Die Stiefel haben drei Taler gebracht. {n} und {a} haben ihnen beide nachgeschaut.")],
        "Den linken Stiefel trägt {n} und den rechten {a}."),
    // 106
    ("{n} möchte das Haus rot streichen", "Ich würd so gern unser Haus rot streichen, dann findet man auch im Nebel heim. Habt Ihr was dagegen?", "Ich muss den ganzen Tag von meinem Fenster aus draufschauen! Könnt’s nicht wenigstens braun sein?",
        &[("Streich es rot", "Das Haus leuchtet bis zum Waldrand. {a} hat am Fenster einen Vorhang aufgehängt."), ("Lass es, wie es ist", "Das Haus bleibt, wie es ist. Mit der Farbe hat {n} den Eimer angestrichen."), ("Nur Tür und Fenster", "Kaum waren Tür und Fenster rot, hat {a} gefragt, ob noch Farbe übrig ist.")],
        "{n} hat hinten angefangen, wo es {a} nicht sieht."),
    // 107
    ("Soll es einen freien Nachmittag geben?", "Dürfen wir uns jede Woche einen Nachmittag ausruhen? Meine Großmutter hat immer gesagt, sonst werden die Hände müde und der Kopf gleich mit.", "Und wer füttert dann die Tiere? Sitz ich einen halben Tag still, so rost ich ein!",
        &[("Ein Nachmittag für alle", "Einmal die Woche ist es nach dem Mittag so still, dass man den Bach hört. Nur {a} läuft bis zum Abend auf und ab."), ("Gearbeitet wird jeden Tag", "Alles bleibt, wie es war. {n} macht dafür beim Arbeiten sehr lange Pausen."), ("Wer mag, ruht sich aus", "{n} ruht sich aus, {a} arbeitet weiter, und beide meinen, sie hätten es besser getroffen.")],
        "{n} hat sich einfach hingelegt, und {a} hat ringsherum gefegt."),
    // 108
    ("{a} hat eine Wette verloren", "{a} hat gewettet, ich schaff keine zwölf Eier. Ich hab sie alle gegessen! Muss mir {a} da nicht einen Monat lang Wasser tragen?", "Habt Ihr die Eier gesehen? Die waren so klein! Und dafür soll ich einen ganzen Monat Wasser schleppen?",
        &[("Gewettet ist gewettet", "Jeden Morgen trägt {a} zwei Eimer Wasser zu {n}. Auf dem Weg geht erstaunlich viel davon verloren."), ("Die Wette gilt nicht", "{a} hat vor Freude einen Luftsprung gemacht. {n} hat noch immer Bauchweh von den Eiern."), ("Wettet noch einmal", "Diesmal ging es um Rüben, und beide mussten aufgeben. Das halbe Dorf hat zugeschaut statt zu arbeiten.")],
        "{a} hat drei Tage lang Wasser getragen und dann behauptet, der Monat sei um."),
    // 109
    ("{n} möchte abends mit allen singen", "Ich würd so gern abends mit allen zusammen singen. Dürfen wir uns dafür am Brunnen treffen?", "Ausgerechnet vor meinem Fenster? Die Hälfte trifft ja nicht einmal den Eimer, geschweige denn den Ton!",
        &[("Singt am Brunnen", "Abends wird am Brunnen gesungen. {a} stopft sich Wolle in die Ohren und summt trotzdem mit."), ("Abends ist Ruhe", "Abends bleibt es still. {n} singt nur noch beim Melken, und den Kühen gefällt’s."), ("{a} singt mit vor", "{a} gibt den Ton an, und wenn’s noch so schief klingt, die beiden haben ihre Freude daran.")],
        "Drei Leute haben gesungen, ein Hund hat geheult, und dann hat es geregnet."),
    // 110
    ("Die Kinder haben eine Hütte im Wald", "Unsere Kinder haben sich im Wald eine Hütte gebaut. Dürften sie die Nacht dort verbringen?", "Wenn die einen dürfen, wollen meine auch! Und wer sitzt dann die ganze Nacht wach? Ich!",
        &[("Lasst sie dort schlafen", "Die Kinder sind mit Harz in den Haaren aus dem Wald heimgekommen. {a} hat die ganze Nacht kein Auge zugetan."), ("Geschlafen wird daheim", "Die Kinder liegen daheim im Bett und sind beleidigt. Dafür haben die Eltern gut geschlafen."), ("{n} passt auf sie auf", "{n} hat vor der Hütte gewacht und ist am Morgen mit nassen Socken heimgekommen.")],
        "Beim ersten Ruf der Eule kurz nach Sonnenuntergang sind die Kinder heimgekommen."),
    // 111
    ("Die Kinder wünschen sich eine Schaukel", "An dem Baum bei {a} könnte man so schön eine Schaukel aufhängen. Hättet Ihr ein Brett für uns übrig?", "Dann quietscht und kreischt es ja den ganzen Tag vor meiner Tür! Geht das nicht woanders?",
        &[("Hängt sie dort auf", "Die Schaukel ist den ganzen Tag besetzt. {a} hat abends auch einmal kurz draufgesessen."), ("Hier keine Schaukel", "Vor dem Haus von {a} bleibt es ruhig. Die Kinder schaukeln am Gatter, bis es aus den Angeln fällt."), ("Weiter weg, mit Bank", "Die Schaukel hängt hinten am Bach, und daneben steht eine Bank für die Eltern.")],
        "Die Kinder haben sich ein Seil geholt. Es hat gehalten, bis alle sechs auf einmal draufsaßen."),
    // 112
    ("Der Bruder von {n} möchte zu Besuch kommen", "Mein Bruder wär gern ein paar Wochen bei uns zu Gast. Dürft er in der Zeit bei uns mitessen?", "Der war doch schon einmal hier! Der hat allein so viel gegessen wie wir alle zusammen am Sonntag.",
        &[("Er ist willkommen", "Wenn der Bruder beim Essen seine Geschichten erzählt, merkt man kaum, wie rasch der Kohl zur Neige geht."), ("Dafür reicht es nicht", "{n} hat dem Bruder absagen müssen und den ganzen Abend kaum geredet."), ("Wer isst, hilft auch mit", "Der Bruder hackt fleißig Holz, und sogar {a} hat ihm einen zweiten Teller hingestellt.")],
        "Der Bruder kam, hat das Dorf gesehen und ist beim nächsten Wagen wieder mitgefahren."),
    // 113
    ("{n} möchte die Mutter besuchen", "Meine Mutter ist alt, und ich hab sie so lang nicht gesehen. Darf ich für zwei Tage zu ihr, wenn {a} für mich einspringt?", "Dann trag ich ja doppelt so viel! Mein armes Kreuz fragt wieder keiner.",
        &[("Geh deine Mutter besuchen", "{n} war daheim und hat einen Kuchen mitgebracht. {a} hat das größte Stück genommen."), ("Du wirst hier gebraucht", "{n} ist geblieben und hat der Mutter einen langen Brief diktiert."), ("{a} bekommt Lohn dafür", "{n} ist auf dem Weg zur Mutter, und {a} zählt am Abend zufrieden die dazuverdienten Taler.")],
        "{n} ist bei Nacht zur Mutter und wieder heimgelaufen und am nächsten Tag im Stehen eingeschlafen."),
    // 114
    ("Soll ein Horn das Dorf wecken?", "Jeden Morgen verschläft der eine oder andere. Soll ich bei Sonnenaufgang ins Horn blasen, damit wir alle zur selben Zeit anfangen?", "Ins Horn? Gleich neben meinem Bett? Da fall ich ja vor Schreck aus den Federn!",
        &[("Blas ins Horn", "Beim ersten Licht sind alle wach und schaffen mehr als zuvor. Aus {a} ist seither kaum ein Wort herauszubringen."), ("Lass die Leute schlafen", "Es bleibt still am Morgen. {n} putzt das Horn und hängt es wieder an die Wand."), ("Klopf lieber an die Türen", "Morgens klopft {n} an jede Tür und bekommt meist schon an der dritten ein Stück Brot.")],
        "{n} hat ein einziges Mal geblasen. Danach war das Horn verschwunden."),
    // 115
    ("{n} wünscht sich einen Steg", "Jeden Tag spring ich hier übers Wasser, und jedes Mal werd ich nass. Dürften wir ein paar Bretter darüberlegen?", "Aber doch nicht da! Genau an der Stelle hol ich immer unser Wasser.",
        &[("Legt die Bretter hier hin", "Über die Bretter kommt man trockenen Fußes ans andere Ufer. {a} muss mit den Eimern ein Stück weiter gehen."), ("Ein Sprung schadet nicht", "{n} springt schon ein gutes Stück weiter, doch meist bleibt nur ein Bein trocken."), ("Ein Steg mit Platz für beide", "Der Steg ist breit genug zum Laufen und zum Schöpfen. Abends sitzen dort die Kinder.")],
        "{n} hat einen Baumstamm hingerollt, und der ist noch am selben Tag weggeschwommen."),
    // 116
    ("Großer Topf oder Heilsalbe?", "Mit einem richtig großen Topf könnt ich für alle auf einmal kochen. Hättet Ihr drei Taler dafür?", "Kauft lieber Salbe! Die Hälfte von uns hat Blasen an den Händen, so groß wie Haselnüsse.",
        &[("Kauft den Topf", "Der Topf ist so groß, dass ein Kind darin baden könnte. {a} pustet weiter auf die Blasen."), ("Kauft die Salbe", "Alle riechen nach Kräutern und können wieder fest zupacken. {n} kocht weiter in drei kleinen Töpfen."), ("Das Geld bleibt hier", "{n} kocht weiter in drei kleinen Töpfen, und {a} wickelt sich Lappen um die Hände.")],
        "Am Abend mussten wir die Suppe wieder in drei Runden austeilen."),
    // 117
    ("{a} hat heimlich gutes Holz genommen", "Unser schönstes Stück Lindenholz fehlt, und bei {a} liegen lauter Späne vor der Tür. Wollt Ihr nicht einmal nachfragen?", "Es wird doch eine Wiege! Ich wollte niemanden bestehlen, es sollte bloß eine Überraschung sein.",
        &[("Das Holz kommt zurück", "Das Lindenholz liegt wieder im Lager. Man sieht ihm schon an, dass es eine Wiege werden sollte."), ("Mach die Wiege fertig", "Die Wiege ist wunderschön geworden. {n} hat genau hingeschaut, ob noch mehr Holz fehlt."), ("Hack dafür Brennholz", "Dafür hat {a} Brennholz gehackt, und {n} durfte die Wiege als Erstes in Schwung bringen.")],
        "{n} hat im ganzen Dorf von der Wiege erzählt. Wen soll man damit noch überraschen?"),
    // 118
    ("{a} sitzt bei der Arbeit nur herum", "Seit gestern sitzt {a} bloß da, und ich lauf mir für zwei die Füße wund. Seht Ihr einmal nach, was los ist?", "Ich bin umgeknickt und kann kaum auftreten. Ich wollt nur nicht, dass es gleich alle wissen.",
        &[("Steh auf und hilf mit", "Seit {a} wieder mithumpelt, plagt {n} das Gewissen."), ("Schon den Fuß", "{a} legt den Fuß hoch und hat ihn schon jedem dreimal gezeigt. {n} läuft weiter für zwei."), ("Tauscht die Arbeit", "{a} tut, was im Sitzen geht, und {n} holt und trägt. So sind die beiden sogar schneller.")],
        "{n} hat sich einfach dazugesetzt, und die Arbeit ist liegen geblieben."),
    // 119
    ("Bei {a} brennt die ganze Nacht Licht", "Die Laterne von {a} scheint mir die ganze Nacht ins Gesicht. Könnte die nicht woanders hängen?", "Im Dunkeln tu ich kein Auge zu. Da knarrt immer etwas, und dann muss ich an früher denken.",
        &[("Nachts wird es dunkel", "{n} schläft wieder wie ein Stein. {a} sitzt lange wach und horcht."), ("Die Laterne bleibt an", "Die Laterne brennt weiter, und zum Schlafen zieht sich {n} einen Strumpf über die Augen."), ("Ein Brett davor", "Hinter dem Brett blendet die Laterne nicht mehr. {n} hat {a} noch eine kleine Katze aus Holz geschnitzt, die nachts Wache hält.")],
        "{n} hat die Laterne ausgepustet. Eine Stunde später brannten zwei."),
    // 120
    ("{a} erzählt, und keiner arbeitet mehr", "Erzählt {a} am Brunnen von früher, lassen alle die Arbeit liegen. Sagt Ihr bitte, dass die Geschichten bis zum Abend warten können?", "Aber abends schlafen sie mir doch nach drei Sätzen ein! Und das Beste kommt immer am Schluss.",
        &[("Tagsüber wird gearbeitet", "Alle sind wieder bei der Arbeit, und {a} erzählt dem Brunneneimer, wie es damals war."), ("Lass {a} erzählen", "Über der Geschichte vom Bären hat das ganze Dorf bis Mittag die Arbeit vergessen."), ("Erzähl beim Arbeiten", "{a} geht nebenher und erzählt weiter. Inzwischen will {n} selber wissen, wie’s ausgeht.")],
        "{n} hat sich beschwert, dann zugehört und am Ende am lautesten gelacht."),
    // 121
    ("Was kommt auf das Schild am Dorfeingang?", "Wir möchten ein Schild an den Weg stellen, damit Fremde wissen, wo sie sind. Kommt da ein Fisch drauf?", "Ein Fisch? Dann meinen die Leute noch, bei uns stinkt’s nach Fisch! Eine dicke Ähre wär doch viel freundlicher.",
        &[("Malt einen Fisch", "{n} hat dem Fisch auf dem Schild ein Lächeln quer übers ganze Gesicht gemalt."), ("Malt eine Ähre", "Am Weg hängt ein Schild mit einer Ähre, die für {n} eher wie ein Besen aussieht."), ("Vorne Fisch, hinten Ähre", "Wer kommt, sieht den Fisch, und wer geht, sieht die Ähre. So gefällt das Schild allen."), ("Wir brauchen kein Schild", "Es gibt kein Schild. Gestern hat wieder ein Fremder gefragt, ob er hier richtig ist.")],
        "Die beiden haben einen Fisch mit einer Ähre als Schwanz in die Scheunenwand geritzt."),
    // 122
    ("{n} und {a} ziehen am selben Eimer", "Mein Kohl lässt schon die Blätter hängen! Darf ich mit dem großen Eimer zuerst die Beete gießen?", "Und ich steh hier mit der Wäsche von vier Familien. Soll ich die vielleicht trocken waschen?",
        &[("Erst die Beete", "Der Kohl hat die Blätter wieder aufgerichtet. Bis die Wäsche auf der Leine hing, war es schon dunkel."), ("Erst die Wäsche", "Die Hemden sind sauber, doch der Kohl lässt trotz allem guten Zureden von {n} die Blätter hängen."), ("Waschwasser auf die Beete", "Erst wird gewaschen, dann mit demselben Wasser gegossen. Der Kohl war noch nie so sauber.")],
        "Der Eimer ist beim Ziehen umgefallen, und nass waren am Ende nur die beiden."),
    // 123
    ("{a} macht {n} nach", "{a} läuft hinter mir her und macht mir jeden Schritt und jedes Wort nach. Alle lachen! Sagt Ihr bitte, dass das aufhören soll?", "Ich mein’s doch nicht böse! Zieht man die Schultern dabei so hoch, sieht’s einfach lustig aus.",
        &[("{a} lässt das bleiben", "{a} macht niemanden mehr nach, und am Brunnen ist es ein bisschen langweiliger geworden."), ("Lach doch mit", "{n} hat mitgelacht, so gut es ging. Den andern fiel das Lachen leichter."), ("Jetzt macht {n} {a} nach", "{n} hat {a} so gut nachgemacht, dass am Ende beide auf dem Boden lagen vor Lachen.")],
        "Erst wenn {a} außer Sicht ist, traut sich {n} wieder auf den Weg."),
    // 124
    ("{n} hat einen Nussbaum entdeckt", "Ich hab einen Baum voller Nüsse gefunden, und {a} ist mir einfach nachgeschlichen! Gehört der nicht dem, der ihn findet?", "Seit wann gehört denn der Wald jemandem allein? Da hängen doch genug für uns alle!",
        &[("Der Baum gehört {n}", "Abend für Abend knackt {n} Nüsse und lässt die Schalen vor der Tür liegen, wo jeder sie sehen kann."), ("Die Nüsse sind für alle", "Das ganze Dorf hat Nüsse gesammelt und ins Lager getragen. Wo noch ein Baum steht, verrät {n} keinem mehr."), ("Teilt sie zu zweit", "{n} und {a} haben zusammen am Baum geschüttelt und beide gleich viele Beulen davongetragen.")],
        "Während die beiden noch stritten, hat ein Eichhörnchen den halben Baum leer gemacht."),
    // 125
    ("Am Brunnen ist eine Eisbahn", "Die Kinder haben sich am Brunnen eine Rutschbahn gemacht und sind so glücklich. Darf sie bleiben?", "Mit zwei vollen Eimern bin ich heut früh da drübergerutscht, auf dem Hosenboden bis zum Lager!",
        &[("Die Rutschbahn bleibt", "Die Kinder rutschen, bis es dunkel wird. Zum Wasserholen nimmt {a} einen Stock mit."), ("Streut Asche drauf", "Seit die Asche liegt, rutscht keiner mehr aus. Die Kinder schauen {a} noch tagelang böse an."), ("Rutscht hinter dem Lager", "Hinter dem Lager ist die Bahn noch länger, und {a} hat es heimlich auch ausprobiert.")],
        "Bis zum Mittag hatte die Sonne die ganze Rutschbahn in eine Pfütze verwandelt."),
    // 126
    ("{n} möchte alle an den Ofen einladen", "Manche sitzen im Winter ganz allein daheim. Darf ich sie an unseren Ofen holen, wenn Ihr mir etwas Holz dazugebt?", "Und wenn der Winter lang wird? Dann sitzen wir im März alle zusammen um einen kalten Ofen.",
        &[("Hier ist Holz dafür", "Bei {n} saßen elf Leute um den Ofen. Einer hat geschnarcht, und keinen hat es gestört."), ("Das Holz wird noch gebraucht", "Das Holz bleibt im Lager. {n} bringt den Nachbarn abends wenigstens etwas Heißes vorbei."), ("Jeder bringt ein Scheit mit", "Alle haben ein Scheit mitgebracht. Das kleinste kam von {a}, und warm genug war’s für alle.")],
        "{n} hat trotzdem eingeladen. Nach zwei Stunden mussten alle ihre Mäntel wieder anziehen."),
    // 127
    ("{n} möchte einen Maibaum aufstellen", "Bald ist Mai! Darf ich den schönsten Stamm mit Bändern schmücken? Dann haben wir endlich wieder einen Maibaum, um den wir tanzen können.", "Ausgerechnet den kerzengeraden Stamm! Daraus könnt ich die besten Bretter des ganzen Jahres sägen.",
        &[("Stellt den Maibaum auf", "Der Maibaum steht, und schon am Mittag wurde darunter getanzt. {a} hat ihm traurig auf die Rinde geklopft."), ("Sägt Bretter daraus", "Es sind wunderbare Bretter geworden. {n} hat die Bänder wieder in die Truhe gelegt."), ("Nehmt einen krummen", "Der Maibaum ist krumm wie ein Haken, und genau deshalb mögen ihn alle.")],
        "{n} hat die Bänder an einen Apfelbaum gebunden, mitten zwischen die summenden Bienen."),
    // 128
    ("Wer hilft der alten Nachbarin?", "Ich bring der alten Frau nebenan jeden Tag das Essen und das Holz. Könnten wir uns damit nicht alle abwechseln?", "Ich würd ja gern, nur hab ich selber alle Hände voll zu tun! Genügt es denn nicht, wenn einer geht?",
        &[("Alle wechseln sich ab", "Die Nachbarn wechseln sich täglich ab. Als {a} an der Reihe war, hat der Besuch drei Stunden gedauert."), ("Wer Zeit hat, geht hin", "Meist hat nur {n} Zeit für den Besuch. Dafür hebt die alte Frau immer den schönsten Apfel auf."), ("Ich gebe das Holz dazu", "{n} muss kein Holz mehr schleppen, und {a} trägt am Abend das Essen hinüber.")],
        "{n} geht weiter jeden Tag allein hin und grüßt {a} unterwegs nur noch knapp."),
    // 129
    ("{n} räuchert Fisch vor der Tür von {a}", "Hier zieht der Rauch am besten ab, da wird der Fisch richtig gut. Darf ich weiter vor dem Haus räuchern?", "Der Rauch zieht ab, und zwar genau in meine Stube! Sogar mein Kissen riecht schon nach Forelle.",
        &[("Räuchere hier weiter", "Der Fisch schmeckt prächtig und hält sich viel länger. Um {a} streichen den ganzen Tag die Katzen."), ("Nicht vor dem Haus", "{n} räuchert den Fisch am Ufer, wo der Wind den Rauch bald hierhin, bald dorthin treibt."), ("Baut einen Räucherschrank", "Der Räucherschrank steht hinten am Waldrand, und {a} bekommt immer den ersten Fisch.")],
        "{a} hat alle Fenster zugestopft. Seither riecht es in der Stube halb nach Forelle und halb nach {a}."),
    // 130
    ("Der beste Platz auf dem Feld ist umstritten", "Darf ich am Feldrand ein Stück für Blumen freilassen? Dann finden die Bienen auch zu uns.", "Blumen kann man nicht essen! Auf dem Stück könnten drei Reihen Kohl stehen.",
        &[("Lass Blumen wachsen", "Hinten am Feld summen die Bienen von Blüte zu Blüte. Eine Blume hat sich sogar {a} an den Hut gesteckt."), ("{a} entscheidet das", "{a} hat Bohnen gesät und jedem ein paar versprochen. {n} hat zwei Blumen am Rand versteckt."), ("Dort kommt Kohl hin", "Auf dem ganzen Stück steht Kohl in drei geraden Reihen. Für {n} und {a} blieb kein Fleckchen übrig.")],
        "Auf dem Stück wachsen lauter Brennnesseln, und überall sitzen Schmetterlinge darauf."),
    // 131
    ("Im Wald liegt ein verletztes Reh", "Im Wald liegt ein Reh mit einem kranken Bein. Darf ich es heimholen und pflegen, bis es wieder laufen kann?", "Und wer sammelt inzwischen das Holz? Bis das Reh wieder springt, ist es Winter!",
        &[("Hol das Reh heim", "Das Reh liegt im Stroh und frisst {n} aus der Hand. Die Kinder stehen den ganzen Tag davor."), ("Erst kommt das Holz", "Das Holz ist gesammelt. {n} hat dem Reh wenigstens noch Wasser hingestellt."), ("Pflegt es abends zu zweit", "Wenn {n} und {a} abends miteinander in den Wald gehen, wartet das Reh schon auf sie.")],
        "Das Reh ist am Morgen allein aufgestanden und davongehumpelt."),
    // 132
    ("{n} will im Lager alles aufschreiben", "Im Lager nimmt sich jeder, was er mag. Darf ich für jeden Kohlkopf, der hinausgeht, einen Strich machen?", "Muss ich denn gleich Rechenschaft ablegen, wenn mich nachts der Hunger packt? Vertraut Ihr uns nicht?",
        &[("Schreib alles auf", "Die ganze Wand ist voller Striche, und es fehlt viel weniger. {a} kommt nur noch, wenn {n} weg ist."), ("Wir vertrauen uns", "Keiner muss Striche machen, und darauf sind alle stolz. Einer hat sogar etwas zurückgelegt."), ("Jeder macht seinen Strich", "Jeder macht seinen Strich selbst, und der von {a} ist so fein, dass man ihn kaum sieht.")],
        "{n} hat drei Tage lang im Kopf gezählt und dann bei siebenundvierzig den Faden verloren."),
    // 133
    ("Bei {a} qualmt nachts der Ofen", "Riecht Ihr das auch? Bei {a} qualmt der Ofen so stark, dass bei uns alle husten. Soll ich ihn ausmachen?", "Wenn der Ofen ausgeht, ist es bei uns in einer Stunde eiskalt! Er raucht doch bloß, weil das Rohr verstopft ist.",
        &[("Mach den Ofen aus", "Der Rauch hat sich verzogen. Zum Schlafen hat {a} alle drei Hemden übereinandergezogen."), ("Der Ofen bleibt an", "Bei {a} blieb es warm. {n} hat mit einem nassen Tuch vor dem Gesicht geschlafen."), ("Mauert den Abzug neu", "Noch in der Nacht wurde der Abzug gerichtet. Danach saßen {n} und {a} schwarz wie Raben am Tisch.")],
        "{n} hat einen Eimer Wasser geholt und dann doch lieber nur gelüftet."),
    // 134
    ("Mitten in der Nacht klopft ein Fremder", "Da klopft jemand ans Tor und bittet um ein Bett für die Nacht. Soll ich aufmachen? Man sieht ja kaum die Hand vor Augen.", "",
        &[("Lass ihn herein", "Der Fremde hat in der Halle geschlafen und zwei Taler dagelassen. Die anderen haben kaum ein Auge zugemacht."), ("Gib ihm etwas zu essen", "Der Fremde hat am Tor eine warme Suppe gegessen und ist beim ersten Licht weitergezogen."), ("Das Tor bleibt zu", "Der Fremde ist weitergegangen, und {n} hat ihm noch lange in die Dunkelheit nachgeschaut.")],
        "Der Fremde hat noch zweimal geklopft und dann unter einem Baum geschlafen."),
    // 135
    ("Darf das Feuer die ganze Nacht brennen?", "Es ist gerade so gemütlich am Feuer! Dürfen wir noch ein paar Scheite nachlegen und bis zum Morgen sitzen bleiben?", "Und wer kommt morgen früh aus den Federn? Ich lieg im Bett und hör jedes Wort, so laut seid Ihr!",
        &[("Legt noch etwas nach", "Am Feuer wurde bis zum Morgen erzählt, und {a} hat vom Bett aus keine einzige Geschichte versäumt."), ("Jetzt wird geschlafen", "Das Feuer ist aus, und alle liegen im Bett. {n} hat im Dunkeln noch ein wenig weitererzählt."), ("{a} setzt sich dazu", "{a} wollte sich nur für einen Augenblick dazusetzen und ist länger geblieben als alle andern.")],
        "Das Feuer ist von allein ausgegangen, gerade als es spannend wurde."),
    // 136
    ("Nachts steht eine Kuh am Brunnen", "Am Brunnen steht eine Kuh und muht das ganze Dorf wach! {a} hat bestimmt wieder das Gatter offen gelassen. Wer bringt sie heim?", "Ich hab das Gatter zugemacht, ganz gewiss! Und wo soll ich im Dunkeln meine Schuhe finden?",
        &[("{a} bringt sie heim", "Auf dem Heimweg mit der Kuh ist {a} barfuß in eine Brennnessel getreten."), ("{n} bringt sie heim", "{n} hat die Kuh heimgebracht und unterwegs noch einen verlorenen Kohlkopf aufgehoben."), ("Geht zu zweit", "{n} zog vorne, {a} schob hinten, und am Ende haben alle drei im Stroh geschlafen.")],
        "Die Kuh hat bis zum Morgen gemuht und ist dann von selbst heimgegangen."),
    // 137
    ("Bei {n} tropft es ins Zelt", "Bei uns tropft es ins Zelt, und die Decken sind schon ganz klamm. Dürfen wir die große Plane vom Karren haben?", "Aber dann wird doch der Kohl auf dem Karren nass! Davon wollen wir alle noch lange essen.",
        &[("Nehmt die Plane", "{n} hat endlich trocken geschlafen. Dafür ist ein Korb Kohl auf dem Karren faul geworden."), ("Die Plane bleibt am Karren", "Der Kohl ist trocken geblieben. {n} hat die halbe Nacht einen Topf unter das Loch gehalten."), ("Macht ein Feuer vors Zelt", "Vor dem Zelt von {n} brennt ein eigenes Feuer, und die Decken sind wieder warm und trocken.")],
        "{n} hat die Decken ans Feuer gehängt. Sie riechen zwar nach Rauch, sind aber wieder trocken."),
    // 138
    ("{n} möchte den Karren zerlegen", "Der Karren steht ja bloß noch herum. Darf ich die Seitenwände abnehmen? Das gäb gute Bretter für ein Haus!", "Der Karren hat uns den ganzen Weg hierhergebracht! Und was machen wir, wenn wir ihn noch einmal brauchen?",
        &[("Nimm die Bretter", "Zwei gute Bretter hat {n} aus dem Karren gelöst. {a} streicht seither jeden Abend traurig um den Karren."), ("Der Karren bleibt ganz", "Der Karren bleibt, wie er ist. {a} sitzt abends gern darauf und erzählt vom langen Weg hierher."), ("Baut eine Bank daraus", "Aus einer Seitenwand ist eine Bank am Feuer geworden, und {n} und {a} sitzen abends oft nebeneinander darauf.")],
        "{n} hat einmal kräftig am Karren gezogen, sich einen Splitter geholt und es dann gelassen."),
    // 139
    ("Wer passt heute Nacht aufs Feuer auf?", "Soll das Feuer bis morgen brennen, muss einer aufbleiben. Ich hab schon die letzte Nacht gewacht. Kann mich {a} ablösen?", "Ich hab den ganzen Tag Holz geschleppt und kann kaum noch stehen! Kann nicht ein anderer die Wache übernehmen?",
        &[("{a} passt auf", "{a} hat die ganze Nacht Holz nachgelegt und ist beim Frühstück im Sitzen eingeschlafen."), ("{n} passt noch mal auf", "{n} hat noch eine Nacht durchgehalten, und {a} hat bis in den Morgen geschnarcht."), ("Lasst es ausgehen", "Wir haben Brennholz gespart, doch am Morgen froren alle und warteten auf etwas Warmes zu trinken.")],
        "{n} und {a} sind beide am Feuer eingeschlafen. Zum Glück war am Morgen noch Glut da."),
    // 140
    ("{n} möchte das erste Haus feiern", "Unser erstes Haus steht! Ist das nicht schön? Wollen wir das heut Abend miteinander am Feuer feiern?", "Wir schlafen immer noch im Zelt! Könnten wir nicht erst unser Haus bauen und danach feiern?",
        &[("Heute wird gefeiert", "Am Feuer wurde gesungen, bis der Mond hoch am Himmel stand. {a} ist früh ins Zelt gegangen."), ("Erst baut ihr weiter", "Zur Freude von {a} wird weitergebaut, und {n} singt beim Hämmern."), ("Feiert bei {a} am Zelt", "{n} hat den großen Topf zum Zelt von {a} getragen, und am Ende haben alle dort zusammen gegessen.")],
        "Aus dem Fest ist nichts geworden. {n} hat abends allein auf der neuen Türschwelle gesungen."),
    // 141
    ("Jemand aus dem Nachbardorf schaut vorbei", "Da ist jemand aus dem Nachbardorf und fragt, ob wir für immer hierbleiben. Was soll ich ausrichten?", "",
        &[("Ladet zum Essen ein", "Es wurde ein langer Abend am Feuer. Seither wissen wir, wo die besten Beeren wachsen und wo man besser nicht badet."), ("Sag, das ist jetzt unser Tal", "{n} hat es laut und deutlich gesagt. Da hat der Besuch genickt und sich eilig auf den Heimweg gemacht."), ("Bitte um etwas zu essen", "Am nächsten Morgen standen zwei Körbe voll Fisch am Weg. {n} war es noch immer unangenehm, darum gebeten zu haben.")],
        "Der Besuch hat eine Weile zugeschaut, freundlich gewinkt und ist wieder heimgegangen."),
    // 142
    ("Wohin kommt das stille Örtchen?", "{a} will das stille Örtchen gleich neben unser Zelt bauen! Wär hinter den Bäumen nicht ein guter Platz dafür?", "Soll ich nachts im Stockdunkeln bis hinter die Bäume laufen? Da trau ich mich doch nie hin!",
        &[("Hinter die Bäume damit", "Das Häuschen steht hinter den Bäumen. {a} nimmt immer jemanden mit und singt den ganzen Weg über laut."), ("Gleich neben die Zelte", "Es steht gleich neben den Zelten. {n} schläft seitdem mit dem Kopf am anderen Ende."), ("Auf halbem Weg, mit Licht", "Mit dem Platz auf halbem Weg sind {n} und {a} zufrieden, seit dort eine Laterne hängt.")],
        "Weil {n} und {a} beide heimlich gegraben haben, gibt’s gleich zwei stille Örtchen."),
    // 143
    ("{n} bittet um Hilfe bei der Steuer", "Von unserm Lohn geht noch die Steuer ab. Könnt Ihr uns zwei Taler für mein Kind dazugeben?", "Ich gönn dem Kind jeden Pfennig. Nur wer hilft uns andern dann?",
        &[("Zwei Taler für das Kind", "Bei {n} sind zwei Taler mehr im Beutel. {a} ärgert sich über die Ausnahme."), ("Keine Ausnahme", "{a} findet den Spruch gerecht. {n} hätte sich für das Kind mehr erhofft.")],
        "{n} hat die Bitte zurückgenommen. An der Steuer hat sich nichts geändert."),
    // 144
    ("Ein Speer oder Werkzeug?", "Wir haben kaum Waffen, ich weiß. Doch aus dem Eisen für einen Speer kann ich zwei gute Werkzeuge schmieden.", "Kommt ein Räuber, ist mir ein Speer lieber als eine Zange!",
        &[("Schmiede den Speer", "Vor der Schmiede liegt ein neuer Speer. {a} ist froh darüber."), ("Mach Werkzeug daraus", "{n} hat zwei Werkzeuge geschmiedet. {a} wartet weiter auf den Speer."), ("Hebt das Eisen auf", "Das Eisen bleibt im Vorrat. {n} und {a} ärgern sich beide über den Spruch.")],
        "{n} und {a} konnten sich nicht einigen. Das Eisen haben sie liegen lassen."),
    // 145
    ("Drei Taler für die Nachtwache?", "Wir haben nur den einen Turm und sollen von da aus das ganze Dorf im Auge behalten. Ist Euch das drei Taler extra wert?", "Und wer gibt mir drei Taler, wenn ich vor allen andern aufstehe?",
        &[("Drei Taler für die Wache", "{n} hat drei Taler mehr im Beutel. {a} nimmt dir das übel."), ("Kein Zuschlag", "{a} ist zufrieden. {n} findet, dass du die Nachtwache zu gering schätzt.")],
        "{n} hat die Frage nach dem Sold auf sich beruhen lassen."),
    // 146
    ("Brennholz oder Bauholz?", "Bei so vielen Leuten sind die paar Scheite bald weg. Darf ich zwei Stämme klein machen?", "So gerade Stämme hätte ich gern an der Säge. Zum Verheizen sind sie doch zu schade!",
        &[("Hack die Stämme klein", "{n} hat acht Bündel Brennholz gehackt. {a} trauert den geraden Stämmen nach."), ("Die Stämme bleiben ganz", "{a} ist froh um das Holz. {n} macht sich Sorgen, ob die Scheite reichen.")],
        "Die beiden Stämme sind vorerst ganz geblieben."),
    // 147
    ("Zehn Taler für vier Körbe Fisch", "Für vier Körbe Fisch bietet man uns auf dem Markt zehn Taler. Soll ich einschlagen?", "Und was kommt bei uns auf den Tisch? Wir haben ohnehin wenig zu essen.",
        &[("Verkauf die vier Körbe", "Die zehn Taler liegen in der Truhe. {a} ist der Appetit vergangen."), ("Der Fisch bleibt hier", "{a} ist froh, dass der Fisch im Dorf bleibt. {n} trauert den zehn Talern nach.")],
        "{n} hat den Fisch behalten."),
    // 148
    ("Wer zahlt die Runde in der Taverne?", "Wir haben nur die eine Schankstube. Geb ich jedem, der darum bittet, einen Becher umsonst, bin ich bald arm.", "Nur ein Fass für uns alle! Die Herrschaft kann doch die Runde zahlen.",
        &[("Das Fass geht aufs Haus", "{a} hat mit den andern angestoßen. {n} ärgert sich über das verschenkte Fass."), ("Ich zahle die Runde", "{n} hat für das Fass fünf Taler bekommen und mit {a} angestoßen."), ("Kein Freibier", "{n} ist froh, dass das Fass geschlossen bleibt. {a} hätte gern mit den andern angestoßen.")],
        "Das Fass ist geschlossen geblieben."),
    // 149
    ("Wie viel Korn darf in die Mühle?", "Bei so vielen Leuten geht uns das Mehl aus. Soll ich gleich vier Säcke Korn mahlen?", "Lasst mir etwas davon zum Brauen. Mit Mehl hab ich noch kein gutes Bier zustande gebracht.",
        &[("Mahl alle vier Säcke", "Vor der Mühle stehen vier Säcke Mehl. {a} macht sich Sorgen um das nächste Bier."), ("Mahl nur die Hälfte", "{n} hat zwei Säcke Mehl gemahlen. {a} ist mit der Teilung einverstanden."), ("Lasst das Korn im Lager", "{a} ist froh ums Korn. {n} hätte lieber Mehl im Vorrat.")],
        "Das Korn ist vorerst im Lager geblieben."),
    // 150
    ("Die Rücklage ist angebrochen", "Wir geben Euch von zehn Talern einen und doch müsst Ihr schon an die Rücklage. Sollen wir von zwanzig Talern lieber drei geben?", "Für Euch ist das nur ein Taler mehr. Davon kauf ich Brennholz für daheim.",
        &[("Auf 15 Prozent erhöhen", "Die Steuer ist auf 15 Prozent gestiegen. {a} und viele andere murren darüber."), ("Beim Zehnten bleiben", "Die Steuer bleibt bei zehn Prozent. {a} ist erleichtert, doch {n} sorgt sich um die Truhe.")],
        "Es ist beim Zehnten geblieben."),
    // 151
    ("Wer holt die losen Steine?", "Wir könnten noch drei Steine aus dem Bruch holen. Darf ich {a} zum Auflesen mitnehmen?", "Ich hab selber genug zu tun. Soll ich die Steine umsonst auflesen?",
        &[("Fünf Taler für die Hilfe", "Die drei Steine liegen bereit. {a} hat fünf Taler für die Hilfe bekommen."), ("{a} hilft ohne Lohn", "{a} hat die drei Steine aufgelesen und ist auf {n} gar nicht gut zu sprechen."), ("Lasst die Steine liegen", "{a} ist froh, dass die eigene Arbeit vorgeht. {n} hätte die Steine gern geholt.")],
        "Die drei Steine sind im Bruch geblieben."),
    // 152
    ("Darf das Dorf die Axt von {n} nehmen?", "Mein Vater hat mir seine Axt hinterlassen. Nun will {a} sie für alle haben. Darf ich sie denn nicht behalten?", "Werkzeug ist knapp, und die schöne Axt liegt bei euch daheim!",
        &[("Kauft die Axt für sechs Taler", "{n} hat sechs Taler bekommen. Die Axt liegt zum Abholen vor der Tür."), ("Die Axt gehört dem Dorf", "{n} hat die Axt vor die Tür gelegt und will mit {a} nichts mehr zu tun haben."), ("Die Axt bleibt bei {n}", "{n} darf die Axt behalten. {a} findet das ungerecht.")],
        "Die Axt ist bei {n} geblieben."),
];
