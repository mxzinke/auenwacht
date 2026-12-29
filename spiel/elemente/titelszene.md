# Titelszene

## Was es ist
Der Auftritt beim Start: Nacht über der Stadt, der Nachtwächter geht, Lampen brennen, die Sonne kommt, das Schild fällt in die Ketten, Tauben fliegen, das Menü klappt herunter, Wendelin schaut heraus. Dazu alles, was später zwischen zwei Dörfern liegt: das Studiozeichen und die Fenster der Nachtstadt, Karte und Buch mit der Karre, der Sturz durch die Wolken, der Abschied beim Beenden.
Umfasst: `titelbild.gdshader`, `titelrauch.gdshader`, `titelvoegel.gdshader`, `schild.gdshader`, `vorhang.gdshader`, `karre.gdshader`, `vogt.gdshader`

## Wo im Code
- Ablauf und Zeiten: `bild/src/auftritt.rs`. `Morgen::stelle` sagt, was zu welcher Sekunde geschieht (Licht, Nebel, Laterne, Tauben), `RUNDE` den Weg des Nachtwächters, `taube()` ihre Form, `Schild` das Pendeln, `stelle_bretter` das Menü, `Luft` das Wetter um Schild und Fenster. Die Töne dazu macht `klangwerk/auftritt.py`, Zeiten nur zusammen ändern.
- Der Nachtwächter hat 48 gleichmäßig verteilte Bilder für den Doppelschritt und 48 fürs Anhalten, Stehen und Weitergehen. Nach zwei Doppelschritten stellt er die Füße nebeneinander und atmet ruhig, bis die Stadt fertig ist. Ändert sich die Figur, nimmt `werkzeug/waechter.gd` den Gang samt Laterne neu auf. `werkzeug/waechterbild.py` misst an beiden Standfüßen die Länge des Doppelschritts und schreibt sie mit den Orten der Flamme nach `werkzeug/wachgang.json`. Die Befehle stehen im Kopf der Datei.
- Gemalte Stadt: sechs Aufnahmen derselben Titelstadt (`godot/titel.json`), gemacht von `werkzeug/titelbild` und `auftrittbilder.py`. `titel_karte` trägt je Punkt Nähe, Höhe, wann das Licht angeht, und in der Deckung, wohin die Fläche zeigt (ab 128) oder wie sehr sie sich als Baum wiegt (darunter).
- Wendelins Fenster samt Gans: `bild/src/fenster.rs`, `vogt.gdshader`.
- Vor dem ersten Bild: `bild/src/dunkel.rs`, `werkzeug/studio`, `werkzeug/kronen.rs`, `titelstudio.gdshader`.
- Karte, Buch, Wolken: `bild/src/vorhang.rs`, `bild/src/buch.rs`. Wann der Vorhang fällt und aufgeht: `titelstadt`, `im_dunkeln`, `vorhang_auf` in `bild/src/umzug.rs`.

## Weitere Art hinzufügen
- Ein Licht, eine Farbe, ein Nebel zu einer anderen Zeit: Punkte (Sekunde, Wert) in der passenden Zeile von `Morgen::stelle`.
- Ein Gruß von Wendelin: eine Zeile in `GRUESSE` in `fenster.rs`, Text und Mienen in `klang/vogt.json`.
- **Sieht die Titelstadt anders aus, `werkzeug/titelbild` rufen** (gut 3 min) und `godot/bilder/{titel*,auftritt}*` einchecken, sonst springt es beim Überblenden. Das gilt für jede Änderung an Häusern, Burg, Bäumen, Boden oder Licht.
- Zieht der Rauch im Dorf anders (`rauch.gdshader`), den Weg in `titelrauch.gdshader` nachziehen.

## Ansichten
```
nacht     | hand | titel; ohne; auftritt 2.4
lichter   | hand | titel; ohne; auftritt 4.8
sonne     | hand | titel; ohne; auftritt 8.6
tauben    | hand | titel; ohne; auftritt 11
gemalt    | hand | titel; ohne; auftritt 16
echt      | hand | titel; ohne
schnee    | hand | titel; ohne; auftritt 16 .6 0 .9 1
regen     | hand | titel; ohne; auftritt 16 .6 1
```
`auftritt SEK [WIND NASS SCHNEE NACHT]` hält diese Sekunde an, ohne Menü und Wendelin. »gemalt« und »echt« müssen sich bis auf Leute, Tiere und Rauch gleichen.
Alles in Bewegung zeigt nur ein Film: `werkzeug/auftrittfilm AUS.mp4 lang 20`, `… kurz 12`. Mit `--titel --spur DATEI` dahinter auch, was danach kommt (`knopf Weiterspielen`, `knopf Menü`, `knopf Zum Anfang`, `knopf Beenden`). `DATEN=ORDNER` mit `Auenwacht/dorf-0.json` gibt ein Dorf zum Weiterspielen, `GROESSE=2520x1080` ein anderes Fenster.

