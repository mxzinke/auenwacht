# Heute im Spiel

Du legst fest, wo gebaut wird, schlichtest Streit und entscheidest über Steuern, Handel und Krieg. Die Leute suchen sich Arbeit, tragen die Waren und versorgen ihre Familien. Die [Bedienung](BEDIENUNG.md) zeigt dir, wo du die passenden Knöpfe findest.

## Vom Lager zum Dorf

Zwei Familien mit insgesamt acht Menschen kommen ins Tal. Du wählst zwei Kisten für die Reise. Zur Grundladung gehören sechs Bretter. Das reicht zusammen mit vier Stämmen für ein Wohnhaus. Nimmst du die Kiste mit acht weiteren Brettern mit, reicht der Vorrat auch für ein zweites Haus.

Am Karren entzündest du das Feuer. Wollen beide Familien ins erste Haus ziehen, entscheidest du, wer den Schlüssel bekommt. Wer noch im Zelt schläft, braucht bald ein Dach. Für den nächsten Bau lohnt sich eine Säge in der Nähe des Waldes.

Welche Gebäude du planen kannst, hängt davon ab, wie viele Menschen schon gleichzeitig im Dorf gelebt haben. Ein Wegzug nimmt dir das Baurecht nicht wieder. Ab 16 Einwohnern kannst du Burg und Wachturm bauen, ab 20 Mühle und Backstube. Alle Stufen stehen in [freischalten.rs](../spiel/regeln/src/freischalten.rs).

## Waren und Wege

Ein Stamm auf der Schulter zählt zum Vorrat, fehlt aber noch an der Säge. Lange Wege binden die Leute, die du auf dem Feld oder beim Bauen brauchst. Wo viele Leute gehen, entstehen Pfade. Du kannst Wege ausbauen, Brücken setzen und größere Lasten mit Karren befördern.

| Wo du anfängst | Wie es weitergeht |
|---|---|
| Wald | Die Säge macht Bretter aus Stämmen. Für den Winter brauchst du auch Brennholz. Der Förster pflanzt neue Bäume. |
| Acker | Die Mühle mahlt Korn zu Mehl. Eine Backstube kann an einer Mühle oder einem Handwerkerhaus stehen. Aus einem Sack Mehl entstehen zwei Körbe Brot. |
| Brauhaus | Korn und Brennholz ergeben zwei Fass Bier. Mit Hopfen wird ein drittes Fass daraus. |
| Weinberg | Die Reben brauchen einen sonnigen Hang. Im Frühjahr werden sie geschnitten, im Oktober gelesen. Eine Kelter in der Nähe verarbeitet die Trauben. Ein Fass Wein kannst du einem Nachbarn schenken. |
| Ufer | Die Fischer bringen frischen Fisch. Die Salzerei legt ihn mit Salz ein. So hält er sich länger. |
| Berg | Der Stollen liefert Eisen oder Kohle. Die Schmiede verarbeitet Eisen zu Werkzeug oder Waffen. Kohle heizt die Häuser. |
| Weide | Bei der Schur fällt Wolle an, die du verkaufen kannst. |

## Markt, Steuer und Truhe

An Tagen ohne fahrende Händler gibt es nur dann einen Marktstand, wenn eine Familie die Ware braucht. Werkzeug allein reicht dafür nicht aus. Fahrende Händler kaufen Überschüsse und bringen fehlende Waren. Du kannst einzelne Waren für den Verkauf sperren.

Die Familien haben eigene Beutel. Der Eintreiber geht von Haus zu Haus. Wer dir etwas nachträgt, versteckt womöglich einen Teil seines Geldes. Du bestimmst den Steuersatz und wie viel Geld beim Einkauf in der Truhe bleiben soll. Aus der Truhe bezahlst du auch Sold und Unterhalt.

Für große Vorhaben wie den Glockenturm bezahlst du einen Meister. Das Baumaterial bringen deine Leute. Die Stadtkirche entsteht in Abschnitten. Du entscheidest über ihren Ausbau und bezahlst jeden Teil einzeln.

## Winter und Zusammenleben

Das Dorf wird im April gegründet. Von jedem Monat spielst du zwei Tage. Das Wirtschaftsjahr beginnt im März, damit der Winter zusammenbleibt. Ein Keller bremst den Verderb. Geht das Brennholz aus, können die Familien selbst Stämme klein hacken. Wer lange hungert oder friert, kann krank werden und sterben.

Wohnung, Essen, Wärme, Steuern und deine Urteile beeinflussen die Stimmung. Zufriedene Leute melden sich eher freiwillig zum Dienst. Wer lange unzufrieden ist, kann wegziehen.

Anfangs ist Platz für zwei Erlasse. Mit jedem Ausbau der Burg kommt ein Platz hinzu. Mit kleinen Rationen streckst du die Vorräte. Eine Sperrstunde macht die Gassen ruhiger, kostet die Taverne aber Einnahmen. Du kannst auch Freibier am Feiertag, Waffenübungen, ein offenes Tor oder Steuerfreiheit für Neubürger anordnen.

Bei einem Streit kannst du beiden Seiten zuhören. Bei einem Diebstahl kannst du Spuren verfolgen und Zeugen hören. Eine Geldstrafe zahlt die betroffene Familie aus ihrem Beutel. Ein falscher Verdacht kann dir noch lange nachgetragen werden. In der Chronik kannst du wichtige Entscheidungen nachlesen.

## Nachbarn und Land

Jedes Nachbarhaus hat ein eigenes Gedächtnis. Handel und Hilfe können Vertrauen schaffen, ein Überfall kann es kosten. Bei friedlicher Gründung beginnen die Nachbarn keine Fehde gegen dich. Räuber und Winter bleiben.

Du kannst Land kaufen, freie Weiler schützen oder einem Nachbarn regelmäßig eine Ware liefern, die ihm fehlt. So kann er sich dir anschließen. Eine Hochzeit verbindet zwei Häuser. Als Mitgift kommen Geld, Spießleute oder Land infrage. Verwandte erwarten im Ernstfall Beistand.

Wer mit Spieß oder Bogen auszieht, fehlt zu Hause. Reichen die Freiwilligen nicht, kannst du Handgeld zahlen oder Leute zwingen. Die Haltung bestimmt, wie weit eine Rotte ihrem Gegner folgt. Ein dichter Block hält einem Sturm besser stand, ist aber für Schützen leichter zu treffen.

Mauern und Tore schützen dein Dorf. Angreifer können Leitern und Rammen mitbringen. Bei einem eigenen Überfall müssen deine Leute die Beute heimtragen. Um ein fremdes Dorf einzunehmen, müssen sie dort den Platz halten. Ohne ausreichende Besatzung droht ein Aufstand.

## Freie Ziele

Du kannst [drei Ziele](../spiel/regeln/src/herrschaft/ziele.rs) verfolgen. Nach jedem davon geht das Spiel weiter.

* Für „Landesherr“ brauchst du 60 Prozent der Gebiete.
* Für „Erbe“ zählen zwei Ehen und eine Erbschaft.
* Für die „Freie Stadt“ brauchst du den Stadtrang, mindestens 150 Einwohner und die Achtung aller Nachbarhäuser. Du darfst weder Schulden haben noch Tribut zahlen.
