#!/usr/bin/env python3
"""Zimmert das Fenster, aus dem Wendelin beim Start schaut, und die Gans davor:  vogtfenster.py      (numpy, scipy, Pillow)
Schreibt godot/bilder/fenster.webp, laden.webp (ein Fensterladen), gans.webp, gans_schnabel.webp und rede.webp."""
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy.ndimage import distance_transform_edt as weg, gaussian_filter as weich

GODOT = Path(__file__).resolve().parents[1] / 'godot'
S = 2
LICHT = np.array([.55, -.60, .58]) / np.linalg.norm([.55, -.60, .58])


def farbe(*c):
    return np.array(c, np.float32)


def stufe(a, e, x):
    t = np.clip((x - a) / (e - a), 0, 1)
    return t * t * (3 - 2 * t)


class Blatt:
    def __init__(self, b, h):
        self.b, self.h = b * S, h * S
        self.Y, self.X = np.mgrid[0:self.h, 0:self.b].astype(np.float32) / S
        self.farbe = np.zeros((self.h, self.b, 3), np.float32)
        self.hoch = np.zeros((self.h, self.b), np.float32)
        self.glanz = np.zeros((self.h, self.b), np.float32)
        self.da = np.zeros((self.h, self.b), np.float32)
        self.schatten = np.ones((self.h, self.b), np.float32)

    def rausch(self, sx, sy, saat):
        r = weich(np.random.default_rng(saat).standard_normal((self.h, self.b)).astype(np.float32), (sy * S, sx * S), mode='wrap')
        return r / r.std()

    def maske(self, malen):
        m = Image.new('L', (self.b, self.h))
        malen(ImageDraw.Draw(m))
        return np.asarray(m) > 127

    def eiche(self, laengs, saat, hell=1.0):
        lang, quer = (self.Y, self.X) if laengs else (self.X, self.Y)
        a = (3, 90) if laengs else (90, 3)
        zug = self.rausch(*((14, 160) if laengs else (160, 14)), saat) * 7
        ring = np.sin((quer + zug) * .55)
        faser = self.rausch(*((.6, 34) if laengs else (34, .6)), saat + 1)
        k = np.clip(.5 + .2 * ring + .13 * faser + .08 * self.rausch(40, 40, saat + 2), 0, 1)[..., None]
        return (farbe(.20, .095, .040) * (1 - k) + farbe(.56, .32, .145) * k) * hell, .5 * ring + .5 * faser

    def lege(self, maske, farbe, form, glanz=.15, wurf=5):
        """Legt ein Stück auf das, was schon da ist, mit weichem Schatten darunter."""
        m = weich(maske.astype(np.float32), .6 * S)
        s = weich(np.roll(maske, (int(wurf * S), int(-wurf * .7 * S)), (0, 1)).astype(np.float32), wurf * .8 * S)
        self.schatten *= 1 - .6 * s * (1 - m)
        self.schatten = self.schatten * (1 - m) + m
        self.farbe = self.farbe * (1 - m[..., None]) + farbe * m[..., None]
        self.hoch = self.hoch * (1 - m) + (form + wurf) * m
        self.glanz = self.glanz * (1 - m) + glanz * m
        self.da = np.maximum(self.da, m)

    def kante(self, maske, breit, hoch):
        k = np.clip(weg(maske) / S / breit, 0, 1)
        return hoch * np.sqrt(np.clip(1 - (1 - k) ** 2, 0, 1))

    def fertig(self, name, sanft=.6, streu=0.0, q=90):
        gy, gx = np.gradient(weich(self.hoch, sanft * S), 1 / S)
        n = np.stack([-gx * .6, -gy * .6, np.ones_like(gx)], -1)
        n /= np.linalg.norm(n, axis=-1, keepdims=True)
        d = np.clip(n @ LICHT, 0, 1)
        d = d * (1 - streu) + streu * np.clip(.5 + .5 * (n @ LICHT), 0, 1)
        halb = LICHT + [0, 0, 1]
        g = np.clip(n @ (halb / np.linalg.norm(halb)), 0, 1)
        himmel = farbe(.38, .42, .50) * (.72 - .40 * n[..., 1:2]) + farbe(.22, .12, .05) * np.clip(n[..., 1:2], 0, 1)
        o = self.farbe * (himmel + farbe(1.75, 1.35, .85) * d[..., None]) * self.schatten[..., None]
        o += farbe(1.6, 1.25, .8) * (self.glanz * g ** (8 + 50 * self.glanz))[..., None] * self.schatten[..., None]
        o = np.sqrt(np.clip(o / (1 + .3 * o), 0, 1))
        r = np.dstack([o, np.clip(self.da, 0, 1)])
        klein = [Image.fromarray((r[..., i] * 255).astype(np.uint8)).resize((self.b // S, self.h // S), Image.LANCZOS) for i in range(4)]
        Image.merge('RGBA', klein).save(GODOT / f'bilder/{name}.webp', quality=q, method=6)
        print(name, (GODOT / f'bilder/{name}.webp').stat().st_size // 1024, 'kB')


def eisen(b, maske, saat=5):
    b.lege(maske, farbe(.10, .095, .10) * (1 + .22 * b.rausch(3, 3, saat))[..., None], b.kante(maske, 3, 4) + .3 * b.rausch(2, 2, saat + 1), .45, 3)


def naegel(b, orte, r=5.5):
    for x, y in orte:
        q = np.hypot(b.X - x, b.Y - y) / r
        b.lege(q < 1, farbe(.13, .12, .125), 5 * np.sqrt(np.clip(1 - q * q, 0, 1)), .6, 2)


# Der Rahmen: 600 x 720, das Loch 460 x 560 ab (70, 74).
f = Blatt(600, 720)
hinten = f.maske(lambda z: z.rounded_rectangle([30 * S, 34 * S, 570 * S, 690 * S], 6 * S, fill=255))
loch = f.maske(lambda z: (z.rectangle([70 * S, 130 * S, 530 * S, 634 * S], fill=255), z.pieslice([70 * S, 74 * S, 530 * S, 186 * S], 180, 360, fill=255)))
for i, (teil, laengs) in enumerate([(lambda z: z.rectangle([34 * S, 40 * S, 96 * S, 660 * S], fill=255), True), (lambda z: z.rectangle([504 * S, 40 * S, 566 * S, 660 * S], fill=255), True)]):
    m = f.maske(teil) & ~loch
    c, r = f.eiche(laengs, 10 + 5 * i)
    f.lege(m, c, f.kante(m, 9, 8) + r, .14, 4)
oben = f.maske(lambda z: z.polygon([(12 * S, 60 * S), (60 * S, 24 * S), (300 * S, 8 * S), (540 * S, 24 * S), (588 * S, 60 * S), (580 * S, 128 * S), (20 * S, 128 * S)], fill=255)) & ~loch
c, r = f.eiche(False, 31)
f.lege(oben, c, f.kante(oben, 10, 10) + r, .14, 7)
# Kerbschnitt über dem Bogen: eine Sonne und Zacken.
z0 = f.maske(lambda z: [z.pieslice([(300 - 30) * S, (52 - 30) * S, (300 + 30) * S, (52 + 30) * S], a, a + 14, fill=255) for a in range(180, 360, 26)] and None)
f.hoch -= 5 * weich(z0.astype(np.float32), 1.2 * S)
f.schatten *= 1 - .45 * weich(z0.astype(np.float32), .8 * S)
for seite in (-1, 1):
    for k in range(6):
        x, y = 300 + seite * (66 + 33 * k), 46 + 2.1 * k
        k0 = f.maske(lambda z: z.polygon([((x - 11) * S, (y + 11) * S), (x * S, (y - 12) * S), ((x + 11) * S, (y + 11) * S)], fill=255))
        f.hoch -= np.clip(weg(k0) / S, 0, 6) * 1.1
        f.schatten *= 1 - .35 * weich(k0.astype(np.float32), .8 * S)
bank = f.maske(lambda z: z.rounded_rectangle([4 * S, 632 * S, 596 * S, 700 * S], 9 * S, fill=255))
c, r = f.eiche(False, 47, 1.12)
f.lege(bank, c, f.kante(bank, 12, 13) + r, .16, 8)
naegel(f, [(65, 160), (65, 600), (535, 160), (535, 600), (40, 92), (560, 92), (40, 666), (560, 666)])
f.da *= 1 - weich(loch.astype(np.float32), .5 * S) * (f.Y < 632)
f.fertig('fenster')

# Ein Laden: drei Bretter, zwei Leisten, ein Herz.
l = Blatt(240, 580)
herz = l.maske(lambda z: (z.ellipse([90 * S, 120 * S, 123 * S, 153 * S], fill=255), z.ellipse([117 * S, 120 * S, 150 * S, 153 * S], fill=255), z.polygon([(92.5 * S, 144 * S), (147.5 * S, 144 * S), (120 * S, 178 * S)], fill=255)))
alles = l.maske(lambda z: z.polygon([(4 * S, 52 * S), (236 * S, 6 * S), (236 * S, 574 * S), (4 * S, 574 * S)], fill=255))
for k in range(3):
    m = l.maske(lambda z: z.rectangle([(4 + 78 * k) * S, 0, (4 + 78 * k + 75) * S, 580 * S], fill=255)) & alles & ~herz
    c, r = l.eiche(True, 60 + 4 * k)
    ab = stufe(1.0, 2.0, l.rausch(5, 40, 70 + k) + .4 * r)[..., None]
    blau = farbe(.055, .155, .36) * (1 + .12 * l.rausch(2, 50, 80 + k) + .06 * (k - 1))[..., None]
    l.lege(m, blau * (1 - ab) + c * .8 * ab, l.kante(m, 5, 5) + .8 * r, .16, 3)
for y in (86, 470):
    m = l.maske(lambda z: z.rectangle([10 * S, y * S, 230 * S, (y + 44) * S], fill=255))
    c, r = l.eiche(False, 90 + y)
    l.lege(m, farbe(.06, .165, .38) * (1 + .1 * l.rausch(50, 2, y))[..., None] * .92, l.kante(m, 5, 6) + .6 * r, .16, 4)
    band = l.maske(lambda z: (z.rectangle([0, (y + 14) * S, 150 * S, (y + 30) * S], fill=255), z.polygon([(150 * S, (y + 6) * S), (182 * S, (y + 22) * S), (150 * S, (y + 38) * S)], fill=255)))
    eisen(l, band, 100 + y)
    naegel(l, [(24, y + 22), (80, y + 22), (136, y + 22)], 4.5)
l.da *= 1 - weich(herz.astype(np.float32), .4 * S)
l.fertig('laden')


# Die Gans: Hals, Kopf, oberer Schnabel. Schaut nach links, und zwar unwirsch.
def wulst(b, punkte):
    """Größte Höhe über runden Gliedern (x, y, Radius), dicht aneinander gesetzt."""
    p = np.array(punkte, float)
    t = np.linspace(0, len(p) - 1, 90)
    from scipy.interpolate import CubicSpline
    q = CubicSpline(np.arange(len(p)), p)(t)
    o = np.full((b.h, b.b), -99., np.float32)
    for x, y, r in q:
        o = np.maximum(o, r * r - (b.X - x) ** 2 - (b.Y - y) ** 2)
    return np.sqrt(np.clip(o, 0, None))


g = Blatt(320, 460)
hals = wulst(g, [(215, 520, 92), (222, 430, 70), (228, 340, 47), (222, 240, 39), (196, 160, 40), (165, 122, 44)])
kopf = wulst(g, [(182, 116, 46), (160, 112, 47), (132, 116, 37)])
koerper = np.maximum(hals, kopf)
koerper = weich(koerper, 2.5 * S)
m = np.maximum(hals, kopf) > 2
feder = g.rausch(1.2, 7, 3) * .5 + g.rausch(3, 14, 4) * .5
reihe = np.sin(g.Y * .30 + 1.6 * np.sin(g.X * .16)) * stufe(180, 330, g.Y)
weissm = farbe(.86, .85, .82) * (1 + .035 * feder + .05 * reihe)[..., None] * (1 - .10 * stufe(300, 460, g.Y))[..., None]
schnabel = wulst(g, [(122, 116, 30), (92, 124, 21), (62, 133, 13), (40, 138, 7)])
unten = g.Y > 134 + .10 * (g.X - 60)
s = np.where(unten, 0, schnabel)
mb = s > 1.5
g.lege(mb, farbe(.93, .33, .045) * (1 + .05 * g.rausch(6, 3, 7))[..., None], weich(s, 1.2 * S) * .9, .35, 2)
nase = np.hypot((g.X - 88) / 6, (g.Y - 119) / 2.6) < 1
g.schatten *= 1 - .7 * weich(nase.astype(np.float32), 1 * S)
g.lege(m & ~(mb & (g.X < 116)), weissm, koerper * .85 + .9 * feder + 1.4 * reihe, .05, 3)
g.lege(np.hypot((g.X - 146) / 11.5, (g.Y - 101) / 11) < 1, farbe(.95, .42, .06), 3 * np.sqrt(np.clip(1 - np.hypot((g.X - 146) / 11.5, (g.Y - 101) / 11) ** 2, 0, 1)), .2, 1)
auge = np.hypot(g.X - 145, g.Y - 102) / 7.5
g.lege(auge < 1, farbe(.012, .014, .02), 5 * np.sqrt(np.clip(1 - auge ** 2, 0, 1)), .95, 1)
# Das Lid hängt schräg: sie hat Besseres vor.
lid = g.maske(lambda z: z.polygon([(128 * S, 84 * S), (164 * S, 82 * S), (162 * S, 95 * S), (131 * S, 102 * S)], fill=255))
g.lege(lid, farbe(.80, .78, .74), g.kante(lid, 5, 5) + 34, .05, 2)
g.fertig('gans', 1.0, .55)

u = Blatt(320, 460)
s = np.where(u.Y < 131 + .10 * (u.X - 60), 0, wulst(u, [(124, 122, 25), (92, 128, 18), (64, 135, 11), (46, 139, 6)]))
u.lege(s > 1.5, farbe(.78, .235, .03), weich(s, 1.2 * S) * .9, .3, 2)
u.fertig('gans_schnabel', 1.0, .4)

# Was von der Rede übrig ist.
r = Blatt(300, 190)
rand = 5 * r.rausch(5, 5, 1) + 3 * r.rausch(1.5, 1.5, 2)
m = (r.X > 12 + rand * .5) & (r.X < 286 + rand * .4) & (r.Y > 12 + rand * .4) & (r.Y < 176 + rand * .5)
for x, y, q in [(286, 30, 44), (300, 92, 52), (262, 150, 40), (226, 182, 30)]:
    m &= np.hypot(r.X - x, r.Y - y) > q
schrift = Image.new('L', (r.b, r.h))
z = ImageDraw.Draw(schrift)
ft = ImageFont.truetype(str(GODOT / 'tafel/schrift/Alegreya.ttf'), 27 * S)
for k, t in enumerate(['Hochverehrte Herrschaft,', 'an diesem herrlichen Morgen', 'möchte ich in aller Kürze', '(47 Seiten) darlegen, wie']):
    z.text((26 * S, (22 + 35 * k) * S), t, font=ft, fill=255)
tinte = weich(np.asarray(schrift).astype(np.float32) / 255, .35 * S)[..., None] * .82
papier = farbe(.80, .66, .42) * (1 + .06 * r.rausch(20, 20, 5) + .03 * r.rausch(2, 2, 6))[..., None]
am = np.exp(-weg(m) / S / 7)[..., None]
papier = papier * (1 - .35 * am)
r.lege(m, papier * (1 - tinte) + farbe(.10, .045, .02) * tinte, 6 * np.sin(r.X * .035 + .4) + 2.5 * np.sin(r.Y * .06 + r.X * .012) + .25 * r.rausch(1.5, 1.5, 9), .04, 2)
r.fertig('rede', .8, .3)
