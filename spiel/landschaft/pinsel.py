"""Rebuild the brush sheets with Python, Pillow and numpy:  pinsel.py [name …]"""
import sys
from math import sin, cos, pi, tau, hypot
from pathlib import Path
from random import Random

import numpy as np
from PIL import Image, ImageDraw

ordner = Path(__file__).resolve().parents[1] / "godot/natur"
wahl_bilder = sys.argv[1:]


def soll(name):
    return not wahl_bilder or name in wahl_bilder


# --- Cut-out plants, painted at twice the size -------------------------------------------------
Z = 512
G = 2 * Z


def ton(c, k):
    return tuple(min(255, max(0, round(a * k))) for a in c)


class Zelle:
    """One field of the plant sheet. The ground colour keeps the edges clean when it shrinks."""

    def __init__(self, saat, grund):
        self.bild = Image.new("RGBA", (G, G), (*grund, 0))
        self.stift = ImageDraw.Draw(self.bild)
        self.rng = Random(saat)
        self.r = self.rng.uniform

    def fertig(self):
        return self.bild.resize((Z, Z), Image.Resampling.BOX)

    def blatt(self, x, y, a, l, b, c, rippe=True):
        """A leaf in two tones, the upper half in the light."""
        u, v = cos(a), sin(a)
        spitze = (x + l * u, y + l * v)

        def rand(s):
            return [(x + u * l * t - v * s * b * d, y + v * l * t + u * s * b * d) for t, d in [(.14, .62), (.36, 1), (.60, .84), (.83, .38)]]

        hell = 1 if u > 0 else -1
        self.stift.polygon([(x, y), *rand(hell), spitze], ton(c, .82))
        self.stift.polygon([(x, y), *rand(-hell), spitze], c)
        if rippe and l > 30:
            self.stift.line([(x, y), (x + l * u * .8, y + l * v * .8)], ton(c, 1.14), 2)

    def halm(self, x, y, dx, dy, b, c, dunkel=.42, hell=1.12, beuge=1.7, n=9):
        """A blade, dark at the root, light where it bends over."""
        def p(t):
            return x + dx * t ** beuge, y + dy * (t - .16 * t ** 3)

        for i in range(n):
            t, s = i / n, (i + 1) / n
            (ax, ay), (bx, by) = p(t), p(s)
            l = hypot(bx - ax, by - ay) + .001
            nx, ny = -(by - ay) / l, (bx - ax) / l
            w, q = b * (1 - t ** 1.8) * (.62 + .38 * min(1, t * 4)), b * (1 - s ** 1.8) * (.62 + .38 * min(1, s * 4))
            k = dunkel + (hell - dunkel) * (t + .5 / n) ** .8
            self.stift.polygon([(ax + nx * w, ay + ny * w), (bx + nx * q, by + ny * q), (bx, by), (ax, ay)], ton(c, k * 1.07))
            self.stift.polygon([(ax - nx * w, ay - ny * w), (bx - nx * q, by - ny * q), (bx, by), (ax, ay)], ton(c, k * .9))
        return p


LAUB = (236, 234, 204)


def laubwolke(saat, gross, breit, n, lappen):
    """A tuft of foliage: shaded leaves below, lit ones on top, single leaves along the outline."""
    z = Zelle(saat, ton(LAUB, .7))
    r = z.r
    phasen = [r(0, tau) for _ in range(4)]

    def umriss(a):
        return 1 + lappen * (.55 * sin(3 * a + phasen[0]) + .38 * sin(5 * a + phasen[1]) + .25 * sin(8 * a + phasen[2]))

    for j in range(n):
        f = j / n
        a = r(0, tau)
        d = (r(0, 1) ** .5) * (1.02 - .30 * f) * umriss(a) * G * .385
        x, y = G / 2 + d * cos(a), G / 2 + d * sin(a) * .92 - 26 * f
        oben = (G / 2 - y) / (G * .42)
        k = (.40 + .52 * f + .20 * oben) * r(.86, 1.12)
        c = ton(LAUB, k)
        c = (c[0], c[1], round(c[2] * (1.12 - .28 * k)))
        l = gross * r(.72, 1.18)
        # Leaves hang outwards and a little down.
        w = a + r(-.95, .95) + .35 * cos(a)
        z.blatt(x - cos(w) * l * .4, y - sin(w) * l * .4, w, l, l * breit, c)
    return z.fertig()


def nadelzweig(saat, paare, schlank):
    """A bough of a spruce, root at the lower middle: many thin twigs, dark within and pale at the young ends."""
    z = Zelle(saat, (130, 146, 104))
    r = z.r

    def trieb(x, y, a, l, b, hell):
        n = max(5, int(l / 4.4))
        biegt = r(-.18, .18) + (.24 if cos(a) > 0 else -.24)
        for i in range(n):
            t = i / n
            w = a + biegt * t
            x, y = x + cos(w) * l / n, y + sin(w) * l / n
            k = hell * (.44 + .74 * t ** 1.4) * r(.80, 1.16)
            for s in (-1, 1):
                q = w + s * r(.42, .86)
                m = b * r(.7, 1.2) * (1 - .5 * t ** 2)
                z.stift.line((x, y, x + cos(q) * m, y + sin(q) * m), ton((206, 222, 158), k), 4)

    for j in range(paare):
        t = (j + r(-.45, .45)) / paare
        for s in (-1, 1):
            if r(0, 1) < .10:
                continue
            l = (G * schlank * (1 - t) ** .66 + 44) * r(.55, 1.12)
            a = -pi / 2 + s * r(.50, .92) * (1 - .2 * t)
            trieb(G / 2 + 8 * sin(t * 5), G - 20 - (G - 130) * t, a, l, 25 * (1 - .25 * t), .48 + .50 * t + r(-.10, .08))
    for j in range(8):
        trieb(G / 2 + 6 * sin(j), G - 14 - j * (G - 130) / 8, -pi / 2, (G - 130) / 6, 27, .5 + .08 * j)
    return z.fertig()


def kiefernbusch(saat):
    """Long needles in brushes: the open crown of a pine."""
    z = Zelle(saat, (150, 165, 120))
    r = z.r
    for j in range(46):
        f = j / 46
        a, d = r(0, tau), (r(0, 1) ** .5) * (1.05 - .28 * f) * G * .33
        x, y = G / 2 + d * cos(a), G / 2 + d * sin(a) * .74 + 26 - 60 * f
        for i in range(34):
            w = -pi / 2 + r(-2.0, 2.0) + .4 * cos(a)
            l = r(52, 104)
            k = (.36 + .50 * f + .20 * (G / 2 - y) / (G * .4)) * r(.78, 1.2)
            z.stift.line((x, y, x + cos(w) * l, y + sin(w) * l), ton((214, 226, 166), k), 4)
    return z.fertig()


