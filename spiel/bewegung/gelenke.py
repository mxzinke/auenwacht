from math import cos, sin, sqrt

import numpy as np

E = np.eye(3)


def norm(v):
    return sqrt(v @ v)


def einheit(v):
    return v / norm(v)


def rahmen(v, p):
    z = einheit(v)
    y = einheit(p - z * (z @ p))
    a, b, c = z
    d, e, f = y
    return np.column_stack(([e * c - f * b, f * a - d * c, d * b - e * a], y, z))


def rx(t):
    c, s = cos(t), sin(t)
    return np.array([[1.0, 0, 0], [0, c, -s], [0, s, c]])


def ry(t):
    c, s = cos(t), sin(t)
    return np.array([[c, 0, s], [0, 1.0, 0], [-s, 0, c]])


def rz(t):
    c, s = cos(t), sin(t)
    return np.array([[c, -s, 0], [s, c, 0], [0, 0, 1.0]])


def weich(t):
    t = min(1, max(0, t))
    return t * t * (3 - 2 * t)


def kurve(t, *punkte):
    for (a, x), (b, y) in zip(punkte, punkte[1:]):
        if t <= b:
            return x + (y - x) * weich((t - a) / (b - a))
    return punkte[-1][1]


def hieb(t, aus, trifft, *danach, vor=((-9.0, 0.0),)):
    """0 at the top of the swing, 1 at the blow. A tool that is meant to hit gets faster until it does."""
    (a, x), (b, y) = aus, trifft
    if a < t <= b:
        return x + (y - x) * ((t - a) / (b - a)) ** 2
    return kurve(t, *vor, aus) if t <= a else kurve(t, trifft, *danach)


def schlagfolge(t, treffer, hoch, fall, ruhe, ende):
    """How high a hammer is over several blows: lifted after each, falling for `fall` seconds into the next."""
    i = next((i for i, h in enumerate(treffer) if t <= h), None)
    if i is None:
        return kurve(t, (treffer[-1], 0), (ende, ruhe))
    oben = treffer[i] - fall
    if t > oben:
        return hoch[i] * (1 - ((t - oben) / fall) ** 2)
    return kurve(t, (treffer[i - 1], 0) if i else (0, ruhe), (oben, hoch[i]))


def griff(f, h):
    s = 1 if h == 10 else -1
    basis = rahmen(f.lokal[h + 1], np.array([0.0, 0.74, 0.66]))
    ort = basis @ np.array([-0.019 * s, 0.0, 0.109]) * f.hand / 0.156
    return ort, basis