## Bewegung
- Beim Start steigt der Blick über den Wald. Weiher und Bach werden zum Zeichen von Unclutter. Der goldene Kreis sinkt in die Laterne. Nach der Nachtwache beginnt der Morgen, gut 12 Sekunden später fällt das Schild. Ein Klick überspringt. Wendelin schaut beim ersten und bei jedem vierten Start heraus, und wenn jemand lange im Menü bleibt.
- Das Auge zieht aus 5,5 m Nähe zurück, das Gemälde verschiebt sich dabei nach seiner Tiefe. `titelbild.gdshader` geht dafür je Bildpunkt den Blick entlang, bis er die Stadt trifft. Was hinter einer Dachkante hervorkommt, hat keine Aufnahme gesehen: Dort steht der Streifen daneben ein zweites Mal.
- Der Nachtwächter geht die Gasse hinauf, am Gartenzaun vorbei zum Anger. Seine Laterne bescheint Wände und Boden, keine Dächer von oben. Im Morgennebel erlischt sie.
- Bäume wiegen sich im selben Wind wie die echten, Leute und Tiere fehlen im Gemälde, bis die echte Stadt da ist. Sie blenden in 1,8 s ein.
- Rauch steigt erst auf, wenn die ersten Lichter brennen, ein Kamin nach dem anderen, und zieht mit dem Wind. Im kurzen Auftritt brennen die Feuer schon.
- Schild und Menü hängen an Ketten: Sie fallen, schwingen aus, rütteln im Sturm. Wer mit der Maus darüberfährt, stößt sie an.
- Auf der Karte rollt die Karre, ihr Rad dreht sich so weit, wie ihre Spur lang ist, bergauf lehnt sie sich zurück. Beim Laden springt vorher das Siegel vom Buch, und der Deckel klappt auf.
- Während des Ladens gehen in der Nachtstadt die Lichter an. Die Uhr für Dunst, Schritte und Rauch läuft beim Übergang zum Morgen weiter.

## Zusammenspiel
Die gemalte Stadt hat immer denselben trockenen Herbstmorgen, wie `titel.json`. Hinter dem Menü steht danach das echte Dorf, und dort gilt:

| | Antwort | Ansicht |
|---|---|---|
| Wetter | Im Regen ist das Schild dunkel, im Winter liegt Schnee auf Rahmen, Ringen und Buchstaben. Fällt man in ein verregnetes Tal, sind die Wolken grau | regen, schnee |
| Wind | Schild und Menü schwingen stärker (`auftritt 16 2.2 1`, dann `16.4`, `16.9`), der gemalte Rauch zieht wie der echte | Film |
| Jahreszeit | nur über den Schnee | schnee |
| Uhrzeit | Nachts leuchten Schild und Bretter nur so hell, dass man sie liest, bei Wendelin brennt eine Kerze, auf dem Fensterrahmen liegt Mondlicht | Film |
| Nachbarn | Beim Überblenden liegt jedes Haus auf seinem Bild. Beim Beenden wird das Schild mit allem anderen dunkel | gemalt, echt |

Aufwand: Während des Auftritts ruht die 3D-Welt. Das Gemälde kostet in 2560x1664 auf dem Entwicklungsrechner 5 bis 8 ms je Bild, am meisten in den ersten Sekunden, wenn das Auge am nächsten ist.

## Offen
- Alle sechs `titel*`-Bilder und `auftritt.json` zeigen die Stadt vom 27.12. mittags, mit den neuen Wohnhäusern, dem Lager und den Laternen. Jedes Element, das danach Häuser, Burg, Bäume oder Boden ändert, macht sie alt. Vorschlag: `werkzeug/titelbild` einmal ganz am Ende rufen, nach dem letzten Einfügen.
- Hinter Dachkanten sieht man in den ersten acht Sekunden doppelte Dinge (ein Fensterladen, ein Blumentopf, die Hühnerleiter links). Vorschlag: eine zweite Aufnahme, in der die vordersten Häuser fehlen.
- Der gemalte Rauch ist dünner als der echte, beim Überblenden wird die Fahne breiter.
- Fahnen an der Burg stehen im Gemälde still, in der echten Stadt wehen sie. Man sieht sie dort nur wenige Punkte groß. Vorschlag: wie die Bäume über eine Aufnahme ohne Fahnen, dafür bräuchten sie einen eigenen Shader statt `haus`.
- Menübretter und Ketten tragen keinen Schnee, nur das Schild. Sie hängen darunter.
- `karre.gdshader` und die geänderten Shader fehlen im vorgebackenen Vorrat für den Mac, bis dort neu gebacken wird. Bis dahin übersetzt sie der erste Start.
