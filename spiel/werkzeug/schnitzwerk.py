"""Womit vogtfenster.py und buchsiegel.py malen: ein Blatt aus Farbe, Höhe und Glanz, auf das Holz, Eisen und Leder gelegt wird. Das Licht kommt von rechts oben."""
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw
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
        # Coarse noise is made small and drawn up, that is many times faster.
        ky, kx = max(1, int(sy * S / 6)), max(1, int(sx * S / 6))
        h, b = -(-self.h // ky), -(-self.b // kx)
        r = weich(np.random.default_rng(saat).standard_normal((h, b)).astype(np.float32), (sy * S / ky, sx * S / kx), mode='wrap')
        if ky * kx > 1:
            r = np.asarray(Image.fromarray(r).resize((self.b, self.h), Image.BICUBIC))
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
