"""Small loads with bevels, bindings and shaded facets."""

from math import cos, sin, tau

import numpy as np

from geraete import EISEN, HELL, HOLZ, RINDE, SEIL, STAHL, Werk, X, Y, Z
from glb import Datei

LEINEN = (210, 189, 145)
GOLD = (219, 164, 59)
BLAU = (49, 95, 124)
ROT = (153, 53, 40)
GRUEN = (82, 124, 48)


def profil(w, farbe, *ringe, n=12):
    for (a, r), (b, s) in zip(ringe, ringe[1:]):
        w.stab(a * Y, b * Y, r, farbe, s, n, False)
    for (h, r), seite in [(ringe[0], 1), (ringe[-1], -1)]:
        w.flaeche(
            [h * Y + r * (X * cos(i * tau / n) + seite * Z * sin(i * tau / n)) for i in range(n)], farbe
        )


def kantig(w, p, m, farbe, k):
    x, y, z = np.array(m) * 0.5

    def rand(h, d):
        return [p + np.array([a * (x - d), h, b * (z - d)]) for a, b in [(1, 1), (1, -1), (-1, -1), (-1, 1)]]

    ringe = [rand(-y, k), rand(-y + k, 0), rand(y - k, 0), rand(y, k)]
    w.flaeche(ringe[0][::-1], farbe)
    for j, (a, b) in enumerate(zip(ringe, ringe[1:])):
        for i in range(4):
            w.flaeche([a[i - 1], a[i], b[i], b[i - 1]], farbe, (0.84, 1, 1.15)[j])
    w.flaeche(ringe[-1], farbe)


