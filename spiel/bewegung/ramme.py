"""Four men lift a trunk, carry it to a gate and swing it there. It hangs between them, 0.52 m beside each.
And one who raises a ladder over his head and goes over the crest of the wall from it."""

from math import cos, pi, sin, tau

import numpy as np

from gelenke import kurve, rahmen, weich
from geraete import X, Y, Z

# One swing; the head strikes at 0.62 of it, as in bild/src/wehr.rs.
TAKT = 2.0
# Each once with the trunk at the right hand and once at the left.
RAMME = {
    "rammen": (TAKT, 0, "", "", [0.62 * TAKT]),
    "rammen_2": (TAKT, 0, "", "", [0.62 * TAKT]),
    "ramme_heben": (0.9, 0),
    "ramme_heben_2": (0.9, 0),
    "ramme_tragen": (1.16, 1.15),
    "ramme_tragen_2": (1.16, 1.15),
    "leiter_stellen": (1.1, 0.95),
    "mauersprung": (1.6, 0),
}
RAMME_EINMAL = {"ramme_heben", "ramme_heben_2", "mauersprung"}
# How high the middle of the trunk is on the ground and on the way, and the loop of rope above it, as in bild/src/wehr.rs.
LIEGT, TRAEGT, SEIL = 0.2, 0.6, 0.18
WEITE = 0.42


def schwung(u):
    u %= 1
    if u < 0.42:
        return -sin(u / 0.42 * pi / 2)
    if u < 0.62:
        return 2 * ((u - 0.42) / 0.2) ** 2 - 1
    v = (u - 0.62) / 0.38
    return 1 - v * v * (3 - 2 * v)


def rammen(f, name, u, m, hand):
    # The trunk is at the right hand, in the mirrored clip at the left.
    s = 1 if name.endswith("_2") else -1
    if name.startswith("ramme_heben"):
        # Out of the knees, with both hands in the ropes, and the far one lets go as it comes up.
        q = weich(u)
        los = weich((u - 0.25) / 0.6)
        f.stand = 0.17, -s * 0.05
        f.becken = -s * 0.05 * q, 0.46 + 0.42 * q, -0.2 * (1 - q)
        f.rumpf = s * 0.12 * (1 - q), 0, 0.95 - 0.83 * q, s * 0.22 * (1 - q), s * (0.16 - 0.05 * q)
        f.kopf = s * 0.12 * (1 - q), 0.5 - 0.38 * q
        y = (LIEGT + (TRAEGT - LIEGT) * q + SEIL) / m
        hand(s, s * 0.235 / m, y, 0.12 / m, rahmen(s * 0.2 * X - Y + 0.15 * Z, Z))
        hand(-s, s * (0.205 - 0.5 * los) / m, y + 0.1 * los, (0.38 - 0.32 * los) / m, rahmen(s * 0.4 * (1 - los) * X - Y + 0.3 * Z, Z))
        return
    if name.startswith("ramme_tragen"):
        # The near arm hangs long, the body leans against the weight, and the other arm swings for the balance.
        a = tau * u
        hand(s, s * 0.235 / m, (TRAEGT + SEIL + 0.006 * cos(2 * a)) / m, (0.12 + 0.012 * sin(a)) / m, rahmen(s * 0.2 * X - Y + 0.15 * Z, Z))
        return
    if name == "leiter_stellen":
        # Under it with both arms up, and it goes from rung to rung through the hands.
        a = tau * u
        f.rumpf = 0.05 * sin(a), 0, 0.07, 0.08 * sin(a), 0
        f.kopf = 0, -0.3
        for k in (-1, 1):
            greift = max(0, k * sin(a))
            hand(k, k * 0.24 / m, (1.83 + 0.05 * greift) / m, (0.2 + 0.1 * k * cos(a)) / m, rahmen(Y + 0.4 * Z, Z - 0.4 * Y))
        return
    if name == "mauersprung":
        # The hands on the crest, one knee over it, the other leg after, down onto the boards and up again.
        duckt = kurve(u, (0, 0.6), (0.3, 1), (0.52, 0.75), (0.66, 1), (1, 0))
        f.stand = 0.13, 0.02
        f.becken = 0.05 * sin(pi * u), 0.89 - 0.42 * duckt, -0.14 * (1 - weich(u / 0.3)) - 0.06 * duckt
        f.rumpf = 0.1 * sin(tau * u), 0, 0.1 + 0.62 * duckt, -0.2 * sin(tau * u), 0
        f.kopf = 0.25 * sin(tau * u), 0.1 + 0.2 * duckt
        for k, (von, bis) in {1: (0.06, 0.44), -1: (0.26, 0.66)}.items():
            schritt = sin(pi * min(1, max(0, (u - von) / (bis - von))))
            f.fuss[k] = np.array([k * 0.06 * schritt, 0.2 * schritt, (0.24 if k > 0 else -0.3) * schritt])
        stuetzt = weich(u / 0.2) * (1 - weich((u - 0.42) / 0.16))
        fliegt = kurve(u, (0, 0), (0.44, 0), (0.6, 1), (0.8, 0.5), (1, 0))
        ab = weich((u - 0.6) / 0.35)
        for k in (-1, 1):
            hand(
                k,
                k * (0.22 + 0.2 * fliegt),
                1.02 - 0.68 * stuetzt - 0.17 * ab,
                0.36 + 0.06 * stuetzt - 0.28 * ab,
            )
        return
    q = schwung(u)
    # The body goes ahead of the wood and is pulled along by it.
    koerper = schwung(u)
    ruck = kurve(u, (0, 0), (0.6, 0), (0.66, 1), (0.8, 0.2), (1, 0))
    f.stand = 0.17, -s * 0.21
    f.becken = -s * 0.03, 0.85 - 0.035 * abs(koerper) - 0.02 * ruck, 0.03 + 0.15 * koerper
    f.rumpf = s * (0.16 + 0.1 * koerper), 0, 0.3 + 0.17 * koerper + 0.07 * ruck, s * (0.42 - 0.16 * koerper), s * 0.07
    f.kopf = s * 0.1, 0.22 - 0.1 * koerper + 0.16 * ruck
    y = (0.9 + 0.05 * abs(q)) / m
    hand(s, s * 0.235 / m, y, (0.12 + WEITE * q) / m, rahmen(s * 0.35 * X - 0.9 * Y + 0.45 * Z, Z))
    hand(-s, s * 0.205 / m, y, (0.38 + WEITE * q) / m, rahmen(s * 0.5 * X - 0.75 * Y + 0.5 * Z, Z))
