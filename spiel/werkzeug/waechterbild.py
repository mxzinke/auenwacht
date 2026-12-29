#!/usr/bin/env python3
"""Wache im Auftritt. Erst den unveränderten Gang des Spielmodells mit Godot aufnehmen.

  godot --path godot --resolution 256x512 --script "$PWD/werkzeug/waechter.gd" -- /tmp
  python3 werkzeug/waechterbild.py /tmp

Die ersten 48 Aufnahmen gehören zu genau einer Runde der Animation, die übrigen
zeigen, wie die Wache stehen bleibt, atmet und wieder losgeht. Der Standfuß verrät, wie weit er in der Zeit auf der Gasse kommt.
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
n = 48
assert len(gang) == 2 * n and bild.size == (1024, 3072)
# Vom Abrollen der Ferse bis zum Abheben der Zehen ist der Ballen in Ruhe.
# Im Raum der Figur läuft er also genau so schnell rückwärts wie die Wache vorwärts.
laengen = []
for fuss, versatz in (("toes_l", 0), ("toes_r", n // 2)):
    zehen = np.array([g[fuss] for g in gang[:n]])
    x, y, z = np.roll(zehen, -versatz, axis=0)[5:23].T
    phase = np.arange(len(z)) / n
    laenge = -np.polyfit(phase, z, 1)[0]
    fehler = np.ptp(z + laenge * phase)
    print(f"{fuss}   Doppelschritt {laenge:.5f} m   Standfehler {1000 * fehler:.2f} mm")
    assert fehler < .003 and np.ptp(y) < .004
    laengen.append(laenge)
assert abs(laengen[0] - laengen[1]) < .003
lampe = [[round(v, 5) for v in g["flamme"]] for g in gang]
# Beim Anhalten kommt der rechte Fuß neben dem linken zu stehen. Der linke
# bleibt während des ganzen Halbschritts am selben Ort, auch beim Angehen.
schritt = round(float(np.mean(laengen)), 4)
fest = gang[12]["toes_l"][2] + schritt / 4
rast = [round(fest - g["toes_l"][2], 5) for g in gang[n:]]
assert abs(rast[-1] - schritt / 2) < .003
assert np.ptp(rast[11:36]) < .003
assert max(g[f][1] for g in gang[60:84] for f in ("toes_l", "toes_r")) < .02
daten = dict(doppelschritt=schritt, flamme=lampe, rast=rast, dauer=json.loads((hier / "leute/clips.json").read_text())["clips"]["mann_wache_stehen"]["dauer"])
ziel = hier / "bilder/titel_waechter"
Path(__file__).with_name("wachgang.json").write_text(json.dumps(daten) + "\n")
bild.save(ziel.with_suffix(".webp"), quality=95, method=6, exact=True)