def ware(w):
    name = w.name
    if name == "stein":
        kantig(w, 0 * Y, [0.46, 0.236, 0.319], (149, 143, 128), 0.022)
        for i in range(10):
            p = np.array([0.152 - 0.036 * i, 0.033 + 0.124 * sin(7 * i) ** 2, 0.16])
            w.flaeche([p, p + 0.023 * X + 0.009 * Y, p + 0.015 * X + 0.002 * Y], (101, 94, 83))
    if name == "korn":
        profil(w, GOLD, (0, 0.148), (0.19, 0.084), (0.372, 0.135))
        for i in range(13):
            v = X * cos(i * tau / 13) + Z * sin(i * tau / 13)
            p = 0.36 * Y + 0.112 * v
            q = p + (0.08 + 0.041 * sin(i * 8) ** 2) * Y + 0.044 * v
            w.stab(0.145 * v, p, 0.015, HELL, 0.009, 4, False)
            w.stab(p, q, 0.017, (237, 182, 57), 0.036, 5, False)
            w.stab(q, q + 0.051 * Y + 0.02 * v, 0.036, GOLD, 0.001, 5, False)
        w.stab(0.161 * Y, 0.213 * Y, 0.103, RINDE, n=10, schnitt=False)
    if name in ("mehl", "salz"):
        salz = name == "salz"
        farbe = (216, 218, 191) if salz else LEINEN
        profil(
            w,
            farbe,
            (0, 0.127),
            (0.083, 0.175),
            (0.263, 0.16),
            (0.336, 0.092),
            (0.374, 0.054),
            (0.449, 0.099),
        )
        w.stab(0.357 * Y, 0.386 * Y, 0.071, HOLZ, n=10)
        w.stab(0.081 * Y, 0.111 * Y, 0.177, BLAU if salz else ROT, 0.175, 12, False)
        for i in range(-1, 2):
            w.stab(0.376 * Y, 0.264 * Y + i * 0.046 * X + 0.155 * Z, 0.007, SEIL, n=5)
        if salz:
            w.p = np.array(w.p) * 0.84
    if name in ("fass", "salzfisch", "wein"):
        farbe = {"fass": HOLZ, "salzfisch": HELL, "wein": (102, 51, 31)}[name]
        profil(w, farbe, (0, 0.14), (0.101, 0.16), (0.219, 0.168), (0.35, 0.16), (0.446, 0.14), n=14)
        for h, r in [(0.016, 0.148), (0.126, 0.166), (0.302, 0.166), (0.408, 0.148)]:
            w.stab(h * Y, (h + 0.024) * Y, r, EISEN, n=14, schnitt=False)
        w.stab(0.445 * Y, 0.453 * Y, 0.123, HELL if name == "fass" else HOLZ, n=14)
        for i in [-2, -1, 0, 1, 2]:
            w.brett(0.454 * Y + i * 0.04 * X, [0.003, 0.002, 0.24 - 0.016 * i * i], RINDE)
        if name == "salzfisch":
            w.rund(0.22 * Y + 0.171 * Z, [0.09, 0.038, 0.007], STAHL, 6)
            w.flaeche(
                [
                    -0.064 * X + 0.22 * Y + 0.175 * Z,
                    -0.111 * X + 0.184 * Y + 0.175 * Z,
                    -0.111 * X + 0.254 * Y + 0.175 * Z,
                ],
                STAHL,
            )
        else:
            w.stab(0.215 * Y + 0.145 * Z, 0.215 * Y + 0.184 * Z, 0.031, SEIL, n=7)
            if name == "wein":
                w.stab(0.192 * Y, 0.248 * Y, 0.17, ROT, n=14, schnitt=False)
    if name in ("korb_brot", "kohl", "kohle"):
        profil(w, HOLZ, (0, 0.151), (0.24, 0.213))
        for i in range(6):
            w.stab(
                (0.013 + i * 0.042) * Y,
                (0.027 + i * 0.042) * Y,
                0.162 + 0.0108 * i,
                SEIL,
                n=12,
                schnitt=False,
            )
        w.stab(0.233 * Y, 0.257 * Y, 0.221, HELL, n=12, schnitt=False)
        for i in range(4):
            p = 0.252 * Y + (0.097 if i % 2 else -0.097) * X + (0.088 if i < 2 else -0.088) * Z
            if name == "kohle":
                for j in range(2):
                    kantig(
                        w,
                        p + j * (0.074 * Y - 0.4 * (p - 0.252 * Y)),
                        [0.158, 0.156 + 0.018 * sin(i), 0.159],
                        (51 + 5 * i, 47 + 4 * i, 46 + 4 * i),
                        0.037,
                    )
            elif name == "korb_brot":
                w.rund(p, [0.103, 0.076, 0.084], (211, 132 + i * 6, 48), 6)
                for s in (-1, 1):
                    q = p + 0.076 * Y + 0.023 * s * X
                    w.flaeche([q - 0.025 * Z, q - 0.005 * X, q + 0.025 * Z, q + 0.005 * X], (153, 75, 29))
            else:
                w.rund(p, [0.102, 0.097, 0.106], (94 + i * 11, 136 + i * 8, 49), 6)
                for s in [-1, 1]:
                    w.flaeche(
                        [p + 0.112 * s * Z, p + 0.089 * Y + 0.077 * X, p + 0.099 * Y - 0.062 * X], GRUEN
                    )
    if name in ("wolle", "tuch", "eisen", "waffen"):
        if name == "eisen":
            for j in range(3):
                for i in range(3 - j):
                    kantig(
                        w, 0.091 * j * Y + (i - 1 + 0.5 * j) * Z * 0.113, [0.41, 0.09, 0.112], EISEN, 0.014
                    )
        if name == "tuch":
            for i, farbe in enumerate([ROT, BLAU, GOLD, GRUEN]):
                kantig(w, 0.067 * i * Y, [0.432, 0.067, 0.267], farbe, 0.019)
                w.brett(0.067 * i * Y + 0.134 * Z, [0.41, 0.009, 0.004], LEINEN)
        if name == "wolle":
            for i in range(6):
                w.rund(
                    (i // 3) * 0.131 * Y + (i % 3 - 1) * 0.112 * Z, [0.215, 0.103, 0.08], (219, 201, 165), 7
                )
        if name == "waffen":
            for i in range(5):
                p = (i // 3) * 0.068 * Y + (i % 3 - 1 + 0.5 * (i // 3)) * 0.089 * Z
                w.stab(p - 0.231 * X, p - 0.108 * X, 0.024, RINDE, n=6)
                w.brett(p - 0.114 * X, [0.023, 0.041, 0.088], HELL)
                w.stab(p - 0.11 * X, p + 0.183 * X, 0.046, STAHL, 0.031, 4)
                w.stab(p + 0.183 * X, p + 0.256 * X, 0.031, EISEN, 0.001, 4)
        p = np.array(w.p)
        for s in [-1, 1]:
            w.brett(
                0.081 * s * X + 0.5 * (p.max(0) + p.min(0)), [0.019, *((np.ptp(p, axis=0) + 0.004)[1:])], SEIL
            )
    if name == "werkzeug":
        for s in [-1, 1]:
            w.brett(0.197 * s * X, [0.029, 0.208, 0.31], RINDE)
            for i in [-1, 0, 1]:
                w.brett(0.145 * s * Z + 0.068 * i * Y, [0.395, 0.064, 0.023], HOLZ)
        w.brett(-0.099 * Y, [0.39, 0.022, 0.28], RINDE)
        for i in range(5):
            p = (i - 2) * 0.091 * X + 0.219 * Y + 0.076 * sin(i * 13.8) * Z
            w.stab(0.32 * p - 0.091 * Y, p, 0.022, HELL, n=7)
            if i % 2 == 0:
                kantig(w, p, [0.066, 0.072, 0.155], EISEN, 0.011)
            else:
                w.stab(p - 0.02 * Y, p + 0.125 * Y, 0.018, STAHL, 0.009, 5)


def waren():
    d = Datei()
    d.d["materials"].append(
        dict(
            name="Markt", doubleSided=True, pbrMetallicRoughness=dict(metallicFactor=0, roughnessFactor=0.88)
        )
    )
    for name in "stein korn mehl korb_brot kohl salzfisch fass wolle eisen werkzeug waffen salz tuch wein kohle".split():
        w = Werk(d, name)
        ware(w)
        p = np.array(w.p, dtype=float)
        w.p = p - p.min(0) - 0.5 * np.ptp(p, axis=0) * [1, 0, 1]
        assert len(w.i) <= 1500 and 0.36 <= np.ptp(p, axis=0).max() <= 0.55, (
            name,
            len(w.i) // 3,
            np.ptp(p, axis=0),
        )
        w.fertig()
    d.schreiben("waren.glb")
