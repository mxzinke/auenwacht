#!/usr/bin/env python3
"""Sisters and cousins of the painted portraits: other cloth, another skin, a rounder or a longer face, looking the other way.
Usage: bildnisse.py, writes godot/tafel/gesicht/{mann,frau,kind}N_V.png for V = 1..3. Needs Pillow and numpy."""
import pathlib
import numpy as np
from PIL import Image

HIER = pathlib.Path(__file__).resolve().parent.parent / "godot/tafel/gesicht"
# Middle and half size of the face in shares of the picture: what lies inside is skin, never cloth.
KOPF = dict(mann0=(.47, .43, .19, .24), mann1=(.62, .43, .19, .26), mann2=(.53, .44, .19, .25), mann3=(.47, .47, .19, .26), mann4=(.54, .45, .17, .25), mann5=(.46, .44, .24, .27),
            mann6=(.52, .46, .19, .25), mann7=(.52, .45, .22, .27), frau0=(.56, .43, .19, .25), frau1=(.45, .44, .19, .25), frau2=(.51, .47, .18, .27), frau3=(.52, .40, .20, .27),
            frau4=(.47, .46, .20, .27), frau5=(.58, .46, .21, .28), frau6=(.52, .45, .22, .27), frau7=(.47, .43, .21, .27), kind0=(.51, .49, .23, .27), kind1=(.49, .50, .18, .22),
            kind2=(.49, .47, .22, .27), kind3=(.52, .49, .20, .24), kind4=(.52, .52, .24, .27), kind5=(.52, .53, .20, .24))
# Hue, saturation and brightness the cloth is washed to: woad, madder, weld, walnut, moss, plum.
TUCH = [(.57, .62, .95), (.01, .72, .92), (.12, .70, 1.02), (.07, .45, .72), (.25, .42, .78), (.91, .30, .74), (.04, .66, .92), (.52, .30, .80)]
# Mirrored, wider, longer, darker skin, warmer skin.
ART = [(True, .10, -.04, .92, 1.02), (False, -.10, .05, 1.06, .97), (True, -.03, .10, .84, 1.05)]

def hsv(a):
    v, m = a.max(-1), a.min(-1)
    d = np.where(v - m > 1e-6, v - m, 1)
    r, g, b = a[..., 0], a[..., 1], a[..., 2]
    h = np.where(v == r, ((g - b) / d) % 6, np.where(v == g, (b - r) / d + 2, (r - g) / d + 4)) / 6
    return h, np.where(v > 0, (v - m) / np.maximum(v, 1e-6), 0), v
def rgb(h, s, v):
    k = (np.array([5., 3., 1.]) + h[..., None] * 6) % 6
    return v[..., None] * (1 - s[..., None] * np.clip(np.minimum(k, 4 - k), 0, 1))
def weich(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)
def verwischt(m, n=2):
    for _ in range(n):
        m = (m + np.roll(m, 1, 0) + np.roll(m, -1, 0) + np.roll(m, 1, 1) + np.roll(m, -1, 1)) / 5
    return m

for name, (cx, cy, rx, ry) in KOPF.items():
    bild = np.asarray(Image.open(HIER / f"{name}.png").convert("RGBA")).astype(float) / 255
    n = bild.shape[0]
    y, x = (np.mgrid[0:n, 0:n] + .5) / n
    rand = np.hypot(x - .5, y - .5)
    innen = 1 - weich(.425, .445, rand)
    kopf = ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2
    nr = int(name[-1]) + dict(m=0, f=3, k=5)[name[0]]
    for v, (spiegel, breit, lang, dunkel, warm) in enumerate(ART, 1):
        h, s, w = hsv(bild[..., :3])
        blau = weich(.42, .47, h) * weich(.72, .66, h) * weich(.14, .24, s)
        gruen = weich(.19, .23, h) * weich(.47, .42, h) * weich(.2, .32, s)
        gelb = weich(.075, .09, h) * weich(.19, .16, h) * weich(.55, .68, s) * weich(.70, .76, y + .12 * np.abs(x - .5)) * weich(.2, .34, w)
        rot = np.maximum(weich(.055, .036, h), weich(.93, .96, h)) * weich(.42, .54, s) * weich(.07, .13, w) * weich(1., 1.35, kopf)
        maske = verwischt(np.clip(np.maximum.reduce([blau, gruen, gelb, rot]), 0, 1)) * innen
        # Two kinds of cloth in one picture stay two.
        zwei = verwischt(np.clip(rot * 1.6 - blau - gruen, 0, 1), 3)
        a, b = TUCH[(nr * 3 + v * 2) % len(TUCH)], TUCH[(nr * 3 + v * 2 + 3) % len(TUCH)]
        # Ochre is painted brighter and fuller than the rest.
        matt, hell = np.minimum(s, .62 + .25 * (s - .62)), w * (1 - .16 * gelb)
        neu = [rgb(np.full_like(h, t[0]), np.clip(matt * t[1] / .62, 0, .85), np.clip(hell * t[2], 0, 1)) for t in (a, b)]
        neu = neu[0] * (1 - zwei[..., None]) + neu[1] * zwei[..., None]
        c = bild[..., :3] * (1 - maske[..., None]) + neu * maske[..., None]
        haut = verwischt(weich(1.5, .95, kopf) * weich(.02, .035, h) * weich(.12, .095, h) * weich(.2, .3, w), 4)[..., None]
        c = c * (1 - haut) + np.clip(c * dunkel * np.array([warm, 1., 2 - warm]), 0, 1) * haut
        # The frame stays round, inside it the head gets wider or longer.
        zug = weich(.44, .24, rand)
        qx = x - (x - cx) * breit * zug * weich(1., 0., np.abs(x - cx) / .4)
        qy = y - (y - cy) * lang * zug
        px, py = np.clip(qx * n - .5, 0, n - 1.001), np.clip(qy * n - .5, 0, n - 1.001)
        i, j = px.astype(int), py.astype(int)
        fx, fy = (px - i)[..., None], (py - j)[..., None]
        c = (c[j, i] * (1 - fx) + c[j, i + 1] * fx) * (1 - fy) + (c[j + 1, i] * (1 - fx) + c[j + 1, i + 1] * fx) * fy
        if spiegel:
            m = c[:, ::-1]
            c = m * innen[..., None] + bild[..., :3] * (1 - innen[..., None])
        aus = np.dstack([c, bild[..., 3]])
        Image.fromarray((aus * 255 + .5).clip(0, 255).astype(np.uint8)).resize((160, 160), Image.LANCZOS).save(HIER / f"{name}_{v}.png", optimize=True)
