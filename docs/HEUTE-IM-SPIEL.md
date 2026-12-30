# Heute im Spiel

So läuft Auenwacht im Augenblick. Wo es hinsoll und welche Regeln dafür gelten, steht in der [Spiellogik](SPIELLOGIK.md).

Du bestimmst, wo das Dorf wachsen soll, wer im Streit recht bekommt und wie viel die Familien abgeben. Du entscheidest über Krieg und Frieden. Die Leute suchen sich Arbeit, tragen die Waren und versorgen ihre Haushalte selbst. Du kannst im eigenen Tal bleiben oder über die Berge hinaus regieren.

## Vom Lager zur Stadt

Am Karren entzündest du das Feuer. Die Balken für das erste Wohnhaus liegen bereit. Wollen beide Familien dort einziehen, entscheidest du, wer den Schlüssel bekommt. Wer auf das nächste Haus vertröstet wird, hat dort Vorrang. Sind schon beide Häuser frei, können beide Familien einziehen.

Der erste Krämer kauft etwas aus dem Vorrat. Ein Reiter bringt den Gruß des nächsten Nachbarn. Deine Antwort prägt das Ansehen bei dessen Haus und steht in der Chronik. Von da an ist sein Sitz auf der Karte eingezeichnet. Mit Platz, Essen und zufriedenen Familien lockst du neue Leute an.

Einmal erworbene Baurechte bleiben dem Dorf auch nach einem Wegzug oder Todesfall. Der Rang des Orts ist eine Auszeichnung. Die einzelnen Stufen stehen in [freischalten.rs](../spiel/regeln/src/freischalten.rs). Ein freigeschaltetes Gebäude braucht weiterhin Platz und Material. Für eine Werkstatt muss es ein passendes Haupthaus geben. Auch den Platz für die Burg suchst du dir selbst aus. Ein Tal hat nur eine.

Ein Haus schafft mehr als Wohnraum. Wer dort einzieht, hat einen eigenen Herd, braucht Brennstoff und erwartet mit der Zeit mehr vom Dorf. Wer alle Leute zum Bauen schickt, hat weniger Hände für Feldarbeit und Vorräte.

## Land und Boden

Die Saat bestimmt Flusslauf, Höhen, Wälder, Siedlungen und Straßen. Das große Land misst 1024 Meter je Seite. Zwischen Auwald, Heide und felsigen Höhen liegen freie Weiler, fremde Burgen und Räuberlager. Eine Furt kann für ein Heer so wichtig sein wie ein Erzvorkommen für die Schmiede. Die alten Landstraßen verbinden die Orte über Pässe, Furten und Brücken.

Guter Boden bringt mehr Korn. Der Ertrag hängt auch davon ab, ob rechtzeitig gesät und geerntet wird. Im Wald entscheidet der Bestand darüber, wie weit der Holzfäller gehen muss. Ein Förster zieht neue Bäume heran.

Die Karte zeigt, wo Eisen oder Kohle liegen könnten. Eine Vermutung kann täuschen. Du kannst einen Schürfer hinschicken oder den ersten Korb aus dem Stollen abwarten. Dann weißt du, was die Ader enthält. Mit jeder Ladung schrumpft ihr Vorrat. Der Steinbruch liefert dagegen Stein aus dem Fels.

## Waren und Wege

Zu jeder Ware gehört ein Ort. Ein Stamm auf der Schulter eines Trägers zählt zum Vorrat, liegt aber noch nicht an der Säge. Was für einen Auftrag reserviert ist, steht für einen anderen nicht mehr frei. Nach einem Abriss zählen auch die Waren, die noch am Bauplatz auf Abholung warten.

