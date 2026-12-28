#!/usr/bin/env python3
"""Paints godot/tafel/knopf/truhe.png: the lord's chest, open, with thalers in it. Needs Pillow and numpy."""
import pathlib
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

N = 1024
tafel = pathlib.Path(__file__).resolve().parent.parent / "godot/tafel"
z = np.random.default_rng(7)
y, x = np.mgrid[0:N, 0:N] / N

def rausch(sx, sy):
    """Brush grain: noise drawn out along x or y."""
    a = z.random((max(2, int(N / sy)), max(2, int(N / sx))))
    return np.asarray(Image.fromarray((a * 255).astype("uint8")).resize((N, N), Image.BICUBIC), float) / 255 - .5
def mischen(a, b, t):
    t = np.clip(t, 0, 1)[..., None]
    return np.array(a) * (1 - t) + np.array(b) * t
def flaeche(male):
    m = Image.new("L", (N, N), 0)
    male(ImageDraw.Draw(m))
    return m
bild = Image.new("RGBA", (N, N), (0, 0, 0, 0))
def lege(m, f, rand=13):
    """One shape over the others, with the dark line of the brush around it."""
    global bild
    k = m.filter(ImageFilter.MaxFilter(2 * rand + 1)).filter(ImageFilter.GaussianBlur(1.5))
    bild.paste((38, 18, 8, 255), (0, 0), k)
    bild.paste(Image.fromarray((np.clip(f, 0, 1) * 255).astype("uint8")).convert("RGBA"), (0, 0), m)

maser = .9 * rausch(260, 9) + .5 * rausch(70, 24)
eisen = .7 * rausch(26, 26) + .5 * rausch(90, 14)
def holz(oben, unten, latten):
    """Planks lying across, light at their upper edge and dark in the gap."""
    t = (y - oben) / (unten - oben) * latten
    f = mischen((.44, .24, .11), (.77, .5, .25), .62 + maser - .45 * (t % 1))
    f = mischen(f, (.22, .11, .05), np.clip(1 - np.abs(t - np.round(t)) / .055, 0, 1) * .9)
    return mischen(f, (.28, .14, .06), np.clip((x - .62) * 1.5, 0, .5))
def stahl(links, breit):
    t = (x - links) / breit
    f = mischen((.27, .3, .36), (.62, .68, .76), .55 + eisen - .8 * np.abs(t - .35))
    return mischen(f, (.93, .96, 1.), np.clip(1 - np.abs(t - .22) / .1, 0, 1) * .55)

# The lid leans back, one looks at its hollow side.
deckel = lambda d: d.polygon([(118, 470), (138, 300), (190, 178), (290, 112), (734, 112), (834, 178), (886, 300), (906, 470)], 255)
lege(flaeche(deckel), holz(.1, .46, 3))
hohl = lambda d: d.polygon([(196, 470), (212, 320), (250, 232), (318, 186), (706, 186), (774, 232), (812, 320), (828, 470)], 255)
lege(flaeche(hohl), mischen((.13, .06, .03), (.34, .18, .08), (y - .2) * 2.4 + maser * .6), 7)
for a in (262, 690):
    lege(flaeche(lambda d: d.polygon([(a, 110), (a + 72, 110), (a + 72, 190), (a, 190)], 255)), stahl(a / N, .07), 9)
# The thalers, heaped up, the back ones first.
taler = Image.open(tafel / "ware/taler.png").convert("RGBA")
for cx, cy, g, dreh in [(330, 408, 250, 20), (690, 404, 250, -28), (510, 366, 280, 4), (240, 476, 236, -14), (786, 478, 236, 32), (420, 470, 264, -34), (612, 474, 264, 12)]:
    m = taler.rotate(dreh, Image.BICUBIC, expand=True).resize((g, int(g * .86)), Image.LANCZOS)
    bild.alpha_composite(m, (cx - m.width // 2, cy - m.height // 2))
# The box before them.
lege(flaeche(lambda d: d.polygon([(96, 520), (928, 520), (890, 924), (134, 924)], 255)), holz(.508, .902, 3))
for a, b in ((212, 222), (724, 714)):
    lege(flaeche(lambda d: d.polygon([(a, 520), (a + 88, 520), (b + 88, 924), (b, 924)], 255)), stahl(a / N, .09), 10)
lege(flaeche(lambda d: d.polygon([(84, 494), (940, 494), (934, 572), (90, 572)], 255)), mischen((.25, .28, .34), (.68, .74, .82), .95 - (y - .482) * 9 + eisen), 11)
for px, py in [(252, 532), (770, 532), (258, 690), (762, 690), (262, 860), (756, 860), (130, 532), (892, 532)]:
    lege(flaeche(lambda d: d.ellipse([px - 15, py - 15, px + 15, py + 15], 255)), mischen((.5, .55, .62), (.95, .97, 1.), 1 - np.hypot(x * N - px + 6, y * N - py + 6) / 20), 6)
# A brass lock.
lege(flaeche(lambda d: d.rounded_rectangle([424, 520, 600, 734], 36, 255)), mischen((.62, .38, .1), (1., .83, .42), 1.05 - (y - .5) * 3.4 + eisen * .7 - np.abs(x - .47) * 2), 12)
lege(flaeche(lambda d: (d.ellipse([482, 588, 542, 648], 255), d.polygon([(500, 630), (524, 630), (536, 694), (488, 694)], 255))), np.ones((N, N, 3)) * (.12, .06, .03), 3)
bild.resize((256, 256), Image.LANCZOS).save(tafel / "knopf/truhe.png", optimize=True)
