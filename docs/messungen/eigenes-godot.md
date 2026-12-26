# Eigenes Godot: weniger Durchgänge

Stand 26. Dezember 2026. Der Umbau steht im Fork <https://github.com/unclutter-pro/godot>, Zweig `auenwacht-4.8`. Was er tut und wie man ihn holt, steht in [spiel/eigenes-godot/LIESMICH.md](../../spiel/eigenes-godot/LIESMICH.md).

**Belegt unter Linux:** Das Bild bleibt gleich, und je Bild wandern 409 bis 682 MB weniger zwischen Chip und Hauptspeicher. **Offen:** ob das MacBook dadurch schneller wird. Bis eine Messung dort es zeigt, bleibt das unveränderte Godot der Normalfall.

## Was je Bild wandert

Der Chip im Mac malt in kleinen Kacheln und hält alle vier Proben eines Punkts in schnellem Speicher auf dem Chip. Teuer wird es, wenn ein Durchgang endet und der nächste weitermalt: Dann wandern alle Proben in den Hauptspeicher und wieder zurück.

Gezählt mit `werkzeug/durchgaenge` bei 2560 × 1664, ohne Verdichtung gerechnet, nur geglättete Bilder:

| | vierfach, ohne Wasser | vierfach, mit Wasser | zweifach, ohne | zweifach, mit |
|---|---:|---:|---:|---:|
| unverändert | 818 MB | 954 MB | 409 MB | 477 MB |
| eigenes Godot | 136 MB | 545 MB | 68 MB | 273 MB |

Die einzelnen Durchgänge bei vierfacher Glättung, in MB:

| | lädt | speichert |
|---|---:|---:|
| **unverändert, ohne Wasser** | | |
| Tiefe vorab | – | 68 |
| Festes und Himmel | 68 | 204 |
| Laub, Rauch | 204 | 136 |
| Farbe auflösen | 136 | – |
| **eigenes, ohne Wasser** | | |
| Tiefe vorab | – | 68 |
| alles, samt Auflösen | 68 | – |
| **eigenes, mit Wasser** | | |
| Tiefe vorab | – | 68 |
| Festes und Himmel, löst das Bild fürs Wasser auf | 68 | 204 |
| Wasser, Laub, Rauch, samt Auflösen | 204 | – |

Gezählt ist unter Vulkan. Metal bekommt von Godot dieselben Angaben zu Laden, Speichern und Auflösen, das ist gelesen, nicht gemessen. Geteilt durch 100 GB/s, den Speicherdurchsatz des M2, wären 682 MB höchstens 6,8 ms und 409 MB höchstens 4,1 ms je Bild. Der Chip verdichtet, der echte Gewinn liegt eher darunter. Der Grafikchip hier malt nicht in Kacheln und sagt dazu nichts.

## Wie oft Wasser im Blick ist

Mit Wasser im Blick bleibt es bei zwei Durchgängen. Je Entfernung acht Richtungen, Kamera über der Dorfmitte:

| Entfernung | Dorf am See | Dorf mit Bach |
|---:|---:|---:|
| 14 m | 2 von 8 | 5 von 8 |
| 25 m | 2 | 6 |
| 45 m | 4 | 8 |
| 75 m | 6 | 8 |
| 110 m | 8 | 8 |

Der volle Gewinn kommt also vor allem nah am Geschehen und in Tälern ohne Bach im Dorf. Als „im Blick“ zählt auch Wasser, das hinter Häusern oder Hügeln liegt.

**Ginge das Wasser ohne das Bild dahinter?** Nicht ohne sichtbaren Unterschied. Es liest daraus den verzerrten Grund und die Spiegelungen, beides von anderen Stellen des Bildes. Der eigene Punkt allein, den der Chip im selben Durchgang hergäbe, reicht dafür nicht, und im vorigen Bild ist das Wasser selbst schon drin.

## Ob das Bild gleich bleibt

Geprüft mit einem Godot aus derselben Quelle, einmal ohne und einmal mit dem Patch gebaut, beides mit demselben Übersetzer.

- **Punkt für Punkt im angehaltenen Spiel** (`werkzeug/gleich`): 27 Ansichten mit Tag, Abend, Nacht, Regen, Winter, Eis, See, Bach, Fluss, Glättung aus, 2x und 4x und Godots eigenem Himmel, jeweils auf altem Weg, mit A, mit B und mit beidem. In den meisten ist jeder Punkt gleich, in den übrigen flimmern einzelne Punkte, genauso wie zwischen zwei Bildern desselben Wegs.
- **Fotorunde** (`werkzeug/runde`): 16 Ansichten mit dem unveränderten und dem eigenen Godot, keine auffällig. Die Unterschiede sind so groß wie zwischen zwei Runden mit dem unveränderten.
- **Titel, andere Fenstergröße, Glättung aus und wieder an, neu geladenes Dorf:** kein Fehler von Godot, Bilder angesehen. Im Titel flimmern rund 60 Punkte, auf beiden Wegen gleich viele.

Zwei Starts lassen sich nicht Punkt für Punkt vergleichen: Halme und Wellen stehen jedes Mal anders, auch mit demselben Godot.

## Was nur der Mac zeigen kann

- Ob die Vorlage aus dem Fork dort läuft und unter Metal dasselbe malt.
- Den Gewinn: „Leistung messen“ hat mit dem eigenen Godot zwei Zeilen mehr, „Festes und Laub getrennt“ und „wie von der Stange“. So vergleicht ein einziger Lauf alt und neu. Für die Aufteilung nach Schritten hält die Messung kurz Haken dazwischen, dort sind es wieder zwei Durchgänge.

## Was es dauerhaft kostet

- Bei jeder neuen Godot-Fassung den Fork nachziehen und die Bilder neu vergleichen.
- Mit Wasser im Blick rund 34 MB mehr Speicher für das Bild des Festen.
- Fehler im Zeichnen können dann auch von uns stammen. Die unveränderte Vorlage bleibt deshalb jederzeit wählbar (`STANGE=1`).

## Nicht umgesetzt

**Tiefe nicht aufheben** (spart noch einmal 136 MB): Zwischen Tiefe und Festem rechnet unser Kontaktschatten. Man müsste die Tiefe neu malen, dann wird Verdecktes womöglich doppelt gerechnet, und die weichen Blattränder verlassen sich auf die vorab gemalte Tiefe.

**Farbformat mit halber Größe:** kostet Genauigkeit, in Nebel und Nachthimmel drohen Stufen.