def farn(saat):
    z = Zelle(saat, (120, 150, 60))
    r = z.r
    for i in range(11):
        a = -pi / 2 + (i - 5) * .25 + r(-.08, .08)
        l = r(660, 900) * (1 - .088 * abs(i - 5))
        k = r(.62, 1.05)
        for j in range(30):
            f = j / 30
            beuge = (i - 5) * .055 * f * f
            x, y = G / 2 + sin(a + pi / 2 + beuge) * l * f, G - 12 - cos(a + pi / 2 + beuge) * l * f * (1 - .16 * f * abs(i - 5) / 5)
            for s in (-1, 1):
                z.blatt(x, y, a + beuge + s * (1.12 - .3 * f), 128 * (1 - f) ** .8 * min(1, .35 + f * 3) + 10, 12, ton((170, 206, 92), k * (.55 + .55 * f)), False)
    return z.fertig()


def kohlblatt(saat):
    z = Zelle(saat, (126, 164, 92))
    n = 64
    rand = [(G / 2 + (390 + 26 * sin(i * 1.9) + 18 * sin(i * .77)) * sin(tau * i / n) * (.93), G * .5 - (436 + 18 * sin(i * 2.3)) * cos(tau * i / n)) for i in range(n)]
    z.stift.polygon(rand, (118, 160, 86))
    for s in range(9):
        t = s / 9
        z.stift.polygon([(G / 2 + (x - G / 2) * (1 - t * .82), G * .60 + (y - G * .60) * (1 - t * .82)) for x, y in rand], ton((126, 170, 94), 1.12 - .30 * t))
    z.stift.line((G / 2, G - 80, G / 2, 130), (208, 226, 172), 20)
    for i in range(7):
        for s in (-1, 1):
            y = G - 190 - i * 104
            z.stift.line((G / 2, y, G / 2 + s * 180, y - 120, G / 2 + s * (330 - 16 * i), y - 160), (186, 212, 150), 9)
    return z.fertig()


def hohes_gras(saat, rispen):
    z = Zelle(saat, (130, 150, 60))
    r = z.r
    for j in range(120):
        f = j / 120
        x = G / 2 + r(-1, 1) * G * .17
        a = (x - G / 2) * r(.4, 1.2) + r(-90, 90)
        c = z.rng.choice([(176, 192, 92), (160, 184, 84), (196, 198, 108), (146, 172, 74)])
        z.halm(x, G - 4, a, -r(330, 860) * (1 - .25 * f), r(6, 11), ton(c, .72 + .4 * f), .34, 1.12)
    for j in range(rispen):
        x = G / 2 + r(-1, 1) * G * .14
        a, h = (x - G / 2) * r(.6, 1.5) + r(-70, 70), r(700, 940)
        p = z.halm(x, G - 4, a, -h, 4, (190, 190, 110), .5, 1.1)
        hell = r(.86, 1.08)
        for i in range(70):
            t = .60 + .40 * i / 70
            px, py = p(t)
            s = (-1) ** i
            w = -pi / 2 + s * r(.2, .75) + a / G
            l = r(22, 46) * (1 - (t - .6) * 1.7) + 8
            z.stift.line((px, py, px + cos(w) * l, py + sin(w) * l), ton((232, 220, 186), hell * r(.74, 1.04)), 5)
    return z.fertig()


def blumen(saat, arten, stiele, gross):
    z = Zelle(saat, (120, 140, 60))
    r = z.r
    for j in range(52):
        x = G / 2 + r(-1, 1) * G * .22
        z.halm(x, G - 4, (x - G / 2) * r(.2, .9) + r(-60, 60), -r(180, 470), r(6, 11), ton((150, 176, 76), r(.7, 1.05)), .36, 1.05)
    for j in range(stiele):
        x = G / 2 + r(-1, 1) * G * .20
        a, h = (x - G / 2) * r(.3, .95) + r(-60, 60), r(330, 860) * (.8 + .2 * j / stiele)
        p = z.halm(x, G - 4, a, -h, 5, (140, 166, 74), .45, 1.)
        px, py = p(1)
        blatt, mitte, n, lang = z.rng.choice(arten)
        k, s = r(.86, 1.06), gross * r(.72, 1.12)
        flach = r(.52, .9)
        dreh = r(0, tau)
        for i in range(n):
            w = dreh + tau * i / n
            q = [(px + s * lang * (cos(w) * t - sin(w) * d), py + flach * s * lang * (sin(w) * t + cos(w) * d)) for t, d in [(0, 0), (.45, .30), (.86, .30), (1, 0), (.86, -.30), (.45, -.30)]]
            z.stift.polygon(q, ton(blatt, k * (1.04 if sin(w) < .3 else .84)))
        z.stift.ellipse((px - s * .30, py - s * .30 * flach, px + s * .30, py + s * .28 * flach), mitte)
    return z.fertig()


WEISS = ((250, 247, 236), (240, 186, 52), 11, 1.)
GELB = ((250, 206, 48), (214, 142, 26), 6, .82)
MOHN = ((226, 52, 30), (46, 24, 30), 5, 1.12)
KORNBLUME = ((92, 122, 226), (60, 60, 150), 9, .8)
LILA = ((176, 132, 214), (240, 210, 120), 7, .7)


def aehren(saat):
    z = Zelle(saat, (214, 178, 92))
    r = z.r
    for j in range(46):
        x = r(150, G - 150)
        h, a = r(560, 830), r(-60, 60)
        k = (.66 + .42 * j / 46)
        p = z.halm(x, G - 4, a, -h, 5, ton((226, 190, 104), k), .55, 1.)
        if j % 2 == 0:
            z.halm(x, G - 4 - h * .3, r(-120, 120), -h * .42, 7, ton((214, 184, 100), k), .7, .95)
        px, py = p(1)
        neigt = .30 + r(-.2, .35)
        s = 1 if a > 0 else -1
        for i in range(13):
            t = i / 13
            w = -pi / 2 + s * neigt * 1.7 * t
            px += cos(w) * 13
            py += sin(w) * 13
            for q in (-1, 1):
                z.blatt(px, py, w + q * .52, 34 * (1 - .4 * t), 8, ton((250, 212, 118), k * r(.8, 1.12)), False)
                z.stift.line((px, py, px + cos(w + q * .30) * 74, py + sin(w + q * .30) * 74), ton((250, 222, 146), k), 2)
    return z.fertig()


