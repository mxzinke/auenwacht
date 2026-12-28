# Rehe und Fuchs

## Was es ist
Rehe äsen in kleinen Gruppen im Wald und fliehen vor Menschen. Der Fuchs kommt in Geschichten bis ins Dorf.
Umfasst: `Sorte::Reh`, `Zutat::Fuchs`.

## Wo im Code
- `bild/src/tiere/bestand.rs` verteilt die Rehe, `wesen.rs` wählt den Gang und `zuflucht.rs` sucht Deckung.
- `bild/src/tiere/gast.rs` zeigt den Fuchs in der Szene.

## Weitere Art hinzufügen
In `sorte.rs` Größe und Gang festlegen. Beim ersten Aufstellen Platz für Kopf und Hinterläufe lassen, auch mitten im Wald.

## Ansichten
```
trupp  | winter | neu; sicht -88 -61 110 6 .38 -.1; warte 12; tempo 0
flucht | winter | neu; sicht -88 -61 110 6 .38 -.1; warte 12; tu 18 Stehen 10 -85 -51 180; warte 8; tempo 0
wald   | winter | warte 12; sicht -88 -61 0 15 .6; tier reh 38 20 .85
regen  | winter | regen; warte 50; tier reh 5 85 .3
fuchs  | hand   | uhr 1 23 1; trocken; geschichte 47; ding; warte 20; sicht -13.6 -18.8 90 4 .38 -.5
```

## Bewegung
Das Reh steht schon beim Laden auf den Hufen. Beim Erschrecken dreht es sich in Schrittstellung. Erst wenn es anläuft, springt es.

## Zusammenspiel
| Wann | Beobachtung | Ansicht |
|---|---|---|
| Schnee | Zwischen den Stämmen ist Platz für die Gruppe | trupp |
| Mensch nähert sich | Rehe wenden und springen davon | flucht |
| Nacht | Der Fuchs steht mit der Buchseite im hohen Gras | fuchs |
