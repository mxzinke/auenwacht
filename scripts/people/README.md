# Menschen-Werkstatt (offline)

Baut die Figuren in `public/people/` (`mann`, `frau`): Netz, Knochengewichte,
Kleidung, Haar, Augen, drei Detailstufen, Farb- und Normalentextur.

Quellen: MakeHuman-Grundnetz, Ziele, Hilfsgeometrie, Gelenke und
`game_engine`-Gewichte aus `makehumancommunity/mpfb2`, Ordner `src/mpfb/data`
(Assets CC0 1.0, siehe dort `LICENSE.ASSETS.md` und die Kopfzeilen der Dateien).
Vom MPFB-Code (GPLv3) wird nichts benutzt. Blender dient nur als Werkzeug
(Stoffsimulation, Unterteilen, Ausdünnen, UV-Packen, Backen) und gehört nicht
ins Repo.

    MH_DATA=/pfad/zu/mpfb2/src/mpfb/data
    blender -b -P scripts/people/build.py -- mann /var/tmp/werk/gen      # ganz
    blender -b -P scripts/people/build.py -- mann /var/tmp/werk/gen --repaint  # nur Malen
    python3 scripts/people/pack.py /var/tmp/werk/gen mann frau            # nach public/people

Zwischenstände (`.blend`, `.npz`, `.npy`) bleiben im Arbeitsordner außerhalb
des Repos. Ein Durchlauf dauert in der VM etwa sechs Minuten je Figur.

- `mh.py` liest MakeHuman-Daten, `body.py` formt und stellt den Körper um,
- `garments.py` Stoffhüllen, Saum, Gürtel, Haarkarten, `build.py` setzt zusammen,
- `finish.py` UV, Detailstufen, Backen, Binärformat `HUM1`,
- `raster.py`/`paint.py` malen Haut, Wolle, Leinen, Leder, Haar und Augen,
- `pack.py` schreibt `.bin` und WebP.