def schilf(saat):
    z = Zelle(saat, (130, 146, 64))
    r = z.r
    for j in range(44):
        x = G / 2 + r(-1, 1) * G * .22
        z.halm(x, G - 4, (x - G / 2) * r(.2, .7) + r(-110, 110), -r(480, 960), r(8, 14), ton(z.rng.choice([(160, 178, 84), (138, 166, 78), (188, 184, 104)]), r(.68, 1.05)), .32, 1.1, 2.1)
    for j in range(9):
        x = G / 2 + r(-1, 1) * G * .19
        p = z.halm(x, G - 4, (x - G / 2) * r(.1, .5), -r(640, 930), 5, (160, 156, 88), .5, 1.)
        (ax, ay), (bx, by) = p(.80), p(.95)
        z.stift.line((ax, ay, bx, by), (104, 62, 32), 26)
        z.stift.line((ax - 5, ay, bx - 5, by), (146, 92, 50), 9)
    return z.fertig()


def seerose(saat):
    z = Zelle(saat, (96, 128, 62))
    r = z.r
    for x, y, g in [(300, 330, 190), (690, 300, 150), (560, 680, 230), (230, 720, 130), (860, 610, 120)]:
        a = r(0, tau)
        rand = [(x + g * cos(a + t), y + g * sin(a + t)) for t in np.linspace(.18, tau - .18, 40)]
        z.stift.polygon([(x, y), *rand], (84, 120, 58))
        z.stift.polygon([(x, y), *[(x + (p - x) * .94 - 4, y + (q - y) * .94 - 5) for p, q in rand]], (118, 152, 76))
        for t in np.linspace(.5, tau - .5, 9):
            z.stift.line((x, y, x + g * .84 * cos(a + t), y + g * .84 * sin(a + t)), (146, 176, 100), 4)
    for x, y in [(700, 290), (520, 640)]:
        for k in (1., .66):
            for i in range(9):
                z.blatt(x, y, i * tau / 9 + k, 86 * k, 24 * k, ton((255, 246, 240), 1.05 - .2 * k), False)
        z.stift.ellipse((x - 16, y - 16, x + 16, y + 16), (250, 190, 50))
    return z.fertig()