| Wo die Arbeit beginnt | Was daraus wird | Wofür es gebraucht wird |
|---|---|---|
| Wald | Die Säge macht Bretter aus Stämmen. Holz lässt sich auch zu Brennholz schlagen. | Baustellen brauchen Stämme und Bretter. Öfen brauchen Brennstoff. |
| Acker | Die Mühle mahlt Korn zu Mehl. Die Backstube backt daraus Brot. | Das Dorf braucht Brot. Das Brauhaus verbraucht für Bier ebenfalls Korn und dazu Brennholz. |
| Hopfengarten | Bauern oder Brauer pflegen die Ranken und pflücken im September. Guter Boden und Pflege bringen mehr, was im Oktober noch hängt, verdirbt. | Ein Sud ergibt zwei Fass Bier, mit Hopfen drei. Das Dorf behält so viel, wie das Brauhaus bis zur nächsten Ernte braucht. Den Rest kaufen Salzfuhrmann und Kornhändler. |
| Weinberg | Er wächst nur am Hang mit Sonne. Süden trägt am meisten, Osten und Westen wenig, am Nordhang wächst nichts. Der erste Herbst bringt keine Trauben, der zweite wenig. Geschnitten wird im Frühjahr, gelesen im Oktober. | Die Kelter in der Nähe presst den Most, der bis zum März reift. Der Wein ist für das Weinfest, für Händler oder als Geschenk für einen Nachbarn. |
| Ufer | Die Fischer bringen frischen Fisch. Die Salzerei legt ihn mit Salz ein. | Frischer Fisch verdirbt rasch. Salzfisch hält sich für den Winter. |
| Berg | Der Stollen liefert Eisen oder Kohle. Die Schmiede verarbeitet Eisen mit Brennholz zu Werkzeug oder Waffen. | Kohle heizt die Häuser. Werkzeug hilft bei der Arbeit. Waffen braucht das Aufgebot. |
| Weide | Die Schafe geben bei der Schur Wolle. | Die Wolle lässt sich verkaufen. |

Wo viele Leute gehen, entstehen Pfade. Ausgebaute Wege und Brücken verkürzen die Zeit zwischen Lager, Werkstatt und Baustelle. Karren übernehmen größere Fuhren. Ein langer Weg bindet die Leute auch dann, wenn am Ziel alles bereitsteht.

## Markt, Steuer und Truhe

Die Familien haben eigene Beutel. Der Eintreiber geht von Haus zu Haus. Auch das Geld vom Markt muss zur Burg gelangen. Auf dem Weg können Räuber die Einnahmen erbeuten.

Du setzt die Steuer und bestimmst, wie viel Geld beim Einkauf in der Truhe bleiben soll. Händler kaufen Überschüsse und bringen fehlende Waren. Sperrst du eine Ware für den Verkauf, gilt das auch für Lieferungen, die schon zum Wagen unterwegs sind. Nach der Freigabe können die Leute den Überschuss wieder verkaufen.

Hohe Steuern bringen nur so lange mehr ein, wie die Familien mitziehen. Wer dir etwas nachträgt, versteckt einen Teil seines Geldes. Ein Steuererlass kann die Stimmung bessern, kostet aber gerade dann Einnahmen, wenn du sie vielleicht für den Winter brauchst.

Am eigenen Markt fließen dein Anteil am Handel und das Standgeld in die Truhe. Die Preise der fahrenden Händler hängen unter anderem von der Jahreszeit, dem Weg und Kriegen zwischen den Nachbarn ab. Wer immer dieselbe Ware verkauft, sättigt den Markt. Nach einer Verkaufspause kann sich der Preis erholen. Eine befestigte Hauptstraße verbilligt manche Einfuhr.

### Große Vorhaben

Für Brunnenhaus, Glockenturm, Gästehaus und Marktkreuz bezahlst du einen Meister. Das Baumaterial bringen deine Leute. Die Stadtkirche entsteht in Abschnitten. Du bezahlst jeden Teil einzeln und entscheidest zum Beispiel, ob der Turm höher werden soll oder zuerst das Dach an die Reihe kommt. Die Wahl bleibt am fertigen Bau sichtbar.

## Jahreslauf und Not

Von jedem Monat spielst du zwei Tage. Das Wirtschaftsjahr beginnt im März, damit der Winter zusammenbleibt. Feste haben ihren Platz im Kalender. Bei der Schur im Mai und Juni fällt Wolle an. Vor dem Frost müssen Vorräte in die Häuser und genug Holz an die Öfen. Geht das Brennholz aus, holt sich jede Familie einen Stamm und hackt ihn am eigenen Haus. Das lindert die Kälte, ersetzt aber keinen Vorrat, und ohne Stämme im Lager hilft es nichts.

Die Winterrechnung zählt Mehl als künftiges Brot, wenn die Backstube besetzt ist. Für Korn muss auch jemand in der Mühle arbeiten. Ein Keller bremst den Verderb. Friert der Brunnen zu oder bricht ein Dach unter dem Schnee ein, müssen die Leute auch im Winter hinaus.

Ab dem Marktflecken wachsen Kinder heran und alte Leute können eines natürlichen Todes sterben. Vor der Geburt eines Kindes stellen die Eltern eine Wiege auf. Am ersten Morgen des neuen Jahres bekommen die Herangewachsenen neue Kleider.

