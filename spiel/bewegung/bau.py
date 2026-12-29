"""Ladder and roof. Coordinates are relative to the moving foot point."""

from math import cos, pi, sin, sqrt, tau

import numpy as np

from gelenke import E, hieb, kurve, norm, rx, rz, weich
from geraete import X, Y, Z

LEITER = {
    "steigen": (4 / 3, 0.45),
    "absteigen": (4 / 3, 0.45),
    "steigen_last": (1.60, 0.375, "schindelbund", "schulter"),
}
DACH = {
    "decken": (2.21, 0, "hammer", "rechts", [0.69, 1.21, 1.85]),
    "decken_2": (3.68, 0, "hammer", "rechts", [2.41, 3.04]),
}
HOLM = rx(pi / 10) @ Y
FIRST = (Y + Z) / sqrt(2)
NORMAL = (Y - Z) / sqrt(2)


def sprosse(name, u, s, arm=False):
    q = ((-u if name == "absteigen" else u) + (0.5 if (s < 0) != arm else 0)) % 1
    hub = (q - 0.58) / 0.42
    frei = sin(pi * max(0, hub)) ** 2
    weg = 0.6 * (weich(hub) - q) + (1.2 if arm else 0.0)
    return (weg * HOLM + s * (0.199 if arm else 0.112) * X - (0.089 if arm else 0.172) * frei * Z), frei


def schuh(name, u, s, f):
    punkt, frei = sprosse(name, u, s)
    r = rx(0.34 * frei)
    return punkt - r @ np.array([0, -f.sohle - 0.018, 0.117 * f.mass]), r


def knien(f, b, hip):
    # Fixed knee centres, shins parallel to the slope with a small boot clearance.
    tief = NORMAL @ hip - 0.08 * f.mass
    knie = hip - NORMAL * tief - FIRST * sqrt(norm(f.lokal[b + 1]) ** 2 - tief**2)
    fuss = knie + 0.058 * f.mass * NORMAL - FIRST * sqrt(norm(f.lokal[b + 2]) ** 2 - (0.058 * f.mass) ** 2)
    return fuss, rx(1.994), knie - hip


def bauen(f, name, t, u, m, hand):
    a = tau * u
    if name in LEITER:
        ab = name == "absteigen"
        last = name == "steigen_last"
        if ab:
            a = -a
        f.becken = (
            0.041 * sin(a - 0.39) + 0.013 * last,
            0.536 + 0.019 * sin(2 * a + 0.21) - 0.013 * last,
            -0.211 + 0.022 * cos(2 * a - 0.5),
        )
        f.rumpf = (
            0.102 * cos(a),
            0.045 * sin(a),
            0.479 + 0.054 * cos(2 * a) + 0.043 * last,
            -0.136 * cos(a - 0.16),
            0.057 * sin(a),
        )
        f.kopf = (
            (-1.03 + 0.126 * sin(a), 0.73 + 0.084 * sin(2 * a))
            if ab
            else (0.112 * sin(a), -0.32 + 0.081 * sin(2 * a - 0.49))
        )
        for s in (-1, 1):
            ziel, _ = sprosse(name, u, s, True)
            hand(s, *(ziel / m), E)
        return
    dauer, _, _, _, treffer = DACH[name]
    dt = min(((t - h + dauer / 2) % dauer - dauer / 2 for h in treffer), key=abs)
    schlag = hieb(dt, (-0.17, 0), (0, 1), (0.054, 0.822), (0.112, 0.887), (0.29, 0))
    zweite = name == "decken_2"
    weg = kurve(u, (0, 0), (0.098, 0), (0.38, 1), (0.87, 1), (1, 0)) if zweite else 1
    f.becken = (0, 0.465, -0.147)
    f.rumpf = (
        0,
        0,
        0.373 + 0.227 * weg + 0.095 * schlag,
        -0.32 + 0.246 * weg + 0.094 * schlag,
        0.044 * cos(a),
    )
    f.kopf = (0.58 * (1 - weg) - 0.125 * schlag, 1.08 - 0.282 * weg + 0.094 * schlag)
    ort = np.array([-0.018, 0.581, 0.581]) * m + 0.019 * NORMAL
    ziel = ort - 0.31 * FIRST + 0.093 * NORMAL
    hand(
        -1,
        *((ziel + (1 - schlag) * np.array([-0.27, 0.16, 0.0]) + sin(pi * schlag) * np.array([0.1, -0.04, -0.04])) / m),
        rz(0.3 * (1 - schlag)) @ rx(pi / 4 - 0.95 * (1 - schlag)),
    )
    if zweite:
        heben = kurve(u, (0, 0), (0.148, 1), (0.335, 0.85), (0.44, 0), (0.876, 0), (1, 0))
        aus = kurve(u, (0, 0), (0.136, 0), (0.39, 1), (0.459, 0.96), (0.51, 1), (0.88, 1), (1, 0))
        start = np.array([0.299, 0.562, -0.036]) * m
        ende = np.array([0.089, 0.507, 0.507]) * m + 0.038 * NORMAL
        p = start + (ende - start) * aus + 0.148 * heben * m * Y + 0.118 * heben * m * X
        r = rx(-pi / 4)
        f.schindel = p if u < 0.88 else ende - 0.05 * weich((u - 0.88) / 0.084) * NORMAL
        if u > 0.966:
            f.schindel = start
        hand(1, *(p / m), r)
    else:
        hand(1, 0.209, 0.548, 0.426)