if soll("blatt"):
    felder = [
        laubwolke(11, 92, .30, 330, .20), laubwolke(12, 84, .36, 330, .24), laubwolke(13, 62, .34, 380, .30), laubwolke(14, 54, .40, 430, .16),
        nadelzweig(21, 30, .38), kohlblatt(22), kiefernbusch(23), farn(24),
        hohes_gras(31, 0), hohes_gras(32, 15), blumen(33, [WEISS], 30, 46), blumen(34, [GELB, GELB, WEISS], 34, 38),
        blumen(35, [MOHN, MOHN, KORNBLUME], 22, 60), aehren(36), schilf(37), seerose(38),
    ]
    atlas = Image.new("RGBA", (4 * Z, 4 * Z))
    for i, f in enumerate(felder):
        atlas.paste(f, (i % 4 * Z, i // 4 * Z))
    atlas.save(ordner / "blatt.png")

# --- Hops ---------------------------------------------------------------------------------------
# Four fields across and two down, see landschaft/src/hopfen.rs. Bright, the net gives the green.
def hopfenblatt(z, x, y, a, l, c, fuenf=True):
    """A leaf from its stalk at (x, y): three or five toothed lobes, each half in its own light, `a` where its tip points."""
    lappen = [(0, 1.), (.88, .84), (-.88, .84)] + ([(1.75, .56), (-1.75, .56)] if fuenf else [])
    stauch = z.r(.72, 1.)
    def rand(seite):
        p = []
        for i in range(0, 25):
            w = i / 24 * 2.45
            r = max(h * max(0, 1 - abs(w - abs(m)) / .60) ** .62 for m, h in lappen if m * seite >= 0)
            r = max(r, .40 if w < 2.1 else .24) * (1 if i % 2 else .885)
            p.append((r * cos(w), r * sin(w) * seite * stauch))
        return p
    u, v = cos(a), sin(a)
    def hin(q):
        return x + (q[0] * u - q[1] * v) * l, y + (q[0] * v + q[1] * u) * l
    hell = 1 if u > 0 else -1
    for s, k in [(hell, .80), (-hell, 1.)]:
        z.stift.polygon([(x, y), *map(hin, rand(s))], ton(c, k))
    if l > 26:
        for m, h in lappen[:3]:
            z.stift.line([(x, y), hin((h * .78 * cos(m), h * .78 * sin(m) * stauch))], ton(c, 1.16), max(2, round(l * .026)))


def dolde(z, x, y, l, a=pi / 2, k=1.):
    """A cone that hangs from (x, y): papery scales over each other, seen from the side."""
    u, v = cos(a), sin(a)
    def hin(t, s):
        return x + (u * t - v * s) * l, y + (v * t + u * s) * l
    for i in reversed(range(6)):
        t = i * .145
        b = .33 * sin(pi * (.24 + .68 * t / .73)) ** .7
        for s in ((-.95, .95, 0) if i % 2 == 0 else (-.52, .52)):
            m, q = s * b, b * (.66 - .16 * abs(s))
            f = ton((232, 246, 158), k * (1.10 - .34 * t) * (1 if s >= 0 else .84) * (1 - .10 * abs(s)))
            z.stift.polygon([hin(t, m - q * .8), hin(t + .13, m - q), hin(t + .31, m * .92), hin(t + .13, m + q), hin(t, m + q * .8)], f, ton(f, .66), 2)


BLATTGRUEN = (222, 240, 196)


def hopfenlaub(saat, n, gross):
    """A tuft: dark leaves behind, bright ones before them, most of their tips hanging down."""
    z = Zelle(saat, ton(BLATTGRUEN, .6))
    r = z.r
    phase = r(0, tau)
    for j in range(n):
        f = j / n
        a, d = r(0, tau), r(0, 1) ** .55 * (1.04 - .26 * f) * G * .37
        d *= 1 + .16 * sin(3 * a + phase) + .10 * sin(5 * a)
        x, y = G / 2 + d * cos(a), G / 2 + d * sin(a) - 20
        k = (.34 + .56 * f + .17 * (G / 2 - y) / (G * .4)) * r(.88, 1.12)
        w = pi / 2 - .75 * cos(a) + r(-.5, .5)
        c = ton(BLATTGRUEN, k)
        l = gross * r(.70, 1.2)
        hopfenblatt(z, x - cos(w) * l * .4, y - sin(w) * l * .4, w, l, (round(c[0] * (.86 + .2 * f)), c[1], c[2]), r(0, 1) < .6)
    return z


def hopfentrieb(z, mitte, saat, dolden):
    """A side shoot that hangs down, its leaves in pairs and smaller towards the tip, or the cones in bunches."""
    r, lang = z.r, G * .88
    def ort(t):
        return mitte + G * .045 * sin(t * 4.2 + saat), G * .04 + t * lang
    ende = 1. if not dolden else .80 if saat else .52
    z.stift.line([ort(i / 30 * ende) for i in range(31)], (168, 158, 104), 6)
    if not dolden:
        for i in range(26):
            t = (i // 2 + .3) / 13
            x, y = ort(t)
            s = i % 2 * 2 - 1
            hopfenblatt(z, x + s * r(6, 30), y + r(-14, 14), pi / 2 - s * r(.2, 1.1), (112 - 54 * t) * r(.8, 1.15), ton(BLATTGRUEN, r(.50, 1.02)), i < 16)
        return
    # Two loose bunches, one long and one short, broad above and with single cones below.
    weit, zahl = ende, 34 if saat else 21
    for i in range(5 if saat else 3):
        x, y = ort(i * .15)
        for s in (-1, 1):
            hopfenblatt(z, x + s * r(4, 30), y - 8, pi / 2 - s * r(.6, 1.4), (128 - 14 * i) * r(.8, 1.1), ton((134, 168, 84), r(.52, .92)))
    for i in range(zahl):
        t = weit * (1 - (i + .5) / zahl) ** 1.25
        x, y = ort(t)
        breit = 128 * (1 - t / weit) ** .75 + 16
        q = r(-1, 1)
        px, py = x + q * breit, y + 30 + r(-24, 24)
        if abs(q) > .5:
            z.stift.line([(x, y), (px, py)], (150, 160, 92), 4)
        dolde(z, px, py, r(66, 92), pi / 2 - q * r(.0, .4), r(.62, 1.06))


def zwei_triebe(saat, dolden):
    z = Zelle(saat, ton(BLATTGRUEN, .6))
    for s in (0, 1):
        hopfentrieb(z, G * (.25 + .5 * s), s * 2.1, dolden)
    return z


def junger_hopfen(saat):
    """April: shoots like asparagus, reddish, with the first small leaves at their tips."""
    z = Zelle(saat, (150, 140, 96))
    r = z.r
    for i in range(13):
        x0, dx, h = G / 2 + r(-190, 190), r(-150, 150), r(.34, .84) * G
        p = [(x0 + dx * t ** 1.6 + 16 * sin(t * 7 + i), G - h * t) for t in [k / 14 for k in range(15)]]
        z.stift.line(p, ton((196, 176, 118), r(.75, 1.05)), 11)
        for k in range(3, 15, 2):
            for s in (-1, 1):
                hopfenblatt(z, *p[k], -pi / 2 + s * r(.5, 1.2), r(44, 74) * (1.1 - .045 * k), ton(BLATTGRUEN, r(.66, 1.06)), False)
    return z


def ackerkraut(saat):
    """What comes up between the rows: grass, plantain, chickweed."""
    z = Zelle(saat, (120, 150, 60))
    r = z.r
    for i in range(150):
        x = G / 2 + r(-340, 340)
        z.halm(x, G, (x - G / 2) * r(.1, .7) + r(-60, 60), -r(200, 720), r(6, 11), ton((168, 206, 84), r(.6, 1.1)))
    for i in range(46):
        x, y = G / 2 + r(-400, 400), G - r(0, 150) ** 1.
        w = -pi / 2 + (x - G / 2) / 380 + r(-.5, .5)
        l = r(110, 230)
        z.blatt(x, y, w, l, l * .24, ton((160, 208, 96), r(.55, 1.02)))
    return z


def abgenommen(saat):
    """The bine somebody pulled off its pole, in a heap: stalks in loops and limp leaves."""
    z = Zelle(saat, ton(BLATTGRUEN, .5))
    r = z.r
    for i in range(170):
        f = i / 170
        x = G / 2 + r(-1, 1) * G * .43
        y = G - r(0, 1) * (1 - ((x - G / 2) / (G * .5)) ** 2) * G * .42
        w = r(0, pi)
        l = r(50, 88)
        hopfenblatt(z, x - cos(w) * l * .4, y - sin(w) * l * .4, w, l, ton((222, 220, 158), (.4 + .55 * f) * r(.85, 1.1)), False)
        if i % 17 == 0:
            b, h = r(120, 260), r(70, 170)
            z.stift.arc([x - b, y - h, x + b, y + h], 180 + r(0, 60), 300 + r(0, 60), ton((190, 160, 104), r(.7, 1)), 8)
    return z


if soll("hopfen"):
    felder = [hopfenlaub(41, 210, 104), hopfenlaub(42, 170, 116), zwei_triebe(43, False), zwei_triebe(44, True), junger_hopfen(45), ackerkraut(46), abgenommen(47), hopfenlaub(48, 90, 112)]
    # Far away only the biggest shapes count: the last field is a loose tuft for the outline.
    atlas = Image.new("RGBA", (4 * Z, 2 * Z))
    for i, f in enumerate(felder):
        atlas.paste(f.fertig(), (i % 4 * Z, i // 4 * Z))
    atlas.save(ordner / "hopfen.png")

# --- Vines --------------------------------------------------------------------------------------
# Four fields across and two down like the hops, see landschaft/src/wein.rs. Green, yellow, red and blue all come from the net.
def weinblatt(z, x, y, a, l, c):
    """A broad leaf from its stalk at (x, y): five shallow lobes round a heart, toothed, each half in its own light."""
    lappen = [(0, 1.), (.92, .90), (-.92, .90), (1.95, .66), (-1.95, .66)]
    stauch = z.r(.74, 1.)
    def rand(seite):
        p = []
        for i in range(0, 25):
            w = i / 24 * 2.72
            r = max(h * max(0, 1 - (abs(w - abs(m)) / .74) ** 1.5) ** .55 for m, h in lappen if m * seite >= 0)
            r = max(r, .60 if w < 1.6 else .46 if w < 2.4 else .22) * (1 if i % 2 else .91)
            p.append((r * cos(w), r * sin(w) * seite * stauch))
        return p
    u, v = cos(a), sin(a)
    def hin(q):
        return x + (q[0] * u - q[1] * v) * l, y + (q[0] * v + q[1] * u) * l
    hell = 1 if u > 0 else -1
    for s, k in [(hell, .80), (-hell, 1.)]:
        z.stift.polygon([(x, y), *map(hin, rand(s))], ton(c, k))
    if l > 26:
        for m, h in lappen:
            z.stift.line([(x, y), hin((h * .80 * cos(m), h * .80 * sin(m) * stauch))], ton(c, 1.17), max(2, round(l * .024)))


REBGRUEN = (226, 238, 190)


# October, from the vein outwards: what is still green, then straw, gold, copper and wine.
REBHERBST = [(150, 172, 66), (206, 196, 84), (246, 204, 92), (244, 172, 66), (222, 116, 52), (170, 62, 46)]


def weinlaub(saat, n, gross, herbst=False):
    """A tuft of leaves that all hang towards the light, dark ones behind. In autumn it turns from one side and from the edge."""
    z = Zelle(saat, (120, 84, 40) if herbst else ton(REBGRUEN, .6))
    r = z.r
    phase = r(0, tau)
    for j in range(n):
        f = j / n
        a, d = r(0, tau), r(0, 1) ** .55 * (1.04 - .10 * f) * G * .37
        d *= 1 + .13 * sin(3 * a + phase) + .09 * sin(5 * a)
        x, y = G / 2 + d * cos(a), G / 2 + d * sin(a) - 24
        k = (.50 + .32 * f + .20 * (G / 2 - y) / (G * .4)) * r(.80, 1.14)
        w = pi / 2 - .8 * cos(a) + r(-.6, .6)
        c = ton(REBGRUEN, k)
        l = gross * r(.68, 1.2)
        if herbst:
            t = 2.1 + 1.5 * d / (G * .36) * cos(a - phase) + r(-1.3, 1.3)
            c = ton(REBHERBST[max(0, min(5, round(t)))], .30 + .72 * k)
            weinblatt(z, x - cos(w) * l * .4, y - sin(w) * l * .4, w, l, c)
            continue
        weinblatt(z, x - cos(w) * l * .4, y - sin(w) * l * .4, w, l, (round(c[0] * (.88 + .18 * f)), c[1], c[2]))
    return z


def weinranken(saat):
    """Two shoots that hang over, with curling tendrils between the leaves."""
    z = Zelle(saat, ton(REBGRUEN, .6))
    r = z.r
    for q in (0, 1):
        def ort(t):
            return G * (.25 + .5 * q) + G * .05 * sin(t * 4. + q * 2.3), G * .13 + t * G * .78
        z.stift.line([ort(i / 30) for i in range(31)], (176, 138, 86), 8)
        for i in range(5):
            t = .28 + i * .16
            x, y = ort(t)
            s = i % 2 * 2 - 1
            p = [(x + s * (30 + 78 * k / 24) + s * 20 * (k / 24) * cos(k * .55), y + 44 * k / 24 + 24 * (k / 24) * sin(k * .55)) for k in range(25)]
            z.stift.line([(x, y), *p], (196, 200, 120), 5)
        for i in range(17):
            t = (i // 2 + .3) / 9
            x, y = ort(t)
            s = i % 2 * 2 - 1
            weinblatt(z, x + s * r(10, 44), y + r(-16, 16), pi / 2 - s * r(.2, 1.1), (142 - 72 * t) * r(.8, 1.12), ton(REBGRUEN, r(.54, 1.04)))
    return z


def traube(z, x, y, breit, lang, zahl):
    """A bunch that hangs from (x, y): shoulders above, a point below, every berry round, with its shine."""
    r = z.r
    z.stift.line([(x + 6, y - 30), (x, y + 30)], (150, 120, 80), 9)
    beeren = []
    for i in range(zahl):
        t = (i + .5) / zahl
        t = t ** .8
        b = breit * (.62 + .5 * sin(min(1, t * 2.6) * pi / 2) - .98 * t ** 1.5)
        q = r(-1, 1)
        beeren.append((abs(q) + r(-.25, .25), x + q * b, y + 24 + t * lang + r(-8, 8), q, t))
    # Those at the edge lie further back.
    for _, bx, by, q, t in sorted(beeren, reverse=True):
        g = r(27, 34)
        k = (1.02 - .34 * abs(q) - .20 * t) * r(.86, 1.12)
        z.stift.ellipse([bx - g, by - g, bx + g, by + g], ton((196, 196, 206), k * .40))
        z.stift.ellipse([bx - g * .90, by - g * .94, bx + g * .84, by + g * .80], ton((206, 208, 220), k * .74))
        z.stift.ellipse([bx - g * .72, by - g * .80, bx + g * .44, by + g * .34], ton((222, 226, 238), k * .96))
        z.stift.ellipse([bx - g * .46, by - g * .58, bx - g * .02, by - g * .16], ton((255, 255, 255), min(1, k * 1.12)))


def zwei_trauben(saat):
    z = Zelle(saat, (120, 122, 132))
    # The left one long with a wing, the right one short.
    traube(z, G * .17, G * .10, 74, 330, 34)
    traube(z, G * .27, G * .07, 118, 640, 104)
    traube(z, G * .76, G * .09, 122, 470, 82)
    return z


def rebspitzen(saat):
    """April: woolly buds that open, on short rods."""
    z = Zelle(saat, (170, 160, 110))
    r = z.r
    for i in range(9):
        x0, dx, h = G / 2 + r(-250, 250), r(-150, 150), r(.30, .72) * G
        p = [(x0 + dx * t ** 1.4 + 12 * sin(t * 6 + i), G - h * t) for t in [k / 12 for k in range(13)]]
        z.stift.line(p, ton((178, 128, 82), r(.8, 1.05)), 13)
        for k in range(4, 13, 2):
            s = (k // 2 % 2) * 2 - 1
            w = -pi / 2 + s * r(.4, 1.1)
            weinblatt(z, *p[k], w, r(58, 100), ton((236, 232, 168), r(.72, 1.08)))
            weinblatt(z, *p[k], w - s * .8, r(36, 60), ton((250, 214, 170), r(.8, 1.05)))
    return z


def schnittholz(saat):
    """What the billhook took off: rods across each other, thicker at one end."""
    z = Zelle(saat, (120, 84, 56))
    r = z.r
    for i in range(44):
        f = i / 44
        x = G / 2 + r(-1, 1) * G * .22
        y = G - 16 - r(0, 1) * (1 - .8 * abs(x - G / 2) / (G * .3)) * G * .22 * (.4 + f)
        w = r(-.42, .42) + (pi if i % 2 else 0)
        l = r(200, 330)
        c = ton((206, 146, 96), (.45 + .6 * f) * r(.8, 1.15))
        p = [(x + cos(w) * l * t + 0, min(G - 4, y - abs(sin(w)) * l * t * .7 - 26 * sin(t * pi))) for t in [k / 8 for k in range(9)]]
        for k in range(8):
            z.stift.line([p[k], p[k + 1]], c, round(15 - 9 * k / 8))
        z.stift.ellipse([x - 9, y - 9, x + 9, y + 9], ton((255, 226, 168), .7 + .35 * f))
    return z


if soll("wein"):
    felder = [weinlaub(61, 128, 112), weinlaub(62, 104, 124), weinranken(63), zwei_trauben(64), rebspitzen(65), ackerkraut(66), schnittholz(67), weinlaub(70, 112, 122, True)]
    atlas = Image.new("RGBA", (4 * Z, 2 * Z))
    for i, f in enumerate(felder):
        atlas.paste(f.fertig(), (i % 4 * Z, i // 4 * Z))
    atlas.save(ordner / "wein.png")

# --- Fields of noise. All of them repeat ---------------------------------------------------------
N = 1024
y, x = np.indices((N, N), dtype=np.float32)


def bild(wert):
    return Image.fromarray(np.uint8(np.clip(wert, 0, 255)))


def windbild():
    zufall = np.random.default_rng(433231)

    def wolke(n, m=None):
        m = m or n
        a = zufall.uniform(-1, 1, (m, n)).astype(np.float32)
        u, v = x * n / N, y * m / N
        i, j = u.astype(int), v.astype(int)
        u, v = u - i, v - j
        u, v = u * u * (3 - 2 * u), v * v * (3 - 2 * v)
        return (a[j, i] * (1 - u) + a[j, (i + 1) % n] * u) * (1 - v) + (a[(j + 1) % m, i] * (1 - u) + a[(j + 1) % m, (i + 1) % n] * u) * v

    fein = wolke(192) * .074 + wolke(466) * .056 + wolke(1024) * .06
    wolke(8), wolke(27), wolke(63)
    h = wolke(11) * .5 + wolke(26) * .23 + wolke(65) * .16 + wolke(177) * .09
    bild(np.dstack([.51 + h, .5 + .46 * wolke(8) + .17 * wolke(26), .5 + .23 * wolke(24, 62) + .22 * wolke(45, 99) + .18 * wolke(82, 181), .5 + .32 * wolke(95) + fein * 1.6]) * 255).save(ordner / "windbild.png")


zufall = np.random.default_rng(80317)
fy, fx = np.meshgrid(np.fft.fftfreq(N) * N, np.fft.fftfreq(N) * N, indexing="ij")
frq = np.hypot(fx, fy)


def feld(von, bis, steil=1.6, form=None):
    """Smooth noise without a grid: `von` to `bis` waves on the sheet, as deviations of about one."""
    w = np.fft.fft2(zufall.standard_normal((N, N)))
    f = np.where((frq >= von * .5) & (frq <= bis * 2), np.maximum(frq, 1) ** -steil, 0) * np.exp(-(frq / bis) ** 2) * (1 - np.exp(-(frq / von) ** 4))
    if form is not None:
        f = f * form
    a = np.fft.ifft2(w * f).real
    return (a / a.std()).astype(np.float32)


def stufe(a, b, v):
    t = np.clip((v - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def relief(h, k):
    """Light from the upper left on a height field."""
    return 1 + k * ((h - np.roll(h, (3, 3), (0, 1))) + .5 * (h - np.roll(h, (1, 1), (0, 1))))


def steine(n, unruhe, saat):
    """Cells of a wandering grid: distance to the nearest joint in cells, and the number of the stone."""
    z = np.random.default_rng(saat)
    p = z.uniform(-unruhe, unruhe, (n, n, 2)) + .5
    p[1::2, :, 0] += .5
    u, v = x * n / N, y * n / N
    u, v = u + .09 * feld(4, 24), v + .09 * feld(4, 24)
    i, j = np.floor(u).astype(int), np.floor(v).astype(int)
    a, b, wer = np.full((N, N), 9.), np.full((N, N), 9.), np.zeros((N, N), int)
    for dj in range(-2, 3):
        for di in range(-2, 3):
            q, s = (i + di) % n, (j + dj) % n
            du, dv = abs(i + di + p[s, q, 0] - u), abs(j + dj + p[s, q, 1] - v)
            d = (du ** 2.6 + dv ** 2.6) ** (1 / 2.6)
            neu = d < a
            b = np.where(neu, a, np.minimum(b, d))
            wer = np.where(neu, s * n + q, wer)
            a = np.where(neu, d, a)
    return b - a, wer


def boden_wiese():
    r = Random(4711).uniform
    b = Image.new("RGB", (N, N), (92, 110, 44))
    h = Image.new("L", (N, N), 40)
    st, sh = ImageDraw.Draw(b), ImageDraw.Draw(h)
    dichte = feld(6, 40)
    farben = [(100, 122, 48), (110, 130, 52), (92, 114, 44), (124, 138, 58), (104, 128, 54), (130, 140, 66)]
    n = 30000
    for i in range(n):
        f = i / n
        u, v = r(0, N), r(0, N)
        d = float(dichte[int(v) % N, int(u) % N])
        l = r(16, 34) * (1 + .22 * d)
        s, c = r(-.75, .75) * l, farben[i % 6]
        k = (.74 + .30 * f + .05 * d) * r(.93, 1.07)
        for a in (0, -N if u > N / 2 else N):
            for q in (0, -N if v > N / 2 else N):
                if (a and abs(u + a - N / 2) > N / 2 + 60) or (q and abs(v + q - N / 2) > N / 2 + 60):
                    continue
                p = [(u + a - 2.6, v + q), (u + a + 2.6, v + q), (u + a + s * .5 + 2, v + q - l * .62), (u + a + s, v + q - l), (u + a + s * .5 - 1.2, v + q - l * .6)]
                st.polygon(p, ton(c, k))
                sh.polygon(p, int(70 + 165 * f * r(.7, 1)))
    a = np.asarray(b, dtype=np.float32)
    a = a * (1 + .035 * feld(5, 30))[..., None]
    Image.merge("RGBA", (*bild(a).split(), h)).save(ordner / "wiese.png")


def boden_erde():
    grob, fein = feld(3, 26), feld(40, 260, .7)
    h = .25 * grob * .4 + .10 * fein
    d, wer = steine(56, .42, 5)
    z = np.random.default_rng(9)
    da = z.random(56 * 56)[wer] < .10
    kiesel = np.where(da, stufe(.12, .55, d), 0)
    h2 = h + kiesel * .9
    farbe = np.array((214, 178, 124))[None, None] * (1 + .055 * grob + .035 * fein)[..., None]
    tonung = z.uniform(.82, 1.12, 56 * 56)[wer][..., None] * np.array((206, 186, 154))
    farbe = farbe + (tonung - farbe) * (np.minimum(1, kiesel * 2.2) * .8)[..., None]
    farbe *= relief(h2, .55)[..., None]
    bild(np.dstack([farbe, 255 * np.clip(.35 + .12 * grob + .5 * kiesel, 0, 1)])).save(ordner / "erde.png")


def boden_kies():
    d, wer = steine(30, .44, 21)
    e, klein = steine(74, .44, 22)
    z = np.random.default_rng(23)
    gross = z.random(30 * 30)[wer] < .42
    h = np.where(gross, stufe(.03, .34, d) * .9 + .25, stufe(.05, .5, e) * .42)
    k = np.where(gross, z.uniform(.86, 1.14, 900)[wer], z.uniform(.72, 1.02, 74 * 74)[klein])
    warm = np.where(gross, z.random(900)[wer], z.random(74 * 74)[klein])[..., None]
    farbe = (np.array((148, 142, 146)) * (1 - warm) + np.array((176, 160, 138)) * warm) * k[..., None]
    farbe *= (.52 + .48 * np.minimum(1, h * 2.2))[..., None] * relief(h, .62)[..., None] * (1 + .03 * feld(30, 200, .8))[..., None]
    bild(np.dstack([farbe, 255 * np.clip(h, 0, 1)])).save(ordner / "kies.png")


def boden_pflaster():
    """Broad flagstones, cut by hand and laid close. pflaster: alpha is the height, low in the joints.
    pflasterlage: red and green lead to the middle of the stone (±1 cell), blue is its number, alpha the height, tilt and all."""
    n = 9
    z = np.random.default_rng(57)
    p = z.uniform(-.31, .31, (n, n, 2)) + .5
    p[1::2, :, 0] += .5
    p[:, :, 0] += .18 * np.sin(np.arange(n) * 2.4)[:, None]
    # Straight cuts: only a hair of a tremble.
    u, v = x * n / N + .014 * feld(8, 40), y * n / N + .014 * feld(8, 40)
    i, j = np.floor(u).astype(int), np.floor(v).astype(int)
    ziele = []
    for dj in range(-2, 3):
        for di in range(-2, 3):
            q, s = (i + di) % n, (j + dj) % n
            ziele.append((i + di + p[s, q, 0] - u, j + dj + p[s, q, 1] - v, s * n + q))
    dx, dy, nr = (np.stack(k) for k in zip(*ziele))
    w = dx ** 2 + dy ** 2
    k = np.argmin(w, 0)[None]
    mx, my, wer = (np.take_along_axis(q, k, 0)[0] for q in (dx, dy, nr))
    # The way to each neighbour's border; a soft minimum rounds the corners.
    weit = np.hypot(dx - mx, dy - my)
    rand = np.where(weit > .01, (w - (mx ** 2 + my ** 2)) / (2 * np.maximum(weit, .01)), 9.)
    d = -np.log(np.exp(-rand * 34).sum(0)) / 34
    breite = z.uniform(.010, .030, n * n)[wer]
    fuge = stufe(breite - .010, breite + .024, d + .004 * feld(30, 120))
    # Worn flat, each a little askew, chipped at the edge.
    schief = z.normal(0, 1, (n * n, 2))
    kipp = schief[wer, 0] * mx + schief[wer, 1] * my
    kuppe = stufe(.01, .13, d)
    platt = feld(5, 40, 1.4)
    h = fuge * .62 + .24 * kuppe + .05 * kipp + .020 * platt + .012 * feld(30, 200, 1.)
    farben = np.array([(214, 188, 140), (201, 179, 139), (226, 203, 158), (190, 168, 128), (207, 180, 128), (196, 166, 118), (184, 170, 134), (219, 180, 128)])
    farbe = farben[z.integers(0, 8, n * n)] * z.uniform(.86, 1.10, n * n)[:, None]
    farbe = farbe[wer] * (1 + .055 * platt + .035 * feld(16, 120, 1.) + .02 * feld(80, 300, .5))[..., None]
    farbe = farbe * np.where(feld(3, 14)[..., None] > .7, (.95, .99, .92), 1.)
    # Only a hint of light: the ground shader takes it from the sun and the height in pflasterlage.
    farbe *= (.70 + .32 * kuppe)[..., None] * relief(h, .95)[..., None] ** .3
    farbe = np.array((84, 68, 42)) * (1 - fuge[..., None]) + farbe * fuge[..., None]
    bild(np.dstack([farbe, 255 * np.clip(fuge * (.62 + .38 * kuppe), 0, 1)])).save(ordner / "pflaster.png")
    bild(np.dstack([127.5 + 127.5 * np.clip(mx, -1, 1), 127.5 + 127.5 * np.clip(my, -1, 1), 255 * z.uniform(0, 1, n * n)[wer], 255 * np.clip(h, 0, 1)])).save(ordner / "pflasterlage.png")


def rinde():

    laengs = feld(8, 80, 1.1, np.exp(-(fy / 9.) ** 2))
    quer = feld(20, 160, 1., np.exp(-(fy / 26.) ** 2))
    h = .5 + .20 * laengs + .10 * quer
    riss = stufe(.52, .28, h)
    farbe = np.array((186, 160, 130))[None, None] * (.72 + .42 * np.clip(h, 0, 1.2))[..., None] * relief(h, .9)[..., None]
    farbe *= (1 - .45 * riss)[..., None]
    bild(farbe).save(ordner / "borke.png")


def gestein():
    """Red: broad planes, green: cracks, blue: grain, alpha: lichen."""
    schicht = feld(4, 40, 1.5, np.exp(-(fx / 14.) ** 2))
    grob, fein = feld(3, 30, 1.7), feld(40, 240, .8)
    feld(4, 22, 1.5)  # keeps the row of random numbers
    # Rock breaks along straight joints that meet at corners and peter out.
    r = Random(4417).uniform
    y, x = np.mgrid[0:1024, 0:1024] / 1024
    x, y = x + .009 * grob + .0003 * fein, y + .009 * schicht + .0003 * fein.T
    orte = [((i + r(.08, .92)) / 5, (j + r(.08, .92)) / 5) for i in range(5) for j in range(5)]
    nah = np.full((2, 1024, 1024), 9.)
    wer = np.zeros((2, 1024, 1024), int)
    alle = [(u + i, v + j) for u, v in orte for i in (-1, 0, 1) for j in (-1, 0, 1)]
    for k, (u, v) in enumerate(alle):
        d = (x - u) ** 2 + (y - v) ** 2
        erster, zweiter = d < nah[0], (d >= nah[0]) & (d < nah[1])
        nah[1] = np.where(erster, nah[0], np.where(zweiter, d, nah[1]))
        wer[1] = np.where(erster, wer[0], np.where(zweiter, k, wer[1]))
        nah[0], wer[0] = np.where(erster, d, nah[0]), np.where(erster, k, wer[0])
    p = np.array(alle)[wer]
    kante = (nah[1] - nah[0]) / (2 * np.hypot(*np.moveaxis(p[0] - p[1], -1, 0)) + 1e-9)
    stark = stufe(-.55, .9, feld(3, 9))
    riss = (1 - stufe(.0004, .0012 + .0052 * stark, kante)) * stufe(.06, .4, stark)
    h = .16 * schicht + .14 * grob
    flaeche = .5 * relief(h, 1.6) + .06 * grob
    bild(np.dstack([flaeche, riss, .5 + .16 * fein, .5 + .2 * feld(5, 60, 1.2)]) * 255).save(ordner / "gestein.png")


def gesteinshang():
    """Red and green: which way the rock falls off, at its cracks and planes. A step of 1/16 fills the channel."""
    f, riss = (np.asarray(Image.open(ordner / "gestein.png")).astype(float)[..., i] / 255 for i in (0, 1))
    tief = np.fft.ifft2(np.fft.fft2(riss) * np.exp(-(frq / 190.) ** 2)).real
    hoch = .10 * f - .075 * tief
    sx, sy = ((np.roll(hoch, -1, i) - np.roll(hoch, 1, i)) / 2 for i in (1, 0))
    bild(np.dstack([.5 + 8 * sx, .5 + 8 * sy, .5 + 0 * sx]) * 255).save(ordner / "gesteinshang.png")


def grosse_felder():
    """Red and green: soft drifts for tints, blue: billows for clouds, alpha: fine grain."""
    a, b = feld(2, 26, 1.9), feld(3, 40, 1.7)
    ballen = sum(abs(feld(f, f * 2.5, 1.2)) * k for f, k in [(3, .5), (7, .27), (15, .15), (32, .08)])
    ballen = 1 - ballen / ballen.max() * 1.25
    bild(np.dstack([.5 + .19 * a, .5 + .19 * b, ballen, .5 + .19 * feld(60, 400, .4)]) * 255).save(ordner / "feld.png")


def wellen():
    """Red and green: slope of the water, blue: height, alpha: finer ripples."""
    richtung = .35 + .65 * (fx / np.maximum(frq, 1)) ** 2
    hoch = feld(9, 60, 1.9, richtung)
    sx, sy = (np.roll(hoch, -1, i) - np.roll(hoch, 1, i) for i in (1, 0))
    k = 1 / sx.std()
    bild(np.dstack([.5 + .16 * sx * k, .5 + .16 * sy * k, .5 + .17 * hoch, .5 + .17 * feld(50, 220, 1.)]) * 255).save(ordner / "wellen.png")


# Four independent masks for blossoms, leaf litter and tracks.
def streu():
    r = Random(84063).uniform
    flaechen = [Image.new("L", (1024, 1024)) for _ in range(4)]
    bluete,laub,farbe,spur = [ImageDraw.Draw(b) for b in flaechen]
    for _ in range(86):
        u,v=r(0,1024),r(0,1024)
        for _ in range(17):
            x,y=(u+r(-64,64))%1024,(v+r(-64,64))%1024
            a=r(0,tau)
            s=r(2.,6.)
            for i in range(5):
                p=x+s*cos(a+i*tau/5)
                q=y+s*sin(a+i*tau/5)
                bluete.ellipse((p-s,q-s,p+s,q+s),int(r(150,255)))
            bluete.ellipse((x-s*.5,y-s*.5,x+s*.5,y+s*.5),108)
    for _ in range(1950):
        x,y,a,s=r(0,1024),r(0,1024),r(0,tau),r(4,17)
        u,v=cos(a)*s,sin(a)*s
        p=[(x+u*i-v*j,y+v*i+u*j) for i,j in [(-1,0),(-.58,.44),(.11,.59),(.74,.27),(1,0),(.18,-.53),(-.57,-.36)]]
        for dx in (0,-1024 if x>512 else 1024):
            for dy in (0,-1024 if y>512 else 1024):
                if not (-18<x+dx<1042 and -18<y+dy<1042): continue
                q=[(a+dx,b+dy) for a,b in p]
                laub.polygon(q,244)
                farbe.polygon(q,int(r(36,238)))
                farbe.line((x+dx-u,y+dy-v,x+dx+u*.72,y+dy+v*.72),255,1)
    # Two boot trails at 128 texels per metre, with a separate heel and sole.
    for spurmitte,richtung in [(464,1),(560,-1)]:
        for i in range(16):
            fuss=1 if i%2 else -1
            x=32+64*i+r(-5,5)
            y=spurmitte+fuss*12+sin(i*tau/16)*14+r(-4,4)
            winkel=fuss*r(.04,.21)
            u,v=richtung*cos(winkel),sin(winkel)
            druck=int(r(138,246))
            for b,l,w in [(-11,6,6),(6,11,7)]:
                p,q=x+u*b,y+v*b
                spur.polygon([(p+u*l*cos(t)-v*w*sin(t),q+v*l*cos(t)+u*w*sin(t)) for t in (tau*j/12 for j in range(12))],druck)
    Image.merge("RGBA",flaechen).save(ordner/"streu.png")

for name, mach in [
    ("windbild", windbild), ("wiese", boden_wiese), ("erde", boden_erde), ("kies", boden_kies), ("pflaster", boden_pflaster),
    ("borke", rinde), ("gestein", gestein), ("gesteinshang", gesteinshang), ("feld", grosse_felder), ("wellen", wellen), ("streu", streu),
]:
    if soll(name):
        mach()