Hunger und Kälte können töten. Nach zwei Tagen kann jemand krank werden, nach dreieinhalb können Kranke sterben, Alte und Kinder zuerst. Es stirbt niemand, solange im Dorf noch Holz und Essen zu holen sind. Auch im Kampf sterben Menschen. Ihre Arbeit fehlt und ihre Familie trauert. Der Besuch einer Kapelle hilft den Hinterbliebenen. Ein Dorf kann aussterben.

## Beliebtheit, Gesundheit und Ansehen

Beliebtheit und Gesundheit ergeben sich aus der Lage der einzelnen Familien. Ansehen zählt bei jedem Nachbarhaus getrennt.

* **Beliebtheit** hängt unter anderem von Wohnung, Essen, Wärme, Steuer und Urteilen ab. Zufriedene Leute arbeiten bereitwilliger und melden sich eher zum Aufgebot. Wer lange unzufrieden ist, kann wegziehen.
* **Gesundheit** leidet unter Hunger, Kälte, Enge und schlechter Wasserversorgung. Leere Regale, Husten und kalte Herde sollen die Gefahr zeigen, solange noch Zeit zum Handeln bleibt.
* **Ansehen** entsteht aus dem, woran sich ein Nachbar erinnert. Handel und Hilfe können Vertrauen schaffen. Ein gebrochenes Versprechen oder ein Überfall kann es kosten.

Mit wachsendem Dorf fallen kleine Mängel stärker ins Gewicht. Die Leute sollen wegen eintöniger Kost keine eigene Frage stellen müssen. Du merkst die Folgen an ihrer Stimmung.

### Erlasse und Führung

Ein Erlass gilt für das Dorf. Der Ausbau der Burg schafft Platz für weitere Erlasse. Änderst du sie häufig hintereinander, setzen die Leute neue Anweisungen später um.

| Erlass | Nutzen und Preis |
|---|---|
| Sperrstunde | Die Gassen werden ruhiger. Der Taverne entgehen Einnahmen. |
| Kleine Rationen | Die Vorräte reichen länger. Die Leute bekommen weniger zu essen. |
| Freibier am Feiertag | Die Stimmung steigt. Das Bier kommt aus deinem Vorrat. |
| Waffenübung | Die Leute halten im Kampf länger durch. Die Übung kostet Arbeitszeit. |
| Offenes Tor | Mehr Leute kommen ins Dorf. Auch Diebe haben es leichter. |
| Steuerfreie Neubürger | Der Zuzug fällt leichter. Alteingesessene nehmen dir die Ausnahme übel. |

Harte Urteile und ein Pranger machen die Führung strenger. Milde, ein Garten mit Bänken und ein Festplatz machen sie gütiger. Strenge treibt die Arbeit an und schreckt Diebe ab. Güte hilft der Beliebtheit und dem Mut der Freiwilligen.

## Streit und Vergehen

Die Leute sollen dich nur fragen, wenn ein Preis, ein Unrecht oder eine Gefahr dahintersteht. Der Abstand zwischen Fragen richtet sich nach der Zeit vor dem Bildschirm. Das Dorf läuft weiter. Wer zu lange auf eine Antwort wartet, entscheidet schließlich selbst.

Ein Urteil hat eine sichtbare Folge. Die Streitenden freuen oder ärgern sich und gehen an die Arbeit. Beim Streit um den Gartenzaun steht der Zaun nach dem Ausmessen in der Mitte. Wer die Eiche schont, sieht sie im Wald stehen. Eine Geldstrafe kommt aus dem Beutel der betroffenen Familie. Später kann sich die Familie beim Steuerbesuch oder beim Aufgebot noch an den Spruch erinnern. Die Chronik hält wichtige Entscheidungen und Folgen fest.

Bei Hunger verschwindet Essen aus dem Lager. Am Markt kann jemand das Bier strecken. Auch ein Griff in die Kasse, heimlicher Handel, Schlägereien und Sabotage haben Ursachen im Dorf. Eine Wache in der Nähe kann helfen.

Du kannst Spuren nachgehen, Zeugen hören, jemanden auf die Lauer legen oder einen Verdacht aussprechen. Du kannst den Beschuldigten laufen lassen, Ersatz oder Buße fordern, ihn an den Pranger stellen, verbannen oder in Dienst nehmen. Ein falsches Urteil schadet deinem Ansehen im Dorf. Aus ungestraften Diebstählen kann eine Bande entstehen. Verbannte können bei den Räubern wieder auftauchen.

## Die anderen Herrschaften

