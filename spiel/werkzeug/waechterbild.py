#!/usr/bin/env python3
"""Wache im Auftritt. Erst den unveränderten Gang des Spielmodells mit Godot aufnehmen.

  godot --path godot --resolution 256x512 --script "$PWD/werkzeug/waechter.gd" -- /tmp
  python3 werkzeug/waechterbild.py /tmp

Die 48 Aufnahmen gehören zu genau einer Runde der Animation, unabhängig vom Tempo
der Spieluhr. Der Standfuß verrät, wie weit er in der Zeit auf der Gasse kommt.
"""
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

hier = Path(__file__).resolve().parents[1] / "godot"
ort = Path(sys.argv[1])
gang = json.loads((ort / "gang.json").read_text())
bild = Image.open(ort / "gang.png")
n = len(gang)
assert n == 48 and bild.size == (1024, 1536)
# Vom Abrollen der Ferse bis zum Abheben der Zehen ist der Ballen in Ruhe.
# Im Raum der Figur läuft er also genau so schnell rückwärts wie die Wache vorwärts.
laengen = []
for fuss, versatz in (("toes_l", 0), ("toes_r", n // 2)):
    zehen = np.array([g[fuss] for g in gang])
    x, y, z = np.roll(zehen, -versatz, axis=0)[5:23].T
    phase = np.arange(len(z)) / n
    laenge = -np.polyfit(phase, z, 1)[0]
    fehler = np.ptp(z + laenge * phase)
    print(f"{fuss}   Doppelschritt {laenge:.5f} m   Standfehler {1000 * fehler:.2f} mm")
    assert fehler < .003 and np.ptp(y) < .004
    laengen.append(laenge)
assert abs(laengen[0] - laengen[1]) < .003
lampe = [[round(v, 5) for v in g["flamme"]] for g in gang]
daten = dict(doppelschritt=round(float(np.mean(laengen)), 4), flamme=lampe)
ziel = hier / "bilder/titel_waechter"
ziel.with_suffix(".json").write_text(json.dumps(daten) + "\n")
bild.save(ziel.with_suffix(".webp"), quality=95, method=6, exact=True)
