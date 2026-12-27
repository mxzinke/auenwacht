"""Loads one person can carry: baskets, sacks, barrels and bundles."""

from math import cos, pi, sin, tau

import numpy as np

from geraete import BLAU, GOLD, LEDER, ROT, _aussen, aehren, ballen, fisch, flechtkorb, gurt, kipp, kohlkopf, laib, niete, schnur, schwertklinge, viereck
from glb import Datei
from werk import EISEN, HELL, HOLZ, LEINEN, MESSING, RINDE, SEIL, STAHL, Werk, X, Y, Z, eins, rauschen


def sack(w, ringe, farbe, zipfel=0.03, n=18, streifen=None, saat=0.0):
    """Linen filled from within: folds at the neck, a soft belly, two corners at the foot."""
    streifen = streifen or {}
    g = []
    for y, r, falte in ringe:
        reihe = []
        for i in range(n):
            a = tau * i / n
            k = 1 + falte * (sin(6 * a + saat) + 0.5 * sin(11 * a + 2 * saat)) + 0.03 * sin(3 * a + 9 * y + saat)
            # The seams end in two tips.
            ecke = max(abs(cos(a)) - 0.8, 0) * 5
            tief = np.exp(-((y / 0.045) ** 2))
            p = r * k + zipfel * ecke * tief
            reihe.append([p * cos(a), y + 0.012 * ecke * tief + 0.006 * sin(2 * a + saat) * (y > 0.02), p * sin(a) * 0.96])
        g.append(reihe)
    farben = np.array([streifen.get(i, farbe) for i in range(len(ringe))], dtype=float)
    w.haut(g, farben, "leinen", um=5)
    w.deckel(g[0][::-1], farbe, "leinen", -Y, 5)
    return np.array(g)


def fass(w, farbe, hoch, bauch, rand, n=15, deckel=True, eisen=EISEN, liegt=False):
    """Staves that swell to the middle, hoops, and a head sunk below the chimes."""
    q = [(t * hoch, rand + (bauch - rand) * sin(pi * t) ** 0.85) for t in (0, 0.2, 0.5, 0.8, 1)]
    w.profil(farbe, *q, n=n, stoff="dauben", um=4)
    dunkel = tuple(0.62 * np.array(farbe))
    tief = 0.93 if deckel else 0.5
    r = rand + (bauch - rand) * sin(pi * tief) ** 0.85 - 0.012
    innen = w.profil(dunkel, (tief * hoch, r), (hoch, rand - 0.012), n=n, stoff="dauben", um=4, innen=True)
    kreis = [np.array([cos(-tau * i / n), 0, sin(-tau * i / n)]) for i in range(n)]
    w.haut([[hoch * Y + s * k for k in kreis] for s in (rand, rand - 0.012)], HELL, "holz", normale=np.tile(Y, (2, n + 1, 1)))
    if deckel:
        w.deckel(innen[0][::-1], farbe, "dauben", Y, 3.4, X)
    # The other head: one sees it on the shoulder and where a barrel lies.
    t = 0.07 if liegt else 0.0
    r = rand + (bauch - rand) * sin(pi * t) ** 0.85 - 0.012 * liegt
    if liegt:
        w.profil(dunkel, (0, rand - 0.012), (t * hoch, r), n=n, stoff="dauben", um=4, innen=True)
        w.haut([[s * k for k in kreis] for s in (rand - 0.012, rand)], HELL, "holz", normale=np.tile(-Y, (2, n + 1, 1)))
    w.deckel([t * hoch * Y + r * k for k in kreis], farbe, "dauben", -Y, 3.4, X)
    for t in (0.055, 0.25, 0.75, 0.945):
        a, b = (rand + (bauch - rand) * sin(pi * min(1, max(0, t + s * 0.027))) ** 0.85 for s in (-1, 1))
        w.band(t * hoch * Y, a + 0.001, 0.025, eisen, b + 0.001, n=n)


