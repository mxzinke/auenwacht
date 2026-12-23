# Tierwerkstatt

Die Säugetiere des Spiels entstehen hier vollständig im Code. Fremde Modelle oder Texturen werden nicht verwendet. Jedes Tier ist ein durchgehendes Netz, das über Knochen verformt wird, ähnlich wie die Menschen.

## Ablauf

1. **Volumen:** `sdf.py` beschreibt das Tier als vorzeichenbehaftete Distanzfelder: Ellipsoide, Kegel mit runden Enden und gerundete Quader, weich vereinigt oder abgezogen. Jedes Volumen gehört zu einem Knochen. Gewichte und Haarstrich leiten sich davon ab.
2. **Netz:** `mesh.py` erzeugt das Netz mit Marching Cubes, vereinfacht es auf das Ziel und legt die Ecken zurück auf die Fläche. Dazu kommen Ohren, Augen, Hörner und Geweihe als eigene Teile sowie Büschelkarten am Umriss.
3. **Abwicklung und Bemalung:** `paint.py` wickelt mit xatlas in eine Zelle von 512 × 512 ab. Bemalt wird mit dem Pinsel: kurze, versetzte Striche entlang des Haarstrichs, Wolllocken und eine Normalmap. Für die Tönung pro Tier gibt es eine Fellmaske, für Jungtiere Streifen oder Tupfen.
4. **Detailstufen und Pack:** `lods.mjs` legt mit meshoptimizer zwei gröbere Indexlisten über dieselben Ecken. `pack.py` fasst bis zu vier Tiere zu einer Gruppe zusammen und schreibt `public/beasts/<gruppe>.bin.gz`, `<gruppe>.webp` und `<gruppe>_n.webp`.

`quad.py` enthält Beine, Hufe, Pfoten, Schwanz und Augenhöhlen, die mehrere Arten teilen. Hase, Katze, Hund und Fuchs haben eigene Körper; keiner ist mehr ein verzogener Wolf. Eber und Hausschwein stammen aus `pig.py`. Ohren entstehen mit `leaf()`: spitz, als Dreieck (`tri`) oder als Löffel (`spoon`). Der Seitenvektor muss zwischen links und rechts gegengespiegelt sein, am einfachsten als `np.cross(front, along)`. Büschelkarten tragen Tag 5; Tag 8 sind Karten, die mit dem Geweih verschwinden (die Mähne des Hirschs).

## Aufruf

Aus dem Wurzelverzeichnis:

```sh
python3 scripts/beasts/build.py cow /var/tmp/beasts          # ein Tier
python3 scripts/beasts/build.py cow /var/tmp/beasts --shape  # nur Form und Vorschau
python3 scripts/beasts/pack.py /var/tmp/beasts hof cow sheep goat pig
python3 scripts/beasts/pack.py /var/tmp/beasts wild wolf deer boar fox
python3 scripts/beasts/pack.py /var/tmp/beasts klein dog cat hare
```

`build.py` schreibt Vorschaubilder nach `<arbeitsordner>/<tier>-shape.png`, `-head.png` und `-paint.png`. Ein Tier braucht 10 bis 60 Sekunden.

## Abhängigkeiten

- Python 3.11 oder neuer mit numpy, scipy, scikit-image und Pillow. Unter Debian sind das `python3-numpy python3-scipy python3-skimage python3-pil`.
- Dazu `pip install xatlas==0.0.11 fast-simplification==0.2.0`.
- Node mit `meshoptimizer`. Es kommt über `@types/three` bereits mit `npm ci` in node_modules.

## Laufzeit

Laufzeitcode:

- `src/world/beasts.ts` lädt die Gruppen und hält die Fellfarben pro Art in `coats`.
- `src/world/beastRig.ts` setzt die Posen: Gangarten nach zurückgelegter Strecke, Grasen, Liegen, Sitzen und Wiederkäuen.
- `src/world/skinned.ts` enthält den Baustein, den Menschen und Tiere gemeinsam nutzen: Instanzen, Knochentextur und Shaderteile.

Auf der Stufe Schlicht bleiben die starren Tiere aus `animals.ts`.
