"""Four men swing a trunk against a gate. It hangs between them, 0.52 m beside each."""

from math import pi, sin

from gelenke import kurve, rahmen
from geraete import X, Y, Z

# One swing; the head strikes at 0.62 of it, as in bild/src/wehr.rs.
TAKT = 2.0
RAMME = {name: (TAKT, 0, "", "", [0.62 * TAKT]) for name in ("rammen", "rammen_2")}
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
    s = -1 if name == "rammen" else 1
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