def ware(w):
    name = w.name
    if name == "stein":
        # Three hewn blocks from one quarry, none like the other.
        for m, mass, a, farbe, n in (
            ([-0.092, 0.116, 0], [0.268, 0.232, 0.314], 0.03, (162, 154, 137), 5),
            ([0.137, 0.094, 0.066], [0.178, 0.188, 0.172], -0.09, (147, 142, 130), 4),
            ([0.134, 0.078, -0.09], [0.182, 0.156, 0.128], 0.12, (172, 161, 138), 4),
        ):
            w.kissen(m, mass, farbe, "stein", n, 12, beule=0.05, dreh=kipp(Y, a))
    if name == "korn":
        ringe = [(0, 0.15), (0.03, 0.143), (0.12, 0.103), (0.185, 0.083), (0.24, 0.092), (0.335, 0.134)]

        def halme(g):
            a = np.arange(g.shape[1])
            k = 1 + 0.05 * np.sin(a * 2.4) * abs(g[..., 1:2].mean(1) - 0.19) / 0.19
            return g * np.stack([k, np.ones_like(k), k], 2)

        w.profil((236, 180, 74), *ringe, n=12, stoff="stroh", um=3, form=halme)
        w.deckel([0.004 * Y + 0.147 * (cos(a) * X + sin(a) * Z) for a in np.linspace(0, tau, 12, False)], (212, 160, 70), "stroh", -Y, 5)
        w.profil((168, 120, 50), (0.335, 0.134), (0.352, 0.08), (0.36, 0), n=10, stoff="aehre")
        for i in range(17):
            q = np.sqrt((i + 0.7) / 17)
            v = X * cos(i * 2.4) + Z * sin(i * 2.4)
            p = (0.318 + 0.03 * (1 - q)) * Y + 0.118 * q * v
            c = (236 + int(9 * sin(i * 5)), 187 + int(14 * sin(i * 5)), 84)
            aehren(w, p, (1.15 - 0.5 * q) * Y + (0.12 + 0.4 * q * q) * v + 0.12 * sin(i * 7) * np.cross(Y, v), 0.092 + 0.012 * sin(i * 3), 0.0135, c, n=4, grannen=q > 0.7)
        for h in (0.176, 0.193):
            w.reif(h * Y, 0.084, 0.0095, (196, 145, 66), "seil", n=12, m=5)
        w.rohr([0.184 * Y + 0.09 * Z, 0.2 * Y + 0.12 * Z + 0.02 * X, 0.15 * Y + 0.13 * Z + 0.045 * X], [0.009, 0.008, 0.005], (196, 145, 66), "seil", 5)
        for i in range(5):
            v = X * cos(i * 1.31 + 0.4) + Z * sin(i * 1.31 + 0.4)
            w.rohr([0.16 * Y + 0.09 * v, 0.07 * Y + 0.128 * v, 0.004 * Y + (0.152 + 0.008 * sin(i * 4)) * v], 0.004, (228, 184, 98), "stroh", 3, enden=False)
    if name == "mehl":
        g = sack(
            w,
            [(0, 0.118, 0), (0.024, 0.152, 0), (0.08, 0.172, 0), (0.104, 0.175, 0), (0.114, 0.1752, 0), (0.138, 0.1755, 0), (0.148, 0.1755, 0.004), (0.225, 0.168, 0.008), (0.292, 0.138, 0.03), (0.334, 0.088, 0.09), (0.36, 0.053, 0.13), (0.385, 0.061, 0.14), (0.42, 0.084, 0.13), (0.437, 0.092, 0.11), (0.43, 0.07, 0.1)],
            (222, 206, 170),
            streifen={4: ROT, 5: ROT},
        )
        w.deckel(g[-1], (188, 166, 126), "leinen", Y, 5)
        for h in (0.354, 0.367):
            w.reif(h * Y, 0.0565, 0.0085, SEIL, n=12)
        for s in (-1, 1):
            w.rohr([0.36 * Y + 0.06 * Z, 0.35 * Y + 0.085 * Z + 0.02 * s * X, 0.29 * Y + (0.148 + 0.01 * s) * Z + 0.032 * s * X], [0.0075, 0.007, 0.005], SEIL, n=5)
    if name == "salz":
        weiss = (226, 228, 224)
        g = sack(
            w,
            [(0, 0.108, 0), (0.022, 0.138, 0), (0.07, 0.156, 0), (0.09, 0.158, 0), (0.098, 0.1582, 0), (0.12, 0.1585, 0), (0.128, 0.158, 0.004), (0.2, 0.15, 0.01), (0.27, 0.136, 0.02)],
            (188, 176, 144),
            streifen={4: BLAU, 5: BLAU},
            saat=2.0,
        )
        w.haut([g[-1], *[g[-1] * [k, 0, k] + y * Y for k, y in ((1.12, 0.292), (1.17, 0.268), (1.12, 0.246))]], (204, 192, 158), "leinen", um=5)
        w.haut([g[-1] * [k, 0, k] + y * Y for k, y in ((1.12, 0.292), (0.97, 0.297), (0.9, 0.28))], (204, 192, 158), "leinen", um=5, innen=True)

        def haufen(g):
            g = g.copy()
            g[..., 1] += 0.012 * rauschen(g * 22, 1)
            return g

        w.profil(weiss, (0.272, 0.13), (0.302, 0.098), (0.337, 0.055), (0.357, 0.018), (0.36, 0), n=14, stoff="stein", form=haufen)
        for i in range(9):
            q = 0.035 + 0.011 * i
            w.brocken(q * (cos(i * 2.4) * X + sin(i * 2.4) * Z) + (0.362 - 0.62 * q) * Y, [0.03, 0.024, 0.027], weiss, "glatt", i, 7)
        # A wooden scoop.
        w.rohr([0.31 * Y + 0.05 * X, 0.385 * Y + 0.12 * X + 0.02 * Z], 0.0085, HOLZ, n=7)
    if name == "fass":
        fass(w, HOLZ, 0.452, 0.168, 0.14)
        # Bung and a jug-ready tap.
        w.stab(0.23 * Y + 0.158 * Z, 0.23 * Y + 0.18 * Z, 0.019, HELL, 0.016, 9)
        w.stab(0.09 * Y + 0.145 * Z, 0.09 * Y + 0.2 * Z, 0.0115, HELL, 0.0095, 8)
        w.stab(0.078 * Y + 0.184 * Z, 0.125 * Y + 0.184 * Z, 0.0075, RINDE, n=6)
    if name == "salzfisch":
        fass(w, (196, 144, 84), 0.33, 0.176, 0.152, deckel=False)
        w.haut([[r * (cos(a) * X + sin(a) * Z) + (y + 0.008 * sin(5 * a)) * Y for a in np.linspace(0, tau, 14, False)] for r, y in ((0.146, 0.29), (0.08, 0.312), (0, 0.32))], (236, 236, 228), "stein")
        # Cured herring stand head up in the salt.
        for i in range(5):
            a = i * tau / 5 + 0.3
            v = cos(a) * X + sin(a) * Z
            auf = eins(0.85 * Y + 0.42 * v)
            seite = np.cross(Y, v)
            fisch(w, 0.075 * v + 0.318 * Y, np.stack([auf, eins(np.cross(seite, auf)) * (-1) ** i, seite], 1), 0.8, [(128, 134, 118), (146, 140, 112), (112, 130, 128)][i % 3], n=6)
    if name == "wein":
        # Lies on a small cradle, tapped at the head.
        t = Werk(None, "innen")
        fass(t, (112, 58, 38), 0.44, 0.158, 0.13, liegt=True)
        t.stab(0.225 * Y + 0.146 * X, 0.225 * Y + 0.171 * X, 0.021, (126, 30, 38), 0.017, 9, stoff="glatt")
        w.dazu(t, 0.186 * Y - 0.22 * Z, 1, np.stack([Y, Z, X], 1))
        for s in (-1, 1):
            z = 0.12 * s * Z
            w.brett(z + 0.018 * Y, [0.34, 0.036, 0.05], RINDE, wackel=0.002)
            for q in (-1, 1):
                w.brett(z + 0.125 * q * X + 0.055 * Y, [0.075, 0.05, 0.046], HOLZ, dreh=kipp(Z, 0.7 * q))
        w.stab(0.1 * Y + 0.2 * Z, 0.1 * Y + 0.262 * Z, 0.011, HELL, 0.009, 8)
        w.stab(0.085 * Y + 0.246 * Z, 0.135 * Y + 0.246 * Z, 0.0075, HOLZ, n=6)
        # Grapes painted on the head.
        for i, (x, y) in enumerate(((-1, 1), (0, 1), (1, 1), (-0.5, 0), (0.5, 0), (0, -1))):
            w.deckel([(0.225 + 0.021 * y) * Y + 0.025 * x * X + 0.196 * Z + 0.0125 * (cos(a) * X + sin(a) * Y) for a in np.linspace(0, tau, 8, False)], (206, 168, 88), "dauben", Z, 4)
    if name in ("korb_brot", "kohl", "kohle"):
        flechtkorb(w, 0 * Y, 0.15, 0.213, 0.24, (196, 142, 80) if name != "kohle" else (134, 96, 60), boden=0.72, n=16)
    if name == "korb_brot":
        # A cloth lines the basket and hangs over the rim.
        n = 14
        tuch = []
        for r, y, k in ((0.17, 0.2, 0), (0.203, 0.252, 0.3), (0.232, 0.246, 0.7), (0.236, 0.196, 1)):
            tuch.append([(r + 0.006 * k * sin(5 * a)) * (cos(a) * X + sin(a) * Z) + (y + 0.022 * k * sin(2 * a + 1) + 0.012 * k * sin(5 * a)) * Y for a in (tau * i / n for i in range(n))])
        w.haut(tuch, [(232, 220, 190), (232, 220, 190), (232, 220, 190), ROT], "leinen", um=5)
        laib(w, 0.255 * Y - 0.085 * X + 0.055 * Z, [0.2, 0.15, 0.19], 0.3, 2, (198, 116, 46), 4)
        laib(w, 0.255 * Y + 0.095 * X + 0.05 * Z, [0.18, 0.14, 0.18], 1.0, 2, (211, 136, 58), 4)
        laib(w, 0.25 * Y + 0.01 * X - 0.095 * Z, [0.3, 0.13, 0.135], 0.12, 2, (186, 104, 40), 4)
        laib(w, 0.33 * Y + 0.005 * X - 0.005 * Z, [0.25, 0.11, 0.115], 2.1, 2, (218, 146, 66), 4)
    if name == "kohl":
        for i, (x, y, z, r) in enumerate(((-0.095, 0.25, 0.07, 0.104), (0.1, 0.246, 0.062, 0.1), (0.005, 0.25, -0.105, 0.106), (0.012, 0.336, 0.012, 0.094))):
            farbe = [(84, 136, 62), (98, 148, 66), (78, 126, 70), (102, 152, 64)][i]
            kohlkopf(w, [x, y, z], r, 11 + i, blaetter=5, reihen=4, spalten=4, aussen=farbe, n=7)
    if name == "kohle":
        for i in range(17):
            q = 0.165 * np.sqrt((i + 0.5) / 17)
            v = cos(i * 2.4) * X + sin(i * 2.4) * Z
            g = 0.1 - 0.022 * sin(i * 1.7) ** 2
            w.brocken(q * v + (0.292 - 1.9 * q * q + 0.012 * sin(i * 3)) * Y, [g * 1.15, g * 0.9, g], [(58, 54, 54), (44, 42, 44), (70, 64, 62)][i % 3], "kohle", 30 + i, 10)
    if name == "wolle":
        w.kissen(0.0 * Y, [0.44, 0.33, 0.34], (228, 214, 180), "vlies", 6, 3.4, beule=0.13)
        for i in range(6):
            v = eins(np.array([cos(i * 2.4) * 0.9, 0.5 + 0.5 * sin(i * 1.7), sin(i * 2.4)]))
            w.rund(v * [0.165, 0.118, 0.122], [0.062, 0.045, 0.055], (238, 226, 196) if i % 2 else (220, 205, 170), 8, "vlies", beule=0.2, m=4)
        for s in (-1, 1):
            gurt(w, 0.1 * s, 0.009, n=14, weit=0.05, knoten=s > 0)
    if name == "eisen":
        # Forged bars, crossed so that they can be lifted.
        for j in range(3):
            for i in range(3 - j):
                g = [(-1, 0.6), (-0.93, 0.92), (0, 1), (0.93, 0.92), (1, 0.6)]
                m = 0.086 * j * Y + (i - 1 + 0.5 * j) * Z * 0.111 + 0.008 * sin(i * 3 + j * 5) * X
                a = kipp(Y, 0.025 * sin(i * 5 + j * 2))
                stufen = [[m + a @ (x * 0.205 * X + s * (z * Z * 0.052 * (1 - 0.18 * (y > 0)) + y * Y * 0.041)) for y, z in ((1, 1), (-1, 1), (-1, -1), (1, -1))] for x, s in g]
                w.keil(stufen, [(98, 104, 110), (84, 90, 97), (108, 110, 112)][(i + j) % 3], "eisen")
        for s in (-1, 1):
            gurt(w, 0.1 * s, 0.0085, n=18, knoten=False)
    if name == "tuch":
        ballen(w, -0.082 * Z, 0.43, 0.08, ROT, 0.4)
        ballen(w, 0.084 * Z + 0.012 * X, 0.42, 0.081, BLAU, 1.9)
        ballen(w, 0.139 * Y + 0.006 * Z - 0.008 * X, 0.425, 0.078, GOLD, 0.0)
    if name == "waffen":
        # Swords laid head to tail in a leather wrap.
        for i in range(5):
            p = (i // 3) * 0.062 * Y + (i % 3 - 1 + 0.5 * (i // 3)) * 0.086 * Z
            r = (-1) ** i * X
            w.rohr([p - 0.232 * r, p - 0.17 * r, p - 0.115 * r], [0.0145, 0.0185, 0.016], LEDER, "leder", 6, enden=False)
            w.rund(p - 0.243 * r, [0.022, 0.023, 0.023], MESSING, 6, "stahl", m=4)
            w.brett(p - 0.109 * r, [0.017, 0.024, 0.098], MESSING, "stahl", fase=0.005)
            schwertklinge(w, p - 0.1 * r, p + 0.262 * r, 0.033, 0.0075, (178, 186, 192) if i % 2 else (158, 168, 176), Z, Y, hohl=i == 3)
        g = [[(0.032 + 0.052 * abs(sin(a)) ** 0.7 * np.sign(sin(a))) * Y + 0.135 * np.sign(cos(a)) * abs(cos(a)) ** 0.6 * Z + x * X for a in (tau * i / 12 for i in range(12))] for x in (-0.075, 0.0, 0.08)]
        w.haut(g, (134, 88, 54), "leder", um=3)
        for x in (-0.045, 0.05):
            schnur(w, x * X + 0.033 * Y, 0.062 * Y, 0.138 * Z, 0.0068, n=10, m=4, eckig=2.6)
    if name == "werkzeug":
        # An open tool chest.
        for s in (-1, 1):
            w.brett(0.197 * s * X, [0.026, 0.208, 0.31], RINDE, "dauben", wackel=0.002)
            for i in (-1, 1):
                w.brett(0.145 * s * Z + 0.052 * i * Y, [0.42, 0.099, 0.022], [HOLZ, (176, 112, 58)][i > 0], fase=0.004, wackel=0.003)
                for q in (-1, 1):
                    niete(w, 0.156 * s * Z + 0.052 * i * Y + 0.196 * q * X, s * Z, 0.007, EISEN)
        w.brett(-0.092 * Y, [0.39, 0.022, 0.28], RINDE, "dauben")
        # Hammer, chisels, mallet and tongs look out.
        for i, (x, z, a, b) in enumerate(((-0.13, 0.05, 0.3, 0.1), (0.12, -0.03, -0.35, -0.2))):
            r = kipp(X, a) @ kipp(Z, b)
            p = np.array([x, -0.07, z])
            k = p + r @ (0.31 * Y)
            w.rohr([p, p + r @ (0.15 * Y), k + r @ (0.02 * Y)], [0.012, 0.0145, 0.012], HELL, n=7)
            if i:
                w.brett(k, [0.07, 0.075, 0.13], (178, 118, 66), dreh=r, fase=0.008)
            else:
                w.keil([[k + r @ q for q in viereck(z * Z, h * X, h * Y)] for z, h in ((-0.085, 0.006), (-0.03, 0.022), (0.03, 0.024), (0.062, 0.027))], EISEN)
        for i, x in enumerate((-0.05, 0.015, 0.06)):
            p = np.array([x, -0.06, 0.07 - 0.05 * i])
            v = eins(np.array([0.12 * (i - 1), 1, 0.25 - 0.2 * i]))
            w.rohr([p, p + 0.2 * v], 0.0075, STAHL, "stahl", 6, enden=False)
            w.rohr([p + t * v for t in (0.19, 0.205, 0.26, 0.29)], [0.011, 0.0165, 0.018, 0.013], [HOLZ, (150, 60, 40), HELL][i], "holz", 8)
        for s in (-1, 1):
            w.rohr([-0.02 * X - 0.09 * Z - 0.05 * Y + 0.012 * s * X, -0.02 * X - 0.1 * Z + 0.1 * Y + 0.01 * s * X, -0.02 * X - 0.11 * Z + 0.21 * Y - 0.03 * s * X], [0.0085, 0.01, 0.007], (74, 78, 84), "eisen", 6)


def waren():
    d = Datei()
    d.d["materials"].append(
        dict(name="Ding", doubleSided=True, pbrMetallicRoughness=dict(metallicFactor=0, roughnessFactor=0.88))
    )
    for name in "stein korn mehl korb_brot kohl salzfisch fass wolle eisen werkzeug waffen salz tuch wein kohle".split():
        w = Werk(d, name)
        ware(w)
        p = np.array(w.p, dtype=float)
        w.p = list(p - p[np.unique(w.i)].min(0) - 0.5 * np.ptp(p[np.unique(w.i)], axis=0) * [1, 0, 1])
        n, mass = len(w.index()) // 3, np.ptp(p[np.unique(w.i)], axis=0)
        print(f"{name:10} {n:5} Dreiecke", mass.round(3))
        assert n <= 1000 and 0.36 <= mass.max() <= 0.57, (name, n, mass)
        w.fertig(boden=True)
    d.schreiben("waren.glb")
