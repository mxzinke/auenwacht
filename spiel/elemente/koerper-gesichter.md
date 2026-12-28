# Körper und Gesichter

## Was es ist
Gesichter, Haare, Bärte und Körperformen der Dorfbewohner. Das Blatt Kleidung zeigt die Gewänder und die Berufe.
Umfasst: Köpfe von Mann, Frau und Kind, Übergang vom Gesicht zum Bart, Schulter und Taille.

## Wo im Code
- `bewegung/glb.py` liest die Körper und mischt die Gesichtsformen der Vorlage.
- `bewegung/tracht.py` bestimmt die Proportionen und legt die Seiten des Barts an die Wangen.
- `bewegung/kinder.py` formt die Kinderköpfe. `godot/shader/kleid.gdshader` bewegt Augen und Mund.

## Weitere Art hinzufügen
Für einen weiteren Bart zuerst das Profil und beide Wangen am Kopf ohne Hut ansehen. Nach dem Ändern der Form mit `werkzeug/figuren` rechnen und über `werkzeug/dran bau godot/einlesen.sh` einlesen.

## Ansichten
```
profil | hand | uhr 1 11 1; trocken; trachten mann3 -70 -4 0 barhaupt; warte 8; sicht -70 -4 90 1.15 .12 .67
bart   | hand | uhr 1 11 1; trocken; trachten mann7 -70 -4 0 barhaupt; warte 8; sicht -70 -4 -65 1.15 .07 .67
mieder | hand | uhr 1 11 1; trocken; trachten frau2 -70 -4 0; warte 8; sicht -70 -4 25 1.9 .18 .27
kind   | hand | uhr 1 11 1; trocken; trachten kind1 -70 -4 0; warte 8; sicht -70 -4 40 1.8 .12 .05
regen  | hand | uhr 1 11 1; regen; trachten mann0,frau1:wirt,mann2:bauer,kind1,mann4:holzfaeller,frau5,mann:pilger,frau2:wache -70 -4 0 regen; warte 30; sicht -70 -4 0 6.2 .12 .05
nacht  | hand | uhr 1 23 1; trocken; trachten mann0,frau1:wirt,mann2:bauer,kind1,mann4:saeger,frau3,mann:pilger,frau2:wache -70 -4 0; warte 8; sicht -70 -4 0 6.2 .12 .05
spiel  | hand | uhr 3 11 2; trocken; trachten mann0,mann1,mann2,mann6,mann2:bauer,mann4:holzfaeller,frau1:wirt,frau5 -70 -9 0 winter; warte 8; sicht -70 -9 0 36 .7
```

## Bewegung
Den Kopf von vorn und von der Seite ansehen, während der Blick wandert. Bei den Ärmeln die Schulter auch von hinten prüfen.

## Zusammenspiel
| Wann | Beobachtung | Ansicht |
|---|---|---|
| Unterschiedliche Gesichter | Der Bart läuft am Kiefer entlang aus | profil, bart |
| Helle Ärmel | Das grüne Mieder endet am Armloch, der Gürtel liegt auf dem Rock | mieder |
| Regen, Winter und Nacht | Gesicht und Hals bleiben unter der Gugel sichtbar | regen, spiel, nacht |
