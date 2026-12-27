"""Four men lift a trunk, carry it to a gate and swing it there. It hangs between them, 0.52 m beside each."""

from math import cos, pi, sin, tau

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
}
RAMME_EINMAL = {"ramme_heben", "ramme_heben_2"}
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
