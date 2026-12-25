#!/usr/bin/env python3
"""Paints godot/tafel/grund/eiszapfen.png: ice hanging from a snowed-in eave. Needs Pillow and numpy."""
import pathlib
import numpy as np
from PIL import Image, ImageFilter

N = 1024
ziel = pathlib.Path(__file__).resolve().parent.parent / "godot/tafel/grund/eiszapfen.png"
z = np.random.default_rng(5)
y, x = np.mgrid[0:N, 0:N] / N

def rausch(sx, sy, n=1):
    """Brush grain: noise drawn out along x or y."""
    a = z.random((max(2, int(N / sy)), max(2, int(N / sx))))
    return np.asarray(Image.fromarray((a * 255).astype("uint8")).resize((N, N), Image.BICUBIC), float) / 255 - .5
def mischen(a, b, t):
    t = np.clip(t, 0, 1)[..., None]
    return a * (1 - t) + b * t
def farbe(*c):
    return np.ones((N, N, 3)) * np.array(c)

bild, maske = farbe(.1, .2, .3), np.zeros((N, N))
strich = .5 * rausch(14, 90) + .5 * rausch(30, 30)
# The eave: a beam of old wood.
balken = (np.abs(x - .5) < .43 + .01 * rausch(400, 40)) & (y > .21) & (y < .37 + .012 * rausch(90, 900))
holz = mischen(farbe(.36, .2, .1), farbe(.66, .42, .22), .5 + 1.1 * rausch(170, 9) + .5 * rausch(60, 20) - (y - .28) * 4)
bild[balken] = holz[balken]
maske[balken] = 1
rand = np.zeros((N, N))
def lege(m, f, breit=.011):
    """One shape over the others, with the dark line of the brush around it."""
    global bild, maske
    k = np.asarray(Image.fromarray((m * 255).astype("uint8")).filter(ImageFilter.MaxFilter(2 * int(breit * N) + 1)), float) > 127
    bild[k] = (.07, .2, .3)
    bild[m] = f[m]
    maske = np.maximum(maske, k)
# Mid, half width at the root, length; the long ones last.
for m, b, l in [(.14, .042, .2), (.86, .045, .25), (.31, .055, .33), (.7, .058, .42), (.5, .078, .6)]:
    t = (y - .33) / l
    halb = b * np.clip(1 - t, 0, 1) ** .62 * (1 + .09 * np.sin(t * 19 + m * 30) * (1 - t))
    q = (x - m - .008 * np.sin(t * 5 + m * 9)) / np.maximum(halb, 1e-4)
    form = (np.abs(q) < 1) & (t >= 0) & (t < 1)
    f = mischen(farbe(.86, .96, 1.), farbe(.3, .6, .78), .42 + .5 * q + .75 * strich)
    f = mischen(f, farbe(.2, .45, .66), (np.abs(q - .72) < .2) * .6)
    f = mischen(f, farbe(1, 1, 1), np.clip(1 - np.abs(q + .42) / .17, 0, 1) * (.95 - .5 * t))
    lege(form, f)
# Snow on top, sagging over the edge.
oben = .115 + .05 * (2 * x - 1) ** 2 + .012 * np.sin(x * 17)
unten = .255 + .03 * np.sin(x * 21 + 1) + .022 * np.sin(x * 47)
ecke = np.clip((np.abs(x - .5) - .38) / .085, 0, 1) ** 2 * .075
schnee = (y > oben + ecke) & (y < unten - ecke * .6) & (np.abs(x - .5) < .465)
lege(schnee, mischen(farbe(1, 1, 1), farbe(.6, .77, .9), (y - oben) / (unten - oben) * 1.1 - .25 + .8 * rausch(120, 26)))
aussen = np.asarray(Image.fromarray((maske * 255).astype("uint8")).filter(ImageFilter.MaxFilter(17)), float) / 255
bild = np.where(maske[..., None] > 0, bild, (.09, .1, .12))
a = np.dstack([np.clip(bild, 0, 1), aussen])
Image.fromarray((a * 255).astype("uint8"), "RGBA").resize((256, 256), Image.LANCZOS).save(ziel, optimize=True)
