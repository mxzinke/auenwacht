//! What the people say who want something decided, in the order of regeln/src/faelle.rs. {n} comes with it, {a} is the other one.
//! Knows only the rules, so that a test there can read it too.

/// The slip; what {n} asks; what {a} says to it; button and end of every way; how it goes if nobody answers.
pub type Wort = (&'static str, &'static str, &'static str, &'static [(&'static str, &'static str)], &'static str);

#[rustfmt::skip]
pub const FAELLE: &[Wort] = &[
    // 0
    ("{n} möchte mit dem Zelt näher ans Feuer", "Darf unser Zelt näher ans Feuer? Unser Kleines hustet die ganze Nacht, und drüben bei {a} ist es so schön warm.", "Wir haben hier als Erste aufgebaut. Müssen wir jetzt wirklich in den Wind umziehen?",
        &[("Ans Feuer mit euch", "{n} schläft jetzt am Feuer. {a} ist umgezogen und sagt den beiden seither nicht mehr guten Morgen."), ("Bleibt, wo ihr seid", "{a} darf am Feuer bleiben. {n} stopft das Zelt mit Moos aus und ist enttäuscht."), ("Zweites Feuer anzünden", "Jetzt brennen zwei Feuer, und abends besuchen {n} und {a} sich gegenseitig.")],
        "{n} und {a} haben sich um den Platz am Feuer gestritten. Am Ende sind beide sitzen geblieben."),
    // 1
    ("{a} hackt schon vor Sonnenaufgang Holz", "Könnt Ihr {a} sagen, dass das Holzhacken erst nach Sonnenaufgang losgeht? Ich hab seit Tagen nicht mehr ausgeschlafen.", "Wenn ich später anfange, werd ich bis zum Abend nicht fertig. Und frieren will ja auch keiner, oder?",
        &[("Erst ausschlafen lassen", "{n} hat endlich wieder ausgeschlafen. Dafür liegt am Abend etwas weniger Brennholz da."), ("Lass {a} hacken", "{a} hackt weiter in aller Frühe. {n} zieht sich die Decke über die Ohren und schimpft."), ("Hackplatz verlegen", "{a} hackt jetzt hinten am Waldrand, und {n} bringt morgens sogar einen Becher Milch vorbei.")],
        "{n} hat {a} die Axt versteckt. Seitdem reden sie nicht mehr viel miteinander."),
    // 2
    ("{n} hat einen riesigen Hecht gefangen", "Schaut mal, was für ein Hecht! Darf ich den heute mit heimnehmen? So einen hab ich noch nie gefangen.", "Von dem Fisch würden heute drei Familien satt. Wollen wir ihn nicht lieber alle zusammen essen?",
        &[("Nimm ihn mit heim", "{n} hat den Hecht daheim gebraten und erzählt noch tagelang davon."), ("In den großen Topf", "Der Hecht hat für alle gereicht. {n} hätte ihn schon gern selbst behalten, hat aber auch zwei Teller gegessen.")],
        "{n} hat den Kopf behalten und den Rest verteilt. So ganz zufrieden war damit keiner."),
    // 3
    ("{n} und {a} streiten um den Zaun", "Seit heute früh steht der Zaun von {a} einen Schritt weit in unserem Garten. Könnt Ihr mal schauen kommen?", "Der Pfosten stand schon immer da! Man hat ihn bloß vor lauter Brennnesseln nicht gesehen.",
        &[("Zaun zurücksetzen", "{a} hat den Zaun zurückgesetzt und dabei jeden einzelnen Pfosten verflucht."), ("Der Zaun bleibt", "Der Zaun bleibt stehen. {n} misst jetzt jeden Abend mit Schritten nach."), ("Mit der Schnur ausmessen", "Ihr habt mit der Schnur nachgemessen, und beide haben am Ende dieselbe Zahl gerufen.")],
        "Über den Zaun wurde bis in die Nacht gestritten. Er steht jetzt irgendwo in der Mitte."),
    // 4
    ("Der Zaun ist über Nacht gewandert", "Der Zaun stand heute früh schon wieder woanders! Könnt Ihr dem endlich ein Ende machen?", "Ich hab ihn nur ein kleines bisschen gerade gerückt. Das hätte doch jeder so gemacht.",
        &[("{a} zahlt Strafe", "{a} hat drei Taler gezahlt. Der Zaun steht jetzt fest, aber gegrüßt wird nicht mehr."), ("Pflanzt eine Hecke", "{n} und {a} haben zusammen eine Hecke gepflanzt. Die läuft nachts niemandem davon."), ("Lass es gut sein", "{n} hat nachgegeben und stellt nun Kübel vor den Zaun, damit er nicht noch einmal wandert.")],
        "Jetzt rückt jede Nacht ein anderer den Zaun. Die Familien schauen sich nicht mehr an."),
    // 5
    ("Am Brunnen geht es morgens nicht voran", "Können wir ausmachen, wer morgens zuerst Wasser holt? {a} füllt vor mir immer erst vier Eimer.", "Ich steh dafür auch als Erstes auf! Wer früher kommt, darf doch auch früher schöpfen?",
        &[("Zwei Eimer für jeden", "Jeder holt jetzt zwei Eimer auf einmal. {a} läuft dafür zweimal und seufzt sehr laut."), ("Wer kommt, der schöpft", "Wer zuerst kommt, darf zuerst schöpfen. {n} stellt den Eimer jetzt schon am Abend hin."), ("Zweite Bank bauen", "Am Brunnen steht jetzt eine zweite Bank. Beim Warten wird dort so viel geredet, dass keiner mehr drängelt.")],
        "Am Brunnen wird weiter gedrängelt, und einmal ist ein Eimer übergelaufen. {n} hatte nasse Füße."),
    // 6
    ("Die Lauge im Bach vertreibt die Fische", "Könnt Ihr {a} bitten, weiter unten zu waschen? Seit die Lauge im Wasser ist, beißt bei mir kein Fisch mehr.", "Weiter unten ist doch alles voller Schlamm. Da wird die Wäsche ja schmutziger als vorher!",
        &[("Unten waschen", "Die Fische sind wieder da. {a} schleppt die Wäsche jetzt bis hinter die Biegung."), ("Wäsche geht vor", "{a} darf hier weiter waschen. {n} muss zum Angeln ein ganzes Stück laufen."), ("Waschsteg bauen", "{a} hat jetzt einen eigenen Waschsteg, und {n} hat gleich am ersten Abend Fisch vorbeigebracht.")],
        "{a} wäscht weiter an derselben Stelle, und {n} kommt mit halb leerem Korb heim."),
    // 7
    ("Darf {n} die alte Eiche fällen?", "Darf ich die alte Eiche umlegen? Allein aus der bekommen wir Balken für ein halbes Haus.", "Unter der Eiche haben wir uns am ersten Abend alle untergestellt. Bitte lasst sie doch stehen!",
        &[("Fäll sie", "Die Eiche ist gefallen. {n} hat vier Stämme daraus gemacht, und {a} hat sich ein Blatt aufgehoben."), ("Die Eiche bleibt", "Die Eiche darf stehen bleiben. {a} hat gleich den Kindern gezeigt, wo man am besten hinaufklettert.")],
        "{n} hat dann doch einen anderen Baum genommen, mit {a} aber den ganzen Tag kein Wort geredet."),
    // 8
    ("{n} und {a} brauchen dieselben Bretter", "Bei uns regnet es durchs Dach. Könnten wir die letzten guten Bretter dafür haben?", "Bei uns ist die Tür aus den Angeln gefallen! Heute Nacht stand auf einmal ein Fuchs in der Stube.",
        &[("Für das Dach", "Bei {n} ist es wieder trocken. {a} hängt erst mal eine Decke vor die Tür."), ("Für die Tür", "Bei {a} geht die Tür wieder zu. {n} stellt noch eine Weile Schüsseln unter das Dach."), ("Die bleiben im Lager", "Keiner bekommt Bretter. {n} und {a} helfen sich nun gegenseitig mit Moos und Lehm.")],
        "Die Bretter liegen immer noch da. Beide waren nachts heimlich nachzählen."),
    // 9
    ("Ein Kind von {n} soll etwas lernen", "{a} würde unser ältestes Kind in die Lehre nehmen. Aber wer hilft mir dann daheim? Was würdet Ihr machen?", "Das Kind hat so geschickte Hände! Es wär doch schade, wenn es immer nur Wasser schleppt.",
        &[("Ab in die Lehre", "Das Kind ist jetzt bei {a} in der Lehre und kommt jeden Abend mit neuen Geschichten heim."), ("Erst mal daheim helfen", "Das Kind bleibt daheim, und {n} ist froh darüber. {a} hätte sich so über einen Lehrling gefreut."), ("Halbe Tage, ich zahle", "Vormittags hilft das Kind daheim, nachmittags lernt es bei {a}. Abends schläft es beim Essen ein.")],
        "{n} hat sich nicht entscheiden können. {a} fragt nächstes Jahr noch einmal."),
    // 10
    ("Das Lehrkind von {a} hat ausgelernt", "Unser Kind hat bei {a} ausgelernt und wünscht sich eine eigene Werkbank. Würdet Ihr dabei helfen?", "Jetzt, wo wir so gut eingespielt sind? Ich hatte gehofft, dass es noch bei mir bleibt.",
        &[("Bleib bei {a}", "Die beiden arbeiten weiter zusammen, und {a} hat dem jungen Menschen die gute Säge überlassen."), ("Eigene Werkbank", "Die neue Werkbank steht. {n} platzt fast vor Stolz und zeigt sie jedem, der vorbeikommt.")],
        "Es bleibt fürs Erste bei {a}. Die Werkbank ist jetzt ein Wunsch für später."),
    // 11
    ("{n} und {a} treffen sich heimlich", "{a} und ich treffen uns jeden Abend hier am Wasser. Unsere Eltern dürfen das nicht wissen. Könnt Ihr ein gutes Wort für uns einlegen?", "Bitte sagt nicht nein! Ich hab den ganzen Tag geübt, was ich Euch sagen wollte, und jetzt ist es weg.",
        &[("Ich rede mit ihnen", "Die Eltern haben zugehört und am Ende sogar gelacht. {n} und {a} dürfen sich jetzt am Tag treffen."), ("Sagt es ihnen selbst", "{n} und {a} haben ihren ganzen Mut zusammengenommen. Die Eltern wollen noch darüber schlafen."), ("Schluss damit", "{n} und {a} dürfen sich nicht mehr treffen. Beide Familien geben nun einander die Schuld.")],
        "Die Eltern haben es selbst herausgefunden. {n} und {a} mussten viel erklären."),
    // 12
    ("Für {n} und {a} fehlt noch die Mitgift", "Wir möchten heiraten! Aber meine Eltern verlangen eine Mitgift, und {a} hat doch nichts. Könnt Ihr uns helfen?", "Ich könnte höchstens meine gute Decke mitbringen. Meint Ihr, das reicht ihnen?",
        &[("Die Burg zahlt", "Die Burg hat die Mitgift bezahlt. {n} und {a} haben Euch vor Freude beide gleichzeitig umarmt."), ("Heiratet ohne Mitgift", "{n} und {a} heiraten auch ohne Mitgift. Die Eltern mussten erst einmal schlucken."), ("Spart noch ein Jahr", "{n} und {a} wollen noch ein Jahr sparen. {n} hat auf dem Heimweg geweint.")],
        "Die beiden sparen jetzt gemeinsam und zählen jeden Abend, wie viel noch fehlt."),
    // 13
    ("Bei {n} verschwindet nachts Brennholz", "Jede Nacht fehlen bei uns ein paar Scheite, und bei {a} raucht es den ganzen Tag. Könnt Ihr mal nachsehen?", "Ich wollte es ja zurücklegen! Aber daheim war es so kalt, und die Kleine hat gezittert.",
        &[("Zurück damit, und Strafe", "{a} hat alles zurückgebracht und zwei Taler gezahlt. Die Leute tuscheln."), ("Nehmt Holz von der Burg", "{a} hat Holz von der Burg bekommen und Euch lange die Hand geschüttelt."), ("{a} hackt es nach", "{a} hackt für {n} das fehlende Holz nach. Beim dritten Stapel haben sie wieder miteinander geredet.")],
        "{n} schläft jetzt neben dem Holzstapel und schaut {a} böse an."),
    // 14
    ("Schon wieder fehlt Brennholz", "Diesmal fehlt das Holz aus dem Lager, und die Spur führt wieder zu {a}. Was machen wir denn jetzt?", "Ja, ich war es wieder. Ich hab mich einfach nicht getraut, noch einmal zu fragen.",
        &[("Vor allen rügen", "{a} musste es vor allen zugeben. Seither fehlt nichts mehr, aber {a} geht jedem aus dem Weg."), ("Winterholz schenken", "{a} hat genug Holz für den ganzen Winter bekommen und konnte vor Rührung nichts sagen."), ("Eine Woche Holz machen", "{a} macht eine Woche lang Holz für alle. {n} hat am zweiten Tag Suppe hingebracht.")],
        "Im Lager fehlt wieder etwas Holz. {n} hat jetzt ein Glöckchen an die Tür gehängt."),
    // 15
    ("{a} hat bei {n} Schulden", "Ich hab {a} drei Taler geliehen, und jetzt bekomm ich sie einfach nicht zurück. Könnt Ihr mir helfen?", "{n} kriegt das Geld ja! Aber doch nicht heute, erst muss ich den Zaun bezahlen.",
        &[("Zahl jetzt gleich", "{a} hat gezahlt und dafür den guten Mantel hergegeben. {n} hat jetzt drei Taler und einen Nachbarn weniger."), ("Lass {a} mehr Zeit", "{n} wartet noch ein paar Tage und schreibt sich das Datum an die Tür."), ("Ich leg es aus", "Ihr habt die drei Taler ausgelegt. {a} hat versprochen, dass Ihr sie wiederbekommt.")],
        "{n} fragt jetzt jeden Morgen nach dem Geld. {a} geht deshalb hinten herum aus dem Haus."),
    // 16
    ("{a} kann immer noch nicht zahlen", "Die Zeit ist um, und {a} hat noch immer kein Geld. Soll ich denn ewig warten?", "Zwei Taler hatte ich schon zusammen! Dann ist mir der Topf gesprungen, und wir brauchten doch einen neuen.",
        &[("Hol dir ein Pfand", "{n} hat den neuen Topf als Pfand mitgenommen. {a} kocht jetzt bei der Schwester."), ("{a} arbeitet es ab", "{a} hilft {n} drei Tage beim Dach. Danach haben sie die Schulden zusammen weggewischt."), ("Vergiss die drei Taler", "{a} ist die Schulden los und strahlt. {n} verleiht so bald nichts mehr.")],
        "{n} hat die Schulden mit Kreide an die Haustür von {a} geschrieben."),
    // 17
    ("{n} bringt die ausgelegten Taler zurück", "{a} hat das Geld zusammen und noch einen Taler dazugelegt. Nehmt Ihr es, oder darf {a} davon ein Huhn kaufen?", "Vier Taler, ganz allein gespart! Aber so ein Huhn wär schon schön, dann hätten die Kinder Eier.",
        &[("Ich nehm sie gern", "Vier Taler liegen wieder in der Truhe. {a} hat erleichtert aufgeatmet."), ("Kauf das Huhn", "{a} hat ein Huhn gekauft und nach Euch benannt. Das erste Ei bekommt {n}.")],
        "{n} hat die vier Taler einfach auf Euren Tisch gelegt."),
    // 18
    ("{n} und {a} erben dieselbe Truhe", "Meine Tante hat mir ihre Truhe versprochen, und jetzt steht sie auf einmal bei {a}. Könnt Ihr mir da helfen?", "Ich hab die Tante doch das ganze letzte Jahr gepflegt! Zählt das denn gar nicht?",
        &[("Sie gehört {n}", "Die Truhe steht jetzt bei {n}. {a} hat noch lange an der leeren Wand gestanden."), ("Sie gehört {a}", "{a} darf die Truhe behalten. {n} hat sich umgedreht und ist ohne ein Wort gegangen."), ("Verkaufen und teilen", "Die Truhe ist verkauft, und jeder hat seinen Teil bekommen. Glücklich ist keiner, böse aber auch nicht.")],
        "Die Truhe steht jetzt im Regen, weil keiner sie dem anderen lassen will."),
    // 19
    ("In der Truhe war ein geheimes Fach", "In der Truhe von der Tante war ein doppelter Boden mit lauter Talern drunter! Wem gehören die denn jetzt?", "Die Tante hat immer gesagt, wir sollen uns vertragen. Vielleicht hat sie das ja so gemeint?",
        &[("Wer die Truhe hat", "Das Geld bleibt bei der Truhe. Der alte Streit fängt damit noch einmal von vorn an."), ("Teilt es euch", "{n} und {a} haben das Geld geteilt und danach den ganzen Abend von der Tante erzählt."), ("In die Dorfkasse", "Sechs Taler liegen jetzt in der Truhe der Burg. Die Tante hätte sich darüber wohl gewundert.")],
        "{n} hat das Geld erst einmal vergraben und verrät niemandem, wo."),
    // 20
    ("{a} erzählt Schlechtes über {n}", "{a} erzählt überall, ich hätte beim Fischeteilen geschummelt. Könnt Ihr das bitte richtigstellen?", "Ich hab nur gesagt, dass der größte Fisch komischerweise bei {n} gelandet ist. Das hab ich doch selbst gesehen!",
        &[("Entschuldige dich", "{a} hat sich vor allen entschuldigt, aber man hat die Zähne dabei knirschen hören."), ("Redet unter vier Augen", "{n} und {a} haben sich ausgesprochen. Es war wohl wirklich nur ein Missverständnis."), ("Hör einfach weg", "{n} versucht wegzuhören, aber am Brunnen wird weiter gekichert.")],
        "Aus dem einen Fisch sind beim Weitererzählen inzwischen drei geworden."),
    // 21
    ("Die Hühner von {a} waren im Beet", "Die Hühner von {a} haben unsere ganzen Setzlinge ausgescharrt! Bekommen wir dafür etwas zurück?", "Hühner können doch nicht lesen, wem das Beet gehört. Und die Eier habt ihr letzte Woche gern genommen.",
        &[("Ersetz den Kohl", "{a} hat zwei Köpfe Kohl hergegeben, und die Hühner müssen erst einmal drinbleiben."), ("Gehege bauen", "Die Hühner haben jetzt ein Gehege. {n} füttert sie manchmal sogar durch den Zaun."), ("So sind Hühner eben", "Die Hühner laufen weiter frei herum. {n} bewacht das Beet jetzt mit dem Besen.")],
        "{n} hat ein Huhn eingefangen und gibt es nicht mehr her."),
    // 22
    ("Dürfen heute alle früher heim?", "Wir sind heute alle so müde. Dürfen wir eine Stunde früher heim?", "",
        &[("Geht ruhig", "Heute war früher Schluss. Vor den Häusern sitzen die Leute und strecken die Beine aus."), ("Heute noch nicht", "Alle haben bis zum Schluss gearbeitet. Es liegt mehr Holz da, aber gesungen hat heute keiner.")],
        "Die einen sind früher gegangen, die anderen geblieben. Morgen fragen sie Euch wieder."),
    // 23
    ("Ein Kreuz am Weg oder ein Dach überm Backtrog?", "Wir hätten so gern ein kleines Kreuz am Weg, wo man kurz stehen bleiben kann. Bekommen wir zwei Bretter dafür?", "Beten kann ich überall, aber der Teig wird nass. Könnten wir nicht erst ein Dach über den Backtrog bauen?",
        &[("Das Kreuz", "Am Weg steht jetzt ein Kreuz, und jemand hat schon Blumen hingestellt. {a} backt weiter unter einem Tuch."), ("Das Dach", "Über dem Backtrog ist jetzt ein Dach. {n} hat sich trotzdem ein kleines Kreuz aus Zweigen gebunden."), ("Beides zu teuer", "Beide sind leer ausgegangen und haben sich auf dem Heimweg gemeinsam über Euch beschwert.")],
        "{n} hat ein Kreuz aus Ästen aufgestellt. Beim ersten Wind ist es umgefallen."),
    // 24
    ("Eine nasse Familie sitzt am Weg", "Unten am Weg sitzt eine Familie, ganz durchnässt. Dürfen sie bei uns essen, bevor es dunkel wird?", "Wir haben doch selber gerade so genug im Topf. Was machen wir denn, wenn morgen die nächsten kommen?",
        &[("Gebt ihnen Fisch", "Die Familie hat sich satt gegessen und beim Abschied noch dreimal umgedreht und gewunken."), ("Nur ans Feuer", "Die Familie durfte sich trocknen und ist früh am Morgen weitergezogen."), ("Schickt sie weiter", "Die Familie ist weitergezogen. {n} hat ihnen lange nachgeschaut.")],
        "Die Familie hat vergeblich gewartet und ist dann in die Nacht weitergezogen."),
    // 25
    ("Die Familie von neulich schickt etwas", "Die nasse Familie von neulich hat eine neue Heimat gefunden! Ihr Bote fragt, womit sie Euch eine Freude machen können.", "",
        &[("Taler nehm ich gern", "Der Bote hat sechs Taler dagelassen und Grüße von allen fünfen ausgerichtet."), ("Wolle wäre schön", "Der Bote hat zwei Ballen Wolle gebracht. {n} hat gleich die Nase hineingesteckt."), ("Behaltet es, alles Gute", "Der Bote ist mit vollen Taschen und einem Brot von uns heimgegangen. Das spricht sich herum.")],
        "Der Bote hat drei Taler dagelassen und musste weiter."),
    // 26
    ("Im Bach liegt ein Baumstamm", "Der Regen hat einen dicken Stamm in den Bach gelegt. Sollen wir ihn rausziehen? Das gibt gutes Holz.", "Da kommt man doch jetzt trockenen Fußes rüber! Drüben gibt es so viele Beeren, lasst ihn doch liegen.",
        &[("Zieht ihn raus", "Der Stamm ist draußen und schon halb zersägt. {a} holt sich beim Beerensammeln wieder nasse Füße."), ("Lasst ihn als Steg", "Der Stamm bleibt liegen, und die Kinder balancieren den ganzen Tag hinüber.")],
        "Der Bach hat den Stamm über Nacht wieder mitgenommen."),
    // 27
    ("Wilde Bienen im hohlen Baum", "Da vorn im hohlen Baum wohnen Bienen! Darf ich sie ausräuchern und den Honig verkaufen?", "Macht sie doch nicht kaputt! Ich könnte ihnen Körbe bauen, dann haben wir jedes Jahr Honig.",
        &[("Honig jetzt holen", "{n} hat den Honig verkauft und ist an elf Stellen gestochen worden. {a} ist traurig um die Bienen."), ("Bau ihnen Körbe", "{a} hat drei Körbe geflochten, und die Bienen sind wirklich eingezogen. Jetzt braucht es etwas Geduld.")],
        "{n} hat ein bisschen Honig genascht und dafür eine dicke Backe bekommen."),
    // 28
    ("Die Bienenkörbe sind voll", "Die Bienen von {a} haben so viel Honig gemacht! Was machen wir jetzt mit den ganzen Töpfen?", "Ich hab gar nicht gewusst, dass Bienen so fleißig sind. Wollen wir ihn nicht mit allen teilen?",
        &[("Verkaufen", "Der Honig hat acht Taler gebracht. Die Kinder haben wenigstens die Töpfe auslecken dürfen."), ("Für jeden einen Topf", "In jedem Haus steht jetzt ein Topf Honig, und alle haben klebrige Finger."), ("Den verkauft {n}", "{n} hat den Honig verkauft und Euch drei Taler gegeben. {a} hätte gern auch etwas davon gehabt.")],
        "{a} hat den Honig verteilt, so gut es ging. Für die Burg war leider nichts mehr übrig."),
    // 29
    ("Die Kinder wollen drüben Beeren pflücken", "Hinter der Grenze hängt alles voller Beeren. Dürfen unsere Kinder da hinüber? Es sieht sie doch keiner.", "Und wenn der Nachbar sie erwischt? Dann haben wir den Ärger, und das wegen ein paar Beeren.",
        &[("Lasst sie pflücken", "Die Kinder kamen mit vollen Körben und blauen Mündern zurück. Der Nachbar hat zum Glück nichts gemerkt."), ("Wir bleiben hier", "Die Kinder haben auf unserer Seite gesucht und nur eine Handvoll gefunden."), ("Fragt drüben und zahlt", "Der Nachbar hat zwei Taler genommen und den Kindern noch die besten Stellen gezeigt.")],
        "Die Kinder waren längst drüben. {n} hat so getan, als wüsste niemand davon."),
    // 30
    ("Der Fuchs war im Hühnerstall", "Der Fuchs hat heut Nacht zwei Hühner geholt! Darf ich ihm eine Falle stellen?", "In so eine Falle treten doch auch die Kinder! Können wir nicht lieber den Stall dicht machen?",
        &[("Stell die Falle auf", "Der Fuchs ist gefangen, und der Pelz hat zwei Taler gebracht. {a} lässt die Kinder trotzdem nicht mehr dorthin."), ("Stall dicht machen", "Der Stall hat jetzt eine richtige Tür. Der Fuchs hat davorgesessen und ist wieder gegangen."), ("Er kommt schon nicht wieder", "Der Fuchs kam wieder. {n} hat nun noch ein Huhn, und das schläft in der Stube.")],
        "{n} hat die Hühner erst einmal mit in die Stube genommen."),
    // 31
    ("Ein Sturm zieht auf", "Da hinten wird es ganz schwarz! Sollen wir schnell die Dächer festbinden, bevor uns alles davonfliegt?", "Das Korn liegt noch draußen! Wenn das nass wird, können wir es wegwerfen.",
        &[("Zuerst die Dächer", "Die Dächer haben gehalten. Ein Teil vom Korn ist nass geworden und verdorben."), ("Zuerst das Korn", "Das Korn liegt im Trockenen. Dafür hat der Wind bei {n} das halbe Dach mitgenommen."), ("Beides, ich zahl’s", "Für vier Taler haben wirklich alle mit angepackt. Als der Sturm kam, war alles fest.")],
        "Der Sturm war schneller. Er hat Bretter und Korn mitgenommen."),
    // 32
    ("Heute Nacht gibt es Frost", "Heut Nacht friert es, und der Kohl kommt gerade erst heraus. Dürfen wir Feuer zwischen den Beeten machen?", "Wenn wir das ganze Holz draußen verbrennen, womit heizen wir denn dann drinnen?",
        &[("Macht Feuer", "Zwischen den Beeten haben die ganze Nacht kleine Feuer gebrannt. Der Kohl hat es geschafft."), ("Holz sparen", "Am Morgen waren die jungen Pflanzen schwarz. {n} fängt noch einmal von vorn an.")],
        "Der Frost hat einen Teil vom Kohl erwischt."),
    // 33
    ("Der Bach hat kaum noch Wasser", "Der Kohl lässt schon die Blätter hängen. Dürfen wir das Bachwasser zuerst auf die Beete leiten?", "Und was trinken wir dann? Bei uns kommt jetzt schon nur noch Schlamm aus dem Eimer.",
        &[("Erst die Beete", "Der Kohl steht wieder aufrecht. {a} läuft zum Trinken bis hinauf zur Quelle."), ("Erst die Eimer", "Alle haben genug zu trinken. {n} muss zusehen, wie der Kohl kleiner bleibt."), ("Morgens Eimer, abends Beete", "Morgens werden die Eimer gefüllt, abends die Beete. Es reicht gerade so für beides.")],
        "{n} hat nachts heimlich den Bach umgeleitet, und am Morgen war das Geschrei groß."),
    // 34
    ("Der Hund von {a} bellt die ganze Nacht", "Der Hund von {a} bellt jede Nacht den Mond an. Kann er nicht drinnen schlafen?", "Neulich hat er doch den Fremden am Lager verbellt! Da waren alle froh, dass er draußen war.",
        &[("Der Hund schläft drinnen", "Der Hund schläft jetzt drinnen auf den Füßen von {a}. {n} hört endlich wieder die Grillen."), ("Ein Wachhund bellt eben", "Der Hund bleibt draußen und passt auf. {n} hat sich Wachs in die Ohren gesteckt."), ("Hütte am Lager bauen", "Der Hund hat jetzt eine Hütte beim Lager und bellt dort, wo es keinen stört.")],
        "{n} bellt inzwischen nachts zurück."),
    // 35
    ("{a} übt nachts auf der Fiedel", "{a} übt jeden Abend dasselbe Lied auf der Fiedel und verspielt sich immer an derselben Stelle. Könnt Ihr da etwas machen?", "Wenn ich nicht üben darf, wird die Stelle doch nie besser! Und beim nächsten Fest wollen alle tanzen.",
        &[("Abends ist Ruhe", "Die Fiedel hängt an der Wand. {n} schläft gut, aber beim nächsten Fest wird wohl nur geklatscht."), ("Üb ruhig weiter", "{a} übt weiter, und gestern hat die Stelle zum ersten Mal geklappt. {n} hat trotzdem nicht geklatscht."), ("Üb draußen am Feld", "{a} übt jetzt draußen am Feld. Von weitem klingt es sogar schön, sagt {n}.")],
        "{n} hat eine Saite versteckt. {a} übt jetzt eben auf den anderen."),
    // 36
    ("Andacht oder Wirtshaus?", "Bei der Andacht waren wir gestern zu dritt, alle anderen saßen im Wirtshaus. Könnt Ihr es so lange zusperren?", "Die Leute schuften die ganze Woche. Darf man da nicht mal in Ruhe ein Bier trinken?",
        &[("Zur Andacht bleibt zu", "Zur Andacht ist das Wirtshaus zu. Jetzt kommen viele, schauen aber oft zur Tür."), ("Das Wirtshaus bleibt offen", "Das Wirtshaus bleibt offen. {n} betet nun auch für alle, die dort sitzen."), ("Erst Andacht, dann Bier", "Nach der Andacht gehen jetzt alle zusammen hinüber. {n} hat sogar ein kleines Bier getrunken.")],
        "{n} hat die Andacht vor der Wirtshaustür gehalten. {a} fand das gar nicht lustig."),
    // 37
    ("{n} wünscht sich dich als Paten", "Wir würden uns so freuen, wenn Ihr Pate von unserem Kleinen werdet. Macht Ihr das?", "",
        &[("Mit Freude, hier ein Geschenk", "Ihr seid jetzt Pate! Das Kleine hat die Münzen gleich in den Mund gesteckt."), ("Gern, aber ohne Geschenk", "Ihr seid jetzt Pate. Die anderen Eltern fragen schon, warum Ihr bei ihnen nie wart."), ("Dann wollen das alle", "{n} versteht es, ist aber doch ein bisschen traurig heimgegangen.")],
        "{n} hat die Großmutter gefragt. Die hat sofort ja gesagt."),
    // 38
    ("Sollen die Kinder mithelfen?", "Unsere Kinder sammeln den ganzen Tag Holz, und die von {a} spielen nur. Sollen nicht alle mithelfen?", "Ach, sie sind doch nur einmal klein! Holz schleppen müssen sie noch ihr ganzes Leben.",
        &[("Alle helfen mit", "Alle Kinder sammeln jetzt Holz. Der Stapel wächst, aber auf der Wiese ist es ganz still."), ("Lasst sie spielen", "Alle Kinder dürfen spielen, und man hört sie bis zur Burg lachen. {n} sammelt das Holz nun allein."), ("Vormittags helfen", "Vormittags wird geholfen, nachmittags gespielt. Die Kinder haben gleich ein Wettsammeln daraus gemacht.")],
        "Die Kinder haben sich selbst geeinigt und spielen jetzt zusammen Holzsammeln."),
    // 39
    ("Die Kinder von {a} haben einen Topf zerschossen", "Die Kinder von {a} haben mit der Schleuder unseren guten Topf getroffen! Wer kommt denn jetzt dafür auf?", "Sie haben doch auf den Zaunpfahl gezielt! Es tut ihnen auch schon furchtbar leid.",
        &[("{a} zahlt den Topf", "{a} hat einen neuen Topf besorgt und die Schleuder ins Feuer geworfen. Die Kinder haben geweint."), ("Die Kinder helfen dafür", "Die Kinder haben zwei Tage bei {n} Holz gestapelt und am Ende sogar Kuchen bekommen."), ("Ich kauf einen neuen", "Der neue Topf ist schöner als der alte. {n} und {a} haben ihn zusammen eingeweiht.")],
        "{n} kocht im gesprungenen Topf weiter und erzählt jedem, warum die Suppe tropft."),
    // 40
    ("{a} mahlt das eigene Korn zuerst", "{a} mahlt immer erst das eigene Korn, und wir stehen Stunden mit dem Sack da. Könnt Ihr mal mit {a} reden?", "Ich steh ja auch schon vor allen anderen auf! Ein bisschen was muss die Mühle doch für mich abwerfen.",
        &[("Der Reihe nach!", "Jetzt wird der Reihe nach gemahlen. {a} macht dabei ein Gesicht wie drei Tage Regen."), ("Lass {a} den Vorteil", "{a} darf weiter zuerst mahlen und ist seitdem doppelt so fleißig. {n} bringt sich jetzt einen Hocker mit."), ("Lohn für {a} statt Vorrang", "{a} bekommt jetzt einen kleinen Lohn, und in der Schlange geht es endlich vorwärts.")],
        "{n} hat sich vorgedrängelt, und dabei ist ein Sack geplatzt."),
    // 41
    ("Die Brote von {a} werden kleiner", "Findet Ihr nicht auch, dass die Brote von {a} immer kleiner werden? Könnt Ihr sie mal nachwiegen?", "Das Mehl ist halt knapp! Soll ich lieber große Brote backen und mittags nichts mehr haben?",
        &[("Ich wiege nach", "Ihr habt nachgewogen, und {n} hatte recht. Die Brote sind jetzt wieder so groß wie früher."), ("Klein ist besser als keins", "Die Brote bleiben klein, dafür reicht das Mehl länger. {n} isst jetzt eben zwei."), ("Mehr Mehl für {a}", "{a} hat zwei Säcke bekommen und gleich ein Brot in Herzform gebacken. Das war für {n}.")],
        "{n} hat das Brot vor allen Leuten auf die Waage gelegt. {a} war sehr gekränkt."),
    // 42
    ("Funken fliegen auf das Dach von {n}", "Gestern lag ein glühender Funke auf unserem Strohdach! Kann {a} nicht irgendwo anders schmieden?", "Ein Feuer ohne Funken hab ich noch nie gesehen. Und Werkzeug wollen am Ende ja doch alle.",
        &[("Nur bei Windstille", "{a} schmiedet nur noch bei Windstille. Es gibt weniger Werkzeug, aber {n} schläft wieder."), ("Die Arbeit geht vor", "{a} schmiedet weiter wie bisher. {n} hat jetzt immer zwei volle Eimer am Haus stehen."), ("Mauer dazwischen bauen", "Zwischen Schmiede und Haus steht jetzt eine kleine Mauer. Im Winter ist sie sogar schön warm.")],
        "{n} hat der Schmiede einen Eimer Wasser ins Feuer gekippt. {a} war außer sich."),
    // 43
    ("Die Säge kreischt bis in den Abend", "Die Säge von {a} hört man noch beim Abendessen. Kann nicht wenigstens abends Ruhe sein?", "Alle wollen Bretter, und zwar am liebsten gestern! Wann soll ich die denn sonst sägen?",
        &[("Abends ist Ruhe", "Abends ist es jetzt still. Es gibt ein paar Bretter weniger, und {n} summt beim Abwasch."), ("Wir brauchen die Bretter", "{a} sägt weiter bis zum Dunkelwerden. {n} schreit beim Essen gegen den Lärm an.")],
        "{n} singt jetzt abends so laut wie möglich gegen die Säge an."),
    // 44
    ("Steinstaub auf der Wäsche von {n}", "Meine Wäsche ist schon wieder grau vom Steinstaub! Könnte {a} am Waschtag nicht einfach mal aufhören?", "Und wer klopft dann die Steine? Auf der Baustelle warten sie doch schon auf mich.",
        &[("Am Waschtag ist Pause", "Am Waschtag ruht jetzt der Steinbruch. Die Hemden sind weiß, nur liegen weniger Steine bereit."), ("Die Steine gehen vor", "{a} klopft weiter. {n} trägt jetzt einfach nur noch Grau."), ("Wäscheplatz verlegen", "Die Wäsche hängt jetzt hinter der Hecke. {a} hat beim Leinespannen geholfen.")],
        "{n} hat {a} eine nasse graue Hose vor die Füße gelegt."),
    // 45
    ("{a} läuft quer durchs Kornfeld", "{a} läuft jeden Morgen quer durch mein Korn und tritt alles platt. Könnt Ihr das verbieten?", "Außen herum ist es doppelt so weit! Und ich trag ja jedes Mal einen schweren Korb.",
        &[("Außen herum gehen", "{a} geht jetzt außen herum und kommt später an. Das Korn richtet sich wieder auf."), ("Der Pfad bleibt", "Durch das Feld führt jetzt ein schmaler Pfad, den inzwischen alle benutzen. {n} rauft sich die Haare."), ("Bretterweg am Rand", "Am Feldrand liegt jetzt ein Bretterweg. Da ist man sogar schneller, gibt {a} zu.")],
        "{n} hat einen Graben gezogen, und {a} ist prompt hineingefallen."),
    // 46
    ("{a} angelt nachts heimlich", "Ich hab {a} heut Nacht mit einer Angel erwischt! Die Fische gehören doch allen, oder nicht?", "Es waren nur drei kleine. Meine Kinder können keinen Kohl mehr sehen, was soll ich denn machen?",
        &[("Zwei Taler Strafe", "{a} hat zwei Taler gezahlt und die Angel abgegeben. Die Kinder essen wieder Kohl."), ("Für die Kinder geht das", "{a} darf für die Kinder angeln. {n} findet, dann müsste das eigentlich jeder dürfen."), ("Angelt zusammen", "{n} und {a} fahren jetzt nachts zusammen hinaus und bringen doppelt so viel mit.")],
        "{n} hat die Angel von {a} ins Wasser geworfen."),
    // 47
    ("Jemand holzt die jungen Bäume ab", "{a} hat drei von meinen jungen Bäumen umgehackt! Die hab ich erst im Frühjahr gesetzt.", "Die waren so dünn, ich dachte, das ist Gestrüpp. Und wir brauchten doch schnell etwas zum Heizen.",
        &[("Zahl zwei Taler", "{a} hat für die Bäume bezahlt und macht nun einen großen Bogen um den jungen Wald."), ("Holz ist Holz", "{a} hat das Holz verheizt. {n} steht oft vor den drei Stümpfen."), ("Pflanz neue Bäume", "{a} hat unter den strengen Augen von {n} sechs neue Bäume gesetzt und ihnen Namen gegeben.")],
        "{n} hat um die übrigen Bäume Stroh gebunden und steht den halben Tag Wache."),
    // 48
    ("{a} ist auf dem Turm eingeschlafen", "{a} hat auf dem Turm geschnarcht, das hab ich bis in mein Bett gehört! Wer passt denn da auf uns auf?", "Es ist so kalt da oben, und ganz allein ist es auch. Nur ganz kurz hab ich die Augen zugemacht.",
        &[("Drei Taler Strafe", "{a} hat drei Taler gezahlt und bleibt jetzt wach, redet aber mit keinem mehr."), ("Das passiert jedem mal", "{a} hat sich hundertmal bedankt. {n} schläft seitdem mit einem offenen Auge."), ("Feuerkorb auf den Turm", "Oben auf dem Turm steht jetzt ein Feuerkorb. {a} winkt jeden Abend herunter.")],
        "{n} ist selbst auf den Turm gestiegen und hat {a} mit einem Topfdeckel geweckt."),
    // 49
    ("Streit um den besten Marktplatz", "Der Platz vorn am Brunnen war immer meiner, und heut steht {a} dort. Könnt Ihr das bitte klären?", "Hinten sieht mich doch kein Mensch! Letztes Mal hab ich den ganzen Tag drei Eier verkauft.",
        &[("Vorn steht {n}", "{n} steht wieder vorn. {a} ruft von hinten umso lauter."), ("Vorn steht {a}", "{a} steht jetzt vorn und hat schon mittags alles verkauft. {n} hat früh zusammengepackt."), ("Wer zahlt, steht vorn", "Beide zahlen jetzt für einen guten Platz. Vier Taler sind in der Truhe, gemurrt wird trotzdem."), ("Wechselt euch ab", "{n} und {a} wechseln sich jetzt ab und passen gegenseitig auf den Stand auf.")],
        "Beide haben ihren Stand so eng nebeneinander gestellt, dass keiner mehr durchkam."),
    // 50
    ("{n} kann die Axt nicht mehr heben", "Meine Arme wollen nicht mehr so wie früher. Darf ich mich jetzt öfter mal ans Feuer setzen?", "",
        &[("Ruh dich aus", "{n} sitzt jetzt am Feuer und erzählt den Kindern Geschichten. Es werden jeden Tag mehr Kinder."), ("Mach leichte Arbeit", "{n} flicht jetzt Körbe und bindet Reisig und sagt, so nützlich war man lange nicht."), ("Wir brauchen jede Hand", "{n} arbeitet weiter und muss sich nach jedem Baum lange hinsetzen.")],
        "{n} hat sich einfach hingesetzt, und keiner hat etwas gesagt."),
    // 51
    ("Heute Abend tanzen?", "Es ist so ein schöner Abend! Dürfen wir ein großes Feuer machen und ein bisschen tanzen?", "Morgen müssen wir doch wieder früh raus. Wer soll denn da schlafen, wenn alle singen?",
        &[("Macht ein Feuer!", "Bis spät wurde getanzt. {a} hat erst geschimpft und am Ende doch mit dem Fuß gewippt."), ("Heute wird geschlafen", "Alle sind früh ins Bett gegangen. {n} hat noch eine Weile allein vor sich hin gesummt.")],
        "Ein paar haben ohne Feuer getanzt, bis {a} aus dem Fenster gerufen hat."),
    // 52
    ("Wie soll der Bach heißen?", "Ich hab den Bach doch als Erstes gefunden. Darf er nach mir heißen?", "Gefunden! Hineingefallen ist {n}! Ich hab hier den Steg gelegt, also müsste er nach mir heißen.",
        &[("Nach {n}", "Der Bach heißt jetzt nach {n}. {a} sagt weiter nur „das Wasser da“."), ("Nach {a}", "Der Bach heißt jetzt nach {a}. {n} findet, er klingt seitdem anders."), ("Wir feiern eine Taufe", "Alle durften einen Namen rufen, und die Kinder waren am lautesten. Jetzt heißt er Plitschbach.")],
        "Jetzt hat der Bach zwei Namen, je nachdem, wen man fragt."),
    // 53
    ("Wo soll die Bank stehen?", "Bei uns ist abends noch so lange Sonne. Bekommen wir die neue Bank vors Haus?", "Bei uns kommt jeder vorbei! Da hätten doch viel mehr Leute etwas von der Bank.",
        &[("In die Sonne zu {n}", "Die Bank steht bei {n} in der Abendsonne. {a} kommt nicht herüber, um sich zu setzen."), ("An den Weg zu {a}", "Die Bank steht am Weg bei {a}, und es sitzt immer jemand drauf. {n} schaut von drüben zu."), ("Dann bauen wir zwei", "Es gibt jetzt zwei Bänke. {n} und {a} sitzen trotzdem meistens zusammen auf einer.")],
        "{n} und {a} haben die Bretter jeder zur Hälfte heimgetragen. Eine Bank wurde es nicht."),
    // 54
    ("{a} hat {n} ein Wunderöl verkauft", "{a} hat mir für zwei Taler ein Wunderöl verkauft, und mein Rücken tut immer noch weh! Bekomm ich mein Geld zurück?", "Bei mir hat es geholfen! Man muss halt auch daran glauben und nicht nur meckern.",
        &[("Gib das Geld zurück", "{n} hat die zwei Taler wieder. {a} sitzt jetzt auf neun Flaschen Öl."), ("Gekauft ist gekauft", "{n} hat das Öl für die Türangeln genommen. Da hat es dann wirklich geholfen."), ("Ich kauf das ganze Öl", "Die Burg hat das Öl gekauft. {n} hat das Geld wieder, und bei uns quietscht keine Tür mehr.")],
        "{n} hat {a} die Flasche vor die Haustür geschüttet, und dort ist es jetzt sehr rutschig."),
    // 55
    ("Äpfel hängen über den Zaun", "Der Ast hängt doch auf unserer Seite. Dürfen wir die Äpfel dann nicht auch pflücken?", "Aber der Baum steht bei uns! Ich hab ihn gegossen und geschnitten, und jetzt wollt ihr ernten?",
        &[("Was drüben hängt, gehört {n}", "{n} hat die Äpfel vom Ast gepflückt. {a} überlegt jetzt, ob der Ast noch gebraucht wird."), ("Der Baum gehört {a}", "{a} hat alle Äpfel geerntet, auch die über dem Zaun. {n} hat beim Zusehen Hunger bekommen."), ("Apfelmus für alle", "Aus den Äpfeln gab es Mus für das ganze Dorf. {n} hat geschält und {a} gerührt.")],
        "Die Äpfel sind nachts verschwunden. Beide sagen, der andere war es."),
    // 56
    ("Alle Hände aufs Feld?", "Das Korn ist reif, und es sieht nach Regen aus! Können heut alle mit aufs Feld kommen?", "Wir haben doch gerade die Wand aufgestellt. Wenn wir jetzt weggehen, wird uns alles nass.",
        &[("Alle aufs Feld", "Das Korn ist drin! Auf der Baustelle sind dafür ein paar Bretter nass geworden."), ("Baut weiter", "Auf der Baustelle ging es gut voran. Auf dem Feld hat {n} allein nicht alles geschafft."), ("Wer hilft, bekommt Lohn", "Für vier Taler sind viele nach der Arbeit noch aufs Feld gekommen. Fast alles ist im Trockenen.")],
        "Der Regen war schneller, und ein Teil vom Korn ist verdorben."),
    // 57
    ("Darf {n} bei {a} mit einziehen?", "Unser Holz reicht nicht. Dürften wir bis zum Frühling bei {a} in der warmen Stube schlafen?", "Wir sind doch schon zu fünft in einem Zimmer! Aber erfrieren soll natürlich auch keiner.",
        &[("Rückt zusammen", "Jetzt schlafen zwei Familien in einer Stube. Es ist eng und laut und wunderbar warm."), ("Jeder bleibt daheim", "{n} bleibt daheim und zieht alle Kleider übereinander an."), ("Holz von der Burg", "{n} hat Holz von der Burg bekommen, und {a} hat noch eine warme Decke dazugelegt.")],
        "{n} schläft jetzt mit der ganzen Familie in einem Bett. So geht es irgendwie."),
    // 58
    ("Wer schaufelt den Schnee weg?", "Ich schaufle hier jeden Morgen den ganzen Weg frei, und {a} stapft einfach durch! Muss da nicht jeder mithelfen?", "Ich steh um vier im Stall! Soll ich danach auch noch Schnee schaufeln?",
        &[("Heute schaufelt {a}", "{a} hat geschaufelt und den Schnee dabei genau vor die Tür von {n} geworfen."), ("Jeder vor seinem Haus", "Jeder schaufelt jetzt vor seinem Haus, und morgens rufen sie sich über die Schneehaufen Grüße zu."), ("Ich bezahl jemanden", "Die Jungen schaufeln für drei Taler alle Wege frei und bauen aus dem Rest eine Burg.")],
        "Keiner schaufelt mehr. {n} und {a} rutschen jetzt beide zum Brunnen."),
    // 59
    ("Hinter dem Hügel steht altes Gemäuer", "Hinterm Hügel hab ich ein altes Gemäuer gefunden, und drinnen klingt der Boden hohl! Darf ich dort graben? Ich bräuchte nur Fisch für zwei Tage.", "Da haben doch mal Leute gewohnt. Mir ist nicht wohl dabei, lasst sie lieber in Ruhe.",
        &[("Grab nach", "{n} ist mit Schaufel und Fisch losgezogen. {a} hat noch lange hinterhergerufen."), ("Holt nur die Steine", "Wir haben fünf gute Steine geholt. Vom hohlen Boden will jetzt keiner mehr etwas wissen."), ("Lasst es in Ruhe", "Das Gemäuer bleibt, wie es ist. {a} hat dort ein paar Blumen hingelegt.")],
        "{n} war heimlich dort und kam ganz blass zurück, wegen einer Eule."),
    // 60
    ("{n} hat einen Silberbecher gefunden", "Unter dem Boden lag ein silberner Becher mit einem fremden Wappen! Was machen wir denn jetzt damit?", "Den vermisst bestimmt jemand. Würdet Ihr so etwas nicht auch wiederhaben wollen?",
        &[("Einschmelzen", "Aus dem Becher sind neun Taler geworden. {a} hat gesagt, das bringt kein Glück."), ("Dem Besitzer schicken", "Der Becher ist auf dem Weg zu seinem Besitzer. Man erzählt sich, wie ehrlich es bei uns zugeht."), ("Behalt ihn, {n}", "{n} trinkt jetzt sogar Wasser aus Silber und lädt jeden ein, auch einmal zu probieren.")],
        "{n} hat den Becher im Garten vergraben und sucht seither die Stelle."),
    // 61
    ("Die Leute haben Angst vor dir", "Manche trauen sich gar nicht mehr zu Euch. Wollt Ihr Euch heut Abend nicht mal zu uns ans Feuer setzen?", "",
        &[("Ich komm gern", "Ihr habt bis spät am Feuer gesessen. Erst war es still, dann wollten alle neben Euch sitzen."), ("Respekt ist nichts Schlechtes", "Die Leute arbeiten fleißig, werden aber sofort leise, wenn Ihr vorbeigeht.")],
        "Am Feuer haben sie Euch einen Platz freigehalten. Er ist leer geblieben."),
    // 62
    ("Keiner hört mehr auf {n}", "Ich sag den Leuten was, und sie lachen nur, weil Ihr ja doch nie schimpft. Könnt Ihr mal ein ernstes Wort reden?", "",
        &[("Ab jetzt wird gespurt", "Ihr habt ein ernstes Wort geredet. Jetzt wird wieder gearbeitet, nur gelacht wird weniger."), ("Lachen schadet nicht", "Die Leute haben weiter ihren Spaß. {n} macht jetzt eben die halbe Arbeit allein.")],
        "Es blieb viel Holz liegen, weil jeder dachte, der andere macht das schon."),
    // 63
    ("Die Leute nennen dich geizig", "Die Leute erzählen, dass Ihr abends die Rüben zählt. Wollt Ihr nicht mal alle zum Essen einladen?", "",
        &[("Ich lade alle ein", "Alle haben gegessen, bis nichts mehr hineinging. Vom Rübenzählen redet jetzt keiner mehr."), ("Einer muss ja zählen", "Ihr zählt weiter. Dafür haben die Kinder jetzt ein Lied darüber.")],
        "Die Leute zählen jetzt auch, und zwar, wie lange Ihr noch wartet."),
    // 64
    ("Alle wollen etwas von dir", "Ihr seid doch immer so großzügig. Könntet Ihr mir vier Taler für einen neuen Wagen geben?", "Wenn {n} etwas bekommt, dann bitte ich auch! Unser Dach hätte es wirklich nötiger.",
        &[("Der Wagen für {n}", "{n} hat jetzt einen Wagen und fährt damit überall vorbei. {a} schaut dann immer weg."), ("Das Dach für {a}", "{a} hat jetzt ein dichtes Dach. {n} schiebt weiter den alten Karren mit dem Eierrad."), ("Heute für keinen", "Beide sind leer ausgegangen. Die anderen im Dorf fanden das ganz richtig so.")],
        "{n} und {a} haben sich vor der Burg gestritten, wer zuerst gefragt hat."),
    // 65
    ("Das Nachbardorf bittet um dein Urteil", "Drüben im Nachbardorf streiten sie seit Wochen. Sie haben gehört, wie gerecht Ihr seid. Würdet Ihr hingehen? Sie zahlen auch.", "",
        &[("Ich reite hin", "Der Streit ist geschlichtet, und Ihr habt sieben Taler mitgebracht. Hier haben inzwischen alle auf Euch gewartet."), ("Ich werde hier gebraucht", "Ihr seid geblieben. Die Leute haben sich gefreut, dass Ihr zuerst an sie denkt.")],
        "Die Nachbarn haben gewürfelt, und jetzt ist der Streit noch größer."),
    // 66
    ("{n} und {a} reden kein Wort mehr", "Mit {a} red ich kein Wort mehr, und jetzt fangen schon die Kinder damit an. Könnt Ihr uns irgendwie helfen?", "Ich hab ja auch keine Freude daran. Aber den Anfang machen will ich auch nicht!",
        &[("Esst zusammen, ich zahle", "Beim Essen haben {n} und {a} erst geschwiegen, dann geweint und dann gelacht."), ("Gebt euch die Hand, sofort!", "{n} und {a} haben sich die Hand gegeben, mit steifem Arm und ohne sich anzusehen. Immerhin."), ("Geht euch aus dem Weg", "Beide gehen sich jetzt aus dem Weg. Das ganze Dorf läuft auf Zehenspitzen.")],
        "Die beiden schweigen weiter. Wenn sie sich etwas sagen müssen, schicken sie die Kinder."),
    // 67
    ("{n} und {a} wollen einen gemeinsamen Schuppen", "{a} und ich wollen unsere Vorräte zusammenlegen. Bekommen wir drei Bretter für einen Schuppen?", "Dann kochen wir immer für beide Familien, und keiner steht mehr allein am Herd!",
        &[("Baut euren Schuppen", "Der Schuppen steht und ist schon voll. Ein paar andere hätten jetzt auch gern einen."), ("Alles bleibt im Lager", "{n} und {a} sind ein bisschen enttäuscht. Die anderen finden es gut, dass im Lager alles für alle da ist.")],
        "{n} und {a} haben sich aus Ästen selbst etwas zusammengebaut."),
    // 68
    ("Sollen alle weniger essen?", "Der Winter ist noch lang. Sollten wir nicht alle etwas weniger essen, damit es bis zum Frühling reicht?", "Mit leerem Bauch friert man doch doppelt! Lasst uns essen, solange etwas da ist.",
        &[("Kleinere Portionen", "Die Teller sind halb leer, aber im Lager sieht es jetzt besser aus. {a} träumt nachts von Knödeln."), ("Jeder isst sich satt", "Alle essen sich satt und sind guter Dinge. {n} zählt jeden Abend die Kohlköpfe.")],
        "Jeder macht es nun, wie er will, und schaut dem anderen auf den Teller."),
    // 69
    ("Ein alter Soldat möchte überwintern", "Am Tor steht ein alter Soldat mit nur einem Schuh. Darf er bis zum Frühling bei uns bleiben?", "Wer weiß, was der alles angestellt hat! Und das Holz wird uns doch jetzt schon knapp.",
        &[("Er darf bleiben", "Der Soldat schläft im Stall und angelt den ganzen Tag. Den zweiten Schuh hat ihm {n} geschenkt."), ("Er muss weiter", "Der Soldat hat genickt und ist weitergegangen. {n} hat ihm noch ein Brot zugesteckt."), ("Nur wenn er mithilft", "Der Soldat hackt Holz wie zwei Junge. Sogar {a} grüßt ihn inzwischen.")],
        "Der Soldat hat bis zum Abend gewartet und ist dann allein weitergezogen."),
    // 70
    ("Das Kind von {n} will in die Welt hinaus", "Unser Kind will mit den Flößern fort, bis ans Meer! Bitte sagt ihm doch, dass es hierbleiben soll.", "Als ich jung war, wollte ich auch das Meer sehen, und jetzt ist es zu spät. Lasst das Kind doch gehen!",
        &[("Geh, hier ist Reisegeld", "Das Kind ist mit drei Talern und einem großen Bündel losgezogen. {n} steht jeden Abend am Ufer."), ("Du bleibst hier", "Das Kind bleibt da und wirft jetzt den ganzen Tag Steine ins Wasser."), ("Erst bis zur nächsten Stadt", "Das Kind war drei Tage fort und kam mit Heimweh und einer Muschel zurück.")],
        "Das Kind ist doch dageblieben, weil es an dem Morgen verschlafen hat."),
    // 71
    ("Über {n} geht ein Spottlied um", "Jetzt gibt es auch noch ein Lied über mich! Die Kinder singen es schon. Könnt Ihr das verbieten?", "Ich hab doch nur die erste Strophe gemacht! Die anderen fünf sind von ganz allein dazugekommen.",
        &[("Das Lied ist verboten", "Das Lied ist verboten. Jetzt wird es gesummt."), ("Sing doch selbst mit", "{n} hat sich eine siebte Strophe ausgedacht, und zwar über {a}. Beide haben Tränen gelacht."), ("Das vergeht wieder", "Das Lied hält sich hartnäckig. {n} geht nur noch im Dunkeln zum Brunnen.")],
        "{n} hat ein Lied über {a} gemacht, und das reimt sich sogar."),
    // 72
    ("Wo sollen {n} und {a} wohnen?", "Wir sind verheiratet, und jetzt wissen wir nicht, wohin! Dürfen wir bei meinen Eltern wohnen?", "Meine Mutter ist doch ganz allein daheim. Ich dachte, wir ziehen zu ihr.",
        &[("Zu den Eltern von {n}", "Das junge Paar wohnt bei {n} daheim. Die Mutter von {a} kommt jetzt jeden Tag zu Besuch."), ("Zur Mutter von {a}", "Das junge Paar wohnt bei {a}, und die Mutter kocht jeden Tag für vier."), ("Baut euch etwas Eigenes an", "Das junge Paar hat jetzt eine eigene kleine Stube angebaut. Beide Mütter haben schon umgeräumt.")],
        "Jetzt wohnt jeder erst einmal wieder daheim, und abends rufen sie sich gute Nacht zu."),
    // 73
    ("Am Brunnen steht alles voll Matsch", "Am Brunnen versinkt man bis zu den Knöcheln. Bekommen wir ein paar Steine zum Drauftreten?", "Ein paar Äste würden es doch auch tun. Die Steine brauchen wir auf der Baustelle.",
        &[("Legt Steine hin", "Um den Brunnen liegen jetzt Steine, und keiner verliert mehr seinen Schuh."), ("Äste tun es auch", "Die Äste halten ein paar Tage. {n} hat trotzdem noch einen Schuh im Matsch gefunden."), ("Der trocknet schon", "Der Matsch bleibt. Man erkennt jetzt jeden an seinen Hosenbeinen.")],
        "{n} hat ein altes Brett hingelegt. Es ist noch am selben Tag versunken."),
    // 74
    ("{a} schnarcht das halbe Lager wach", "{a} schnarcht so laut, dass bei uns die Zeltstange wackelt! Kann das Zelt nicht ein Stück weiter weg?", "Ich merk davon doch gar nichts! Und ganz allein da draußen im Dunkeln fürchte ich mich.",
        &[("Zieh ein Stück weiter", "Das Zelt von {a} steht jetzt am Waldrand. Dort hat nachts etwas zurückgeschnarcht."), ("Alle schnarchen mal", "{a} bleibt, wo das Zelt steht. {n} hat sich Moos in die Ohren gestopft."), ("Schlaf auf der Seite", "{n} hat {a} einen Tannenzapfen hinten ins Hemd genäht. Seitdem ist Ruhe, und beide lachen darüber.")],
        "{n} hat {a} heut Nacht dreimal geweckt. Jetzt sind beide müde."),
    // 75
    ("Ein Flößer will unseren Fisch kaufen", "Unten hat ein Flößer angelegt und will uns Fisch abkaufen. Darf ich ihm welchen geben? Er zahlt sechs Taler!", "Und was essen wir dann heute Abend? Taler kann man doch nicht in die Pfanne legen.",
        &[("Verkauf ihm Fisch", "Der Flößer hat sechs Taler gezahlt. Zum Abendessen gab es dafür recht dünne Suppe."), ("Den essen wir selbst", "Der Flößer ist weitergefahren, und bei uns hat es bis in die Nacht nach gebratenem Fisch geduftet.")],
        "Der Flößer konnte nicht länger warten und hat vom Wasser aus gewunken."),
    // 76
    ("Welcher Hang wird zuerst gefällt?", "Drüben am Hang stehen die dicksten Bäume. Darf ich dort anfangen?", "Dort halten die Bäume doch den Wind von unserem Haus ab! Könnt ihr nicht weiter hinten anfangen?",
        &[("Fang drüben an", "Am Hang liegen jetzt dicke Stämme. Bei {a} pfeift dafür der Wind durch die Ritzen."), ("Weiter hinten fällen", "{n} fällt jetzt weiter hinten und muss jeden Stamm weiter tragen. {a} hat Brot hinausgebracht.")],
        "{n} hat einfach irgendwo angefangen, und {a} schaut jeden Tag nach, wie nah das schon ist."),
    // 77
    ("Wer bekommt das nächste Haus?", "Wir schlafen schon am längsten im Zelt. Bekommen wir das nächste Haus, das fertig wird?", "Aber wir haben ein kleines Kind, und der Boden ist nachts so kalt! Kann das nicht vorgehen?",
        &[("{n} ist an der Reihe", "Das nächste Haus ist für {n}. {a} packt das Kind jetzt jede Nacht in drei Decken."), ("Das Kind geht vor", "Das nächste Haus ist für {a} und das Kind. {n} lächelt tapfer und dreht sich weg."), ("Zieht das Los", "Ihr habt Hölzchen ziehen lassen und danach beiden einen ausgegeben. So war keiner böse.")],
        "Beide Familien haben ihre Bündel schon vor die Baustelle gestellt."),
    // 78
    ("Bei {n} riecht es nach Mist", "Der Misthaufen von {a} liegt genau unter unserem Fenster. Kann der nicht woanders hin?", "Wohin denn? Hinters Haus komm ich mit der Karre gar nicht durch.",
        &[("Der Mist muss weg", "{a} hat den ganzen Haufen umgeschaufelt. Bei {n} steht das Fenster jetzt wieder offen."), ("Der Mist bleibt", "Der Haufen bleibt liegen. {n} schläft jetzt mit einem Tuch vor der Nase."), ("Bretterwand davorstellen", "Vor dem Mist steht jetzt eine Bretterwand, und {n} lässt daran schon Bohnen hochranken.")],
        "{n} hat das Fenster zugenagelt und grüßt {a} nur noch mit zugehaltener Nase."),
    // 79
    ("{n} und {a} streiten um ein Suppenrezept", "{a} kocht meine Kohlsuppe nach und erzählt allen, das Rezept käme aus der eigenen Familie! Könnt Ihr das richtigstellen?", "Kohlsuppe kocht doch jeder! Meine Oma hat die schon genau so gemacht.",
        &[("Kocht um die Wette", "Beide Töpfe waren in kürzester Zeit leer. Gewonnen haben alle, die mitessen durften."), ("Das Rezept gehört {n}", "{n} strahlt und kocht gleich noch einen Topf. {a} würzt jetzt mit viel mehr Pfeffer."), ("Die Oma von {a} war’s", "{a} hat auf die Oma angestoßen. {n} verrät jetzt keinem mehr, was in den Topf kommt.")],
        "Jetzt kochen beide jeden Mittag dieselbe Suppe, und jeder soll sagen, welche besser schmeckt."),
    // 80
    ("{n} braucht die Wiese für die Wäsche", "Dürfen wir unsere Wäsche auf der Wiese trocknen? Die Kinder von {a} rennen uns ständig über die Laken.", "Wo sollen die Kinder denn sonst spielen? Im Wald ist es mir zu gefährlich.",
        &[("Die Wiese ist für die Wäsche", "Auf der Wiese liegen jetzt weiße Laken. Die Kinder von {a} schauen vom Zaun aus zu."), ("Die Kinder dürfen spielen", "Die Kinder toben weiter über die Wiese. {n} hängt die Laken jetzt in die Bäume."), ("Vormittags Wäsche, dann Spiel", "Bis mittags trocknet die Wäsche, danach wird gespielt. Nur wer spät aufsteht, hat Pech gehabt.")],
        "Auf den Laken von {n} sind jetzt lauter kleine Fußabdrücke."),
    // 81
    ("Bei {a} weint jede Nacht ein Kind", "Das Kind von {a} weint jede Nacht, und wir liegen alle wach. Könnte die Familie nicht ein Stück weiter weg schlafen?", "Es bekommt doch gerade Zähne! Ich hab selber seit einer Woche kein Auge zugemacht.",
        &[("Schlaft weiter hinten", "{a} schläft mit dem Kind jetzt ganz hinten am Rand. {n} schläft gut und hat ein schlechtes Gewissen."), ("Kinder weinen eben", "Das Kind weint weiter, bis der Zahn da ist. {n} gähnt den ganzen Tag."), ("Tragt es abwechselnd herum", "Jede Nacht trägt jemand anderes das Kind herum. Beim Nachbarn schläft es immer sofort ein.")],
        "{n} hat sich Moos in die Ohren gestopft und morgens den Hahn nicht gehört."),
    // 82
    ("{a} hat die Säge von {n} zerbrochen", "Ich hab {a} meine Säge geliehen, und jetzt ist sie mitten durchgebrochen! Wer macht mir die wieder ganz?", "Die war doch schon ganz rostig, als ich sie bekommen hab! Das wäre jedem passiert.",
        &[("{a} muss sie ersetzen", "{a} spart jetzt für eine neue Säge. Ausgeliehen wird bei {n} vorerst nichts mehr."), ("Das war einfach Pech", "{n} hat die beiden Hälften aufgehoben und zeigt sie jedem, der danach fragt."), ("Kauf {n} eine neue", "{n} hat eine neue Säge und hat {a} gleich gezeigt, wie man sie richtig hält.")],
        "{n} will die Säge selbst flicken und leiht {a} nie wieder etwas."),
    // 83
    ("{n} hat einen Geldbeutel gefunden", "Am Weg lag ein Beutel mit fünf Talern! Darf ich den behalten, oder muss ich erst herumfragen?", "",
        &[("Frag erst herum", "Der Beutel gehörte einem Fuhrmann, der schon ganz verzweifelt war. {n} bekam einen Apfel zum Dank."), ("Behalt ihn", "{n} hat sich von dem Geld etwas gegönnt. Manche fragen sich, wem der Beutel wohl fehlt."), ("Die Taler kommen zu mir", "Die fünf Taler liegen jetzt in deiner Truhe. {n} hätte wohl besser nichts gesagt.")],
        "{n} hat den Beutel an einen Ast am Weg gehängt. Am nächsten Tag war er weg."),
    // 84
    ("Krähen fressen die Saat auf", "Die Krähen picken uns die ganze Saat weg! Dürfen die Kinder von {a} sie heute verscheuchen?", "Meine Kinder stehen mir nicht den ganzen Tag auf dem Acker herum! Die sollen auch mal spielen.",
        &[("Kinder aufs Feld", "Die Kinder haben so laut gebrüllt, dass keine einzige Krähe gelandet ist. Abends waren sie heiser."), ("Lass die Kinder spielen", "Die Kinder haben gespielt, und die Krähen sind satt geworden. {n} sät eine Reihe noch einmal."), ("Vogelscheuche aufstellen", "Auf dem Feld steht jetzt eine Vogelscheuche, und die Kinder haben ihr einen Hut gebastelt.")],
        "{n} hat den ganzen Tag selbst mit den Armen gerudert."),
    // 85
    ("{a} erzählt abends Gruselgeschichten", "{a} erzählt am Feuer so gruselige Geschichten, dass unser Kind nicht mehr allein einschlafen will. Kann das nicht mal lustiger sein?", "Aber die Kinder betteln doch jeden Abend darum! Bei den lustigen schlafen sie mir ein.",
        &[("Nur noch lustige", "Heute gab es eine Geschichte über einen Esel mit Hut. Die Großen sind früh ins Bett gegangen."), ("Weiter gruseln", "Alle rücken abends wieder dicht zusammen. Bei {n} schläft das Kind jetzt mit im großen Bett."), ("Erst die Kleinen ins Bett", "Gegruselt wird jetzt erst spät. Die Kleinen lauschen heimlich hinter der Zeltwand.")],
        "{n} hält dem Kind jetzt bei jeder spannenden Stelle die Ohren zu."),
    // 86
    ("Das Huhn von {n} legt bei {a}", "Unser Huhn läuft jeden Morgen zu {a} und legt dort sein Ei. Gehören die Eier dann nicht trotzdem uns?", "Es frisst doch auch jeden Tag bei mir! Da darf ich das Ei wohl behalten.",
        &[("Die Eier gehören {n}", "{n} holt jeden Morgen das Ei ab. {a} streut dem Huhn seither keine Körner mehr hin."), ("Die Eier gehören {a}", "{a} brät sich jeden Morgen ein Ei. {n} redet jetzt sehr ernst mit dem Huhn."), ("Teilt euch die Eier", "Einmal bekommt {n} das Ei und einmal {a}. Sonntags essen sie es zusammen.")],
        "Jetzt stehen beide jeden Morgen vor dem Huhn und warten, wer schneller ist."),
    // 87
    ("Vom Dach von {a} läuft Wasser zu {n}", "Wenn es regnet, läuft das ganze Wasser vom Dach von {a} bei uns in die Stube. Könnt Ihr da etwas machen?", "Ich kann dem Regen doch nicht sagen, wo er hinlaufen soll! Grabt halt einen Graben.",
        &[("{a} muss das Dach ändern", "{a} hat zwei Tage lang auf dem Dach gesessen. Bei {n} bleibt die Stube jetzt trocken."), ("{n} soll einen Graben ziehen", "{n} hat einen Graben gezogen und ist dabei selbst zweimal hineingetreten."), ("Eine Rinne aus Brettern", "Das Wasser läuft jetzt durch eine Rinne in eine Tonne, und beide holen sich dort ihr Gießwasser.")],
        "{n} hat vor der Tür einen kleinen Damm aus Lehm gebaut."),
    // 88
    ("Mittags ist es zu heiß zum Arbeiten", "Mittags ist es so heiß, dass mir die Axt aus den Händen rutscht. Dürfen wir uns da ein bisschen in den Schatten setzen?", "Dann stehen wir am Abend noch da, wenn alle anderen schon essen! Lasst uns lieber durcharbeiten.",
        &[("Macht mittags Pause", "Mittags liegt jetzt das halbe Dorf unterm Baum. Es liegt dafür etwas weniger Holz im Lager."), ("Arbeitet durch", "Alle haben durchgearbeitet. {n} hat den Kopf danach in den Brunneneimer gesteckt."), ("Fangt früher an", "Morgens geht es jetzt früher los, und mittags ist Ruhe. {a} findet das viel zu früh.")],
        "{n} ist einfach im Schatten sitzen geblieben, und {a} hat laut geseufzt."),
    // 89
    ("{n} möchte lieber Kräuter sammeln", "Ich kenn mich gut mit Kräutern aus. Darf ich öfter in den Wald gehen und welche für die Kranken sammeln?", "Und wer trägt dann den zweiten Korb Holz? Den schlepp ich doch sonst ganz allein.",
        &[("Geh Kräuter sammeln", "Bei {n} hängen jetzt überall Kräuter zum Trocknen. {a} schleppt die Körbe allein und stöhnt."), ("Erst das Brennholz", "{n} trägt weiter Holz und steckt sich unterwegs ein paar Blätter in die Tasche."), ("Immer nur frühmorgens", "{n} geht jetzt vor der Arbeit in den Wald und bringt {a} jedes Mal einen Tee mit.")],
        "{n} sammelt jetzt heimlich Kräuter und hat davon ganz grüne Finger."),
    // 90
    ("Auf dem Haus von {n} soll ein Fluch liegen", "{a} erzählt überall, auf unserem Haus liegt ein Fluch. Jetzt besucht uns keiner mehr! Könnt Ihr uns helfen?", "Bei denen ist dreimal der Topf zersprungen! Das kann doch kein Zufall sein.",
        &[("{a} soll damit aufhören", "{a} sagt nichts mehr über das Haus, geht aber immer noch einen Bogen darum."), ("Das Haus ausräuchern lassen", "Das ganze Haus riecht nach Kräutern. {a} hat geprüft, ob der Fluch weg ist, und ist zum Essen geblieben."), ("Iss dort zu Abend", "Du hast bei {n} gegessen, und kein Topf ist zersprungen. Danach wollten auf einmal alle zu Besuch kommen.")],
        "{n} hat ein Hufeisen über die Tür genagelt. Das ist {a} auf den Fuß gefallen."),
    // 91
    ("{a} war mit dem Boot von {n} unterwegs", "{a} ist heute früh einfach mit meinem Boot losgefahren, und ich stand mit den Netzen am Ufer! Darf man das?", "Ich wollte doch nur schnell ans andere Ufer! Ich hab’s auch wieder ordentlich festgebunden.",
        &[("{a} hilft beim Fischen", "{a} hat einen ganzen Tag Netze eingeholt und riecht jetzt nach Fisch. {n} ist zufrieden."), ("Das Boot ist für alle da", "Jetzt fahren alle mit dem Boot. {n} muss morgens oft suchen, an welchem Ufer es liegt."), ("Beim nächsten Mal fragen", "{a} hat versprochen, das nächste Mal zu fragen. {n} hat trotzdem die Ruder mit heimgenommen.")],
        "{n} hat das Boot jetzt mit drei Knoten festgebunden und bekommt sie selbst kaum auf."),
    // 92
    ("Ein Kesselflicker wartet am Weg", "Unten sitzt ein Kesselflicker und will alle unsere Töpfe flicken. Er möchte zwei Taler und eine warme Suppe dafür. Darf er?", "",
        &[("Lass ihn alle flicken", "Alle Töpfe sind wieder dicht. Der Kesselflicker hat beim Abschied auf jedem einmal getrommelt."), ("Wir flicken selbst", "Der Kesselflicker ist weitergezogen. {n} stopft das Loch im Topf jetzt mit Teig zu."), ("Eine Suppe für einen Topf", "Er hat den größten Topf geflickt und zwei Teller gegessen. {n} fand das ganz gerecht.")],
        "Der Kesselflicker hat bis zum Abend gewartet und ist dann weitergezogen."),
    // 93
    ("Ein Flößer tauscht Steine gegen Bretter", "Unten liegt ein Floß voller Steine! Der Flößer will Bretter dafür. Sollen wir mit ihm tauschen?", "",
        &[("Tausch ehrlich", "Fünf Steine liegen am Ufer, und der Flößer hat mit den Brettern gleich sein Floß geflickt."), ("Handle ihn herunter", "Du hast vier Steine für zwei Bretter bekommen. {n} war das Feilschen ziemlich peinlich."), ("Wir behalten die Bretter", "Der Flößer ist mit seinen Steinen weitergefahren. {n} hat ihm noch lange nachgesehen.")],
        "Der Flößer hat keine Antwort bekommen und wieder abgelegt."),
    // 94
    ("{n} möchte mit allen in die Pilze", "Nach dem Regen steht der Wald voller Pilze! Dürfen wir heute alle suchen gehen, statt zu arbeiten?", "Und wer baut dann heute weiter? Wir kommen doch jetzt schon kaum voran.",
        &[("Geht in die Pilze", "Alle kamen mit vollen Körben zurück. Gearbeitet hat heute keiner, und {a} hat das auch laut gesagt."), ("Heute wird gearbeitet", "Die Pilze bleiben stehen. {n} schaut bei der Arbeit immer wieder zum Waldrand."), ("Schick nur die Kinder", "Die Kinder haben einen Korb voll gebracht, und {a} hat sie alle zusammen geputzt.")],
        "{n} ist allein losgezogen und mit einem einzigen Pilz zurückgekommen."),
    // 95
    ("{n} hat nachts Wölfe gehört", "Heut Nacht haben ganz nah die Wölfe geheult! Können wir am Waldrand ein Feuer brennen lassen?", "Das schöne Brennholz! Das fehlt uns doch nachher, wenn es richtig kalt wird.",
        &[("Zündet ein Feuer an", "Am Waldrand brennt nachts ein Feuer, und die Wölfe heulen jetzt weiter weg."), ("Spart das Holz", "Das Holz bleibt im Lager. {n} schläft jetzt mit der Axt neben dem Bett."), ("Haltet zu zweit Wache", "{n} und {a} haben zusammen Wache gehalten. Gesehen haben sie nur einen sehr müden Fuchs.")],
        "{n} hat die ganze Nacht mit zwei Topfdeckeln geklappert."),
    // 96
    ("Wer darf beim Essen neben dir sitzen?", "Darf ich heute beim Essen neben Euch sitzen? Letztes Mal saß da schon wieder {a}.", "Ich sitz doch so gern dort! Da bekommt man die besten Geschichten mit.",
        &[("Heute sitzt {n} hier", "{n} hat den ganzen Abend von früher erzählt. {a} hat am anderen Ende nur in der Suppe gerührt."), ("{a} bleibt sitzen", "{a} hat wieder den besten Platz bekommen. {n} hat sich mit dem Teller nach draußen gesetzt."), ("Jeden Abend jemand anderes", "Jeden Abend sitzt jetzt jemand anderes neben dir. Alle überlegen schon, was sie dir erzählen.")],
        "Beide haben sich auf denselben Stuhl gesetzt, und er hat sogar gehalten."),
    // 97
    ("Darf die Katze von {n} ins Lager?", "Unsere Katze würde so gern im Lager schlafen, und Mäuse fängt sie auch. Darf sie rein?", "Die klaut mir doch jedes Mal den Fisch! Gestern hat sie einen halben weggeschleppt.",
        &[("Lass die Katze rein", "Die Mäuse sind weg, und im Lager bleibt mehr übrig. {a} isst jetzt nur noch mit einer Hand über dem Teller."), ("Die Katze bleibt draußen", "Die Katze sitzt vor der Lagertür und miaut. {n} setzt sich abends manchmal dazu."), ("Ein Brett für den Fisch", "Der Fisch liegt jetzt oben auf einem Brett. Die Katze fängt Mäuse und schaut ab und zu hinauf.")],
        "Die Katze ist nachts durchs Fenster gestiegen und hat gar nicht erst gefragt."),
];
