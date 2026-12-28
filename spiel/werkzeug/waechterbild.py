#!/usr/bin/env python3
"""Der Nachtwächter im Auftritt: macht aus Aufnahmen einer gehenden Wache godot/bilder/titel_waechter.webp (numpy, scipy, Pillow)

  waechterbild.py stand ORDNER    schreibt ORDNER/allein.json, das Tal der Titelstadt mit nichts als einer Wache, und ORDNER/befehle für live
  werkzeug/live "$(cat ORDNER/befehle)" > ORDNER/log
  waechterbild.py bild ORDNER     stellt sie frei und ordnet sie nach dem Schritt: 24 Bilder, acht in einer Reihe

Neu rufen, wenn Wachen anders aussehen oder gehen. Maße und Schrittlänge stehen noch einmal in titelbild.gdshader."""
import json, re, sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage as nd

HIER = Path(__file__).resolve().parents[1]
WER, WEIT, ZAHL = 29, 7., 56
GESTALT, DOPPELSCHRITT = (-.70, -.22, 1.40, 2.80), 1.14
HOCH, SPALTEN, REIHEN = 256, 8, 3
o = Path(sys.argv[2]).resolve()
if sys.argv[1] == 'stand':
    o.mkdir(parents=True, exist_ok=True)
    d = json.loads((HIER / 'godot/titel.json').read_text())
    er = next(m for m in d['leute'] if m['id'] == WER)
    # Ein leeres Tal: Jede Lampe an einem Haus machte ihn für ein paar Bilder heller, und Tauben flögen davor herum.
    d['leute'], d['banden'], d['staende'], d['haendler'] = [er], [], [], []
    heim = next(h for h in d['haushalte'] if h['id'] == er['haushalt'])
    d['haushalte'] = [heim]
    d['bauten'] = [b for i, b in enumerate(d['bauten']) if i == 0 or b['id'] in (er['arbeit'], heim.get('haus'))]
    (o / 'allein.json').write_text(json.dumps(d))
    # Drei Bilder Pause: So trifft jede Aufnahme eine andere Stelle des Schrittes. 187 Grad ist der Blick der Titelkamera auf seinen Rücken.
    nah = f'nah {WER} {WEIT:g} 187 .3'
    los = ['fenster 1440 900', f'stand {o}/allein.json', 'ohne', 'guete linse 0', 'uhr heute 23', 'warte 12', f'posten {WER} -110 -20', 'lauf 22', nah, 'fort', 'zurueck kleid', 'zurueck shader/ding', 'warte 3']
    (o / 'befehle').write_text('; '.join(los + [f'warte 3; {nah}; foto {o}/h{i:02}.png' for i in range(ZAHL)] + ['zurueck']))
    sys.exit()
orte = [np.array([float(a), float(b)]) for a, b in re.findall(r'nah Some\(\(\d+, "[^"]*", \[(-?[\d.]+), (-?[\d.]+)\], Gehen', (o / 'log').read_text())][1:]
weg = np.concatenate([[0], np.cumsum([np.hypot(*(b - a)) for a, b in zip(orte, orte[1:])])])
gestalten = []
for i in range(len(orte)):
    b = np.asarray(Image.open(o / f'h{i:02}.png').convert('RGB')).astype(float)
    h, w = b.shape[:2]
    m = h / 2 / np.tan(np.radians(18)) / WEIT                  # Bildpunkte je Meter
    da = np.abs(b - b[-5, 5]).max(-1)
    marke, _ = nd.label(da > 14)
    er = marke == marke[int(h * .52), int(w * .5)]             # sein Rücken
    if not er[: h // 2].any() or er.sum() > .2 * h * w:
        continue
    gestalten.append((weg[i], b, er, m, np.flatnonzero(er.any(1))[-1]))
fuss = np.median([g[4] for g in gestalten])
print(len(gestalten), 'brauchbar,', f'je Aufnahme {np.median(np.diff(weg)):.2f} m')


def zelle(g):
    _, b, er, m, _ = g
    x0, y0 = b.shape[1] / 2 + GESTALT[0] * m, fuss - (GESTALT[1] + GESTALT[3]) * m
    kasten = (x0, y0, x0 + GESTALT[2] * m, y0 + GESTALT[3] * m)
    # Über den Rand hinaus dieselbe Farbe, sonst säumt ihn das Schwarz ringsum.
    _, (iy, ix) = nd.distance_transform_edt(~nd.binary_erosion(er), return_indices=True)
    farbe = Image.fromarray(b[iy, ix].astype(np.uint8)).resize((HOCH // 2, HOCH), Image.LANCZOS, kasten)
    return np.dstack([np.asarray(farbe), np.asarray(Image.fromarray((er * 255).astype(np.uint8)).resize((HOCH // 2, HOCH), Image.BOX, kasten))])


zellen = [zelle(g) for g in gestalten]
# Wer gerade um eine Ecke biegt, ist halb gedreht, und mancher geht an einem Licht vorbei. Beides zuckte im Film.
oben = np.array([z[:int(HOCH * .6), :, 3] > 127 for z in zellen])
mitte = np.median(oben, 0) > .5
gleich = (oben & mitte).sum((1, 2)) / (oben | mitte).sum((1, 2))
hell = np.array([z[z[..., 3] > 200, :3].mean() for z in zellen])
gut = np.flatnonzero((gleich > np.median(gleich) - .06) & (np.abs(hell / np.median(hell) - 1) < .08))
print(len(gut), 'davon gerade und gleich hell')
gestalten, zellen = [gestalten[i] for i in gut], [zellen[i] for i in gut]
beine = np.array([z[int(HOCH * .6):, :, 3].astype(float).ravel() for z in zellen])


def bruch(l):
    r = np.argsort(np.array([g[0] for g in gestalten]) % l)
    return np.abs(beine[r] - beine[np.roll(r, 1)]).mean()


laengen = np.arange(.9, 1.7, .005)
l = laengen[np.argmin([bruch(x) for x in laengen])]
print(f'Doppelschritt {l:.3f} m, im Shader {DOPPELSCHRITT}')
phase = np.array([g[0] for g in gestalten]) % l / l
n = SPALTEN * REIHEN
wahl = [int(np.argmin(np.abs((phase - k / n + .5) % 1 - .5))) for k in range(n)]
print('größte Lücke', f'{max(abs((phase[w] - k / n + .5) % 1 - .5) for k, w in enumerate(wahl)) * n:.1f} Bilder')
tafel = np.zeros((REIHEN * HOCH, SPALTEN * HOCH // 2, 4), np.uint8)
for k, w in enumerate(wahl):
    y, x = k // SPALTEN * HOCH, k % SPALTEN * HOCH // 2
    tafel[y:y + HOCH, x:x + HOCH // 2] = zellen[w]
Image.fromarray(tafel).save(HIER / 'godot/bilder/titel_waechter.webp', quality=90, method=6, exact=True)
