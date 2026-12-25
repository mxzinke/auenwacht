"""Mehrere Bewegungen untereinander auf ein Blatt, jede auf ihre Figur zugeschnitten.
streifen.py BLATT.jpg UNTERORDNER clip ...   nach  FIGUR=UNTERORDNER BOGEN=1 schau.sh clip ..."""

import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

HOCH, BREIT = 230, 2000


def paare(ordner):
    """Zehn Bilder, je Vorderansicht und Profil, mit gemeinsamem Rand."""
    bilder = [Image.open(p) for p in sorted(ordner.glob("*.jpg"))]
    a = np.stack([np.asarray(b).astype(int) for b in bilder])
    figur = abs(a - a[:, :, :1]).sum(-1).max(0) > 60
    halb = []
    for x in (0, 480):
        t = figur[:, x : x + 480]
        ys, xs = (np.where(t.sum(i) > 2)[0] for i in (1, 0))
        halb.append((x + max(0, xs.min() - 6), ys.min(), x + min(480, xs.max() + 6), ys.max()) if len(xs) else (x, 0, x + 480, 540))
    oben, unten = max(0, min(h[1] for h in halb) - 5), min(540, max(h[3] for h in halb) + 5)
    return [b.crop((h[0], oben, h[2], unten)) for b in bilder for h in halb]


def zeilen(ordner):
    teile = paare(ordner)
    hoch = teile[0].height
    if HOCH / hoch > 2.4 * BREIT / sum(t.width + 3 for t in teile):
        reihen = [teile[:10], teile[10:]]
    else:
        reihen = [teile]
    mass = min(HOCH / hoch, *(BREIT / sum(t.width + 3 for t in r) for r in reihen))
    for i, reihe in enumerate(reihen):
        kopf = 14 * (i == 0)
        z = Image.new("RGB", (BREIT + 10, int(hoch * mass) + kopf))
        if kopf:
            ImageDraw.Draw(z).text((3, 1), ordner.name, fill="yellow")
        x = 0
        for t in reihe:
            t = t.resize((max(1, int(t.width * mass)), max(1, int(t.height * mass))), Image.LANCZOS)
            z.paste(t, (x, kopf))
            x += t.width + 3
        yield z


blatt, unter, *clips = sys.argv[1:]
alle = [z for c in clips for z in zeilen(Path(__file__).parent / "ausgabe" / unter / c)]
b = Image.new("RGB", (BREIT + 10, sum(z.height for z in alle)))
y = 0
for z in alle:
    b.paste(z, (0, y))
    y += z.height
b.save(blatt, quality=90)