Jedes Haus hat eine Familie, ein Wappen und eine Burg. Es führt täglich Buch über Leute, Vorräte, Geld und Waffen. Daraus ergeben sich die Häuser im Dorf und die Truppen, die es aufbringen kann. Was einem Haus fehlt, hat ein anderes im Überfluss.

Ziele, Wagemut und Gedächtnis beeinflussen, ob ein Herr handelt, droht oder angreift. Boten bringen Angebote und Antworten. Auch untereinander führen die Herren Krieg. Ein Heer auf der Straße, Rauch über den Dächern und Flüchtlinge am Tor kündigen an, dass ein Banner wechseln kann. Bei friedlicher Gründung greifen die Nachbarn dich nicht von sich aus an. Räuber und Winter bleiben.

### Wie Land und Einfluss wachsen

* **Kauf.** Freies Land wird mit jedem eigenen Gebiet teurer. Nach der Zahlung ziehen die Leute aus und stecken die Grenze mit Fähnchen ab. Ein Räuberlager verhindert den Kauf.
* **Freie Weiler.** Ein wohlhabendes und beliebtes Dorf, das Feste feiert, kann einen Weiler für sich gewinnen. Auch wiederholter Schutz vor Überfällen kann zum Anschluss führen.
* **Handel.** Wer einem Nachbarn regelmäßig seine Mangelware liefert, kann ihm den Anschluss anbieten. Bleiben die Lieferungen aus, verliert er nach und nach die Bindung. Ein freiwilliger Anschluss bringt Abgaben und braucht keine Besatzung.
* **Heirat.** Eine Hochzeit verbindet die Häuser. Je nach Ansehen kommen Taler, Spießleute oder Land als Mitgift infrage. Mit dem Ausbau der Burg sind mehr Hochzeiten möglich. Verwandte erwarten im Ernstfall Beistand. Ein Erbfall kann Land bringen.
* **Tribut und Eroberung.** Du kannst Zahlungen verlangen oder ein Dorf mit Gewalt einnehmen. Wer ohne Anspruch Land nimmt, verärgert auch die übrigen Herren. Mit wachsendem Besitz wächst der Neid. Die anderen können sich gegen dich verbünden.

### Rotten und Krieg

Für eine neue Rotte rufst du vier bis zehn Leute zusammen. Wer mit Spieß oder Bogen auszieht, fehlt daheim. Reichen die Freiwilligen nicht, kannst du Handgeld zahlen oder Leute zwingen. Zwang verärgert die Familien und schwächt den Mut der Rotte. Bei Alarm helfen die Leute für die Dauer der Gefahr.

Die Haltung entscheidet, wie weit eine Rotte ihrem Gegner folgt. Die Aufstellung bestimmt, wie sie einem Sturm oder Pfeilbeschuss standhält. Auf Mauern, Toren und Türmen ist nur begrenzt Platz. Wer den Mut verliert, flieht. Verwundete bleiben zu Hause, bis sie wieder mitgehen können.

Ein geschlossener Ring schützt die Häuser. Zuerst steht eine Palisade. Beim Ausbau zu Stein bleibt der alte Schutz stehen, während die Leute daran arbeiten. Ein Tor lässt die eigenen Leute durch und kann Angreifer aufhalten. Leitern und Rammen machen auch eine geschlossene Mauer angreifbar.

Ein Überfall bringt Beute. Du legst Ziel, Rotten, Zeit und gewünschte Beute fest. Die Leute marschieren selbst. In Sichtweite des Ziels und bei der Verfolgung können sie deinen Rat brauchen. Sie müssen die Beute heimtragen und können unterwegs etwas verlieren.

Für eine Eroberung müssen deine Leute den Platz im fremden Dorf halten. Nach dem Sieg kannst du den Herrn freilassen, Geld oder Land fordern, ihn zum Lehnsmann machen oder das Dorf übernehmen. Unter einem Vogt wirtschaftet es weiter und schickt Abgaben. Ohne ausreichende Besatzung droht ein Aufstand. Verlierst du selbst, kann dich der Frieden Geld oder ein Gebiet kosten.

### Freie Ziele

Als Landesherr beherrschst du den größten Teil des Landes. Für das Erbe zählen Heiraten und eine Erbschaft. Eine Freie Stadt braucht genug Einwohner, den Stadtrang und die Achtung der Nachbarn. Sie muss schuldenfrei sein und darf keinem anderen Herrn Tribut zahlen. Nach jedem erreichten Ziel geht das Spiel weiter.
